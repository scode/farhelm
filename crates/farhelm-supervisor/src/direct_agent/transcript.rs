//! The bounded transcript a direct agent's runtime keeps, the bounds every
//! event is fitted to before it is kept or sent, and the catch-up snapshot
//! a viewer starts from.
//!
//! Three budgets, nested, decide what the user can see and what a
//! checkpoint costs:
//!
//! - **One event** encodes to at most [`MAX_EVENT_BYTES`]. A longer text
//!   append splits into several deltas. A replacement has to fit in one
//!   event, so a long replacement gets a cut marker. A long tool body shares its allowance
//!   among the parts that need it. Count live edits before cutting
//!   them (R-BGGMT). The whole encoded event must fit too, paths and
//!   escaping included. Missing parts are
//!   counted separately from missing paths (R-PS4ZX).
//!   Identifiers and labels are fitted to the
//!   stream format's own bounds (`farhelm_proto::direct_agent`), so an
//!   event the runtime keeps always validates and always encodes. A live
//!   queue update is the exception: it is never kept, and the queue's own
//!   budget bounds it (R-ACCKR), at worst a little past this bound.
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
//! While the run starts or after its start failed, the current run's
//! checkout-preparation notices say how the start is going or why it
//! failed (R-20EX4), and a `session/load` replay puts them ahead of a
//! conversation that can be longer than either bound. A snapshot reserves
//! space for the first notices still in the transcript. The transcript
//! itself always drops the oldest event first (R-PS4ZX, R-ZE9PQ, R-6A50T).
//!
//! Adjacent text and thought deltas are merged as they are kept (up to the
//! event bound), so a reply streamed a token at a time costs one event, not
//! thousands. A viewer renders a merged delta exactly as the deltas it
//! replaced. When a tool update supplies a body, it replaces the whole
//! previous one. Keep only the last body update for each running call.

use std::collections::{HashMap, VecDeque};

use farhelm_proto::direct_agent::{
    CUT_DIFF_TEXT, ContextUsage, DIRECT_AGENT_MAX_ID_BYTES, DIRECT_AGENT_MAX_LABEL_BYTES,
    DIRECT_AGENT_MAX_OUTPUT_MESSAGE, DIRECT_AGENT_MAX_PATH_BYTES, DIRECT_AGENT_MAX_SNAPSHOT_EVENTS,
    DirectAgentOutput, DirectAgentPhase, DirectAgentSnapshot, NoticeKind, PatchKind,
    PermissionRequest, PlanEntry, RESTART_SEPARATOR, SessionMeta, ToolBody, ToolDiffTotals,
    ToolLocation, ToolOutcome, diff_as_drawn, diff_common_lines, diff_line_counts,
    patch_line_counts,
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

/// Room for the snapshot envelope and the optional context reading.
/// Even two 20-digit counts cost at most 68 bytes including keys,
/// braces and a separating comma.
const SNAPSHOT_SLACK: usize = 4 * 1024;

/// The most encoded bytes of the current run's checkout-preparation notices
/// kept ahead of a longer transcript while the run starts or failed: an
/// eighth of a snapshot, so the newest events keep most of it.
pub(crate) const PINNED_NOTICE_BYTES: usize = DIRECT_AGENT_MAX_OUTPUT_MESSAGE / 8;

/// The most current-run checkout-preparation notices kept ahead of a longer
/// transcript, beside [`PINNED_NOTICE_BYTES`].
pub(crate) const PINNED_NOTICE_EVENTS: usize = 64;

/// The most entries kept of any list a driver builds (plan entries,
/// permission options, tool locations and body parts, modes, configuration
/// options and choices, commands): well below the stream's own list bound,
/// so the session's state always fits a snapshot with room for transcript.
/// Most lists are cut to it. A permission request with more options is
/// cancelled instead, and R-2G0T3 states the number, so changing it changes
/// that rule.
pub(crate) const MAX_KEPT_LIST: usize = 64;

/// The most bytes kept of a short label the driver shows in structured
/// controls (titles, names, option labels). Longer ones are cut, except in
/// a waiting permission request: its title is held whole, and an option's
/// wording past this cancels the request. R-2G0T3 states that number.
pub(crate) const MAX_KEPT_LABEL: usize = 1024;

/// `text` cut to at most `max` bytes at a character boundary, with a marker
/// when anything was cut.
///
/// The number in the marker is how many bytes of `text` this cut left out,
/// not how long `text` was, so the user can tell a little missing from
/// almost everything. It knows nothing of an earlier cut: a text cut twice
/// names only what the second cut took, so a caller that can cuts once.
pub(crate) fn clamp_text(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let marker = |cut: usize| format!(" … [{cut} bytes cut]");
    // How many digits the number has depends on where the cut falls, which
    // depends on the room the marker leaves. The whole length has at least as
    // many digits as any part of it, so room for that is always enough.
    let end = text.floor_char_boundary(max.saturating_sub(marker(text.len()).len()));
    format!("{}{}", &text[..end], marker(text.len() - end))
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

/// Fit the live drawer, counting before the part cap and the text cut
/// (R-BGGMT). A path the stream cannot carry isn't a displayable part.
/// Totals can still be provisional. Only [`fit_event`]'s result is ready
/// for viewers, once paths and JSON escapes count toward the size bound.
pub(crate) fn fit_body(body: Vec<ToolBody>) -> (Vec<ToolBody>, Option<ToolDiffTotals>, u32) {
    fit_body_with_omitted(body, 0, false)
}

/// Include parts the driver couldn't show in the drawer's count. An unreadable
/// diff also rules out whole-call totals, even if other diffs fit (R-BGGMT).
/// If a path won't fit, keep the totals for [`fit_event`] in case the
/// encoded event needs a cut. By then a recount would miss that edit.
pub(crate) fn fit_body_with_omitted(
    mut body: Vec<ToolBody>,
    extra_omitted: u32,
    unknown_diffs: bool,
) -> (Vec<ToolBody>, Option<ToolDiffTotals>, u32) {
    // An unusable path exempts the part from omitted_parts (R-PS4ZX).
    // Its changed lines are still known and belong in any totals we send.
    let totals = if unknown_diffs {
        None
    } else {
        whole_counts(&body)
    };
    let original_len = body.len();
    body.retain(|part| match part {
        ToolBody::Diff { path, .. } => wire_path(path).is_some(),
        ToolBody::Patch { path, kind, .. } => {
            wire_path(path).is_some()
                && !matches!(kind, PatchKind::Update { move_path: Some(dest) } if wire_path(dest).is_none())
        }
        ToolBody::Text { .. } => true,
    });
    let path_dropped = body.len() < original_len;
    let omitted = extra_omitted.saturating_add(body.len().saturating_sub(MAX_KEPT_LIST) as u32);
    body.truncate(MAX_KEPT_LIST);
    for part in &mut body {
        if let ToolBody::Diff {
            old_text, new_text, ..
        } = part
        {
            (*old_text, *new_text) = diff_as_drawn(old_text.as_deref(), new_text);
        }
    }
    cut_body_text(&mut body, MAX_EVENT_BYTES / 4);
    let lost = omitted > 0 || has_truncated_diff(&body);
    (body, totals.filter(|_| lost || path_dropped), omitted)
}

/// The most bytes of text the event that `with_text` builds can hold and still encode within [`MAX_EVENT_BYTES`],
/// whatever the text is.
///
/// JSON can spell one byte as six (`\u0001`), so the text gets a sixth of what the rest of the event leaves. A restore
/// replaces an event past the bound with a notice that it can't be read (R-HADPJ).
///
/// The room is 0 when the rest alone passes the bound. [`split`] would never end with that, but the events it is used
/// for hold nothing else that can grow.
fn text_room(with_text: impl Fn(String) -> DirectAgentOutput) -> usize {
    MAX_EVENT_BYTES.saturating_sub(encoded_len(&with_text(String::new()))) / 6
}

/// Enough of the last retained event to continue unkeyed chunks without
/// copying the growing text. ACP and old checkpoints have the same rule.
#[derive(Debug)]
pub(crate) struct TextTail {
    thought: bool,
    item_id: String,
    revision: u64,
}

impl TextTail {
    /// A different kind of event ends the preceding block.
    pub(super) fn of(event: &DirectAgentOutput) -> Option<Self> {
        match event {
            DirectAgentOutput::AssistantTextDelta {
                item_id, revision, ..
            }
            | DirectAgentOutput::ThoughtDelta {
                item_id, revision, ..
            } => Some(Self {
                thought: matches!(event, DirectAgentOutput::ThoughtDelta { .. }),
                item_id: item_id.clone(),
                revision: *revision,
            }),
            _ => None,
        }
    }
}

/// Continue adjacent chunks of one kind across checkpoints. Every piece
/// of a split event has its own revision, so continue from the last piece.
pub(super) fn append_text(
    run_tag: u64,
    number: u128,
    thought: bool,
    text: String,
    observed_at_ms: Option<u64>,
    previous: Option<TextTail>,
) -> DirectAgentOutput {
    let (item_id, revision) = match previous {
        Some(tail) if tail.thought == thought && tail.revision < u64::MAX => {
            (tail.item_id, tail.revision + 1)
        }
        _ => (format!("i{run_tag:016x}-{number}"), 1),
    };
    if thought {
        DirectAgentOutput::ThoughtDelta {
            item_id,
            revision,
            replace: false,
            text,
        }
    } else {
        DirectAgentOutput::AssistantTextDelta {
            item_id,
            revision,
            replace: false,
            text,
            observed_at_ms,
        }
    }
}

/// Replacements must reach the viewer in one step. Only an append can
/// split, since no prefix of a replacement is a valid revision to show.
/// The widest revision reserves room for all pieces even at digit changes.
fn fit_text(
    text: String,
    revision: u64,
    replace: bool,
    build: impl Fn(String, u64) -> DirectAgentOutput,
) -> Vec<DirectAgentOutput> {
    let room = text_room(|text| build(text, u64::MAX));
    // A damaged checkpoint can leave too few revisions to number
    // even the pieces of this one append. Cut it in that case too.
    if replace || revision.checked_add(text.len() as u64).is_none() {
        return vec![build(clamp_text(&text, room), revision)];
    }
    split(&text, room)
        .enumerate()
        .map(|(i, text)| build(text, revision + i as u64))
        .collect()
}

/// Make `event` fit [`MAX_EVENT_BYTES`]. A long text or thought append
/// becomes several. Anything else that is still too large after its parts
/// were fitted has its free text cut. Events a driver builds are already
/// within the stream's identifier and list bounds; this is the size bound.
///
/// Every tool call event and every permission request comes out within the
/// bound, measured as the whole encoded event, paths and labels included,
/// whatever escaping does to them ([`cut_tool_event`],
/// [`cut_permission_record`]). For a tool call event, the runtime keeps,
/// sends and checkpoints only what this returns, and a restore fits each
/// event again, so a readable tool event a checkpoint holds is kept on
/// restore with any new cuts marked, never skipped (R-PS4ZX, R-HADPJ):
/// skipping an update would show the call as an earlier update left it. A
/// permission request is different: what this returns is only the
/// transcript's record of it, while the pending request, details and all,
/// is sent and checkpointed whole outside this function (R-2G0T3). The
/// session's meta and plan give way the way a snapshot's do ([`fit_meta`],
/// [`fit_plan`]): the driver keeps them whole, and only what viewers are
/// sent live is cut, since a live event past the stream's bound would end
/// every viewer's attachment. Neither is kept in the transcript at all
/// ([`Transcript::push`]).
pub(crate) fn fit_event(mut event: DirectAgentOutput) -> Vec<DirectAgentOutput> {
    if let DirectAgentOutput::SessionMetaUpdated(meta) = &mut event
        && meta.context.is_some()
        && !context_fits(meta)
    {
        meta.context = None;
    }
    // A dropped path alone doesn't warrant sending totals (R-PS4ZX).
    // Set them aside before measuring so they can't cause a cut themselves.
    let provisional = tool_body_mut(&mut event).and_then(|(body, totals, omitted)| {
        if totals.is_some() && *omitted == 0 && !has_truncated_diff(body) {
            totals.take()
        } else {
            None
        }
    });
    if encoded_len(&event) <= MAX_EVENT_BYTES {
        return vec![event];
    }
    match event {
        DirectAgentOutput::AssistantTextDelta {
            item_id,
            revision,
            replace,
            text,
            observed_at_ms,
        } => fit_text(text, revision, replace, |text, revision| {
            DirectAgentOutput::AssistantTextDelta {
                item_id: item_id.clone(),
                revision,
                replace,
                text,
                observed_at_ms,
            }
        }),
        DirectAgentOutput::ThoughtDelta {
            item_id,
            revision,
            replace,
            text,
        } => fit_text(text, revision, replace, |text, revision| {
            DirectAgentOutput::ThoughtDelta {
                item_id: item_id.clone(),
                revision,
                replace,
                text,
            }
        }),
        DirectAgentOutput::UserPrompt {
            synthetic,
            text,
            attachments,
            recordings: _,
            prompt_id,
        } => {
            // Instruction offsets describe the original text. Don't let
            // a viewer fold any part of a truncated prompt. The ID stays:
            // a viewer that lost its connection settles its prompt by it,
            // and would call a sent prompt unsent without it (R-A70GF).
            let prompt = |text| DirectAgentOutput::UserPrompt {
                synthetic,
                text,
                attachments: attachments.clone(),
                recordings: Vec::new(),
                prompt_id: prompt_id.clone(),
            };
            vec![prompt(clamp_text(&text, text_room(prompt)))]
        }
        DirectAgentOutput::Notice { kind, text } => {
            let notice = |text| DirectAgentOutput::Notice { kind, text };
            vec![notice(clamp_text(&text, text_room(notice)))]
        }
        DirectAgentOutput::ToolCallStarted { .. }
        | DirectAgentOutput::ToolCallUpdated { .. }
        | DirectAgentOutput::ToolCallFinished { .. } => vec![cut_tool_event(event, provisional)],
        // A request's whole action is up to the pending requests' budget,
        // past this bound. Viewers live get it whole, and every snapshot
        // lists the requests still waiting whole beside the transcript
        // (`super::runtime`'s `emit`, R-2G0T3), so the transcript's copy is
        // only the record of what was asked: its title is cut and its
        // details left out, as nothing shows them from there. A sixth is only
        // a first cut: `cut_permission_record` measures the whole record.
        DirectAgentOutput::PermissionRequested(request) => {
            vec![cut_permission_record(PermissionRequest {
                title: clamp_text(&request.title, MAX_EVENT_BYTES / 6),
                locations: Vec::new(),
                body: Vec::new(),
                ..request
            })]
        }
        DirectAgentOutput::SessionMetaUpdated(mut meta) => {
            fit_meta(&mut meta, |meta| {
                encoded_len(&DirectAgentOutput::SessionMetaUpdated(meta.clone())) <= MAX_EVENT_BYTES
            });
            vec![DirectAgentOutput::SessionMetaUpdated(meta)]
        }
        DirectAgentOutput::PlanUpdated { mut entries } => {
            fit_plan(&mut entries, |entries| {
                encoded_len(&DirectAgentOutput::PlanUpdated {
                    entries: entries.to_vec(),
                }) <= MAX_EVENT_BYTES
            });
            vec![DirectAgentOutput::PlanUpdated { entries }]
        }
        // Everything else is bounded by its parts' own bounds, which the
        // drivers apply when they build it. A queue update is the one that
        // can pass `MAX_EVENT_BYTES`, by its envelope and ids: its prompts
        // fill the queue's own budget (R-ACCKR), which equals that bound.
        // It is live-only and never kept, and stays far inside the
        // stream's message bound.
        other => vec![other],
    }
}

// ---- Giving way to a byte bound ---------------------------------------------
//
// An agent can advertise enormous lists (thousands of configuration choices,
// long plans). The driver keeps them whole, since a conversation clear and
// a launch's settings resolve against the whole list (R-A6JEC), but what is
// sent to viewers must fit the stream: a snapshot within its share of one
// message ([`snapshot`]), a live update within the event bound
// ([`fit_event`]). Both cut in the same order, least useful to a viewer
// first, though to different sizes: a live update never keeps something a
// snapshot would have shed before what the update dropped.

/// Make room for pending decisions without reporting a busy session as idle.
fn shed_subagents(state: &mut DirectAgentSnapshot, budget: usize) {
    if encoded_len(&DirectAgentOutput::Snapshot(Box::new(state.clone()))) <= budget {
        return;
    }
    let roster = &mut state.subagents;
    roster.overflow = roster.overflow.saturating_add(roster.rows.len() as u32);
    roster.rows.clear();
}

/// Drop the agent's commands. A viewer can still type one.
fn shed_commands(meta: &mut SessionMeta) {
    meta.commands.clear();
}

/// Keep each current choice's label. Pending and unverified choices can still be shown by their exact IDs.
fn shed_other_choices(meta: &mut SessionMeta) {
    for option in &mut meta.config_options {
        let current = option.current.clone();
        option.choices.retain(|choice| choice.id == current);
    }
}

/// Keep only the current mode, which decides how the session is marked
/// (Guarded, YOLO; R-3CZP5).
fn shed_other_modes(meta: &mut SessionMeta) {
    let current = meta.current_mode.clone();
    meta.modes.retain(|mode| Some(&mode.id) == current.as_ref());
    // A state an earlier build kept can list the current mode more than
    // once; one entry is what "the current mode" fits in.
    meta.modes.truncate(1);
}

/// A reading may go to viewers only if *any* reading fits beside the
/// complete metadata in a live update. Even a viewer that ignores context
/// replaces its command list on every such update. A snapshot can hold
/// more than the live event. A longer source tag or even one more digit
/// could cost a command. A previous reading is stale during compaction.
pub(super) fn context_fits(meta: &SessionMeta) -> bool {
    if meta.compacting() {
        return false;
    }
    let mut largest = meta.clone();
    largest.context = Some(ContextUsage::largest());
    encoded_len(&DirectAgentOutput::SessionMetaUpdated(largest)) <= MAX_EVENT_BYTES
}

/// Live updates and snapshots must agree when a selection straddles the cut. A partial pair would look like
/// a different request, and retaining only its phase would qualify an unrelated choice.
fn halve_options(meta: &mut SessionMeta) {
    use farhelm_proto::direct_agent::ConfigCategory;
    let keep = meta.config_options.len() / 2;
    let loses_selection = meta.config_options[keep..].iter().any(|option| {
        option.pending.is_some()
            || matches!(
                option.category,
                ConfigCategory::Model | ConfigCategory::Effort
            )
    });
    meta.config_options.truncate(keep);
    if loses_selection || keep == 0 {
        meta.selection_phase = None;
        meta.unverified = None;
        for option in &mut meta.config_options {
            option.pending = None;
        }
    }
}

/// Cut `meta` after omitting context: commands first, then configuration
/// choices other than the current ones, modes other than the current one,
/// and last the configuration options' tail, halving it. The current mode
/// is never cut, so the result fits any bound the current mode fits.
fn fit_meta(meta: &mut SessionMeta, fits: impl Fn(&SessionMeta) -> bool) {
    if fits(meta) {
        return;
    }
    shed_commands(meta);
    if fits(meta) {
        return;
    }
    shed_other_choices(meta);
    if fits(meta) {
        return;
    }
    shed_other_modes(meta);
    while !fits(meta) && !meta.config_options.is_empty() {
        halve_options(meta);
    }
}

/// Cut the plan's tail, halving it, until `fits` holds; an empty plan
/// always fits.
fn fit_plan(plan: &mut Vec<PlanEntry>, fits: impl Fn(&[PlanEntry]) -> bool) {
    while !fits(plan) && !plan.is_empty() {
        plan.truncate(plan.len() / 2);
    }
}

/// Whether [`fit_event`] cuts an event of this kind when it is past
/// [`MAX_EVENT_BYTES`]; it has an arm of its own there, and this must name
/// the same kinds.
///
/// A restore holds only these kinds to the bound (`super::checkpoint`'s
/// `restore_events`): one still past it after fitting is a mistake in
/// fitting and becomes the unreadable notice rather than a silent gap
/// (R-HADPJ). A resolved question is held to it too, though fitting never
/// cuts one: the form and its answers have budgets that sum to less
/// (`farhelm_proto::direct_agent`), so one past the bound was not written by
/// a driver, and a cut answer would misstate what the user sent. The other
/// kinds are bounded by the few fields their drivers
/// keep, so none comes near the bound. The session's meta and plan are cut
/// too, though a restore drops them anyway: an earlier build kept them in
/// the transcript, and this one keeps neither there ([`Transcript::push`]).
pub(crate) fn cut_to_fit(event: &DirectAgentOutput) -> bool {
    match event {
        DirectAgentOutput::AssistantTextDelta { .. }
        | DirectAgentOutput::ThoughtDelta { .. }
        | DirectAgentOutput::UserPrompt { .. }
        | DirectAgentOutput::Notice { .. }
        | DirectAgentOutput::ToolCallStarted { .. }
        | DirectAgentOutput::ToolCallUpdated { .. }
        | DirectAgentOutput::ToolCallFinished { .. }
        | DirectAgentOutput::PermissionRequested(_)
        | DirectAgentOutput::QuestionResolved { .. }
        | DirectAgentOutput::SessionMetaUpdated(_)
        | DirectAgentOutput::SubagentsUpdated(_)
        | DirectAgentOutput::PlanUpdated { .. } => true,
        DirectAgentOutput::PermissionResolved { .. }
        | DirectAgentOutput::TurnStarted { .. }
        | DirectAgentOutput::TurnUncertain { .. }
        | DirectAgentOutput::TurnFinished { .. }
        | DirectAgentOutput::OutputGap { .. }
        | DirectAgentOutput::Exited { .. }
        | DirectAgentOutput::Snapshot(_)
        | DirectAgentOutput::Prompts { .. }
        | DirectAgentOutput::PromptsSaved { .. }
        | DirectAgentOutput::PhaseChanged { .. }
        | DirectAgentOutput::QueueUpdated { .. }
        | DirectAgentOutput::UnreadUpdated { .. }
        | DirectAgentOutput::PendingChanged { .. }
        | DirectAgentOutput::QuestionRequested(_)
        | DirectAgentOutput::QuestionResponseRefused { .. }
        | DirectAgentOutput::ClearRefused { .. }
        | DirectAgentOutput::CompactRefused { .. }
        | DirectAgentOutput::PromptRefused { .. } => false,
    }
}

/// Count all readable diffs before dropping any parts. Even a diff
/// that is itself dropped contributes to the totals (R-BGGMT).
fn whole_counts(body: &[ToolBody]) -> Option<ToolDiffTotals> {
    let mut totals = None;
    for part in body {
        let count = match part {
            ToolBody::Diff {
                old_text, new_text, ..
            } => diff_line_counts(old_text.as_deref(), new_text),
            ToolBody::Patch { kind, patch, .. } => patch_line_counts(kind, patch),
            ToolBody::Text { .. } => continue,
        };
        let sum = totals.get_or_insert_with(ToolDiffTotals::default);
        sum.added += count.added;
        sum.removed += count.removed;
    }
    totals
}

/// A cut inside a line counts as missing text even if every line still draws.
fn has_truncated_diff(body: &[ToolBody]) -> bool {
    body.iter().any(|part| {
        matches!(
            part,
            ToolBody::Diff {
                truncated: true,
                ..
            } | ToolBody::Patch {
                truncated: true,
                ..
            }
        )
    })
}

/// The size the part competes for. Paths and JSON framing have separate
/// allowances in [`cut_tool_event`].
fn text_bytes(part: &ToolBody) -> usize {
    match part {
        ToolBody::Diff {
            old_text, new_text, ..
        } => old_text.as_ref().map_or(0, String::len) + new_text.len(),
        ToolBody::Patch { patch, .. } => patch.len(),
        ToolBody::Text { text } => text.len(),
    }
}

/// Give the small parts what they need and split the rest evenly. Sort the
/// lengths alone so neither the allowance nor the result depends on which
/// part the agent sent first. An unshown identical line should not shrink
/// another file's excerpt, but a body that fits keeps those lines intact.
fn cut_body_text(body: &mut [ToolBody], total: usize) {
    if body.iter().map(text_bytes).sum::<usize>() <= total {
        return;
    }
    for part in &mut *body {
        if let ToolBody::Diff {
            old_text, new_text, ..
        } = part
        {
            // Only the identical lines give way before the shares are known.
            cut_diff(old_text, new_text, usize::MAX);
        }
    }
    let mut sizes: Vec<_> = body.iter().map(text_bytes).collect();
    sizes.sort_unstable();
    let mut room = total;
    for (index, size) in sizes.iter().enumerate() {
        let share = room / (sizes.len() - index);
        if *size <= share {
            room -= size;
            continue;
        }
        for part in body.iter_mut().filter(|part| text_bytes(part) > share) {
            match part {
                ToolBody::Diff {
                    old_text,
                    new_text,
                    truncated,
                    ..
                } => {
                    *truncated |= cut_diff(old_text, new_text, share);
                }
                ToolBody::Patch {
                    patch, truncated, ..
                } => {
                    // A cut marker in the patch itself could become a line
                    // of the edit. The drawer has a separate cut flag.
                    patch.truncate(patch.floor_char_boundary(share));
                    patch.shrink_to_fit();
                    *truncated = true;
                }
                ToolBody::Text { text } => *text = clamp_text(text, share),
            }
        }
        break;
    }
}

/// Keep one identical line beside a pure insertion or deletion (R-BGGMT).
/// It serves only to distinguish a missing side from an empty file.
const MAX_SHARED_LINE: usize = 64;

/// Split the space for changed lines without charging a side for room
/// it can't use. An empty side leaves the entire allowance to the other.
fn side_rooms(old: usize, new: usize, room: usize) -> (usize, usize) {
    let old_room = if new <= room / 2 {
        room - new
    } else {
        old.min(room / 2)
    };
    (old_room, room - old_room)
}

/// Cut only inside the changed region (R-BGGMT). A shared line beside
/// an insertion or deletion is kept identical so it never looks changed.
/// Return whether any changed text was lost. With too little room for
/// both markers and the difference, the two excerpts can still compare
/// equal and the truncation mark is the only indication of the change.
fn cut_diff(old: &mut Option<String>, new: &mut String, max: usize) -> bool {
    let old_lines: Vec<_> = old
        .as_deref()
        .unwrap_or_default()
        .split_inclusive('\n')
        .collect();
    let new_lines: Vec<_> = new.split_inclusive('\n').collect();
    let (before, after) = diff_common_lines(&old_lines, &new_lines);
    let old_changed = &old_lines[before..old_lines.len() - after];
    let new_changed = &new_lines[before..new_lines.len() - after];
    let (mut lead, mut trail) = (String::new(), String::new());
    if old_changed.is_empty() || new_changed.is_empty() {
        let most = MAX_SHARED_LINE.min(max / 4);
        if before > 0 {
            lead = clamp_line(old_lines[before - 1], most);
        } else if after > 0 {
            trail = clamp_line(old_lines[old_lines.len() - after], most);
        }
    } else if max == usize::MAX && before == 0 && after == 0 {
        // Skip rebuilding only when there is no shared context. A change
        // of line ending can leave a repeated suffix after diff_as_drawn.
        return false;
    }
    let room = max.saturating_sub(2 * (lead.len() + trail.len()));
    let bytes = |lines: &[&str]| lines.iter().map(|s| s.len()).sum();
    let (left, right) = side_rooms(bytes(old_changed), bytes(new_changed), room);
    let excerpts = match (old_changed.first(), new_changed.first()) {
        (Some(a), Some(b)) if a.len() > left || b.len() > right => excerpts(a, b, left, right),
        _ => None,
    };
    let (a, b) = excerpts.unzip();
    let (old_kept, old_cut) = first_lines(old_changed, left, a);
    let (new_kept, new_cut) = first_lines(new_changed, right, b);
    if old.is_some() {
        *old = Some(format!("{lead}{old_kept}{trail}"));
    }
    *new = format!("{lead}{new_kept}{trail}");
    old_cut || new_cut
}

/// Keep a prefix if both excerpts show the first difference that way.
/// Otherwise start just before it, on a character boundary in the shared
/// prefix. A difference can be inside a UTF-8 character or at EOF.
fn excerpts(a: &str, b: &str, left: usize, right: usize) -> Option<(String, String)> {
    let common = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
    let difference = a.floor_char_boundary(common);
    // Reserve the differing character before clamping the rest. Even the
    // number of digits in the closing marker can decide whether it fits.
    let excerpt = |line: &str, room: usize, start: usize| {
        let end = difference + line[difference..].chars().next().map_or(0, char::len_utf8);
        let mut text = if start == 0 {
            String::new()
        } else {
            format!("[{start} bytes cut] … ")
        };
        let remaining = room.checked_sub(text.len() + end - start)?;
        text.push_str(&line[start..end]);
        text.push_str(&clamp_line(&line[end..], remaining));
        (text.len() <= room).then_some(text)
    };
    let nearby = a.floor_char_boundary(difference.saturating_sub(32));
    [0, nearby, difference]
        .into_iter()
        .find_map(|start| Some((excerpt(a, left, start)?, excerpt(b, right, start)?)))
}

/// Keep whole changed lines. Cut inside only the first one, so a huge
/// second line cannot displace a short, complete first line. Paired
/// excerpts mean at least one side was cut. If the pair couldn't fit,
/// fall back to prefixes even if they look identical (R-BGGMT).
fn first_lines(lines: &[&str], max: usize, excerpt: Option<String>) -> (String, bool) {
    let paired = excerpt.is_some();
    let mut kept = excerpt.unwrap_or_default();
    for (index, line) in lines.iter().enumerate().skip(usize::from(paired)) {
        if kept.len() + line.len() > max {
            if index == 0 {
                kept.push_str(&clamp_line(line, max.saturating_sub(kept.len())));
            }
            return (kept, true);
        }
        kept.push_str(line);
    }
    (kept, paired)
}

/// [`clamp_text`] for one line that keeps its line break, so the line after
/// it stays a line of its own.
fn clamp_line(line: &str, max: usize) -> String {
    match line.strip_suffix('\n') {
        Some(text) => clamp_text(text, max.saturating_sub(1)) + "\n",
        None => clamp_text(line, max),
    }
}

// ---- The whole-event cut ------------------------------------------------------------
//
// Cutting a tool event's body text is not enough to fit it: the stream lets
// a call carry 512 locations and body parts with paths of 4 KiB each, a
// driver keeps 64 of each, and JSON escapes a control character in a path
// or label into six bytes. So an event whose body text was already cut can
// still encode far past the event bound (64 paths of 4 KiB of control
// characters alone take 1.5 MiB). Such an event is cut once more, against
// fixed shares of the bound measured as encoded bytes, which together with
// the identifiers (at most 256 bytes each, which escaping can double) and a
// title cut to a label's length always fit: [`CUT_LOCATIONS_SHARE`] for the
// paths, [`CUT_BODY_SHARE`] for the body, or for a permission record's
// options.

/// The encoded bytes a cut tool event's locations may take: those that fit,
/// in the agent's order, are kept.
const CUT_LOCATIONS_SHARE: usize = MAX_EVENT_BYTES / 4;

/// The encoded bytes a cut tool event's body, or a cut permission record's
/// options, may take, the cut marker included.
const CUT_BODY_SHARE: usize = MAX_EVENT_BYTES / 2;

/// Leave space for omitted paths and an older checkpoint's closing sentence.
/// Neither counts toward the 64 parts of agent output (R-PS4ZX).
const CUT_MARKER_ROOM: usize = 1024;

/// A replacement body and the two counts that belong to it. Adding a body
/// just to hold a marker would wipe out the previous drawer (R-77XBE).
pub(super) fn tool_body_mut(
    event: &mut DirectAgentOutput,
) -> Option<(&mut Vec<ToolBody>, &mut Option<ToolDiffTotals>, &mut u32)> {
    match event {
        DirectAgentOutput::ToolCallStarted {
            body,
            diff_totals,
            omitted_parts,
            ..
        }
        | DirectAgentOutput::ToolCallUpdated {
            body: Some(body),
            diff_totals,
            omitted_parts,
            ..
        }
        | DirectAgentOutput::ToolCallFinished {
            body: Some(body),
            diff_totals,
            omitted_parts,
            ..
        } => Some((body, diff_totals, omitted_parts)),
        _ => None,
    }
}

/// A sentence from an older checkpoint must stay last even when none of
/// the diffs it describes survive the cut.
fn is_cut_sentence(part: &ToolBody) -> bool {
    matches!(part, ToolBody::Text { text } if text == CUT_DIFF_TEXT)
}

/// Fit an oversized drawer without touching the action held for approval
/// (R-2G0T3). Try a smaller text allowance first. If paths and escaping
/// still push the event past the bound, fit each field to its encoded share.
/// Use the provisional totals from before path filtering only if fitting
/// drops a counted part or truncates an edit (R-BGGMT).
/// Only a restore can supply a body longer than the driver's 64 parts.
fn cut_tool_event(
    mut event: DirectAgentOutput,
    provisional: Option<ToolDiffTotals>,
) -> DirectAgentOutput {
    let mut totals = None;
    if let Some((body, diff_totals, omitted_parts)) = tool_body_mut(&mut event) {
        // A recount would miss an uncounted diff among the omitted parts (R-BGGMT).
        totals = diff_totals.or(provisional).or_else(|| {
            if *omitted_parts == 0 {
                whole_counts(body)
            } else {
                None
            }
        });
        let sentence = body.pop_if(|part| is_cut_sentence(part));
        // An older checkpoint can hold more parts than the driver keeps.
        // Keep all of them if cutting just the text suffices (R-PS4ZX).
        cut_body_text(body, MAX_EVENT_BYTES / 6);
        if *omitted_parts > 0 || has_truncated_diff(body) {
            *diff_totals = totals;
        }
        body.extend(sentence);
        if encoded_len(&event) <= MAX_EVENT_BYTES {
            return event;
        }
    }
    let (title, locations) = match &mut event {
        DirectAgentOutput::ToolCallStarted {
            title, locations, ..
        } => (Some(title), Some(locations)),
        DirectAgentOutput::ToolCallUpdated {
            title, locations, ..
        } => (title.as_mut(), locations.as_mut()),
        _ => (None, None),
    };
    if let Some(title) = title {
        *title = clamp_text(title, MAX_KEPT_LABEL);
    }
    let paths_cut = locations.map_or(0, |locations| keep_within(locations, CUT_LOCATIONS_SHARE));
    if let Some((body, diff_totals, omitted_parts)) = tool_body_mut(&mut event) {
        let sentence = body.pop_if(|part| is_cut_sentence(part));
        // Spend at most half the body's share on paths and framing, so
        // even a list of long paths leaves some room for what changed.
        let mut framing = 0usize;
        let keep = body
            .iter()
            .take(MAX_KEPT_LIST)
            .take_while(|part| {
                let next = framing + encoded_size(&without_text(part)) + 1;
                if next > CUT_BODY_SHARE / 2 {
                    return false;
                }
                framing = next;
                true
            })
            .count();
        let mut parts_cut = body.len() - keep;
        body.truncate(keep);
        // One byte may escape to six. Check the encoded size too, since
        // even a marker can take more than a very small share.
        cut_body_text(body, (CUT_BODY_SHARE - CUT_MARKER_ROOM - framing) / 6);
        parts_cut += keep_within(body, CUT_BODY_SHARE - CUT_MARKER_ROOM);
        *omitted_parts = omitted_parts.saturating_add(parts_cut as u32);
        if *omitted_parts > 0 || has_truncated_diff(body) {
            *diff_totals = totals;
        }
        if paths_cut > 0 {
            body.push(ToolBody::Text {
                text: cut_marker(paths_cut, 0),
            });
        }
        body.extend(sentence);
    }
    debug_assert!(encoded_len(&event) <= MAX_EVENT_BYTES);
    event
}

/// Charge the framing a diff may need after cutting. Its path is indivisible
/// and even a whole diff now may need the mark once its text gets a share.
fn without_text(part: &ToolBody) -> ToolBody {
    match part {
        ToolBody::Diff { path, old_text, .. } => ToolBody::Diff {
            path: path.clone(),
            truncated: true,
            old_text: old_text.as_ref().map(|_| String::new()),
            new_text: String::new(),
        },
        ToolBody::Patch {
            path, status, kind, ..
        } => ToolBody::Patch {
            path: path.clone(),
            status: *status,
            kind: kind.clone(),
            patch: String::new(),
            truncated: true,
        },
        ToolBody::Text { .. } => ToolBody::Text {
            text: String::new(),
        },
    }
}

/// The transcript's record of a permission request (details already left
/// out, [`fit_event`]), as is when it fits [`MAX_EVENT_BYTES`]; otherwise
/// with its title cut to a label's length and, only if it still does not
/// fit, its options' labels cut, the options kept from the first while they
/// fit [`CUT_BODY_SHARE`]. The first always fits, as a request offers at
/// least one: its label is cut to at most a sixth of the share before
/// escaping, and its identifier is short. The record names the asked
/// request and its answer in the transcript's history; what the user
/// answers is the pending request itself, listed whole apart from the
/// transcript (R-2G0T3).
fn cut_permission_record(mut request: PermissionRequest) -> DirectAgentOutput {
    let fits = |request: &PermissionRequest| {
        encoded_len(&DirectAgentOutput::PermissionRequested(request.clone())) <= MAX_EVENT_BYTES
    };
    if fits(&request) {
        return DirectAgentOutput::PermissionRequested(request);
    }
    // The title is the record's usual excess and is cut first; the option
    // labels, which name the choices the request offered, are cut only
    // when the title alone does not bring the record within the bound.
    request.title = clamp_text(&request.title, MAX_KEPT_LABEL);
    if fits(&request) {
        return DirectAgentOutput::PermissionRequested(request);
    }
    let share = ((CUT_BODY_SHARE - CUT_MARKER_ROOM) / 6) / request.options.len().max(1);
    for option in &mut request.options {
        option.label = clamp_text(&option.label, share);
    }
    keep_within(&mut request.options, CUT_BODY_SHARE);
    debug_assert!(!request.options.is_empty() && fits(&request));
    DirectAgentOutput::PermissionRequested(request)
}

/// The encoded size of any part of an event.
fn encoded_size<T: serde::Serialize>(value: &T) -> usize {
    serde_json::to_vec(value).map_or(usize::MAX, |bytes| bytes.len())
}

/// Keep the longest prefix of `items` whose encoded size, with a separating
/// comma each, is within `budget`, and return how many were left out.
fn keep_within<T: serde::Serialize>(items: &mut Vec<T>, budget: usize) -> usize {
    let mut used = 0usize;
    let keep = items
        .iter()
        .take_while(|item| {
            used = used.saturating_add(encoded_size(item).saturating_add(1));
            used <= budget
        })
        .count();
    let cut = items.len() - keep;
    items.truncate(keep);
    cut
}

/// New calls use this only for paths. A restore also recognizes the former
/// counts of parts, alone or after a count of paths (R-PS4ZX).
fn cut_marker(paths: usize, parts: usize) -> String {
    let count =
        |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    match (paths, parts) {
        (0, parts) => format!("… [{} not shown]", count(parts, "part", "parts")),
        (paths, 0) => format!("… [{} not shown]", count(paths, "path", "paths")),
        (paths, parts) => format!(
            "… [{} and {} not shown]",
            count(paths, "path", "paths"),
            count(parts, "part", "parts")
        ),
    }
}

/// An older checkpoint can end a call with a count of missing parts, then
/// the sentence about lost changes. Only a restore may interpret that text.
/// Compare the entire marker, spelling and plurals included, since the agent
/// could have written something similar (R-PS4ZX).
pub(super) fn restore_part_count(body: &mut Vec<ToolBody>) -> u32 {
    if has_truncated_diff(body) {
        return 0;
    }
    let Some(at) = body
        .len()
        .checked_sub(1 + usize::from(body.last().is_some_and(is_cut_sentence)))
    else {
        return 0;
    };
    let ToolBody::Text { text } = &mut body[at] else {
        return 0;
    };
    let mut counts = text
        .split_ascii_whitespace()
        .filter_map(|word| word.trim_start_matches('[').parse::<u32>().ok());
    let Some(first) = counts.next() else { return 0 };
    let (paths, parts) = counts
        .next()
        .map_or((0, first), |parts| (first as usize, parts));
    if parts == 0 || *text != cut_marker(paths, parts as usize) {
        return 0;
    }
    if paths == 0 {
        body.remove(at);
    } else {
        *text = cut_marker(paths, 0);
    }
    parts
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
    /// On replay the first retained piece can stand alone. Mark it as a
    /// replacement so a later trim of unrelated rows doesn't make this
    /// stream look incomplete. A live replacement would cancel gestures.
    /// If an evicted item ID turned up again, preserve the same append
    /// semantics the live viewer saw instead of discarding its old text.
    pub(super) fn mark_start(&self, piece: &mut DirectAgentOutput) {
        let (DirectAgentOutput::AssistantTextDelta {
            item_id, replace, ..
        }
        | DirectAgentOutput::ThoughtDelta {
            item_id, replace, ..
        }) = piece
        else {
            return;
        };
        if !self.events().any(|e| {
            matches!(e,
            DirectAgentOutput::AssistantTextDelta {item_id:id,..}
            | DirectAgentOutput::ThoughtDelta {item_id:id,..} if id == item_id)
        }) {
            *replace = true;
        }
    }

    /// A full snapshot can repeat a streamed summary or a reply too
    /// long for the driver's preview. Sending the same text again would
    /// change its age and interrupt a selection in the pane.
    ///
    /// Compare the original replacement against all retained pieces in
    /// order, even across intervening tools. After a trim, only a saved
    /// replacement proves the first piece isn't a suffix. Always forward
    /// withdrawals. An attached viewer can still have a row we dropped.
    pub(super) fn confirms_text(&self, event: &DirectAgentOutput) -> bool {
        // Reply and thought IDs share one namespace (R-5B6V2).
        fn fragment(event: &DirectAgentOutput) -> Option<(&str, &str, bool)> {
            match event {
                DirectAgentOutput::AssistantTextDelta {
                    item_id,
                    text,
                    replace,
                    ..
                }
                | DirectAgentOutput::ThoughtDelta {
                    item_id,
                    text,
                    replace,
                    ..
                } => Some((item_id, text, *replace)),
                _ => None,
            }
        }
        let Some((item_id, text, true)) = fragment(event) else {
            return false;
        };
        if text.is_empty() {
            return false;
        }
        let mut rest = text;
        for (id, piece, replace) in self.events().filter_map(fragment) {
            if id != item_id {
                continue;
            }
            if self.omitted && rest.len() == text.len() && !replace {
                return false;
            }
            let Some(suffix) = rest.strip_prefix(piece) else {
                return false;
            };
            rest = suffix;
        }
        rest.is_empty()
    }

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

    /// Keep one event (already fitted with [`fit_event`]). Snapshots,
    /// live changes to phase, queue or turn uncertainty, forms still waiting
    /// for an answer, and refusals of a viewer's input stay out of
    /// history (R-6A50T). The active turn
    /// carries its own uncertainty even after the gap drops out. The
    /// runtime pushes live updates here with the other events of a driver
    /// step and relies on this to keep them out of checkpoints. Any found
    /// on restore would otherwise make every later snapshot one a viewer
    /// refuses.
    ///
    /// Nor are the session's meta and plan updates kept. Every snapshot
    /// carries the current meta and plan beside the transcript, and a viewer
    /// takes those over whatever its replay of the transcript left, so a
    /// kept update only took room: a large one could push out of a
    /// snapshot the history before it, a conversation clear's warnings
    /// among it (`CONTRACT.md`, R-BWGME, R-650Q4). Viewers get them live
    /// (`super::runtime`'s `emit`).
    pub(crate) fn push(&mut self, event: DirectAgentOutput) {
        self.push_observing_trim(event, |_| {});
    }

    /// A live runtime can still need information from a row the transcript
    /// no longer has room for. Let it inspect every eviction, even when
    /// merging a delta into the last row pushed us over the limit.
    /// Replaced text and tool bodies disappear from history before we
    /// enforce the bounds. Neither replacement counts as an eviction.
    pub(crate) fn push_observing_trim(
        &mut self,
        event: DirectAgentOutput,
        on_trim: impl FnMut(&DirectAgentOutput),
    ) {
        if matches!(
            event,
            DirectAgentOutput::Snapshot(_)
                | DirectAgentOutput::Prompts { .. }
                | DirectAgentOutput::PromptsSaved { .. }
                | DirectAgentOutput::PhaseChanged { .. }
                | DirectAgentOutput::TurnUncertain { .. }
                | DirectAgentOutput::QueueUpdated { .. }
                | DirectAgentOutput::UnreadUpdated { .. }
                | DirectAgentOutput::PendingChanged { .. }
                | DirectAgentOutput::PromptRefused { .. }
                | DirectAgentOutput::ClearRefused { .. }
                | DirectAgentOutput::CompactRefused { .. }
                | DirectAgentOutput::Notice {
                    kind: NoticeKind::InputRefused,
                    ..
                }
                | DirectAgentOutput::QuestionRequested(_)
                | DirectAgentOutput::QuestionResponseRefused { .. }
                | DirectAgentOutput::SessionMetaUpdated(_)
                | DirectAgentOutput::SubagentsUpdated(_)
                | DirectAgentOutput::PlanUpdated { .. }
        ) {
            return;
        }
        let len = encoded_len(&event);
        if let DirectAgentOutput::AssistantTextDelta {
            item_id,
            text,
            replace: true,
            ..
        }
        | DirectAgentOutput::ThoughtDelta {
            item_id,
            text,
            replace: true,
            ..
        } = &event
        {
            // Keep the first retained position, even if a tool or another
            // reply intervened. No checkpoint or snapshot may replay the
            // superseded text, even briefly. Withdrawal leaves no row.
            let mut position = None;
            let mut at = 0;
            self.events.retain(|(prior, size)| {
                if matches!(prior, DirectAgentOutput::AssistantTextDelta { item_id: id, .. }
                    | DirectAgentOutput::ThoughtDelta { item_id: id, .. } if id == item_id)
                {
                    position.get_or_insert(at);
                    self.bytes -= size;
                    false
                } else {
                    at += 1;
                    true
                }
            });
            if !text.is_empty() {
                self.bytes += len;
                self.events.insert(position.unwrap_or(at), (event, len));
            }
            self.trim(on_trim);
            return;
        }
        if let DirectAgentOutput::ToolCallUpdated {
            id, body: Some(_), ..
        }
        | DirectAgentOutput::ToolCallFinished {
            id, body: Some(_), ..
        } = &event
        {
            self.forget_previous_body(id);
        }
        if let Some((last, last_len)) = self.events.back_mut()
            && let Some(new_len) = merge_delta(last, &event, *last_len + len)
        {
            self.bytes = self.bytes - *last_len + new_len;
            *last_len = new_len;
            self.trim(on_trim);
            return;
        }
        self.bytes += len;
        self.events.push_back((event, len));
        self.trim(on_trim);
    }

    /// A busy command sends its whole output tail on every update. Keeping
    /// each copy can push the call's own start out of the snapshot. Find
    /// the superseded body even across updates to other calls, and leave
    /// the new event at the end so replay knows which call reported last.
    ///
    /// Keep title and location changes where they were. Moving them onto
    /// the new body could exceed the event bound or undo an intervening
    /// change. Repeated starts and finishes bound the search even in an
    /// older transcript that reused the same ID.
    fn forget_previous_body(&mut self, id: &str) {
        for (at, (event, len)) in self.events.iter_mut().enumerate().rev() {
            if is_restart_separator(event) {
                return;
            }
            match event {
                DirectAgentOutput::ToolCallStarted { id: prior, .. }
                | DirectAgentOutput::ToolCallFinished { id: prior, .. }
                    if prior == id =>
                {
                    return;
                }
                DirectAgentOutput::ToolCallUpdated {
                    id: prior,
                    title,
                    locations,
                    body,
                    diff_totals,
                    omitted_parts,
                } if prior == id && body.is_some() => {
                    self.bytes -= *len;
                    if title.is_some() || locations.is_some() {
                        *body = None;
                        *diff_totals = None;
                        *omitted_parts = 0;
                        *len = encoded_len(event);
                        self.bytes += *len;
                    } else {
                        self.events.remove(at);
                    }
                    return;
                }
                _ => {}
            }
        }
    }

    /// Startup output competes for the same space as replies. A snapshot
    /// can reserve space only for notices that survive this trim (R-PS4ZX).
    fn trim(&mut self, mut on_trim: impl FnMut(&DirectAgentOutput)) {
        while self.events.len() > TRANSCRIPT_EVENTS
            || (self.bytes > TRANSCRIPT_BYTES && self.events.len() > 1)
        {
            let Some((event, len)) = self.events.pop_front() else {
                break;
            };
            on_trim(&event);
            self.bytes -= len;
            self.omitted = true;
        }
    }

    /// The positions of the current run's checkout-preparation notices that
    /// are kept ahead of a longer transcript, oldest first: those after the
    /// last Restart separator, as many as fit [`PINNED_NOTICE_BYTES`] and
    /// [`PINNED_NOTICE_EVENTS`]. An earlier run's notices are never among
    /// them, since a viewer hides those anyway.
    pub(crate) fn pinned_notices(&self) -> Vec<usize> {
        let start = self
            .events
            .iter()
            .rposition(|(event, _)| is_restart_separator(event))
            .map_or(0, |separator| separator + 1);
        let mut picked = Vec::new();
        let mut bytes = 0;
        for (at, (event, len)) in self.events.iter().enumerate().skip(start) {
            if !is_checkout_notice(event) {
                continue;
            }
            if picked.len() >= PINNED_NOTICE_EVENTS || bytes + len > PINNED_NOTICE_BYTES {
                break;
            }
            bytes += len;
            picked.push(at);
        }
        picked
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

/// The separator a Restart puts between the carried run and the new one.
pub(crate) fn is_restart_separator(event: &DirectAgentOutput) -> bool {
    matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::Info, text } if text == RESTART_SEPARATOR
    )
}

/// The warning a turn gets when some of the agent's output was lost under
/// it. [`current_run_may_have_lost_output`] looks for these words in old
/// checkpoints, so a change to them would hide those losses.
pub(crate) const OUTPUT_LOST_TEXT: &str =
    "some of the agent's output was lost; if the turn seems stuck, cancel it";

/// Whether the run `events` end with lost output, or may have, as far as a
/// checkpoint from before format 7 can say, since only later formats record
/// what a loss cost (R-AE47K). `earlier_omitted` is the checkpoint's own.
///
/// The run is what follows the last Restart separator. A lost stretch of
/// output left an `OutputGap` in it. A single message too long to read,
/// which may have been an answer, left only [`OUTPUT_LOST_TEXT`], and
/// builds before [`NoticeKind::OutputLost`] saved that as a plain warning.
/// Neither says how the loss ended: a turn that finished since may have
/// been ended here, by the user's next prompt, rather than by the agent.
///
/// Without a separator, dropped events may have been this run's own, with
/// a sign of a loss among them, so they count as one.
pub(crate) fn current_run_may_have_lost_output(
    events: &[DirectAgentOutput],
    earlier_omitted: bool,
) -> bool {
    let separator = events.iter().rposition(is_restart_separator);
    let run = &events[separator.map_or(0, |at| at + 1)..];
    (separator.is_none() && earlier_omitted)
        || run.iter().any(|event| match event {
            DirectAgentOutput::OutputGap { .. } => true,
            DirectAgentOutput::Notice { kind, text } => match kind {
                NoticeKind::OutputLost => true,
                NoticeKind::Warning => text == OUTPUT_LOST_TEXT,
                _ => false,
            },
            _ => false,
        })
}

/// A checkout-preparation notice: startup output of the run (R-8SQ2T).
fn is_checkout_notice(event: &DirectAgentOutput) -> bool {
    matches!(
        event,
        DirectAgentOutput::Notice {
            kind: NoticeKind::CheckoutPrep,
            ..
        }
    )
}

/// The checkout-preparation notices of the run `transcript` ends with: those
/// after its last Restart separator, or all of them when it has none. An
/// earlier run's are left behind, as a viewer hides them anyway.
pub(crate) fn current_run_checkout_notices(transcript: &Transcript) -> Vec<DirectAgentOutput> {
    let mut notices: Vec<DirectAgentOutput> = transcript
        .events()
        .rev()
        .take_while(|event| !is_restart_separator(event))
        .filter(|event| is_checkout_notice(event))
        .cloned()
        .collect();
    notices.reverse();
    notices
}

/// The warnings of the run `transcript` ends with: those after its last
/// Restart separator, or all of them when it has none, oldest first. What a
/// `session/load` replay replaced, a Restart's warnings about the prompts
/// the old run held among it, which the runtime issues again once the
/// replay is done.
pub(crate) fn current_run_warnings(transcript: &Transcript) -> Vec<DirectAgentOutput> {
    let mut warnings: Vec<DirectAgentOutput> = transcript
        .events()
        .rev()
        .take_while(|event| !is_restart_separator(event))
        .filter(|event| is_warning(event))
        .cloned()
        .collect();
    warnings.reverse();
    warnings
}

/// The events of `transcript` without the ones [`current_run_warnings`]
/// gives, for a Restart that shows those below its separator instead
/// (R-TK73X). An earlier run's warnings are part of the history and stay.
pub(crate) fn without_current_run_warnings(transcript: &Transcript) -> Vec<DirectAgentOutput> {
    let mut kept: Vec<DirectAgentOutput> = transcript.events().cloned().collect();
    let separator = kept.iter().rposition(is_restart_separator);
    let run = kept.split_off(separator.map_or(0, |at| at + 1));
    kept.extend(run.into_iter().filter(|event| !is_warning(event)));
    kept
}

/// A Restart can replace bookkeeping with a replay, but must keep even
/// a fragment of a conversation. The same test tells an empty replay
/// from one containing only a thought, tool result or settled request.
/// Snapshots and the separate prompt record aren't transcript entries.
pub(super) fn is_conversation(event: &DirectAgentOutput) -> bool {
    use DirectAgentOutput::*;
    match event {
        UserPrompt { .. }
        | AssistantTextDelta { .. }
        | ThoughtDelta { .. }
        | ToolCallStarted { .. }
        | ToolCallUpdated { .. }
        | ToolCallFinished { .. }
        | PermissionResolved { .. }
        | QuestionResolved { .. } => true,
        Snapshot(_)
        | PermissionRequested(_)
        | QuestionRequested(_)
        | Prompts { .. }
        | PromptsSaved { .. }
        | PromptRefused { .. }
        | ClearRefused { .. }
        | CompactRefused { .. }
        | PlanUpdated { .. }
        | QuestionResponseRefused { .. }
        | TurnStarted { .. }
        | TurnUncertain { .. }
        | TurnFinished { .. }
        | SessionMetaUpdated(_)
        | Notice { .. }
        | OutputGap { .. }
        | Exited { .. }
        | PhaseChanged { .. }
        | SubagentsUpdated(_)
        | QueueUpdated { .. }
        | UnreadUpdated { .. }
        | PendingChanged { .. } => false,
    }
}

/// A warning notice, the kind that must outlast a replay (R-ACCKR).
fn is_warning(event: &DirectAgentOutput) -> bool {
    matches!(
        event,
        DirectAgentOutput::Notice {
            kind: NoticeKind::Warning,
            ..
        }
    )
}

/// The endings `events` lack: a cancelled finish for each tool call started
/// in them and never finished, in the order the calls first started. For a
/// transcript whose run is over, where nothing else will end those calls and
/// a viewer would draw them as running for as long as it keeps them: a
/// Restart's carried one (R-TK73X) and one a failed load brings back.
///
/// Nobody saw these calls end, so their endings carry no time (R-MG4R6). A
/// call whose start the transcript's bound has dropped gets none, since
/// nothing draws it.
pub(crate) fn open_call_endings<'a>(
    events: impl IntoIterator<Item = &'a DirectAgentOutput>,
) -> Vec<DirectAgentOutput> {
    // Each open call with the place it first started at. A map keeps a
    // transcript of thousands of calls linear.
    let mut open: HashMap<&str, usize> = HashMap::new();
    for (at, event) in events.into_iter().enumerate() {
        match event {
            DirectAgentOutput::ToolCallStarted { id, .. } => {
                open.entry(id).or_insert(at);
            }
            DirectAgentOutput::ToolCallFinished { id, .. } => {
                open.remove(id.as_str());
            }
            _ => {}
        }
    }
    let mut open: Vec<(usize, &str)> = open.into_iter().map(|(id, at)| (at, id)).collect();
    open.sort_unstable();
    open.into_iter()
        .map(|(_, id)| DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            id: id.to_string(),
            outcome: ToolOutcome::Cancelled,
            finished_at_ms: None,
            body: None,
        })
        .collect()
}

/// Merge adjacent chunks of the same item if the result fits, returning
/// its encoded length. A failed merge leaves the old delta intact.
/// JSON escapes text character by character. Of the two envelopes in
/// `combined_len`, keep the first chunk's replace flag and the final
/// revision and time. An undated last chunk leaves the reply undated.
///
/// Merging in place matters for a long reply: an agent streams it in small
/// chunks, and rebuilding and re-encoding the whole merged event for each
/// one made a flood of chunks (a re-adoption replaying a full journal)
/// cost the square of the event's size.
fn merge_delta(
    last: &mut DirectAgentOutput,
    next: &DirectAgentOutput,
    combined_len: usize,
) -> Option<usize> {
    let fitted_len = |empty| {
        let len = combined_len - encoded_len(&empty);
        (len <= MAX_EVENT_BYTES).then_some(len)
    };
    match (last, next) {
        (
            DirectAgentOutput::AssistantTextDelta {
                item_id,
                revision,
                text: a,
                observed_at_ms: old,
                ..
            },
            DirectAgentOutput::AssistantTextDelta {
                item_id: id,
                revision: new,
                replace: false,
                text: b,
                observed_at_ms,
            },
        ) if item_id == id && *new > *revision => {
            // The merged event keeps the first chunk's replace flag. So
            // subtract the append envelope at the old revision and time.
            let len = fitted_len(DirectAgentOutput::AssistantTextDelta {
                item_id: id.clone(),
                revision: *revision,
                replace: false,
                text: String::new(),
                observed_at_ms: *old,
            })?;
            a.push_str(b);
            *revision = *new;
            *old = *observed_at_ms;
            Some(len)
        }
        (
            DirectAgentOutput::ThoughtDelta {
                item_id,
                revision,
                text: a,
                ..
            },
            DirectAgentOutput::ThoughtDelta {
                item_id: id,
                revision: new,
                replace: false,
                text: b,
            },
        ) if item_id == id && *new > *revision => {
            let len = fitted_len(DirectAgentOutput::ThoughtDelta {
                item_id: id.clone(),
                revision: *revision,
                replace: false,
                text: String::new(),
            })?;
            a.push_str(b);
            *revision = *new;
            Some(len)
        }
        _ => None,
    }
}

/// The catch-up snapshot for a viewer: `state` (the session's meta, plan,
/// turn, pending permissions, waiting forms and queued prompts) and the most recent
/// transcript that fits one stream message.
///
/// Context gets only the space left after fitting everything else.
/// The remaining state is whole when it takes at most half the stream's
/// output bound; when it takes more (an agent advertising enormous lists),
/// its least important parts give way, in order, until it does: commands,
/// configuration choices other than the current one, the plan's tail,
/// modes other than the current one, and the configuration options' tail.
/// Pending permissions, waiting forms and queued prompts never give way: a
/// viewer must be able to answer every request, and would take a missing
/// queued prompt for an unsent one.
///
/// So the result fits the bound whatever the agent advertised, as long as
/// the pending permissions, the waiting forms, the queued prompts, the
/// current mode and the turn fit half of it. The drivers' budgets keep them
/// there: the ACP driver's `MAX_PENDING_PERMISSION_BYTES` (a quarter of the
/// bound) and `MAX_QUEUED_PROMPT_BYTES` (an eighth), the stream's
/// `DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES` (a sixteenth), and one mode's fields at most
/// [`MAX_KEPT_LABEL`] and [`DIRECT_AGENT_MAX_ID_BYTES`] bytes before
/// escaping, which together stay under half.
pub(crate) fn snapshot(
    mut state: DirectAgentSnapshot,
    transcript: &Transcript,
) -> DirectAgentOutput {
    let limit = DIRECT_AGENT_MAX_OUTPUT_MESSAGE - SNAPSHOT_SLACK;
    state.transcript.clear();
    let base_len = |state: &DirectAgentSnapshot| {
        encoded_len(&DirectAgentOutput::Snapshot(Box::new(state.clone())))
    };
    // Charge context against the state limit and the live event limit.
    // For transcript selection it comes out of SNAPSHOT_SLACK, so it can
    // never cost a row that a viewer without the reading would have had.
    if state.meta.context.is_some() && (base_len(&state) > limit / 2 || !context_fits(&state.meta))
    {
        state.meta.context = None;
    }
    let context = state.meta.context.take();
    // The plan gives way between the meta's choices and its modes, so the
    // steps are taken one by one here rather than through `fit_meta`.
    if base_len(&state) > limit / 2 {
        shed_commands(&mut state.meta);
    }
    if base_len(&state) > limit / 2 {
        shed_other_choices(&mut state.meta);
    }
    while base_len(&state) > limit / 2 && !state.plan.is_empty() {
        state.plan.truncate(state.plan.len() / 2);
    }
    if base_len(&state) > limit / 2 {
        shed_other_modes(&mut state.meta);
    }
    while base_len(&state) > limit / 2 && !state.meta.config_options.is_empty() {
        halve_options(&mut state.meta);
    }
    // Decisions and held prompts must survive even the largest roster.
    // The count and coverage are also used outside the pinned list.
    shed_subagents(&mut state, limit / 2);
    let base = base_len(&state);
    let events = &transcript.events;
    state.meta.context = context;
    // Where the newest events that fit begin, with `reserved` bytes and
    // events already spoken for. Each event adds its own bytes and a
    // separating comma.
    let suffix_start = |reserved_bytes: usize, reserved_events: usize| {
        let mut used = base + reserved_bytes;
        let mut count = reserved_events;
        let mut start = events.len();
        while let Some((_, len)) = start.checked_sub(1).map(|at| &events[at]) {
            if used + len + 1 > limit || count >= DIRECT_AGENT_MAX_SNAPSHOT_EVENTS {
                break;
            }
            used += len + 1;
            count += 1;
            start -= 1;
        }
        start
    };
    let mut start = suffix_start(0, 0);
    // While the run starts or after its start failed, the current run's
    // startup notices say how it is going or why it failed (R-20EX4); a
    // long transcript after them would push them out. A bounded prefix of
    // them is reserved ahead of the newest events instead (R-ZE9PQ). Only
    // the notices the newest events do not reach are put ahead, so none
    // shows twice, and every one is after the last Restart separator, so
    // no separator the snapshot keeps can come after them (R-6A50T).
    //
    // Reserving room for the notices ahead moves the suffix's start later,
    // which can leave more of them unreached: reserve again until no more
    // are, at most once per notice. The notices fit beside the state
    // without a check of their own: the state takes at most half of
    // `limit` (above), and the notices at most `PINNED_NOTICE_BYTES` and a
    // comma each, far less than the other half.
    let mut pinned: &[usize] = &[];
    let notices;
    if start > 0
        && matches!(
            state.phase,
            DirectAgentPhase::Starting | DirectAgentPhase::Failed
        )
    {
        notices = transcript.pinned_notices();
        let mut ahead = notices.partition_point(|&at| at < start);
        while ahead > pinned.len() {
            pinned = &notices[..ahead];
            let reserved: usize = pinned.iter().map(|&at| events[at].1 + 1).sum();
            debug_assert!(
                base + reserved <= limit,
                "pinned notices crowd out the state"
            );
            start = suffix_start(reserved, pinned.len());
            ahead = notices.partition_point(|&at| at < start);
        }
    }
    let kept: Vec<DirectAgentOutput> = pinned
        .iter()
        .map(|&at| events[at].0.clone())
        .chain(events.range(start..).map(|(event, _)| event.clone()))
        .collect();
    state.earlier_omitted = transcript.omitted || kept.len() < transcript.len();
    state.transcript = kept;
    DirectAgentOutput::Snapshot(Box::new(state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::direct_agent::{
        CommandInfo, ConfigCategory, ConfigChoice, ConfigOption, DirectAgentPhase, ModeInfo,
        NoticeKind, PlanStatus, QueuedPrompt, SessionMeta,
    };

    /// A single surviving event can be all that keeps Restart from
    /// replacing a trimmed transcript. A pending action or turn marker
    /// by itself mustn't hide history the agent could return.
    #[test]
    fn restart_distinguishes_conversation_from_bookkeeping() {
        use DirectAgentOutput::*;
        use farhelm_proto::direct_agent::{
            PermissionOption, PermissionOptionKind, PermissionOutcome, QuestionOutcome, StopReason,
            ToolKind,
        };
        for event in [
            UserPrompt {
                synthetic: false,
                text: "ask".into(),
                prompt_id: None,
                attachments: vec![],
                recordings: vec![],
            },
            AssistantTextDelta {
                item_id: "r".into(),
                revision: 1,
                replace: false,
                text: "reply".into(),
                observed_at_ms: None,
            },
            ThoughtDelta {
                item_id: "t".into(),
                revision: 1,
                replace: false,
                text: "thought".into(),
            },
            ToolCallStarted {
                id: "c".into(),
                kind: ToolKind::Execute,
                title: "build".into(),
                locations: vec![],
                body: vec![],
                started_at_ms: None,
                diff_totals: None,
                omitted_parts: 0,
            },
            ToolCallUpdated {
                id: "c".into(),
                title: Some("compile".into()),
                locations: None,
                body: None,
                diff_totals: None,
                omitted_parts: 0,
            },
            ToolCallFinished {
                id: "c".into(),
                finished_at_ms: None,
                outcome: ToolOutcome::Completed,
                exit_code: None,
                body: None,
                diff_totals: None,
                omitted_parts: 0,
            },
            PermissionResolved {
                request_id: "p".into(),
                outcome: PermissionOutcome::Cancelled,
                resolved_at_ms: None,
            },
            QuestionResolved {
                request_id: "q".into(),
                message: "name?".into(),
                outcome: QuestionOutcome::Declined,
                tool_call: None,
                resolved_at_ms: None,
            },
        ] {
            assert!(is_conversation(&event), "{event:?}");
        }
        for event in [
            QuestionRequested(padded_question("q", 8192)),
            PermissionRequested(PermissionRequest {
                child: false,
                request_id: "p".into(),
                requested_at_ms: None,
                tool_call: None,
                title: "build".into(),
                locations: vec![],
                body: vec![],
                options: vec![PermissionOption {
                    id: "allow".into(),
                    label: "Allow".into(),
                    kind: PermissionOptionKind::AllowOnce,
                }],
            }),
            TurnStarted {
                turn: 1,
                started_at_ms: 1,
            },
            TurnUncertain { turn: 1 },
            TurnFinished {
                turn: 1,
                stop_reason: StopReason::EndTurn,
                finished_at_ms: None,
            },
            Notice {
                kind: NoticeKind::Error,
                text: "failed".into(),
            },
            Notice {
                kind: NoticeKind::CheckoutPrep,
                text: "progress".into(),
            },
            PromptRefused {
                prompt_id: "a".into(),
                text: "busy".into(),
            },
            ClearRefused {
                text: "busy".into(),
            },
            CompactRefused {
                request_id: "compact".into(),
                text: "busy".into(),
            },
            QuestionResponseRefused {
                request_id: "b".into(),
                submission_id: "c".into(),
                text: "late".into(),
            },
            UnreadUpdated { prompts: vec![] },
            QueueUpdated {
                prompts: vec![],
                retracted: None,
            },
            PhaseChanged {
                phase: DirectAgentPhase::Ready,
            },
            PendingChanged { pending: None },
            SubagentsUpdated(Default::default()),
            SessionMetaUpdated(Default::default()),
            PlanUpdated { entries: vec![] },
            OutputGap { omitted: None },
            Exited {
                code: Some(1),
                signal: None,
            },
        ] {
            assert!(!is_conversation(&event), "{event:?}");
        }
    }

    /// An unchanged completion must leave the streamed row alone, even
    /// when a single replacement couldn't carry it all. Interleaved
    /// summaries can confirm one part and correct or withdraw another.
    #[test]
    fn confirmations_compare_all_retained_text_before_fitting() {
        let mut kept = Transcript::default();
        let answer = |revision, replace, text: &str| DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision,
            replace,
            text: text.into(),
            observed_at_ms: Some(revision),
        };
        let thought = |id: &str, revision, replace, text: &str| DirectAgentOutput::ThoughtDelta {
            item_id: id.into(),
            revision,
            replace,
            text: text.into(),
        };
        // A trim in an earlier turn must not force every later long
        // answer into a single fitted excerpt when it completes.
        for _ in 0..=TRANSCRIPT_EVENTS {
            kept.push(DirectAgentOutput::OutputGap { omitted: None });
        }
        assert!(kept.omitted);
        let long = "a".repeat(MAX_EVENT_BYTES + 1);
        let mut parts = fit_event(answer(1, false, &long));
        assert!(parts.len() > 1, "the reply spans several events");
        kept.mark_start(&mut parts[0]);
        for part in parts {
            kept.push(part);
        }
        let mut first = thought("one", 1, false, "α");
        kept.mark_start(&mut first);
        kept.push(first);
        kept.push(thought("two", 1, true, "γ"));
        kept.push(answer(256, false, "end"));
        kept.push(thought("one", 2, false, "β"));
        let completed = answer(512, true, &format!("{long}end"));
        assert!(kept.confirms_text(&completed));
        assert!(!kept.confirms_text(&answer(512, true, &long)));
        assert!(kept.confirms_text(&thought("one", 3, true, "αβ")));
        assert!(kept.confirms_text(&thought("two", 2, true, "γ")));
        assert!(!kept.confirms_text(&thought("one", 3, true, "αγ")));
        assert!(!kept.confirms_text(&thought("two", 2, true, "")));
        assert!(!kept.confirms_text(&thought("two", 2, false, "γ")));

        // A correction to just the suffix must still reach a viewer
        // with the old prefix. A retained replacement starts afresh.
        let tail =
            Transcript::from_events(kept.events().skip(kept.len() - 3).cloned().collect(), true);
        assert!(!tail.confirms_text(&thought("one", 3, true, "β")));
        assert!(tail.confirms_text(&thought("two", 2, true, "γ")));
        assert!(!tail.confirms_text(&thought("missing", 3, true, "")));
    }

    /// Why: the marker is all the user gets about what a cut left out. It
    /// used to give the length of the whole text, so a page of output that
    /// lost two lines read as if everything was missing.
    ///
    /// Specified: a cut text fits its limit and is a beginning of the text
    /// followed by the marker, and the length of that beginning plus the
    /// number in the marker is the text's length. That holds one byte over
    /// the limit, where 1003 of 1025 bytes stay and 22 are cut, for a text a
    /// thousand times as long, for the lengths at which the number of bytes
    /// cut has fewer digits than the text's length, and for characters of
    /// several bytes that the limit falls inside. A text at the limit is
    /// kept whole, without a marker.
    #[test]
    fn a_cut_text_says_how_many_bytes_it_left_out() {
        assert_eq!(clamp_text(&"x".repeat(1024), 1024), "x".repeat(1024));
        assert_eq!(
            clamp_text(&"x".repeat(1025), 1024),
            format!("{} … [22 bytes cut]", "x".repeat(1003))
        );
        let texts = ["x".repeat(1024 * 1024), "é".repeat(700), "a🦀".repeat(400)]
            .into_iter()
            .chain((1025..1200).map(|length| "x".repeat(length)))
            .chain((9_990..10_010).map(|length| "x".repeat(length)));
        for text in texts {
            for max in [1021, 1022, 1023, 1024] {
                let clamped = clamp_text(&text, max);
                assert!(clamped.len() <= max, "{} bytes", clamped.len());
                let (kept, marker) = clamped.rsplit_once(" … [").expect("a marker");
                assert!(text.starts_with(kept), "{kept:.80}");
                let cut: usize = marker
                    .strip_suffix(" bytes cut]")
                    .and_then(|cut| cut.parse().ok())
                    .expect("a number of bytes");
                assert_eq!(kept.len() + cut, text.len(), "cut to {max}");
            }
        }
    }

    /// Session metadata far past the event bound: 64 configuration options
    /// of 64 choices with long names, 64 modes and 64 commands, the most
    /// the ACP driver keeps of each list. Each option's current choice is
    /// its last, and the current mode is the last mode, so a cut that keeps
    /// only a list's head would lose them.
    fn enormous_meta() -> SessionMeta {
        let label = |what: &str, index: usize| format!("{what} {index} {}", "\u{1}".repeat(300));
        SessionMeta {
            modes: (0..64)
                .map(|index| ModeInfo {
                    id: format!("mode-{index}"),
                    name: label("mode", index),
                    description: Some(label("described", index)),
                })
                .collect(),
            current_mode: Some("mode-63".to_string()),
            config_options: (0..64)
                .map(|option| ConfigOption {
                    pending: None,
                    id: format!("option-{option}"),
                    name: label("option", option),
                    category: ConfigCategory::Other,
                    current: format!("choice-{option}-63"),
                    choices: (0..64)
                        .map(|choice| ConfigChoice {
                            id: format!("choice-{option}-{choice}"),
                            name: label("choice", choice),
                        })
                        .collect(),
                })
                .collect(),
            commands: (0..64)
                .map(|index| CommandInfo {
                    name: format!("command-{index}"),
                    description: Some(label("does", index)),
                })
                .collect(),
            mid_turn_behavior: farhelm_proto::direct_agent::MidTurnBehavior::Split,
            audio_supported: true,
            context: None,
            ..SessionMeta::default()
        }
    }

    /// Losing a label is harmless because the viewer has IDs. Losing an option must also remove the display
    /// hints and any surviving half of a pick, or an effort change could look like a model-only change.
    #[test]
    fn fitting_keeps_selection_ids_until_their_options_are_cut() {
        use farhelm_proto::direct_agent::{SelectionPhase, UnverifiedSelection};
        let mut meta = enormous_meta();
        meta.config_options.truncate(2);
        meta.config_options[0].category = ConfigCategory::Model;
        meta.config_options[1].category = ConfigCategory::Effort;
        for option in &mut meta.config_options {
            option.pending = Some(option.choices[0].id.clone());
        }
        meta.selection_phase = Some(SelectionPhase::NextStart);
        meta.unverified = Some(UnverifiedSelection {
            model: "earlier".into(),
            effort: None,
        });
        fit_meta(&mut meta, |m| {
            m.config_options.iter().all(|o| o.choices.len() == 1)
        });
        assert_eq!(
            meta.config_options[0].pending.as_deref(),
            Some("choice-0-0")
        );
        assert_eq!(
            meta.config_options[1].pending.as_deref(),
            Some("choice-1-0")
        );
        assert_eq!(meta.selection_phase, Some(SelectionPhase::NextStart));
        assert_eq!(meta.unverified.as_ref().unwrap().model, "earlier");
        fit_meta(&mut meta, |m| m.config_options.len() == 1);
        assert!(meta.config_options[0].pending.is_none());
        assert!(meta.selection_phase.is_none());
        assert!(meta.unverified.is_none());
    }

    /// Why: every live event is encoded for each viewer's stream, which
    /// refuses a message past its bound and ends that viewer's attachment
    /// (R-7KWMV). An agent advertising enormous lists made the session's
    /// meta and plan updates such messages, so every viewer was cut off
    /// each time the agent reported them; the snapshot already cut the
    /// same lists to fit (R-PS4ZX).
    ///
    /// Specified: an advertised meta of 64 options of 64 long choices, 64
    /// modes and 64 commands, and a plan of 64 long entries (the most a
    /// driver keeps) of control characters, each fit to
    /// one event within the event bound that the stream encodes; the meta
    /// keeps the current mode, its other flags, and for every option it
    /// keeps, the current choice; the plan keeps its head.
    #[test]
    fn a_huge_meta_or_plan_update_is_cut_to_the_event_bound() {
        let meta = enormous_meta();
        let event = DirectAgentOutput::SessionMetaUpdated(meta.clone());
        assert!(
            encoded_len(&event) > DIRECT_AGENT_MAX_OUTPUT_MESSAGE,
            "premise: past the stream's bound"
        );
        let fitted = fit_event(event);
        assert_eq!(fitted.len(), 1);
        assert!(encoded_len(&fitted[0]) <= MAX_EVENT_BYTES);
        fitted[0].encode().expect("the stream sends it");
        let DirectAgentOutput::SessionMetaUpdated(kept) = &fitted[0] else {
            panic!("still a meta update: {:.200?}", fitted[0])
        };
        assert_eq!(kept.current_mode, meta.current_mode);
        assert_eq!(kept.modes.len(), 1, "only the current mode is left");
        assert_eq!(kept.modes[0].id, "mode-63");
        assert_eq!(
            kept.mid_turn_behavior,
            farhelm_proto::direct_agent::MidTurnBehavior::Split
        );
        assert!(kept.audio_supported);
        assert!(!kept.config_options.is_empty(), "some options fit");
        for option in &kept.config_options {
            assert_eq!(option.choices.len(), 1, "{}", option.id);
            assert_eq!(option.choices[0].id, option.current);
        }

        let entries: Vec<PlanEntry> = (0..64)
            .map(|index| PlanEntry {
                content: format!("step {index} {}", "\u{1}".repeat(1000)),
                status: PlanStatus::Pending,
            })
            .collect();
        let event = DirectAgentOutput::PlanUpdated {
            entries: entries.clone(),
        };
        assert!(
            encoded_len(&event) > MAX_EVENT_BYTES,
            "premise: past the bound"
        );
        let fitted = fit_event(event);
        assert_eq!(fitted.len(), 1);
        assert!(encoded_len(&fitted[0]) <= MAX_EVENT_BYTES);
        fitted[0].encode().expect("the stream sends it");
        let DirectAgentOutput::PlanUpdated { entries: kept } = &fitted[0] else {
            panic!("still a plan update: {:.200?}", fitted[0])
        };
        assert!(!kept.is_empty());
        assert_eq!(kept[..], entries[..kept.len()], "the plan keeps its head");
    }

    /// Why: a snapshot carries the session's current meta and plan beside
    /// the transcript, and a viewer takes those over what the transcript
    /// replays, so updates kept in the transcript only took room. Enough of
    /// them pushed what came before out of every snapshot, a conversation
    /// clear's warnings among it (R-BWGME, R-650Q4).
    ///
    /// Specified: a transcript given a notice and then many large meta and
    /// plan updates keeps only the notice, and a snapshot of it shows the
    /// notice and says nothing earlier was left out.
    #[test]
    fn the_transcript_keeps_no_meta_or_plan_updates() {
        let mut transcript = Transcript::default();
        let notice = DirectAgentOutput::Notice {
            kind: NoticeKind::Warning,
            text: "The host lost one line.".to_string(),
        };
        transcript.push(notice.clone());
        for _ in 0..16 {
            for event in fit_event(DirectAgentOutput::SessionMetaUpdated(enormous_meta())) {
                transcript.push(event);
            }
            transcript.push(DirectAgentOutput::PlanUpdated {
                entries: vec![PlanEntry {
                    content: "step".to_string(),
                    status: PlanStatus::Pending,
                }],
            });
        }
        assert_eq!(
            transcript.events().cloned().collect::<Vec<_>>(),
            std::slice::from_ref(&notice)
        );
        let DirectAgentOutput::Snapshot(state) = snapshot(snapshot_state(), &transcript) else {
            panic!("a snapshot")
        };
        assert_eq!(state.transcript, [notice]);
        assert!(!state.earlier_omitted);
    }

    /// A snapshot already carries phase, turn uncertainty, the waiting forms
    /// and the whole prompt queue, and a refusal is one viewer's alone.
    /// Keeping any of those live messages would make every snapshot
    /// containing it invalid (R-ZE9PQ, R-ACCKR, R-6A50T).
    ///
    /// Of those interspersed with a notice, only the notice stays.
    #[test]
    fn queue_updates_and_phase_changes_never_enter_the_transcript() {
        let mut transcript = Transcript::default();
        transcript.push(DirectAgentOutput::PhaseChanged {
            phase: DirectAgentPhase::Ready,
        });
        transcript.push(DirectAgentOutput::TurnUncertain { turn: 1 });
        transcript.push(DirectAgentOutput::QueueUpdated {
            prompts: vec![QueuedPrompt {
                wait: None,
                checkpoint_bytes: farhelm_proto::direct_agent::queued_prompt_bytes(
                    "next",
                    &[],
                    &[],
                    Some("next"),
                ),
                synthetic: false,
                text: "next".to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "next".into(),
            }],
            retracted: None,
        });
        let notice = DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: "kept".to_string(),
        };
        transcript.push(notice.clone());
        transcript.push(DirectAgentOutput::QueueUpdated {
            prompts: Vec::new(),
            retracted: Some("next".into()),
        });
        transcript.push(DirectAgentOutput::PromptRefused {
            prompt_id: "prompt-1".to_string(),
            text: "too many prompts are waiting for the agent".to_string(),
        });
        transcript.push(DirectAgentOutput::Notice {
            kind: NoticeKind::InputRefused,
            text: "this request is no longer waiting for an answer".to_string(),
        });
        transcript.push(DirectAgentOutput::QuestionRequested(padded_question(
            "q0",
            8 * 1024,
        )));
        transcript.push(DirectAgentOutput::QuestionResponseRefused {
            request_id: "q0".to_string(),
            submission_id: "s1".to_string(),
            text: "This question is no longer waiting for an answer.".to_string(),
        });
        assert_eq!(
            transcript.events().cloned().collect::<Vec<_>>(),
            std::slice::from_ref(&notice)
        );
    }

    /// Even when the rows give way, a viewer must still see work
    /// behind an approval and know that child coverage is incomplete.
    #[test]
    fn subagents_give_way_before_pending_decisions() {
        use farhelm_proto::direct_agent::{Subagent, SubagentState};
        let mut state = snapshot_state();
        state.pending_questions.push(padded_question("q1", 8192));
        state.subagents.incomplete = true;
        state.subagents.background_count = 1;
        state.subagents.overflow = 2;
        state.subagents.rows.push(Subagent {
            key: 1,
            label: "worker".into(),
            assignment: None,
            state: SubagentState::Running,
            started_at_ms: None,
        });
        let questions = state.pending_questions.clone();
        let budget = encoded_len(&DirectAgentOutput::Snapshot(Box::new(state.clone()))) - 1;
        shed_subagents(&mut state, budget);
        assert_eq!(state.pending_questions, questions);
        assert!(state.subagents.rows.is_empty());
        assert_eq!(state.subagents.overflow, 3);
        assert_eq!(state.subagents.background_count, 1);
        assert!(state.subagents.incomplete);
    }

    fn snapshot_state() -> DirectAgentSnapshot {
        DirectAgentSnapshot {
            conversation: 0,
            unexpected_reset: false,
            phase: DirectAgentPhase::Ready,
            run: farhelm_proto::FailedRun::Id([0xff; 16]),
            meta: SessionMeta::default(),
            plan: Vec::new(),
            turn: None,
            pending_permissions: Vec::new(),
            pending_questions: Vec::new(),
            subagents: Default::default(),
            unread_prompts: Vec::new(),
            queued_prompts: Vec::new(),
            pending: None,
            transcript: Vec::new(),
            earlier_omitted: false,
        }
    }

    /// A full-width reported reading fits but the same counts tagged as
    /// an estimate would cost commands. Omit both, even in snapshots
    /// that have plenty of space.
    #[test]
    fn context_must_fit_the_live_event_at_its_largest() {
        let mut state = snapshot_state();
        state.meta.commands = (0..MAX_KEPT_LIST)
            .map(|n| CommandInfo {
                name: format!("cmd-{n}"),
                description: Some("\u{1}".repeat(330)),
            })
            .collect();
        let event =
            |state: &DirectAgentSnapshot| DirectAgentOutput::SessionMetaUpdated(state.meta.clone());
        state.meta.context = ContextUsage::new(u64::MAX, u64::MAX);
        let padding = MAX_EVENT_BYTES - encoded_len(&event(&state));
        assert!(padding < MAX_KEPT_LIST * (MAX_KEPT_LABEL - 330));
        for (n, cmd) in state.meta.commands.iter_mut().enumerate() {
            let add = padding / MAX_KEPT_LIST + usize::from(n < padding % MAX_KEPT_LIST);
            cmd.description
                .as_mut()
                .expect("label")
                .push_str(&"x".repeat(add));
        }
        assert_eq!(encoded_len(&event(&state)), MAX_EVENT_BYTES);
        let mut without = state.clone();
        without.meta.context = None;
        for reading in [
            ContextUsage::new(1, 1),
            state.meta.context,
            Some(ContextUsage::largest()),
        ] {
            state.meta.context = reading;
            assert_eq!(fit_event(event(&state)), [event(&without)]);
            assert_eq!(
                snapshot(state.clone(), &Transcript::default()),
                DirectAgentOutput::Snapshot(Box::new(without.clone()))
            );
        }
    }

    /// A reconnect in the middle of a compact must see the same operation
    /// and the same absent meter as an attached viewer, even if a driver
    /// still has the old reading.
    #[test]
    fn compacting_hides_context_in_snapshots_and_updates() {
        use farhelm_proto::direct_agent::{CompactOperation, CompactStatus};
        let mut state = snapshot_state();
        state.meta.compact_supported = true;
        state.meta.compact = Some(CompactOperation {
            request_id: "current".into(),
            status: CompactStatus::Running,
        });
        let mut stale = state.clone();
        stale.meta.context = Some(ContextUsage::largest());
        assert_eq!(
            fit_event(DirectAgentOutput::SessionMetaUpdated(stale.meta.clone())),
            [DirectAgentOutput::SessionMetaUpdated(state.meta.clone())]
        );
        assert_eq!(
            snapshot(stale, &Transcript::default()),
            DirectAgentOutput::Snapshot(Box::new(state))
        );
    }

    /// Even when the transcript fills its budget exactly, the snapshot
    /// reserve holds the largest reading without costing the oldest event.
    #[test]
    fn context_never_costs_a_snapshot_event() {
        let mut state = snapshot_state();
        let base = encoded_len(&DirectAgentOutput::Snapshot(Box::new(state.clone())));
        let mut transcript = Transcript::default();
        let delta = |n, revision| DirectAgentOutput::ThoughtDelta {
            item_id: "thought".into(),
            revision,
            replace: false,
            text: "x".repeat(n),
        };
        let overhead = encoded_len(&delta(0, 1)) + 1;
        let mut revision = 1;
        let mut room = DIRECT_AGENT_MAX_OUTPUT_MESSAGE - SNAPSHOT_SLACK - base;
        while room >= MAX_EVENT_BYTES {
            transcript.push(delta(MAX_EVENT_BYTES - overhead, revision));
            revision += 1;
            room -= MAX_EVENT_BYTES;
        }
        assert!(room > overhead);
        transcript.push(delta(room - overhead, revision));
        assert_eq!(
            base + transcript.bytes() + transcript.len(),
            DIRECT_AGENT_MAX_OUTPUT_MESSAGE - SNAPSHOT_SLACK
        );
        let DirectAgentOutput::Snapshot(mut expected) = snapshot(state.clone(), &transcript) else {
            panic!("snapshot")
        };
        assert!(!expected.earlier_omitted);
        state.meta.context = Some(ContextUsage::largest());
        expected.meta.context = state.meta.context;
        let after = snapshot(state, &transcript);
        assert!(after.encode().expect("encodes").len() <= DIRECT_AGENT_MAX_OUTPUT_MESSAGE);
        assert_eq!(after, DirectAgentOutput::Snapshot(expected));
    }

    /// Why: R-ZE9PQ, R-6A50T. While a run starts or after its start failed,
    /// a snapshot keeps a bounded prefix of the current run's startup notices
    /// ahead of the newest events. It must not change a snapshot that holds
    /// everything, show a notice twice, bring back an earlier run's notices
    /// (a viewer hides those), or keep a Restart separator after the notices
    /// it puts ahead (which would make a viewer read them as an earlier
    /// run's).
    ///
    /// Specified: a transcript of an earlier run's notice, the separator, the
    /// current run's two notices and replies of about 1.4 MiB gives, while
    /// starting or failed, a snapshot of the current run's notices then the
    /// newest replies, with no separator and no earlier notice, flagged as
    /// omitting events; while ready, the newest replies alone. A transcript
    /// that fits whole is the same snapshot in every phase.
    #[test]
    fn a_starting_or_failed_snapshot_puts_the_runs_startup_notices_ahead() {
        let notice = |text: &str| DirectAgentOutput::Notice {
            kind: NoticeKind::CheckoutPrep,
            text: text.to_string(),
        };
        let separator = DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: RESTART_SEPARATOR.to_string(),
        };
        let reply = |n: usize| DirectAgentOutput::AssistantTextDelta {
            item_id: format!("r{n}"),
            revision: 1,
            replace: false,
            observed_at_ms: None,
            text: format!("{n:04}{}", "x".repeat(100_000)),
        };
        // Replies alternate with prompts so no two deltas merge.
        let prompt = DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "go on".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        };
        let mut events = vec![
            notice("earlier run"),
            separator.clone(),
            notice("this run, first"),
            notice("this run, second"),
        ];
        for n in 0..14 {
            events.push(reply(n));
            events.push(prompt.clone());
        }
        let transcript = Transcript::from_events(events.clone(), false);
        let taken = |phase: DirectAgentPhase, transcript: &Transcript| {
            let DirectAgentOutput::Snapshot(snapshot) = snapshot(
                DirectAgentSnapshot {
                    phase,
                    ..snapshot_state()
                },
                transcript,
            ) else {
                panic!("a snapshot");
            };
            snapshot
        };
        for phase in [DirectAgentPhase::Starting, DirectAgentPhase::Failed] {
            let snapshot = taken(phase, &transcript);
            assert!(snapshot.earlier_omitted, "{phase:?}");
            assert_eq!(
                snapshot.transcript[..2],
                [notice("this run, first"), notice("this run, second")],
                "{phase:?}"
            );
            assert!(
                !snapshot.transcript[2..].contains(&separator)
                    && !snapshot.transcript.contains(&notice("earlier run")),
                "{phase:?}"
            );
            assert_eq!(snapshot.transcript.last(), Some(&prompt), "{phase:?}");
            assert!(
                snapshot.transcript.contains(&reply(13))
                    && !snapshot.transcript.contains(&reply(0)),
                "the newest replies follow, not the oldest: {phase:?}"
            );
        }
        let ready = taken(DirectAgentPhase::Ready, &transcript);
        assert!(
            !ready.transcript.contains(&notice("this run, first")),
            "once ready, nothing is put ahead"
        );

        let whole = Transcript::from_events(events[..6].to_vec(), false);
        for phase in [
            DirectAgentPhase::Starting,
            DirectAgentPhase::Failed,
            DirectAgentPhase::Ready,
        ] {
            let snapshot = taken(phase, &whole);
            assert_eq!(snapshot.transcript, events[..6], "{phase:?}");
            assert!(!snapshot.earlier_omitted, "{phase:?}");
        }
    }

    /// Why: R-ZE9PQ, R-6A50T. The notices a snapshot puts ahead count
    /// against its event bound like any other event, and only those the
    /// newest events do not reach need room of their own: reserving room
    /// for one the suffix holds anyway would drop newer events that fit.
    ///
    /// Specified: a starting run's transcript of two notices, about 5000
    /// prompts, a third notice and ten more prompts snapshots to exactly
    /// the event bound, the two notices first and the third once, in its
    /// place among the newest events.
    #[test]
    fn a_pinned_snapshot_fills_the_event_bound_and_reserves_only_unreached_notices() {
        let notice = |text: &str| DirectAgentOutput::Notice {
            kind: NoticeKind::CheckoutPrep,
            text: text.to_string(),
        };
        let prompt = |n: usize| DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: format!("prompt {n}"),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        };
        let mut events = vec![notice("first"), notice("second")];
        events.extend((0..5000).map(prompt));
        events.push(notice("late"));
        events.extend((5000..5010).map(prompt));
        let transcript = Transcript::from_events(events, false);
        assert_eq!(transcript.len(), 5013, "the premise: nothing trimmed");
        let DirectAgentOutput::Snapshot(snapshot) = snapshot(
            DirectAgentSnapshot {
                phase: DirectAgentPhase::Starting,
                ..snapshot_state()
            },
            &transcript,
        ) else {
            panic!("a snapshot");
        };
        assert!(snapshot.earlier_omitted);
        assert_eq!(snapshot.transcript.len(), DIRECT_AGENT_MAX_SNAPSHOT_EVENTS);
        assert_eq!(
            snapshot.transcript[..2],
            [notice("first"), notice("second")]
        );
        let late: Vec<usize> = snapshot
            .transcript
            .iter()
            .enumerate()
            .filter(|(_, event)| **event == notice("late"))
            .map(|(at, _)| at)
            .collect();
        assert_eq!(late, [DIRECT_AGENT_MAX_SNAPSHOT_EVENTS - 11]);
        assert_eq!(snapshot.transcript.last(), Some(&prompt(5009)));
    }

    /// A verbose checkout must keep making progress visible. Both limits
    /// discard its oldest lines first and tell viewers about the gap.
    #[test]
    fn startup_notices_trim_oldest_first() {
        for (count, width) in [(TRANSCRIPT_EVENTS + 1, 0), (32, 100_000)] {
            let mut transcript = Transcript::default();
            let notice = |n: usize| DirectAgentOutput::Notice {
                kind: NoticeKind::CheckoutPrep,
                text: format!("{n}{}", "x".repeat(width)),
            };
            for n in 0..count {
                transcript.push(notice(n));
            }
            assert!(transcript.omitted);
            assert!(transcript.bytes() <= TRANSCRIPT_BYTES);
            assert!(transcript.len() <= TRANSCRIPT_EVENTS);
            assert!(transcript.len() > 0);
            assert!(
                transcript
                    .events()
                    .cloned()
                    .eq((count - transcript.len()..count).map(notice))
            );
        }
    }

    /// Why: merged deltas are counted against the transcript's byte budget
    /// without encoding the merged text again, which is right only because
    /// JSON escapes a string one character at a time; text that needs
    /// escaping is where a shortcut would go wrong.
    ///
    /// The last chunk dates the merged text. Check the exact byte count
    /// after each change in timestamp width, including an undated tail
    /// from recovery which must clear the earlier observation.
    #[test]
    fn merged_deltas_count_their_exact_encoded_size() {
        let mut transcript = Transcript::default();
        for (revision, (chunk, observed_at_ms)) in (8..).zip([
            ("a \"quoted\" ", None),
            ("back\\slash ", Some(1)),
            ("tab\tnew\nline ", Some(u64::MAX)),
            ("\u{1}ctl ", Some(42)),
            ("ünï ☃", None),
        ]) {
            transcript.push(DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision,
                replace: revision == 8,
                text: chunk.into(),
                observed_at_ms,
            });
            let events: Vec<_> = transcript.events().cloned().collect();
            assert_eq!(events.len(), 1, "{events:?}");
            assert!(
                matches!(&events[0], DirectAgentOutput::AssistantTextDelta { observed_at_ms: kept, .. } if *kept == observed_at_ms)
            );
            assert_eq!(transcript.bytes(), encoded_len(&events[0]));
        }
    }

    /// The byte left for text would fit the next character on its own.
    /// Its timestamp tips the merged event over the limit, so both chunks
    /// must stay separate, each with its own observation time.
    #[test]
    fn a_timestamp_that_prevents_a_merge_stays_on_its_own_delta() {
        let delta = |text, observed_at_ms: Option<u64>| DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: if observed_at_ms.is_some() { 2 } else { 1 },
            replace: false,
            text,
            observed_at_ms,
        };
        let overhead = encoded_len(&delta(String::new(), None));
        let first = delta("a".repeat(MAX_EVENT_BYTES - overhead - 1), None);
        assert_eq!(encoded_len(&first), MAX_EVENT_BYTES - 1);
        let next = delta("b".into(), Some(10));
        let mut transcript = Transcript::default();
        transcript.push(first.clone());
        transcript.push(next.clone());
        assert_eq!(transcript.events().collect::<Vec<_>>(), [&first, &next]);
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
        for (revision, word) in (1..).zip(["Hel", "lo", " world"]) {
            transcript.push(DirectAgentOutput::AssistantTextDelta {
                item_id: "r".into(),
                revision,
                replace: false,
                text: word.into(),
                observed_at_ms: Some(10),
            });
        }
        let thought = |revision, text: &str| DirectAgentOutput::ThoughtDelta {
            item_id: "t".into(),
            revision,
            replace: false,
            text: text.into(),
        };
        transcript.push(thought(1, "a"));
        transcript.push(thought(2, "b"));
        transcript.push(DirectAgentOutput::AssistantTextDelta {
            item_id: "r".into(),
            revision: 4,
            replace: false,
            text: "!".into(),
            observed_at_ms: Some(20),
        });
        let events: Vec<_> = transcript.events().cloned().collect();
        assert_eq!(
            events,
            vec![
                DirectAgentOutput::AssistantTextDelta {
                    item_id: "r".into(),
                    revision: 3,
                    replace: false,
                    observed_at_ms: Some(10),
                    text: "Hello world".into()
                },
                thought(2, "ab"),
                DirectAgentOutput::AssistantTextDelta {
                    item_id: "r".into(),
                    revision: 4,
                    replace: false,
                    text: "!".into(),
                    observed_at_ms: Some(20)
                },
            ]
        );
    }

    /// Two commands reporting in alternation must leave room for their
    /// prompt and both drawers on reattach. The last tail of each stays
    /// in reporting order, even when a call ends without repeating it.
    #[test]
    fn interleaved_output_tails_do_not_evict_their_own_calls() {
        use farhelm_proto::direct_agent::ToolKind;
        let start = |id: &str| DirectAgentOutput::ToolCallStarted {
            id: id.into(),
            kind: ToolKind::Execute,
            title: id.into(),
            started_at_ms: Some(1),
            locations: vec![],
            body: vec![],
            diff_totals: None,
            omitted_parts: 0,
        };
        let update = |id: &str, n: usize| DirectAgentOutput::ToolCallUpdated {
            id: id.into(),
            title: None,
            locations: None,
            body: Some(vec![ToolBody::Text {
                text: format!("{} {id} {n}", "x".repeat(1024)),
            }]),
            diff_totals: None,
            omitted_parts: 0,
        };
        let mut expected = vec![
            DirectAgentOutput::UserPrompt {
                synthetic: false,
                text: "build and test".into(),
                attachments: vec![],
                recordings: vec![],
                prompt_id: None,
            },
            start("a"),
            start("b"),
        ];
        let mut transcript = Transcript::from_events(expected.clone(), false);
        transcript.push(update("a", 0));
        let notice = DirectAgentOutput::Notice {
            kind: NoticeKind::CheckoutPrep,
            text: "checkout".into(),
        };
        transcript.push(notice.clone());
        let rounds = TRANSCRIPT_BYTES / 2 / 1024;
        for n in 1..=rounds {
            for id in ["b", "a"] {
                transcript.push_observing_trim(update(id, n), |_| panic!("unexpected eviction"));
            }
        }
        expected.extend([notice, update("b", rounds), update("a", rounds)]);
        for id in ["a", "b"] {
            let finish = DirectAgentOutput::ToolCallFinished {
                id: id.into(),
                finished_at_ms: Some(2),
                outcome: ToolOutcome::Completed,
                exit_code: Some(0),
                body: None,
                diff_totals: None,
                omitted_parts: 0,
            };
            transcript.push(finish.clone());
            expected.push(finish);
        }
        assert_eq!(
            transcript.bytes(),
            expected.iter().map(encoded_len).sum::<usize>()
        );
        let DirectAgentOutput::Snapshot(state) = snapshot(snapshot_state(), &transcript) else {
            panic!("expected a snapshot");
        };
        assert!(!state.earlier_omitted);
        assert_eq!(state.transcript, expected);
    }

    /// A tool's title and paths can change independently of its body.
    /// A finish with an empty body clears both counts but must leave the
    /// latest metadata intact and an older use of the ID alone.
    #[test]
    fn replacing_a_tool_body_keeps_independent_updates() {
        let title = |name: &str| DirectAgentOutput::ToolCallUpdated {
            id: "a".into(),
            title: Some(name.into()),
            locations: Some(vec![]),
            body: None,
            diff_totals: None,
            omitted_parts: 0,
        };
        let mut initial = title("early");
        if let DirectAgentOutput::ToolCallUpdated {
            body,
            diff_totals,
            omitted_parts,
            ..
        } = &mut initial
        {
            *body = Some(vec![ToolBody::Text {
                text: "running".into(),
            }]);
            *diff_totals = Some(ToolDiffTotals {
                added: 4,
                removed: 2,
            });
            *omitted_parts = 2;
        }
        let finish = |body| DirectAgentOutput::ToolCallFinished {
            id: "a".into(),
            finished_at_ms: None,
            outcome: ToolOutcome::Completed,
            exit_code: None,
            body,
            diff_totals: None,
            omitted_parts: 0,
        };
        let mut transcript = Transcript::from_events(
            vec![
                initial.clone(),
                finish(None),
                initial.clone(),
                title("late"),
            ],
            false,
        );
        transcript.push(finish(Some(vec![])));
        let expected = [
            initial,
            finish(None),
            title("early"),
            title("late"),
            finish(Some(vec![])),
        ];
        assert!(transcript.events().eq(&expected));
        assert_eq!(
            transcript.bytes(),
            expected.iter().map(encoded_len).sum::<usize>()
        );
    }

    /// Reattachment must never replay withdrawn text. An item can span
    /// other entries, even entries of the same kind. Replacing it keeps
    /// the first position and drops all its pieces, including their cost.
    #[test]
    fn a_replacement_rewrites_only_its_item() {
        let reply =
            |id: &str, revision, replace, text: &str| DirectAgentOutput::AssistantTextDelta {
                item_id: id.into(),
                revision,
                replace,
                text: text.into(),
                observed_at_ms: Some(42),
            };
        let notice = DirectAgentOutput::Notice {
            kind: NoticeKind::CheckoutPrep,
            text: "checkout".into(),
        };
        let other = reply("other", 1, false, "keep");
        let mut transcript = Transcript::from_events(
            vec![
                reply("first", 1, false, "hidden"),
                other.clone(),
                notice.clone(),
                reply("first", 2, false, " too"),
            ],
            false,
        );
        assert_eq!(transcript.len(), 4);
        let replacement = reply("first", 3, true, "revised");
        transcript.push(replacement.clone());
        let expected = vec![replacement, other.clone(), notice.clone()];
        assert!(transcript.events().eq(&expected));
        assert_eq!(
            transcript.bytes(),
            expected.iter().map(encoded_len).sum::<usize>()
        );
        assert!(
            Transcript::from_events(expected, false)
                .events()
                .eq(transcript.events())
        );
        transcript.push(reply("first", 4, true, ""));
        assert!(transcript.events().eq([&other, &notice]));
        assert_eq!(
            transcript.bytes(),
            encoded_len(&other) + encoded_len(&notice)
        );
        assert!(!transcript.omitted);
    }

    /// A large revision gets one marked excerpt. Splitting a replacement
    /// would let an attachment see part of a correction as the whole item.
    #[test]
    fn an_oversized_replacement_stays_one_revision() {
        let pieces = fit_event(DirectAgentOutput::ThoughtDelta {
            item_id: "t".into(),
            revision: 8,
            replace: true,
            text: "é".repeat(MAX_EVENT_BYTES),
        });
        let [
            DirectAgentOutput::ThoughtDelta {
                item_id,
                revision: 8,
                replace: true,
                text,
            },
        ] = pieces.as_slice()
        else {
            panic!("expected one replacement at revision 8");
        };
        assert_eq!(item_id, "t");
        assert!(text.starts_with('é') && text.ends_with("bytes cut]"));
        assert!(encoded_len(&pieces[0]) <= MAX_EVENT_BYTES);
    }

    /// A cut patch needs the full counts and the status even if its
    /// excerpt no longer reaches the last changed line.
    #[test]
    fn a_patch_excerpt_keeps_whole_counts_and_status() {
        use farhelm_proto::direct_agent::PatchStatus;
        let patch = format!("@@ -1 +1 @@\n-{}\n+after\n", "é".repeat(MAX_EVENT_BYTES));
        let (parts, totals, omitted) = fit_body(vec![ToolBody::Patch {
            path: "before".into(),
            kind: PatchKind::Update {
                move_path: Some("after".into()),
            },
            status: PatchStatus::Failed,
            patch: patch.clone(),
            truncated: false,
        }]);
        assert_eq!(omitted, 0);
        assert_eq!(
            totals,
            Some(ToolDiffTotals {
                added: 1,
                removed: 1
            })
        );
        let [
            ToolBody::Patch {
                kind:
                    PatchKind::Update {
                        move_path: Some(dest),
                    },
                patch: excerpt,
                truncated: true,
                status: PatchStatus::Failed,
                ..
            },
        ] = parts.as_slice()
        else {
            panic!("expected one shortened, failed patch with its move destination");
        };
        assert_eq!(dest, "after");
        assert!(!excerpt.is_empty() && patch.starts_with(excerpt) && !excerpt.contains("+after"));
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
    /// each fit and carry the same observation time even with worst-case
    /// escaping. Together they hold the whole text. A thought splits the
    /// same way. A notice and a prompt are cut and fit, even when the text is
    /// a sixth of the bound in control characters, which fills the bound by
    /// itself and leaves nothing for the rest of the event. A huge tool body
    /// is cut with a marker and fits.
    #[test]
    fn oversized_events_are_split_or_cut_to_fit() {
        let text = "\u{1}".repeat(32 * 1024) + &"é".repeat(200 * 1024);
        let pieces = fit_event(DirectAgentOutput::AssistantTextDelta {
            item_id: "r".into(),
            revision: 9,
            replace: false,
            text: text.clone(),
            observed_at_ms: Some(u64::MAX),
        });
        assert!(pieces.len() > 1);
        let mut joined = String::new();
        for (expected, piece) in (9..).zip(&pieces) {
            assert!(encoded_len(piece) <= MAX_EVENT_BYTES);
            let DirectAgentOutput::AssistantTextDelta {
                item_id,
                revision,
                replace: false,
                text,
                observed_at_ms,
            } = piece
            else {
                panic!("a delta splits into deltas")
            };
            assert_eq!(item_id, "r");
            assert_eq!(*revision, expected);
            assert_eq!(*observed_at_ms, Some(u64::MAX));
            joined.push_str(text);
        }
        assert_eq!(joined, text);

        let thought = "\u{1}".repeat(25 * 1024);
        let pieces = fit_event(DirectAgentOutput::ThoughtDelta {
            item_id: "t".into(),
            revision: 1,
            replace: false,
            text: thought.clone(),
        });
        let joined = pieces.iter().map(|piece| {
            assert!(encoded_len(piece) <= MAX_EVENT_BYTES);
            let DirectAgentOutput::ThoughtDelta { text, .. } = piece else {
                panic!("a thought splits into thoughts")
            };
            text.as_str()
        });
        assert_eq!(joined.collect::<String>(), thought);

        let text = "\u{1}".repeat(MAX_EVENT_BYTES / 6);
        for event in [
            DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                text: text.clone(),
            },
            DirectAgentOutput::UserPrompt {
                synthetic: false,
                text,
                attachments: vec!["/a.png".into()],
                recordings: Vec::new(),
                prompt_id: Some("prompt-1".into()),
            },
        ] {
            assert!(encoded_len(&event) > MAX_EVENT_BYTES, "premise");
            let fitted = fit_event(event);
            assert_eq!(fitted.len(), 1);
            assert!(encoded_len(&fitted[0]) <= MAX_EVENT_BYTES);
            let (DirectAgentOutput::Notice { text, .. }
            | DirectAgentOutput::UserPrompt { text, .. }) = &fitted[0]
            else {
                panic!("the event keeps its kind")
            };
            assert!(text.starts_with('\u{1}') && text.ends_with("bytes cut]"));
        }

        let tool = fit_event(DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms: None,
            id: "t1".into(),
            outcome: farhelm_proto::direct_agent::ToolOutcome::Completed,
            body: Some(vec![ToolBody::Text {
                text: "\u{1}".repeat(400 * 1024),
            }]),
        });
        assert_eq!(tool.len(), 1);
        assert!(encoded_len(&tool[0]) <= MAX_EVENT_BYTES);
    }

    /// Why: a viewer that reconnects settles the prompt it sent by the ID
    /// in the transcript (R-A70GF). A long prompt whose cut copy lost the ID
    /// would read as unsent there, and the user could run it twice.
    ///
    /// Specified: fitting a prompt past the event bound shortens its text and
    /// keeps its ID, within the bound.
    #[test]
    fn cutting_a_prompt_keeps_its_id() {
        let fitted = fit_event(DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "\u{1}".repeat(MAX_EVENT_BYTES),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: Some("prompt-1".to_string()),
        });
        let [
            DirectAgentOutput::UserPrompt {
                text, prompt_id, ..
            },
        ] = fitted.as_slice()
        else {
            panic!("one prompt");
        };
        assert!(text.len() < MAX_EVENT_BYTES, "premise: it was cut");
        assert_eq!(prompt_id.as_deref(), Some("prompt-1"));
        assert!(encoded_len(&fitted[0]) <= MAX_EVENT_BYTES);
    }

    /// Cutting even the tail drops the entire list. A range can still
    /// fit the shortened text without proving the prompt survived intact.
    #[test]
    fn cutting_a_prompt_drops_even_recordings_in_the_kept_prefix() {
        let event = DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "x".repeat(MAX_EVENT_BYTES),
            attachments: vec!["/a.wav".into()],
            recordings: vec![farhelm_proto::direct_agent::PromptRecording {
                attachment: 0,
                duration_ms: 20,
                instruction: Some(0..1),
            }],
            prompt_id: None,
        };
        event.validate().expect("valid before fitting");
        assert!(encoded_len(&event) > MAX_EVENT_BYTES);
        let fitted = fit_event(event);
        assert!(matches!(
            fitted.as_slice(),
            [DirectAgentOutput::UserPrompt { text, attachments, recordings, .. }]
                if text.starts_with('x') && text.len() < MAX_EVENT_BYTES
                    && attachments.as_slice() == ["/a.wav"] && recordings.is_empty()
        ));
        fitted[0].validate().expect("valid after fitting");
    }

    /// Why: a tool event's paths are never cut by the body's usual cut, and
    /// JSON escapes a control character into six bytes, so a call with many
    /// long paths, or text that escapes badly, could be kept and shown past
    /// the event bound, and a restore then skipped it without a word: the
    /// drawer lost the call, or showed it as an earlier update left it (the
    /// trailing review's checkpoint finding, R-PS4ZX, R-HADPJ). The bound
    /// must hold for the whole encoded event, whatever it carries.
    ///
    /// Specified: a start with 64 locations and 64 diff parts whose paths
    /// are 4 KiB of control characters, a 4 KiB title of them and long diff
    /// text; an update giving such locations and no body; an ending whose
    /// one text part is 100 KiB of control characters; and a permission
    /// record with a 21 KiB title and 64 options whose labels are 1 KiB of
    /// control characters each fit the bound once fitted, validate and
    /// retain their observation times.
    /// The start keeps its first location and first part. It counts omitted
    /// parts separately from the closing text about paths. The update gains
    /// no body and the record keeps every option. Fitting a fitted event
    /// again changes nothing, and an event over the bound by its body text
    /// alone is cut as before, its paths whole and no part added.
    #[test]
    fn a_tool_event_fits_the_bound_whole_paths_and_escaping_included() {
        use farhelm_proto::direct_agent::{
            PermissionOption, PermissionOptionKind, ToolKind, ToolOutcome,
        };
        let control = |n: usize| "\u{1}".repeat(n);
        let path = |index: usize| format!("/{index}{}", control(DIRECT_AGENT_MAX_PATH_BYTES - 8));
        let locations: Vec<ToolLocation> = (0..MAX_KEPT_LIST)
            .map(|index| ToolLocation {
                path: path(index),
                line: Some(1),
            })
            .collect();
        let body: Vec<ToolBody> = (0..MAX_KEPT_LIST)
            .map(|index| ToolBody::Diff {
                truncated: false,
                path: path(index),
                old_text: Some(control(4 * 1024)),
                new_text: control(4 * 1024),
            })
            .collect();
        let started = DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: Some(10),
            id: "c1".into(),
            kind: ToolKind::Edit,
            title: control(DIRECT_AGENT_MAX_LABEL_BYTES),
            locations: locations.clone(),
            body,
        };
        let updated = DirectAgentOutput::ToolCallUpdated {
            diff_totals: None,
            omitted_parts: 0,
            id: "c1".into(),
            title: None,
            locations: Some(locations.clone()),
            body: None,
        };
        let finished = DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms: Some(30),
            id: "c1".into(),
            outcome: ToolOutcome::Completed,
            body: Some(vec![ToolBody::Text {
                text: control(100 * 1024),
            }]),
        };
        let options: Vec<PermissionOption> = (0..MAX_KEPT_LIST)
            .map(|index| PermissionOption {
                id: format!("o{index}"),
                label: control(MAX_KEPT_LABEL),
                kind: PermissionOptionKind::AllowOnce,
            })
            .collect();
        let record = DirectAgentOutput::PermissionRequested(PermissionRequest {
            child: false,
            requested_at_ms: Some(20),
            request_id: "p0".into(),
            tool_call: Some("c1".into()),
            title: control(MAX_EVENT_BYTES / 6),
            locations: Vec::new(),
            body: Vec::new(),
            options,
        });
        for event in [&started, &updated, &finished, &record] {
            assert!(
                encoded_len(event) > MAX_EVENT_BYTES,
                "premise: {event:.80?}"
            );
        }

        let fit = |event: &DirectAgentOutput| {
            let [fitted] = fit_event(event.clone())
                .try_into()
                .expect("a tool event or a record stays one event");
            assert!(encoded_len(&fitted) <= MAX_EVENT_BYTES, "{fitted:.80?}");
            fitted.validate().expect("valid");
            assert_eq!(
                fit_event(fitted.clone()),
                std::slice::from_ref(&fitted),
                "fitted once"
            );
            fitted
        };
        let DirectAgentOutput::ToolCallStarted {
            started_at_ms: Some(10),
            locations: kept,
            body,
            omitted_parts,
            ..
        } = fit(&started)
        else {
            panic!("a start")
        };
        assert_eq!(kept[0], locations[0], "the first path is kept whole");
        assert!(kept.len() < locations.len());
        assert!(matches!(&body[0], ToolBody::Diff { path: first, .. } if *first == path(0)));
        let Some(ToolBody::Text { text: marker }) = body.last() else {
            panic!("the body ends with the marker: {body:.80?}")
        };
        let paths_cut = locations.len() - kept.len();
        let parts_cut = MAX_KEPT_LIST - (body.len() - 1);
        assert_eq!(*marker, cut_marker(paths_cut, 0));
        assert_eq!(omitted_parts as usize, parts_cut);
        let DirectAgentOutput::ToolCallUpdated {
            locations: Some(kept),
            body: None,
            ..
        } = fit(&updated)
        else {
            panic!("an update with paths and no body")
        };
        assert_eq!(kept[0], locations[0]);
        assert!(matches!(
            fit(&finished),
            DirectAgentOutput::ToolCallFinished {
                finished_at_ms: Some(30),
                ..
            }
        ));
        let DirectAgentOutput::PermissionRequested(fitted) = fit(&record) else {
            panic!("a record")
        };
        assert_eq!(fitted.options.len(), MAX_KEPT_LIST, "every option is named");
        assert_eq!(fitted.requested_at_ms, Some(20));

        // Over the bound by its text alone: the usual cut, nothing more.
        let wordy = DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: None,
            id: "c2".into(),
            kind: ToolKind::Execute,
            title: "make".into(),
            locations: locations[..1].to_vec(),
            body: vec![ToolBody::Text {
                text: "y".repeat(400 * 1024),
            }],
        };
        let DirectAgentOutput::ToolCallStarted {
            locations: kept,
            body,
            ..
        } = fit(&wordy)
        else {
            panic!("a start")
        };
        assert_eq!(kept, locations[..1]);
        assert_eq!(
            body,
            [ToolBody::Text {
                text: clamp_text(&"y".repeat(400 * 1024), MAX_EVENT_BYTES / 6)
            }]
        );
    }

    /// The diff in `body`'s part `index`, and the lines a viewer draws of it
    /// as removed and as added.
    fn drawn(body: &[ToolBody], index: usize) -> (Vec<&str>, Vec<&str>) {
        let ToolBody::Diff {
            old_text, new_text, ..
        } = &body[index]
        else {
            panic!("part {index} is a diff: {:.80?}", body[index])
        };
        let old: Vec<&str> = old_text
            .as_deref()
            .unwrap_or_default()
            .split_inclusive('\n')
            .collect();
        let new: Vec<&str> = new_text.split_inclusive('\n').collect();
        let (before, after) = diff_common_lines(&old, &new);
        (
            old[before..old.len() - after].to_vec(),
            new[before..new.len() - after].to_vec(),
        )
    }

    /// `count` numbered lines of 32 bytes each.
    fn numbered(name: &str, count: usize) -> Vec<String> {
        (0..count)
            .map(|index| format!("{:<31}\n", format!("{name} {index}")))
            .collect()
    }

    /// Why: agents send an edit as the whole old and new file, and the two
    /// used to be cut each by itself. In a file past 16 KiB the user then saw
    /// lines nobody had touched as added and removed, or no change at all
    /// when the edit came after the cut (R-BGGMT).
    ///
    /// Specified: of a line inserted near the top of a 100 KB file, a line
    /// replaced near its end by one as long, a line removed at its end, and
    /// its last line losing its line break, a viewer draws exactly that
    /// change, and the body says nothing about missing changes. Fitting the
    /// body again changes nothing.
    #[test]
    fn a_small_edit_to_a_large_file_shows_only_its_own_lines() {
        let file = numbered("line", 3200);
        let edited = |edit: &dyn Fn(&mut Vec<String>)| {
            let mut lines = file.clone();
            edit(&mut lines);
            lines.concat()
        };
        let last = file.len() - 1;
        let swapped = file[3000].to_uppercase();
        let bare = file[last].trim_end_matches('\n').to_owned();
        for (new_text, removed, added) in [
            (
                edited(&|lines| lines.insert(2, "new\n".into())),
                vec![],
                vec!["new\n"],
            ),
            (
                edited(&|lines| lines[3000] = swapped.clone()),
                vec![file[3000].as_str()],
                vec![swapped.as_str()],
            ),
            (
                edited(&|lines| lines.truncate(last)),
                vec![file[last].as_str()],
                vec![],
            ),
            (
                edited(&|lines| lines[last] = bare.clone()),
                vec![file[last].as_str()],
                vec![bare.as_str()],
            ),
        ] {
            let (body, totals, omitted) = fit_body(vec![ToolBody::Diff {
                truncated: false,
                path: "/a.rs".into(),
                old_text: Some(file.concat()),
                new_text,
            }]);
            assert_eq!(body.len(), 1, "nothing is missing");
            assert_eq!(drawn(&body, 0), (removed, added));
            assert_eq!((totals, omitted), (None, 0));
            assert_eq!(fit_body(body.clone()).0, body);
        }
    }

    /// A cut change must still draw only the change, with a mark that it
    /// was cut and the original counts even if cut again (R-BGGMT).
    ///
    /// Specified: a rewritten stretch, a long insertion at the start, in the
    /// middle and at the end of a file, a long deletion, and a long new file
    /// each keep the first changed lines, whole, on the side that has them,
    /// and draw none of the file's other lines. One side gets whatever
    /// the other doesn't need, down to the last whole line.
    #[test]
    fn a_change_too_long_to_show_keeps_its_first_lines_and_says_so() {
        let file = numbered("line", 100);
        let long = numbered("new", 2000);
        let other = numbered("old", 2000);
        let around =
            |at: usize, change: &[String]| [&file[..at], change, &file[at..]].concat().concat();
        let whole = file.concat();
        // The two texts, then the lines a viewer would draw of them whole.
        type Case<'a> = (
            &'static str,
            Option<String>,
            String,
            &'a [String],
            &'a [String],
        );
        let cases: [Case<'_>; 6] = [
            (
                "rewritten",
                Some(around(50, &other)),
                around(50, &long),
                &other[..],
                &long[..],
            ),
            ("start", Some(whole.clone()), around(0, &long), &[], &long),
            ("middle", Some(whole.clone()), around(50, &long), &[], &long),
            ("end", Some(whole.clone()), around(100, &long), &[], &long),
            ("deleted", Some(around(50, &other)), whole, &other, &[]),
            ("new file", None, long.concat(), &[], &long),
        ];
        for (name, old_text, new_text, removed, added) in cases {
            let (mut body, totals, omitted) = fit_body(vec![ToolBody::Diff {
                truncated: false,
                path: "/a.rs".into(),
                old_text,
                new_text,
            }]);
            assert_eq!(omitted, 0);
            assert_eq!(
                totals,
                Some(ToolDiffTotals {
                    added: added.len() as u64,
                    removed: removed.len() as u64
                })
            );
            for total in [MAX_EVENT_BYTES / 4, MAX_EVENT_BYTES / 6, 4096] {
                cut_body_text(&mut body, total);
                assert_eq!(body.len(), 1, "{name}");
                assert!(has_truncated_diff(&body), "{name}");
                let (shown_removed, shown_added) = drawn(&body, 0);
                assert_eq!(shown_removed, removed[..shown_removed.len()], "{name}");
                assert_eq!(shown_added, added[..shown_added.len()], "{name}");
                assert_eq!(shown_removed.is_empty(), removed.is_empty(), "{name}");
                assert_eq!(shown_added.is_empty(), added.is_empty(), "{name}");
                let kept = text_bytes(&body[0]);
                assert!(kept <= total, "{name}: {kept}");
                assert!(kept >= total - 64, "{name}: {kept} of {total}");
            }
        }
    }

    /// A new file has no old side. Use a fixed path so comparing two
    /// fitted bodies also compares every byte of their excerpts.
    fn edit(old_text: Option<String>, new_text: String) -> ToolBody {
        ToolBody::Diff {
            path: "/a.js".into(),
            old_text,
            new_text,
            truncated: false,
        }
    }

    /// The line next to an insertion can dwarf the change. It stays
    /// identical on both sides and clamping it alone loses no change.
    /// Only a first changed line may be cut inside (R-BGGMT).
    #[test]
    fn an_enormous_line_is_cut_without_moving_the_change() {
        let huge = "x".repeat(100 * 1024) + "\n";
        let most_of_the_room = "y".repeat(30 * 1024) + "\n";
        for inserted in ["new\n", &most_of_the_room] {
            for new in [format!("{huge}{inserted}"), format!("{inserted}{huge}")] {
                let (body, totals, omitted) = fit_body(vec![edit(Some(huge.clone()), new)]);
                assert_eq!((totals, omitted), (None, 0));
                assert!(!has_truncated_diff(&body));
                assert_eq!(drawn(&body, 0), (vec![], vec![inserted]));
            }
        }
        let (body, _, _) = fit_body(vec![edit(Some("a\n".into()), format!("{huge}a\n"))]);
        let (removed, added) = drawn(&body, 0);
        assert!(removed.is_empty());
        assert_eq!(added.len(), 1);
        assert!(added[0].ends_with(" bytes cut]\n"), "{:.80}", added[0]);
        assert!(has_truncated_diff(&body));

        let (body, totals, _) = fit_body(vec![edit(None, format!("short\n{huge}"))]);
        assert_eq!(drawn(&body, 0).1, ["short\n"]);
        assert!(has_truncated_diff(&body));
        assert_eq!(
            totals,
            Some(ToolDiffTotals {
                added: 2,
                removed: 0
            })
        );
    }

    /// Matching prefixes used to hide an edit to a long line. A viewer
    /// must get the first different character (even a line ending) at the
    /// same offset on both sides, including when only one side is too long.
    #[test]
    fn long_replacements_start_together_near_the_first_difference() {
        // Long paths can leave just 42 bytes a side in the final cut.
        // Both markers and the change fit, but ten bytes of leading
        // context would make the two excerpts look identical.
        for tail in [68, 99, 200] {
            let line = |letter| format!("{}{letter}{}", "x".repeat(100), "y".repeat(tail));
            let mut old = Some(line('A'));
            let mut new = line('B');
            assert!(cut_diff(&mut old, &mut new, 84));
            let old = old.unwrap();
            assert!(old.len() <= 42 && new.len() <= 42);
            assert!(old.contains('A') && new.contains('B'), "{old} / {new}");
            assert_eq!(old.find('A'), new.find('B'));
        }
        let shared = "水".repeat(20_000);
        let tail = "z".repeat(30_000);
        let just_fits = "x".repeat(MAX_EVENT_BYTES / 8 - 2);
        for (prefix, a, b, suffix) in [
            (&shared, "é", "è", tail.as_str()),
            (&shared, "\r\n", "\n", ""),
            (&shared, "", "\n", ""),
            (&just_fits, "A", "B", ""),
        ] {
            let old = format!("{prefix}{a}{suffix}");
            let new = if a == "A" {
                format!("{prefix}{b}{tail}")
            } else {
                format!("{prefix}{b}{suffix}")
            };
            let (body, totals, _) = fit_body(vec![edit(Some(old), new)]);
            assert_eq!(
                totals,
                Some(ToolDiffTotals {
                    added: 1,
                    removed: 1
                })
            );
            let (removed, added) = drawn(&body, 0);
            let ([left], [right]) = (removed.as_slice(), added.as_slice()) else {
                panic!("one replacement")
            };
            let (lead, before) = left.split_once(" bytes cut] … ").expect("old start");
            let (other, after) = right.split_once(" bytes cut] … ").expect("new start");
            assert_eq!(lead, other);
            let start: usize = lead
                .strip_prefix('[')
                .expect("marker")
                .parse()
                .expect("byte count");
            assert!(before.starts_with(&format!("{}{a}", &prefix[start..])));
            assert!(after.starts_with(&format!("{}{b}", &prefix[start..])));
            if !suffix.is_empty() {
                assert!(before.ends_with(" bytes cut]") && after.ends_with(" bytes cut]"));
            }
        }
    }

    /// A short part and an unshown identical line must leave their spare
    /// room to the long edit even when they come last. A whole call has
    /// no reason to shorten that identical line at all.
    #[test]
    fn unused_room_goes_to_long_parts_in_any_order() {
        let insertion = |n| {
            let shared = "x".repeat(n) + "\n";
            edit(Some(shared.clone()), shared + "added\n")
        };
        let whole = insertion(1000);
        assert_eq!(fit_body(vec![whole.clone()]).0, [whole]);
        let mut parts = vec![
            insertion(100_000),
            ToolBody::Text {
                text: "tiny".into(),
            },
            edit(None, "long\n".repeat(20_000)),
        ];
        let (body, totals, omitted) = fit_body(parts.clone());
        assert_eq!(
            totals,
            Some(ToolDiffTotals {
                added: 20_001,
                removed: 0
            })
        );
        assert_eq!(omitted, 0);
        assert!(text_bytes(&body[2]) > 31 * 1024);
        assert_eq!(drawn(&body, 0).1, ["added\n"]);
        assert!(matches!(
            body[0],
            ToolBody::Diff {
                truncated: false,
                ..
            }
        ));
        parts.reverse();
        let (mut reversed, counts, _) = fit_body(parts);
        reversed.reverse();
        assert_eq!(body, reversed);
        assert_eq!(totals, counts);

        // The first lines look alike after layout. diff_as_drawn keeps
        // both copies of the repeated line, but only one is an addition.
        let repeated = "x".repeat(10_000) + "\n";
        let replacement = edit(
            Some(format!("x\r\n{repeated}")),
            format!("x\n{repeated}{repeated}"),
        );
        let (body, _, _) = fit_body(vec![replacement, edit(None, "long\n".repeat(20_000))]);
        assert!(text_bytes(&body[1]) > 21 * 1024);
    }

    /// A good edit next to an unreadable one has no whole-call totals.
    /// Escaping can force a second cut after the driver fits the drawer.
    /// That cut must not promote the surviving edit's counts to totals.
    #[test]
    fn an_uncounted_diff_stays_uncounted_through_the_event_bound() {
        let readable = edit(None, "added\n".into());
        let output = ToolBody::Text {
            text: "\u{1}".repeat(MAX_EVENT_BYTES / 5),
        };
        let (body, diff_totals, omitted_parts) =
            fit_body_with_omitted(vec![readable.clone(), output], 1, true);
        assert_eq!((diff_totals, omitted_parts), (None, 1));
        let event = DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            id: "c1".into(),
            finished_at_ms: None,
            outcome: ToolOutcome::Completed,
            body: Some(body),
            diff_totals,
            omitted_parts,
        };
        assert!(encoded_len(&event) > MAX_EVENT_BYTES);
        let fitted = fit_event(event);
        let [
            event @ DirectAgentOutput::ToolCallFinished {
                body: Some(body),
                diff_totals,
                omitted_parts,
                ..
            },
        ] = fitted.as_slice()
        else {
            panic!("expected a single finish with its drawer")
        };
        assert!(encoded_len(event) <= MAX_EVENT_BYTES);
        event.validate().expect("valid on the stream");
        assert_eq!(body.first(), Some(&readable));
        assert!(*omitted_parts >= 1);
        assert_eq!(*diff_totals, None);
    }

    /// An edit that fits the driver's allowance can still be cut when
    /// paths or escaping push the event past its bound. Count before that
    /// cut, even when all 64 files need a mark (R-PS4ZX).
    #[test]
    fn a_cut_call_keeps_its_totals_through_the_event_bound() {
        let finish = |body| DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            id: "c1".into(),
            finished_at_ms: None,
            outcome: ToolOutcome::Completed,
            body: Some(body),
            diff_totals: None,
            omitted_parts: 0,
        };
        for escaped in [false, true] {
            let mut one = edit(
                None,
                if escaped {
                    "\u{1}".repeat(500)
                } else {
                    "x".into()
                },
            );
            if !escaped && let ToolBody::Diff { path, .. } = &mut one {
                *path = "p".repeat(DIRECT_AGENT_MAX_PATH_BYTES);
            }
            let (body, totals, omitted) = fit_body(vec![one; MAX_KEPT_LIST]);
            assert_eq!((totals, omitted), (None, 0));
            let event = finish(body);
            assert!(encoded_len(&event) > MAX_EVENT_BYTES);
            let fitted = fit_event(event);
            let [
                event @ DirectAgentOutput::ToolCallFinished {
                    body: Some(body),
                    diff_totals,
                    omitted_parts,
                    ..
                },
            ] = fitted.as_slice()
            else {
                panic!("a single finish")
            };
            assert!(encoded_len(event) <= MAX_EVENT_BYTES);
            event.validate().expect("valid on the stream");
            assert_eq!(
                *diff_totals,
                Some(ToolDiffTotals {
                    added: MAX_KEPT_LIST as u64,
                    removed: 0
                })
            );
            assert_eq!(*omitted_parts as usize, MAX_KEPT_LIST - body.len());
            if escaped {
                assert_eq!(body.len(), MAX_KEPT_LIST);
                assert!(body.iter().all(|part| matches!(
                    part,
                    ToolBody::Diff {
                        truncated: true,
                        ..
                    }
                )));
            } else {
                assert!(*omitted_parts > 0);
            }
            assert_eq!(fit_event(event.clone()), fitted);
        }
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
    /// holds, filling their byte budget; the most waiting question forms,
    /// filling theirs; a full prompt queue filling its budget; 64 modes, configuration options with 64 choices each,
    /// commands and plan entries, every label 1 KiB of control characters
    /// and every identifier at the identifier bound, full of quotes; and a
    /// full transcript, the snapshot encodes within the bound, keeping every
    /// pending request, every form, every queued prompt and the current
    /// mode. The same
    /// holds when all 64 modes carry the current mode's ID, as a state kept
    /// by a build that did not drop repeated modes can, and the snapshot
    /// then lists the current mode once.
    #[test]
    fn the_largest_session_state_still_fits_a_snapshot() {
        use crate::direct_agent::acp::{
            MAX_PENDING_PERMISSION_BYTES, MAX_PENDING_PERMISSIONS, MAX_QUEUED_PROMPT_BYTES,
            MAX_QUEUED_PROMPTS,
        };
        use farhelm_proto::direct_agent::{
            ActiveTurn, CommandInfo, ConfigCategory, ConfigChoice, ConfigOption,
            DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES, DIRECT_AGENT_MAX_PENDING_QUESTIONS, ModeInfo,
            PermissionOption, PermissionOptionKind, PermissionRequest, PlanEntry, PlanStatus,
            QuestionRequest, QueuedPrompt, question_bytes,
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

        // The offer occupies its own budget even when the old mode and
        // config lists are full. No prefix of it can authorize a choice.
        use farhelm_proto::direct_agent::permissions::*;
        let mut offer = PermissionOffer {
            binding: Some(PermissionBinding {
                viewer: [255; 16],
                run: [255; 16],
                conversation: u64::MAX,
                revision: u64::MAX,
            }),
            scope: PermissionScope::Immediately,
            choices: (0..MAX_PERMISSION_CHOICES)
                .map(|i| PermissionChoice {
                    id: format!("mode-{i}"),
                    name: "mode".into(),
                    explanation: None,
                    risk: PermissionRisk::Unknown,
                })
                .collect(),
            current: Some("mode-0".into()),
            pending: None,
            summary: PermissionSummary::default(),

            restore_on_clear: None,
            clear_unavailable: None,
            unavailable: None,
        };
        let remaining = MAX_PERMISSION_OFFER_BYTES - serde_json::to_vec(&offer).unwrap().len();
        offer.choices[0].explanation = Some("\u{1}".repeat(remaining / 6));
        offer.validate().unwrap();
        assert!(serde_json::to_vec(&offer).unwrap().len() >= MAX_PERMISSION_OFFER_BYTES - 8);
        let config_options: Vec<ConfigOption> = (0..MAX_KEPT_LIST)
            .map(|option| {
                let choices: Vec<ConfigChoice> = (0..MAX_KEPT_LIST)
                    .map(|choice| ConfigChoice {
                        id: id(format!("c{option}.{choice}")),
                        name: label(),
                    })
                    .collect();
                ConfigOption {
                    pending: None,
                    id: id(format!("o{option}")),
                    name: label(),
                    category: ConfigCategory::Other,
                    current: choices[0].id.clone(),
                    choices,
                }
            })
            .collect();
        let commands: Vec<CommandInfo> = list(&|index| id(format!("k{index}")))
            .into_iter()
            .map(|name| CommandInfo {
                name,
                description: Some(label()),
            })
            .collect();
        let plan: Vec<PlanEntry> = (0..MAX_KEPT_LIST)
            .map(|_| PlanEntry {
                content: label(),
                status: PlanStatus::Pending,
            })
            .collect();

        // As many control-character options per request as keeps all of
        // them within their byte budget together.
        let request = |index: usize, options: usize| PermissionRequest {
            child: false,
            requested_at_ms: Some(u64::MAX),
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

        // Every form as large as an equal share of the budget lets it be.
        let share = DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES / DIRECT_AGENT_MAX_PENDING_QUESTIONS;
        let pending_questions: Vec<QuestionRequest> = (0..DIRECT_AGENT_MAX_PENDING_QUESTIONS)
            .map(|index| padded_question(&format!("q{index}"), share))
            .collect();
        assert_eq!(
            pending_questions.iter().map(question_bytes).sum::<usize>(),
            DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES,
            "premise: the forms fill their budget"
        );

        // Give each slot a derived ID. These IDs take space on the
        // stream even though a legacy queue pays nothing for them.
        let prompt_text = "\u{1}".repeat(MAX_QUEUED_PROMPT_BYTES / MAX_QUEUED_PROMPTS / 6 - 8);
        let queued_prompts: Vec<QueuedPrompt> = (0..MAX_QUEUED_PROMPTS)
            .map(|index| QueuedPrompt {
                wait: None,
                checkpoint_bytes: farhelm_proto::direct_agent::queued_prompt_bytes(
                    &prompt_text,
                    &[],
                    &[],
                    None,
                ),
                synthetic: false,
                text: prompt_text.clone(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: format!("legacy-{index}"),
            })
            .collect();
        let queued_bytes: usize = queued_prompts.iter().map(|p| p.checkpoint_bytes).sum();
        assert!(
            (MAX_QUEUED_PROMPT_BYTES * 3 / 4..=MAX_QUEUED_PROMPT_BYTES).contains(&queued_bytes),
            "premise: the queue nearly fills its budget ({queued_bytes})"
        );

        let mut transcript = Transcript::default();
        for index in 0..400 {
            transcript.push(DirectAgentOutput::Notice {
                kind: NoticeKind::Info,
                text: format!("{index} {}", "\u{1}".repeat(8 * 1024)),
            });
        }

        // Shedding the modes other than the current one frees nothing when
        // every entry is the current mode, so this list is fitted only by
        // keeping that mode once.
        let repeated: Vec<ModeInfo> = (0..MAX_KEPT_LIST)
            .map(|_| ModeInfo {
                id: current_mode.clone(),
                name: label(),
                description: Some(label()),
            })
            .collect();
        for (modes, kind) in [(modes, "distinct"), (repeated, "repeated")] {
            let state = DirectAgentSnapshot {
                conversation: u64::MAX,
                unexpected_reset: false,
                phase: DirectAgentPhase::Ready,
                run: farhelm_proto::FailedRun::Id([0xff; 16]),
                meta: SessionMeta {
                    permissions: Some(Box::new(offer.clone())),
                    modes,
                    current_mode: Some(current_mode.clone()),
                    config_options: config_options.clone(),
                    commands: commands.clone(),
                    mid_turn_behavior: farhelm_proto::direct_agent::MidTurnBehavior::Split,
                    audio_supported: true,
                    compact_supported: true,
                    compact: Some(farhelm_proto::direct_agent::CompactOperation {
                        request_id: "\\".repeat(64),
                        status: farhelm_proto::direct_agent::CompactStatus::Succeeded,
                    }),
                    context: Some(ContextUsage::largest()),
                    // A new pick can coexist with an older unverified attempt. Include both in the size bound.
                    selection_phase: Some(farhelm_proto::direct_agent::SelectionPhase::NextStart),
                    unverified: Some(farhelm_proto::direct_agent::UnverifiedSelection {
                        model: id("model".into()),
                        effort: Some(id("effort".into())),
                    }),
                },
                plan: plan.clone(),
                turn: Some(ActiveTurn {
                    uncertain: false,
                    turn: u64::MAX,
                    started_at_ms: u64::MAX,
                }),
                pending_permissions: pending_permissions.clone(),
                pending_questions: pending_questions.clone(),
                subagents: Default::default(),
                unread_prompts: Vec::new(),
                queued_prompts: queued_prompts.clone(),
                transcript: Vec::new(),
                earlier_omitted: false,
                pending: None,
            };

            let snapshot = snapshot(state, &transcript);
            let bytes = snapshot
                .encode()
                .unwrap_or_else(|_| panic!("{kind} modes: the snapshot encodes within the bound"));
            assert!(
                bytes.len() <= DIRECT_AGENT_MAX_OUTPUT_MESSAGE,
                "{kind} modes"
            );
            let DirectAgentOutput::Snapshot(state) = snapshot else {
                panic!("a snapshot")
            };
            assert_eq!(
                state.pending_permissions, pending_permissions,
                "{kind} modes"
            );
            assert_eq!(state.pending_questions, pending_questions, "{kind} modes");
            assert_eq!(
                state.meta.permissions.as_deref(),
                Some(&offer),
                "{kind} modes"
            );
            assert_eq!(state.meta.context, None, "{kind} modes");
            assert!(state.meta.compact_supported && state.meta.compact.is_some());
            assert_eq!(state.queued_prompts, queued_prompts, "{kind} modes");
            assert_eq!(
                state.meta.current_mode.as_ref(),
                Some(&current_mode),
                "{kind} modes"
            );
            assert_eq!(
                state
                    .meta
                    .modes
                    .iter()
                    .filter(|mode| mode.id == current_mode)
                    .count(),
                1,
                "{kind} modes: the current mode is kept, once"
            );
            assert!(
                !state.transcript.is_empty(),
                "{kind} modes: room is left for transcript"
            );
        }
    }

    /// A form with as many fields as one may have, padded so that it takes
    /// exactly `bytes` of the waiting forms' budget.
    fn padded_question(
        request_id: &str,
        bytes: usize,
    ) -> farhelm_proto::direct_agent::QuestionRequest {
        use farhelm_proto::direct_agent::{
            DIRECT_AGENT_MAX_QUESTION_FIELDS, QuestionField, QuestionFieldKind, question_bytes,
        };
        let mut request = farhelm_proto::direct_agent::QuestionRequest {
            blocking: true,
            submit_only: false,
            consequential: false,
            request_id: request_id.to_string(),
            message: "?".to_string(),
            title: None,
            description: None,
            fields: (0..DIRECT_AGENT_MAX_QUESTION_FIELDS)
                .map(|index| QuestionField {
                    id: format!("f{index}"),
                    title: "?".to_string(),
                    description: None,
                    required: false,
                    kind: QuestionFieldKind::Text {
                        min_length: None,
                        max_length: None,
                        format: None,
                        default: None,
                    },
                })
                .collect(),
            tool_call: None,
            requested_at_ms: None,
        };
        let short = bytes
            .checked_sub(question_bytes(&request))
            .expect("the fields alone fit");
        request.message.push_str(&"x".repeat(short));
        assert_eq!(question_bytes(&request), bytes);
        request
    }

    /// Why: an answered form stays in the history as one event with the
    /// whole form and every answer (R-PS4ZX), and unlike a tool call it is
    /// never cut, since half an answer would misreport what the user said.
    /// Its two sources have separate bounds, so nothing but this shows that
    /// together they stay under the bound of one event.
    ///
    /// Specified: a form that fills the waiting forms' whole budget by
    /// itself, with as many fields as one may have, each answered by a
    /// response at the stream's response bound, resolves to an event within
    /// [`MAX_EVENT_BYTES`]. The cut every event goes through leaves it as it
    /// is, and so does the transcript.
    #[test]
    fn the_largest_answered_question_is_kept_whole() {
        use farhelm_proto::direct_agent::{
            AnsweredField, DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES,
            DIRECT_AGENT_MAX_QUESTION_RESPONSE, DirectAgentInput, QuestionAction, QuestionAnswer,
            QuestionOutcome, QuestionValue,
        };
        let form = padded_question("q0", DIRECT_AGENT_MAX_PENDING_QUESTION_BYTES);
        let mut content: Vec<QuestionAnswer> = form
            .fields
            .iter()
            .map(|field| QuestionAnswer {
                field: field.id.clone(),
                value: QuestionValue::Text {
                    text: "x".to_string(),
                },
            })
            .collect();
        let respond = |content: &[QuestionAnswer]| DirectAgentInput::RespondQuestion {
            request_id: "q0".to_string(),
            submission_id: "s".to_string(),
            action: QuestionAction::Submit,
            content: content.to_vec(),
        };
        let short =
            DIRECT_AGENT_MAX_QUESTION_RESPONSE - respond(&content).encode().expect("encodes").len();
        content[0].value = QuestionValue::Text {
            text: "x".repeat(1 + short),
        };
        assert_eq!(
            respond(&content).encode().expect("at the bound").len(),
            DIRECT_AGENT_MAX_QUESTION_RESPONSE,
            "premise"
        );
        let event = DirectAgentOutput::QuestionResolved {
            request_id: form.request_id,
            message: form.message,
            outcome: QuestionOutcome::Answered {
                title: form.title,
                description: form.description,
                fields: form
                    .fields
                    .into_iter()
                    .zip(content)
                    .map(|(field, answer)| AnsweredField {
                        field,
                        value: Some(answer.value),
                    })
                    .collect(),
            },
            tool_call: Some("\"".repeat(DIRECT_AGENT_MAX_ID_BYTES)),
            resolved_at_ms: Some(u64::MAX),
        };
        event.encode().expect("the stream carries it");
        assert!(
            encoded_len(&event) <= MAX_EVENT_BYTES,
            "{} bytes",
            encoded_len(&event)
        );
        let mut transcript = Transcript::default();
        transcript.push(event.clone());
        assert_eq!(
            transcript.events().cloned().collect::<Vec<_>>(),
            std::slice::from_ref(&event)
        );
        assert_eq!(fit_event(event.clone()), [event]);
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
