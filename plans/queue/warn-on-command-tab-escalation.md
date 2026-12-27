# Warn when launcher search loosens the retained Agent permission

## Settled goal

- **Warn when launcher search loosens the retained Agent permission.** Compare agent and model picks from Command with
  the kept Agent choice. Show the red banner and Undo on escalation under R-2456G. Cover Guarded Codex to YOLO OpenCode
  and update the no-banner tests. From plan `launcher-and-template-form-polish`.

## Implementation and acceptance

Start in `crates/gui/farhelm-gui/src/launcher/draft.rs`, `crates/gui/farhelm-gui/src/launcher/view/search.rs`,
`crates/gui/farhelm-gui/src/launcher/view/escalation.rs`, `crates/gui/farhelm-gui/src/launcher/draft_tests.rs`,
`crates/gui/farhelm-gui/src/launcher/escalation_tests.rs`.

1. In the completed search edit, keep the pre-pick draft even on Command. Remove the old tab restriction on the switch
   comparison. In both catalog and history model handlers preserve Command through the switch snapshot, remove
   suppression and still select Agent for same-agent picks. Use `escalation_since` on the retained Agent choices and the
   final Agent choice for both agent rows and cross-agent model rows. Apply the result once through `follow_escalation`.
   Leave command classification, template replay and search ranking alone.
2. Keep the existing red banner, actual reason, outline, announcement, timing, dismiss and Undo. Restore the original
   tab, command and resume text, Agent choices, editor state and prior notice on Undo. Preserve the normal search focus
   and query rules and invalidate stale launch work as usual.
3. Replace the contrary no-banner expectations. Exercise both row kinds through search from Command with Guarded Codex
   and YOLO OpenCode. Assert both modes, no dispatch, dismiss keeping the switch, and full Undo. Cover equal and safer
   changes, same-agent edits, shell endpoints, passive first-agent defaults, explicit first-agent permission, and direct
   permission picks.

## Run and resume

First verify that the checkout the executing session runs in is Farhelm. Use the nearest Git worktree or jj workspace (a
Git file counts), with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop without writing,
including the log. Never try an enclosing checkout. Use paths relative to that root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim read the fresh goal and Decisions. Resolve `plan/warn-on-command-tab-escalation` with
`cargo xtask records path plan/warn-on-command-tab-escalation` and invoke `agent-resumeable` with the resolved path to
its `log.md`. Start fresh only if absent. Otherwise read it all and reconcile notes, actual work, open PRs and Decisions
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
`farhelm-plan-warn-on-command-tab-escalation-watchdog.json` in the parent directory of the executing checkout, outside
the record. Reconcile and stop the previous owned monitors by recorded handles or verified sampler pid before starting
your own. Log handles, paths, delivery method and running state for handoff.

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
plan's own open PRs. No mid-run or pre-delivery rebase. Use `plan/warn-on-command-tab-escalation/<nn>-<short-name>`.
Restructure corrections into the owning PR including on resume. Before every bookmark push verify the claim with
`queue status` and push records per step 9. Never mark ready or merge. Follow `AGENTS.md`, “Conventional Commits”,
“Changelog fragments” and “Tests and validation”, including targeted recorded checks. Keep this release answer intact.
Remove the quoted TODO.md entry in the last code PR and remove any open `review_feedback_queue/` item explicitly fixed
in the PR fixing it under its own rules. Leave `plans/` to the queue script. Leave website docs pages and
`scripts/docs-shots/` alone.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Give the runtime
checkout root, range or bookmark, goal, a private findings file and the full test-authoring checklist verbatim for test
changes. Review correctness, bugs, missed cases, invariants and acceptance, design fit, simpler options and idiomatic
code. Report most severe first with file, quoted code, problem and smallest fix. Write only findings and touch no VCS
state. Resolve findings before proceeding. Done when every required draft PR exists, passes its gate and together they
meet the goal and latest Decisions. Report and delivery follow as closing steps.

## Spec compliance

### Must honor

- R-RCSSY retains separate tab choices.
- R-17G3N and R-98DHP govern search acceptance and cross-agent picks.
- R-8RFZD clears incompatible choices.
- R-2456G requires the red danger banner and Undo.
- R-5RZZ4 keeps the existing danger order and explicit-choice exceptions.
- R-TBNWK, R-T7TEN and R-T0FGA govern completed switches, effective modes and shell exclusions.
- R-VBMRS, R-JDHR5 and R-VWK8B govern restoration and authority.
- R-188T6, R-V6FWR and R-HQQK0 preserve banner lifetime and focus.
- R-GV6GH, R-6HS4Y — keep both drafts, select Agent even on a same-agent model pick, preserve focus and tab-specific
  actions.
- R-THAT6, R-XCQ5R — preserve model ownership, reconciliation, held-field refusals and hook offers.
- R-WZ9QD, R-GCKJP — restore draft, editors, pending folder state, prompt and source mark without reviving authority.
- R-R6TZG, R-R7J8W — retain notice generation, timing, focus, announcement and motion.
- R-48XTJ, R-KJ5VF — reuse common behavior across entry points and harnesses.
- R-53A55, R-BFYED, R-4W7XQ — keep existing harness defaults.
- R-SBTHP — retain model ownership and past matches.
- R-05AM3, R-KQFHG, R-P2C21 — preserve switch reconciliation including default clearing, prefix and Custom words.
- R-EC8PY — clear the query and keep search focus on acceptance.
- R-EYQVX — keep result scope and tab-specific permissions.
- R-ZVB57, R-9RDJC, R-YPHS5 — keep search and choice-button Enter behavior distinct and prevent repeat launches.
- R-QXVGM, R-R29H5, R-2HHWP, R-5EKBR — retain red styling, movement, deadline and reduced motion.
- R-ZN25R, R-Y0FQK — invalidate stale previews and answers.
- R-569FE — share the switch checks and warning across paths.

### Must change

None. The existing rules already require this behavior.

### Concern checks

All six root triggers are negative. This GUI change leaves helm and supervisor messages (R-3BX7G), host handshakes and
replay (R-6D400), site and feedback traffic (R-RDJKN), formats, defaults and restart durability (R-ZM4W8), running
sessions and resumed conversations across upgrades (R-QMPWJ), and installation, updates, bundle and publication
(R-C5698) unchanged. No compatibility fixture, agent CLI or terminal contract changes. No new connection, credential,
trust decision, destructive action or per-provider or per-harness branch. The warning reflects the existing
launch-agent-options contract. Permission meanings and YOLO consent stay unchanged.

Run `scripts/spec-for` on actual paths and affected parts before editing and follow the routed rules. Check the
resulting spec tree. At `plans/.agents/executing.md`, “Executing one plan”, step 11, run the fresh whole-stack spec
review once from the step 6 base to tip, including all shards, then the required wording review if applicable. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”, to all corrections. Verified local text and spec corrections
do not restart code review, scope reassessment or unaffected runtime checks. Block at step 10 for an unlisted rule
change requiring the maintainer unless Decisions cover it.

## Release note

No release note now; ask during the release.
