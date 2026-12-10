# Direct-agent transcript and view have five lifetime, memory-growth, diff, rebuild, and reused-drawer bugs

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

Five bugs in direct-agent transcript handling: retiring a view leaves an in-flight paste task and 1-second clock timer
running; `seen_asks` and thoughts grow without bound over a long-lived attachment; diff rendering normalizes tabs, CRLF,
and trailing newlines before comparing, hiding whitespace/line-ending edits; `Transcript::rebuild` lets replayed events
overwrite snapshot plan and metadata; and clicking an open drawer whose tool-call ID was reused toggles the wrong
drawer.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### DirectAgentView::retire leaves in-flight paste task and 1-second clock timer running

Reviewer record `g20/f12` (finding); location: crates/gui/farhelm-gui/src/direct_agent/view.rs:1115-1130 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: When a UI session resets or retires while a direct-agent view is pasting via file upload or has a running
turn, the retired view does not cancel its in-flight clipboard read task or drop its 1-second elapsed-time clock handle.
**Details**: In `DirectAgentView::retire` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:1115-1130`), the method
clears `opener`, `handle`, `pump`, `restart`, and `forget_faults`, but omits `self.paste = None`, `self.clock = None`,
and `self.spinner = None`. Compare `AttachedTerminal::retire` (which explicitly cancels `self.paste = None` — noted in
`attached.rs:744`: "Dropping the task drops the paste still reading the clipboard, and the earlier ones it waits on, as
retiring the terminal does"). If an async clipboard read completes after `retire()` while the view entity is still
referenced, `paste_via_file_upload`'s task (`view.rs:1579-1595`) runs `view.offer(...)`, which sees `is_live() == false`
and posts an attachment refusal on the retired view; and `self.clock` keeps waking the 1-second ticker loop until the
view is dropped or re-rendered. **How to verify**: Inspect `view.rs:1115-1130` vs `view.rs:662` (`set_inert` clears
`self.paste = None`) and `view.rs:2670-2672` (`self.clock`). **Fix**: Clear
`self.paste = None; self.clock = None; self.spinner = None;` in `DirectAgentView::retire`. **possible_cover**: none
**proposed_drop**: none

### Transcript::seen_asks (and thoughts) grow without bound over a long-lived attachment

Reviewer record `g21/f1` (finding); location: crates/gui/farhelm-gui/src/direct_agent/transcript.rs:171,352 (commit
25e286d63).

Revised in Turn 2 with exact line numbers.

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: In a long-lived direct-agent session that stays attached, memory in the desktop app's transcript model grows
  unboundedly with every permission request the session handles, even though the transcript is supposed to stay bounded.
- **Details**: `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:171` stores every `PermissionRequest` ever seen in
  the current attachment in `seen_asks: HashMap<String, PermissionRequest>` (inserted at lines 211-214 and 342-345). On
  `DirectAgentOutput::PermissionResolved` (line 352), it calls `self.seen_asks.get(&request_id)` rather than removing
  the resolved entry, and `Transcript::trim` (lines 237-264) never prunes `seen_asks` either. Because each
  `PermissionRequest` carries its full title and `Vec<PermissionOption>` (up to `MAX_KEPT_LABEL` / `MAX_KEPT_LIST`),
  every resolved permission prompt over hours/days of ordinary operation remains retained until the stream reconnects
  and rebuilds from a snapshot. (Similarly, `thoughts: HashMap<Option<u64>, usize>` at line 166 accumulates one entry
  per turn without pruning when older turns' items are trimmed.) Violates `R-9AFFA` (bounded model during long live
  attachments) and `R-SDPP7`/`R-1A2AX` (no unbounded accumulation during ordinary operation with a correctly behaving
  supervisor). Fix: remove the entry from `seen_asks` on `PermissionResolved` (using
  `self.seen_asks.remove(&request_id)` — or look up and remove directly from `self.asks` since the supervisor resolves
  each request at most once), and either drop `thoughts` entries for turns older than the current turn or keep only
  `(Option<u64>, usize)` for the current turn since turns are monotonic.
- **possible_cover**: none
- **proposed_drop**: none

### Diff computation normalizes tabs, CRLF, and trailing newlines before comparing old_text and new_text, hiding whitespace/line-ending edits

Reviewer record `g21/f3` (finding); location: crates/gui/farhelm-gui/src/direct_agent/transcript.rs:805-853 (commit
25e286d63).

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: When an agent edits a file in ways that change tabs vs. spaces (e.g., in a Makefile), CRLF vs. LF line
  endings (e.g., a Unix shell script), or a trailing newline, the diff shown in tool drawers and the permission ask bar
  can hide those changed lines completely and report `+0 −0`.
- **Details**: `diff_counts` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:823-828`) and `body_lines` (lines
  837-853, also used by `detail_rows` at line 868 for the ask bar) pass both `old_text` and `new_text` through
  `layout_lines` (lines 1057-1062) _before_ calling `changed_region(&old, &new)` (lines 805-819). Because `layout_lines`
  strips a trailing `\n`, strips `\r` before `\n`, and expands `\t` to 8-column spaces, any edit that changes tabs to
  spaces (or vice versa), converts `\n` to `\r\n`, or adds/removes a trailing newline makes `old` and `new` compare
  equal, so `changed_region` returns empty slices and omits the changed lines from both the drawer and the ask bar
  (weakening `R-N40W8`'s untruncated diff display). Additionally, when `old_text` is `Some("")` (an existing empty
  file), `layout_lines("")` returns `vec![""]` (one empty line), so adding one line to an empty file renders a bogus
  `- ` removed line and reports `+1 −1` instead of `+1 −0`.
  - **How to verify**: Call `detail_rows` or `diff_counts` on
    `ToolBody::Diff { path: "Makefile", old_text: Some("\techo hi\n"), new_text: "        echo hi\n" }` -> returns
    `+0 −0` and zero diff lines. Same for `old_text: Some("#!/bin/sh\n")` vs `new_text: "#!/bin/sh\r\n"`. For
    `old_text: Some("")` vs `new_text: "a\n"`, `diff_counts` returns `(1, 1)`.
  - **Fix**: Compare raw split lines (preserving `\t`, `\r`, and trailing-newline presence, with empty text yielding 0
    lines) in `changed_region` first, and only apply display tab expansion (`expand_tabs`) / `layout_lines` when
    rendering the resulting changed lines (or distinguish tab/CR/EOF differences visibly).
- **possible_cover**: none
- **proposed_drop**: none

### Transcript::rebuild lets replayed transcript events overwrite snapshot.plan and snapshot.meta

Reviewer record `g21/f6` (finding); location: crates/gui/farhelm-gui/src/direct_agent/transcript.rs:199-232,341,383
(commit 25e286d63).

Revised in Turn 2 with exact line numbers.

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: After a Restart or snapshot rebuild where the carried transcript contains an earlier plan or mode update,
  the turn header and status line show the old plan progress and old mode instead of the current session state reported
  by the snapshot.
- **Details**: `Transcript::rebuild` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:199-232`) states in its
  comment (lines 215-216): "Replayed in order; the snapshot's own state (the turn, the plan, the pending asks, the held
  prompts) wins over whatever the replay left, since the replay may be cut at its front." However, lines 207-208
  initialize `plan: snapshot.plan` and `meta: snapshot.meta` _before_ the
  `for event in snapshot.transcript { self.add(event); }` loop (lines 222-224), and lines 226-231 only restore `held`,
  `turn`, and `asks` after the loop — not `plan` or `meta`. Inside `self.add`, `DirectAgentOutput::PlanUpdated`
  (line 341) overwrites `self.plan` and `DirectAgentOutput::SessionMetaUpdated` (line 383) overwrites `self.meta`. When
  a direct-agent session is restarted with a carried transcript (`direct_agents.rs:1653-1673`) containing Run #1's
  `PlanUpdated` or `SessionMetaUpdated` while Run #2's snapshot starts with an empty `plan: []` (or a newly configured
  mode in `snapshot.meta`), or when `snapshot()` updates/truncates `state.plan` / `state.meta`
  (`crates/farhelm-supervisor/src/direct_agent/transcript.rs:406-425`), the older transcript events overwrite the
  snapshot's authoritative `plan` and `meta`.
  - **How to verify**: Call `Transcript::apply` with a
    `DirectAgentSnapshot { plan: vec![], meta: new_meta, transcript: vec![PlanUpdated { entries: old_plan }, SessionMetaUpdated(old_meta)], .. }`
    and check `transcript.plan_progress()` and `transcript.meta()` — both return the old transcript values instead of
    the snapshot's values.
  - **Fix**: Assign `self.plan = snapshot.plan;` and `self.meta = snapshot.meta;` _after_ the
    `for event in snapshot.transcript` loop in `Transcript::rebuild` (moving them out of the struct literal before the
    loop).
- **possible_cover**: none
- **proposed_drop**: none

### Clicking an open drawer whose tool call ID was reused after a finished read opens the old drawer and leaves the clicked one open

Reviewer record `g21/f8` (finding); location: crates/gui/farhelm-gui/src/direct_agent/transcript.rs:554-576 (commit
25e286d63).

- **Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: If an agent reuses a tool call ID for a new running call after an earlier finished read with the same ID,
  clicking the open running call's header to fold it leaves it open and instead unfolds the earlier finished read.
- **Details**: `Transcript::toggle` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:554-576`) computes the
  target open state by calling `self.items.iter().find(|item| fold_key(item).as_ref() == Some(key))` (the _first_/oldest
  matching item) and negating `self.open(item)`. As its own comment on lines 562-563 notes, when an agent reuses a tool
  call ID and no manual fold exists yet, an earlier finished `Read` call is folded by default (`false`) while a later
  running call with the same ID is open by default (`true`). Clicking the later running call's header (`view.rs:2046`)
  calls `toggle(&FoldKey::Tool(id))`, which negates the earlier finished read's `false` to `true`, keeping the clicked
  drawer open while expanding the older one above it.
  - **How to verify**: Apply
    `[ToolCallStarted { id: "r1", kind: Read, .. }, ToolCallFinished { id: "r1", outcome: Completed, .. }, ToolCallStarted { id: "r1", kind: Read, .. }]`
    to `Transcript`, click the second drawer's head (which is open), and observe it remains open while the first opens.
  - **Fix**: Pass the clicked drawer's current open state (or desired target state `set_open(key, !was_open)`) from
    `view.rs:2022-2048` into `Transcript::toggle` (or `set_fold(&FoldKey, bool)`), rather than deriving the polarity
    from the first item in `self.items`.
- **possible_cover**: none
- **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f12` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 22
- `g21/f1` (finding, verified), group `g21-gui-direct-agent-transcript-and-tests`, findings log line 12
- `g21/f3` (finding, verified), group `g21-gui-direct-agent-transcript-and-tests`, findings log line 3
- `g21/f6` (finding, verified), group `g21-gui-direct-agent-transcript-and-tests`, findings log line 15
- `g21/f8` (finding, verified), group `g21-gui-direct-agent-transcript-and-tests`, findings log line 11
