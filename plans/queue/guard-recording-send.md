# Keep a double-click on Continue from sending unfinished speech

## Settled goal

- **Keep a double-click on Continue from sending unfinished speech.** Ignore the second click on live Send while opening
  the microphone or listening, including when layout moves it under Continue. Accept a deliberate first click
  immediately. Apply the same guard to adjacent Cancel if it can bounce back. From plan
  `dictation-kept-recording-follow-ups`.

## Implementation and acceptance

Start in `crates/gui/farhelm-gui/src/voice/overlay.rs`, `crates/gui/farhelm-gui/src/session_pane/tests.rs`.

1. Apply the same `first_click_only(true)` used for kept controls to the live Send and Cancel buttons. Both share the
   replacement row while opening and listening, so either can move under the pointer. Guard the receiving control. Leave
   keyboard and accessibility activation intact. Add no delay, shared timer or microphone state.
2. Use the existing kept-recording fixture and repeated-click helper after Continue, including a layout where the
   controls move. Exercise both live states and both buttons. Assert capture continues with the earlier take intact, no
   close, upload or discard. A fresh first click still acts immediately under existing readiness rules. Check combined
   audio on Send and rollback of only the added take on Cancel. Retain the kept-control and notice tests.
3. In the same PR make the rule edits below, link the regression and record the superseded accepted case in history.

## Run and resume

First verify that the checkout the executing session runs in is Farhelm. Use the nearest Git worktree or jj workspace (a
Git file counts), with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop without writing,
including the log. Never try an enclosing checkout. Use paths relative to that root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim read the fresh goal and Decisions. Resolve `plan/guard-recording-send` with
`cargo xtask records path plan/guard-recording-send` and invoke `agent-resumeable` with the resolved path to its
`log.md`. Start fresh only if absent. Otherwise read it all and reconcile notes, actual work, open PRs and Decisions
before resuming. Follow steps 5–7 including the independent check of where this stands. Keep handoff material in the
record's `notes/` and follow `plans/.agents/outside-files.md`, “When records are pushed”.

No-workhorse mode is explicit. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate your own work to a weaker model or lower effort. Consider same-model, same-effort
parallel work if it helps, in separate workspaces for writers. Own integration and all PRs. Exempt the required resume
check, cold reads of blocks and reports, spec and user-facing text reviews under `plans/AGENTS.md`, “Sub-agents this
file requires”, and the gates below. Launch natively or use `scode-harness-shellout` when unavailable natively. Keep the
specified models and efforts.

### Resource watchdog

Immediately after log setup, before any delegation, follow `scode-build-goal`, “What the goal file must contain”,
Resource watchdog in full. Resolve that skill's `scripts/watchdog` with realpath. Use
`farhelm-plan-guard-recording-send-watchdog.json` in the parent directory of the executing checkout, outside the record.
Reconcile and stop the previous owned monitors by recorded handles or verified sampler pid before starting your own. Log
handles, paths, delivery method and running state for handoff.

Verify each session on disposable status files at five seconds with synthetic alert, killed sampler exit and stall after
two samples (STALE within two intervals of the miss). Stop the probes. Arm observe before sample, then check. Use paired
30-minute Claude Code Monitors, rearming together on expiry. In interactive Codex use separate
skillette-codex-wake-on-exit runs with observe `--exit-on-event`, acknowledge and rearm on events. Ignore unrelated
callbacks. For exec, unavailable callbacks or failed verification log the fallback and use a background sampler with
boundary checks. Without Deno pause launches.

Sample every 60 seconds with a `--path` each for checkout, home, system temporary directory, status directory and
session scratch, restarting to add worktrees or builds on other filesystems. Use default disk and memory thresholds
including cgroups. Run `check --status <file>` before every workload launch and at returns, PR boundaries and handoffs.
On ALERT, WORSE, stale, exit, read failure or failed check pause launches. Reclaim only owned disposable output or stop
responsible owned work. Inspect missed alerts, stop hung samplers before restarting and restore monitoring. Log
persistent failure as a blocker and retry only at a natural boundary. Resume only on passing check. Stop owned monitors
at step 12.

## Scope and delivery

The outline proposes the smallest change. The TODO and later Decisions settle behavior. Before substantial departure or
another round of repeated repairs get a fresh review at your model and effort. Supply request, decisions, outline, diff,
proposed change, why needed and simpler alternative ruled out. Bound delegates to the outline and have them report
unexpected dependencies and unfinished checks before building anything extra. Use this charter.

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

Never ask in conversation, even to offer an option. Decide routine forks and log consequential choices and alternatives
as DECISION. Continue independent work. If scope, a weaker guarantee or missing approval needs the maintainer, follow
step 10 including cold read and queue block. Put caveats and possible follow-ups in the report.

Aim for one small PR. Use `jjstack` for a linear stack of draft PRs on step 6's `main@origin` base, resuming only this
plan's own open PRs. No mid-run or pre-delivery rebase. Use `plan/guard-recording-send/<nn>-<short-name>`. Restructure
corrections into the owning PR including on resume. Before every bookmark push verify the claim with `queue status` and
push records per step 9. Never mark ready or merge. Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments”
and “Tests and validation”, including targeted recorded checks. Keep this release answer intact. Remove the quoted
TODO.md entry in the last code PR and remove any open `review_feedback_queue/` item explicitly fixed in the PR fixing it
under its own rules. Leave `plans/` to the queue script. Leave website docs pages and `scripts/docs-shots/` alone.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Give the runtime
checkout root, range or bookmark, goal, a private findings file and the full test-authoring checklist verbatim for test
changes. Review correctness, bugs, missed cases, invariants and acceptance, design fit, simpler options and idiomatic
code. Report most severe first with file, quoted code, problem and smallest fix. Write only findings and touch no VCS
state. Resolve findings before proceeding. Done when every required draft PR exists, passes its gate and together they
meet the goal and latest Decisions. Report and delivery follow as closing steps.

## Spec compliance

### Must honor

- R-CEG08 preserves normal pointer, keyboard and accessible activation.
- R-EF4P7 and R-PPJJJ keep live controls and microphone continuation.
- R-2P4J5 limits what continuation Cancel discards.
- R-MC1DX preserves normal Send and timeout behavior.
- R-SMCM7, R-F64VS, R-4DGJ9 — record the specific override and reconcile the two rules.
- R-569FE, R-KJ5VF, R-765KA — consistent accident protection on both surfaces with ordinary input exceptions.
- R-8E0C9, R-RXA7R — ordinary later clicks still count as moving on. Window activation stays separate.
- R-G9KB0, R-5NHH8, R-YT23K — respect presented targets and the explicit guard even on early input.
- R-NJES0, R-4J7VJ — shared activation, no duplicate key click, accessible controls and help.
- R-6VHWT, R-Y35VV, R-REG31 — preserve dictation shortcuts and Escape.
- R-22S1P, R-AM9XZ — cancellation restores the earlier take, preserve deadlines and activity.
- R-37E83, R-06NS4 — retain existing recording ownership and saved audio.
- R-D30DP, R-27FD6 — send only on intent and preserve both delivery paths.
- R-0Y33Y, R-8XZ82, R-46MDH — keep pane attention independent of activation.
- R-1CA9Z, R-F8C4B, R-8MRC4 — reuse Button with no private clock.
- R-T2TN6, R-N05K3, R-T7BJX, R-HSMRA, R-RQX27, R-VE9DD — deterministic GUI tests on presented frames, real text if
  relying on text layout.
- R-QA2VK — preserve the capture-phase ring update.

### Must change

The TODO explicitly closes the accepted Continue gap. Apply these local replacements in the controls PR.

- R-3J7J9 in `CONTRACT/voice-dictation.md`. After “A kept recording is never sent unasked.” add to the summary “Later
  clicks of a double-click cannot operate kept Discard, Continue or Send, or live Send or Cancel while opening the
  microphone or listening.” In detail replace “After Continue, though, the live recording's own controls take the bar's
  place, and a later click that lands on their Send sends the recording (accepted).” with “While opening the microphone
  or listening, live Send and Cancel ignore later clicks of a double-click, including after Continue. A fresh first
  click acts immediately.”
- R-6V6DF in `CONTRACT/keyboard-focus.md`. Replace “press no Discard, Continue or Send on a kept recording's bar or
  notice (R-3J7J9)” with “press no Discard, Continue or Send on a kept recording's bar or notice and no live Send or
  Cancel while opening the microphone or listening (R-3J7J9)”. Keep later clicks counting as moving on.

### Concern checks

All six root triggers are negative. This GUI change leaves helm and supervisor messages (R-3BX7G), host handshakes and
replay (R-6D400), site and feedback traffic (R-RDJKN), formats, defaults and restart durability (R-ZM4W8), running
sessions and resumed conversations across upgrades (R-QMPWJ), and installation, updates, bundle and publication
(R-C5698) unchanged. No compatibility fixture, agent CLI or terminal contract changes. No new connection, credential,
trust decision, destructive action or per-provider or per-harness branch. The guard suppresses accidental activation
only. Recording storage and delivery stay unchanged.

Run `scripts/spec-for` on actual paths and affected parts before editing and follow the routed rules. Check the
resulting spec tree. At `plans/.agents/executing.md`, “Executing one plan”, step 11, run the fresh whole-stack spec
review once from the step 6 base to tip, including all shards, then the required wording review if applicable. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”, to all corrections. Verified local text and spec corrections
do not restart code review, scope reassessment or unaffected runtime checks. Block at step 10 for an unlisted rule
change requiring the maintainer unless Decisions cover it.

## Release note

No release note now; ask during the release.
