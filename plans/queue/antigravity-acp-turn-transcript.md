# Make an Antigravity (ACP) turn easy to follow

## Goal

Make a direct-agent turn (starting with Antigravity (ACP), through the shared protocol-neutral direct-agent surface)
easy to scan when returning to a session, ordered **`(after antigravity-acp-interface-audit.md)`** so command-success
folding is grounded in the audit's documented-interface findings:

1. **One-line active operation in the sticky turn header (`R-P2FZ3`, `R-F20D9`, `R-0STE1`, `R-67S0N`, `R-TVR0D`):**
   - Pure layout projection in `crates/gui/farhelm-gui/src/direct_agent/view.rs` (`header_state`, ready/running branch
     only — preserve all startup/closing/failure precedence: `connecting…`, `ended`, `◐ starting…` even with an early
     launch turn, `✕ setup failed`, `✕ agent connection lost`, `● ready` + `Agent ready` cue).
   - Selection priority (protocol-neutral, strictly from harness-supplied events, zero Farhelm-generated summaries):
     1. Pending permission request (`self.transcript.ask().is_some()`) -> `waiting for your answer`.
     2. Latest unfinished known tool call across the current run (`run_start..`, covering commands carried over across a
        mid-turn prompt under `R-7SXR6`, deduplicated by stream ID so repeated starts for one call never double-count)
        -> reuse `transcript::tool_word(kind)` + first line of `call.title` (via `layout_lines(&call.title).first()`),
        escaped through `HostSentence` (`R-TVR0D`, `R-67S0N`, `R-N9C6S`), with `.min_w_0().truncate()` so `(+N more)`
        (when multiple distinct unfinished calls are known), elapsed clock, and `· plan n/m` never clip at the 320 px
        pane floor (`R-3WZ1J`). Describe an announced unfinished tool by its supplied action without asserting execution
        or parallelism beyond what ACP reports, and after an `OutputGap` leave uncertain prior tool activity unknown
        until new live evidence re-establishes it.
     3. Active reasoning -> `thinking` **only** when the newest activity in the open turn is `Item::Thought` (never
        revive stale `thinking` after a tool call, assistant reply text, or `OutputGap`).
     4. Fallback -> `working` for a known active turn with no more specific signal.
   - Keep `aria_label` free of per-second ticking counts while exposing meaningful status via
     `HostSentence::accessible_name()` (`R-R6TZG`, `R-TVR0D`).
2. **Group consecutive successful reads and searches (`R-P2FZ3`, `R-F20D9`, `R-W4Y0S`, `R-Q76YA`, `R-9AFFA`):**
   - Group runs of **2 or more adjacent successful (`ToolOutcome::Completed`) `ToolKind::Read` and `ToolKind::Search`
     calls** within one uninterrupted stretch inside a single turn into one compact collapsible `RowText::App` summary
     row (e.g., `▸ explored 5 items (3 reads, 2 searches)` — no inline host file/target hints in the collapsed header; a
     lone call stays an ordinary folded drawer).
   - Keep `ToolKind::Fetch` and `ToolKind::Think` as standalone folded drawers (do not pull them into exploration
     groups).
   - **Strict boundaries:** Failed (`ToolOutcome::Failed`), cancelled (`ToolOutcome::Cancelled`), unconfirmed, running
     (`outcome.is_none()`), and manually opened calls (`folds.get(&FoldKey::Tool(id)) == Some(&true)`) NEVER merge into
     a collapsed group and always break a run, as do any intervening `Prompt`, `Reply`, `Thought`, `Permission`,
     `Notice`, `Gap`, `TurnStarted`, `TurnFinished`, `Exited`, or `RESTART_SEPARATOR`.
   - Keep `Transcript.items` flat (`Item::Tool` unchanged) and compute exploration groups as a layout projection shared
     by `rows()`, `trim()`, `startup_positions()`, `toggle()`, and `update_tool_at()`.
   - Expanding a group reveals its individual host-escaped tool drawers with each call's own paths, output, clickable
     links (`R-99F5K`, `R-NFHM0`), and individual manual-fold choices preserved independently of group disclosure.
   - **Manual-fold persistence across trims and snapshot cuts (`R-P2FZ3`, `R-W4Y0S`):** Key group folds so appending
     calls keeps the key stable, local front-trims migrate the choice to surviving members, and supervisor catch-up
     snapshot cuts preserve a user's manual fold for any surviving members (matching surviving member stream IDs rather
     than dropping the fold when the leading call is cut). An automatic merge never hides a manually opened call or
     group or overrides a conflicting manual choice.
3. **Fold confirmed-successful commands by default; keep failures, cancellations, and unknown outcomes open; expand long
   details on demand (`R-K9N6P`, `R-Y8JWQ`, `R-F20D9`, `R-BGGMT`):**
   - **Audit-grounded command success:** Before writing code, read the landed `## Interface audit findings` in
     `efforts/direct-agent-experience.md` (which this plan runs after). Fold `ToolKind::Execute` calls by default
     **only** on positive, documented command-success evidence for the targeted Antigravity CLI version and ACP mode
     (never infer exit code from command text). Keep `Failed`, `Cancelled`, running, `Other`, and unconfirmed `Execute`
     calls open by default, including legacy checkpointed/replayed events without documented proof of command success:
     - Use the GUI alone **only** if the existing neutral event distinguishes documented exit 0 from every unconfirmed
       and legacy completion.
     - If the audit proves exit 0 at the driver (including via documented status semantics or a documented completion
       field) while the neutral event loses that distinction against legacy or unconfirmed completions, carry
       confirmation cleanly on `DirectAgentOutput::ToolCallFinished` in `crates/farhelm-proto/src/direct_agent.rs`
       (picking the cleanest wire representation first and bumping `PROTOCOL_VERSION` per `R-Y8JWQ`/`R-BHMV9`/`R-62WE3`
       if non-additive — no checkpoint format bump is needed only while confirmation lives solely on embedded
       `ToolCallFinished` events under `R-FTVTY`; frozen driver state would require a format bump under `R-AE47K`;
       preserve unconfirmed and legacy completions as open). Propagate confirmation through `acp.rs`, `fit_event`,
       snapshot/adoption, every affected finish constructor and test (including supervisor
       `crates/farhelm-supervisor/src/service/core/direct_agents.rs:901` Restart carry, where synthetic cancellations
       never carry success proof per `R-TK73X`), and GUI; update both summary and detail of `R-MG4R6` and
       `spec-lore/crates/farhelm-proto/HISTORY.md`; update `crates/farhelm-proto/src/direct_agent/tests.rs` (`R-BXCXR`);
       and fix the pre-existing `R-CGZ9J` citation warning at `crates/farhelm-proto/src/direct_agent.rs:198` by
       replacing the entire parenthetical `(the session's status while it waits: R-CGZ9J)` with
       `(viewer answer rules in R-N40W8)`.
     - Absent documented proof that exit 0 holds for the targeted Antigravity CLI version and ACP mode, leave ACP
       `Execute` commands open by default (keeping the protocol-neutral confirmed-success folding predicate ready and
       tested for harnesses that do supply documented proof, and reporting the ACP gap cleanly in the delivery report —
       never folding on an unverified assumption per `R-K9N6P`).
   - **Compact inline edits and uniform `… N more lines` expand/collapse toggle:** Preserve existing `Edit`/`Delete`/
     `Move` inline changed-line diff rendering (`diff_common_lines`, zero change to `diff_as_drawn` per `R-BGGMT`) and
     the 12-line default preview cap (`DRAWER_LINES = 12`). Upgrade the static `… N more lines` row into **one uniform
     clickable full-body expand/collapse toggle across all open drawers** (commands, edits, thoughts), revealing all
     retained lines (including multiline titles, paths, output, and changed lines) and collapsing back to 12 lines.
     Persist expansion state across updates and snapshot rebuilds (`R-W4Y0S`), treat the toggle row as clickable-only
     (not a Tab stop, `R-7Q1B1`), and provide hover help (`R-4J7VJ`).
4. **Preserve reader's place and copy accuracy (`R-Q76YA`, `R-9AFFA`, `R-Z6HX9`, `R-NZ6AQ`):**
   - Measure affected-run visual row deltas when calls finish, fold, expand, or group, updating `fold_rows` so
     `↓ N new lines` counts only real appended output (never inflating on folds, expansion, grouping, or hiding startup
     notices). Preserve `SinceDraw` hidden-notice tracking across ready-frame command folds, regrouping, and full-body
     expansion — keeping enough of the last layout to locate the scrolled-up reader's surviving row before invalidating
     any positions, and clearing `SinceDraw` only where existing `R-Q76YA` rules already allow (keeping existing
     ready-frame and first-ready snapshot exceptions no wider, so a newly folding command, regrouping, or full-body
     expansion in the ready frame preserves the reader's surviving row and count).
   - Update `trim()` (`R-9AFFA`) to count dropped visual rows against the grouped layout before vs. after trim into
     `trimmed_rows` (accounting for startup notices that stay and members that survive) and record the leaving positions
     in `SinceDraw` (`left(...)`) so trims — including alongside hidden startup notices — keep a scrolled-up reader's
     surviving row anchored.
   - Copying a folded exploration group or folded command copies its visible `HostSentence` + stat; copying an expanded
     group or capped/expanded drawer copies its currently drawn rows without the gutter; toggling a group or
     `… N more lines` drops selection like any fold (`R-Z6HX9`, `R-NZ6AQ`).
5. **Keep approvals (`ask_bar`) and draft (`composer`) visible together (`R-N40W8`, `R-K1HWE`, `R-P2EH0`, `R-A373P`,
   `R-W4PPP`, `R-7Q1B1`, `R-4XB1H`, `R-SAMRN`, `R-RKT1Z`):**
   - Strictly preserve `R-N40W8` and `R-K1HWE` (exact untruncated request, 400 ms guard, fresh-keypress rule, `Alt+1..9`
     with draft, option-identity checks). Keep slash-menu arrow/Enter picks unchanged (`R-51AQN`). Key each option
     button and its label by request presentation and option identity rather than position index (keeping ambiguous
     duplicates distinct and unanswerable per `R-SAMRN`), and use below-first hover-help placement on option buttons on
     hover and keyboard focus (`R-RKT1Z`, `R-E70HJ`, `R-4J7VJ`).
   - At minimum window size (`720×560`, `R-A373P`) and supported text sizes, shrink `ask_bar`'s scrollable details box
     down to a small minimum (e.g. 3 lines) first so typical wrapped option lists remain completely unclipped beside the
     draft editor (`composer`), chips, warnings, upload strip, and slash menu (`R-QHC43`).
   - When extreme option counts still overflow, bound the option-buttons container using `chip_list`'s existing
     `focus::scroll_region(scroll_from_controls(list, &scroll), &scroll)` pattern (storing the option box's
     `ScrollHandle` on `RenderedAsk` alongside `details` so a new request starts at the top, adding no extra
     `scroll_stop` so `R-7Q1B1`'s Shift+Tab order stays intact, and keeping the option box keyboard-scrollable through
     its buttons whenever it scrolls on a non-inert surface — including while an answer is in flight (`busy`), where
     buttons remain focusable for scrolling/paging without sending a second answer per `R-W4PPP`/`R-A06TZ`/`R-HHRNV`/
     `R-KNSJK`; `focus::scroll_region` reveals buttons on Tab/Shift+Tab focus moves per `R-4XB1H`), explicitly scroll
     the option box on `Up`/`Down` to reveal `RenderedAsk::pick` (since focus stays in the editor), and require the
     targeted option to be **wholly visible (not even partly clipped) and presented** in the option viewport on
     **every** answer path — direct hotkeys (`y`/`a`/`n`, `1`–`9`, `Alt+1`–`9`), editor `Enter` on `RenderedAsk::pick`,
     a focused option button's own `Enter`/`Space`, and pointer clicks. An otherwise valid answer key targeting a partly
     or wholly hidden option (including after mouse-wheel or PageDown scrolling, resize, reconnect, or before a
     requested reveal paints) consumes the key and scrolls that option wholly into view without answering (requiring a
     fresh press after presentation); a pointer click on a clipped option cannot approve it. Scrolling never changes the
     choice or restarts the 400 ms guard.
6. **Voice layout explicitly excluded:** Make zero changes to voice-dictation layout so this plan does not wait on
   `voice-dictated-prompts.md`.

**Explicitly out of scope:**

- Reply ages and live/frozen work durations (handled in `antigravity-acp-turn-timing.md`, which runs after this plan).
- Pinned subagent rows, hooks, or child conversation history.
- Voice-dictation layout changes.
- Editing user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`; an
  optional factual note in `website/docs-notes.d/` is allowed only for non-obvious gotchas).

**Acceptance criteria:**

- All behaviors above implemented cleanly across protocol-neutral direct-agent GUI (and `farhelm-proto`/supervisor only
  if the audit proves exit 0 at the driver while the neutral event loses that distinction against legacy or unconfirmed
  completions).
- All spec edits listed in `## Spec compliance` (`### Must change`) land in the PR whose code changes the rule, with
  `python3 -B scripts/spec-for check` clean.
- Unit and GPUI tests cover: active-operation precedence (including `Starting` with launch turn, `Ready`, carried-over
  `R-7SXR6` tools, repeated starts deduplicated by taking the latest item per stream ID before filtering unfinished
  calls so finishing a repeated start never resurrects an earlier start, `thinking` clearing after tool/reply/gap and
  after an in-place late tool finish), exploration grouping boundaries (failed, cancelled, running, manually opened,
  `Fetch`/`Think` excluded), front-trim (including cutting the head of a group alongside hidden startup notices) and
  snapshot-cut group fold preservation, `… N more lines` toggle + `fold_rows` + copy, command-success folding (confirmed
  vs unconfirmed/legacy/failed/cancelled, including a ready-frame command fold, regrouping, or expansion below a
  scrolled-up reader while notices hide above), and 720×560 `ask_bar` + `composer` co-visibility with details shrinking,
  extreme option overflow wholly-visible-only enforcement across **all** answer paths (direct hotkeys, editor `Enter`,
  focused button `Enter`/`Space`, and clicks on partly clipped buttons, including after wheel/PageDown scrolling,
  resize, reconnect, or before a requested reveal paints), keyboard scrolling while `busy`, reordered option identity
  (`R-SAMRN`), below-first option help (`R-RKT1Z`), and unchanged off-screen slash-menu picks (`R-51AQN`).
- GUI goldens updated via `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish` if rendered
  golden scenes intentionally change.
- Final PR removes the covered entry from `TODO.md` (keeping no stale assignment) and adds changelog fragment(s) under
  `releasing/changelog.d/`.
- Delivery report states what the plan learned and recommends how much of `efforts/direct-agent-experience.md` to take
  on next (or stopping).

## Decisions already made

- **Verbatim TODO entry:**
  > **Make an Antigravity (ACP) turn easy to follow.** Give the running operation one line, group routine exploration,
  > show edits and command results compactly and leave failures visible. Preserve the reader's place and manual folds.
  > Keep approvals and the draft visible together. Change the voice layout only after voice dictation lands. Effort:
  > `efforts/direct-agent-experience.md`.
- **Command-success folding & audit dependency (maintainer decision):** Order this plan
  `(after antigravity-acp-interface-audit.md)` and fold `Execute` commands by default only on positive documented proof
  of exit 0 (keeping unconfirmed and legacy completions open; if a distinct wire representation is needed, pick the
  cleanest design and bump `PROTOCOL_VERSION` if needed per `R-Y8JWQ`).
- **Exploration group membership (maintainer decision):** Group only consecutive successful `Read` and `Search` calls;
  keep `Fetch` and `Think` as individual folded drawers.
- **`… N more lines` toggle (maintainer decision):** Make `… N more lines` a clickable full-body expand/collapse toggle
  across all open drawers, preserving expansion across updates and reattaches.
- **Approval bar overflow & `R-N40W8` (maintainer decision):** Preserve `R-N40W8` strictly — shrink the scrollable
  details box down to a small minimum first on short windows, then scroll extreme option overflow with visible-only
  hotkeys (`Up`/`Down` reveals before `Enter`; direct hotkeys on off-screen options scroll into view without answering).
- **Group manual-fold survival on front-trim (maintainer decision):** Preserve manual group folds for surviving members
  across both local front-trims and supervisor catch-up snapshot cuts (no new accepted gap).
- **Voice layout exclusion (settled):** Excluded so this plan does not wait on `voice-dictated-prompts.md`.
- **Review gate (maintainer decision):** Single fresh-context reviewer on Opus 5.5 at high effort.
- **Execution mode (settled default):** No-workhorse mode.
- **Release note (maintainer decision):** `No release note needed.`

## Implementation outline and requirement sources

**Requirement sources:**

- **Maintainer request & settled decisions:** Verbatim TODO entry; `efforts/direct-agent-experience.md` (including the
  maintainer's decision to fold confirmed-successful commands by default and leave unconfirmed commands open); all
  maintainer decisions from the planning questions page recorded above.
- **Binding repository constraints:** `INTERNALS.md` (`R-K9N6P`, `R-Y8JWQ`, `R-48XTJ`, `R-F64VS`, `R-SMCM7`, `R-KT45S`),
  `CONTRACT/direct-agents.md` (`R-P2FZ3`, `R-N40W8`, `R-0STE1`, `R-TVR0D`, `R-Z6HX9`, `R-ATSYP`, `R-QHC43`, `R-RRTQ6`,
  `R-VVYHG`, `R-0HQSX`), `CONTRACT/harness-antigravity.md` (`R-7SXR6`, `R-CGZ9J`, `R-C30Z4`),
  `CONTRACT/desktop-chrome-and-ui.md` (`R-A373P`, `R-3WZ1J`, `R-4J7VJ`, `R-RKT1Z`, `R-E70HJ`),
  `CONTRACT/keyboard-focus.md` (`R-W4PPP`, `R-A06TZ`, `R-HHRNV`, `R-R6TZG`), `crates/farhelm-proto/CONTRACT.md`
  (`R-GHG95`, `R-BHMV9`, `R-62WE3`), `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-MG4R6`, `R-BGGMT`,
  `R-5B6V2`, `R-6A50T`), `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md` (`R-F20D9`, `R-67S0N`,
  `R-W4Y0S`, `R-Q76YA`, `R-9AFFA`, `R-7Q1B1`, `R-NZ6AQ`, `R-K1HWE`).
- **Planner-proposed choices:** Keep `Transcript.items` flat and derive exploration groups as a layout projection; omit
  inline file/target hints from collapsed group headers (clean `RowText::App` summary); reuse `tool_word` in
  `header_state` and `chip_list`'s `focus::scroll_region(scroll_from_controls(...))` in `ask_bar`.

**Documented contracts & cross-harness adaptability (`R-K9N6P`, `R-48XTJ`):**

- **ACP v1:** Relies strictly on the ACP v1 specification for tool-call lifecycle and kinds
  (`https://agentclientprotocol.com/protocol/v1/tool-calls`), prompt turns and thought chunks
  (`https://agentclientprotocol.com/protocol/v1/prompt-turn`), and agent plans
  (`https://agentclientprotocol.com/protocol/v1/agent-plan`), verified for the targeted Antigravity CLI version and ACP
  mode by the landed `## Interface audit findings` in `efforts/direct-agent-experience.md`. Note that ACP v1
  distinguishes `pending` and `in_progress` tool statuses and `acp.rs::start_tool` emits `ToolCallStarted` on both; the
  UI therefore describes announced unfinished tools by their supplied action without claiming execution or parallelism
  beyond what the driver reports.
- **Codex `app-server` (`https://developers.openai.com/codex/app-server/`):** Maps its documented command/file/search
  tool items, reasoning summaries, and explicit command exit status onto the same protocol-neutral `DirectAgentOutput`
  stream in its driver; a thread that outlives a delegation call does not break the parent turn's layout projection.
- **Claude Agent SDK (`https://code.claude.com/docs/en/agent-sdk/typescript`):** Maps documented tool events and
  progress messages onto the same neutral stream; tasks reporting progress without a new assistant message still update
  the active-operation header without inventing fake summaries, and missing optional signals degrade cleanly to
  `working` / ungrouped / kept-open.

**Existing mechanisms reused:**

- `transcript.rs::tool_word`, `layout_lines`, `changed_region` / `diff_common_lines` (`R-BGGMT`), `HostSentence`
  (`R-N9C6S`, `R-TVR0D`, `R-67S0N`), `FoldKey` fold map (`R-W4Y0S`), `fold_rows` / `SinceDraw` (`R-Q76YA`), and
  `view.rs`'s `chip_list` `focus::scroll_region(scroll_from_controls(...))` (`R-W4PPP`).

**Planned PR stack (2 PRs, or 3 if the audit proves exit 0 at the driver while the neutral event loses that distinction
against legacy/unconfirmed completions):**

- **PR 1 (conditional — only if the landed audit proves exit 0 at the driver and the neutral event cannot distinguish it
  from unconfirmed or legacy completions):** `feat(direct-agent): distinguish confirmed command success on tool finish`
  (`plan/antigravity-acp-turn-transcript/01-command-outcome`) — clean wire representation in
  `crates/farhelm-proto/src/direct_agent.rs` (bumping `PROTOCOL_VERSION` if non-additive per `R-Y8JWQ`/`R-62WE3`, adding
  the missing pre-existing `"R-J2P84"` pin to `crates/farhelm-proto/CONTRACT.md`'s `implements_rules` if touching
  `crates/farhelm-proto/src/lib.rs` and not yet pinned, replacing the entire parenthetical at `direct_agent.rs:198` with
  `(viewer answer rules in R-N40W8)`, updating `R-BXCXR` tests, updating both summary and detail of `R-MG4R6`, and
  recording any bump in `spec-lore/crates/farhelm-proto/HISTORY.md`; no checkpoint format bump only while confirmation
  lives solely on embedded `ToolCallFinished` events per `R-FTVTY`), supervisor propagation across `acp.rs`,
  `transcript.rs`, and every affected finish constructor and test (including
  `crates/farhelm-supervisor/src/service/core/direct_agents.rs:901` Restart carry, where synthetic cancellations carry
  no success proof per `R-TK73X`), and mechanical GUI match updates so the PR builds cleanly on its own.
- **PR 1/2 (`plan/antigravity-acp-turn-transcript/01-transcript-groups` or `02-...`):**
  `feat(gui): group direct-agent exploration, fold confirmed commands, and expand long drawers` — layout-projection
  exploration grouping (`Read` + `Search` >= 2, strict boundaries), default folding of confirmed-successful `Execute`
  calls (if supported by the audit), uniform clickable `… N more lines` full-body toggle, surviving-member group fold
  persistence across local trims and snapshot cuts, group-aware `fold_rows` / `trim()` (`trimmed_rows` +
  `SinceDraw::left`) / copy, unit tests, and spec updates (`R-P2FZ3` grouping & surviving-member folds, `R-F20D9`
  drawer/grouping/folding defaults, `R-W4Y0S`, `R-Q76YA`, `R-9AFFA`, `R-7Q1B1` click-only toggles, plus confirmed
  decision entries in `spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`).
- **PR 2/3 (`plan/antigravity-acp-turn-transcript/02-header-and-ask-layout` or `03-...`):**
  `feat(gui): show active direct-agent operation and keep approvals visible with draft` — one-line `HostSentence` active
  operation in `turn_header` (reusing `tool_word`, gap-safe, non-stale `thinking`, latest-item-per-stream-ID
  deduplication), short-window `ask_bar` + `composer` co-visibility (details shrink first, then bounded
  `focus::scroll_region` options with `Up`/`Down` explicit scroll reveal and visible-only enforcement for both `Enter`
  and direct hotkeys preserving `R-N40W8`), spec updates (`R-P2FZ3` sticky header active operation +
  `spec-lore/HISTORY.md`, `R-F20D9` header & layout, `R-67S0N`, `R-TVR0D`, `R-7Q1B1` overflow, `R-K1HWE`, `R-P2EH0` +
  `spec-lore/HISTORY.md`, plus `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`), GUI tests at 720×560,
  GUI goldens if scenes change, changelog fragment(s), and removal of the covered entry from `TODO.md`.

## Scope reassessment

Before implementing any substantial departure from the outline (for example, introducing a second transcript item model,
adding a new scroll stop that changes `R-7Q1B1`'s Tab order, or adding a new checkpoint format), run a fresh-context
review at the executing session's own model and effort with this exact charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Supply the original request, settled decisions, outline, current diff, and proposed departure.

## Checkout and resume protocol

1. Confirm that the nearest Git worktree or jj workspace containing the working directory is a checkout of
   `scode/farhelm` (matching any remote's host, owner, and name). If not, stop immediately without writing anything.
   Every repository file path in this plan is relative to the checkout the executing session runs in.
2. Follow `plans/.agents/executing.md` and `plans/.agents/outside-files.md`: resolve the plan's record with
   `cargo xtask records path plan/antigravity-acp-turn-transcript` and invoke `agent-resumeable` on `log.md` in that
   record directory. If `log.md` or open `plan/antigravity-acp-turn-transcript/*` PRs exist, complete the mandatory
   resume check (`plans/.agents/executing.md`, step 7) before proceeding.

## Execution mode and delegation

No-workhorse mode (explicitly settled for this run). Do not send any unit of your own decomposition to a weaker model or
a lower effort than your own, and never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` (stop
`scode-galaxy-brain` if already active). Same-model, same-effort sub-agents are allowed at your judgment (using separate
worktrees/jj workspaces when concurrent edits could conflict; you own `jjstack` and every PR). The mandatory checks in
`plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review, and final holistic
user-facing text review) are exempt and run per those rules. Use `$scode-harness-shellout` for any model unavailable
natively.

## PR discipline and stack rules

- Stay on the step-6 base (`main@origin`, or this plan's own open PRs on resume); never rebase onto `main@origin`
  mid-stack or before delivery (`plans/.agents/executing.md`, steps 6, 8, and 11).
- Use `jjstack` with bookmarks `plan/antigravity-acp-turn-transcript/<nn>-<short-name>`. Draft PRs only; never mark
  ready, never merge. Restructure earlier PRs instead of stacking fixups on top.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`, and
  `python -B scripts/check-test-sleeps.py` for changed Rust tests).
- Never edit `plans/` or `website/src/content/docs/` (optional factual gotcha note in `website/docs-notes.d/` only if
  needed). Remove the covered entry from `TODO.md` in the final PR and never pre-file new effort TODOs.

## Review gate

Before finishing each PR, run a fresh-context review as an explicit demand on **Opus 5.5 at high effort** (natively if
available, otherwise via `$scode-harness-shellout`; do not substitute another model or effort). Provide the checkout
root, commit range/bookmark, and a findings file path in your scratch directory, with this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address findings before running step 8's spec-compliance review (`plans/.agents/executing.md`, step 8).

## Resource watchdog

Right after the resume protocol and before any delegation, start `scode-build-goal`'s `scripts/watchdog` (resolved via
`realpath` at run time) with status file `farhelm-plan-antigravity-acp-turn-transcript-watchdog.json` in the parent
directory of the executing checkout (never inside the `plan/antigravity-acp-turn-transcript` record directory). Watch
the executing checkout root, `$HOME`, `/tmp`, the status file's parent directory, and your scratch directory (plus any
worktree filesystem) at 60-second intervals with default alert levels, verifying delivery on throwaway scratch files
first, using Claude Code Monitor / Codex `skillette-codex-wake-on-exit` (or the documented plain-background fallback),
running `watchdog check` before launches and at natural boundaries, acting on alerts/failures, and stopping owned
monitors at close.

## Decision logging and unattended fallback

Log consequential choices in `log.md` with a `DECISION` label and alternatives considered.

This run is unattended: never ask the maintainer anything in conversation, not even an optional question or offer
(`plans/AGENTS.md`, "Unattended means no questions"). Decide routine forks within scope and log them as `DECISION`. Any
material scope change, weakened guarantee, or unlisted rule change requiring the maintainer is a block via
`plans/.agents/executing.md`, step 10. Things to know (including if the audit left ACP command outcomes unconfirmed) and
possible follow-ups go into the delivery report.

## Done criterion

Every PR in the stack exists as a draft PR on `scode/farhelm`, has passed its Opus 5.5 high review gate, required
validation checks, whole-stack spec-compliance review, and final holistic user-facing text review
(`.agents/user-facing-text-review.md`), and satisfies the latest `## Decisions` entry (if any). Delivering the report —
including what the plan learned and a recommendation on how much of `efforts/direct-agent-experience.md` to take on next
(or stopping) — is the executor's closing step (`plans/.agents/executing.md`, step 11).

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- `INTERNALS.md`: `R-K9N6P` (documented interfaces only; cite ACP contracts and audit findings; never fold unconfirmed
  or legacy command outcomes), `R-Y8JWQ` (choose clean wire design first, then bump `PROTOCOL_VERSION` if needed),
  `R-48XTJ` (protocol-neutral shared GUI; zero per-harness branches), `R-F64VS`, `R-SMCM7`, `R-STXSN`, `R-4DGJ9`,
  `R-KT45S`, `R-QDBET`, `R-5HAG9`.
- `CONTRACT/global.md`: `R-B9WN9`, `R-BN9KY`, `R-0GZCQ`, `R-569FE`, `R-KJ5VF`, `R-CZJE4`.
- `CONTRACT/direct-agents.md`: `R-N40W8` (strictly preserved — exact untruncated request and options, 400 ms guard,
  fresh keypresses, visible-only activation for both `Enter` and direct hotkeys when extreme option counts scroll),
  `R-0STE1`, `R-Z6HX9`, `R-ATSYP`, `R-QHC43`, `R-Q52B9`, `R-RRTQ6`, `R-VVYHG`, `R-0HQSX`, `R-X7A0R`, `R-GB343`.
- `CONTRACT/harness-antigravity.md`: `R-7SXR6`, `R-CGZ9J`, `R-C30Z4`.
- `CONTRACT/helm-connection.md`: `R-G9KB0`, `R-5NHH8`, `R-YT23K`, `R-QH32R`, `R-KD04V`.
- `CONTRACT/sessions-restart.md`: `R-TK73X` (synthetic Restart cancellations carry no success proof).
- `CONTRACT/desktop-chrome-and-ui.md`: `R-A373P`, `R-3WZ1J`, `R-M5CSB`, `R-RSZ8T`, `R-4J7VJ`, `R-7WYCK`, `R-2PSBB`,
  `R-RKT1Z`, `R-E70HJ`, `R-QTZK0`.
- `CONTRACT/keyboard-focus.md`: `R-W4PPP`, `R-A06TZ`, `R-HHRNV`, `R-R6TZG`, `R-GF2M4`, `R-1AA63`, `R-RBT5F`, `R-Y35VV`.
- `CONTRACT/security.md`: `R-07RYQ`.
- `CONTRACT/session-view.md`: `R-RSRBF`, `R-WHJ9X`, `R-48MNQ`, `R-0BN45`, `R-HD5JQ`.
- `CONTRACT/open-url-and-tunnels.md` & `CONTRACT/notifications-alerts.md`: `R-EAST9`, `R-8XZ82`.
- `CONTRACT/durability-and-upgrades.md`: `R-0776A`, `R-7H7DZ`, `R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-FZ8NX`, `R-5519D`,
  `R-W79B6`.
- `SHARED/running-sessions.md` & `crates/agent-host/CONTRACT.md`: `R-A2BX8`, `R-SNEXS`, `R-FNSZQ`, `R-02TNB`, `R-D5JYH`.
- `crates/farhelm-proto/CONTRACT.md` & `crates/farhelm-proto/src/direct_agent/{CONTRACT,INTERNALS}.md`: `R-AF6SM`,
  `R-KMQPJ`, `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-W3HK1`, `R-1RGP7`, `R-5B6V2`, `R-6A50T`, `R-BGGMT`, `R-77XBE`,
  `R-7KWMV`, `R-MQ6EB`, `R-BXCXR`, plus `CONTRACT/agent-cli-environments.md` `R-J2P84` (if conditional PR 1 touches
  `crates/farhelm-proto/src/lib.rs`).
- `crates/farhelm-helm/src/sessions/CONTRACT.md` & `crates/farhelm-helm-client/CONTRACT.md`: `R-4DZA6`, `R-9Z1BY`,
  `R-G31KT`, `R-VZT7S`, `R-6TMK4`.
- `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md`: `R-AE47K` (no checkpoint format bump needed only
  while confirmation lives solely on embedded `ToolCallFinished` events per `R-FTVTY`), `R-HADPJ`, `R-FTVTY`, `R-2G0T3`,
  `R-ZE9PQ`, `R-PS4ZX`, `R-N0Z5E`, `R-S4ME6`, `R-CR9TC`.
- `crates/gui/farhelm-grid-model/CONTRACT.md`: `R-NGDBY`, `R-458GX`.
- `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md`: `R-48NJ4`, `R-XJGTX`, `R-P8XKC`, `R-99F5K`,
  `R-NZ6AQ`, `R-NFHM0`, `R-40VYY`, `R-51AQN`.
- `crates/gui/farhelm-gui/src/{components,focus,layers,prompt}/CONTRACT.md` & `crates/gui/farhelm-gui/INTERNALS.md`:
  `R-7KPFS`, `R-BHA03`, `R-N9C6S`, `R-V21EK`, `R-95RYK`, `R-NJES0`, `R-ZXHK1`, `R-KB6F9`, `R-KNSJK`, `R-2ZY9Q`,
  `R-4QMTF`, `R-8AQQD`, `R-J71VR`, `R-4XB1H`, `R-SAMRN`, `R-VE9DD`, `R-T7BJX`.

### Must change

1. **`R-P2FZ3`** (`CONTRACT/direct-agents.md`, split across PR 1/2 and PR 2/3) — _follows directly from the TODO entry,
   effort brief, and maintainer choices (`Read`/`Search`-only grouping; surviving-member manual folds preserved)_:
   - Current summary:
     `The surface is local and terminal-styled: flat monospace rows in the terminal palette, a 2-cell status gutter, collapsible tool and thought rows, and a sticky turn header with the plan's progress (plan n/m); a fold the user changes stays as they left it.`
   - Planned new text: In PR 1/2, update summary and detail for grouping only consecutive successful reads and searches
     within a turn (keeping each call inspectable when expanded and preserving manual folds for retained members); in PR
     2/3, add the sticky turn header's harness-reported one-line current operation to summary and detail (deriving it
     strictly from harness-supplied events — pending permission wait, latest known unfinished action, current reported
     thinking, else working for a known active turn — with no Farhelm-generated summaries and no stale activity after a
     gap). Record the maintainer's confirmed choices (`Read`/`Search`-only grouping, surviving-member manual folds) in
     `spec-lore/HISTORY.md` (`R-SMCM7`; do not label planner choices such as the header algorithm or a 3-line details
     minimum as confirmed).
2. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, split across PR 1/2 and PR 2/3) — _confirmed
   with the maintainer (successful command folding gated on documented proof of exit 0, `Read`/`Search`-only grouping,
   uniform clickable `… N more lines` toggle, short-window `ask_bar` + `composer` layout)_:
   - Current summary/detail: Keeps finished `Execute` calls open by default and caps open drawers at 12 lines with a
     static dim count.
   - Planned new text: Update summary and detail in PR 1/2 for: (a) grouping 2+ consecutive successful `Read` and
     `Search` calls within one uninterrupted turn stretch (keeping `Fetch`, `Think`, failures, cancellations, running
     calls, and manually opened calls separate); (b) folding confirmed-successful `Execute` calls by default only on
     documented proof of exit 0 while keeping failed, cancelled, unconfirmed, and legacy unverified commands open; and
     (c) showing up to 12 body lines initially with a clickable `… N more lines` full-body expand/collapse toggle across
     all open drawers (preserving multiline titles, paths, output, and changed lines). Update in PR 2/3 for: (d) the
     one-line harness-reported active-operation priority in the ready running-turn header (gap-safe, non-stale
     `thinking`, carried-over commands included); and (e) shrinking details before bounding extreme option overflow in
     `ask_bar` so approvals and draft stay visible together down to 720×560 under `R-N40W8`. Record the maintainer's
     confirmed decisions (`Read`/`Search`-only grouping, documented exit-0 command folding, persistent full-body
     toggles, surviving-member group folds, and details-first/visible-only approval layout) in
     `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` as each lands (never labeling planner choices as
     confirmed).
3. **`R-67S0N`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) & **`R-TVR0D`** (`CONTRACT/direct-agents.md`,
   PR 2/3) — _follows directly from placing tool titles in `turn_header`_:
   - Current text: Enumerates escaped `HostSentence` surfaces without `turn_header`'s active operation.
   - Planned new text: Add the sticky turn header's active operation (and its accessible name, built via `HostSentence`
     taking only the first layout line of the tool title) to the escaped surface lists in both rules' detail sections.
4. **`R-W4Y0S`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 1/2) — _confirmed with the maintainer
   (surviving members preserve manual group folds across trims and snapshot cuts; expansion state persists)_:
   - Current text: Keys fold state only by `FoldKey::Tool(id)` or `FoldKey::Thought { turn, ordinal }`.
   - Planned new text: Extend summary and detail to cover group fold choices (surviving growth, regrouping, local
     front-trims, and supervisor snapshot cuts via surviving member stream IDs, independent of each member's own fold
     choice; automatic merges never hide a manually opened call or group) and `… N more lines` full-body expansion state
     persisting across updates and snapshot rebuilds.
5. **`R-Q76YA`** & **`R-9AFFA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 1/2) — _follows directly
   from grouping, folding, and expansion_:
   - Current text: `R-Q76YA` measures single-item fold deltas and lists specific narrow ready-frame/snapshot exceptions;
     `R-9AFFA` sums per-item row counts on `trim()`.
   - Planned new text: Update `R-Q76YA` so folding, expansion, and grouping measure affected-run visual row deltas into
     `fold_rows` while `trim()` updates `trimmed_rows` and records leaving positions in `SinceDraw::left(...)` (never
     inflating `↓ N new lines` or shifting a scrolled-up reader's surviving row), and preserve `SinceDraw` hidden-notice
     tracking across ready-frame command folds, regrouping, and full-body expansion (keeping enough of the last layout
     to locate the surviving row before invalidating positions, clearing `SinceDraw` only where existing `R-Q76YA` rules
     already allow, and keeping existing first-ready snapshot and live ready-frame exceptions no wider). Update
     `R-9AFFA` so `trim()` counts dropped visual rows against the grouped layout before vs. after trim (accounting for
     startup notices that stay and members that survive) and migrates remaining group folds when head members trim.
6. **`R-7Q1B1`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, split across PR 1/2 and PR 2/3) — _confirmed
   with the maintainer (strict `R-N40W8` visible-only activation on extreme option overflow)_:
   - Current text: Names clickable-only drawer fold rows and the three scroll stops, noting `Permission details` scrolls
     leaving answers in place.
   - Planned new text: In PR 1/2, add that exploration group headers and `… N more lines` rows are clickable-only
     (non-tab-stop). In PR 2/3, update summary and detail so when extreme option counts overflow their own area on short
     windows (after details shrink), the option area scrolls via `focus::scroll_region(scroll_from_controls(...))` (no
     extra `scroll_stop`, Shift+Tab order unchanged; option buttons stay focusable for scrolling/paging while `busy` on
     a non-inert surface without sending a second answer per `R-W4PPP`/`R-A06TZ`/`R-HHRNV`), `Up`/`Down` explicitly
     scrolls the highlighted option into view, and every answer path (editor `Enter`, direct hotkeys, focused button
     `Enter`/`Space`, and pointer clicks) acts only on options wholly visible (not even partly clipped) and presented in
     the option viewport (an otherwise valid key targeting a partly or wholly hidden option scrolls it wholly into view
     without answering; a fresh press after presentation is required; clicks on clipped options cannot answer, strictly
     preserving `R-N40W8`).
7. **`R-K1HWE`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 2/3) — _confirmed with the maintainer
   (strict `R-N40W8` visible-only answers on extreme option overflow)_:
   - Current text: Dispatches `y`/`a`/`n`, `1`–`9`, `Alt+1`–`9` in `capture_key_down` and `Up`/`Down`/`Enter` in editor
     hooks against the 400 ms guard without checking option-box visibility.
   - Planned new text: Update summary and detail to state that when extreme option counts scroll in the bounded option
     box, every answer path — `capture_key_down` hotkeys (`y`/`a`/`n`, `1`–`9`, `Alt+1`–`9`), `Submitted` (`Enter`), a
     focused button's own `Enter`/`Space`, and pointer clicks — answers only when the targeted option is wholly visible
     (not even partly clipped) and presented in the option viewport (an otherwise valid key targeting a partly or wholly
     hidden option consumes the key and scrolls that option wholly into view without answering; a fresh press once
     presented is required; a click on a clipped option cannot answer; scrolling never changes the choice or restarts
     the 400 ms guard), and `on_vertical_if` (`Up`/`Down`) explicitly scrolls the newly highlighted option into view.
8. **`R-P2EH0`** (`CONTRACT/helm-connection.md`, PR 2/3) — _confirmed with the maintainer (visible-only permission
   options under `R-N40W8`)_:
   - Current summary:
     `Enter acts on the item highlighted with the arrow keys in a scrollable list even when the list has scrolled it partly or wholly out of view.`
   - Planned new text: Append `, except for a direct agent's permission options (R-N40W8)` before the period in summary;
     append to detail
     `For a direct agent's permission request, an option scrolled even partly out of view must be shown again before Enter can answer it (R-7Q1B1).`
     (leaving slash-menu picks unchanged per `R-51AQN`). Record the narrowed 2026-11-26 exception in
     `spec-lore/HISTORY.md` citing `R-P2EH0`, `R-N40W8`, and `R-7Q1B1`.
9. **`R-MG4R6`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, conditional PR 1) — _conditional on PR 1 if the
   landed audit proves exit 0 at the driver while the neutral event loses that distinction; follows directly from
   `R-K9N6P` and the effort brief_:
   - Current text: Describes tool calls with a coarse kind and diff/text body without command-success confirmation.
   - Planned new text: Update **both summary and detail** to state that bare tool completion leaves command success
     unknown and only an explicit driver-confirmed command-success signal (backed by documented provider contract for
     exit 0) distinguishes confirmed success across live events, snapshots, and legacy/adopted history (keeping GUI
     folding policy in `R-F20D9`); record any `PROTOCOL_VERSION` bump in `spec-lore/crates/farhelm-proto/HISTORY.md`.

### Concern answers

- `R-3BX7G` (supervisor wire): Conditional Yes if PR 1 carries a wire command-success signal (opened
  `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-proto/src/direct_agent/{CONTRACT,INTERNALS}.md`,
  `crates/farhelm-proto/src/{grid,launch}/CONTRACT.md`, `crates/SHARED/{agent-relay,agent-credentials}.md`,
  `CONTRACT/durability-and-upgrades.md`, `crates/farhelm-helm/src/sessions/CONTRACT.md`,
  `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md`); No if GUI-only.
- `R-6D400` (terminal/agent host wire, adoption/replay, stored checkpoints): Conditional Yes under wire PR (checked
  `crates/terminal-host/{CONTRACT,SPEC}.md`, `crates/agent-host/CONTRACT.md`, `SHARED/running-sessions.md`,
  `crates/farhelm-supervisor/src/direct_agent/{CONTRACT,INTERNALS}.md`: embedded transcript events decode tolerantly per
  `R-FTVTY`, so no checkpoint format bump is required _only_ while confirmation lives solely on embedded
  `ToolCallFinished` events and frozen `AcpState` stays unchanged); No if GUI-only.
- `R-RDJKN` (release site / web / feedback): No.
- `R-ZM4W8` (persisted state / restart survival): Conditional Yes if writing a new wire outcome/field into embedded
  checkpoint events (old `Completed` events remain unconfirmed); No for pure GUI presentation.
- `R-QMPWJ` (running sessions from older farhelm / resumed conversations): Yes — running hosts hand back legacy tool
  completions which must stay open unless command success is positively confirmed (`R-K9N6P`, `R-AE47K`).
- `R-C5698` (installer / updater / release layout): No.
- Path-independent concerns:
  - Older/newer component compatibility: Conditional Yes whenever conditional PR 1 changes a finish event — including an
    additive field with an omitted default, not only on a `PROTOCOL_VERSION` bump (cleanly per `R-Y8JWQ` / `R-BHMV9` /
    `R-62WE3` / `R-5V0X2`). Within one protocol version, test decoding both shapes when adding a field; across a
    `PROTOCOL_VERSION` bump, test refusal at hello for the incompatible peer and test the current wire shape alone (no
    foreign-version live wire decoding per `R-5V0X2`). In either case, adopt unchanged old checkpoint fixtures, replay
    their retained events, verify unconfirmed legacy completions stay open, update `R-BXCXR` JSON-shape tests, and keep
    `diff_as_drawn` untouched per `R-BGGMT`. No for GUI-only changes.
  - Restart survival: Manual folds and expansions survive snapshot rebuilds in memory (`R-W4Y0S`), not app restarts.
  - Installer/updater layout, Mac bundle, release site: No.
  - CLI surface agents are taught / what an agent sees in its terminal: No.
  - Outbound connection, credential flow, trust decision, or destructive action: Yes (permission/approval UI surface —
    `ask_bar` layout strictly preserves `R-N40W8` and `R-K1HWE` with visible-only hotkey enforcement confirmed by the
    maintainer).
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (`R-48XTJ`).

During execution, follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (including the final
holistic user-facing text review per `.agents/user-facing-text-review.md` at step 11) and
`.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change that meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
