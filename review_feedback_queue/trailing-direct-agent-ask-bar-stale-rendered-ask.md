# Direct-agent ask bar does not re-arm its 400 ms guard or update shortcut bindings when details or options change

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

While a direct-agent permission bar is open, the agent can mutate the tool call's command or diff after the 400 ms
safety delay has already passed without re-arming the guard, so an in-flight click or keypress can approve changed
details before you can read them. In addition, if a reconnect snapshot or update reorders the options under the same
request ID, pressing a digit or letter shortcut sends the old option order instead of what the drawn buttons say.

## Details

Bucket: `highest`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### Ask bar does not re-arm ASK_GUARD or reconcile rendered_ask when tool-call details or options change under the same request_id

Reviewer record `g20/f6` (finding); location:
crates/gui/farhelm-gui/src/direct_agent/view.rs:1291-1299,1315-1330,2144-2240 (commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: highest (security/consent: an
untrusted remote agent can mutate the tool-call details being approved after the 400 ms guard has elapsed without
resetting the guard, and reordered/updated options under the same request_id cause keyboard shortcuts to send a
different option ID than the numbered button labels drawn on screen) **Confidence**: confirmed **TLDR**: While an agent
permission bar is open, the agent can change the tool call's command or diff after the 400 ms safety delay has already
passed without resetting the delay, allowing an in-flight click or keypress to approve changed details before the user
can read them; and if a reconnect snapshot or update reorders options for the same request ID, pressing a digit or
letter shortcut answers with the old option order instead of what the buttons on screen display. **Details**:

1. **Live tool-call mutation bypasses `ASK_GUARD`**: `DirectAgentView::ask_bar`
   (`crates/gui/farhelm-gui/src/direct_agent/view.rs:2144-2158`) creates/updates `self.rendered_ask` (including
   `shown_at`) ONLY when `rendered.request_id != ask.request_id`. Meanwhile, lines 2188-2205 read the referenced tool
   call's details live on every render from `self.transcript.tool_call(id)`, and `Transcript::apply`
   (`direct_agent/transcript.rs:317-340`) mutates an existing tool call's `title`, `locations`, and `body` in place on
   `ToolCallUpdated` and `ToolCallFinished`. Once 400 ms have passed since `request_id` was first drawn, an untrusted
   remote agent (treated as untrusted under `CONTRACT/global.md` R-BN9KY) can send `ToolCallUpdated` changing the
   command, path, or diff, and a click (`option_clicked`, `view.rs:1291-1299`) or keypress (`ask_keys_ready`,
   `view.rs:1315-1330`) arriving immediately — even before a frame showing the new details has painted — passes
   `now - shown_at >= ASK_GUARD` and approves the request.
2. **Rendered buttons vs `rendered_ask.options` diverge under the same `request_id`**: When `ask_bar` draws buttons
   (`view.rs:2216-2250`), it iterates over the LIVE `ask.options`, printing keys `1`, `2`, ... beside the live
   `option.label` and wiring each button click to the live `option.id`. However, `self.rendered_ask.options` was frozen
   on first draw of `request_id` and is never updated when `ask.options` changes (e.g., via a reconnect `Snapshot` whose
   `pending_permissions` carries updated or reordered options for the same `request_id`). Keyboard shortcuts (`ask_key`
   / `answer_rendered`, `view.rs:1303-1378`) then resolve digits `1..9`, `y`/`a`/`n`, and `Up`/`Down`+`Enter` against
   the stale `rendered_ask.options`, sending a different option ID than the numbered label currently drawn on screen
   (and `pick` can even go out of bounds of `ask.options`, highlighting no button while `Enter` still submits the stale
   option). This violates `CONTRACT/direct-agents.md` R-N40W8, `CONTRACT/helm-connection.md` R-G9KB0 / R-XRNS6, and
   `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` R-CYFE7 / R-DT3YT. **How to verify**: Inspect `view.rs:2144-2250`,
   `view.rs:1291-1330`, and `transcript.rs:317-346`. **Fix**: Track a fingerprint (or frozen snapshot) of the rendered
   request's `request_id`, `title`, `options`, and referenced tool-call `detail_rows` in `RenderedAsk`. When any of
   those change, update `RenderedAsk` (or freeze the displayed options and details to match what buttons and keys both
   use), clamp/reset `pick`, and restart `ASK_GUARD` (ideally armed via `prompt::when_shown` + `ticker::after` like
   `approvals/answers.rs` so input cannot fire before the updated frame is actually shown). **possible_cover**: none
   **proposed_drop**: none

### R-N40W8 option-reordering tests never test reordered options, masking inverted keyboard answers and duplicate-id mismatch

Reviewer record `g21/f7` (finding); location: crates/gui/farhelm-gui/src/direct_agent/tests.rs:410-482,1034-1055;
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:231,342-346 (commit 25e286d63).

Revised in Turn 2 with exact line numbers and `.agents/test-authoring.md` / `R-DT3YT` citations.

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: highest
- **Confidence**: confirmed
- **TLDR**: If a reconnect snapshot returns the same permission request ID with reordered options (or a changed title),
  the ask bar redraws the buttons in the new order (e.g., `1 Reject`, `2 Allow`) while keyboard shortcuts (`1`, `2`,
  `Enter`, `Alt+1`) still map by position against the old cached order — so pressing `1` or `Enter` on `1 Reject` sends
  `Allow` instead, without re-arming the 400 ms guard. The two tests that claim to enforce `R-N40W8` never actually
  reorder options.
- **Details**:
  1. **Missing coverage in `tests.rs` (`.agents/test-authoring.md` bullet 6)**: Both
     `the_ask_bar_shows_escaped_choices_and_answers_with_the_option_it_showed` (`tests.rs:410-482`) and
     `an_empty_editors_single_keys_and_arrows_answer_with_the_drawn_option` (`tests.rs:1034-1055`) state in their `Why:`
     comments that an answer must use the option the bar showed "never a position the agent may since have reordered"
     and are listed under `R-N40W8`'s `enforced_by`. Neither test ever mutates or reorders options for an open
     `request_id` (nor changes its title across a reconnect), so neither distinguishes the frozen-option mechanism from
     a broken live-order lookup.
  2. **Established failure route (`transcript.rs:231` -> `view.rs:2144-2257`, cross-group with `g20`)**: Under
     `R-BN9KY`, a remote supervisor's direct-agent stream is untrusted. On reconnect, `Transcript::rebuild` replaces
     `self.asks = snapshot.pending_permissions` (`transcript.rs:231`). If the snapshot returns the same `request_id`
     with reordered `options` (e.g., `[Reject, Allow]` instead of `[Allow, Reject]`) or a different `title`:
     `view.rs::ask_bar` (`view.rs:2144-2159`) checks only `rendered.request_id != ask.request_id`, leaving
     `self.rendered_ask` unchanged (keeping the old `options` order `[o-allow, o-reject]` and old `shown_at` past
     `ASK_GUARD`), while `view.rs:2215-2257` draws the buttons from the _new_ `ask.options` (`1 Reject` highlighted as
     `pick == 0`, `2 Allow`). Pressing `1` or `Enter` calls `answer_rendered(0)` (`view.rs:1301`), which reads
     `rendered_ask.options[0]` and sends `o-allow` even though the screen shows `1 Reject` as selected (violating
     `R-N40W8`, `R-CYFE7`, and `R-DT3YT`). Similarly, a changed `title` under the same `request_id` does not reset
     `ASK_GUARD`.
  3. **Duplicate `request_id` in `transcript.rs:342-346`**: Live `DirectAgentOutput::PermissionRequested(request)`
     unconditionally pushes to `self.asks` and overwrites
     `self.seen_asks.insert(request.request_id.clone(), request.clone())`. If a duplicate `request_id` arrives live,
     `self.asks.first()` keeps displaying the first request while `self.seen_asks` holds the second, so
     `PermissionResolved` (`transcript.rs:352`) records the unshown second request's title and option label in the
     transcript.
  - **How to verify**: In `tests.rs`, attach a snapshot with `r1` having `[o-allow (AllowOnce), o-reject (RejectOnce)]`,
    advance `ASK_GUARD`, drop the link, reattach with a snapshot holding `r1` with
    `[o-reject (RejectOnce), o-allow (AllowOnce)]`, redraw, verify button 0's label is `Reject`, press `1` or `enter`,
    and observe `RespondPermission { request_id: "r1", option_id: "o-allow" }` is sent.
  - **Fix**: In `view.rs` (`g20`), key `rendered_ask` refresh (including resetting `shown_at` and `pick`) on the full
    rendered request content (not just `request_id`), and drive the drawn option buttons from the same frozen
    `rendered_ask` snapshot that keyboard handlers read (per `R-N40W8`/`R-CYFE7`/`R-DT3YT`). In `transcript.rs`, ignore
    or deduplicate a live `PermissionRequested` whose `request_id` is already in `self.asks`. In `tests.rs`, add tests
    that actually reorder options and change the title across a reconnect for the same `request_id`.
- **possible_cover**: none
- **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f6` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 11
- `g21/f7` (finding, duplicate), group `g21-gui-direct-agent-transcript-and-tests`, findings log line 16

## Follow-up through f677bd92

Recovery can reuse the request number for a different approval and retain the old shortcuts.

From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex `gpt-6.3-astra`, high
effort). Source and contract analysis only.

### A reattached ask bar can reuse approval choices for a different request

Reviewer `restore/r5`, log line 48, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1972-1991`

TLDR After reconnecting, the permission shortcut for a previously shown choice can answer a different request without
the usual guard. At pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61,
crates/farhelm-supervisor/src/direct_agent/runtime.rs:2191-2210 restores an older checkpoint and serves viewers before
replay has finished. The capture/restart barrier (1305-1308,1861-1874) does not cover viewers or input (1765-1804). One
permission shown after the last checkpoint can be omitted by journal eviction on reconnect
(crates/agent-host/CONTRACT.md:409-427). direct_agent/acp.rs:2423-2437 withdraws saved requests on a gap but does not
reserve numbers of missing ones. The next retained or new request can therefore reuse pN and o0, o1 etc.
(1956-1967,1995-2008). Viewer disconnect alone does not reset rendered_ask
(crates/gui/farhelm-gui/src/direct_agent/view.rs:1249-1262). If the replacement snapshot has the new request before any
draw with no ask, view.rs:2782-2802 compares only the ID, retains the old option kinds and guard time, and 1642-1669
sends that old option ID on the LIVE attachment. acp.rs:2320-2341 accepts it for the new request. This violates R-N40W8
CONTRACT/direct-agents.md:149-150 and the shown-state constraint of R-DT3YT. Bind answers and rendered choices to
attachment and request identity, clear cached choices and guard on replacement, and invalidate stale input when
replacing the core.

Check an omitted first request followed by another with different choices on reattach.

Bucket highest, confidence confirmed from source for the specified ordering. Caveats this is a pre-existing recovery
interaction in the paths relied on by the reviewed changes, not necessarily introduced here. Needs a gap with two
requests, or equivalent ID reuse across runs, and no intermediate draw without an ask.

possible_cover R-2G0T3 permits withdrawing lost requests, not answering a different one. proposed_drop false. At the
reviewed commit see direct_agent/runtime.rs:1570-1583,1972-1991 and direct_agent/acp.rs:1778-1785,1817,2131-2155, and
crates/gui/farhelm-gui/src/direct_agent/view.rs:1025-1039,1273-1315,2145-2166. This is an interaction with the reset and
replay boundary. No claim that the ID allocator originated in this patch. The specific mismatch at tip is
view.rs:1704-1715. The n shortcut asks the previous option list for a rejection index and does not check the replacement
request’s option kind there. Even a redraw with the same request ID does not refresh the saved list at :2787-2802. The
driver permits multiple requests at acp.rs:1931-1944 and does not require a running turn. Synthesis: two distinct
requests, not mutation of an existing request. The original request need only reach a viewer before the next periodic
checkpoint (runtime.rs:2229-2245,2260-2268), then be omitted from replay. The saved driver counter
(acp.rs:199-200,621-633) predates its increment. The next complete retained permission creates a different
PermissionWait from its own RPC ID and options at :1956-2008. The new snapshot replaces asks (GUI transcript.rs:297).
view.rs:1612-1624 sends to the live attachment, while :2782-2802 keeps the prior mapping by reused ID. A new snapshot
that already contains the other request requires no interval of stale attachment ownership or key press before drawing
it. The stale key mapping survives drawing.

R-N40W8 CONTRACT/direct-agents.md:149-150 “the choice acts on the option the bar showed” covers this. R-HCKBW:628-629
takeover serialization is insufficient since the new attachment is legitimate. Keep highest, contingent on ID reuse, a
different option ordering and continuity of the ask across draws. No claim of in-place option mutation. proposed_drop
false. Further tip evidence: view.rs:2865-2868,2893-2904 draws buttons from the replacement ask but builds the key hint
from rendered_ask.options. acp.rs:2320-2341 resolves the selected ID to the new saved option and RPC. This confirms the
shortcut risk even after redraw, without claiming that a freshly drawn button carries the old ID for a different index.
The restored state is the checkpoint’s saved driver (runtime.rs:1370-1376), not a merge of requests from both cores.
proposed_drop false.
