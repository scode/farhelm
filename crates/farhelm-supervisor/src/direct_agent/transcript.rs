//! The bounded transcript a direct agent's runtime keeps, the bounds every
//! event is fitted to before it is kept or sent, and the catch-up snapshot
//! a viewer starts from.
//!
//! Three budgets, nested, decide what the user can see and what a
//! checkpoint costs:
//!
//! - **One event** encodes to at most [`MAX_EVENT_BYTES`]. A longer text
//!   delta is split into several; a longer tool body or prompt is cut with
//!   a marker saying how much was cut. Identifiers and labels are fitted to
//!   the stream format's own bounds (`farhelm_proto::direct_agent`), so an
//!   event the runtime keeps always validates and always encodes.
//! - **The transcript** keeps at most [`TRANSCRIPT_BYTES`] of encoded
//!   events and [`TRANSCRIPT_EVENTS`] events, dropping the oldest first and
//!   remembering that it did (`omitted`), the way a terminal's scrollback is
//!   bounded (R-B1E1E). That bound is what keeps a checkpoint far inside
//!   the agent host's `MAX_CHECKPOINT` ([`super::checkpoint`] states the
//!   whole sum).
//! - **A snapshot** is one stream message of at most the stream's output
//!   bound, holding the session's state and the most recent transcript that
//!   fits; `earlier_omitted` says when that is not all of it.
//!
//! Adjacent text and thought deltas are merged as they are kept (up to the
//! event bound), so a reply streamed a token at a time costs one event, not
//! thousands. A viewer renders a merged delta exactly as the deltas it
//! replaced.

use std::collections::VecDeque;

use farhelm_proto::direct_agent::{
    DIRECT_AGENT_MAX_ID_BYTES, DIRECT_AGENT_MAX_LABEL_BYTES, DIRECT_AGENT_MAX_OUTPUT_MESSAGE,
    DIRECT_AGENT_MAX_PATH_BYTES, DIRECT_AGENT_MAX_SNAPSHOT_EVENTS, DirectAgentOutput,
    DirectAgentSnapshot, PermissionRequest, ToolBody, ToolLocation,
};
use sha2::Digest as _;

/// The most one event encodes to. Far below the stream's output bound, so
/// a snapshot always has room for many, and a single huge diff or command
/// output cannot crowd everything else out of the transcript.
pub(crate) const MAX_EVENT_BYTES: usize = 128 * 1024;

/// The transcript's byte budget, counted as encoded events.
pub(crate) const TRANSCRIPT_BYTES: usize = 2 * 1024 * 1024;

/// The transcript's event budget.
pub(crate) const TRANSCRIPT_EVENTS: usize = 8192;

/// Room a snapshot leaves for its own envelope beyond what is measured.
const SNAPSHOT_SLACK: usize = 4 * 1024;

/// The most entries kept of any list a driver builds (plan entries,
/// permission options, tool locations and body parts, modes, configuration
/// options and choices, commands): well below the stream's own list bound,
/// so the session's state always fits a snapshot with room for transcript.
pub(crate) const MAX_KEPT_LIST: usize = 64;

/// The most bytes kept of a short label the driver shows in structured
/// controls (titles, names, option labels).
pub(crate) const MAX_KEPT_LABEL: usize = 1024;

/// `text` cut to at most `max` bytes at a character boundary, with a marker
/// when anything was cut.
pub(crate) fn clamp_text(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let marker = format!(" … [{} bytes cut]", text.len());
    let mut end = max.saturating_sub(marker.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{marker}", &text[..end])
}

/// A short label fitted to [`MAX_KEPT_LABEL`].
pub(crate) fn clamp_label(text: &str) -> String {
    clamp_text(text, MAX_KEPT_LABEL.min(DIRECT_AGENT_MAX_LABEL_BYTES))
}

/// The stream's identifier for one the agent chose. An agent's ID passes
/// through when the stream can carry it (non-empty, bounded, no control
/// character); otherwise it is replaced by a stable digest of it, so the
/// same agent ID always maps to the same stream ID and the driver can still
/// find it when the viewer echoes it back.
pub(crate) fn wire_id(id: &str) -> String {
    if fits_stream_id(id) {
        return id.to_string();
    }
    digest_id(id)
}

/// Whether the stream can carry `id` as an identifier as it is: non-empty,
/// within `DIRECT_AGENT_MAX_ID_BYTES` and free of control characters
/// (R-77XBE). What a viewer's decode would refuse.
pub(crate) fn fits_stream_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= DIRECT_AGENT_MAX_ID_BYTES && !id.chars().any(char::is_control)
}

/// The ACP driver's key for a tool call the agent named `id`: [`wire_id`]'s,
/// except that an agent ID shaped like a digest replacement ([`digest_id`])
/// is replaced by its own digest rather than passed through. Bounded and
/// valid as a stream identifier, so a checkpoint can hold it (R-77XBE).
///
/// The key matches the agent's messages about a call to the call instance
/// the driver remembers under it (`acp::AcpState::calls`); the stream ID
/// the call is shown under is minted apart from it (R-5B6V2,
/// `crates/farhelm-proto/src/direct_agent/CONTRACT.md`). Two of the
/// agent's IDs must never share a key, or one call's messages would reach
/// the other. Under [`wire_id`] they could without any hash collision: an
/// agent ID such as `id-0123…` passes through, and so can equal the digest
/// another, unsendable agent ID was replaced by. Keeping digest-shaped IDs
/// out of the pass-through makes the two kinds of key disjoint, so distinct
/// agent IDs share a key only if their 96-bit digests collide. An agent
/// that forces that collision only confuses its own calls, and it already
/// chooses what each of its requests says.
///
/// Every other agent ID maps exactly as [`wire_id`] maps it. That is what
/// lets a checkpoint from formats 1 and 2, whose running calls are listed
/// by the `wire_id` they were shown under, be adopted with each call's key
/// and stream ID both that ID. Only a call running across the upgrade whose
/// agent ID was itself digest-shaped loses the link to its later updates,
/// and is reported cancelled when its turn ends (the accepted gap R-AE47K
/// states). Other identifiers the driver keeps (modes, options, commands)
/// are only ever passed through, never replaced, so they have no digests to
/// collide with and keep [`wire_id`].
pub(crate) fn tool_wire_id(id: &str) -> String {
    if is_digest_shaped(id) {
        digest_id(id)
    } else {
        wire_id(id)
    }
}

/// The length of a digest replacement's hex part: 12 bytes of SHA-256.
const DIGEST_HEX: usize = 24;

/// The stable replacement for an agent ID the stream cannot carry as it is:
/// `id-` and 96 bits of its SHA-256, in lowercase hex. Always a valid
/// stream ID.
fn digest_id(id: &str) -> String {
    let digest = sha2::Sha256::digest(id.as_bytes());
    let hex: String = digest[..DIGEST_HEX / 2]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("id-{hex}")
}

/// Whether `id` has exactly the shape [`digest_id`] produces, and so could
/// be mistaken for one.
fn is_digest_shaped(id: &str) -> bool {
    id.strip_prefix("id-").is_some_and(|hex| {
        hex.len() == DIGEST_HEX && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

/// A path the stream can carry, or `None` (an empty or overlong path, or
/// one with NUL, which no host path holds).
pub(crate) fn wire_path(path: &str) -> Option<String> {
    (!path.is_empty() && path.len() <= DIRECT_AGENT_MAX_PATH_BYTES && !path.contains('\0'))
        .then(|| path.to_string())
}

/// Fit tool locations to the kept bounds.
pub(crate) fn fit_locations(locations: Vec<ToolLocation>) -> Vec<ToolLocation> {
    locations
        .into_iter()
        .filter_map(|location| {
            wire_path(&location.path).map(|path| ToolLocation {
                path,
                line: location.line,
            })
        })
        .take(MAX_KEPT_LIST)
        .collect()
}

/// Fit tool body parts to the kept bounds: a part whose path the stream
/// cannot carry is dropped, and the parts' text together is held to the
/// event bound (each part's share cut with a marker).
pub(crate) fn fit_body(body: Vec<ToolBody>) -> Vec<ToolBody> {
    let parts: Vec<ToolBody> = body
        .into_iter()
        .filter(|part| match part {
            ToolBody::Diff { path, .. } => wire_path(path).is_some(),
            ToolBody::Text { .. } => true,
        })
        .take(MAX_KEPT_LIST)
        .collect();
    if parts.is_empty() {
        return parts;
    }
    // Leave a quarter of the event for the rest of the event's fields and
    // for JSON escaping's growth.
    let share = (MAX_EVENT_BYTES / 4).max(1024) / parts.len();
    parts
        .into_iter()
        .map(|part| match part {
            ToolBody::Diff {
                path,
                old_text,
                new_text,
            } => ToolBody::Diff {
                path,
                old_text: old_text.map(|text| clamp_text(&text, share / 2)),
                new_text: clamp_text(&new_text, share / 2),
            },
            ToolBody::Text { text } => ToolBody::Text {
                text: clamp_text(&text, share),
            },
        })
        .collect()
}

/// Make `event` fit [`MAX_EVENT_BYTES`]: a long text or thought delta
/// becomes several, anything else that is still too large after its parts
/// were fitted has its free text cut. Events a driver builds are already
/// within the stream's identifier and list bounds; this is the size bound.
pub(crate) fn fit_event(event: DirectAgentOutput) -> Vec<DirectAgentOutput> {
    if encoded_len(&event) <= MAX_EVENT_BYTES {
        return vec![event];
    }
    // JSON can escape a byte into six, so a chunk of a sixth of the bound
    // always fits.
    let chunk = MAX_EVENT_BYTES / 6;
    match event {
        DirectAgentOutput::AssistantTextDelta { text } => split(&text, chunk)
            .map(|text| DirectAgentOutput::AssistantTextDelta { text })
            .collect(),
        DirectAgentOutput::ThoughtDelta { text } => split(&text, chunk)
            .map(|text| DirectAgentOutput::ThoughtDelta { text })
            .collect(),
        DirectAgentOutput::UserPrompt { text, attachments } => {
            vec![DirectAgentOutput::UserPrompt {
                text: clamp_text(&text, chunk),
                attachments,
            }]
        }
        DirectAgentOutput::Notice { kind, text } => vec![DirectAgentOutput::Notice {
            kind,
            text: clamp_text(&text, chunk),
        }],
        DirectAgentOutput::ToolCallStarted {
            id,
            kind,
            title,
            locations,
            body,
        } => vec![DirectAgentOutput::ToolCallStarted {
            id,
            kind,
            title,
            locations,
            body: shrink_body(body),
        }],
        DirectAgentOutput::ToolCallUpdated {
            id,
            title,
            locations,
            body,
        } => vec![DirectAgentOutput::ToolCallUpdated {
            id,
            title,
            locations,
            body: body.map(shrink_body),
        }],
        DirectAgentOutput::ToolCallFinished { id, outcome, body } => {
            vec![DirectAgentOutput::ToolCallFinished {
                id,
                outcome,
                body: body.map(shrink_body),
            }]
        }
        // A request's whole action is up to the pending requests' budget,
        // past this bound. Viewers live get it whole, and every snapshot
        // lists the requests still waiting whole beside the transcript
        // (`super::runtime`'s `emit`, R-2G0T3), so the transcript's copy is
        // only the record of what was asked: its title is cut and its
        // details left out, as nothing shows them from there.
        DirectAgentOutput::PermissionRequested(request) => {
            vec![DirectAgentOutput::PermissionRequested(PermissionRequest {
                title: clamp_text(&request.title, chunk),
                locations: Vec::new(),
                body: Vec::new(),
                ..request
            })]
        }
        // Everything else is bounded by its parts' own bounds, which the
        // drivers apply when they build it.
        other => vec![other],
    }
}

/// A tool body cut to a sixth of the event bound in all.
fn shrink_body(body: Vec<ToolBody>) -> Vec<ToolBody> {
    let share = (MAX_EVENT_BYTES / 6) / body.len().max(1);
    body.into_iter()
        .map(|part| match part {
            ToolBody::Diff {
                path,
                old_text,
                new_text,
            } => ToolBody::Diff {
                path,
                old_text: old_text.map(|text| clamp_text(&text, share / 2)),
                new_text: clamp_text(&new_text, share / 2),
            },
            ToolBody::Text { text } => ToolBody::Text {
                text: clamp_text(&text, share),
            },
        })
        .collect()
}

/// `text` in pieces of at most `max` bytes, split at character boundaries.
fn split(text: &str, max: usize) -> impl Iterator<Item = String> + '_ {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let mut end = rest.len().min(max);
        while !rest.is_char_boundary(end) {
            end -= 1;
        }
        let (head, tail) = rest.split_at(end);
        rest = tail;
        Some(head.to_string())
    })
}

/// The encoded size of `event`.
pub(crate) fn encoded_len(event: &DirectAgentOutput) -> usize {
    serde_json::to_vec(event).map_or(usize::MAX, |bytes| bytes.len())
}

/// The kept transcript: events in order, oldest first, within
/// [`TRANSCRIPT_BYTES`] and [`TRANSCRIPT_EVENTS`].
#[derive(Debug, Clone, Default)]
pub(crate) struct Transcript {
    events: VecDeque<(DirectAgentOutput, usize)>,
    bytes: usize,
    /// Events were dropped from the front (or lost before this transcript
    /// was restored): what is kept is not the whole conversation.
    pub(crate) omitted: bool,
}

impl Transcript {
    /// A transcript holding `events`, as restored from a checkpoint, with
    /// the budget applied again.
    pub(crate) fn from_events(events: Vec<DirectAgentOutput>, omitted: bool) -> Self {
        let mut transcript = Transcript {
            omitted,
            ..Transcript::default()
        };
        for event in events {
            transcript.push(event);
        }
        transcript
    }

    /// Keep one event (already fitted with [`fit_event`]). A snapshot or a
    /// phase change is never kept: neither is an event of the conversation,
    /// and a snapshot's transcript may hold neither (R-6A50T). The runtime
    /// never pushes either; this also drops one a restored checkpoint holds,
    /// which would otherwise make every later snapshot one a viewer refuses.
    pub(crate) fn push(&mut self, event: DirectAgentOutput) {
        if matches!(
            event,
            DirectAgentOutput::Snapshot(_) | DirectAgentOutput::PhaseChanged { .. }
        ) {
            return;
        }
        let len = encoded_len(&event);
        if let Some((last, last_len)) = self.events.back_mut()
            && let Some((kept, added, empty)) = mergeable(last, &event)
        {
            // JSON escapes a string character by character, so the merged
            // event encodes to both encodings less one empty delta's: no
            // need to encode the merged text again for every chunk.
            let new_len = *last_len + len - empty;
            if new_len <= MAX_EVENT_BYTES {
                kept.push_str(added);
                self.bytes = self.bytes - *last_len + new_len;
                *last_len = new_len;
                self.trim();
                return;
            }
        }
        self.bytes += len;
        self.events.push_back((event, len));
        self.trim();
    }

    fn trim(&mut self) {
        while self.events.len() > TRANSCRIPT_EVENTS
            || (self.bytes > TRANSCRIPT_BYTES && self.events.len() > 1)
        {
            if let Some((_, len)) = self.events.pop_front() {
                self.bytes -= len;
                self.omitted = true;
            }
        }
    }

    pub(crate) fn events(&self) -> impl DoubleEndedIterator<Item = &DirectAgentOutput> {
        self.events.iter().map(|(event, _)| event)
    }

    pub(crate) fn len(&self) -> usize {
        self.events.len()
    }

    /// The encoded bytes the transcript holds.
    #[cfg(test)]
    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }
}

/// When `next` continues `last` (deltas of the same kind): `last`'s text to
/// append to, `next`'s text, and the encoded length of an empty delta of
/// that kind.
///
/// Merging in place matters for a long reply: an agent streams it in small
/// chunks, and rebuilding and re-encoding the whole merged event for each
/// one made a flood of chunks (a re-adoption replaying a full journal)
/// cost the square of the event's size.
fn mergeable<'a>(
    last: &'a mut DirectAgentOutput,
    next: &'a DirectAgentOutput,
) -> Option<(&'a mut String, &'a str, usize)> {
    match (last, next) {
        (
            DirectAgentOutput::AssistantTextDelta { text: a },
            DirectAgentOutput::AssistantTextDelta { text: b },
        ) => Some((
            a,
            b,
            encoded_len(&DirectAgentOutput::AssistantTextDelta {
                text: String::new(),
            }),
        )),
        (
            DirectAgentOutput::ThoughtDelta { text: a },
            DirectAgentOutput::ThoughtDelta { text: b },
        ) => Some((
            a,
            b,
            encoded_len(&DirectAgentOutput::ThoughtDelta {
                text: String::new(),
            }),
        )),
        _ => None,
    }
}

/// The catch-up snapshot for a viewer: `state` (the session's meta, plan,
/// turn, pending permissions and queued prompts) and the most recent
/// transcript that fits one stream message.
///
/// The state is always whole when it takes at most half the stream's
/// output bound; when it takes more (an agent advertising enormous lists),
/// its least important parts give way, in order, until it does: commands,
/// configuration choices other than the current one, the plan's tail,
/// modes other than the current one, and the configuration options' tail.
/// Pending permissions and queued prompts never give way: a viewer must be
/// able to answer every request, and would take a missing queued prompt
/// for an unsent one.
///
/// So the result fits the bound whatever the agent advertised, as long as
/// the pending permissions, the queued prompts, the current mode and the
/// turn fit half of it. The drivers' budgets keep them there: the ACP
/// driver's `MAX_PENDING_PERMISSION_BYTES` (a quarter of the bound) and
/// `MAX_QUEUED_PROMPT_BYTES` (an eighth), and one mode's fields at most
/// [`MAX_KEPT_LABEL`] and [`DIRECT_AGENT_MAX_ID_BYTES`] bytes before
/// escaping, which together stay under half.
pub(crate) fn snapshot(
    mut state: DirectAgentSnapshot,
    transcript: &Transcript,
) -> DirectAgentOutput {
    let limit = DIRECT_AGENT_MAX_OUTPUT_MESSAGE - SNAPSHOT_SLACK;
    state.transcript.clear();
    let base_len =
        |state: &DirectAgentSnapshot| encoded_len(&DirectAgentOutput::Snapshot(state.clone()));
    if base_len(&state) > limit / 2 {
        state.meta.commands.clear();
    }
    if base_len(&state) > limit / 2 {
        for option in &mut state.meta.config_options {
            let current = option.current.clone();
            option.choices.retain(|choice| choice.id == current);
        }
    }
    while base_len(&state) > limit / 2 && !state.plan.is_empty() {
        state.plan.truncate(state.plan.len() / 2);
    }
    if base_len(&state) > limit / 2 {
        let current = state.meta.current_mode.clone();
        state
            .meta
            .modes
            .retain(|mode| Some(&mode.id) == current.as_ref());
    }
    while base_len(&state) > limit / 2 && !state.meta.config_options.is_empty() {
        let keep = state.meta.config_options.len() / 2;
        state.meta.config_options.truncate(keep);
    }
    let mut used = base_len(&state);
    let mut kept = Vec::new();
    for event in transcript.events().rev() {
        // Each event adds its own bytes and a separating comma.
        let len = encoded_len(event) + 1;
        if used + len > limit || kept.len() >= DIRECT_AGENT_MAX_SNAPSHOT_EVENTS {
            break;
        }
        used += len;
        kept.push(event.clone());
    }
    kept.reverse();
    state.earlier_omitted = transcript.omitted || kept.len() < transcript.len();
    state.transcript = kept;
    DirectAgentOutput::Snapshot(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::direct_agent::{DirectAgentPhase, NoticeKind, SessionMeta};

    fn snapshot_state() -> DirectAgentSnapshot {
        DirectAgentSnapshot {
            phase: DirectAgentPhase::Ready,
            run: farhelm_proto::FailedRun::Id([0xff; 16]),
            meta: SessionMeta::default(),
            plan: Vec::new(),
            turn: None,
            pending_permissions: Vec::new(),
            queued_prompts: Vec::new(),
            transcript: Vec::new(),
            earlier_omitted: false,
        }
    }

    /// Why: merged deltas are counted against the transcript's byte budget
    /// without encoding the merged text again, which is right only because
    /// JSON escapes a string one character at a time; text that needs
    /// escaping is where a shortcut would go wrong.
    ///
    /// Specified: after merging deltas full of quotes, backslashes, control
    /// characters and non-ASCII text, the kept byte count equals the merged
    /// event's actual encoding.
    #[test]
    fn merged_deltas_count_their_exact_encoded_size() {
        let mut transcript = Transcript::default();
        for chunk in [
            "a \"quoted\" ",
            "back\\slash ",
            "tab\tnew\nline ",
            "\u{1}ctl ",
            "ünï ☃",
        ] {
            transcript.push(DirectAgentOutput::AssistantTextDelta { text: chunk.into() });
        }
        let events: Vec<_> = transcript.events().cloned().collect();
        assert_eq!(events.len(), 1, "{events:?}");
        assert_eq!(transcript.bytes(), encoded_len(&events[0]));
    }

    /// Why: a reply streamed a token at a time would otherwise cost one
    /// transcript event per token and push the conversation out of the
    /// event budget within one long answer.
    ///
    /// Specified: adjacent text deltas merge into one event, thought deltas
    /// likewise, and a different event in between ends the merge.
    #[test]
    fn adjacent_deltas_merge_into_one_event() {
        let mut transcript = Transcript::default();
        for word in ["Hel", "lo", " world"] {
            transcript.push(DirectAgentOutput::AssistantTextDelta { text: word.into() });
        }
        transcript.push(DirectAgentOutput::ThoughtDelta { text: "a".into() });
        transcript.push(DirectAgentOutput::ThoughtDelta { text: "b".into() });
        transcript.push(DirectAgentOutput::AssistantTextDelta { text: "!".into() });
        let events: Vec<_> = transcript.events().cloned().collect();
        assert_eq!(
            events,
            vec![
                DirectAgentOutput::AssistantTextDelta {
                    text: "Hello world".into()
                },
                DirectAgentOutput::ThoughtDelta { text: "ab".into() },
                DirectAgentOutput::AssistantTextDelta { text: "!".into() },
            ]
        );
    }

    /// Why: the transcript's bound is what keeps every checkpoint far
    /// inside the agent host's permanent `MAX_CHECKPOINT`; a transcript that
    /// grew with the conversation would eventually make checkpointing fail.
    ///
    /// Specified: past the byte budget the oldest events go first, the
    /// newest stay, and the transcript remembers that it dropped some.
    #[test]
    fn the_transcript_drops_its_oldest_events_past_its_budget() {
        let mut transcript = Transcript::default();
        let text = "x".repeat(60 * 1024);
        for index in 0..100 {
            transcript.push(DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                text: format!("{index} {text}"),
            });
        }
        assert!(transcript.bytes() <= TRANSCRIPT_BYTES);
        assert!(transcript.omitted);
        let last = transcript.events().last().expect("events kept");
        assert!(matches!(last, DirectAgentOutput::Notice { text, .. } if text.starts_with("99 ")));
    }

    /// Why: an event over the stream's bound would end the viewer's
    /// attachment and could never be replayed; a huge reply must arrive
    /// whole as several deltas rather than be refused.
    ///
    /// Specified: a text delta over the event bound splits into deltas that
    /// each fit and together hold the whole text; a huge tool body is cut
    /// with a marker and fits.
    #[test]
    fn oversized_events_are_split_or_cut_to_fit() {
        let text = "é".repeat(200 * 1024);
        let pieces = fit_event(DirectAgentOutput::AssistantTextDelta { text: text.clone() });
        assert!(pieces.len() > 1);
        let mut joined = String::new();
        for piece in &pieces {
            assert!(encoded_len(piece) <= MAX_EVENT_BYTES);
            let DirectAgentOutput::AssistantTextDelta { text } = piece else {
                panic!("a delta splits into deltas")
            };
            joined.push_str(text);
        }
        assert_eq!(joined, text);

        let tool = fit_event(DirectAgentOutput::ToolCallFinished {
            id: "t1".into(),
            outcome: farhelm_proto::direct_agent::ToolOutcome::Completed,
            body: Some(vec![ToolBody::Text {
                text: "\u{1}".repeat(400 * 1024),
            }]),
        });
        assert_eq!(tool.len(), 1);
        assert!(encoded_len(&tool[0]) <= MAX_EVENT_BYTES);
    }

    /// Why: every attach starts with a snapshot, and one over the stream's
    /// output bound would refuse every attach for good. The parts a snapshot
    /// never drops (pending permissions, queued prompts) are held to byte
    /// budgets by the driver, and the rest of the state gives way; this pins
    /// that those budgets and the trimming together always fit, at the
    /// worst an agent can push them to. Labels made of control characters
    /// encode to six times their length, and identifiers full of quotes to
    /// twice, which is where a size argued from raw lengths goes wrong.
    ///
    /// Specified: with the most pending permission requests the driver
    /// holds, filling their byte budget; a full prompt queue filling its
    /// budget; 64 modes, configuration options with 64 choices each,
    /// commands and plan entries, every label 1 KiB of control characters
    /// and every identifier at the identifier bound, full of quotes; and a
    /// full transcript, the snapshot encodes within the bound, keeping every
    /// pending request, every queued prompt and the current mode.
    #[test]
    fn the_largest_session_state_still_fits_a_snapshot() {
        use crate::direct_agent::acp::{
            MAX_PENDING_PERMISSION_BYTES, MAX_PENDING_PERMISSIONS, MAX_QUEUED_PROMPT_BYTES,
            MAX_QUEUED_PROMPTS,
        };
        use farhelm_proto::direct_agent::{
            ActiveTurn, CommandInfo, ConfigCategory, ConfigChoice, ConfigOption, ModeInfo,
            PermissionOption, PermissionOptionKind, PermissionRequest, PlanEntry, PlanStatus,
            QueuedPrompt,
        };
        let label = || "\u{1}".repeat(MAX_KEPT_LABEL);
        // A distinct identifier at the identifier bound, quotes after its tag.
        let id = |tag: String| {
            let quotes = DIRECT_AGENT_MAX_ID_BYTES - tag.len();
            format!("{tag}{}", "\"".repeat(quotes))
        };
        let list =
            |make: &dyn Fn(usize) -> String| (0..MAX_KEPT_LIST).map(make).collect::<Vec<_>>();

        let modes: Vec<ModeInfo> = list(&|index| id(format!("m{index}")))
            .into_iter()
            .map(|id| ModeInfo {
                id,
                name: label(),
                description: Some(label()),
            })
            .collect();
        let current_mode = modes[MAX_KEPT_LIST - 1].id.clone();
        let config_options = (0..MAX_KEPT_LIST)
            .map(|option| {
                let choices: Vec<ConfigChoice> = (0..MAX_KEPT_LIST)
                    .map(|choice| ConfigChoice {
                        id: id(format!("c{option}.{choice}")),
                        name: label(),
                    })
                    .collect();
                ConfigOption {
                    id: id(format!("o{option}")),
                    name: label(),
                    category: ConfigCategory::Other,
                    current: choices[0].id.clone(),
                    choices,
                }
            })
            .collect();
        let commands = list(&|index| id(format!("k{index}")))
            .into_iter()
            .map(|name| CommandInfo {
                name,
                description: Some(label()),
            })
            .collect();
        let plan = (0..MAX_KEPT_LIST)
            .map(|_| PlanEntry {
                content: label(),
                status: PlanStatus::Pending,
            })
            .collect();

        // As many control-character options per request as keeps all of
        // them within their byte budget together.
        let request = |index: usize, options: usize| PermissionRequest {
            request_id: format!("p{index}"),
            tool_call: Some(id(format!("t{index}"))),
            title: label(),
            locations: Vec::new(),
            body: Vec::new(),
            options: (0..options)
                .map(|option| PermissionOption {
                    id: format!("o{option}"),
                    label: label(),
                    kind: PermissionOptionKind::AllowOnce,
                })
                .collect(),
        };
        let size = |request: &PermissionRequest| serde_json::to_vec(request).unwrap().len();
        let mut options = 1;
        while size(&request(0, options + 1)) * MAX_PENDING_PERMISSIONS
            <= MAX_PENDING_PERMISSION_BYTES
        {
            options += 1;
        }
        let pending_permissions: Vec<PermissionRequest> = (0..MAX_PENDING_PERMISSIONS)
            .map(|index| request(index, options))
            .collect();
        let permission_bytes: usize = pending_permissions.iter().map(size).sum();
        assert!(permission_bytes <= MAX_PENDING_PERMISSION_BYTES);
        assert!(
            permission_bytes > MAX_PENDING_PERMISSION_BYTES * 3 / 4,
            "premise: the requests nearly fill their budget ({permission_bytes})"
        );

        // The driver measures a queued prompt with its attachments field
        // always present, so this is a little more than it would let in.
        let prompt_text = "\u{1}".repeat(MAX_QUEUED_PROMPT_BYTES / MAX_QUEUED_PROMPTS / 6 - 8);
        let queued_prompts: Vec<QueuedPrompt> = (0..MAX_QUEUED_PROMPTS)
            .map(|_| QueuedPrompt {
                text: prompt_text.clone(),
                attachments: Vec::new(),
            })
            .collect();
        let queued_bytes: usize = queued_prompts
            .iter()
            .map(|prompt| serde_json::to_vec(prompt).unwrap().len())
            .sum();
        assert!(
            queued_bytes > MAX_QUEUED_PROMPT_BYTES * 3 / 4,
            "premise: the queue nearly fills its budget ({queued_bytes})"
        );

        let state = DirectAgentSnapshot {
            phase: DirectAgentPhase::Ready,
            run: farhelm_proto::FailedRun::Id([0xff; 16]),
            meta: SessionMeta {
                modes,
                current_mode: Some(current_mode.clone()),
                config_options,
                commands,
                mid_turn_prompts: true,
            },
            plan,
            turn: Some(ActiveTurn {
                turn: u64::MAX,
                started_at_ms: u64::MAX,
            }),
            pending_permissions: pending_permissions.clone(),
            queued_prompts: queued_prompts.clone(),
            transcript: Vec::new(),
            earlier_omitted: false,
        };
        let mut transcript = Transcript::default();
        for index in 0..400 {
            transcript.push(DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                text: format!("{index} {}", "\u{1}".repeat(8 * 1024)),
            });
        }

        let snapshot = snapshot(state, &transcript);
        let bytes = snapshot
            .encode()
            .expect("the snapshot encodes within the bound");
        assert!(bytes.len() <= DIRECT_AGENT_MAX_OUTPUT_MESSAGE);
        let DirectAgentOutput::Snapshot(state) = snapshot else {
            panic!("a snapshot")
        };
        assert_eq!(state.pending_permissions, pending_permissions);
        assert_eq!(state.queued_prompts, queued_prompts);
        assert_eq!(state.meta.current_mode.as_ref(), Some(&current_mode));
        assert!(
            state.meta.modes.iter().any(|mode| mode.id == current_mode),
            "the current mode is kept"
        );
        assert!(!state.transcript.is_empty(), "room is left for transcript");
    }

    /// Why: a snapshot over the stream's output bound would refuse every
    /// attach; it must instead carry as much recent transcript as fits.
    ///
    /// Specified: a full transcript yields a snapshot within the bound that
    /// ends with the newest event and says earlier events were omitted.
    #[test]
    fn a_snapshot_fits_one_message_and_keeps_the_newest_events() {
        let mut transcript = Transcript::default();
        for index in 0..400 {
            transcript.push(DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                text: format!("{index} {}", "y".repeat(8 * 1024)),
            });
        }
        let snapshot = snapshot(snapshot_state(), &transcript);
        let bytes = snapshot.encode().expect("a snapshot always encodes");
        assert!(bytes.len() <= DIRECT_AGENT_MAX_OUTPUT_MESSAGE);
        let DirectAgentOutput::Snapshot(state) = snapshot else {
            panic!("a snapshot")
        };
        assert!(state.earlier_omitted);
        assert!(
            matches!(state.transcript.last(), Some(DirectAgentOutput::Notice { text, .. }) if text.starts_with("399 "))
        );
    }

    /// Why: identifiers are echoed back by viewers and must survive the
    /// stream's identifier checks; an agent may use any string.
    ///
    /// Specified: a valid ID passes through; an invalid one maps to the same
    /// stable replacement every time, which the stream accepts.
    #[test]
    fn agent_ids_become_stable_stream_ids() {
        assert_eq!(wire_id("call_1"), "call_1");
        let bad = "line\nbreak";
        assert_eq!(wire_id(bad), wire_id(bad));
        assert_ne!(wire_id(bad), bad);
        assert!(!wire_id(&"x".repeat(1000)).chars().any(char::is_control));
        assert!(wire_id("").starts_with("id-"));
    }

    /// Why: the driver's key for an agent's tool call ID is what binds the
    /// agent's updates, endings and permission requests to the call they
    /// are about. Under `wire_id` an agent's literal `id-…` ID can equal the
    /// digest another agent ID was replaced by, and the two calls then
    /// share every update and the ask bar's details (the trailing review's
    /// carried-tool finding, R-N40W8).
    ///
    /// Specified: an agent ID shaped exactly like a digest replacement maps
    /// to its own digest, never to itself, so it cannot equal the
    /// replacement of the unsendable ID it mimics; the mapping is stable;
    /// any other ID maps as `wire_id` maps it, so the IDs older checkpoints
    /// hold keep naming the same calls. An ID that only resembles the shape
    /// (uppercase hex, another length) passes through.
    #[test]
    fn tool_ids_keep_pass_throughs_apart_from_digests() {
        let unsendable = "line\nbreak";
        let mimic = wire_id(unsendable);
        assert!(is_digest_shaped(&mimic), "premise: {mimic}");
        assert_eq!(tool_wire_id(unsendable), mimic);
        assert_ne!(tool_wire_id(&mimic), mimic);
        assert_eq!(tool_wire_id(&mimic), tool_wire_id(&mimic));
        assert!(is_digest_shaped(&tool_wire_id(&mimic)));
        let uppercase = format!("id-{}", mimic["id-".len()..].to_uppercase());
        let short = mimic[..mimic.len() - 1].to_string();
        for ordinary in ["call_1", "id-1", "toolu_01ABC", &uppercase, &short] {
            assert_eq!(tool_wire_id(ordinary), wire_id(ordinary), "{ordinary}");
        }
        assert_eq!(tool_wire_id(&"x".repeat(1000)), wire_id(&"x".repeat(1000)));
    }
}
