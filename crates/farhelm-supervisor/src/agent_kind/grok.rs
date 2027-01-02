//! Grok's durable selection fence and the evidence for resuming that selection.
//!
//! `selected_at` orders selections even across supervisor restarts. A
//! `SessionStart` selects, and on Grok Build 2.x so does a prompt in a
//! conversation that was at rest ([`AtRest`]).
//! `resumable` records whether the files named by `session_file` agreed with
//! the selection at the last check that could read them (R-WAVPT). The capture
//! CAS commits both together so a newer, still unsaved conversation displaces a
//! ready one at once.

use super::{
    MAX_LOCATOR_BYTES, MAX_SESSION_PATH_BYTES, RECORD_PREFIX_BYTES, is_plausible_conversation_id,
    parse_rfc3339,
};
use anyhow::{Context, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use farhelm_proto::AgentKind;
use farhelm_proto::conversation::GROK_LOCATOR_PREFIX as PREFIX;

mod evidence;

#[cfg(any(test, feature = "test-seams"))]
pub use evidence::test_helper;

/// Farhelm's hook file for a Grok whose `GROK_HOME` is `grok_home`. Without that variable the file is at
/// [`AgentKind::persistent_hook_place`].
pub(super) fn hook_file_under(grok_home: &Path) -> PathBuf {
    grok_home.join("hooks/farhelm.json")
}

/// Grok merges this dedicated file with its other hook files. Its callbacks also run in ordinary Grok sessions,
/// where the unannounced Farhelm command answers Grok without reporting anything.
pub(super) fn persistent_hook_file(
    home: Option<&Path>,
    grok_home: Option<&Path>,
    exe: &str,
) -> anyhow::Result<super::persistent_hooks::HookFile> {
    let place = AgentKind::Grok
        .persistent_hook_place()
        .context("Grok has a place for persistent hooks")?;
    let path = match grok_home {
        Some(root) => hook_file_under(root),
        None => home
            .context("the supervisor has no HOME or GROK_HOME")?
            .join(place.under_home),
    };
    // Grok expands environment references when loading the file, before sh sees the quotes. Split
    // after each literal dollar inside the quoted path so even a name containing $HOME stays literal.
    let command =
        super::persistent_hooks::guarded_command(exe, farhelm_proto::ReportVendor::Grok, "exit 0")
            .replace('$', "$''");
    let group = serde_json::json!([{
        "hooks": [{ "type": "command", "command": command, "timeout": 60 }],
    }]);
    super::persistent_hooks::HookFile::json(
        path,
        serde_json::json!({
            "hooks": { "SessionStart": group, "UserPromptSubmit": group, "Stop": group },
        }),
    )
}

/// A canonical, timezone-independent ordering key for one RFC 3339 event.
///
/// Fractions stay decimal rather than being rounded to nanoseconds. Grok's
/// event order must not collapse two valid timestamps merely because they
/// carry more precision than Farhelm otherwise needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EventTime {
    seconds: i64,
    fraction: String,
}

impl EventTime {
    /// Normalize one RFC 3339 value without throwing away fractional precision.
    /// Offsets are folded into epoch seconds and insignificant trailing zeroes
    /// are removed, so equivalent instants persist with the same ordering key.
    pub(crate) fn parse(value: &str) -> anyhow::Result<Self> {
        let seconds = parse_rfc3339(value).context("Grok timestamp is not RFC 3339")?;
        let rest = value
            .get(19..)
            .context("Grok timestamp is shorter than its validated prefix")?;
        let fraction = rest
            .strip_prefix('.')
            .map(|after_dot| {
                let count = after_dot.bytes().take_while(u8::is_ascii_digit).count();
                after_dot[..count].trim_end_matches('0').to_string()
            })
            .unwrap_or_default();
        Ok(Self { seconds, fraction })
    }

    /// A time that is after everything that has happened so far. It is a whole second and at most one second ahead,
    /// which costs at most one more prompt where it is used ([`AtRest::forget`]).
    pub(crate) fn after_now() -> Self {
        Self {
            seconds: crate::store::now_unix().saturating_add(1),
            fraction: String::new(),
        }
    }

    /// Compare decimal fractions by padding the shorter one with zeroes.
    /// The stored form has no trailing zeroes, so equal instants have one
    /// representation even when the vendor spelled them differently.
    pub(crate) fn cmp(&self, other: &Self) -> Ordering {
        self.seconds.cmp(&other.seconds).then_with(|| {
            let left = self.fraction.as_bytes();
            let right = other.fraction.as_bytes();
            (0..left.len().max(right.len()))
                .map(|index| {
                    left.get(index)
                        .copied()
                        .unwrap_or(b'0')
                        .cmp(&right.get(index).copied().unwrap_or(b'0'))
                })
                .find(|ordering| *ordering != Ordering::Equal)
                .unwrap_or(Ordering::Equal)
        })
    }

    /// Refuse serialized keys that bypassed [`Self::parse`] and are not in
    /// its canonical decimal form.
    fn validate(&self) -> anyhow::Result<()> {
        ensure!(
            self.fraction.bytes().all(|byte| byte.is_ascii_digit())
                && !self.fraction.ends_with('0'),
            "Grok selection timestamp is not canonical"
        );
        Ok(())
    }
}

/// How long a conversation must have been at rest before a prompt in it counts as the user's return.
///
/// Grok submits a prompt that was queued behind a running turn as soon as that turn ends, even after the user has left the
/// conversation with `/new`. Nothing in the event says so. On a heavily loaded machine Grok 2.0.31 sent it 0.8 seconds
/// after the `Stop`, so five seconds leaves room without making a real return wait long.
const REST_BEFORE_RETURN_SECONDS: i64 = 5;

/// How many conversations [`AtRest`] remembers. Forgetting one only means that returning to it takes a second prompt.
const MAX_AT_REST: usize = 16;

/// What one Grok process last said about each conversation it has loaded: whether a turn runs there, and since when.
///
/// Grok sends no `SessionStart` when the user returns to a loaded conversation with `/resume`, so the next prompt has to
/// select it (R-J5WYD). A prompt that Grok submits by itself in a conversation the user left looks the same. Only its
/// place right after that conversation's `Stop` gives it away, which is what this record is for.
///
/// It describes one process, so it is stored together with that process's pin and cleared with it. It starts with the
/// process's first `SessionStart`. A conversation that isn't listed is treated as busy. So is one whose turn began after
/// the last `Stop` known here: reports can arrive in another order than their events, and a `Stop` from before the
/// prompt says nothing about the turn that prompt started.
///
/// Forgetting a conversation must not open that hole again. So the record also keeps the time up to which it may have
/// lost something, and an event no newer than that never shows that an unlisted conversation is at rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AtRest {
    conversations: Vec<LastEvent>,
    complete_since: EventTime,
}

/// The newest event known for one conversation. A prompt leaves it busy, a `SessionStart` or `Stop` at rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LastEvent {
    session_id: String,
    at: EventTime,
    at_rest: bool,
}

impl AtRest {
    /// An empty record in place of a damaged one. Whatever happened up to `complete_since` may be missing.
    pub(crate) fn new(complete_since: EventTime) -> Self {
        Self {
            conversations: Vec::new(),
            complete_since,
        }
    }

    /// The record of a process whose first admitted `SessionStart` is this one. Its conversation has to be listed from
    /// the beginning, because an event as old as `complete_since` can't put an unlisted one at rest.
    pub(crate) fn started(session_id: &str, at: EventTime) -> Self {
        Self {
            conversations: vec![LastEvent {
                session_id: session_id.to_owned(),
                at: at.clone(),
                at_rest: true,
            }],
            complete_since: at,
        }
    }

    pub(crate) fn parse(stored: &str) -> anyhow::Result<Self> {
        let record: Self = serde_json::from_str(stored).context("malformed Grok at-rest record")?;
        record.complete_since.validate()?;
        for last in &record.conversations {
            last.at.validate()?;
        }
        Ok(record)
    }

    pub(crate) fn encode(&self) -> anyhow::Result<String> {
        Ok(serde_json::to_string(self)?)
    }

    /// Whether a prompt sent at `at` can only mean that the user is back in this conversation.
    pub(crate) fn lets_prompt_select(&self, session_id: &str, at: &EventTime) -> bool {
        self.conversations
            .iter()
            .find(|last| last.session_id == session_id)
            .is_some_and(|last| {
                let earliest = EventTime {
                    seconds: last.at.seconds.saturating_add(REST_BEFORE_RETURN_SECONDS),
                    fraction: last.at.fraction.clone(),
                };
                last.at_rest && at.cmp(&earliest) == Ordering::Greater
            })
    }

    /// Record what one event says about its conversation: a prompt starts a turn, anything else ends or precedes one.
    ///
    /// An event older than the newest one known for its conversation changes nothing. A `Stop` at the very time of the
    /// known prompt doesn't either, since nothing says which came first. For an unlisted conversation the known prompt
    /// may be one that was dropped, so the time everything up to was lost counts as its time.
    pub(crate) fn note(&mut self, event: &str, session_id: &str, at: &EventTime) {
        let at_rest = event != "UserPromptSubmit";
        let known = self
            .conversations
            .iter()
            .position(|last| last.session_id == session_id);
        match known {
            Some(index) => {
                let last = &self.conversations[index];
                match at.cmp(&last.at) {
                    Ordering::Less => return,
                    Ordering::Equal if at_rest && !last.at_rest => return,
                    Ordering::Equal | Ordering::Greater => {}
                }
                self.conversations.remove(index);
            }
            None => match at.cmp(&self.complete_since) {
                Ordering::Less => return,
                Ordering::Equal if at_rest => return,
                Ordering::Equal | Ordering::Greater => {}
            },
        }
        self.conversations.push(LastEvent {
            session_id: session_id.to_owned(),
            at: at.clone(),
            at_rest,
        });
        if self.conversations.len() > MAX_AT_REST {
            let oldest = (0..self.conversations.len())
                .min_by(|&left, &right| {
                    self.conversations[left]
                        .at
                        .cmp(&self.conversations[right].at)
                })
                .expect("the record isn't empty");
            let dropped = self.conversations.remove(oldest);
            self.raise_complete_since(dropped.at);
        }
    }

    /// Treat one conversation as busy, because an event there came without its time. It can't be ordered, so it may be
    /// a prompt newer than anything known. Only what happens there after `now` counts again. It says nothing about the
    /// other conversations, which keep what is known of them.
    pub(crate) fn note_untimed(&mut self, session_id: &str, now: EventTime) {
        let known = self
            .conversations
            .iter()
            .position(|last| last.session_id == session_id)
            .map(|index| self.conversations.remove(index).at);
        let at = match known {
            Some(known) if known.cmp(&now) == Ordering::Greater => known,
            _ => now,
        };
        self.note("UserPromptSubmit", session_id, &at);
    }

    /// Treat every conversation as busy, because a report from before `now` is missing. That one may have started a
    /// turn in any of them, and nothing says in which or when. Only what happens from `now` on counts again.
    pub(crate) fn forget(&mut self, now: EventTime) {
        for last in std::mem::take(&mut self.conversations) {
            self.raise_complete_since(last.at);
        }
        self.raise_complete_since(now);
    }

    fn raise_complete_since(&mut self, to: EventTime) {
        if to.cmp(&self.complete_since) == Ordering::Greater {
            self.complete_since = to;
        }
    }
}

/// Version 1 names the old updates and summary pair. Version 2 names the
/// unified transcript whose path locates the two saved session records.
/// A durable selection keeps its version even while waiting for a path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GrokLocator {
    version: u8,
    pub(crate) session_id: String,
    pub(crate) session_file: Option<String>,
    pub(crate) selected_at: Option<EventTime>,
    pub(crate) resumable: bool,
}

impl GrokLocator {
    /// The hook runs from shared configuration, so it knows the path's
    /// format but can't say which Grok was launched. Keep the original wire
    /// encoding for a report without a path. The supervisor binds the
    /// report to the launch before merging it with a durable selection.
    pub(crate) fn reported(
        session_id: String,
        session_file: Option<String>,
        selected_at: Option<&str>,
    ) -> anyhow::Result<Self> {
        let locator = Self {
            version: match session_file.as_deref() {
                None => 1,
                Some(path) if Path::new(path).ends_with("updates.jsonl") => 1,
                Some(_) => 2,
            },
            session_id,
            session_file,
            selected_at: selected_at.map(EventTime::parse).transpose()?,
            resumable: false,
        };
        locator.validate()?;
        Ok(locator)
    }

    /// A hook's version never chooses the ownership proof or file reader.
    /// Only a pathless report can lack the distinction on the wire. Apply
    /// this once to the incoming report, never to a stored locator.
    pub(crate) fn for_launch(mut self, unified: bool) -> anyhow::Result<Self> {
        if unified && self.session_file.is_none() {
            self.version = 2;
            self.validate()?;
        }
        ensure!(
            self.is_unified() == unified,
            "Grok report format does not match this launch"
        );
        Ok(self)
    }

    /// Both versions have the same vendor and prefix. Only the new one
    /// can supply a Grok Build 2.x resume selector.
    pub(crate) fn is_unified(&self) -> bool {
        self.version == 2
    }

    /// Decode a bounded Grok token without granting readiness.
    pub(crate) fn parse(value: &str) -> anyhow::Result<Self> {
        ensure!(
            value.len() <= MAX_LOCATOR_BYTES,
            "Grok locator exceeds its byte bound"
        );
        let json = value.strip_prefix(PREFIX).context("not a Grok locator")?;
        let locator: Self = serde_json::from_str(json).context("malformed Grok locator")?;
        locator.validate()?;
        Ok(locator)
    }

    /// Encode the complete selection/readiness value used by the shared CAS.
    pub(crate) fn encode(&self) -> anyhow::Result<String> {
        self.validate()?;
        let encoded = format!("{PREFIX}{}", serde_json::to_string(self)?);
        ensure!(
            encoded.len() <= MAX_LOCATOR_BYTES,
            "Grok locator exceeds its byte bound"
        );
        Ok(encoded)
    }

    /// Report the last verification result without opening any vendor files.
    pub(crate) fn resume_id(&self) -> Option<&str> {
        self.resumable.then_some(self.session_id.as_str())
    }

    /// Whether a prompt's own time goes into [`Self::merge_report`], which then lets it select its conversation or move
    /// the selection's time on.
    ///
    /// Without an at-rest record, as in a Grok from before schema 49, a prompt may do neither. Its time still counts in
    /// the selected conversation when it isn't newer than the selection. There it only keeps the prompt from replacing
    /// a recorded path (R-AZTQ6).
    pub(crate) fn prompt_time_counts(
        selected: Option<&Self>,
        at_rest: Option<&AtRest>,
        session_id: &str,
        at: &EventTime,
    ) -> bool {
        match (
            selected.filter(|selected| selected.session_id == session_id),
            at_rest,
        ) {
            (Some(_), Some(_)) => true,
            (Some(selected), None) => selected
                .selected_at
                .as_ref()
                .is_some_and(|time| at.cmp(time) != Ordering::Greater),
            (None, at_rest) => at_rest.is_some_and(|rest| rest.lets_prompt_select(session_id, at)),
        }
    }

    /// Apply one normalized lifecycle report to the durable selection.
    ///
    /// The caller serializes this decision with the shared capture claim.
    /// Keeping the vendor rule here makes the persisted timestamp the only
    /// ordering state: restart, concurrency, and ordinary delivery all ask
    /// the same small transition instead of maintaining an in-memory ledger.
    ///
    /// A `UserPromptSubmit` may select only when the caller gave it a
    /// `selected_at`. The caller does so after proving what this transition
    /// can't see: the reporting process and the conversation's rest (R-J5WYD).
    pub(crate) fn merge_report(
        previous: Option<Self>,
        mut incoming: Self,
        event: &str,
    ) -> anyhow::Result<Self> {
        ensure!(
            previous
                .as_ref()
                .is_none_or(|old| old.version == incoming.version),
            "Grok cannot merge selections from different launch types"
        );
        match event {
            "SessionStart" => {
                let reported_time = incoming
                    .selected_at
                    .as_ref()
                    .context("Grok SessionStart has no selection timestamp")?;
                let Some(previous) = previous else {
                    return Ok(incoming);
                };
                let current_time = previous
                    .selected_at
                    .as_ref()
                    .context("the durable Grok selection has no ordering timestamp")?;
                let ordering = reported_time.cmp(current_time);
                if previous.session_id != incoming.session_id {
                    ensure!(
                        ordering == Ordering::Greater,
                        "Grok refused an equal or older SessionStart for another conversation"
                    );
                    return Ok(incoming);
                }

                if ordering == Ordering::Less {
                    return Ok(previous);
                }
                if incoming.session_file.is_none() {
                    incoming.session_file = previous.session_file.clone();
                }
                if ordering == Ordering::Equal {
                    incoming.selected_at = previous.selected_at;
                    // An equal duplicate may fill a previously absent path,
                    // but it has no ordering authority to replace one that
                    // the durable selection already names.
                    if previous.session_file.is_some() {
                        incoming.session_file = previous.session_file;
                    }
                }
                Ok(incoming)
            }
            "UserPromptSubmit" | "Stop" => {
                ensure!(
                    incoming.selected_at.is_none() || event == "UserPromptSubmit",
                    "Grok enrichment cannot carry a selection timestamp"
                );
                let previous =
                    previous.context("Grok enrichment arrived before a selected conversation")?;
                if let Some(prompted_at) = &incoming.selected_at {
                    let current_time = previous
                        .selected_at
                        .as_ref()
                        .context("the durable Grok selection has no ordering timestamp")?;
                    let newer = prompted_at.cmp(current_time) == Ordering::Greater;
                    if previous.session_id != incoming.session_id {
                        ensure!(
                            newer,
                            "Grok refused an equal or older prompt for another conversation"
                        );
                        // Grok names the transcript of every conversation it has saved. One without it was never
                        // in use, so a prompt there has a `SessionStart` of its own.
                        ensure!(
                            incoming.session_file.is_some(),
                            "a Grok prompt without a transcript cannot select its conversation"
                        );
                        return Ok(incoming);
                    }
                    // The user is still here. Moving the time on refuses anything older from a conversation they
                    // were in before.
                    if newer {
                        incoming.session_file = incoming.session_file.or(previous.session_file);
                        return Ok(incoming);
                    }
                    // Like an equal `SessionStart`, a prompt that isn't newer may fill an absent path but not replace
                    // a recorded one.
                    if previous.session_file.is_some() {
                        incoming.session_file = previous.session_file.clone();
                    }
                }
                ensure!(
                    previous.session_id == incoming.session_id,
                    "Grok enrichment does not match the selected conversation"
                );
                incoming.selected_at = previous.selected_at;
                if incoming.session_file.is_none() {
                    incoming.session_file = previous.session_file;
                }
                Ok(incoming)
            }
            _ => anyhow::bail!("unsupported Grok lifecycle event"),
        }
    }

    /// Check the files for admission and record whether they prove this
    /// selection. The selection itself stands either way: a report can come
    /// before Grok has saved the files, or overlap its write.
    ///
    /// On an error the selection is left not ready. The error says why, since
    /// the caller treats a failed read differently from invalid records
    /// (R-WAVPT).
    pub(crate) async fn verify(&mut self) -> anyhow::Result<()> {
        self.resumable = false;
        self.resumable = evidence::at_admission(|| self.verify_exact_files()).await?;
        Ok(())
    }

    /// Whether `self`, an earlier selection, was verified for the same
    /// conversation in the same file as `other`, so that its proof covers
    /// both.
    pub(crate) fn proves(&self, other: &Self) -> bool {
        self.resumable
            && self.session_id == other.session_id
            && self.session_file == other.session_file
    }

    /// Both admission and Restart check only this locator's format. A
    /// missing record returns false. Restart distinguishes an I/O error
    /// (retryable) from invalid evidence (withdraw silently).
    pub(crate) async fn verify_exact_files(&self) -> anyhow::Result<bool> {
        let Some(path) = self.session_file.as_deref() else {
            return Ok(false);
        };
        let path = Path::new(path);
        if self.is_unified() {
            return evidence::verify(path, &self.session_id).await;
        }
        ensure!(
            path.file_name().and_then(|name| name.to_str()) == Some("updates.jsonl"),
            "Grok callback path is not updates.jsonl"
        );
        let Some(updates) = super::read_record_header(path, RECORD_PREFIX_BYTES).await? else {
            return Ok(false);
        };
        let Some(first) = updates.lines().next() else {
            return Ok(false);
        };
        let update: Value = serde_json::from_str(first).context("malformed Grok update record")?;
        ensure!(
            update.get("method").and_then(Value::as_str) == Some("_x.ai/session/update")
                && update
                    .get("params")
                    .and_then(|params| params.get("sessionId"))
                    .and_then(Value::as_str)
                    == Some(self.session_id.as_str()),
            "unsupported Grok update record or id mismatch"
        );

        let summary_path = path
            .parent()
            .context("Grok callback path has no parent")?
            .join("summary.json");
        let Some(summary_text) = super::read_complete_bounded_regular_file(&summary_path).await?
        else {
            return Ok(false);
        };
        let summary: Value =
            serde_json::from_str(&summary_text).context("malformed Grok summary")?;
        ensure!(
            summary
                .get("info")
                .and_then(|info| info.get("id"))
                .and_then(Value::as_str)
                == Some(self.session_id.as_str()),
            "Grok summary id mismatch"
        );
        Ok(true)
    }

    /// Enforce the durable locator's bounds and readiness invariant.
    /// This runs after decoding as well as before encoding, so a hand-written
    /// token cannot claim Resume without the evidence fields verification uses.
    fn validate(&self) -> anyhow::Result<()> {
        ensure!(
            matches!(self.version, 1 | 2),
            "unsupported Grok locator version"
        );
        ensure!(
            is_plausible_conversation_id(&self.session_id),
            "invalid Grok session id"
        );
        // Unified Grok accepts titles as well as IDs. Never let a title
        // enter the ordering fence, even before we have a transcript.
        if self.is_unified() {
            ensure!(
                uuid::Uuid::parse_str(&self.session_id)
                    .is_ok_and(|id| id.to_string() == self.session_id),
                "Grok Build requires a canonical session UUID"
            );
        }
        if let Some(path) = &self.session_file {
            ensure!(
                path.len() <= MAX_SESSION_PATH_BYTES
                    && Path::new(path).is_absolute()
                    && !path.chars().any(char::is_control),
                "invalid Grok transcript path"
            );
            if self.is_unified() {
                evidence::session_dir(Path::new(path), &self.session_id)?;
            } else {
                ensure!(
                    Path::new(path).ends_with("updates.jsonl"),
                    "Grok transcript path is not an absolute updates.jsonl path"
                );
            }
        }
        if let Some(selected_at) = &self.selected_at {
            selected_at.validate()?;
        }
        ensure!(
            !self.resumable || (self.session_file.is_some() && self.selected_at.is_some()),
            "a resumable Grok locator requires exact files and a selection timestamp"
        );
        Ok(())
    }
}

/// Whether two stored conversations are Grok selections that differ in nothing but the time of the last selection.
///
/// A newer prompt in the selected conversation can move that time on (R-AZTQ6). It orders reports and has no part in what
/// Restart opens, so it must not make a Restart that is already under way refuse (R-8G7M0). The ID, the path, the format
/// and the readiness all have to match. Anything that isn't a Grok locator doesn't.
pub(super) fn only_selected_again(was: &str, now: &str) -> bool {
    let (Ok(was), Ok(mut now)) = (GrokLocator::parse(was), GrokLocator::parse(now)) else {
        return false;
    };
    now.selected_at.clone_from(&was.selected_at);
    was == now
}

/// Whether Grok's event time `earlier` is before `later`. False when either isn't a time, which leaves their reports in
/// the order they would have without one.
pub(crate) fn event_precedes(earlier: &str, later: &str) -> bool {
    EventTime::parse(earlier)
        .and_then(|earlier| Ok(earlier.cmp(&EventTime::parse(later)?) == Ordering::Less))
        .unwrap_or(false)
}

/// Encode the vendor-specific evidence carried by one Grok hook report.
///
/// This is public only for the short-lived `farhelm internal hook` process;
/// the supervisor still decides whether the report may replace the durable
/// selection.
pub fn encode_report(
    session_id: String,
    session_file: Option<String>,
    selected_at: Option<&str>,
) -> anyhow::Result<String> {
    GrokLocator::reported(session_id, session_file, selected_at)?.encode()
}

/// Validate a callback timestamp without turning an enrichment event into a
/// new selection fence. Grok repeats `timestamp` on every subscribed hook;
/// only `SessionStart` persists it, but malformed values are still rejected
/// at the hook boundary instead of being silently ignored.
pub fn validate_event_time(value: &str) -> anyhow::Result<()> {
    EventTime::parse(value).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const FIRST: &str = "020c79ed-12ed-4c2d-999a-a9fc14ce9940";
    const SECOND: &str = "84dab1e7-cddd-42dc-92b1-41ff3f7ebefa";
    const START: &str = "2026-09-22T12:00:00.1Z";

    /// Old sessions can still have pending hook files after an upgrade.
    /// Pin the actual bytes here so changing both encoder and decoder
    /// together can't silently convert the old evidence.
    #[farhelm_testtrace::test]
    fn grok_reports_require_the_recorded_launch_format() {
        let old = r#"grok:{"version":1,"session_id":"020c79ed-12ed-4c2d-999a-a9fc14ce9940","session_file":"/session/updates.jsonl","selected_at":{"seconds":1,"fraction":"3"},"resumable":false}"#;
        assert_eq!(
            encode_report(
                FIRST.to_string(),
                Some("/session/updates.jsonl".to_string()),
                Some("1970-01-01T00:00:01.30Z"),
            )
            .unwrap(),
            old
        );
        let original = GrokLocator::parse(old).unwrap().for_launch(false).unwrap();
        assert_eq!(original.encode().unwrap(), old);
        assert!(original.clone().for_launch(true).is_err());

        let path =
            format!("/store/agent-host/projects/work/agent-transcripts/{FIRST}/{FIRST}.jsonl");
        let unified = GrokLocator::reported(FIRST.to_string(), Some(path), None).unwrap();
        assert!(unified.clone().for_launch(false).is_err());
        assert!(GrokLocator::merge_report(Some(original), unified, "Stop").is_err());
        assert!(GrokLocator::parse(&old.replace("\"version\":1", "\"version\":2")).is_err());

        // A title is a valid user selector but cannot identify a saved
        // unified session. Old reports still use their original ID rules.
        let title = GrokLocator::reported("a-title".to_string(), None, Some(START)).unwrap();
        assert!(title.clone().for_launch(false).is_ok());
        assert!(title.for_launch(true).is_err());
    }

    /// On a fresh start Grok Build usually reports its path only on Stop. A later /new
    /// immediately supersedes that verified target, even across a reload.
    /// Teardown can still send a Stop for the old UUID afterwards.
    #[farhelm_testtrace::test]
    async fn unified_selection_survives_reload_and_a_late_stop() {
        let root = farhelm_teststate::tempdir().unwrap();
        let path = test_helper(root.path(), FIRST);
        let select = |id: &str, time: &str| {
            let report = encode_report(id.to_string(), None, Some(time)).unwrap();
            GrokLocator::parse(&report)
                .unwrap()
                .for_launch(true)
                .unwrap()
        };
        let first = select(FIRST, START);
        let pending = GrokLocator::parse(&first.encode().unwrap()).unwrap();
        assert!(pending.is_unified());
        assert_eq!(pending.resume_id(), None);
        let stop = encode_report(
            FIRST.to_string(),
            Some(path.to_str().unwrap().to_string()),
            None,
        )
        .unwrap();
        let stop = GrokLocator::parse(&stop).unwrap().for_launch(true).unwrap();
        let mut ready = GrokLocator::merge_report(Some(pending), stop.clone(), "Stop").unwrap();
        ready.verify().await.unwrap();
        assert_eq!(ready.resume_id(), Some(FIRST));
        assert_eq!(ready.selected_at, first.selected_at);

        let next = select(SECOND, "2026-09-22T12:00:00.10000000001Z");
        let mut selected = GrokLocator::merge_report(Some(ready), next, "SessionStart").unwrap();
        selected.verify().await.unwrap();
        let reloaded = GrokLocator::parse(&selected.encode().unwrap()).unwrap();
        assert!(reloaded.is_unified());
        assert_eq!(reloaded.session_id, SECOND);
        assert_eq!(reloaded.session_file, None);
        assert_eq!(reloaded.resume_id(), None);
        assert!(GrokLocator::merge_report(Some(reloaded.clone()), stop, "Stop").is_err());
        assert!(GrokLocator::merge_report(Some(reloaded), first, "SessionStart").is_err());
    }

    /// Equivalent RFC 3339 spellings collapse to one ordering key, while
    /// sub-second distinctions survive rather than being truncated.
    #[farhelm_testtrace::test]
    fn event_time_is_canonical_and_preserves_fractional_order() {
        let utc = EventTime::parse("2026-09-22T12:00:00.1200Z").expect("UTC timestamp");
        let offset =
            EventTime::parse("2026-09-22T14:00:00.12+02:00").expect("equivalent offset timestamp");
        let later = EventTime::parse("2026-09-22T12:00:00.1201Z").expect("later timestamp");
        assert_eq!(utc, offset);
        assert_eq!(utc.cmp(&later), Ordering::Less);
    }

    /// Both exact vendor files must have their supported complete shapes, and
    /// any discriminator or identity change withdraws readiness without
    /// changing the selected UUID.
    #[farhelm_testtrace::test]
    async fn exact_updates_and_sibling_summary_gate_resume() {
        let root = farhelm_teststate::tempdir().expect("fixture directory");
        let updates = root.path().join("updates.jsonl");
        fs::write(
            &updates,
            "{\"method\":\"_x.ai/session/update\",\"params\":{\"sessionId\":\"g-1\"}}\n",
        )
        .expect("write updates");
        fs::write(
            root.path().join("summary.json"),
            "{\"info\":{\"id\":\"g-1\"}}\n",
        )
        .expect("write summary");

        let mut locator = GrokLocator::reported(
            "g-1".to_string(),
            Some(updates.to_string_lossy().into_owned()),
            Some("2026-09-22T12:00:00.1Z"),
        )
        .expect("reported locator");
        locator.verify().await.unwrap();
        assert_eq!(locator.resume_id(), Some("g-1"));

        fs::write(
            root.path().join("summary.json"),
            "{\"info\":{\"id\":\"other\"}}\n",
        )
        .expect("rewrite summary");
        locator.verify().await.expect_err("another conversation");
        assert_eq!(locator.resume_id(), None);
        assert_eq!(locator.session_id, "g-1");

        fs::write(
            root.path().join("summary.json"),
            "{\"info\":{\"id\":\"g-1\"}}\n",
        )
        .expect("restore matching summary");
        for unsupported in [
            "{\"params\":{\"sessionId\":\"g-1\"}}\n",
            "{\"method\":\"unknown\",\"params\":{\"sessionId\":\"g-1\"}}\n",
        ] {
            fs::write(&updates, unsupported).expect("write unsupported update record");
            locator.verify().await.expect_err("an unsupported method");
            assert_eq!(
                locator.resume_id(),
                None,
                "missing or unknown methods cannot establish Resume"
            );
        }

        fs::write(
            &updates,
            "{\"method\":\"_x.ai/session/update\",\"params\":{\"sessionId\":\"g-1\"}}\n",
        )
        .expect("restore supported update record");
        // The first record is held to the shared bound too. The newline does
        // not fit here, although everything before it is valid.
        let supported = fs::read_to_string(&updates).expect("read the update record");
        let padding = " ".repeat(RECORD_PREFIX_BYTES);
        fs::write(
            &updates,
            supported.replacen('{', &format!("{{{padding}"), 1),
        )
        .expect("write an oversized update record");
        locator
            .verify_exact_files()
            .await
            .expect_err("an update record over the bound");
        fs::write(&updates, supported).expect("restore the record that fits");
        let mut oversized = "{\"info\":{\"id\":\"g-1\"}}".to_string();
        oversized.push_str(&" ".repeat(RECORD_PREFIX_BYTES - oversized.len()));
        oversized.push('x');
        fs::write(root.path().join("summary.json"), oversized)
            .expect("write oversized summary with a valid prefix");
        locator.verify().await.expect_err("an oversized summary");
        assert_eq!(
            locator.resume_id(),
            None,
            "a complete summary must fit the bound instead of only starting with valid JSON"
        );
    }

    /// The persisted timestamp alone orders replacement UUIDs, including
    /// concurrent delivery resolved in either arrival order and a delayed
    /// callback replayed after a supervisor reload.
    #[farhelm_testtrace::test]
    fn different_sessions_require_a_strictly_newer_selection_time() {
        let a = GrokLocator::reported(
            "session-a".to_string(),
            None,
            Some("2026-09-22T12:00:00.1Z"),
        )
        .expect("selection A");
        let b = GrokLocator::reported(
            "session-b".to_string(),
            None,
            Some("2026-09-22T12:00:00.2Z"),
        )
        .expect("selection B");

        let selected = GrokLocator::merge_report(Some(a.clone()), b.clone(), "SessionStart")
            .expect("newer B replaces A");
        assert_eq!(selected.session_id, "session-b");
        assert!(
            GrokLocator::merge_report(Some(selected.clone()), a, "SessionStart").is_err(),
            "a delayed A cannot restore the displaced UUID"
        );

        let selected = GrokLocator::merge_report(Some(b), selected, "SessionStart")
            .expect("an equal repeat of the selected UUID is idempotent");
        let equal_other = GrokLocator::reported(
            "session-c".to_string(),
            None,
            Some("2026-09-22T12:00:00.2Z"),
        )
        .expect("equal competing selection");
        assert!(
            GrokLocator::merge_report(Some(selected), equal_other, "SessionStart").is_err(),
            "equal timestamps cannot choose between different UUIDs"
        );
    }

    /// Repeated selection for one UUID never lowers its durable key. Equal
    /// reports may add a missing path but cannot replace an established one;
    /// a newer repeat may advance both timestamp and path.
    #[farhelm_testtrace::test]
    fn repeated_session_start_is_monotonic_for_one_uuid() {
        let previous = GrokLocator::reported(
            "session-a".to_string(),
            Some("/tmp/a/updates.jsonl".to_string()),
            Some("2026-09-22T12:00:00.2Z"),
        )
        .expect("durable selection");
        let older = GrokLocator::reported(
            "session-a".to_string(),
            Some("/tmp/old/updates.jsonl".to_string()),
            Some("2026-09-22T12:00:00.1Z"),
        )
        .expect("older repeat");
        assert_eq!(
            GrokLocator::merge_report(Some(previous.clone()), older, "SessionStart")
                .expect("older same-UUID reports are idempotent"),
            previous
        );

        let equal = GrokLocator::reported(
            "session-a".to_string(),
            Some("/tmp/equal/updates.jsonl".to_string()),
            Some("2026-09-22T12:00:00.200Z"),
        )
        .expect("equal repeat");
        let equal = GrokLocator::merge_report(Some(previous.clone()), equal, "SessionStart")
            .expect("equal same-UUID reports are idempotent");
        assert_eq!(equal.session_file, previous.session_file);
        assert_eq!(equal.selected_at, previous.selected_at);

        let newer = GrokLocator::reported(
            "session-a".to_string(),
            Some("/tmp/new/updates.jsonl".to_string()),
            Some("2026-09-22T12:00:00.3Z"),
        )
        .expect("newer repeat");
        let newer = GrokLocator::merge_report(Some(previous.clone()), newer, "SessionStart")
            .expect("newer same-UUID report advances");
        assert_eq!(
            newer.session_file.as_deref(),
            Some("/tmp/new/updates.jsonl")
        );
        assert_eq!(
            newer
                .selected_at
                .expect("advanced timestamp")
                .cmp(previous.selected_at.as_ref().expect("previous timestamp")),
            Ordering::Greater
        );
    }

    /// Enrichment can make only the selected UUID ready and inherits the
    /// selection's ordering fence, so a delayed event from A cannot replace B.
    #[farhelm_testtrace::test]
    fn enrichment_is_confined_to_the_selected_uuid() {
        let selected = GrokLocator::reported(
            "session-b".to_string(),
            None,
            Some("2026-09-22T12:00:00.2Z"),
        )
        .expect("selected B");
        let enrich_b = GrokLocator::reported(
            "session-b".to_string(),
            Some("/tmp/b/updates.jsonl".to_string()),
            None,
        )
        .expect("B enrichment");
        let enriched =
            GrokLocator::merge_report(Some(selected.clone()), enrich_b, "UserPromptSubmit")
                .expect("matching enrichment");
        assert_eq!(enriched.selected_at, selected.selected_at);
        assert_eq!(
            enriched.session_file.as_deref(),
            Some("/tmp/b/updates.jsonl")
        );

        let delayed_a = GrokLocator::reported(
            "session-a".to_string(),
            Some("/tmp/a/updates.jsonl".to_string()),
            None,
        )
        .expect("delayed A enrichment");
        assert!(
            GrokLocator::merge_report(Some(enriched), delayed_a, "Stop").is_err(),
            "an old UUID cannot enrich or replace the selected UUID"
        );
    }

    /// A prompt the caller allowed to select follows the same order as a
    /// `SessionStart`. Specified: it needs a strictly newer time and a
    /// transcript to take over from another conversation, in the selected one it
    /// only moves the time on and never back, and a `Stop` can never carry a
    /// time. A prompt without one stays confined to the selected conversation.
    /// One in the selected conversation that isn't newer than the selection adds
    /// a missing transcript path but doesn't replace a recorded one.
    ///
    /// Why: the time is all that keeps a late report from a conversation the
    /// user left from taking Restart back after a supervisor restart. It also
    /// decides which of two paths for one conversation stands (R-AZTQ6).
    #[farhelm_testtrace::test]
    fn a_selecting_prompt_follows_the_selection_order() {
        let at = |id: &str, path: bool, second: Option<&str>| {
            GrokLocator::reported(
                id.to_string(),
                path.then(|| format!("/tmp/{id}/updates.jsonl")),
                second
                    .map(|second| format!("2027-01-02T05:34:{second}Z"))
                    .as_deref(),
            )
            .unwrap()
        };
        let prompt = |previous: &GrokLocator, incoming| {
            GrokLocator::merge_report(Some(previous.clone()), incoming, "UserPromptSubmit")
        };
        let b = at("b", true, Some("10"));
        let a = prompt(&b, at("a", true, Some("10.1"))).expect("a newer prompt selects");
        assert_eq!(a.session_id, "a");
        assert_eq!(a.selected_at, at("a", false, Some("10.1")).selected_at);
        for refused in [
            at("a", true, Some("10")),
            at("a", true, Some("09")),
            at("a", false, Some("11")),
            at("a", true, None),
        ] {
            assert!(prompt(&b, refused.clone()).is_err(), "{refused:?}");
        }
        assert!(
            GrokLocator::merge_report(Some(b.clone()), at("a", true, Some("11")), "Stop").is_err(),
            "a Stop never selects"
        );

        let later = prompt(&a, at("a", false, Some("12"))).expect("a prompt in the selection");
        assert_eq!(later.selected_at, at("a", false, Some("12")).selected_at);
        assert_eq!(later.session_file, a.session_file, "the path is kept");
        let late = prompt(&later, at("a", false, Some("11"))).expect("a late prompt in it");
        assert_eq!(late.selected_at, later.selected_at);
        for second in ["12", "11"] {
            let mut moved = at("a", true, Some(second));
            moved.session_file = Some("/tmp/moved/updates.jsonl".to_string());
            let kept = prompt(&later, moved.clone()).expect("a repeat in the selection");
            assert_eq!(kept, later, "{second}: the recorded path stands");
            let filled = prompt(&at("a", false, Some("12")), moved.clone()).expect("a first path");
            assert_eq!(filled.session_file, moved.session_file, "{second}");
            assert_eq!(filled.selected_at, later.selected_at, "{second}");
        }
        assert!(
            prompt(&later, at("b", true, Some("11"))).is_err(),
            "a prompt from before the user's last one cannot take over"
        );
    }

    /// Only a prompt in a conversation that was known to be at rest for a
    /// while can mean that the user is back. Specified: a start or a `Stop`
    /// begins a rest and a prompt ends it; a prompt within five seconds of the
    /// rest, in an unlisted conversation, or after a prompt whose `Stop` never
    /// came doesn't count; an event older than the newest one changes nothing;
    /// the record survives its encoding.
    ///
    /// Why: Grok submits a prompt that was queued behind a running turn when
    /// the turn ends, even after the user left with `/new`. Taking that for a
    /// return would move Restart off the conversation the user is working in.
    #[farhelm_testtrace::test]
    fn only_a_rested_conversation_lets_a_prompt_select() {
        let mut rest = AtRest::new(time("10"));
        assert!(!rest.lets_prompt_select("a", &time("30")), "never seen");
        rest.note("SessionStart", "a", &time("10.5"));
        assert!(!rest.lets_prompt_select("a", &time("15.4")));
        assert!(!rest.lets_prompt_select("a", &time("15.5")), "exactly five");
        assert!(rest.lets_prompt_select("a", &time("15.6")));
        assert!(!rest.lets_prompt_select("b", &time("15.6")));

        rest.note("UserPromptSubmit", "a", &time("09"));
        assert!(rest.lets_prompt_select("a", &time("20")), "a late prompt");
        rest.note("UserPromptSubmit", "a", &time("20"));
        assert!(!rest.lets_prompt_select("a", &time("59")), "a turn runs");
        rest.note("Stop", "a", &time("40"));
        assert!(!rest.lets_prompt_select("a", &time("40.8")), "queued");
        rest.note("Stop", "a", &time("30"));
        assert!(!rest.lets_prompt_select("a", &time("40.8")), "a late Stop");
        assert!(rest.lets_prompt_select("a", &time("45.1")));
        assert_eq!(AtRest::parse(&rest.encode().unwrap()).unwrap(), rest);
    }

    /// Spec: without an at-rest record a prompt's time counts only in the selected conversation and only when it isn't
    /// newer. With one it always counts there, and elsewhere after a rest.
    ///
    /// Why: a Grok that ran across the upgrade has no record. Its late prompt could otherwise replace a path that works,
    /// and a newer one must not gain the right to move the selection.
    #[farhelm_testtrace::test]
    fn a_prompts_time_counts_without_an_at_rest_record_only_to_keep_the_path() {
        let selected =
            GrokLocator::reported("a".to_string(), None, Some("2027-01-02T05:46:20Z")).unwrap();
        let counts = |rest: Option<&AtRest>, id: &str, second: &str| {
            GrokLocator::prompt_time_counts(Some(&selected), rest, id, &time(second))
        };
        assert!(counts(None, "a", "19"));
        assert!(counts(None, "a", "20"));
        assert!(!counts(None, "a", "21"));
        assert!(!counts(None, "b", "19"));
        let mut rest = AtRest::new(time("10"));
        rest.note("Stop", "b", &time("11"));
        assert!(counts(Some(&rest), "a", "21"));
        assert!(counts(Some(&rest), "b", "21"));
        assert!(!counts(Some(&rest), "c", "21"));
    }

    fn time(second: &str) -> EventTime {
        EventTime::parse(&format!("2027-01-02T05:46:{second}Z")).unwrap()
    }

    /// A `Stop` that arrives after a later prompt doesn't make its conversation
    /// look at rest. Specified: one from before the prompt, or from the same
    /// moment, leaves the turn running, and only a later one ends it.
    ///
    /// Why: reports wait in separate files, so a pass can apply the prompt and
    /// the next one the older `Stop`. The prompt Grok queued behind that turn
    /// would then pass for the user's return.
    #[farhelm_testtrace::test]
    fn a_stop_older_than_the_last_prompt_is_no_rest() {
        let mut rest = AtRest::new(time("10"));
        rest.note("UserPromptSubmit", "a", &time("20"));
        for stop in ["19", "20"] {
            rest.note("Stop", "a", &time(stop));
            assert!(!rest.lets_prompt_select("a", &time("31")), "{stop}");
        }
        rest.note("Stop", "a", &time("20.1"));
        assert!(rest.lets_prompt_select("a", &time("31")));
    }

    /// An event without a time makes only its own conversation busy. Specified:
    /// one in B, listed or not, leaves A at rest; in B a `Stop` from before the
    /// event arrived, or from that moment, changes nothing and a later one ends
    /// the turn. That holds too if B's last event was dated in the future.
    ///
    /// Why: Grok's timestamp is optional. The event may be a prompt, so B can't
    /// stay at rest, but losing A's rest would keep Restart on B after the user
    /// has returned to A (R-J5WYD).
    #[farhelm_testtrace::test]
    fn an_untimed_event_makes_only_its_own_conversation_busy() {
        for (known, now) in [(None, "20"), (Some("15"), "20"), (Some("20"), "15")] {
            let mut rest = AtRest::started("a", time("10"));
            if let Some(known) = known {
                rest.note("Stop", "b", &time(known));
            }
            rest.note_untimed("b", time(now));
            assert!(rest.lets_prompt_select("a", &time("30")), "{known:?}");
            for stop in ["19", "20"] {
                rest.note("Stop", "b", &time(stop));
                assert!(!rest.lets_prompt_select("b", &time("59")), "{known:?}");
            }
            rest.note("Stop", "b", &time("21"));
            assert!(rest.lets_prompt_select("b", &time("59")), "{known:?}");
        }
    }

    /// Whatever makes the record drop a conversation, an older event can't
    /// bring it back as at rest. Specified: after the record starts, after it
    /// forgets everything, and after it drops the oldest beyond its bound, a
    /// `Stop` no newer than what it lost is ignored and a later one counts. What
    /// it keeps is unaffected.
    ///
    /// Why: the record is bounded, and reports can be overwritten unread. If
    /// losing a prompt's time let an older `Stop` count, the case above would
    /// come back whenever something had been dropped.
    #[farhelm_testtrace::test]
    fn a_dropped_conversation_needs_a_newer_stop() {
        let mut rest = AtRest::new(time("10"));
        rest.note("Stop", "a", &time("09"));
        assert!(!rest.lets_prompt_select("a", &time("59")), "before it all");

        rest.note("UserPromptSubmit", "a", &time("20"));
        rest.forget(time("15"));
        rest.note("Stop", "a", &time("19"));
        assert!(
            !rest.lets_prompt_select("a", &time("59")),
            "the lost prompt"
        );
        rest.forget(time("30"));
        rest.note("Stop", "a", &time("29"));
        assert!(!rest.lets_prompt_select("a", &time("59")), "an unknown one");
        rest.note("Stop", "a", &time("31"));
        assert!(rest.lets_prompt_select("a", &time("59")));

        // The tie matters. Only an event as old as another listed one could come back without being the oldest and
        // dropping out again at once.
        rest.note("UserPromptSubmit", "a", &time("32"));
        rest.note("Stop", "tied", &time("32"));
        for index in 1..MAX_AT_REST {
            rest.note("Stop", &format!("c{index}"), &time("41"));
        }
        assert_eq!(rest.conversations.len(), MAX_AT_REST);
        for stop in ["31.5", "32"] {
            rest.note("Stop", "a", &time(stop));
            assert!(!rest.lets_prompt_select("a", &time("59")), "{stop}");
        }
        for kept in ["tied", "c1"] {
            assert!(rest.lets_prompt_select(kept, &time("59")), "{kept}");
        }
        rest.note("Stop", "a", &time("42"));
        assert!(rest.lets_prompt_select("a", &time("59")), "a newer one");
    }

    /// Restart may go on when only the time of the last selection moved.
    /// Specified: two locators that differ in that alone match, and another
    /// UUID, path or readiness and a value of another vendor don't.
    ///
    /// Why: each prompt in the same conversation moves the time. A Restart that
    /// took this for another conversation would stop Grok and then refuse.
    #[farhelm_testtrace::test]
    fn a_newer_selection_time_is_the_same_restart_target() {
        let locator = |id: &str, file: &str, second: &str, resumable: bool| {
            let mut locator = GrokLocator::reported(
                id.to_string(),
                Some(format!("/tmp/{file}/updates.jsonl")),
                Some(&format!("2027-01-02T05:46:{second}Z")),
            )
            .unwrap();
            locator.resumable = resumable;
            locator.encode().unwrap()
        };
        let was = locator("a", "a", "10", true);
        assert!(only_selected_again(&was, &was));
        assert!(only_selected_again(&was, &locator("a", "a", "11", true)));
        for other in [
            locator("b", "a", "11", true),
            locator("a", "b", "11", true),
            locator("a", "a", "11", false),
            "pi:a".to_string(),
        ] {
            assert!(!only_selected_again(&was, &other), "{other}");
        }
        assert!(!only_selected_again("pi:a", "pi:a"));
    }
}
