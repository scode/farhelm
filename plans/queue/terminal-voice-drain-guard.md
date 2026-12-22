# Snapshot Terminal Voice Auto-Submit Guard When Send Stops Capture

Capture AttachedTerminal::VoiceGuard when Send stops voice capture (before async audio drain) rather than waiting for
upload start, and clarify R-D30DP.

## Goal

Execute the recorded triage outcome `## trailing-terminal-voice-guard-after-drain.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/terminal-voice-drain-guard/01-voice-drain-guard`, and draft PR on `scode/farhelm`.

Currently `AttachedTerminal::voice_attach` snapshots `VoiceGuard` only when `VoiceEvent::Finished` arrives after macOS
asynchronously drains the audio buffer, allowing terminal typing, pastes, IME marked text, or focus-taking dialogs
during the drain window to still receive automatic Enter (`\r`). Snapshot `VoiceGuard` when
`Capture::stop(Intent::Send, ...)` runs (across hold-release, toggle-off shortcut, and the recording pill's Send button,
falling back to handoff capture only for the 10-minute auto-cap), pass it into `voice_attach`, and update `R-D30DP` in
`CONTRACT/voice-dictation.md`.

### Acceptance criteria

- Store `Option<VoiceGuard>` on `Capture` in `crates/gui/farhelm-gui/src/voice/controller.rs`, populated when
  `Capture::stop(Intent::Send, ...)` first runs (never overwriting an already-captured guard on repeated
  `stop(Intent::Send)`), and pass `&Window` / resolve `Route.window` in `voice::controller::send` (`controller.rs` +
  `voice/overlay.rs`) so hold-release, toggle-off shortcut, and pill Send click share one snapshot path.
- Pass the captured `Option<VoiceGuard>` into `AttachedTerminal::voice_attach`
  (`crates/gui/farhelm-gui/src/terminal/attached.rs`), falling back to snapshotting at handoff only for the 10-minute
  automatic send (`capped: true`) when no manual Send occurred.
- Update `R-D30DP` (summary, detail paragraph 2, and `enforced_by`) in `CONTRACT/voice-dictation.md` — keeping detail
  paragraph 1's `during upload` switch/detach rule unchanged because switching/detaching during drain discards capture
  under `R-2P4J5` — and add a dated `R-SMCM7` entry in `spec-lore/HISTORY.md`.
- Add deterministic GPUI regression tests in `crates/gui/farhelm-gui/src/session_pane/tests.rs` covering (1) terminal
  input during audio drain suppressing auto-Enter, (2) a focus-taking layer open at Send or opened/closed during drain
  suppressing auto-Enter, (3) IME marked text at Send suppressing auto-Enter, and (4) 10-minute auto-cap handoff
  fallback still guarding upload.
- Remove `review_feedback_queue/trailing-terminal-voice-guard-after-drain.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-terminal-voice-guard-after-drain.md` entry from `TRIAGE_OUTCOMES.md` to the end of
  `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same PR
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-terminal-voice-guard-after-drain.md` (Q13, `fix spec+code`): snapshot `VoiceGuard` at Send
  before audio drains and update `R-D30DP`.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `CONTRACT/voice-dictation.md` (`R-6VHWT`, `R-2P4J5`, `R-MC1DX`, `R-27FD6`) and
  `crates/gui/farhelm-gui/src/voice/CONTRACT.md` (`R-22S1P`): switching tabs/sessions, detaching, inert state, or Quit
  during drain still discards capture without uploading; opening timeout and direct-agent voice delivery stay unchanged.
- `website/AGENTS.md`: do not edit `website/src/content/docs/docs/using/work-in-a-session.mdx` in this PR.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Reuse existing `AttachedTerminal::VoiceGuard` directly on `Capture` with no new state machine.
- Update `voice::controller::send` (`overlay.rs` caller + test callsites in `session_pane/tests.rs` and
  `terminal/{attachments,set}/tests.rs`) so all three Send triggers capture `VoiceGuard` without re-entrant
  `AnyWindowHandle::update`.

## Implementation outline

Add `guard: Option<VoiceGuard>` on `Capture` in `crates/gui/farhelm-gui/src/voice/controller.rs`, thread `window`
through `controller::send` (and `voice/overlay.rs`), pass `Option<VoiceGuard>` into `AttachedTerminal::voice_attach`
(`crates/gui/farhelm-gui/src/terminal/attached.rs`, falling back to capturing at handoff when `None`), update `R-D30DP`
in `CONTRACT/voice-dictation.md` + `spec-lore/HISTORY.md`, and add the four GPUI tests in `session_pane/tests.rs`.

### Planned paths

- `crates/gui/farhelm-gui/src/voice/controller.rs`
- `crates/gui/farhelm-gui/src/voice/overlay.rs`
- `crates/gui/farhelm-gui/src/terminal/attached.rs`
- `crates/gui/farhelm-gui/src/session_pane/tests.rs`
- `crates/gui/farhelm-gui/src/terminal/attachments/tests.rs`
- `crates/gui/farhelm-gui/src/terminal/set/tests.rs`
- `CONTRACT/voice-dictation.md`
- `spec-lore/HISTORY.md`

### Planned PR

1. **`plan/terminal-voice-drain-guard/01-voice-drain-guard`** — implements
   `## trailing-terminal-voice-guard-after-drain.md` (`fix spec+code`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run targeted GPUI voice tests in `session_pane/tests.rs` and `terminal/{attachments,set}/tests.rs` via
  `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py` and `python3 -B scripts/spec-for check`.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new parser, persistence layer,
recovery protocol, compatibility layer, duplicated mechanism, or unplanned generalization), run a fresh-context review
at the executing session's own model and effort with this exact charter:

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

Supply the original triage outcome, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and what simpler alternative was ruled out). Resolve routine forks within agreed scope
after reassessment and log them as `DECISION`; block under Unattended fallback if the departure expands scope, weakens a
guarantee, or omits required behavior. Also reassess necessity before launching a repeated corrective review of the same
component. If delegating a bounded unit to a same-model sub-agent and it discovers an unplanned mechanism, it must stop
that part and report back honestly rather than inventing unapproved machinery.

## Execution protocol

### Checkout check

This goal runs inside a checkout of `scode/farhelm` (the checkout the executing session runs in). Confirm first that the
nearest Git worktree or jj workspace containing the working directory has a remote pointing at `scode/farhelm`
(comparing host, owner, and name; never fall back to an enclosing checkout). If it does not, stop immediately before the
resume protocol, write nothing (not even a log), and report the mismatch. Every repository file path in this goal is
relative to that checkout's root.

### Resume protocol

Immediately after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/terminal-voice-drain-guard` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/terminal-voice-drain-guard/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
`plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
anything; otherwise start fresh.

### Execution mode

Run in **no-workhorse mode**:

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this goal file is the maintainer's explicit instruction to stop it.
- Same-model sub-agents at the executing session's own model and effort are allowed at the executor's judgment (using
  separate worktrees or jj workspaces if concurrent writers would otherwise conflict); the executing session owns the
  `jjstack` stack and PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" — the resume check, the spec-compliance
  review (at the executing session's model), cold reads of Blocked questions and reports, and (when user-visible in-app
  text changes) the step-11 holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) — are
  mandatory and exempt from any delegation restriction, and are never routed through galaxy-brain.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill, resolved with `realpath` at run time). Put its status file at
`farhelm-plan-terminal-voice-drain-guard-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files" — never inside the `plan/terminal-voice-drain-guard` record directory). Watch
the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second interval
with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor pair, Codex's
`skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run `watchdog check` before
launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal` requires; and stop owned
monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/terminal-voice-drain-guard/01-voice-drain-guard`. Keep the PR a draft —
never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on top. Before
every push of a bookmark, confirm `queue status` still shows your claim id and push `plan/terminal-voice-drain-guard`
and `executor` records first (`plans/.agents/outside-files.md`, "When records are pushed").

### Review gate

Before finishing the PR (and before launching the step-8/step-11 spec-compliance review so code-review fixes do not
invalidate it), delegate a fresh-context review of the PR to a single agent on **opus high** (launched natively when
available or via `$scode-harness-shellout`, never hardcoding a shell command here) using this exact charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file in the executor's
> scratch directory, most severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit
> nothing and touch no VCS state.

Supply the full charter, the executing checkout root, the commit range or bookmark, and the scratch file path for
findings (plus the full text of `.agents/test-authoring.md` verbatim whenever the PR changes tests or fixtures, per
`AGENTS.md`, "Tests and validation"); address every valid finding before proceeding.

### Decision logging

Record consequential implementation choices in `plan/terminal-voice-drain-guard`'s `log.md` with a scannable `DECISION`
label and the alternatives considered.

### Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional follow-up offer, and no turn waiting for a reply.
Resolve routine implementation forks within agreed scope and log them as `DECISION`. If a decision only the maintainer
can make arises — a material scope expansion, weakened guarantee, omitted required behavior, exceeded size gate, or
unapproved maintainer-gated rule change (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") — push
consistent work, write the Blocked question per `plans/.agents/maintainer-writing.md`, have a fresh-context sub-agent
cold-read it, push records, run `queue block`, and close (`plans/.agents/executing.md`, step 10). Put things the
maintainer should know and non-blocking follow-ups into the delivery report as statements.

### Done criterion

The goal is achieved when draft PR `plan/terminal-voice-drain-guard/01-voice-drain-guard` exists on GitHub, satisfies
all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate, passes its
combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text changed), and
passes targeted validation. Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step
11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for CONTRACT/voice-dictation.md crates/gui/farhelm-gui/src/voice/controller.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/session_pane/tests.rs
```

### Must honor

- `R-6VHWT`, `R-2P4J5`, `R-MC1DX`, `R-27FD6` (`CONTRACT/voice-dictation.md`): Draining `Intent::Send` stays immune to
  fresh modifier gestures; tab/session switch, detach, inert, or Quit discards capture without uploading; 10-minute
  auto-cap still works; direct-agent dictation is unchanged.
- `R-22S1P` (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`): Preserve the 10-minute opening `ticker::Deadline` when
  Send runs during `Phase::Opening`.
- `R-4MQ7F` (`CONTRACT/agent-integration.md`), `R-3N5WK` (`CONTRACT/session-status-row.md`), `R-FSQB0`
  (`CONTRACT/attachments.md`): Never block terminal typing during drain or upload.
- `R-1CA9Z`, `R-4K6V3`, `R-8MRC4`, `R-G645K`, `R-T2TN6` (`crates/gui/INTERNALS.md`) & `R-RQX27`
  (`farhelm-gui/INTERNALS.md`): Deterministic GPUI tests, no `unwrap`/`expect`, no `cfg(test)` production branches.

### Must change

**`R-D30DP`** (`CONTRACT/voice-dictation.md`) — _follows directly from maintainer Q13 decision_:

- **Current summary:**
  `Type nothing for a reported Waiting status at delivery or after a switch, detach or inert state. Show the uploaded path or report the interruption. Otherwise paste the preamble and shell-safe path into the original live terminal. Skip Enter for unknown status, intervening input, marked text at either end or a focus-taking layer open at any point during upload. A missed permission prompt can still receive Enter.`
- **Proposed summary:**
  `Type nothing for a reported Waiting status at delivery or after a switch, detach or inert state. Show the uploaded path or report the interruption. Otherwise paste the preamble and shell-safe path into the original live terminal. Skip Enter for unknown status, or if from when Send stops capture (or automatic send hands off) through upload any terminal input arrives, a focus-taking layer is open at any point, or marked text is present at either end. A missed permission prompt can still receive Enter.`
- **Current detail (para 2; keep para 1 unchanged):**
  `Otherwise paste the preamble, a space, the shell-safe host path and a trailing space in one ordinary terminal paste, bracketed when enabled. If the status is unknown, stop there. Follow the paste with Enter (\r) only if the status is known, no terminal input arrived, no focus-taking layer was open or opened during upload and no marked text was present at either end.`
- **Proposed detail (para 2):**
  `Otherwise paste the preamble, a space, the shell-safe host path and a trailing space in one ordinary terminal paste, bracketed when enabled. If the status is unknown, stop there. Follow the paste with Enter (\r) only if the status is known, and from when Send stops capture (including draining the final audio buffer, or from handoff on the ten-minute automatic send) through upload completion, no terminal input arrived, no focus-taking layer was open or opened and no marked text was present at either end.`
- **History (`spec-lore/HISTORY.md`):** Record the Q13 decision for `R-D30DP` (`R-SMCM7`) and add the new tests to
  `enforced_by`.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: CLI/terminal view **Yes** (narrowly suppresses trailing `\r` on terminal voice paste when
  input/layer/marked-text occurs during audio drain; opened `CONTRACT/voice-dictation.md` `R-D30DP`); all others **No**.

### Execution-time review

Run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (because this is a
one-PR plan, a single fresh-context spec-compliance review commissioned for both step 8 and step 11 scopes — exact base,
final candidate, full plan reconciliation, current `## Decisions`, and complete coverage — satisfies both steps) and
follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change`
above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.
