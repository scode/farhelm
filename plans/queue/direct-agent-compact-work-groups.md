# Fold routine work into one expandable row in the Farhelm interface

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended inside a checkout of `scode/farhelm`.

This plan runs after `direct-agent-prompt-ids.md` has landed on `main`, and preserves its prompt identity, queue, and
reconnect handling.

## Goal

Fold routine agent work (thoughts and tool calls) into one quiet, initially closed expandable row in the desktop
direct-agent conversation view (`crates/gui/farhelm-gui/src/direct_agent/`) for Antigravity — designed cleanly as a
harness-neutral projection reusable for future direct harnesses — matching the approved interactive reference at
`https://snippets.scode.org/s/farhelm-work-groups/` (`scode/snippets` revision
`f1581a8a9e1604971c8f2ff1a905528e97db8f19`, `snippets/farhelm-work-groups/index.html` and `demo.js`) and the detailed
requirements in `efforts/direct-agent-experience.md#compact-work-groups`.

Before visual sign-off, recover the pinned reference source at `scode/snippets` revision
`f1581a8a9e1604971c8f2ff1a905528e97db8f19` (e.g. via
`gh api repos/scode/snippets/contents/snippets/farhelm-work-groups/index.html?ref=f1581a8a9e1604971c8f2ff1a905528e97db8f19`
and the matching `demo.js`, saved in your scratch directory) so the comparison never drifts if the live page changes.

Acceptance criteria:

- **Outer work-group projection:** Each maximal uninterrupted stretch of thoughts and tool calls within a turn projects
  to one quiet, initially closed disclosure row (`▸ <summary>`). Boundaries that end a stretch: every prompt (including
  steering and recordings), reply block, permission record, notice (including hidden notices), output gap/loss, Restart
  separator, turn start/finish, and exit. No empty group on submission or turn start. Pending permission asks stay
  separate from items and exactly actionable above the editor. Unmarked Antigravity reply blocks always stay outside the
  group in event order.
- **Live and settled headers:**
  - While working: `Thinking` for thought-only; otherwise distinct call counts in fixed order (`reads`, `searches`,
    `commands`, `tool calls`, skipping zeroes, using singulars: `Read`, `Search`, `Execute` directly, all other kinds in
    `tool calls`) plus an inline amber failure suffix (`· 1 failed`, never turning the outer row red or auto-opening
    it). Failed is a subset of total calls; a retry is a new call and never erases an earlier failure.
  - On normal turn end (matched by structural start/end identity, never on first text or silence):
    - Single uncut group with valid span -> `Worked for <compact>` plus inline amber suffix (`· 1 failed command` when
      all failures are commands, else `· N failed calls`; omitted on a clean run).
    - Split turn (e.g. interleaved unmarked text or permission decision) or cut start with certain association and valid
      span -> keep local counts and local failures on each group, and add `· Turn <compact>` once on the last group of
      that turn.
    - Compact duration format on settled work headers: zero-pad seconds under 1 hour, omit seconds at 1 hour and above
      (`0s`, `48s`, `1m 00s`, `1m 03s`, `1h 02m`). Running clocks, individual tool drawers, approval waits, and abnormal
      stop rows keep `m:ss` / `h:mm:ss`.
    - Thought-only when no longer current -> `Thinking details` (or `Worked for <compact>` on settlement when known;
      never label turn time as reasoning time).
    - Plain reply with no work -> neither a work row nor a normal completion footer.
    - Normal stop with neither work nor reply -> quiet `Turn complete` row with compact duration when known (e.g.
      `Turn complete · 4s`, or `Turn complete` if duration is unknown).
    - Normal end with a call still open and no lost continuity -> append `N unfinished` on its own group until finish or
      retirement (never shown across lost continuity).
    - Cut leading segment -> mark `partial` and keep counts; never assign an unowned prefix to a later prompt from a
      snapshot's current turn.
    - Abnormal turn end (error, refusal, limit, cancellation) -> keep counts on the work group and preserve the explicit
      stop row and any known duration.
- **Per-run stream ID and refusal accounting:** Partition the projection's stream-ID-to-retained-call-occurrences lookup
  and refusal tracking across `RESTART_SEPARATOR` (storing `refused: bool` on `ToolCall` and clearing active
  `self.refused` on `RESTART_SEPARATOR`). Repeated starts of an unfinished call share one contribution at its first
  retained occurrence using latest status; closed-then-reused legacy IDs stay distinct; a duplicate-only stretch says
  `Tool details` without double counting; a finish without a retained call creates no phantom row. Known user rejections
  take precedence over reported `Failed`, are excluded from the failure count (re-evaluated on late rejection), and fall
  back to the surviving outcome only if rejection evidence was lost on replay.
- **Expanded details and fold persistence:**
  - Opening the work group reveals retained detail inline in event order on the single transcript scrollbar, reusing
    thought previews, inner consecutive read/search exploration groups, individual drawers, links, diffs, durations,
    line counts, and preview/full-body toggles.
  - Inner defaults inside an open work group: running and completed drawers (including commands, edits, and generic
    tools) start closed; confirmed failures, documented nonzero exits, user-rejected tools (both commands and
    non-command tools such as rejected edits), and cancelled commands start open; non-command cancellations start
    closed. Manual choices always win and survive closing and reopening the outer row.
  - Outer work-group folds are stored separately from inner `groups`, `tool_folds`, and full-body folds, keyed by
    surviving member stream IDs (newest-first matching on snapshot rebuild for legacy collisions) and run-stable thought
    keys `(turn, started_at_ms, ordinal)`. Keep `tool_folds`, `folds`, inner `groups`, and outer work-group folds
    surviving even after `RESTART_SEPARATOR` ages out of trims or snapshots (`R-W4Y0S`). Split at conflicting explicit
    choices, never transfer a thought choice to an unrelated cut orphan, prune discarded membership with the bounded
    model, and do not persist fold choices across app restarts.
- **Two-level row accounting, inspection mode, and scroll anchoring:**
  - Two-level `ItemRows` / `SinceDraw` (outer heading, inner heading, drawer rows, attachments, toggle) with fallback to
    the surviving header when a collapse removes the anchored row. Hidden bodies are skipped during layout; membership
    rebuild is linear in retained items; idle ticks do not rebuild membership. Changing a label, toggling folds, or
    settling a turn adds zero unread rows.
  - `refresh_rows` compares full derived work-group header state (choice, counts, failures, unfinished, partial, frozen
    duration) so reply-age timing normalization never masks a late failure or turn settlement.
  - **Inspection mode:** Opening a work group suspends following (`follow_tail`) and holds the clicked header at its
    pixel inset where possible. During inspection (tracked by inspected group identity, not a bare flag), layout clamps
    and short transcripts fitting the viewport must not resume following. Resume following on `End` (intercepted inside
    the transcript/table scroll-stop subtree, never on the view root where it would steal `End` from the prompt editor
    or other stops), the new-lines pill, sending, `/clear`, or deliberate scroll down to the bottom (even if the group
    stays open). Closing the inspected group restores ordinary bottom-clamp follow rules; clear stale inspection on
    group removal.
- **Narrow widths, copy, links, and accessibility:**
  - At 320 px and maximum terminal text size, keep the amber failure suffix readable (degradation order: total call
    count -> ellipsize label -> `N failed`, not color alone).
  - Outer work-group headers are click-only non-tab-stops with hover help (`R-7Q1B1`), render with escaped host text
    where applicable (`R-67S0N`), call `links.line_toggled(...)` on toggle (`R-NFHM0`, `R-Z6HX9`), copy the full
    untruncated summary row with displayed timing (never hidden bodies, omitting gutter and disclosure glyph, `R-Z6HX9`,
    `R-NZ6AQ`), and expose expanded/collapsed state, full counts, failure text, and known timing to assistive
    technology.
- **Preserved invariants:** No supervisor, adapter, protocol, checkpoint, durable history, terminal interface, global
  verbosity toggle, or redraw-architecture changes. Pinned activity line, voice recordings, reply Markdown/tables,
  approvals, and `direct-agent-prompt-ids` prompt identity/queue/reconnect behavior remain intact.
- **Effort handling:** This is an ordinary code plan linked to `efforts/direct-agent-experience.md`. Leave the effort
  brief (`Status:`, direction, existing decisions, `## Review of ...`, and any new TODOs) untouched for plan review. In
  the delivery report, include a reassessment of the effort explaining what you learned and recommending how much to
  take on next (or stopping), plus the visual comparison and closed-path performance evidence required below.

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry:

  > **Fold routine work into one expandable row in the Farhelm interface.** Implement the
  > [work group plan](efforts/direct-agent-experience.md#compact-work-groups) for Antigravity. Match the
  > [approved interactive reference](https://snippets.scode.org/s/farhelm-work-groups/) through submission, retry,
  > inspection and completion. Keep answers and anything needing attention visible. Compare the real pane with the
  > reference at both widths, including after reattachment. Effort: `efforts/direct-agent-experience.md`.

- **Effort brief authority:** `efforts/direct-agent-experience.md`, specifically `#compact-work-groups` (plus
  `#command-folding`, `#pinned-turn-spinner`, `#constraints-for-every-plan`, `#what-the-transcript-can-show`, and
  `#subagent-event-contract-findings`). Leave later effort ideas (Mac walkthrough, redraw CPU on long conversations,
  repeated empty subagent call grouping inside details, direct Codex) out of this plan.
- **The maintainer's decisions** (settled on the planning questions page, 2026-12-22):
  - Compact duration format on settled work headers (`R-3WY57`): zero-pad seconds under 1 hour; omit seconds at 1 hour+
    (`0s`, `48s`, `1m 00s`, `1m 03s`, `1h 02m`).
  - User-rejected non-command tools inside an open work group (`R-F20D9`): start open too, matching rejected commands
    (keeping non-command cancellations closed).
  - Normal turn stop with neither work nor reply (`R-P2FZ3`, `R-3WY57`): quiet `Turn complete` row with compact duration
    when known (e.g. `Turn complete · 4s`, or `Turn complete` if duration is unknown).
  - Permanent golden scenes in PR 1: reuse existing `Frame::Sending` and `Frame::Thinking`, omit a separate Antigravity
    `team` scene (fold the 2 generic calls into the main single-answer trace), and add dedicated `WorkLive`,
    `WorkRetry`, `WorkDone`, `WorkOpen`, `WorkSplit`, `WorkFailure`, `WorkClean`, and `WorkChat` scenes.
  - Review gate: single fresh-context agent on `opus` at `high` reasoning effort.
  - Release note: `No release note needed.` (no highlight; folded full list comes from PR 4's changelog fragment).
- **Repository rules**: see `## Spec compliance` and `AGENTS.md`.
- **Planner's choices**, open to challenge:
  - Do **not** push a hidden continuity boundary `Item` on `TurnUncertain` or `NoticeKind::OutputLost` (`OutputLost`
    already pushes `Item::Notice`, and `TurnUncertain` is live-only so a hidden item would break live-vs-reattach
    equivalence). Reuse `Item::Gap`, `Item::Notice { kind: NoticeKind::OutputLost, .. }`, `self.turn.uncertain` (honored
    from `ActiveTurn.uncertain` on snapshot rebuild even when no gap item survives), and add `uncertain: bool` on
    `Item::TurnFinished`.
  - Keep the projection pure-on-layout (no stateful incremental projection cache: `refresh_rows` already gates
    `layout()` on `Transcript::generation()`).
  - Share slot-map trim/rebuild mechanics between inner `groups` and outer `work_groups` (or keep them tightly parallel)
    while keeping their state instances and membership scanners strictly separate.
  - Leave `crates/gui/farhelm-gui/src/direct_agent/grid.rs` untouched in production (replies always end work groups, so
    pipe tables never sit inside work groups).
  - Narrow `refresh_rows`'s `before.timing = after.timing` normalization to reply ages (`Timing::Reply`) so `Row`'s
    derived `PartialEq` detects every work-group header change without a custom diffing layer.
  - Keep narrow-width work-group header rendering in a dedicated canvas helper rather than generalizing `folded_title`
    (different contracts: app-text inline amber suffix + 3-step degradation vs. host-text links + right-aligned stat).

## Out of scope

- Any change to `farhelm-supervisor`, `farhelm-proto`, `farhelm-helm`, ACP adapters, checkpoints, durable history,
  prompts, model instructions, terminal interface, global verbosity toggles, or child subagent rosters.
- General redraw-CPU architecture refactor (`efforts/direct-agent-experience.md#redraw-cpu-on-long-conversations`),
  repeated empty subagent-call grouping inside expanded details (`#repeated-subagent-calls`), direct Codex support, or
  the combined Mac walkthrough.
- Editing `efforts/direct-agent-experience.md` (left to plan review) or `website/src/content/docs/`.

## Implementation outline (4-PR linear stack)

1. **PR 1: `plan/direct-agent-compact-work-groups/01-work-groups-baseline`** —
   `test: characterize direct-agent work-group streams and baseline scenes`
   - Extend `crates/gui/farhelm-gui/src/goldens/direct_agent.rs` (and `goldens/mod.rs` / `tests/goldens.txt`) using
     deterministic inputs matching the reference single-answer trace (15 reads in bursts, interleaved thoughts, 4
     commands including a failure + retry + unknown exits, and 2 generic tool calls) plus the split-turn Antigravity
     trace (unmarked mid-turn text + permission decision): add `WorkLive`, `WorkRetry`, `WorkDone`, `WorkOpen`,
     `WorkSplit`, `WorkFailure`, `WorkClean`, and `WorkChat` at Normal (`1020×700`) and Compact (`320×420`), dark and
     light (reusing existing `Frame::Sending` and `Frame::Thinking` for `#send` and `#thinking`, and preserving all
     existing command, approval, voice, and table scenes).
   - Add characterization tests pinning retained events, command outcomes, current fold choices, what survives live trim
     vs. snapshot truncation, and replay equivalence independent of row presentation. Zero production behavior change.
   - Publish the PR 1 baseline goldens (`scripts/check-gui-goldens.py --update` + `scripts/gui-goldens.py publish`).
2. **PR 2: `plan/direct-agent-compact-work-groups/02-work-groups-projection`** —
   `refactor: add pure work-group projection in direct-agent transcript`
   - In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`:
     - Give `Item::TurnStarted` turn identity (`turn: u64`, `started_at_ms: u64`), add `uncertain: bool` on
       `Item::TurnFinished`, and honor `ActiveTurn.uncertain` on snapshot rebuild even when no `Gap`/`OutputLost` item
       survives in `snapshot.transcript` (`R-3WY57`, `R-6A50T`).
     - Partition the projection's retained stream-ID-to-occurrences lookup and per-run refusal tracking
       (`ToolCall.refused`
       - clearing `self.refused` on `RESTART_SEPARATOR`) across `RESTART_SEPARATOR`, while keeping fold state
         (`tool_folds`, `folds`, inner `groups`, outer `work_groups`) keyed by stream ID (newest-first matching on
         snapshot rebuild for legacy collisions) and run-stable thought keys `(turn, started_at_ms, ordinal)` so folds
         survive after `RESTART_SEPARATOR` ages out (`R-W4Y0S`).
     - Implement the pure linear work-group projection (ranges, per-kind counts, confirmed failures excluding surviving
       rejections, `partial`, `N unfinished`, `Worked for <compact>` vs `Turn <compact>`, `Thinking` /
       `Thinking details` / `Tool details`, duplicate-ID consolidation, and outer fold choice propagation/trim/rebuild).
     - Keep unwired code cleanly test-only (`#[cfg(test)]`, `R-RQX27`) with zero `cfg(test)` branches in production
       layout/render paths.
     - Test with table-driven traces (including live `TurnUncertain` vs. snapshot `ActiveTurn.uncertain`,
       `RESTART_SEPARATOR` trimming out while preserving folds, late failure/rejection, reused legacy IDs,
       duplicate-only stretch) and a bounded deterministic sequence generator comparing incremental results after each
       event against fresh derivation from equivalent evidence and choices.
3. **PR 3: `plan/direct-agent-compact-work-groups/03-two-level-row-machinery`** —
   `refactor: generalize direct-agent row accounting to two fold levels`
   - Generalize `ItemRows` / `SinceDraw` (`outer_heading: Option<usize>` alongside `heading: Option<usize>`, plus
     surviving-header fallback in `SinceDraw::survivor` when a collapse removes the anchored row), `projected_len` /
     `affected_run` / `refold` / trim accounting (reusing inner `projected_len` and `affected_run` inside open outer
     ranges, counting `1` row when closed and `1 + inner` when open), and fold dispatch (`FoldKey::WorkGroup(u64)`) to
     two levels.
   - Keep production on the old layout (empty outer ranges in production) and require unchanged goldens, copy,
     scrolling, focus, and unread counts. Exercise nested ranges thoroughly in unit tests and update internal comments.
4. **PR 4: `plan/direct-agent-compact-work-groups/04-enable-compact-work-groups`** —
   `feat: fold routine work into one expandable row in the Farhelm interface`
   - Connect the projection in `Transcript::layout` (skipping hidden body layout), wire inner drawer defaults (running
     and completed drawers start closed; confirmed failures, nonzero exits, user-rejected commands and non-command
     tools, and cancelled commands start open), remove the normal completion footer for work turns and plain replies,
     and emit quiet `Turn complete` (with compact duration when known) for a normal stop with neither work nor reply.
   - Render outer work-group headers in `view.rs` (`RowText::WorkGroup`, inline amber failure suffix, dedicated narrow-
     width canvas helper implementing the 3-step degradation ladder at 320 px and max text size, `control_id`
     `"work-group-{occ}"`, `Role::Label` accessible name with expanded/collapsed state + full counts + failure text +
     timing, hover help, non-tab-stop click handling, `links.line_toggled(...)` pointer-hold on outer and inner group
     toggles, and full-untruncated-summary copy via `write_clipboard`).
   - Narrow `refresh_rows` timing normalization to `Timing::Reply` so `Row` equality detects late failures and turn
     settlements (invalidating covered selection).
   - Implement inspection mode in `follow_tail` (tracking inspected group identity, holding clicked header inset on
     expand, suppressing bottom-clamp/short-transcript auto-follow while inspecting, intercepting `End` inside
     `page_key`'s transcript/table scroll-stop subtree without stealing `End` from the editor or other stops, restoring
     ordinary bottom-clamp on close, clearing stale inspection on removal).
   - Reconcile all 10 spec rules listed under `## Spec compliance` `### Must change` (plus `HISTORY.md` entries in
     `spec-lore/HISTORY.md` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`).
   - Update existing unit/GPUI tests (exercising original assertions inside open groups and adding explicit new-default
     tests, including `Frame::VoiceExpanded` opening its outer group before opening `"wav"`), plus all required
     edge-case tests:
     - single-answer 15-read / 4-command / 2-generic trace + split-turn trace + no-tool reply + thought-only + empty
       normal turn + missing duration + mixed failures + empty tools + edits + rejected non-command tool + every
       abnormal stop;
     - Retry open -> close failed drawer -> open read -> finish -> reattach -> close -> reopen preserving every choice,
       plus nested full output, competing choices, cut through first member, repeated start across prompt, late finish,
       lost output, reused legacy IDs, Restart with repeated turn numbers, and live vs. snapshot+tail vs. rebuilt rows;
     - permission before start & late rejection, active draft & voice, approval during large trim, scrolling above live
       work, inspection mode & transcript-scoped `End`, selection & narrow-width full-summary copy under real text
       system (`R-VE9DD`), toggle pointer-hold on links (`R-NFHM0`), and panned sticky table after work-group expansion.
   - **Visual comparison & performance evidence (before delivery):**
     - Compare all reference frames against the actual GPUI renderer before (PR 1) and after (PR 4) at `1020×700` and
       `320×420`, dark and light, plus a narrow high-zoom check and a real fake-event transition sequence showing
       prompt, activity, answer, and editor together. Fix any discrepancies in PR 4 before delivery; record frame
       locations and expected Antigravity differences in the report.
     - Measure the closed path with hundreds of calls and a near-limit transcript against the baseline on an optimized
       build (`R-5P4TJ`), confirming hidden output is not laid out, idle ticks do not rebuild membership, and expansion
       adds no nested scroll.
   - Update and publish `crates/gui/farhelm-gui/tests/goldens.txt` (`scripts/check-gui-goldens.py --update` +
     `scripts/gui-goldens.py publish`), add a `changed` changelog fragment under `releasing/changelog.d/`, optionally
     drop a short pointer note in `website/docs-notes.d/` (noting `antigravity.md` and `work-in-a-session.mdx` describe
     the old read/search-only top-level fold), and remove the covered TODO entry from `TODO.md`.

## Expected complexity

- **Extends:** `direct_agent/transcript.rs` (`Transcript`, `Item`, `SinceDraw`, fold maps, `layout`),
  `direct_agent/view.rs` (`RowCache`, `refresh_rows`, `follow_tail`, `page_key`, header rendering, copy, accessibility,
  `links.line_toggled`), `goldens/direct_agent.rs`, and `goldens/mod.rs`.
- **Adds:** Pure work-group projection and outer fold map in `transcript.rs`, two-level `ItemRows`, inspected-group
  tracking in `follow_tail`, compact duration formatter, narrow-width work-group header canvas helper, and baseline
  golden scenes. No new crate, service, wire message, checkpoint format, persistence, or `grid.rs` production edits.

## Validation

Choose narrow validation per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and
`.agents/validation.md` (running runtime tests through `python3 scripts/record-test-run.py`):

- PR 1–3: `cargo nextest run -p farhelm-gui -E 'test(direct_agent::)'`, `scripts/check-gui-goldens.py` (PR 1 update +
  publish; PR 3 unchanged verify), `cargo clippy -p farhelm-gui --all-targets -- -D warnings`,
  `python3 -B scripts/check-test-sleeps.py`, `dprint check`.
- PR 4: `cargo nextest run -p farhelm-gui -E 'test(direct_agent::) + test(terminal::set::)'`,
  `scripts/check-gui-goldens.py` (update + visual inspection + `scripts/gui-goldens.py publish` + clean verify),
  optimized-build closed-path performance benchmark (`R-5P4TJ`),
  `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `python3 -B scripts/spec-for check`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/check-test-sleeps.py`, and `dprint check`.
- Do not run live agent drift tests, installer/provisioning tests, or unrelated workspace suites.
- User-visible in-app wording changes, so step 11's holistic user-facing text review
  (`.agents/user-facing-text-review.md`) applies.

## How to run this goal

- **Checkout.** Confirm the nearest Git worktree or jj workspace containing your working directory belongs to
  `scode/farhelm` (checking remotes by host, owner, and name). If not, stop before touching anything (including the log)
  and report it. Every project path here is relative to that checkout's root.
- **Resuming.** Your working log is the record `plan/direct-agent-compact-work-groups`: find its `log.md` with
  `cargo xtask records path plan/direct-agent-compact-work-groups` once you hold the claim. If it exists, read it,
  cross-check against VCS and open PRs, and resume; otherwise start fresh. Follow the `agent-resumeable` skill with that
  log path.
- **Setup, blocking, and closing** follow `plans/.agents/executing.md`, "Executing one plan". Never edit `plans/`.
- **Execution mode.** Explicit **no-workhorse mode**: do the work at your own model and effort. Never invoke, load, or
  follow `scode-galaxy-brain` or `scode-model-routing` (if galaxy-brain is active, stop it). Same-model sub-agents at
  your own effort are fine at your judgment where they save time; separate worktrees or jj workspaces are fine if
  needed, while you own the `jjstack` stack and every PR. The sub-agents required by `plans/AGENTS.md`, "Sub-agents this
  file requires" are exempt from any delegation restriction.
- **PRs.** Use the `jjstack` skill for one linear stack on `main@origin` (or on this plan's own open PRs when resuming,
  never on another plan's). Bookmarks are `plan/direct-agent-compact-work-groups/01-work-groups-baseline` through
  `04-enable-compact-work-groups`. PRs stay drafts; never mark ready and never merge. Restructure a PR that needs fixing
  rather than stacking a fixup PR on top. Do not rebase onto `main@origin` mid-run or before delivery.
- **Review gate.** Before finishing each PR, delegate a review to a single fresh-context agent on **opus** at **high**
  reasoning effort (launched natively or via `scode-harness-shellout`), with this exact charter: review the PR's changes
  for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against this goal's acceptance
  criteria), design (whether the shape of the change fits the codebase and the goal, and whether a simpler shape would),
  and idiomatic code for the languages involved; report findings to a named file, most severe first, with the file, the
  quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state. Supply the checkout root, the
  commit range, this goal file, the findings path, and `.agents/test-authoring.md` verbatim for test changes. Address
  findings before moving on.
- **Scope reassessment.** Before implementing a substantial departure from the outline — or after repeated corrective
  reviews on the same component — run a fresh-context review at your own model and effort with this charter:
  > Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
  > has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing
  > facility or narrower supported behavior would suffice. Where the plan builds something that does substantially the
  > same job as an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve
  > both uses, or whether keeping them separate is better because sharing would blur two different contracts, and what
  > generalizing would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against
  > each other: a plan is not simpler for copying a mechanism, and not better for generalizing one nobody else needs.
  > Propose the smallest coherent design that avoids needless duplication. Challenge planner-authored requirements;
  > identify any simplification that would change an explicit user requirement or repository constraint, and mark any
  > reuse-versus-duplication choice that is a close judgment call rather than clear-cut. Report concrete findings and
  > alternatives, or say no unnecessary complexity or duplication was found. Do not manufacture objections, add
  > safeguards to justify an unnecessary subsystem, or add abstraction to justify a generalization. Write findings to
  > the supplied private file; change no product files or VCS state.
- **Resource watchdog.** Right after the resume protocol and before the first delegation or heavy build, start the
  `scode-build-goal` skill's `scripts/watchdog` per `scode-build-goal`, "Resource watchdog" (including its startup
  verification), placing its status file at `farhelm-plan-direct-agent-compact-work-groups-watchdog.json` in the parent
  directory of the executing checkout (never inside the record directory). Run `watchdog check` before heavy launches
  and at natural boundaries, act on shortages, and stop the monitors when done.
- **Decisions.** Log consequential implementation choices in the working log with a `DECISION` label and the
  alternatives considered.
- **Unattended fallback & no questions.** Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the
  maintainer anything in conversation, not even an optional question or offer. Resolve routine forks within scope and
  log them as `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule
  change that needs the maintainer is a block per `plans/.agents/executing.md`, "Executing one plan" (step 10). Put
  things worth knowing and possible follow-ups in the delivery report.
- **Conventions.** Commit messages, changelog fragments, code rules, docstrings/comments, and validation follow
  `AGENTS.md`. Do not edit `website/src/content/docs/`.

## Done

All four PRs exist as drafts, each has passed its review gate, the whole stack has passed its spec-compliance and
user-facing text checks, visual and performance comparisons are complete, and the acceptance criteria (plus the latest
`## Decisions` entry, if any) are satisfied. Delivering the report (with effort reassessment and next-step
recommendation) is the executor's closing step, not part of this goal.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Checked during execution per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change that needs the maintainer under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-K9N6P` (`INTERNALS.md`): Use only documented supervisor stream fields; never infer exit status, resolution,
  progress phase, or subagent children from titles, output, shell text, or silence.
- `R-48XTJ` (`INTERNALS.md`): Keep work-group projection and UI harness-neutral with no per-harness branching.
- `R-WKWRY` (`crates/INTERNALS.md`): Keep `cargo clippy --all-targets -- -D warnings` green across every PR.
- `R-RQX27`, `R-VE9DD`, `R-SAMRN`, `R-5P4TJ` (`crates/gui/farhelm-gui/INTERNALS.md`): Keep PR 2's unwired code strictly
  `#[cfg(test)]` with no `cfg(test)` branches in production paths; test narrow-width degradation under the real text
  system; key clickable work-group element IDs by occurrence (`"work-group-{occ}"`); measure closed-path performance on
  an optimized build.
- `R-N40W8`, `R-K1HWE` (`CONTRACT/direct-agents.md`, `direct_agent/INTERNALS.md`): Keep pending permission requests
  outside items and work groups, pinned exact and untruncated above the editor with all 400 ms presentation and
  visibility guards intact.
- `R-TVR0D`, `R-67S0N`, `R-07RYQ` (`CONTRACT/direct-agents.md`, `direct_agent/CONTRACT.md`, `CONTRACT/security.md`):
  Render host/agent text through `HostSentence`/host-text element escaped and direction-isolated; copy escaped text.
- `R-ATSYP`, `R-A70GF`, `R-P8XKC`, `R-DBDAA`, `R-MQKCY` (`CONTRACT/direct-agents.md`, `direct_agent/CONTRACT.md`,
  `direct_agent/INTERNALS.md`): Preserve prompt queues, echoes, retractions, recordings, slash commands, and
  `direct-agent-prompt-ids` semantics.
- `R-PW8TS` (`CONTRACT/direct-agents.md`): Keep reply pipe tables outside work groups on the single transcript vertical
  scroll, with sticky headings and panning intact after work-group expansion.
- `R-Q52B9`, `R-XJGTX` (`CONTRACT/direct-agents.md`, `direct_agent/CONTRACT.md`): Follow shared terminal text size and
  whole-point secondary sizing (`R-WNZFC`).
- `R-0STE1`, `R-0HQSX` (`CONTRACT/direct-agents.md`): Keep the pinned activity line, startup/ready states, and closed
  surface status line independent of work-group folds and counts.
- `R-VVYHG`, `R-MG4R6`, `R-5B6V2`, `R-6A50T` (`CONTRACT/direct-agents.md`,
  `farhelm-proto/src/direct_agent/CONTRACT.md`): Make no wire/checkpoint/adapter changes; honor `ActiveTurn.uncertain`
  on snapshot rebuild even when no `Gap` or `OutputLost` item survives.
- `R-R6TZG`, `R-4J7VJ`, `R-NJES0`, `R-01W00`, `R-ZXHK1`, `R-KB6F9`, `R-S3PJN`, `R-SCPF4`, `R-2ZY9Q`, `R-W4PPP`,
  `R-A06TZ` (`CONTRACT/keyboard-focus.md`, `CONTRACT/desktop-chrome-and-ui.md`, `components/CONTRACT.md`): Expose
  expanded state, full counts, failure text, and timing to assistive technology without live tick announcements; use
  hover help, theme tokens, `write_clipboard`, and shared clock handle; scope `End` interception to the transcript/table
  scroll-stop subtree without stealing `End` from the editor or other stops.

### Must change

Apply all edits below in PR 4 (and record concise decision entries in `spec-lore/HISTORY.md` and
`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` per `R-SMCM7`):

- **`R-3WY57`** (`CONTRACT/direct-agents.md`) — _confirmed with the maintainer (2026-12-22)_:
  - Current:
    `Use the session age buckets for replies and m:ss or h:mm:ss for both running and frozen spans. Show individual tool times inside expanded groups, with no group timer.`
  - New:
    `Use the session age buckets for replies, compact spans (zero-padded seconds under 1 hour and seconds omitted at 1 hour and above: 0s, 48s, 1m 00s, 1m 03s, 1h 02m) for frozen turn durations on settled work-group headers (Worked for …, Turn …) and quiet empty-turn completion rows (Turn complete · …), and m:ss or h:mm:ss for running spans, individual tools, approval waits, and abnormal stop rows. Outer work groups carry the turn's frozen elapsed time (never summed tool time); inner exploration groups have no group timer and expanded drawers show each tool's own time.`
- **`R-P2FZ3`** (`CONTRACT/direct-agents.md`) — _confirmed with the maintainer (2026-12-22)_:
  - Current:
    `Consecutive successful reads and searches in a turn fold together. Manual folds stay put for retained thoughts, calls, groups and recordings, even after a group loses its first members. A turn starts without a divider. A normal end shows its duration when known. Other endings and a lost connection say what happened.`
    (Detail:
    `Only consecutive successful reads and searches within one turn group together. ... A turn that ends normally leaves one quiet row with its duration, or no row when the duration is unknown (R-3WY57).`)
  - New:
    `Each uninterrupted stretch of thoughts and tool calls in a turn folds into one initially closed work-group row; inside an open work group, consecutive successful reads and searches fold together. Manual folds stay put for retained thoughts, calls, outer and inner groups, and recordings, even after a group loses its first members. A turn starts without a divider. On a normal end, when the turn duration is known, a single uncut work group settles to Worked for <compact duration> and split or cut-start work shows Turn <compact duration> on the last group (otherwise counts or Thinking details remain); a plain reply with no work leaves no completion row, and a normal stop with neither work nor reply leaves a quiet Turn complete row (with compact duration when known, e.g. Turn complete · 4s). Other endings and a lost connection say what happened.`
- **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — _confirmed with the maintainer (2026-12-22)_:
  - Current:
    `By default fold thoughts, recordings in prompts (R-MQKCY), completed or cancelled read/search/fetch/think calls and completed commands, except refused ones and documented nonzero exits. ... Group only adjacent successful reads and searches within a turn. Manually opened calls break the group (R-W4Y0S). Other calls stay open. ... Show elapsed turn time on the running activity line and freeze it on the completion row. A normal end without a known duration leaves no row.`
  - New:
    `Fold each uninterrupted stretch of thoughts and tool calls in a turn into one initially closed work-group row showing live counts (or Thinking / Tool details) and an inline amber failure count, settling on a matching normal turn end with a known duration to Worked for <compact> for a single uncut group or Turn <compact> on the last group of a split or cut-start turn (keeping counts or Thinking details when duration is unknown or thought-only is no longer current, N unfinished when a call remains open without lost continuity, and partial on a cut leading segment), with narrow-width degradation (total -> ellipsize -> N failed). Inside an open work group, group consecutive successful reads and searches; start running and completed drawers (including commands, edits, and generic tools) closed and start confirmed failures, documented nonzero exits, user-rejected tools (both commands and non-command tools), and cancelled commands open (with refusal precedence over Failed and exclusion from failure count while rejection evidence survives). Plain replies without work leave no normal footer; a normal stop with neither work nor reply leaves a quiet Turn complete row (with compact duration when known).`
- **`R-Z6HX9`** (`CONTRACT/direct-agents.md`) — _follows directly from settled behavior_:
  - Current:
    `A link moved under the pointer by either toggle waits for pointer movement (whole-target and fold rules in detail). ... Copying gives what the surface shows, except that a folded row cut at the pane's edge copies its whole line with long paths still shortened. Its links do nothing while it is cut.`
  - New: extend the toggle pointer-hold to opening or closing a work group or inner exploration group, and state that
    copying a folded or narrowed work-group header copies its full untruncated summary row with displayed timing (never
    hidden bodies).
- **`R-NFHM0`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior_:
  - Current:
    `A link moved under the pointer by toggling a line or a tool call's drawer gets no hover, check or click until the pointer moves.`
  - New:
    `A link moved under the pointer by toggling a line, a tool call's drawer, or a work/exploration group header gets no hover, check or click until the pointer moves.`
- **`R-W4Y0S`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior_:
  - Current:
    `Group folds follow surviving calls across trims and snapshot cuts independently of drawer folds (exceptions after lost output in detail).`
  - New: describe outer work-group folds stored separately from inner exploration groups, drawer folds, and full-body
    folds, keyed by surviving member stream IDs (newest-first matching on snapshot rebuild for legacy collisions) and
    run-stable thought keys `(turn, started_at_ms, ordinal)`, surviving appends, trims, and snapshot rebuilds even after
    `RESTART_SEPARATOR` ages out, splitting on conflicting choices, never transferring a thought choice to a cut orphan,
    and leaving inner choices untouched when closing and reopening the outer row.
- **`R-Q76YA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior_:
  - Current:
    `Follow newest rows via explicit state (bottom/clamp/End/pill/send//clear sets; upward scroll clears); otherwise preserve the reader's row and count appended rows on ↓ N new lines, excluding folds, expansion and regrouping (gaps in detail).`
    (Detail tracks one group heading level in `SinceDraw`.)
  - New: add inspection mode (opening a work group suspends following, holds the clicked header at its pixel inset where
    possible, and suppresses bottom-clamp and short-transcript auto-follow until `End` on the transcript/table scroll
    stop, the new-lines pill, sending, `/clear`, or deliberate scroll down to bottom; closing restores bottom clamp;
    removing the group clears stale inspection), two-level `SinceDraw` with surviving-header fallback on collapse, and
    zero unread rows for work-group label changes and turn settlement.
- **`R-9AFFA`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior_:
  - Current:
    `Count rows lost from the grouped layout. Rebuild rows on generation bumps, reusing unchanged index entries. Clock ticks leave generation, row identity and selection alone (detail).`
  - New: count lost rows from the two-level grouped layout (not counting surviving outer or inner folded headers), skip
    hidden body layout, prune discarded outer fold/continuity state with the bounded model, and compare the full derived
    work-group header state (including frozen duration) in `refresh_rows` (normalizing only `Timing::Reply`) so late
    failures and settlements rebuild rows and invalidate covered selection.
- **`R-NZ6AQ`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior_:
  - Current:
    `Select whole rows and copy displayed sentences (including the whole line of a cut folded row), stats and visible times via tracked clipboard write...`
  - New: copy a selected outer work-group header's full untruncated summary row with displayed timing even when
    narrow-width degradation shortens counts, label, or suffix on screen, never hidden bodies, omitting the gutter and
    disclosure glyph.
- **`R-7Q1B1`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from settled behavior_:
  - Current (detail):
    `Drawer folds, exploration group headers, the … N more lines expansion and collapse controls and the lines a link label or shortened path opens are click-only, with hover help.`
  - New (detail): include outer work-group headers alongside inner exploration group headers among the click-only
    non-tab-stop rows with hover help.

### Concern checklist

- Supervisor wire (`R-3BX7G`): no — desktop projection of existing `DirectAgentOutput` events only.
- Terminal and agent host wire (`R-6D400`): no.
- Release site and web (`R-RDJKN`): no.
- Persisted state (`R-ZM4W8`): no — outer and inner fold choices stay in-memory per view, never persisted across app
  restarts.
- Running sessions (`R-QMPWJ`): no — consumes existing stream events and checkpoints without tightening acceptance.
- Installer and updater layout (`R-C5698`): no.
- Snapshot fixtures: yes — GUI golden scenes (`goldens/direct_agent.rs`, `tests/goldens.txt`) update in PR 1 and PR 4.
- CLI surface agents are taught: no.
- Outbound connection, credential flow, trust decision, or destructive action: no — pending permission requests stay
  exact and pinned above the editor (`CONTRACT/direct-agents.md` `R-N40W8`, `direct_agent/CONTRACT.md` `R-67S0N`,
  `direct_agent/INTERNALS.md` `R-K1HWE`), and group toggles extend `R-NFHM0`'s link pointer-hold.
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": no — projection is harness-neutral (`R-48XTJ`).

## Release note

No release note needed.
