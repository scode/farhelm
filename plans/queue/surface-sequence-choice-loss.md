# Reveal looser permissions before a template sequence launches

## Settled goal

- **Reveal looser permissions before a template sequence launches.** Open New before dispatch when the sequence loosens
  an earlier template's permission. Visibly report dropped model, effort or approval choices even on a direct launch.
  Preserve explicit field precedence and built-in starting defaults. From plan `launcher-and-template-form-polish`.

## Implementation and acceptance

Start in `crates/gui/farhelm-gui/src/templates/apply.rs`, `crates/gui/farhelm-gui/src/launcher/view.rs`,
`crates/gui/farhelm-gui/src/launcher/draft.rs`, `crates/gui/farhelm-gui/src/templates/apply_tests.rs`,
`crates/gui/farhelm-gui/src/templates/dispatch.rs`, `crates/gui/farhelm-gui/src/templates/dispatch_tests.rs`,
`crates/gui/farhelm-gui/src/launcher/view/escalation.rs`, `crates/gui/farhelm-gui/src/notices.rs`,
`crates/gui/farhelm-gui/src/main_view.rs`, `crates/gui/farhelm-gui/src/main_view_tests.rs`.

1. Keep the existing all-or-nothing fold and hand-edit replay. For direct sequences only, extend the local edit
   accounting so choices from separate earlier templates survive for comparison. Report only automatic losses still
   present at the end. Explicit replacement, intentional clearing and restoration cancel a loss. Reuse
   `template_batch_notice` and the danger comparator. Keep the intrinsic pre-batch snapshot separate for Undo. Do not
   persist provenance.
2. Apply the direct comparison below once after replay. Reuse the red banner with both modes and correct switch,
   sequence or reset reason. Carry the result through dispatch and prepared state. For escalation reveal the composed
   New form before submission and wait for a fresh Launch. Dismiss keeps the draft and never launches. Undo restores the
   whole intrinsic starting draft. Identify a parked form as awaiting review, without claiming a refusal. Preserve
   moved-on handling, starting the banner lifetime when revealed. Keep incomplete hints only for incomplete results.
3. For other losses keep eligible launches direct. Show the net loss even if the form never draws, through one
   accessible window notice at application, without claiming success or watching replies. If revealing the form use its
   visible notice instead, including a visible explanation where the Agent tab would hide it. Omit permission text
   already covered by red. Preserve final Command's separate YOLO rules. Leave ordinary visible batch comparisons and
   single shortcuts alone.
4. Test explicit Guarded then an automatic YOLO switch, earlier agent defaults, null resets, intervening shells,
   explicit final mode, later restoration and final Command. Verify zero dispatch until a fresh press, Undo, parked
   reveal past eight seconds, intrinsic host, folder and choices despite history, and a successful unseen launch with
   dropped model, effort or approval visibly reported. Test atomic refusal, ordinary in-launcher replay and unchanged
   consent. Co-change the rules below with replay and dispatch.

## Run and resume

First verify that the checkout the executing session runs in is Farhelm. Use the nearest Git worktree or jj workspace (a
Git file counts), with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop without writing,
including the log. Never try an enclosing checkout. Use paths relative to that root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim read the fresh goal and Decisions. Resolve `plan/surface-sequence-choice-loss` with
`cargo xtask records path plan/surface-sequence-choice-loss` and invoke `agent-resumeable` with the resolved path to its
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
`farhelm-plan-surface-sequence-choice-loss-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile and stop the previous owned monitors by recorded handles or verified sampler pid before starting your
own. Log handles, paths, delivery method and running state for handoff.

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
plan's own open PRs. No mid-run or pre-delivery rebase. Use `plan/surface-sequence-choice-loss/<nn>-<short-name>`.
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

- R-DSP39, R-P14BV, R-94924 and R-2CBD0 keep ordered atomic application and validation.
- R-JAC03, R-CM2KA, R-KQFHG and R-01R5P preserve intrinsic defaults, prefixes and later memory.
- R-GGHZ4, R-8RFZD, R-TBNWK and R-T7TEN preserve explicit precedence, reconciliation and effective permissions.
- R-KANNM, R-12PKE, R-680DB and R-G2CDR keep refusal and moved-on handling.
- R-VBMRS, R-VWK8B, R-188T6, R-V6FWR and R-HQQK0 preserve Undo, generation, timing and focus.
- R-6PA0Z, R-48FS7, R-M97AP and R-PNXHJ preserve neutral shell wording and ordinary notice handling.
- R-TZDNA, R-G9KB0, R-YT23K, R-9RDJC — fresh press on a presented batch.
- R-R6TZG, R-AMCX3 — expose warnings, politely announce each window notice occurrence.
- R-7T8S2, R-J3WHH, R-PTJQY, R-RH01T — normal launch ownership, admission and naming only for unseen starts.
- R-NDFEJ, R-YA7TT, R-TFMRJ, R-8TXJ4, R-5F6PH — keep YOLO confirmation, separate Command and shell semantics.
- R-8E0C9, R-1ZYR9, R-Q8HQG, R-X712X, R-REJTJ — moved-on and incomplete states remain distinct.
- R-FB2G4, R-P2NN2, R-RMC2Y, R-SAH4H — home default, catalog and memory semantics.
- R-JDHR5, R-WZ9QD, R-R7J8W, R-MWZE0 — Undo and reduced motion.
- R-Q9RWS, R-AZKKN — keep shared ordered validation and atomic refusal, including choices without agents.
- R-53JY9, R-TZYXB — reuse hand reconciliation and catalog ownership.
- R-4W7XQ, R-MH24P, R-05AM3, R-MWNX1, R-B94ZK — keep request defaults, switching and remembered choices distinct.
- R-XTVNJ, R-2NW45, R-JY8JV — keep Custom paired with flags and out of remembered permission.
- R-4WMR6, R-YMH1Y — preserve folded and effective Command answers.
- R-M72RW, R-4AVYG — preserve eligibility and dormant registration.
- R-TQZ9Q — distinguish omission, assignment and reset.
- R-43XN2, R-H5QV0, R-1FQYB, R-NHF77, R-33B77 — keep recipe applicability, billing and setup consent.
- R-6J06Y, R-EZK2T — preserve ordinary wake after submission.
- R-KJ5VF, R-0GZCQ, R-569FE, R-BN9KY, R-WSGMQ — consistent controls, actionable failures, accidental-use guards,
  untrusted text and card access.
- R-48XTJ, R-SMCM7, R-F64VS, R-4DGJ9 — exhaustive decision homes and confirmed decisions reconciled.
- R-VBXRE, R-WVAEC, R-BHA7C — ordered edits, command answers, no session provenance.
- R-XTM9M — intrinsic starts, ordinary memory after success.
- R-NJ651, R-22S0V, R-ATB8Q, R-PRE6K, R-ESBSE, R-Y78T9 — eligibility, waiting form, fresh press, selection, naming and
  focus.
- R-KRCHY, R-98DHP, R-53A55, R-BFYED, R-P2C21, R-RRFDG, R-6PJ1J, R-1QBY8 — unchanged effective choices and consent.
- R-5EZHH — observe the shared fold, including null resets and model ownership.
- R-9H90D, R-VYHXV, R-GZH60, R-RTA1T, R-FW585, R-XENXN, R-QR5S8, R-2ZPSB — preserve dispatch, hints, admission and
  refusal.
- R-35JH4, R-J71VR, R-895Y0, R-51X61 — notices and late results respect focus.
- R-R29H5, R-5EKBR, R-2HHWP, R-S3PJN, R-7KPFS, R-N9C6S — banner motion, deadlines and safe text.
- R-QH23V, R-Z9SJZ, R-4BWJH — keep agent choices, Custom risk and Pi's sole mode.
- R-BJAP4 — shells can be selected but have no agent options.
- R-Z3TQ4 — preserve Command's independent declaration without inference.
- R-C4JRZ — keep loaded prompt locks across presentation and Undo.
- R-VQ08N — one intended create.
- R-EZ7S8, R-RY0KN — keep plain template refusals, launch alerts and late outcomes distinct.
- R-XCQ5R, R-P8CTX, R-5BEXS — keep setup checks and bind answers to what was presented.
- R-4VP47 — atomic hand edits, catalog wait, no provenance.
- R-GGZXH, R-65SFS, R-N4N6K, R-BCYZQ, R-QJB3P — choices, memory and consent.
- R-FD7CR, R-V5WP6 — fresh action, focus, timing and notice text.

- R-XWHTV, R-04NHW, R-6BFEX, R-7G3WV — preserve held values and replay order.
- R-MNKMN, R-Y8VWY — leave agent-specific choices intact.
- R-8X97J, R-XH3G1, R-2FHV4, R-97RXT — preserve intrinsic destination and previews.
- R-QC80N, R-2TKVM, R-S4VRW, R-66PF9, R-0QTCA, R-B589R, R-9356G, R-84SW3 — keep origin-specific admission and return to
  Sessions.
- R-84YN8 — preserve existing launcher presentation.
- R-QSX65, R-V4P1S, R-JEQ5E, R-07RYQ, R-XTSRJ, R-J76YW — preserve focus on reveal, escape names and respect reset.
- R-KD04V, R-YPHS5, R-169ME, R-QXVGM, R-TS3VJ — keep presented-frame guards and warning colors.
- R-T2TN6, R-F8C4B, R-T7BJX, R-HSMRA, R-RQX27 — use existing GUI test owners and scheduling.

### Must change

The TODO settles the visible loss report and the pause on escalation. The maintainer confirmed the comparison rule below
(R-5RZZ4, R-2456G, R-KP0KP) on 2026-12-27. Put these edits in the replay and dispatch PR, align summary and detail and
record the confirmed comparison and source under the affected IDs in root, templates and launcher spec histories. Retain
all other exceptions, consent, timing and accessibility rules.

- R-5RZZ4 in `CONTRACT/launch-agent-options.md`. In the summary replace “never a direct permission choice or a final
  mode a template names explicitly” with “never a direct permission choice. A named template mode suppresses the warning
  only if named on or after the last agent switch with no subsequent default reset”. Limit “from before the template or
  batch” to ordinary application. Add to the summary and detail “For a sequence outside the launcher ending on an agent,
  compare the final automatic mode with every earlier effective agent permission after each successfully applied
  template, including a selected agent's default. Skip shells and the unchosen starting default. Warn once, naming the
  most recent earlier mode in a safer group. Only an explicit mode at or after the last switch without a later default
  reset suppresses this warning.” An explicit intervening YOLO does not erase Guarded if a subsequent switch produces
  automatic YOLO. Preserve refusal of a permission without an agent under R-Q9RWS, including the existing model
  inference rule.
- R-2456G there. Replace “the shown permission” with “the shown permission or an earlier permission in a direct sequence
  under R-5RZZ4”. Add “For that sequence, reveal the composed New form with the warning before submission and require a
  fresh Launch after it appears. Undo restores the whole pre-sequence draft.”
- R-KP0KP in `CONTRACT/templates-quick-launch.md`. Replace “Enter applies the queued templates in order and launches
  like quick launch” with “Enter applies the queued templates in order. Outside the launcher they launch like quick
  launch unless R-2456G requires New and a fresh Launch. Show surviving automatic losses of model, effort or approval
  choices even when New never appears.” Keep the inside-launcher exception.
- R-W7W3F there. Replace “The same rule applies to launching a combined sequence directly.” and “The same rule decides
  whether a template or a combined sequence can launch directly.” with “The same completeness test applies to a combined
  sequence. A complete sequence can still require New under R-KP0KP.” This follows from the pause.
- R-4XYRN in `crates/gui/farhelm-gui/src/templates/INTERNALS.md`. Qualify “with the draft before the batch” and “Later
  edits that switch to the Command tab keep the earlier Agent-tab snapshot.” with “These comparisons apply in a visible
  launcher. Outside it, only a sequence ending on an agent compares permissions under R-5RZZ4. Undo always restores the
  pre-batch draft.”
- R-AFV1Z there. Replace “`stacked_quick_launch_eligible` decides whether” with “An escalating direct sequence reveals
  New before submission, waiting behind the launch notice if necessary. Start the warning when shown. Otherwise
  `stacked_quick_launch_eligible` decides whether”. In detail repeat the exception and replace “A coarse fold” with
  “Otherwise a coarse fold”.
- R-T0FGA in `crates/gui/farhelm-gui/src/launcher/INTERNALS.md`. Replace “a template batch compares only the agents it
  starts and ends on (R-4XYRN)” with “a visible batch compares its starting and ending agents. A direct sequence uses
  R-5RZZ4, skipping shell comparison points (R-4XYRN).” Limit the detail's “only the agents before the batch and after
  its last switch or default-permission reset are compared” to visible batches.
- R-N3XR3 in `crates/gui/farhelm-gui/src/templates/INTERNALS.md` follows directly from the TODO. Qualify “before the
  batch and after it” with “For direct sequences, include surviving automatic losses of earlier templates' choices once.
  Show them on the visible form even on Command, or in a window notice at application if starting unseen.” After “where
  the notice waits with the Agent draft” add “except that a direct sequence shows the loss on the visible form even on
  Command, or in a window notice at application if starting unseen”. Keep explicit choices, intentional clears and
  restoration out of the report.

### Concern checks

All six root triggers are negative. This GUI change leaves helm and supervisor messages (R-3BX7G), host handshakes and
replay (R-6D400), site and feedback traffic (R-RDJKN), formats, defaults and restart durability (R-ZM4W8), running
sessions and resumed conversations across upgrades (R-QMPWJ), and installation, updates, bundle and publication
(R-C5698) unchanged. No compatibility fixture, agent CLI or terminal contract changes. No new connection, credential,
trust decision, destructive action or per-provider or per-harness branch. The existing launch-agent-options and
templates-quick-launch contracts govern warning and admission. The proposal changes the comparison for disclosure only.

Run `scripts/spec-for` on actual paths and affected parts before editing and follow the routed rules. Check the
resulting spec tree. At `plans/.agents/executing.md`, “Executing one plan”, step 11, run the fresh whole-stack spec
review once from the step 6 base to tip, including all shards, then the required wording review if applicable. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”, to all corrections. Verified local text and spec corrections
do not restart code review, scope reassessment or unaffected runtime checks. Block at step 10 for an unlisted rule
change requiring the maintainer unless Decisions cover it.

## Release note

No release note needed.
