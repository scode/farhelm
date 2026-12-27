# Keep approval focus return off immediate Discard actions

## Settled goal

- **Keep approval focus return off immediate Discard actions.** Mark kept recording Discard in the bar and banners and
  unsaved-changes Discard buttons by effect independent of color. Align the internal Settings example in R-XY93X. Limit
  this to existing safe returns under R-EN4P4. From plan `approval-card-focus-and-shortcut`.

## Implementation and acceptance

Start in `crates/gui/farhelm-gui/src/components/button.rs`, `crates/gui/farhelm-gui/src/voice/overlay.rs`,
`crates/gui/farhelm-gui/src/voice/notice.rs`, `crates/gui/farhelm-gui/src/focus.rs`,
`crates/gui/farhelm-gui/src/settings/editing.rs`, `crates/gui/farhelm-gui/src/prompt.rs`,
`crates/gui/farhelm-gui/src/layers_tests.rs`, `crates/gui/farhelm-gui/src/settings/custom_agents.rs`,
`crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs`, `crates/gui/farhelm-gui/src/templates/dialog.rs`,
`crates/gui/farhelm-gui/src/hosts/settings.rs`, `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs`,
`crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs`.

1. At button focus registration combine the existing danger tier with an explicit mark for immediate Discard. Carry it
   through prompt Answer and banner restyling. Keep the question-wide danger flag for Mac Tab separate. Do not infer
   effect from translated text or change styling.
2. Mark kept recording Discard in the bar and every notice branch. Cover ordinary Settings footer and close question,
   custom agent footer, recipe and template leave questions, host settings including credentials and tunnels. Preserve
   already-dangerous controls. Keep Hide notice, live Cancel, Save, Keep editing and value-only options distinct.
3. Reuse `return_from_card` unchanged in scope. Check Escape and card loss without handoff from real controls. Return to
   Keep editing in the unsaved question, a safe control in a layer or home on the page. Test banner styling, safe prior
   controls, intact drafts and audio and deliberate Discard. Preserve ordinary close, initial focus and Tab order. Do
   not decide new returns after closing a layer opened from a card. Update the classification example with the
   implementation.

## Run and resume

First verify that the checkout the executing session runs in is Farhelm. Use the nearest Git worktree or jj workspace (a
Git file counts), with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop without writing,
including the log. Never try an enclosing checkout. Use paths relative to that root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim read the fresh goal and Decisions. Resolve `plan/skip-discard-on-card-return` with
`cargo xtask records path plan/skip-discard-on-card-return` and invoke `agent-resumeable` with the resolved path to its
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
`farhelm-plan-skip-discard-on-card-return-watchdog.json` in the parent directory of the executing checkout, outside the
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
plan's own open PRs. No mid-run or pre-delivery rebase. Use `plan/skip-discard-on-card-return/<nn>-<short-name>`.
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

- R-EN4P4, R-P1QYF and R-613A0 define existing safe returns and handoff.
- R-BTVHC and R-RW94D govern safe fallback and named replacements.
- R-DK175 governs ordinary dismissal.
- R-HHRNV keeps question traversal separate from return safety.
- R-3J7J9, R-6V6DF and R-45WFZ preserve intentional activation and repeat guards.
- R-2JC9M, R-NS0X3, R-7HPJ6, R-H6N07 and R-W310D preserve editing and discard behavior.
- R-1CA9Z, R-F8C4B, R-J71VR, R-GTEKC, R-2JEE1 — keep focus, buttons and prompts with their owners.
- R-54J4H, R-1AA63, R-X7RG1 — preserve card entry, handoff and safe returns.
- R-70PPJ, R-JM7S7 — preserve Cancel and safe replacement priority.
- R-60DWB, R-KR9GC, R-XBPQ5, R-1Q5TH, R-DBKX9 — preserve ordinary recovery, confinement and dismissal.
- R-MC09V, R-QBE86, R-0G28N, R-YNKQ8, R-4PAGG — preserve traversal, answer order and initial focus.
- R-SWD0C, R-M97AP — preserve button and banner styling.
- R-2P4J5 — preserve recording controls and deliberate discard.
- R-9K1CK, R-REG31, R-TJPYT, R-B6QNX, R-CEG08 — preserve press guards.
- R-G9KB0, R-CYFE7, R-2743Q, R-FNTWK, R-VJ0D4 — preserve draft targets and answer effects.
- R-TTVXZ, R-XRPMG, R-1AB5B — preserve editor departure behavior.
- R-T2TN6, R-T7BJX, R-9CBSD, R-RQX27, R-8GH0R — use real in-process controls and check focus after presentation.
- R-KJ5VF — keeps the two ways of discarding one recording consistent.
- R-569FE — covers plausible accidental activation.
- R-WSGMQ — keeps the card shortcut and Escape usable without losing a draft.
- R-6DGH0 — preserves the approval answer pause and repeat guard.
- R-FDMZZ — keeps all three host settings footers.
- R-48RSY — preserves host drafts and normal section traversal.
- R-G8CKR — keeps the existing section availability.
- R-MQYRV — keeps checkout changes behind Save.
- R-35CEX — leaves tunnel changes behind Save.
- R-WTKZZ — leaves credential choices behind Save.
- R-S0XCJ — keeps page recovery at home.
- R-Y35VV — leaves kept recordings passive.
- R-RPNXY — keeps a fresh second Escape distinct from repeats.
- R-FSJA7 — retains the dialog and card Tab boundary.
- R-YNWCW — keeps approval controls reachable above ordinary dialogs.
- R-C6Q1P — gives the page its existing home.
- R-2805S — layering, fallback and dismissal.
- R-2J825 — recording lifetime and deliberate activation.

### Must change

R-XY93X in `crates/gui/farhelm-gui/src/components/CONTRACT.md` follows directly from the TODO. In the button PR replace
the summary “Danger-tier buttons and danger menu items register as destructive with the focus coordinator, so safe focus
return from an approval card never lands on them.” with “Danger-tier buttons, danger menu items and Discard buttons that
throw away a kept recording or unsaved edits register as destructive for focus return from an approval card (R-EN4P4),
regardless of how Discard is styled.”

Replace “An answer drawn in another tier, such as Discard in Settings' unsaved-changes question, can get focus back if
the user had put it there.” with “Mark Discard on the kept recording's bar and notices, in a page footer and in an
unsaved-changes question. In Settings the question returns to Keep editing when Discard had focus (R-BTVHC). The mark
leaves the Mac Tab order alone (R-HHRNV).” Keep the radio example.

In the same PR pin R-613A0 in `crates/gui/farhelm-gui/src/voice/CONTRACT.md` because both kept Discard controls
participate in safe return. In `implements_rules` replace `"R-6V6DF","R-E29QB"` with `"R-6V6DF","R-613A0","R-E29QB"`. No
rule text changes for this pin.

In that PR also align the R-EN4P4 summary in `crates/gui/farhelm-gui/src/layers/CONTRACT.md` with its existing detail.
Replace “When Escape leaves the cards or a focused card control goes away without focus moving to another card
(R-613A0),” with “When Escape leaves the cards, a focused card control goes away without focus moving to another card
(R-613A0), or a layer opened from a focused card control closes after that card has gone,”. In detail replace “or a
layer opened from one closes after that card has gone” with “or a layer opened from a focused card control closes after
that card has gone” (R-S0XCJ and R-RW94D). This documents the existing case only. Leave R-DK175 and dismissal logic
untouched.

### Concern checks

All six root triggers are negative. This GUI change leaves helm and supervisor messages (R-3BX7G), host handshakes and
replay (R-6D400), site and feedback traffic (R-RDJKN), formats, defaults and restart durability (R-ZM4W8), running
sessions and resumed conversations across upgrades (R-QMPWJ), and installation, updates, bundle and publication
(R-C5698) unchanged. No compatibility fixture, agent CLI or terminal contract changes. No new connection, credential,
trust decision, destructive action or per-provider or per-harness branch. The existing safe-return exclusion now
recognizes the effect of Discard. No consent or authority changes.

Run `scripts/spec-for` on actual paths and affected parts before editing and follow the routed rules. Check the
resulting spec tree. At `plans/.agents/executing.md`, “Executing one plan”, step 11, run the fresh whole-stack spec
review once from the step 6 base to tip, including all shards, then the required wording review if applicable. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”, to all corrections. Verified local text and spec corrections
do not restart code review, scope reassessment or unaffected runtime checks. Block at step 10 for an unlisted rule
change requiring the maintainer unless Decisions cover it.

## Release note

No release note now; ask during the release.
