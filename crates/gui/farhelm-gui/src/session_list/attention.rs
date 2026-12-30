//! The Hosts attention list: the hosts that need something, one row each, in the list's column above its heading, so a
//! problem, a run going on or an update is visible without opening Hosts.
//!
//! CONTRACT/hosts-ui.md (the attention list's rules), and its place: below the app bar and above the session list's
//! title and status filter, absent when nothing needs attention and while Hosts is open (R-BTJAS, R-6SPBZ). Ported from
//! the old app's `hosts/attention_list.rs` (`classify`, `problem_words`, `layout_key`, `HostAttentionList`,
//! `AttentionHostRow`), `hosts/updates.rs` (`UpdateDismissal`), the attention parts of `list/view.rs` (dismissal,
//! Details, the menu-retirement key, the placement) and the stylesheet's `.host-attention-*` rules, at reference commit
//! `24bc0580`. Here's the TLDR of its rules:
//!
//! - **One row per host** ([`classify`]): SSH sign-in takes precedence so the user can answer a
//!   pending question even while setup is under way. Otherwise work going on (a setup, Update or uninstall run, or its
//!   requests out) over a required update, over a problem, over an optional update (R-2CZJV). A host whose Update loses
//!   its connection stays one working row, and a skewed host keeps its required Update beside undelivered credentials,
//!   which it cannot take until it is updated, or a setup, Update or uninstall warning (R-2CZJV, R-X9NQB).
//!   Rows are grouped problems, then working hosts, then updates, each group in the registry's order (the rail's order;
//!   a host a session owns has no avatar but keeps its row, as R-PQK43 has the attention area keep ordinary
//!   diagnostics and controls for it). Every fact is [`crate::hosts::status`]'s, read per frame: the update badge's
//!   test, the work going on, and the setup, Update or uninstall warning.
//! - **Problem rows** ([`problem_words`]) say what is wrong and offer Details; **working rows** say "Setting up",
//!   "Updating" or "Uninstalling" and the current step (or "Deleting" for an environment being destroyed, below),
//!   over a progress bar, with no button; **update rows** offer Update with the host's name for assistive technology.
//!   A required update says sessions stay unreachable until it is updated. Details, or a press anywhere on a row
//!   outside its button, shows Hosts through
//!   [`SessionList::show_hosts`] (which acknowledges failures) and asks the panel to bring that host's row
//!   into view with its menu toggle focused ([`crate::hosts::HostsPanel::reveal`]); the session filter stays as it is.
//! - **The header** counts the rows ("N hosts need attention") and offers Update all only while more than one row
//!   offers Update, Always update while "Update remote hosts automatically" reads off and some row offers Update, and
//!   the close control while some row is an optional update. Each acts on exactly the hosts drawn
//!   ([`crate::hosts::update::start_all`], [`crate::hosts::status::always_update`]). Always update's failed save shows
//!   under the header with its Try again ([`crate::hosts::status::auto_update_failed`]), and never keeps an otherwise
//!   empty list visible.
//! - **Dismissal** ([`Dismissal`]) hides the optional update rows only, until a host outside the set of hosts with an
//!   update at the dismissal gains one, which forgets the dismissal for good. It belongs to the UI session, so a reset
//!   shows the reminders again.
//! - **While a session launch is in flight**, Update, Update all and Always update are drawn unavailable, still
//!   focusable, with "Wait for the pending launch to finish" as their hover help and description, and a press sends
//!   nothing ([`Shown::launch_pending`]). An Update would be refused then anyway ([`crate::hosts::update`]), and its
//!   reason goes to the Hosts panel's line, which is not drawn while this list is. The old app queued such an Update
//!   until the launch was done; the port refuses it visibly instead (decided by the area's owner). Sign in waits the
//!   same way, and for other work on its host too, but Answer does not ([`crate::sign_in`], R-9ZQ3Y).
//! - **Menus below the list.** A change of what the list draws moves everything under it, so it closes the rows' menus
//!   and the marked menu ([`SessionList::attention_moved`]): rows coming or going, their visible words, and the
//!   header's buttons or failure line appearing or going ([`LayoutKey`]). A run's step and step count are not in the
//!   key: they repaint inside a row whose height never changes, so a progress tick keeps an open menu open.
//! - **The working row's hover** is the host progress card ([`crate::hosts::progress_card`]), beside the sidebar,
//!   made only while it shows; before the run's steps arrive the row has its plain hover help. The whole row is the one
//!   control that carries it, so moving within the row keeps one card.
//!
//! The rows scroll inside the list, which is at most 280 pixels or 45% of the column high (the old `max-height:
//! min(280px, 45%)`), so many hosts never push the sessions away; the body is a focus coordinator scroll region, so
//! Tab onto a row below its fold scrolls it into view.
//!
//! NOTE: Deviations from the old list. The old dismissal also ended when the helm's build changed; the UI channel
//! reports no helm build (the desktop app runs the helm it embeds), so a dismissal lasts its UI session instead, and a
//! helm restarted on another build starts a new UI session anyway. A row's open control fills the row up to its button
//! and draws the list rows' hover fill, where the old one had no fill. The update actions wait visibly for a launch in
//! flight (above), where the old ones queued the Update. A session-owned environment uses the Hosts row label,
//! so following Details leads to a row with the same name.
//!
//! Keyboard focus on a working row's open control shows the same card (R-S21X7), since the layer manager shows a
//! control's help on keyboard focus as well as on hover, beside the sidebar where the help sits there.
//!
//! **Sandbox and container hosts** get rows of their own, ported from the same `classify` and `problem_words`. This
//! list is how a user finds a stuck environment, since a host a session owns has no rail avatar to warn them:
//!
//! - An environment being destroyed (`Deleting` with no failure: a sealed environment, or one deleted from Hosts) is a
//!   working row, "Deleting", with an empty bar, no button and always the plain hover help (it never has a run, so
//!   never a progress card). As a reason it ranks after live work and above any problem, so a warned or
//!   credential-less machine that is going away is still only "Deleting"; it is drawn in the working group.
//! - A failed deletion shows the provider's reason on a wrapping line under "Delete failed" (R-4S0RT). A blank
//!   reason leaves just the state. A stopped environment reads "Stopped" and a failed resume "Resume failed".
//!   Routine suspension, resumption and startup need no row (R-9Z36J).
//! - On ordinary SSH hosts too, "Credentials not delivered" ([`HostView::credential_warning`]) and "Tunnels failed"
//!   ([`phase::tunnel_warning`]) follow the phase's words before the run warnings. The Hosts row, the rail
//!   and this list all ignore stale tunnel failures once the host disconnects.
//!
//! These rows offer Details like every problem row, and nothing else: the old list never had an inline Retry or Resume.
//! Hosts offers Retry for a failed deletion, in the host's menu (`hosts/remedies.rs`).
//!
//! Details on a "Resume failed" or "Stopped" row takes the user to Hosts, whose menu offers Resume when the host's
//! phase permits it. The open session's status card can offer Resume too.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use farhelm_proto::ui_channel::{HostStateView, HostView, SshConnectionPurpose, SshQuestion};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, AnyView, App, AppContext as _, Context, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Role, ScrollHandle, SharedString, StatefulInteractiveElement,
    Styled, WeakEntity, Window, div, px, relative,
};

use super::SessionList;
use super::host_rail::identity;
use super::menu::{LAUNCH_PENDING, waiting_for_launch};
use crate::assets::Icon;
use crate::components::{Button, HoverHelp, IconButton, ListRow, Tier};
use crate::focus::{self, Mark};
use crate::host_text::{self, HostSentence, HostText};
use crate::hosts::identity::{attention_name_among, host_mark, phase, row_name};
use crate::hosts::offers::runs_newer_version;
use crate::hosts::status::{self, HostStatus, Steps, Urgency, Warnings, host_status};
use crate::hosts::{progress_card, update};
use crate::theme::{self, Palette, metrics};
use crate::{layers, session, sign_in};

/// `.host-attention-list`'s `max-height: min(280px, 45%)`: the list's cap, in pixels and as a share of the column.
const MAX_HEIGHT: f32 = 280.;
const MAX_SHARE: f32 = 0.45;

/// `.host-attention-list`'s margin above and at its sides.
const MARGIN: f32 = 8.;

/// `.host-attention-header`'s padding and the gap between its parts.
const HEADER_PAD: f32 = 8.;
const HEADER_GAP: f32 = 6.;

/// `.host-attention-list`'s `line-height: 1.4` at its 12 pixels.
const LINE_HEIGHT: f32 = 16.8;

/// `.host-attention-open .host-kind-icon`: the mark's size, the pixel it sits down from the name's top, and its gap to
/// the words.
const MARK: f32 = 16.;
const MARK_DROP: f32 = 1.;
const MARK_GAP: f32 = 6.;

/// `.host-attention-row`'s right padding, which the open control leaves to the row's button and the bar.
const ROW_PAD_RIGHT: f32 = 8.;

/// `.host-attention-progress`'s height.
const BAR_HEIGHT: f32 = 5.;

/// The progress card's width (`.farhelm-tooltip[data-kind="card"]`).
const CARD_WIDTH: f32 = 310.;

/// What a required update row says under its state, the old `.host-attention-required` words.
const REQUIRED: &str = "Sessions stay unreachable until this host is updated.";

// ---- Which hosts need attention -------------------------------------------------------------------------------------

/// Why a host has a row. A pending SSH question is actionable regardless of the host's ordinary phase. See [`classify`]'s precedence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Something is wrong that Details shows (the phase's own trouble, an environment's undelivered credentials or
    /// failed forwards, or an unacknowledged setup, Update or uninstall warning).
    Problem,
    /// An SSH question or a sign-in that needs an explicit retry.
    SignIn(sign_in::Status),
    /// A setup, Update or uninstall is going on, or the host's sandbox or container is being destroyed.
    Working,
    /// The host has an update by the rail badge's test; `required` when its sessions cannot be reached until then.
    Update { required: bool },
}

impl Kind {
    /// The group's place in the list: problems, then working hosts, then updates.
    fn group(self) -> u8 {
        match self {
            Kind::SignIn(_) | Kind::Problem => 0,
            Kind::Working => 1,
            Kind::Update { .. } => 2,
        }
    }
}

/// The facts that turn an attention row into a call to act. A key is independent of the row's wording, so
/// changes in attempt detail or host naming cannot replay a cue for the same problem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum CueReason {
    Question,
    RetrySignIn,
    Identity,
    SetupOrUpdateFailed,
    FinishedWithWarning,
    UninstallFailed,
    UninstallUnknown,
}

/// One host can have several unseen results. Each gets its own arrival even if the edge is already amber.
fn warning_reasons(warnings: Warnings) -> impl Iterator<Item = CueReason> {
    [
        warnings
            .uninstall_failed
            .then_some(CueReason::UninstallFailed),
        warnings
            .uninstall_unknown
            .then_some(CueReason::UninstallUnknown),
        warnings
            .setup_or_update
            .then_some(CueReason::SetupOrUpdateFailed),
        warnings.persisted.map(|_| CueReason::FinishedWithWarning),
    ]
    .into_iter()
    .flatten()
}

/// One host's row as one frame draws it: a snapshot, never looked up again when a button is pressed.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub(super) host: HostView,
    /// Even a host without a row can change this name. Draw and compare
    /// the same label from this frame's complete registry (R-M37S7).
    name: HostSentence,
    pub(super) kind: Kind,
    /// The state, as the row's second line says it before any step: a working row's verb, a problem's words, or
    /// "Update available" / "Update required".
    pub(super) words: String,
    /// Only the "Delete failed" problem row gets the provider's explanation. Keep it separate from the app's
    /// words so the row can wrap it in full and the hover and accessible name can isolate it.
    pub(super) delete_failure: Option<HostText>,
    /// A working row's run, once a run shows; `None` while only its requests are out (an empty bar) and on other rows.
    pub(super) steps: Option<Steps>,
    cue: Option<CueReason>,
    /// Each warning has its own lifetime even when another problem shares the row and its amber edge.
    warnings: Warnings,
}

/// The rows for `hosts` (each with what [`crate::hosts::status`] reads about it, in the registry's order), grouped and
/// in order, with the optional update rows left out while `dismissed`. A host appears once, for the first applicable
/// reason among sign-in, work going on, a required update, a problem and an optional update (R-2CZJV).
///
/// Only a host in protocol skew with the lower protocol has a required update. A new reason for
/// [`crate::hosts::update::urgency`] to return `Required` must be weighed against the problems here. The only problems
/// such a host can also have are undelivered credentials and setup, Update or uninstall warnings ([`phase_problem`]
/// gives the skew itself no words then). The required update outranks them as the host cannot reconnect until updated
/// (R-JPHQX, R-X9NQB). An environment being destroyed counts as work going on: as a reason it ranks after a live run
/// and above a problem, as the old `classify` ranked it, and its row is drawn in the working group. Pure, so the rules
/// are tested without a window.
pub(super) fn classify<'a>(
    hosts: impl IntoIterator<Item = (&'a HostView, &'a HostStatus)> + Clone,
    dismissed: bool,
) -> Vec<Row> {
    let mut rows: Vec<Row> = hosts
        .clone()
        .into_iter()
        .filter_map(|(host, status)| {
            let mut delete_failure = None;
            let (kind, words, steps, cue) = if let Some(sign_in) = status.sign_in {
                // A live question takes precedence over the previous attempt.
                // Keep the outcome in the words used for layout, help and speech.
                let mut words = sign_in.words().to_owned();
                if sign_in == sign_in::Status::Needed
                    && let Some(outcome) = sign_in::outcome_words(host)
                {
                    words.push_str(" — ");
                    // The accessible name continues with an action or a warning.
                    words.push_str(outcome.trim_end_matches('.'));
                }
                (
                    Kind::SignIn(sign_in),
                    words,
                    None,
                    Some(match sign_in {
                        sign_in::Status::Waiting => CueReason::Question,
                        sign_in::Status::Needed => CueReason::RetrySignIn,
                    }),
                )
            } else if let Some(live) = &status.live {
                (
                    Kind::Working,
                    live.activity.verb().to_owned(),
                    live.steps.clone(),
                    None,
                )
            } else if matches!(host.state, HostStateView::Deleting { failure: None }) {
                // The destruction has no steps to show, so the bar stays empty, as the old row's did.
                (Kind::Working, "Deleting".to_owned(), None, None)
            } else if status.update == Some(Urgency::Required) {
                (
                    Kind::Update { required: true },
                    "Update required".to_owned(),
                    None,
                    None,
                )
            } else if let Some((words, reason)) = problem(host, status) {
                if let HostStateView::Deleting {
                    failure: Some(message),
                } = &host.state
                    && !message.trim().is_empty()
                {
                    delete_failure = Some(HostText::from_host(message.as_str()));
                }
                (Kind::Problem, words, None, reason)
            } else {
                // Only an optional update is left, and the user may have closed those reminders.
                if status.update.is_none() || dismissed {
                    return None;
                }
                (
                    Kind::Update { required: false },
                    "Update available".to_owned(),
                    None,
                    None,
                )
            };
            Some(Row {
                host: host.clone(),
                name: attention_name_among(host, hosts.clone().into_iter().map(|(entry, _)| entry)),
                kind,
                words,
                delete_failure,
                steps,
                cue,
                // Live progress, a sign-in or a required update owns the visible text. The edge and accessible name
                // also report the unresolved warning.
                warnings: status.warnings,
            })
        })
        .collect();
    // A stable sort keeps the registry's order inside each group, optional and required updates mixed as listed.
    rows.sort_by_key(|row| row.kind.group());
    rows
}

/// What is wrong with `host`, or `None` when nothing is (R-JPHQX): its phase's words for a phase that waits for someone
/// ("Unreachable, retrying", "Identity mismatch", "Managed by another Farhelm", "Identity unverified", "Duplicate",
/// "Disconnected" for a retired one, and a needed sign-in's), a protocol skew where the host is the newer side ("Host
/// is on a newer version — update Farhelm") or has no Update on offer to fix it, an environment's trouble ("Stopped",
/// "Delete failed", "Resume failed"), then "Credentials not delivered" for any host whose Farhelm-managed credentials
/// were not delivered (an ordinary SSH host's own or an environment's) and "Tunnels failed" for a connected host whose
/// forwards failed, and last the unacknowledged run warnings, every part that applies
/// joined by "; ". Connecting, a connected host (also one on a newer build, which is usable), a skew whose required
/// Update is on offer (an update row says it), and an environment suspended, changing or being deleted without a
/// failure are not problems in themselves. Confirmed absence replaces retry advice on
/// an existing problem row without changing its priority or dismissal behavior. A remote host
/// where Farhelm needs starting points to Update here and still offers Details. Only a version
/// difference warrants an Update row.
fn problem(host: &HostView, status: &HostStatus) -> Option<(String, Option<CueReason>)> {
    let (phase, reason) = phase_problem(host, status);
    // Delivery and forwarding fail independently of the phase, so they are added to its words rather than replacing
    // them, as the old line kept a connection failure beside them.
    let credentials = host
        .credential_warning
        .as_deref()
        .map(|_| "Credentials not delivered");
    let tunnels = phase::tunnel_warning(host).map(|_| "Tunnels failed");
    let mut warnings = credentials
        .into_iter()
        .chain(tunnels)
        .chain(status.warnings.words())
        .peekable();
    // Decide membership first. While Connecting, only an independent warning gives
    // us a row to explain the missing machine on (R-JPHQX, R-9Z36J).
    if phase.is_none() && warnings.peek().is_none() {
        return None;
    }
    // The row joins warnings into one line. Keep the remedy in the same phrase as its cause.
    let missing = phase::missing_environment(host).map(|ui| {
        format!(
            "{} — choose {} from this host’s menu in Hosts",
            ui.missing_cause(),
            ui.host_delete_label()
        )
    });
    let mut words = Vec::new();
    if let Some(first) = missing.as_deref().or(phase) {
        words.push(first);
    }
    // Borrow each static warning for the same short lifetime as the
    // provider advice. Extending by the iterator requires a static item.
    for warning in warnings {
        words.push(warning);
    }
    Some((words.join("; "), reason))
}

/// Keep the underlying reason available when another state temporarily covers its usual row.
fn phase_problem(
    host: &HostView,
    status: &HostStatus,
) -> (Option<&'static str>, Option<CueReason>) {
    // Exhaustive, so a new phase decides here whether it needs a row.
    match &host.state {
        HostStateView::SignInNeeded => (
            Some(phase::words(&host.state)),
            Some(CueReason::RetrySignIn),
        ),
        HostStateView::IdentityMismatch { .. }
        | HostStateView::OwnedElsewhere { .. }
        | HostStateView::IdentityUnverified { .. }
        | HostStateView::Duplicate { .. } => {
            (Some(phase::words(&host.state)), Some(CueReason::Identity))
        }
        HostStateView::Unreachable { .. } if phase::local_supervisor_stopped(&host.state) => {
            (Some("Farhelm not running — quit and reopen Farhelm"), None)
        }
        HostStateView::Unreachable { .. } if phase::remote_supervisor_stopped(&host.state) => (
            Some("Farhelm not running — choose Update from this host's menu in Hosts"),
            None,
        ),
        HostStateView::Unreachable { .. }
        | HostStateView::Retired { .. }
        | HostStateView::Stopped { .. }
        | HostStateView::Deleting { failure: Some(_) } => (Some(phase::words(&host.state)), None),
        HostStateView::Suspended {
            resume_failed: Some(_),
            ..
        } => (Some("Resume failed"), None),
        HostStateView::VersionSkew { .. } if runs_newer_version(&host.state) => {
            (Some("Host is on a newer version — update Farhelm"), None)
        }
        HostStateView::VersionSkew { .. } if status.update != Some(Urgency::Required) => {
            (Some(phase::words(&host.state)), None)
        }
        HostStateView::VersionSkew { .. }
        | HostStateView::Connecting { .. }
        | HostStateView::Connected { .. } => (None, None),
        // Routine lifecycle: a suspension the user, Farhelm's idle timer or the provider chose, a change on its way, and
        // a destruction that `classify` has already made a working row.
        HostStateView::EnvironmentChanging { .. }
        | HostStateView::Suspended {
            resume_failed: None,
            ..
        }
        | HostStateView::Deleting { failure: None } => (None, None),
    }
}

#[cfg(test)]
fn problem_words(host: &HostView, status: &HostStatus) -> Option<String> {
    problem(host, status).map(|(words, _)| words)
}

/// The optional update reminders the user closed: the hosts that had an update when they did (optional and required
/// alike, as the old `UpdateDismissal` kept them). A host that loses its update during a run and regains it is not new.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Dismissal {
    hosts: HashSet<i64>,
}

impl Dismissal {
    /// Dismiss the reminders of `updates`, the hosts with an update now.
    pub(super) fn new(updates: HashSet<i64>) -> Dismissal {
        Dismissal { hosts: updates }
    }

    /// Whether `updates`, the hosts with an update now, include one the dismissal did not see, which ends it (R-M8TK3:
    /// hidden "until a host outside the dismissed update set gains an update").
    pub(super) fn ended_by(&self, updates: &HashSet<i64>) -> bool {
        !updates.is_subset(&self.hosts)
    }
}

/// What the list keeps for one UI session: the dismissal, the layout the last frame drew, which the next one is
/// compared with to close the menus below the list when it changes, and the hosts that frame read with an update.
#[derive(Default)]
pub(super) struct Memory {
    dismissal: Option<Dismissal>,
    layout: Option<LayoutKey>,
    /// The hosts with an update as the last frame read them: what the close control dismisses, so a dismissal records
    /// exactly the set that [`Dismissal::ended_by`] is later compared with.
    updates: HashSet<i64>,
    /// The first snapshot establishes the problems already present. Observe transitions even with Hosts open, so
    /// closing it later does not replay every standing problem.
    cue_reasons: Option<HashSet<(i64, CueReason)>>,
    /// Each connection retains only its last prompt's attempt. There can be frames between questions while
    /// a host is still signing in, even when its host phase remains an earlier ownership refusal.
    question_attempts: HashMap<(i64, SshConnectionPurpose), String>,
}

impl Memory {
    /// Cue reasons the list newly represents as actionable. Keep previously seen problems while their underlying
    /// conditions persist, since a different reason can cover them for part of a host's sign-in.
    fn new_cues<'a>(
        &mut self,
        rows: &[Row],
        hosts: &[(&HostView, HostStatus)],
        question: impl Fn(i64) -> Option<&'a SshQuestion>,
    ) -> HashSet<i64> {
        let baseline = self.cue_reasons.is_none();
        let present: HashSet<_> = hosts
            .iter()
            .flat_map(|(host, status)| {
                phase_problem(host, status)
                    .1
                    .into_iter()
                    .chain(warning_reasons(status.warnings))
                    .map(|reason| (host.id, reason))
            })
            .collect();
        let seen = self.cue_reasons.get_or_insert_with(HashSet::new);
        seen.retain(|reason| present.contains(reason));
        let listed: HashSet<_> = hosts.iter().map(|(host, _)| host.id).collect();
        self.question_attempts
            .retain(|(host, _), _| listed.contains(host));
        rows.iter()
            .filter_map(|row| {
                let host = row.host.id;
                // Never short-circuit. Two warnings arriving together cue once, and neither should replay.
                let mut warning = false;
                for reason in warning_reasons(row.warnings) {
                    warning |= seen.insert((host, reason));
                }
                let primary = match row.cue {
                    None => false,
                    Some(CueReason::Question) => question(host).is_some_and(|question| {
                        let last = self
                            .question_attempts
                            .entry((host, question.purpose))
                            .or_default();
                        let fresh = *last != question.attempt;
                        if fresh {
                            last.clone_from(&question.attempt);
                        }
                        fresh
                    }),
                    Some(reason) => seen.insert((host, reason)),
                };
                ((primary || warning) && !baseline).then_some(host)
            })
            .collect()
    }
}

/// The row's identity and visible words. Even a change to just the provider's reason can move the menus below
/// the list as the text wraps.
#[derive(Clone, Debug, PartialEq)]
struct RowLayoutKey {
    host: i64,
    kind: Kind,
    name: HostSentence,
    words: String,
    delete_failure: Option<HostText>,
}

/// Changes that move the sessions below the list include the rows, Always update and its failure line.
/// Update all and the close control follow the rows.
/// Steps, counts and the bar's fill are left out: they repaint inside rows of fixed height (the old `layout_key`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct LayoutKey {
    rows: Vec<RowLayoutKey>,
    always_update: bool,
    failed: bool,
}

/// The list one frame draws: its rows (never empty), and the preference's state the header reads.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shown {
    pub(super) rows: Vec<Row>,
    /// Whether "Update remote hosts automatically" reads on, which withdraws Always update.
    pub(super) auto_updates_on: bool,
    /// Whether Always update's last save failed while the preference still reads off.
    pub(super) failed: bool,
    /// Whether a session launch is in flight, which holds Update, Update all and Always update back: the rule is the one
    /// [`crate::hosts::update::start`] refuses by ([`crate::hosts::launch_in_flight`]), and the buttons say so in the
    /// launcher triggers' words for a pending launch ([`super::menu::LAUNCH_PENDING`], [`waiting_for_launch`]). Not part
    /// of the [`LayoutKey`]: the buttons keep their place and size.
    pub(super) launch_pending: bool,
}

impl Shown {
    /// The hosts whose rows offer Update, in the order drawn: Update all's and Always update's targets.
    fn updates(&self) -> Vec<i64> {
        self.rows
            .iter()
            .filter(|row| matches!(row.kind, Kind::Update { .. }))
            .map(|row| row.host.id)
            .collect()
    }

    /// Whether Always update shows: the preference reads off and some row offers Update.
    fn always_update(&self) -> bool {
        !self.auto_updates_on && !self.updates().is_empty()
    }

    /// This frame's [`LayoutKey`].
    pub(super) fn layout_key(&self) -> LayoutKey {
        LayoutKey {
            rows: self
                .rows
                .iter()
                .map(|row| RowLayoutKey {
                    host: row.host.id,
                    kind: row.kind,
                    name: row.name.clone(),
                    words: row.words.clone(),
                    delete_failure: row.delete_failure.clone(),
                })
                .collect(),
            always_update: self.always_update(),
            failed: self.failed,
        }
    }
}

// ---- The list's frame and its actions -------------------------------------------------------------------------------

impl SessionList {
    /// The attention list for this frame, or `None` when it is not drawn (Hosts shows, or nothing needs attention).
    ///
    /// Every frame reads the hosts and ends a dismissal a new update outdates, whether or not the list is drawn, and
    /// compares what it draws with the last frame's [`LayoutKey`] (an absent list draws the empty one): a change closes
    /// the menus below the list once the frame is done ([`SessionList::attention_moved`]), since a layer is not
    /// closed while the window draws.
    pub(super) fn attention_frame(
        &mut self,
        hosts_shown: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let shown = self.read_attention(cx).filter(|_| !hosts_shown);
        let key = shown
            .as_ref()
            .map(|(shown, _)| shown.layout_key())
            .unwrap_or_default();
        let memory = &mut self.current.current(cx).attention;
        if memory.layout.as_ref().is_some_and(|before| *before != key) {
            cx.defer_in(window, |list, window, cx| list.attention_moved(window, cx));
        }
        memory.layout = Some(key);
        let (shown, cues) = shown?;
        Some(list(
            &shown,
            &cx.weak_entity(),
            &self.attention_scroll,
            &cues,
            window,
            cx,
        ))
    }

    /// The rows the current UI session's hosts call for, or `None` when there are none (or no UI session). Ends the
    /// dismissal first when a host outside it has an update now.
    fn read_attention(&mut self, cx: &mut Context<Self>) -> Option<(Shown, HashSet<i64>)> {
        let store = session::current_store(cx)?;
        let collections = store.read(cx).collections();
        let hosts: Vec<(&HostView, HostStatus)> = collections
            .ordered::<HostView>()
            .into_iter()
            .map(|host| (host, host_status(host, cx)))
            .collect();
        let updates: HashSet<i64> = hosts
            .iter()
            .filter(|(_, status)| status.update.is_some())
            .map(|(host, _)| host.id)
            .collect();
        let memory = &mut self.current.current(cx).attention;
        if memory
            .dismissal
            .as_ref()
            .is_some_and(|dismissal| dismissal.ended_by(&updates))
        {
            memory.dismissal = None;
        }
        memory.updates = updates;
        let rows = classify(
            hosts.iter().map(|(host, status)| (*host, status)),
            memory.dismissal.is_some(),
        );
        let cues = memory.new_cues(&rows, &hosts, |host| sign_in::pending_on(collections, host));
        (!rows.is_empty()).then(|| {
            (
                Shown {
                    rows,
                    auto_updates_on: status::auto_updates_on(cx),
                    failed: status::auto_update_failed(cx),
                    launch_pending: crate::hosts::launch_in_flight(cx),
                },
                cues,
            )
        })
    }

    /// The list moved the controls below it (R-M37S7). Their menus disappear without warning, so guard the
    /// return to a session just as when a menu's own items move (R-7W585).
    fn attention_moved(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let keys = self.current.current(cx).rows.borrow().opened_rows();
        for key in keys {
            if let Some(menu) = self.open_row_menu(&key, window, cx) {
                layers::close_auto(menu, window, cx);
            }
        }
        if let Some(menu) = self.marked_menu_open(window, cx) {
            layers::close_auto(menu, window, cx);
        }
    }

    /// Open Hosts at the row requested by an attention row, its Details button, the rail's metered-hosts count or the
    /// window notice about a command on the host ([`super::open_host`]). All of them acknowledge warnings through
    /// [`SessionList::show_hosts`] and focus the row's menu toggle.
    /// The session filter, the sort and the open session stay as they are.
    pub(super) fn reveal_host(
        &mut self,
        host: i64,
        mark: Mark,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_host_row(host, mark, false, cx);
    }

    /// Only an attention press asks for all the evidence on this row.
    fn show_host_row(&mut self, host: i64, mark: Mark, details: bool, cx: &mut Context<Self>) {
        self.show_hosts(cx);
        self.hosts_panel
            .update(cx, |panel, cx| panel.reveal_row(host, &mark, details, cx));
    }

    /// The close control, pressed at `mark`: dismiss the optional update reminders of every host with an update as the
    /// list last read them ([`Memory`]), and hand focus to the Hosts control, since the control that held it goes with
    /// the rows it closed (as the old close control did).
    fn dismiss_updates(&mut self, mark: Mark, window: &mut Window, cx: &mut Context<Self>) {
        let memory = &mut self.current.current(cx).attention;
        memory.dismissal = Some(Dismissal::new(memory.updates.clone()));
        cx.notify();
        focus::focus_control(&self.hosts_focus, &mark, window, cx);
    }
}

// ---- Drawing --------------------------------------------------------------------------------------------------------

/// The list (`.host-attention-list`): the header, Always update's failure line, then the rows in their own scroll
/// region, capped at [`MAX_HEIGHT`] and [`MAX_SHARE`] of the column. `list` is the session list its controls act
/// through, and `scroll` the rows' scroll state, which the session list keeps.
fn list(
    shown: &Shown,
    list: &WeakEntity<SessionList>,
    scroll: &ScrollHandle,
    cues: &HashSet<i64>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let palette = theme::palette(cx);
    let count = shown.rows.len();
    let heading = if count == 1 {
        "1 host needs attention".to_owned()
    } else {
        format!("{count} hosts need attention")
    };
    let rows = div()
        .id("host-attention-body")
        // Tests find the rows' scrolling part by this; it records nothing outside test builds.
        .debug_selector(|| "host-attention-body".into())
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .children(shown.rows.iter().map(|row| {
                    row_element(
                        row,
                        shown.launch_pending,
                        list,
                        palette,
                        cues.contains(&row.host.id),
                        window,
                        cx,
                    )
                })),
        );
    // Two boxes for the two caps: the outer one takes at most its share of the column, the inner one at most 280
    // pixels of that, and the rows' region shrinks to what is left under the header.
    div()
        .flex_none()
        .flex()
        .flex_col()
        .min_h_0()
        .max_h(relative(MAX_SHARE))
        .pt(px(MARGIN))
        .px(px(MARGIN))
        .child(
            div()
                .id("host-attention-list")
                .debug_selector(|| "host-attention-list".into())
                .role(Role::Region)
                .aria_label("Hosts needing attention")
                .flex()
                .flex_col()
                .min_h_0()
                .max_h(px(MAX_HEIGHT))
                .border_1()
                .border_color(theme::color(palette.border_nested))
                .rounded(metrics::RADIUS_SM)
                .bg(theme::color(palette.bg_1))
                .text_color(theme::color(palette.fg_0))
                .text_size(metrics::TEXT_SM)
                .line_height(px(LINE_HEIGHT))
                .child(header(shown, heading, list))
                .when(shown.failed, |region| region.child(failure(palette)))
                // Tab can reveal the row without revealing the end of a long provider error (R-W4PPP).
                .child(focus::scroll_region(
                    crate::components::scroll_from_controls(rows, scroll),
                    scroll,
                )),
        )
        .into_any_element()
}

/// `.host-attention-header`: the count, then Update all (more than one row offers Update), Always update (the
/// preference reads off and some row offers Update) and the close control (some row is an optional update).
fn header(shown: &Shown, heading: String, list: &WeakEntity<SessionList>) -> AnyElement {
    let updates = shown.updates();
    let optional = shown
        .rows
        .iter()
        .any(|row| row.kind == Kind::Update { required: false });
    // While a launch is in flight these keep their place, unavailable, and say why ([`Shown::launch_pending`]).
    let pending = shown.launch_pending;
    let help = |ready: &'static str| {
        HoverHelp::tooltip(if pending { LAUNCH_PENDING } else { ready }).below()
    };
    let update_all = (updates.len() > 1).then(|| {
        let hosts = updates.clone();
        Button::new(
            "host-attention-update-all",
            "Update all",
            help(
                "Update all listed hosts to match this version of Farhelm. Sessions keep running.",
            ),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .compact()
        .when(pending, |button| {
            button
                .busy(true)
                .accessible_name(waiting_for_launch("Update all"))
        })
        .on_click(move |_, window, cx| {
            let mark = Mark::take(cx);
            update::start_all(&hosts, mark, window, cx);
        })
    });
    let always_update = shown.always_update().then(|| {
        Button::new(
            "host-attention-always-update",
            "Always update",
            help(
                "Update the listed hosts now and turn on Update remote hosts automatically. Later updates install \
                 without asking. Sessions keep running. Turn off automatic updates in Settings → Hosts.",
            ),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .compact()
        .when(pending, |button| {
            button.busy(true).accessible_name(waiting_for_launch("Always update"))
        })
        .on_click(move |_, window, cx| {
            let mark = Mark::take(cx);
            status::always_update(&updates, mark, window, cx);
        })
    });
    let dismiss = optional.then(|| {
        let list = list.clone();
        IconButton::new(
            "host-attention-dismiss",
            Icon::Close,
            "Dismiss optional host updates",
            // The old words stay true: a helm on another build is a restarted helm, a new UI session, which forgets
            // the dismissal (the module docs' NOTE).
            HoverHelp::tooltip(
                "Hide optional updates until another host has one or Farhelm updates",
            )
            .below(),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .compact()
        .on_click(move |_, window, cx| {
            let mark = Mark::take(cx);
            let _ = list.update(cx, |list, cx| list.dismiss_updates(mark, window, cx));
        })
    });
    div()
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(HEADER_GAP))
        .p(px(HEADER_PAD))
        .child(
            div()
                .id("host-attention-heading")
                .role(Role::Label)
                .aria_label(SharedString::from(heading.clone()))
                .flex_1()
                .min_w(px(120.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(heading),
        )
        .children(update_all)
        .children(always_update)
        .children(dismiss)
        .into_any_element()
}

/// Always update's failure under the header (`.host-attention-save-error`), an alert in the danger ink with its Try
/// again, which saves only the preference.
fn failure(palette: &Palette) -> AnyElement {
    div()
        .id("host-attention-save-error")
        .debug_selector(|| "host-attention-save-error".into())
        .role(Role::Alert)
        .aria_label(status::AUTO_UPDATE_FAILED)
        .flex_none()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(HEADER_GAP))
        .px(px(HEADER_PAD))
        .pb(px(HEADER_PAD))
        .text_color(theme::color(palette.danger))
        .child(status::AUTO_UPDATE_FAILED)
        .child(
            Button::new(
                "host-attention-try-again",
                "Try again",
                HoverHelp::tooltip(
                    "Retry saving the automatic updates setting without re-running these host updates",
                ).below(),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .compact()
            .on_click(|_, _, cx| status::retry_auto_update(cx)),
        )
        .into_any_element()
}

/// Keep a deletion's explanation next to the phase it explains, both on screen and when spoken.
/// Only split the app's words (phase first, per [`problem`]). The provider's text can contain any separator.
fn state_and_warnings(row: &Row) -> (&str, Option<&str>) {
    if row.delete_failure.is_some()
        && let Some((state, warnings)) = row.words.split_once("; ")
    {
        return (state, Some(warnings));
    }
    (&row.words, None)
}

/// One host's row (`.host-attention-row`) has an open control with the host's mark, name, state and any explanation
/// or progress bar. Problem rows add Details and update rows add Update.
/// The open control is the row's keyboard stop and spans the row up to its button, so a press anywhere outside the
/// button opens Hosts at the host.
fn row_element(
    row: &Row,
    launch_pending: bool,
    list: &WeakEntity<SessionList>,
    palette: &Palette,
    cue_now: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = row.host.id;
    let current = row.steps.as_ref().and_then(|steps| steps.current.as_ref());
    // Keep the accessible name and hover help in step with Hosts. An
    // environment's destination can be an internal registry coordinate.
    let help_id = SharedString::from(format!("host-attention-help-{id}"));
    let mut sentence = if row.host.is_session_owned && row.host.environment.is_some() {
        row_name(&row.host).with_id(help_id)
    } else {
        identity(&row.host, help_id)
    };
    let (state, warnings) = state_and_warnings(row);
    sentence = sentence.text(format!(": {state}"));
    if let Some(reason) = &row.delete_failure {
        sentence = sentence.text(" — ").host_lines(reason);
    }
    if let Some(warnings) = warnings {
        sentence = sentence.text(format!("; {warnings}"));
    }
    if let Some(step) = current {
        sentence = sentence.text(" · ").host(step);
    }
    // What the row shows beside its words goes into the name for a screen reader (R-R6TZG), before what a click does. A
    // problem row's words already name the warning. On any other row only the edge shows it, and an optional update row
    // never carries it (a warned host is a problem first). A required update draws its consequence under the state.
    let mut name = sentence.clone();
    let required = row.kind == Kind::Update { required: true };
    if required {
        name = name.text(" — sessions stay unreachable until this host is updated");
    }
    if row.kind != Kind::Problem {
        for words in row.warnings.words() {
            name = name.text(format!("; {words}"));
        }
    }
    let click = "; open Hosts for details";
    let (sentence, label) = (sentence.text(click), name.text(click).accessible_name());
    // A working row with a run's steps shows the progress card, made only while it shows; before the steps arrive it
    // shares the plain hover help.
    let help = match (&row.kind, &row.steps) {
        (Kind::Working, Some(_)) => {
            HoverHelp::card_with(px(CARD_WIDTH), move |_, cx| card(id, cx), sentence).beside()
        }
        // Keep warnings after a long provider error in the help (R-AVV1M, R-VVCRW).
        _ if row.delete_failure.is_some() => HoverHelp::paragraphs([sentence]).beside(),
        _ => HoverHelp::sentence(sentence).beside(),
    };
    let open = {
        let list = list.clone();
        move |_: &gpui::ClickEvent, _window: &mut Window, cx: &mut App| {
            let mark = Mark::take(cx);
            let _ = list.update(cx, |list, cx| list.show_host_row(id, mark, true, cx));
        }
    };
    let mut control = ListRow::new(
        format!("host-attention-open-{id}"),
        label,
        help,
        Role::Button,
    )
    .line(identity_line(row, current, palette))
    .on_click(open);
    if row.kind == Kind::Working {
        control = control.line(div().pr(px(ROW_PAD_RIGHT)).child(bar(
            id,
            row.steps.as_ref(),
            palette,
        )));
    }
    let action = match row.kind {
        Kind::Problem => {
            let list = list.clone();
            Some(
                Button::new(
                    format!("host-attention-details-{id}"),
                    "Details",
                    HoverHelp::tooltip("Show this host in Hosts")
                        .ring_radius(theme::metrics::RADIUS_SM - px(1.)),
                    Role::Button,
                )
                .tier(Tier::Neutral)
                .compact()
                .on_click(move |_, _, cx| {
                    let mark = Mark::take(cx);
                    let _ = list.update(cx, |list, cx| list.show_host_row(id, mark, true, cx));
                }),
            )
        }
        Kind::Update { .. } => {
            let name = update::accessible_name(&row.host);
            let name = if launch_pending {
                waiting_for_launch(&name).into()
            } else {
                name
            };
            let help = if launch_pending {
                HoverHelp::tooltip(LAUNCH_PENDING)
            } else {
                update::hover(&row.host.state).map_or_else(
                    || HoverHelp::tooltip("Update: install this helm's version on this host"),
                    HoverHelp::sentence,
                )
            };
            Some(
                Button::new(
                    format!("host-attention-update-{id}"),
                    "Update",
                    help.ring_radius(theme::metrics::RADIUS_SM - px(1.)),
                    Role::Button,
                )
                .tier(Tier::Neutral)
                .compact()
                .accessible_name(name)
                .busy(launch_pending)
                .on_click(move |_, window, cx| {
                    let mark = Mark::take(cx);
                    update::start(id, mark, window, cx);
                }),
            )
        }
        Kind::Working | Kind::SignIn(_) => None,
    };
    let sign_in = match row.kind {
        Kind::SignIn(state) => Some(sign_in::action(
            &row.host,
            state,
            format!("host-attention-sign-in-{id}"),
            true,
        )),
        Kind::Problem | Kind::Working | Kind::Update { .. } => None,
    };
    let cue_anchor = (row.cue.is_some() || row.warnings.any()).then(|| {
        let anchor = layers::Anchor::for_element(
            format!("attention-cue-{id}-{:?}-{:?}", row.cue, row.warnings),
            window,
            cx,
        );
        if cue_now {
            let anchor = anchor.clone();
            window.defer(cx, move |window, cx| {
                layers::attention_cue(&anchor, window, cx);
            });
        }
        anchor
    });
    div()
        .id(SharedString::from(format!("host-attention-row-{id}")))
        .debug_selector(move || format!("host-attention-row-{id}"))
        .relative()
        .flex()
        .flex_row()
        .items_center()
        .border_t_1()
        .border_color(theme::color(palette.border_nested))
        .child(div().flex_1().min_w_0().child(control))
        .children(action.map(|action| div().flex_none().pr(px(ROW_PAD_RIGHT)).child(action)))
        .children(sign_in.map(|action| div().flex_none().pr(px(ROW_PAD_RIGHT)).child(action)))
        .when_some(cue_anchor, |row, anchor| {
            row.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(px(2.))
                    .bg(theme::color(palette.warn_bright)),
            )
            .child(anchor.track())
        })
        .into_any_element()
}

/// The host's mark, disambiguated name and state. A working row's current step gives way first.
/// Sign-in outcomes, recovery advice and deletion failures wrap to stay readable beside the action.
fn identity_line(row: &Row, current: Option<&HostText>, palette: &Palette) -> AnyElement {
    let (words, warnings) = state_and_warnings(row);
    let state_ink = match row.kind {
        Kind::Problem | Kind::SignIn(_) => palette.warn_bright,
        Kind::Working | Kind::Update { .. } => palette.fg_1,
    };
    let state = div()
        .flex()
        .flex_row()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_color(theme::color(state_ink));
    let state = match current {
        // The verb stays whole and the step gives way.
        Some(step) => state
            .child(div().flex_none().child(format!("{} · ", row.words)))
            .child(host_text::element(step).min_w_0().truncate()),
        // Keep the reason readable alongside its button even in the narrow sidebar.
        None if row.kind == Kind::Problem
            && (phase::missing_environment(&row.host).is_some()
                || phase::supervisor_stopped(&row.host.state))
            || row.kind == Kind::SignIn(sign_in::Status::Needed)
                && sign_in::outcome_words(&row.host).is_some() =>
        {
            div()
                .min_w_0()
                .text_color(theme::color(state_ink))
                .child(words.to_owned())
        }
        None => state.child(div().min_w_0().truncate().child(words.to_owned())),
    };
    let delete_failure = row.delete_failure.as_ref().map(|reason| {
        HostSentence::new(SharedString::from(format!(
            "host-attention-failure-{}",
            row.host.id
        )))
        .host_lines(reason)
        .label_element()
        .min_w_0()
        .text_color(theme::color(palette.fg_1))
    });
    let required = (row.kind == Kind::Update { required: true }).then(|| {
        div()
            .text_color(theme::color(palette.warn_bright))
            .child(REQUIRED)
    });
    div()
        .w_full()
        .min_w_0()
        .pr(px(ROW_PAD_RIGHT))
        .flex()
        .flex_row()
        .items_start()
        .gap(px(MARK_GAP))
        .child(div().flex_none().mt(px(MARK_DROP)).child(host_mark(
            row.host.icon,
            row.host.color,
            px(MARK),
            palette,
        )))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    row.name
                        .clone()
                        .label_element()
                        .font_weight(FontWeight::SEMIBOLD)
                        .truncate(),
                )
                .child(state)
                .children(delete_failure)
                .children(warnings.map(|text| {
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(theme::color(state_ink))
                        .child(text.to_owned())
                }))
                .children(required),
        )
        .into_any_element()
}

/// A working row's bar (`.host-attention-progress`): filled as `steps` complete when the run has a step count, empty
/// and still otherwise (only requests out, or no steps sent yet), always the same height so the row never moves.
fn bar(id: i64, steps: Option<&Steps>, palette: &Palette) -> AnyElement {
    let fill = steps
        .filter(|steps| steps.total > 0)
        .map(|steps| steps.done.min(steps.total) as f32 / steps.total as f32);
    let name = match steps.filter(|steps| steps.total > 0) {
        Some(steps) => format!(
            "Host operation progress: {} of {} steps",
            steps.done.min(steps.total),
            steps.total
        ),
        None => "Host operation in progress".to_owned(),
    };
    div()
        .id(SharedString::from(format!("host-attention-progress-{id}")))
        .debug_selector(move || format!("host-attention-progress-{id}"))
        .role(Role::ProgressIndicator)
        .aria_label(SharedString::from(name))
        .w_full()
        .h(px(BAR_HEIGHT))
        .rounded(metrics::RADIUS_SM)
        .bg(theme::color(palette.well))
        .when_some(fill, |bar, fill| {
            bar.child(
                div()
                    .debug_selector(move || format!("host-attention-progress-fill-{id}"))
                    .h_full()
                    .w(relative(fill))
                    .rounded(metrics::RADIUS_SM)
                    .bg(theme::color(palette.accent)),
            )
        })
        .into_any_element()
}

/// The progress card of host `id`'s run, made when the working row's hover shows; an empty view if the run ended just
/// before, which the hover drops with the row's next help.
fn card(id: i64, cx: &mut App) -> AnyView {
    progress_card(id, cx).map_or_else(|| cx.new(|_| gpui::EmptyView).into(), Into::into)
}
