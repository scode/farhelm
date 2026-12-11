# Show Claude as idle after a turn with a background subagent

## Original Immediate entry

**Claude sessions that ran a background subagent can stay Running while idle.** The `subagent_rejection` drift case
`drift_claude` on Claude Code 2.1.341 fails because the session never comes to rest after a turn that used Claude's
Agent tool (runs `4cda496f-041f-46c1-87ca-ce826df9db31`, `99a81e17-a4f3-423f-bcd1-1b118e3306b0`,
`c7460c86-d8f0-48d7-927a-647ed77e0303` and, on the final test code, `67ca6f84-3b56-43db-84d0-d7df2ffad751`). In every
one of these runs Claude ran the Agent-tool subagent in the background, even when the prompt asked it to wait, and the
finished turn left its progress line in the transcript: `✻ Waiting for 1 background agent to finish`, then
`● Agent "Run native.sh script" finished · 4s`, the reply, and `✻ Cogitated for 6s · done`, with the empty input box
below. Farhelm's Claude reader counts a `Waiting for N background ...` line within the six non-blank lines above the
input box as work (`CLAUDE_SPINNER_LINES_ABOVE_BOX` in `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`), so
when the reply below it is short (three rows or fewer, as the test's one-word reply is) the session reads Running while
Claude waits for the user, until enough new output pushes the line out of that window. Farhelm should read it Idle once
a turn-end line sits below the stale one. The refusal of a nested `claude -p`'s report itself works: a throwaway build
that skipped only that wait passed the whole case (run `9df99dd4-0e7f-4813-a25b-37b52c32aade`). The fix probably goes in
Claude's status reading, with a unit test on this screen; the drift case then passes unchanged. The reader already
departs from its rule here: R-SGKRV (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`) counts the announcement as
working only directly above the input box, in the spinner's position.

## Goal and acceptance

The screen in the request reads Idle on the next sample. It doesn't need to scroll, change again or sit quiet first. A
genuine announcement at the prompt still reads Running, including a new wait after a previous turn ended. A fresh
spinner after the stale wait still reads Running too. A task list or footer hint alone stays Idle. Keep question and
menu precedence, fallback on unfamiliar screens, compaction and Stop hook readings intact.

## Implementation outline and checks

One small fix PR. Read the per-harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs` first per `AGENTS.md`,
“Code rules”. In `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`, reuse Claude's content lines, current
ruled input box and working-line matcher. Count a background announcement only when it is the last nonblank line above
that box. That excludes the stale announcement without guessing the wording of Claude's reply or turn-end line. Keep the
six-line allowance for timed spinners, since the captures show notices between them and the box. A notice below a wait
would make the wait alone insufficient evidence of work. No such wait layout is established by the supplied evidence.
Document that distinction in the reader.

The current fixture test replaces the wait with the turn-end line. Here both remain on screen. Add a reader unit test
with the rows from the request and a one-word reply. Keep the old wait well within six nonblank lines and check
`Reading::anchored(ScreenState::Idle)` through the existing `read` helper. Show the failure before the fix and the pass
after it. Cover blank vs nonblank rows after a wait and fresh work below a previous turn-end line. In particular, keep
the old wait on screen with a newer timed spinner and a notice between the spinner and the box. Reuse existing tests
where they cover a case. Run the focused supervisor reader and screen fixture tests, including the emulator replay, per
`AGENTS.md`, “Tests and validation”.

Make the internal rule edits below in the same PR. Remove just the obsolete Claude `subagent_rejection` known-failure
paragraph from `docs/harness-drift-tests.md` and the quoted Immediate entry from TODO.md. Include the fix's fragment per
`AGENTS.md`, “Changelog fragments”. In `crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs`, keep
the observed Claude behavior but remove the comment's diagnosis that Farhelm still treats the old line as work. Leave
the executable drift case and its waits unchanged. Add no state. Leave hooks, conversation capture, prompt delivery,
sampling policy, list logic and other harnesses alone. No upgrades, real vendor turns or fixture changes. The unchanged
live case should now get past that wait. Report it as unverified pending a separately requested drift run.

## Execution

Work in the checkout the executing session runs in. First confirm the nearest enclosing Git worktree or jj workspace (a
Git file counts) has a remote for `github.com/scode/farhelm`. Never try an outer checkout if that fails. Stop without
writing anything, even a log, and report the checkout mismatch through the execution flow.

Follow `plans/AGENTS.md`, "Flows and reading lists", for the executor and `plans/.agents/executing.md`, "Executing one
plan", including the claim, resume check, push fences, delivery and close. Immediately after the checkout check, use
`agent-resumeable` with the absolute path of `log.md` in the directory printed after the claim by
`cargo xtask records path plan/claude-stale-background-wait` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Continue the same record if already opened during claim setup. If it exists, read it all and reconcile
earlier work with the checkout, open PRs and latest decisions before resuming. Otherwise start fresh. Follow that file's
"When records are pushed". Log consequential choices as **DECISION** when made, including alternatives and reasons.

Use no-workhorse mode. Stop any active galaxy-brain orchestration. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Do not delegate your own work to a weaker model or lower effort. Consider same-model, same-effort
sub-agents when they save time without costing quality. Isolate concurrent writers in separate worktrees or jj
workspaces and integrate their work yourself. Give each a bounded task inside the outline. If it needs a new mechanism,
have it leave that part unbuilt and report the dependency, incomplete work and checks. You own the stack. The resume
check, cold reads and spec reviews under `plans/AGENTS.md`, "Sub-agents this file requires", are mandatory and exempt
from delegation restrictions. Use native fresh contexts for those. For other reviewers use a native fresh context or
`scode-harness-shellout` when the demanded model is unavailable natively.

### Resource watchdog

Immediately after resume setup and before any delegation, including the resume check, start the Deno watchdog. Resolve
`scripts/watchdog` next to the installed `scode-build-goal` skill with `realpath`. Use
`farhelm-plan-claude-stale-background-wait-watchdog.json` in the parent of the executing checkout as the status file,
outside the record. Log its resolved path, watched paths, delivery mechanism and handles, including run IDs and
directories. Carry the running state through handoffs. On resume reconcile a fresh heartbeat first. Stop earlier
monitors by their logged handles where possible, otherwise stop the confirmed earlier sampler by its recorded pid before
starting your own. Ignore callbacks for runs you did not arm.

Run `sample --status <file>` every 60 seconds using one continuous sampler. Give it a `--path` each for the checkout
root, home, system temporary directory, status file directory and your scratch directory. Restart with any worktree or
build directory on another filesystem added. Missing paths count at the nearest existing parent. Use default alerts for
disk below 5 GiB (a quarter of capacity below 20 GiB) or below both 10% and 20 GiB, and available memory including
cgroup limits below both 10% and 4 GiB. Expect one alert, another per further quarter lost and one on recovery.

- In Claude Code arm `observe --status <file>` first and the sampler second under separate 30-minute Monitors. Treat
  each output line as a notification. Expiry is routine, early exit is failure. Whenever either needs rearming, stop the
  other and rearm both in that order, then check.
- In interactive Codex use the `skillette` skill's `skillette-codex-wake-on-exit` entry for two separate runs. Arm
  `observe --status <file> --exit-on-event` before the sampler since it relays only new events. Then check and continue.
  Callbacks arrive at turn boundaries. The sampler should never exit. Acknowledge callbacks, rearm the observer after
  its exit 10 on an event or newly stale heartbeat (two sample intervals), then check and act. For STALE first stop the
  hung sampler through its own wake-on-exit stop handle, inspect its stdout log for missed alerts and restart it after
  the observer. Use only owned handles.
- Prove delivery each session before the real monitors. Use fresh scratch status files and the same mechanism with
  `--interval 5`. Confirm `--synthetic-alert` delivers ALERT, killing a throwaway sampler by its status pid reports
  exit, and an observer armed before a sampler with `--stall-after 2` reports STALE within two intervals of the missed
  sample. Stop the throwaways. If unavailable (including one-shot Codex) or verification fails, log why and use a plain
  background sampler with boundary checks. Do not poll or lengthen the interval. Process exit alone cannot deliver
  intermediate alerts. Without Deno pause launches until available.
- Run `check --status <file>` before every workload launch including the first on resume, after arming, at delegate
  returns, PR completion and handoffs. On ALERT, WORSE or a shortage pause launches. Free only your gated worktrees and
  owned build leftovers, wait for or stop the responsible delegate. Log a blocker if still short. On STALE, ERROR,
  monitor death, stale heartbeat or unreadable source, pause launches and restore monitoring, stopping a hung sampler
  before replacing it. If a replacement dies before sampling or a source remains unreadable, log a blocker and wait
  until the next natural boundary to retry. FRESH and RECOVERED need only the check. Resume launches only on a passing
  check. Stop owned monitors at close using TaskStop, wake-on-exit stop or the owned fallback process.

### Scope and decisions

Before a substantial departure from the outline, or before another round of repairs to a repeatedly corrected component,
reassess its necessity. Use a fresh reviewer at your own model and effort, reusing a suitable independent checkpoint
where possible. Give it the request, decisions, outline, repository constraints, implementation paths, current diff,
proposed change, why it is needed, the simpler alternative ruled out and a private findings file. Use this charter in
full.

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

Decide routine forks within scope, including close reuse decisions after reassessment. Remove unnecessary machinery
while preserving the agreed behavior. A review or a log entry cannot authorize wider scope, a weaker guarantee or
omitted behavior. Use an agreed fallback or pause dependent work, finish independent work and block under
`plans/.agents/executing.md`, "Executing one plan", step 10. Never ask anything in conversation, even an optional
question or offer. Put useful caveats and possible follow-ups in the report. Later Decisions win. When they narrow
scope, remove the excluded work and its gates.

### Stack and review

Use `jjstack` to build a linear stack of small reviewable draft PRs on `main@origin` or resume this plan's own open PRs
per step 6. Use `plan/claude-stale-background-wait/<nn>-<short-name>` bookmarks. Never stack on another plan. Fold
corrections into the right PR, including earlier runs' PRs, and avoid intermediate churn. Leave every PR draft and never
merge. Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation". Apply the
"Instructions by path" reading list and the documentation pass. Remove the covered entry from `TODO.md` in the last code
PR. Never edit `plans/` as part of the stack. Only queue commands move its state.

Before finishing each PR, require a single independent fresh-context reviewer on **Opus 5.5 at high effort**. Pin that
model and effort. Supply the executing checkout's root, the PR's exact commit range or bookmark, the acceptance
criteria, the rules that apply, a private findings file and this charter. For changes to tests or fixtures, also supply
the full text of `.agents/test-authoring.md` verbatim.

> Check the PR for correctness (bugs, missed cases, broken invariants and behavior against the acceptance criteria),
> design (fit with the codebase and goal, and whether a simpler design would do) and idiomatic use of each language.
> Write findings to the named file, most severe first. For each, give the file, quote the code, explain what's wrong and
> suggest the smallest fix. Change nothing else and touch no version-control state.

Address the findings before moving on. This gate is separate from the required spec reviews.

The goal is met when the open PRs together meet the acceptance criteria and latest Decisions and each has passed its
gate. Then complete the whole-stack spec review and delivery under steps 11 and 12, including the report and close. The
release note is for release curation only.

## Spec compliance

Plan-time routing covered the reader, its module INTERNALS, TODO.md, the changelog fragment directory and the drift
guide and case, plus `--part harness-claude`, `--part session-status-row` and `--part agent-integration`.

### Must honor

- R-SMCM7, R-F64VS — Preserve the confirmed first-class harness decision.
- R-QDBET, R-48XTJ — Keep the decision in the Rust per-kind reader.
- R-K29Q0 — Anchor on vendor content and layout.
- R-WA0GF — Retain the spinner-shaped reply allowance.
- R-B2YZD — Waiting takes precedence and recognized overlays give no new state.
- R-R1C0V, R-H5DBS — Preserve Claude trust recognition and keep title reading Codex-only.
- R-A47QM — Retain existing captures and exercise their emulator replay.
- R-X67KB, R-HSP22, R-J5SR4 — Fix demonstrated first-class gaps within heuristic detection and the supported window.
- R-9PXZ6, R-H041Z — Read recognized work, rest and dialogs directly. Fall back only for unknown screens.
- R-GK71Z, R-4MQ7F — Keep status separate from lifecycle and ordinary input.
- R-6Z7RJ, R-JWP00, R-5AZYG, R-76E2N — Preserve dormant prompt rules and ungated typing.
- R-ESV8A, R-C7QWK, R-JWRWJ — Preserve dialog handling for the silent-hook clock.
- R-NDD3T, R-2FVZK — Use active work, pending question and rest in their existing senses, with recognized evidence after
  restart.
- R-4WQD3, R-8V78A — Idle redraws never date activity or advance unseen.
- R-ECBZT, R-3N5WK — Keep detected questions and the helm's blocked mark independent.
- R-A5AER, R-RH97X, R-FZ2CQ — Select the reader by agent kind, including a declared command.
- R-4ANQM, R-ZHVGQ, R-2AHS7 — Leave Restart's working check and recheck intact.
- R-CRBR1, R-B9YFG — Preserve the CLI's corresponding restart guards.
- R-5SAXR, R-A6A1B, R-3CS6X, R-E7RV8, R-5TEBF — Preserve turn-finished sound, mute and waiting semantics.
- R-PEF8B, R-R4BC1, R-3RSJY — Keep nested-report rejection and Claude hook behavior.
- R-N9F0B, R-DRWQE, R-ZF624 — Use the sampler's existing caught-up screen text.
- R-MQYER — Keep hints on status change.
- R-A2BX8 — Preserve what running sessions hand back.
- R-F3C0Y — Never read or watch Claude's transcript to infer status.
- R-973R7, R-HNZ2V — Keep status words and colors, including idle seen/unseen, and pulse only the running dot.
- R-ZXCRA, R-F0H4X, R-12H9H — Blocked means waiting for display, grouping and filters. Lifecycle uses raw status.
- R-Y8AEH, R-FRZG9 — Keep Activity grouping and mute rules separate from last-active age.
- R-PR742 — Preserve cached status on provisional replies and replace it on a definite answer.
- R-E37RX, R-Q4M6Z — Use periodic emulator text samples off the attach and input paths.
- R-BDDCN — Apply the stored reading only below error and terminal-death evidence.
- R-XBHY2 — Keep three quiet comparisons for the generic reader.
- R-GPJJR — A recognized idle prompt gives fresh evidence on the first sample after reload.
- R-8XQ6X, R-R1Z4Y, R-MENA7 — The ticker dates recognized work and transitions to Waiting, never idle or the baseline.
- R-YV3H2, R-89R2Z — Advance work start on transitions into work or waiting between informative readings of one run.

### Must change

Edit both rules in `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` in the fix PR. The request identifies the
stale announcement as a defect. “In the same position” currently obscures the distinction between that announcement and
timed spinners, which have intervening notices in the working captures. The background example is hand-derived. The
ordinary capture script does not drive the subagent case. Keep the existing enforcement references and add the
regression test to R-SGKRV by its final name. Both edits are internal and require no product decision.

#### R-SGKRV

Current summary and detail

> Claude reads as working from the spinner line above its ruled `❯` input box (shape in detail); compaction and the
> background-wait announcement count too.

> Claude shows a spinner line directly above its ruled `❯` input box for the whole of a turn. Its verb has one or more
> words, followed by an ellipsis and a parenthesized timer that begins with an ASCII digit. The exact prefix
> `running Stop hook · ` may precede that digit; the glyph, nonempty verb, composer and proximity requirements still
> apply. Compaction (`Compacting conversation… (1m 3s)`) counts as working. Finished-turn prose without the ellipsis
> stays idle. Claude's explicit `Waiting for N background … to finish` announcement in the same position also means the
> turn is still working, while footer hints and a listed task without that announcement stay idle.

Required summary and detail

> Claude reads as working from a timed spinner (including compaction and Stop hook forms, shape in detail) among the six
> nonblank lines above its ruled `❯` input box, or a background-wait announcement on the last nonblank line before the
> box.

> Notices can separate a timed spinner from the current box's top rule. Look up to six nonblank rows above it. After the
> glyph, the spinner has a nonempty verb of one or more words, an ellipsis and a parenthesized timer beginning with an
> ASCII digit, optionally preceded by the exact prefix `running Stop hook · `. Compaction
> (`Compacting conversation… (1m 3s)`) counts too. Finished-turn prose without the ellipsis stays idle.
>
> Claude can leave `Waiting for N background … to finish` in the transcript after a turn ends. Count that announcement
> as work only on the last nonblank row before the current box's top rule. A listed task or footer hint alone stays
> idle.

#### R-554ZY

Current summary and exception (keep the capture procedure reference)

> The dedicated readers' rules are held to real screens captured from the vendors' current releases, except three newer
> layouts held only to hand-written screens until the next re-capture (accepted gap in detail).

> Accepted gap until the next re-capture: three layouts that live drift runs saw are covered only by unit tests on
> hand-written screens built from what the run showed, because the captures predate them. They are Claude Code 2.1.341's
> model-picker footer (R-B2YZD), Codex 0.175.0's trust footer with `^c quit`, and Antigravity 1.5.27's model and effort
> on their own row below the trust menu (both R-PQ813). Re-capturing the screens closes the gap.

Required summary and detail

> The dedicated readers' rules are held to real screens captured from the vendors' current releases, except four layouts
> seen in drift runs and held to hand-written screens until each layout is captured (accepted gap in detail).

> The captures predate four layouts. Until a capture covers each one, its unit test uses a screen reconstructed from the
> live drift run. Claude Code 2.1.341 showed a new model-picker footer (R-B2YZD) and a finished turn with the old
> background wait still above the reply and turn-end line (R-SGKRV). Codex 0.175.0 showed a trust footer with `^c quit`,
> and Antigravity 1.5.27 showed model and effort on their own row below the trust menu (both R-PQ813).

### Concern checks

- R-3BX7G — No. Existing Idle and Running values and wire semantics.
- R-6D400 — No. No host protocol, tag, replay, negotiation, snapshot or checkpoint change.
- R-RDJKN — No. No site or feedback change.
- R-ZM4W8 — No. Existing classification drives the same stored activity semantics. No default or format change.
- R-QMPWJ — No. The path triggered this check. Running sessions retain every path and argument under R-A2BX8 in
  `SHARED/running-sessions.md`. Preserve the timed spinner reading when Claude shows a tmux hint in a terminal started
  before the upgrade.
- R-C5698 — No. A draft fragment changes no payload, layout or publication.
- Older/newer components and fixture formats — No change. Same reading vocabulary and no format goldens touched.
- Restart survival and sessions across updates — No change. The next recognized sample resolves the status as usual.
- Installer, updater, Mac bundle and release site — No change.
- Taught CLI or terminal contents — No change. Reading output changes no bytes seen by the agent.
- Outbound connection, credential flow, trust decision or destructive action — None added. Restart still consumes
  working status, so the corrected Idle may avoid a confirmation.
- Per-harness or provider branch outside the map — No. The map in agent_kind/mod.rs names screen_reader.rs.

The review noted an existing discrepancy between R-5T2HF's description of last activity and R-4WQD3 and R-R1Z4Y on which
samples date it. The classification fix does not depend on resolving that discrepancy. Leave timestamp rules and code
alone.

Run the independent spec reviews in `plans/.agents/executing.md`, “Executing one plan”, steps 8 and 11, before pushing
the spec edits and again on the complete stack. Resolve findings and repeat incomplete reviews. Block per step 10 on any
unlisted rule change that needs maintainer approval unless covered by a later decision.

## Release note

No release note needed.
