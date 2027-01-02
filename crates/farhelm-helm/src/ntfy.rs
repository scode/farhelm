//! Helm-owned ntfy alerts: connection-local waiting evidence, one bounded fleet
//! queue, and explicit configuration routes. Neither secrets nor peer titles
//! belong in diagnostics. Only Send test shows a masked server refusal.
//!
//! Two waits stand between an event and its alert, and they are separate on
//! purpose. [`SETTLE`] is the waiting policy's: a session must read Waiting for
//! three seconds before its spell counts at all, which filters passing readings.
//! The grace period is the sender's ([`Attention`]): every alert, waiting or
//! blocked, is then held for the user's chosen time and withdrawn if the user
//! attends to that session, or what it reports ends, before the sender takes it:
//! when it is due, or later if another alert is still being sent then.
//!
//! Quiet hours come last, at the moment an alert is sent ([`deliver`]): the local
//! hour then decides its priority, or drops it when quiet hours send none. They
//! are decided before the rate window counts the attempt, so a silenced alert
//! takes no slot from one sent after quiet hours end.

use crate::AppState;
use crate::manager::peer_text;
use crate::store::{HelmStore, HostId, SessionKey};
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use farhelm_proto::{
    SessionInfo, SessionStatus,
    ntfy::{Priority, SaveSettings, Settings, TestOutcome},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{sync::mpsc, time::Instant};

/// How long a session must read Waiting before its alert is queued, to be held for the grace period. The listing that
/// first reads Waiting starts the spell and sends nothing; the host loop then refreshes again when this is up
/// ([`Policy::next_deadline_after`]), and that listing queues the alert if the session still reads Waiting. The plan
/// `agent-blocked-notifications` shortened it from 10 seconds, when the backstop poll still ran every 3 seconds and
/// supplied the second reading.
pub(crate) const SETTLE: Duration = Duration::from_secs(3);
const SEND_TIMEOUT: Duration = Duration::from_secs(5);
const QUEUE_CAPACITY: usize = 32;
const PER_MINUTE: usize = 5;

/// Stored configuration never crosses the API boundary as this type. The
/// token lives in helm.db with the account's other helm configuration.
#[derive(Clone, Default, Deserialize, Serialize)]
pub(crate) struct Config {
    pub settings: Settings,
    pub token: Option<String>,
}

impl Config {
    /// Startup, reads and saves can all report failures to the log.
    /// Drop the decoder before it can carry a topic or token there.
    fn from_storage(json: &str) -> anyhow::Result<Self> {
        serde_json::from_str(json).map_err(|_| crate::store::InvalidStoredSettings("ntfy").into())
    }

    /// Preserve an omitted secret only for the same server origin. Resolve this
    /// against stored settings inside the save operation: a stale form must not
    /// move a stored token to a new server. Refusals use fixed messages
    /// so a bad URL, topic or token cannot escape in an error string. The URL
    /// and topic limits apply after trimming pasted whitespace. The token
    /// must already be visible ASCII when it reaches the helm.
    pub(crate) fn saved(previous: Self, save: SaveSettings) -> Result<Self, &'static str> {
        const INVALID: &str = "enter a valid server URL starting with https:// or http://";
        const RESTRICTED: &str =
            "use an http or https server URL without credentials, query or fragment";
        let server_url = save.server_url.trim();
        let topic = save.topic.trim();
        if server_url.len() > 2048 {
            return Err(RESTRICTED);
        }
        let server = reqwest::Url::parse(server_url).map_err(|_| INVALID)?;
        if !matches!(server.scheme(), "http" | "https") || server.host_str().is_none() {
            return Err(INVALID);
        }
        // Percent encoding can grow a pasted URL. The saved form has to
        // pass this same validator on the next save and on import.
        let stored_url = server.as_str().trim_end_matches('/');
        if stored_url.len() > 2048
            || !server.username().is_empty()
            || server.password().is_some()
            || server.query().is_some()
            || server.fragment().is_some()
        {
            return Err(RESTRICTED);
        }
        if topic.len() > 64
            || !topic
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        {
            return Err("topic must contain at most 64 letters, numbers, underscores or dashes");
        }
        if save.enabled && topic.is_empty() {
            return Err("enter a topic before enabling ntfy alerts");
        }
        // An older client's save omits it and keeps the stored value.
        let grace_period_secs = save
            .grace_period_secs
            .unwrap_or(previous.settings.grace_period_secs);
        if grace_period_secs > farhelm_proto::ntfy::MAX_GRACE_PERIOD_SECS {
            return Err("the grace period must be at most 600 seconds");
        }
        // An older client's save omits them too. Checked whether or not they are on, so that turning them on later
        // never meets a range saved broken.
        let quiet_hours = save.quiet_hours.unwrap_or(previous.settings.quiet_hours);
        if quiet_hours.start_hour > 23 || quiet_hours.end_hour > 23 {
            return Err("quiet hours must start and end on an hour from 00:00 to 23:00");
        }
        if quiet_hours.start_hour == quiet_hours.end_hour {
            return Err("quiet hours must start and end at different hours");
        }
        let same_origin = reqwest::Url::parse(&previous.settings.server_url)
            .is_ok_and(|previous| previous.origin() == server.origin());
        let token = match save.token {
            None if same_origin => previous.token,
            None => None,
            Some(value) if value.is_empty() => None,
            Some(value) => {
                if value.len() > 4096 || !value.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
                    return Err("access token must contain at most 4096 visible ASCII characters");
                }
                Some(value)
            }
        };
        Ok(Self {
            settings: Settings {
                enabled: save.enabled,
                server_url: stored_url.to_owned(),
                topic: topic.to_owned(),
                priority: save.priority,
                token_set: token.is_some(),
                // An older client's save omits the switch and keeps it as stored.
                notify_waiting: save
                    .notify_waiting
                    .unwrap_or(previous.settings.notify_waiting),
                notify_blocked: save
                    .notify_blocked
                    .unwrap_or(previous.settings.notify_blocked),
                custom_blocked_criteria: match save.custom_blocked_criteria {
                    // An older client's save omits it and keeps the stored choice.
                    None => previous.settings.custom_blocked_criteria,
                    Some(text) => farhelm_proto::ntfy::normalize_blocked_criteria(&text)?,
                },
                // An older client's save omits it too, keeping the stored choice, or its absence, which keeps reading
                // as the ntfy switches did before the choice existed.
                ask_agents_when_blocked: save
                    .ask_agents_when_blocked
                    .or(previous.settings.ask_agents_when_blocked),
                grace_period_secs,
                quiet_hours,
            },
            token,
        })
    }
}

/// Agent and launch identify the reporter when deciding which alerts to withdraw. Only the title reaches
/// the phone from this observation. Use the raw status because the display cache may retain Waiting over
/// an Unknown reading, and that retained value is not fresh evidence for settling a spell.
pub(crate) struct Observation {
    pub(crate) id: String,
    pub(crate) agent_instance: Option<String>,
    pub(crate) launch: farhelm_proto::LaunchOrder,
    title: String,
    status: SessionStatus,
}

impl Observation {
    /// Whether the listing reported this session ended. The host refresh reads it to clear the blocked mark of an
    /// agent that exited (`manager`'s `clear_finished_blocks`), from the same fresh readings the alerts take.
    pub(crate) fn has_ended(&self) -> bool {
        self.status.has_ended()
    }
}

impl From<&SessionInfo> for Observation {
    fn from(session: &SessionInfo) -> Self {
        Self {
            id: session.id.clone(),
            agent_instance: session.agent_instance.clone(),
            launch: session.launch_order,
            title: clean_text(&session.title),
            status: session.status.clone(),
        }
    }
}

/// One waiting spell's only state: pending since a real Waiting reading, or
/// already handled (including baseline and dropped sends). Unknown adds no evidence.
enum Spell {
    Pending(Instant),
    Handled,
}

/// A waiting spell that settled in this observation: the session's bare id, its cleaned title, and when the spell
/// started (the first Waiting reading), which [`Alerts::enqueue`] needs so that the user's attention to the session
/// after that moment, even within the settling time, withdraws the alert.
#[derive(Debug)]
pub(crate) struct Settled {
    pub(crate) id: String,
    agent_instance: Option<String>,
    pub(crate) title: String,
    pub(crate) since: Instant,
}

/// Lets the policy's tests compare what settled by title alone, as they did when [`Policy::observe`] returned titles.
#[cfg(test)]
impl PartialEq<&str> for Settled {
    fn eq(&self, title: &&str) -> bool {
        self.title == *title
    }
}

/// Connection-local evidence starts empty after every reconnect, rather than
/// consulting a durable cache that survives helm restarts. A first successful
/// list is the baseline; removals and resolved non-waiting readings end spells.
///
/// While waiting alerts are off the policy keeps no evidence at all, and the
/// first listing after they come back on is a fresh baseline: a session already
/// waiting then alerts only for its next wait, the same rule as after a
/// reconnect. Spells used to keep settling while alerts were off, each marked
/// handled while the sender dropped its alert; keeping nothing makes "off" mean
/// the policy does no work and holds no state that outlives the switch.
#[derive(Default)]
pub(crate) struct Policy {
    initialized: bool,
    spells: HashMap<(String, Option<String>), Spell>,
    /// Agents whose spells ended since the last [`Policy::take_ended`]. They left Waiting, left the listing, or
    /// alerts were turned off. An alert held for one of them is withdrawn ([`Alerts::cancel_waiting`]).
    ended: Vec<(String, Option<String>)>,
}

impl Policy {
    /// Consume one accepted listing at an injected monotonic time, with
    /// `enabled` saying whether waiting alerts would be sent now
    /// ([`Settings::sends_waiting_alerts`], read from the store's cache so the
    /// refresh path never waits on the database). Returned spells have settled
    /// once; queue failures must not turn into later retries.
    pub(crate) fn observe(
        &mut self,
        list: &[Observation],
        now: Instant,
        enabled: bool,
    ) -> Vec<Settled> {
        if !enabled {
            if self.initialized {
                tracing::debug!("ntfy waiting alerts are off; dropping waiting evidence");
            }
            self.ended.extend(self.spells.drain().map(|(id, _)| id));
            self.initialized = false;
            return Vec::new();
        }
        // Match both fields before considering status. A new agent that still reads Unknown ends the old
        // agent's spell just as surely as a missing session would.
        let ids: HashSet<_> = list
            .iter()
            .filter(|s| matches!(s.status, SessionStatus::Unknown | SessionStatus::Waiting))
            .map(|s| (s.id.as_str(), s.agent_instance.as_deref()))
            .collect();
        let ended = &mut self.ended;
        self.spells.retain(|id, _| {
            let listed = ids.contains(&(id.0.as_str(), id.1.as_deref()));
            if !listed {
                ended.push(id.clone());
            }
            listed
        });
        let mut alerts = Vec::new();
        for session in list.iter().filter(|s| s.status == SessionStatus::Waiting) {
            let key = (session.id.clone(), session.agent_instance.clone());
            let spell = self.spells.entry(key).or_insert_with(|| {
                if self.initialized {
                    tracing::debug!(session = %peer_text(&session.id), "waiting spell started");
                    Spell::Pending(now)
                } else {
                    tracing::debug!(
                        session = %peer_text(&session.id),
                        "session already waiting at the baseline; no alert for this wait"
                    );
                    Spell::Handled
                }
            });
            if let Spell::Pending(since) = spell
                && now.saturating_duration_since(*since) >= SETTLE
            {
                tracing::info!(session = %peer_text(&session.id), "waiting spell settled; queueing an ntfy alert");
                alerts.push(Settled {
                    id: session.id.clone(),
                    agent_instance: session.agent_instance.clone(),
                    title: session.title.clone(),
                    since: *since,
                });
                *spell = Spell::Handled;
            }
        }
        self.initialized = true;
        alerts
    }

    /// The sessions whose waiting spells ended since the last call, for the caller to withdraw their held alerts.
    pub(crate) fn take_ended(&mut self) -> Vec<(String, Option<String>)> {
        std::mem::take(&mut self.ended)
    }

    /// When the earliest pending waiting spell becomes due to alert, or
    /// `None` with nothing pending.
    ///
    /// The policy decides only when a listing is observed, and a session that
    /// stays waiting sends no further change hint, so without a refresh at
    /// this moment the alert would wait for the next backstop poll, which is
    /// thirty seconds apart (`manager::REFRESH_INTERVAL`) and would break
    /// R-5M4P1's three seconds. The host loop sleeps until this deadline and
    /// then refreshes like the poll does; the refresh's observation is still
    /// what sends the alert.
    pub(crate) fn next_deadline(&self) -> Option<Instant> {
        self.pending_deadlines().min()
    }

    /// The earliest pending deadline strictly after `after`, skipping overdue
    /// ones.
    ///
    /// This is what the host loop arms its wake on, with `after` the start of
    /// the refresh it just ran. An overdue deadline cannot be armed (it would
    /// fire at once and spin a failing host), and it must not hide a later
    /// one either: a spell whose session went on to read `Unknown` stays
    /// pending past its deadline, because `Unknown` adds no evidence, and
    /// taking the minimum before skipping it would leave every other
    /// session's alert waiting for the backstop poll.
    pub(crate) fn next_deadline_after(&self, after: Instant) -> Option<Instant> {
        self.pending_deadlines()
            .filter(|deadline| *deadline > after)
            .min()
    }

    fn pending_deadlines(&self) -> impl Iterator<Item = Instant> + '_ {
        self.spells.values().filter_map(|spell| match spell {
            Spell::Pending(since) => Some(*since + SETTLE),
            Spell::Handled => None,
        })
    }
}

/// Strip control, direction-changing and invisible formatting characters and
/// cap each untrusted display field before it enters the bounded queue. The
/// filter is `is_presentation_unsafe`, not just controls: a title
/// carrying a bidirectional override could otherwise reorder the alert's text
/// on the phone so it appears to name a different host. A title generated from
/// a folder is still the session's title.
fn clean_text(value: &str) -> String {
    value
        .chars()
        .filter(|c| !farhelm_proto::text::is_presentation_unsafe(*c))
        .take(200)
        .collect()
}

/// A fleet-wide fixed window counts attempts, including failures, so an outage
/// cannot turn the cap into a rapid series of failed requests. Dropped counts
/// carry to the next permitted alert; no timer creates a summary send.
struct RateWindow {
    start: Instant,
    sent: usize,
    dropped: usize,
    warned: bool,
}

impl RateWindow {
    fn new(now: Instant) -> Self {
        Self {
            start: now,
            sent: 0,
            dropped: 0,
            warned: false,
        }
    }
    /// None drops this attempt; Some returns how many earlier attempts to mention.
    fn admit(&mut self, now: Instant) -> Option<usize> {
        if now.saturating_duration_since(self.start) >= Duration::from_secs(60) {
            self.start = now;
            self.sent = 0;
            self.warned = false;
        }
        if self.sent == PER_MINUTE {
            if !self.warned {
                tracing::warn!("ntfy alert rate cap reached; dropping excess alerts");
                self.warned = true;
            }
            self.dropped = self.dropped.saturating_add(1);
            return None;
        }
        self.sent += 1;
        Some(std::mem::take(&mut self.dropped))
    }
}

/// Queue and direct-test client share settings, but the test request deliberately
/// bypasses transition policy, queue and rate cap. The last handle aborts the
/// sender so an embedded helm's shutdown leaves no detached outbound task.
#[derive(Clone)]
pub(crate) struct Alerts(Arc<Inner>);
/// Handles own the task, which holds only the store/client/receiver and the
/// shared [`Attention`]: no Arc cycle keeps either an embedded helm or a test
/// fixture alive after shutdown.
struct Inner {
    store: HelmStore,
    client: Option<reqwest::Client>,
    queue: mpsc::Sender<Alert>,
    /// The alerts the sender holds through the grace period, and the awareness that withdraws them. Shared outside
    /// the queue, so awareness and cancellation never wait behind queued alerts or a full queue.
    attention: Arc<Mutex<Attention>>,
    /// Where quiet hours read the local hour, shared with the sender task.
    clock: LocalClock,
    /// How many queued alerts the sender has taken and decided (sent, dropped or held), for tests that must know an
    /// alert has reached the grace period's state before they act on it. Counted once the decision is carried out, so
    /// an alert sent at once has been sent, or dropped by quiet hours, by the time it counts.
    #[cfg(test)]
    taken: tokio::sync::watch::Receiver<u64>,
    task: tokio::task::JoinHandle<()>,
}
/// The host name is resolved by the sender, keeping database and network awaits
/// off the refresh path and reflecting an alias edit without reconnecting.
struct Alert {
    /// The session the alert is about; its host is the alert's host.
    key: SessionKey,
    agent_instance: Option<String>,
    title: String,
    kind: AlertKind,
    /// When what the alert reports began: the waiting spell's first Waiting reading, or the agent's report. Attention
    /// to the session at or after this moment withdraws the alert ([`Attention::admit`]).
    started_at: Instant,
}

/// Which event an alert reports. Each has its own switch under the master one,
/// and both share the queue, the rate window and the sender.
enum AlertKind {
    /// A session settled into waiting for the user ([`Policy`]).
    Waiting,
    /// An agent said it is blocked (`farhelm agent notify`), with its reason,
    /// already cleaned and capped by the helm.
    Blocked { reason: String },
}

/// [`AlertKind`] without its payload: what a held alert is filed under beside its session, so one kind can be
/// withdrawn without the other (a session leaving Waiting does not withdraw its blocked alert).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Kind {
    Waiting,
    Blocked,
}

impl AlertKind {
    /// Whether `settings` send this kind of alert now.
    fn sends(&self, settings: &Settings) -> bool {
        match self {
            Self::Waiting => settings.sends_waiting_alerts(),
            Self::Blocked { .. } => settings.sends_blocked_alerts(),
        }
    }

    /// The alert's text for a session titled `title` on the host named `host`.
    fn body(&self, title: &str, host: &str) -> String {
        match self {
            Self::Waiting => format!("{title} on {host} is waiting for you"),
            Self::Blocked { reason } => format!("{title} on {host} is blocked: {reason}"),
        }
    }

    fn kind(&self) -> Kind {
        match self {
            Self::Waiting => Kind::Waiting,
            Self::Blocked { .. } => Kind::Blocked,
        }
    }
}
impl Drop for Inner {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Where the sender and Send test read the local hour (0 to 23) that quiet hours compare against: the C library's
/// local time ([`crate::local_time::hour_now`]), except in this crate's unit tests, where it is a value the test sets
/// ([`Alerts::set_local_hour_for_test`], noon until then), so that no test depends on the machine's zone or the time it
/// runs.
#[derive(Clone, Default)]
struct LocalClock {
    #[cfg(test)]
    hour: Arc<std::sync::atomic::AtomicU8>,
}

impl LocalClock {
    /// The local hour now.
    fn hour(&self) -> u8 {
        #[cfg(test)]
        {
            self.hour.load(std::sync::atomic::Ordering::Relaxed)
        }
        #[cfg(not(test))]
        {
            crate::local_time::hour_now()
        }
    }

    /// A clock that reads noon until a test sets it.
    #[cfg(test)]
    fn new() -> Self {
        Self {
            hour: Arc::new(std::sync::atomic::AtomicU8::new(12)),
        }
    }

    #[cfg(not(test))]
    fn new() -> Self {
        Self::default()
    }
}

/// How long a withdrawal ([`Attention`]'s attention and cancellation records) is remembered. A record drops an alert
/// whose spell or report began at or before it and that reaches the sender after it; an alert normally reaches the
/// sender within the settling time and the queue's latency of its start, and a spell that stays pending longer
/// (through Unknown readings) is the one case where an older record could still matter. An hour is far past any of
/// those. Records older than this are dropped whenever the records outgrow [`Attention`]'s moving prune threshold.
const RECORD_HORIZON: Duration = Duration::from_secs(60 * 60);
/// The floor of [`Attention`]'s prune threshold: no prune happens until there are more records than this, and after a
/// prune the threshold is twice what is left, but never lower. Each record is a distinct session (or host and kind),
/// so the records are bounded by about twice those seen within [`RECORD_HORIZON`]; pruning keeps a long-running helm
/// from keeping one for every session it ever saw.
const RECORDS_PRUNE_AT: usize = 256;

/// The grace period's state, shared between the sender task and every caller that reports attention or withdraws an
/// alert (R-8XZ82): the alerts held until they are due, and when each session's alerts were last
/// withdrawn.
///
/// A pure state machine over injected times, so its rules are tested without a clock or a server; [`Alerts`] reads
/// the clock for it. The rules:
///
/// - **Admit** ([`Self::admit`]): an alert withdrawn at or after its start is dropped at once; with a grace period of
///   zero it goes out now; otherwise it is held until its grace period has passed.
/// - **Withdraw**: the user attending to a session ([`Self::note_aware`]) withdraws both its kinds of alert; the
///   session leaving Waiting withdraws its waiting alert and its blocked mark being cleared its blocked alert
///   ([`Self::cancel`]); a host's connection ending withdraws its waiting alerts, and its entry being removed every
///   alert of that host ([`Self::cancel_host`]). A blocked alert outlives a dropped connection: its mark is durable,
///   and when the reconnected refresh finds the session over it clears the mark, which withdraws the alert.
///
/// A withdrawal removes what is held and is also remembered with its time, because the alert it is meant for may still
/// be in the queue, not yet admitted: attention during the waiting spell's 3-second settling time comes before the
/// alert is even queued, and a session can leave Waiting between its alert being queued and the sender taking it.
/// Comparing a record with the alert's start keeps a withdrawal from reaching a later spell or report.
struct Attention {
    held: HashMap<(SessionKey, Kind), Held>,
    /// When the user last attended to each session; withdraws both kinds.
    last_aware: HashMap<SessionKey, Instant>,
    /// A withdrawal can arrive after a successor has queued an alert, even at the same instant.
    withdrawn: HashMap<(SessionKey, Kind, Option<String>), Instant>,
    /// When each host's alerts of one kind were last withdrawn: waiting by its connection ending, both by its entry
    /// being removed.
    hosts_withdrawn: HashMap<(HostId, Kind), Instant>,
    /// How many records may build up before [`Self::prune`] scans them: [`RECORDS_PRUNE_AT`] at first, then twice
    /// what the previous prune left, so a fleet with many fresh records does not scan them on every keystroke.
    prune_at: usize,
}

impl Default for Attention {
    fn default() -> Self {
        Self {
            held: HashMap::new(),
            last_aware: HashMap::new(),
            withdrawn: HashMap::new(),
            hosts_withdrawn: HashMap::new(),
            prune_at: RECORDS_PRUNE_AT,
        }
    }
}

/// One alert held through its grace period, due to go out at `due`.
struct Held {
    alert: Alert,
    due: Instant,
}

impl Attention {
    /// Decide what happens to `alert`, arriving at `now` under a grace period of `grace`: `Some` to send it now, or
    /// `None` when it was dropped (withdrawn since it began) or is now held. A second alert of the same kind for a
    /// session already holding one replaces its content. Only the same agent keeps the earlier due time, so a
    /// repeated report neither sends twice nor pushes the alert later. With no grace period it goes out now
    /// and takes the held one's place.
    fn admit(&mut self, alert: Alert, now: Instant, grace: Duration) -> Option<Alert> {
        if self.withdrawn_since_start(&alert) {
            tracing::debug!("the alert was withdrawn since it began; dropping it");
            return None;
        }
        let slot = (alert.key.clone(), alert.kind.kind());
        if grace.is_zero() {
            // One held from before the grace period was turned off would repeat this one.
            self.held.remove(&slot);
            return Some(alert);
        }
        let due = self
            .held
            .get(&slot)
            .filter(|held| held.alert.agent_instance == alert.agent_instance)
            .map_or(now + grace, |held| held.due.min(now + grace));
        self.held.insert(slot, Held { alert, due });
        None
    }

    /// Whether any record withdraws `alert`: one at or after the moment it began. At, not after, so the user switching
    /// to a session in the same instant its spell started still counts as having seen it.
    fn withdrawn_since_start(&self, alert: &Alert) -> bool {
        let records = [
            self.last_aware.get(&alert.key),
            self.withdrawn.get(&(
                alert.key.clone(),
                alert.kind.kind(),
                alert.agent_instance.clone(),
            )),
            self.hosts_withdrawn
                .get(&(alert.key.host, alert.kind.kind())),
        ];
        records
            .into_iter()
            .flatten()
            .any(|at| *at >= alert.started_at)
    }

    /// The user attended to `key`'s session at `at`: withdraw both its kinds of alert that began by then. `at` can be
    /// in the past (a delayed signal), so an alert held since begun stays, and an earlier record never replaces a later
    /// one.
    fn note_aware(&mut self, key: &SessionKey, at: Instant) {
        self.held
            .retain(|(held, _), entry| held != key || entry.alert.started_at > at);
        let record = self.last_aware.entry(key.clone()).or_insert(at);
        *record = (*record).max(at);
        self.prune(at);
    }

    /// Leave a successor's held alert alone. Remember the withdrawal even then, in case the old alert is
    /// still in the queue and could otherwise take the successor's place. A switch can arrive out of order,
    /// so it must neither withdraw a later alert nor undo a later withdrawal.
    fn cancel(&mut self, key: &SessionKey, kind: Kind, agent: Option<String>, at: Instant) {
        let slot = (key.clone(), kind);
        if self
            .held
            .get(&slot)
            .is_some_and(|held| held.alert.agent_instance == agent && held.alert.started_at <= at)
        {
            self.held.remove(&slot);
        }
        let record = self
            .withdrawn
            .entry((key.clone(), kind, agent))
            .or_insert(at);
        *record = (*record).max(at);
        self.prune(at);
    }

    /// Withdraw the alerts of each kind in `kinds` for every session of `host`, at `now`.
    fn cancel_host(&mut self, host: HostId, kinds: &[Kind], now: Instant) {
        self.held
            .retain(|(key, kind), _| key.host != host || !kinds.contains(kind));
        for kind in kinds {
            self.hosts_withdrawn.insert((host, *kind), now);
        }
        self.prune(now);
    }

    /// Drop records older than [`RECORD_HORIZON`] once there are more than [`Self::prune_at`] of them, and move that
    /// threshold to twice what is left (never below [`RECORDS_PRUNE_AT`]), so a prune that frees little is not
    /// repeated on the next record.
    fn prune(&mut self, now: Instant) {
        if self.records() <= self.prune_at {
            return;
        }
        let fresh = |at: &Instant| now.saturating_duration_since(*at) < RECORD_HORIZON;
        self.last_aware.retain(|_, at| fresh(at));
        self.withdrawn.retain(|_, at| fresh(at));
        self.hosts_withdrawn.retain(|_, at| fresh(at));
        self.prune_at = RECORDS_PRUNE_AT.max(self.records() * 2);
    }

    /// How many withdrawal records are kept.
    fn records(&self) -> usize {
        self.last_aware.len() + self.withdrawn.len() + self.hosts_withdrawn.len()
    }

    /// When the earliest held alert is due, if any is held.
    fn next_due(&self) -> Option<Instant> {
        self.held.values().map(|held| held.due).min()
    }

    /// Take the earliest held alert, if it is due at `now`.
    ///
    /// Only one, even when more are due: an alert no longer in this map cannot be withdrawn, and sending one can take
    /// as long as [`SEND_TIMEOUT`]. The others stay here, still withdrawable, until the sender is ready for them
    /// (R-Q0EM9).
    fn take_due(&mut self, now: Instant) -> Option<Alert> {
        let (slot, _) = self
            .held
            .iter()
            .filter(|(_, held)| held.due <= now)
            .min_by_key(|(_, held)| held.due)?;
        let slot = slot.clone();
        self.held.remove(&slot).map(|held| held.alert)
    }
}

impl Alerts {
    /// Production uses a bounded no-redirect client. Test-built managers default
    /// offline; only tests that inject a loopback client can send anything.
    pub(crate) fn new(store: HelmStore) -> Self {
        #[cfg(not(test))]
        let client = client_builder()
            .build()
            // Without this line, a machine whose TLS setup cannot build a
            // client (no CA bundle, say) would only ever report the generic
            // "cannot make outbound connections" reason for every alert.
            .map_err(|error| tracing::warn!(%error, "the ntfy HTTP client could not be built"))
            .ok();
        #[cfg(test)]
        let client = None;
        Self::with_client(store, client)
    }

    /// Inject the outbound capability without touching process configuration.
    ///
    /// The one sender task does all of an alert's waiting: for an alert to arrive through the queue, or for the
    /// earliest held one to fall due, whichever comes first. Held alerts are only ever added by this task, so the time
    /// it sleeps until can only move later behind its back (an alert withdrawn meanwhile), never earlier; a wake for an
    /// alert no longer held finds nothing due and sleeps again.
    ///
    /// Each turn sends at most one alert. While more are due, the next turn's sleep ends at once and takes the next
    /// one, with the settings read again, so an alert withdrawn or a kind switched off during a slow send is respected
    /// (R-Q0EM9).
    pub(crate) fn with_client(store: HelmStore, client: Option<reqwest::Client>) -> Self {
        let (queue, mut receiver) = mpsc::channel::<Alert>(QUEUE_CAPACITY);
        let clock = LocalClock::new();
        let task_clock = clock.clone();
        let attention = Arc::new(Mutex::new(Attention::default()));
        let task_attention = Arc::clone(&attention);
        let task_store = store.clone();
        let task_client = client.clone();
        #[cfg(test)]
        let (taken_tx, taken) = tokio::sync::watch::channel(0_u64);
        let task = tokio::spawn(async move {
            let mut window = RateWindow::new(Instant::now());
            loop {
                let due = task_attention
                    .lock()
                    .expect("ntfy attention poisoned")
                    .next_due();
                // Whether this turn took an alert from the queue, which the test counter counts once it is decided.
                let (ready, from_queue) = tokio::select! {
                    received = receiver.recv() => {
                        let Some(alert) = received else {
                            break;
                        };
                        (admit(alert, &task_store, &task_attention).await, true)
                    }
                    () = sleep_until_due(due) => {
                        let ready = task_attention
                            .lock()
                            .expect("ntfy attention poisoned")
                            .take_due(Instant::now());
                        let Some(ready) = ready else {
                            continue;
                        };
                        // Read again for every alert: the switches may have changed while it was held, or while the
                        // one before it was being sent.
                        let Some(config) = read_config(&task_store).await else {
                            continue;
                        };
                        (Some((ready, config)), false)
                    }
                };
                if let Some((alert, config)) = ready {
                    if alert.kind.sends(&config.settings) {
                        deliver(
                            alert,
                            &config,
                            &task_store,
                            task_client.as_ref(),
                            &mut window,
                            task_clock.hour(),
                        )
                        .await;
                    } else {
                        tracing::debug!(
                            "this kind of ntfy alert was turned off while it was held; dropping it"
                        );
                    }
                }
                #[cfg(test)]
                if from_queue {
                    taken_tx.send_modify(|taken| *taken += 1);
                }
                #[cfg(not(test))]
                let _ = from_queue;
            }
        });
        Self(Arc::new(Inner {
            store,
            client,
            queue,
            attention,
            clock,
            #[cfg(test)]
            taken,
            task,
        }))
    }

    /// Queue the waiting alert for `settled`, the spell [`Policy::observe`] settled for a session of `host`. A
    /// synchronous try-send keeps network and queue waits out of host refresh.
    pub(crate) fn enqueue(&self, host: HostId, settled: Settled) {
        self.send(Alert {
            key: SessionKey::new(host, settled.id),
            agent_instance: settled.agent_instance,
            title: clean_text(&settled.title),
            kind: AlertKind::Waiting,
            started_at: settled.since,
        });
    }

    /// Queue an alert that the agent in `key`'s session, titled `title`, says it is blocked, for `reason` (already
    /// cleaned and capped by the caller). `reported` is its start, read before the session was marked: from the
    /// moment the mark can reach a client, a switch to the session, or the mark's clear, must withdraw the alert. The
    /// sender drops it unless blocked alerts are on.
    pub(crate) fn enqueue_blocked(
        &self,
        key: SessionKey,
        agent_instance: Option<String>,
        title: String,
        reason: String,
        reported: Instant,
    ) {
        self.send(Alert {
            key,
            agent_instance,
            title: clean_text(&title),
            kind: AlertKind::Blocked { reason },
            started_at: reported,
        });
    }

    /// Withdraw held or queued alerts that began by the time the user acted. A switch names the agent
    /// the app showed. Its successor may already have reported a block or started waiting before the
    /// request arrived. Pane interactions and terminal input count for the session as a whole, including
    /// input to a shell tab that has no agent of its own.
    ///
    /// Called on every counted terminal input frame, so it never waits: it takes a lock, touches two maps, and now and
    /// then prunes the withdrawal records, a scan of all of them that the threshold in [`Attention::prune`] keeps
    /// rare.
    pub(crate) fn note_attention(
        &self,
        key: &SessionKey,
        target: farhelm_proto::AgentTarget,
        at: Instant,
    ) {
        let mut attention = self.attention();
        match target {
            farhelm_proto::AgentTarget::Unchecked => attention.note_aware(key, at),
            farhelm_proto::AgentTarget::Exact(agent) => {
                attention.cancel(key, Kind::Waiting, agent.clone(), at);
                attention.cancel(key, Kind::Blocked, agent, at);
            }
        }
    }

    /// Withdraw this agent's waiting alert, held or still queued, when the agent leaves Waiting or the listing.
    pub(crate) fn cancel_waiting(&self, key: &SessionKey, agent: Option<String>) {
        self.attention()
            .cancel(key, Kind::Waiting, agent, Instant::now());
    }

    /// Withdraw the blocked alerts, held or still queued, of `keys`, whose blocked marks were just cleared
    /// (`attention::cleared_marks`).
    pub(crate) fn cancel_blocked(&self, keys: &[(SessionKey, Option<String>)]) {
        let now = Instant::now();
        let mut attention = self.attention();
        for (key, agent) in keys {
            attention.cancel(key, Kind::Blocked, agent.clone(), now);
        }
    }

    /// Withdraw the waiting alerts, held or still queued, of `host`'s sessions: its connection ended, and the waiting
    /// policy that would have ended their spells went with it. Blocked alerts stay: a blocked mark is durable, and the
    /// reconnected refresh clears it (withdrawing its alert) only if the session is really over. Its next
    /// connection's alerts start after this and are unaffected.
    pub(crate) fn cancel_host_waiting(&self, host: HostId) {
        self.attention()
            .cancel_host(host, &[Kind::Waiting], Instant::now());
    }

    /// Withdraw every alert, held or still queued, of `host`'s sessions: its entry was removed, and its sessions and
    /// marks with it.
    pub(crate) fn cancel_host(&self, host: HostId) {
        self.attention()
            .cancel_host(host, &[Kind::Waiting, Kind::Blocked], Instant::now());
    }

    fn attention(&self) -> std::sync::MutexGuard<'_, Attention> {
        self.0.attention.lock().expect("ntfy attention poisoned")
    }

    /// Try-send one alert, dropping it with a warning when the queue is full or gone.
    fn send(&self, alert: Alert) {
        if self.0.queue.try_send(alert).is_err() {
            tracing::warn!("ntfy alert queue unavailable or full; dropping alert");
        }
    }

    /// Load the saved secret only inside the helm. A disabled switch does not
    /// prevent an explicit test, which is how users verify before enabling.
    ///
    /// The test goes out at the priority alerts would have now, inside quiet
    /// hours too, and says which ([`Settings::test_outcome`]); quiet hours that
    /// silence alerts do not silence it, so the connection can be checked then.
    async fn test(&self) -> Result<TestOutcome, String> {
        let config = self
            .0
            .store
            .ntfy_config()
            .await
            .map_err(|_| "could not read ntfy alert settings")?;
        let outcome = config.settings.test_outcome(self.0.clock.hour());
        post(
            self.0.client.as_ref(),
            &config,
            outcome.priority,
            Outgoing::Test,
        )
        .await?;
        Ok(outcome)
    }

    /// Make the local hour quiet hours read `hour` from now on, for this sender and its Send test.
    #[cfg(test)]
    pub(crate) fn set_local_hour_for_test(&self, hour: u8) {
        self.0
            .clock
            .hour
            .store(hour, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Decide what happens to an alert the sender just took from the queue, under the settings stored now: `Some` with
/// those settings to send it at once, or `None` when it was dropped or is now held ([`Attention::admit`]).
async fn admit(
    alert: Alert,
    store: &HelmStore,
    attention: &Mutex<Attention>,
) -> Option<(Alert, Config)> {
    let config = read_config(store).await?;
    // The policy stops tracking spells once alerts are off, but an alert queued just before a save turned them off
    // still lands here, and a blocked alert is queued whatever the switches say.
    if !alert.kind.sends(&config.settings) {
        tracing::debug!("this kind of ntfy alert is off; dropping a queued alert");
        return None;
    }
    let grace = Duration::from_secs(u64::from(config.settings.grace_period_secs));
    let admitted =
        attention
            .lock()
            .expect("ntfy attention poisoned")
            .admit(alert, Instant::now(), grace);
    admitted.map(|alert| (alert, config))
}

/// Sleep until `due`, or forever when nothing is held, for the sender task's `select!`. A `due` already past ends the
/// sleep at once, which is how the sender goes on to the next of several due alerts.
async fn sleep_until_due(due: Option<Instant>) {
    match due {
        Some(due) => tokio::time::sleep_until(due).await,
        None => std::future::pending().await,
    }
}

/// A failed read drops this alert. The store logs the cause for all callers.
async fn read_config(store: &HelmStore) -> Option<Config> {
    match store.ntfy_config().await {
        Ok(config) => Some(config),
        Err(_) => {
            tracing::warn!("could not read ntfy alert settings; dropping alert");
            None
        }
    }
}

/// Send one alert under the fleet-wide rate window, naming its host as the registry names it now, at the priority
/// quiet hours give it at `local_hour`. An alert that quiet hours silence is dropped before the rate window counts it,
/// so it neither takes a slot nor adds to the "and N more" count, which is about the rate cap alone.
async fn deliver(
    alert: Alert,
    config: &Config,
    store: &HelmStore,
    client: Option<&reqwest::Client>,
    window: &mut RateWindow,
    local_hour: u8,
) {
    let Some(priority) = config.settings.effective_priority(local_hour) else {
        tracing::debug!("quiet hours send no ntfy alerts now; dropping alert");
        return;
    };
    let Some(dropped) = window.admit(Instant::now()) else {
        return;
    };
    let host = match store.list_hosts().await {
        Ok(hosts) => hosts.into_iter().find(|host| host.id == alert.key.host),
        Err(error) => {
            crate::store::warn_storage("could not read ntfy alert host; dropping alert", &error);
            return;
        }
    };
    let Some(host) = host else {
        tracing::debug!("ntfy alert's host is gone; dropping alert");
        return;
    };
    let name = host.display_name();
    let mut body = alert.kind.body(&alert.title, &clean_text(&name));
    if dropped > 0 {
        body.push_str(&format!(" (and {dropped} more)"));
    }
    match post(
        client,
        config,
        priority,
        Outgoing::Alert {
            body,
            title: &alert.title,
        },
    )
    .await
    {
        Ok(()) => tracing::info!("ntfy alert sent"),
        Err(reason) => log_alert_failure(&reason),
    }
}

/// Alert failures go straight to the log. Send test leaves this escaping to Settings (R-KWMXF).
fn log_alert_failure(reason: &str) {
    tracing::warn!(reason = %farhelm_proto::text::escaped(reason), "ntfy alert failed; dropping alert");
}

/// No redirects or retries: a configured endpoint cannot forward a token or
/// session title elsewhere, and one failed alert remains one failed attempt.
pub(crate) fn client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .timeout(SEND_TIMEOUT)
        .retry(reqwest::retry::never())
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("farhelm/", env!("CARGO_PKG_VERSION")))
}

/// Only a Send test refusal can go straight to Settings. An alert's failure
/// goes to the log, where even a server echo of the title is private (R-C4SMG).
enum Outgoing<'a> {
    Test,
    Alert { body: String, title: &'a str },
}

/// Send once. The server may echo the alert, so a background HTTP failure
/// gets just the status. Only a test has a user waiting for advice in Settings.
async fn post(
    client: Option<&reqwest::Client>,
    config: &Config,
    priority: Priority,
    outgoing: Outgoing<'_>,
) -> Result<(), String> {
    if config.settings.topic.is_empty() {
        return Err("save a topic before sending a test".into());
    }
    let client = client.ok_or("this helm cannot make outbound connections")?;
    let test = matches!(outgoing, Outgoing::Test);
    let (body, title) = match outgoing {
        Outgoing::Test => ("Farhelm ntfy alerts are working".into(), None),
        Outgoing::Alert { body, title } => (body, Some(title)),
    };
    let url = format!("{}/{}", config.settings.server_url, config.settings.topic);
    let mut request = client
        .post(url)
        .header("Title", "Farhelm")
        .header("Priority", priority.header())
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(body);
    if let Some(token) = &config.token {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|error| transport(error, config, title))?;
    if response.status().is_success() {
        return Ok(());
    }
    let code = response.status().as_u16();
    let mut reason = match (test, code) {
        (true, 300..=399) => format!(
            "The ntfy server redirected the request (HTTP {code}). Farhelm does not follow redirects. \
             Check the server URL. You may need https:// instead of http://."
        ),
        (true, 401 | 403) => format!(
            "The ntfy server rejected the alert (HTTP {code}). Check the access token and topic."
        ),
        (true, 404) => {
            "The ntfy server returned Not Found (HTTP 404). Check the server URL.".into()
        }
        (true, 429) => {
            "The ntfy server is rate-limiting requests (HTTP 429). Wait and try again.".into()
        }
        _ => format!("The ntfy server refused the alert (HTTP {code})"),
    };
    if test {
        let detail = test_refusal(response, config).await;
        if !detail.is_empty() {
            reason.push_str(if reason.ends_with('.') {
                " Details: "
            } else {
                ": "
            });
            reason.push_str(&detail);
        }
    }
    Err(reason)
}

/// The request URL includes the topic. Remove it before rendering the
/// cause chain, which carries the DNS, TLS or socket error.
fn transport(error: reqwest::Error, config: &Config, title: Option<&str>) -> String {
    let summary = if error.is_timeout() {
        "The ntfy server did not answer in time"
    } else {
        "The ntfy server could not be reached"
    };
    let detail = transport_cause(error, config, title);
    format!("{summary}: {detail}")
}

/// Once the server has answered, only the cause belongs beside the status.
/// A read timeout at that point says nothing about reachability.
/// Keep the masked cause unescaped for the log or the app to escape once (R-KWMXF, R-07RYQ).
fn transport_cause(error: reqwest::Error, config: &Config, title: Option<&str>) -> String {
    let cause = anyhow::Error::new(error.without_url());
    diagnostic(&format!("{cause:#}"), config, title)
}

const MAX_DETAIL_CHARS: usize = 512;

/// Only Send test gets a reply excerpt. Skip redirects and HTML without reading the body.
/// The extra bytes let us recognize a whole token (4096 ASCII bytes, R-7YYNM) starting
/// anywhere in the first 512 scalars of a plain reply, even across a chunk boundary.
async fn test_refusal(mut response: reqwest::Response, config: &Config) -> String {
    const LIMIT: usize = MAX_DETAIL_CHARS * 4 + 4096;
    if response.status().is_redirection()
        || response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .is_some_and(|mime| {
                mime.trim().eq_ignore_ascii_case("text/html")
                    || mime.trim().eq_ignore_ascii_case("application/xhtml+xml")
            })
    {
        return String::new();
    }
    let mut bytes = Vec::new();
    while bytes.len() < LIMIT {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                bytes.extend_from_slice(&chunk[..chunk.len().min(LIMIT - bytes.len())])
            }
            Ok(None) => break,
            // An interrupted echo may contain only a prefix of the token.
            Err(error) => return transport_cause(error, config, None),
        }
    }
    let body = String::from_utf8_lossy(&bytes);
    let json = serde_json::from_str::<serde_json::Value>(&body).ok();
    let source = json
        .as_ref()
        .and_then(|value| value.get("error")?.as_str())
        .unwrap_or(&body);
    // Collapsing first could bring the start of a token cut off by LIMIT into view.
    // Keep non-ASCII invisible characters for the app to spell out (R-07RYQ).
    diagnostic(source, config, None)
        .split_ascii_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Check for matches against the original text at every position. Replacing
/// one secret at a time can expose part of the next when they overlap.
/// Limit the source window first, with lookahead into all of `raw`, then cap again
/// since a mask can be longer than the secret. Both counts precede escaping (R-KWMXF).
fn diagnostic(raw: &str, config: &Config, title: Option<&str>) -> String {
    let secrets = [
        config.token.as_deref().unwrap_or_default(),
        &config.settings.topic,
        title.unwrap_or_default(),
    ];
    let mut masked = String::new();
    let mut hidden_until = 0;
    for (at, ch) in raw.char_indices().take(MAX_DETAIL_CHARS) {
        for secret in secrets {
            if !secret.is_empty() && raw[at..].starts_with(secret) {
                if at >= hidden_until {
                    masked.push_str("[redacted]");
                }
                hidden_until = hidden_until.max(at + secret.len());
            }
        }
        if at >= hidden_until {
            masked.push(ch);
        }
    }
    masked.chars().take(MAX_DETAIL_CHARS).collect()
}

/// GET never serializes the stored token, including after a replacement.
pub(crate) async fn get(State(state): State<Arc<AppState>>) -> Response {
    match state.store.ntfy_config().await {
        Ok(config) => axum::Json(config.settings).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not read ntfy alert settings",
        )
            .into_response(),
    }
}

/// Reject malformed JSON with our fixed body: serde/axum's usual diagnostic can
/// quote a submitted string, which is unsafe for a secret-bearing request.
pub(crate) async fn put(
    State(state): State<Arc<AppState>>,
    body: Result<axum::Json<SaveSettings>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Ok(axum::Json(save)) = body else {
        return (StatusCode::BAD_REQUEST, "invalid ntfy alert settings").into_response();
    };
    match state.store.save_ntfy_config_noting_switch_on(save).await {
        Ok((settings, switched_on)) => {
            // The first listing after waiting alerts come on is each host's
            // fresh baseline, so take it now rather than at the next backstop
            // poll: a session that started waiting in between would be
            // baselined and miss its alert.
            if switched_on {
                state.manager.refresh_all_now();
            }
            axum::Json(settings).into_response()
        }
        Err(SaveError::Invalid(reason)) => (StatusCode::BAD_REQUEST, reason).into_response(),
        Err(SaveError::Storage) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not save ntfy alert settings",
        )
            .into_response(),
    }
}

/// One user-initiated send waits under the short HTTP timeout, independently of
/// background work. A client going away does not retract its accepted request.
/// The authenticated router owns the saved-settings read and the send together.
/// A sent test answers with what it did ([`TestOutcome`]), so the form can say
/// which priority it went at and whether quiet hours decided that.
pub(crate) async fn test(State(state): State<Arc<AppState>>) -> Response {
    match state.ntfy.test().await {
        Ok(outcome) => axum::Json(outcome).into_response(),
        Err(reason) => (StatusCode::BAD_GATEWAY, reason).into_response(),
    }
}

/// Validation and storage refusals stay distinct without retaining secret data
/// in error payloads. The route uses only these fixed messages.
pub(crate) enum SaveError {
    Invalid(&'static str),
    Storage,
}

/// Whether the stored configuration sends waiting alerts, read straight from a
/// connection inside a [`HelmStore`] open's blocking task, to seed its cache. A
/// database without the table yet (an older schema an offline open accepts)
/// sends none; any other failure is an error for [`seed_waiting_alerts`].
pub(crate) fn sends_waiting_alerts_in(conn: &rusqlite::Connection) -> anyhow::Result<bool> {
    let table: bool = conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'ntfy_alerts'",
        [],
        |row| row.get(0),
    )?;
    if !table {
        return Ok(false);
    }
    let json: String = conn.query_row(
        "SELECT config FROM ntfy_alerts WHERE singleton = 1",
        [],
        |row| row.get(0),
    )?;
    Ok(Config::from_storage(&json)?.settings.sends_waiting_alerts())
}

/// [`sends_waiting_alerts_in`] for every store open: a failure is logged and
/// counts as off. A row this build cannot read (one a newer build wrote, say)
/// costs the waiting alerts, as it always cost every ntfy alert, and must not
/// stop the helm from starting; saving the settings again replaces it.
pub(crate) fn seed_waiting_alerts(conn: &rusqlite::Connection) -> bool {
    sends_waiting_alerts_in(conn).unwrap_or_else(|error| {
        crate::store::warn_storage(
            "could not read whether ntfy waiting alerts are on; treating them as off",
            &error,
        );
        false
    })
}

impl HelmStore {
    /// Launches, background sends and Settings share this read. Discard
    /// decoder text here since a caller can log the returned error and
    /// the JSON contains both the token and the topic.
    pub(crate) async fn ntfy_config(&self) -> anyhow::Result<Config> {
        self.conn()
            .call("ntfy settings read", |conn| {
                let json: String = conn.query_row(
                    "SELECT config FROM ntfy_alerts WHERE singleton = 1",
                    [],
                    |row| row.get(0),
                )?;
                Config::from_storage(&json)
            })
            .await
            .inspect_err(|error| {
                crate::store::warn_storage("could not read ntfy alert settings", error)
            })
    }

    /// Test convenience wrapper over [`Self::save_ntfy_config_noting_switch_on`]
    /// when a test does not inspect whether waiting alerts turned on.
    #[cfg(test)]
    pub(crate) async fn save_ntfy_config(&self, save: SaveSettings) -> Result<Settings, SaveError> {
        self.save_ntfy_config_noting_switch_on(save)
            .await
            .map(|(settings, _)| settings)
    }

    /// Bind token preservation to the stored server inside one database operation,
    /// also saying whether this save is the one that turned waiting alerts on.
    /// A stale client supplies no secret, so its origin change must clear the
    /// current token even if that token was saved after the form loaded.
    ///
    /// The store's cache of whether waiting alerts go out
    /// ([`HelmStore::waiting_alerts_enabled`]) is swapped inside the same
    /// database call, where saves are serialized. Two saves racing each other
    /// leave the cache agreeing with whichever row the database kept, and
    /// exactly the save applied last over an "off" sees the switch; a read of
    /// the cache before the save could miss an off-then-on pair and skip the
    /// refresh that takes the new baseline.
    pub(crate) async fn save_ntfy_config_noting_switch_on(
        &self,
        save: SaveSettings,
    ) -> Result<(Settings, bool), SaveError> {
        let waiting = self.ntfy_waiting_cache();
        let result = self
            .conn()
            .call("ntfy settings save", move |conn| {
                let previous: String = conn.query_row(
                    "SELECT config FROM ntfy_alerts WHERE singleton = 1",
                    [],
                    |row| row.get(0),
                )?;
                let config = match Config::saved(Config::from_storage(&previous)?, save) {
                    Ok(config) => config,
                    Err(reason) => return Ok(Err(reason)),
                };
                conn.execute(
                    "UPDATE ntfy_alerts SET config = ?1 WHERE singleton = 1",
                    [serde_json::to_string(&config)?],
                )?;
                let now_on = config.settings.sends_waiting_alerts();
                let was_on = waiting.swap(now_on, std::sync::atomic::Ordering::Relaxed);
                Ok(Ok((config.settings, now_on && !was_on)))
            })
            .await
            .map_err(|error| {
                crate::store::warn_storage("could not save ntfy alert settings", &error);
                SaveError::Storage
            })?;
        result.map_err(SaveError::Invalid)
    }
}

#[cfg(test)]
#[path = "ntfy_tests.rs"]
mod tests;
