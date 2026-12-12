# Use the action shown in settings and launch dialogs

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/visible-control-actions` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Keep trust switches, retry prompts and template actions tied to what the user saw.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

## Stack in execution order

### PR 01 — Workspace trust after a failed save

`trailing-agent-trust-switch-acts-on-unshown-state.md` · Implementation and regression coverage

In an agent’s Settings, press Space to turn trust off while a refused save still looks on. The next save can turn it on
instead. Confirmed in the GUI. Space inverts the newly drawn value before it appears. A refusal clears the busy flag, so
the second save can go through. R-DT3YT and R-TS3VJ favor the visible value, though R-5NHH8 allows some early input.

Ignore the press until the switch shows the value it would change.

**Acceptance criteria**

Use the hook switch’s check for a displayed, available choice. Test Space before and after the reversal appears.

**Approach**

Extend the hook toggle's presented-state guard to agent trust saves.

Start with `crates/gui/farhelm-gui/src/settings/agent_trust.rs`, `crates/gui/farhelm-gui/src/settings.rs`.

### PR 02 — Retrying a refused deletion

`trailing-refused-destructive-answer-enter-resends.md` · Specification only

While Delete sandbox, Delete container or Remove host is busy, backing out with Escape, Close or a backdrop click can
leave Enter ready to retry after a refusal. Confirmed. R-53Q3V and R-8E0C9 deliberately keep focus on the answer after
those presses. The refusal enables it again. R-VMEW7 overstates when Enter dismisses the question.

Keep the existing focus choice and spell out the retry risk.

**Acceptance criteria**

Keep the decided focus rule. Clarify in R-VMEW7 and R-53Q3V why Enter can retry after intervening input and when it
dismisses instead.

**Approach**

Document the current dismissal and retry conditions in place.

Start with `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `CONTRACT/keyboard-focus.md`,
`crates/gui/farhelm-gui/src/prompt.rs`.

### PR 03 — Choose a template without restarting by accident

`trailing-restart-template-enter.md` · Implementation and regression coverage

With a valid edit in Restart with, narrowing the window just as you press Enter on a highlighted template can stop a
working agent. Confirmed. The launcher skips its displayed-choice check only in Restart with. Losing the highlight
submits the edit with the existing stop permission. CONTRACT/sessions-lifecycle.md R-V600X says “The launcher's ordinary
controls, templates, validation and Enter rules apply in restart mode.” R-X617Z makes Enter apply the template.

**Acceptance criteria**

Use the same displayed-choice check as the other modes. Test that only a fresh Enter after the resize can restart.

**Approach**

Extend the launcher's existing presentation guard to Restart with.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- In the GUI launcher manifest add destructive-consent for the warning and guard that Replace with and Restart with
  dispatch.

Start with `crates/gui/farhelm-gui/src/launcher/view/search.rs`, `CONTRACT/sessions-lifecycle.md`,
`CONTRACT/helm-connection.md`, `crates/farhelm-helm/src/sessions.rs`,
`crates/farhelm-supervisor/src/service/core/direct_agents.rs`, `CONTRACT/launcher-composer.md`,
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`.

### PR 04 — Protect saved templates when switching

`trailing-template-delete-after-save.md` · Implementation and regression coverage

Save a template while switching to another and Tab to busy Delete. Enter or Space just as Save finishes can delete the
next template before you see it. Confirmed. Both editors reuse the focused button. The key redraws the new handler
before presentation, so the name check passes. R-NNAQK and R-95N90 require the displayed deletion kind. R-5NHH8
complicates same-kind cases.

Require the name, kind of deletion and enabled button to have appeared together.

**Acceptance criteria**

Require the enabled button, editor, saved name and deletion kind to have appeared together. Test switching, renaming and
repairing after Save without changing focus policy.

**Approach**

Require the shown template and action to match through Save and Delete.

Keep Save and the existing focus rules intact.

Start with `crates/gui/farhelm-gui/src/templates/editor.rs`, `crates/farhelm-helm/src/store.rs`,
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `CONTRACT/templates.md`, `CONTRACT/helm-connection.md`,
`crates/farhelm-helm/src/templates.rs`, `crates/farhelm-helm/src/agent_requests.rs`,
`crates/farhelm-proto/src/launcher.rs`, `crates/gui/farhelm-gui/src/templates/CONTRACT.md`,
`CONTRACT/keyboard-focus.md`, `crates/gui/farhelm-gui/src/templates/dialog.rs`.

### PR 05 — Wait for the corrected Replace action

`trailing-replace-before-repair-shown.md` · Implementation and regression coverage

In Replace with, a template waiting for the model list can repair an invalid draft just before a press on the
unavailable button. The session can be replaced before you see the change. Confirmed. The button accepts presses to
explain refusals. It remembers only the source warning and rebuilds the launch from current choices. A Bash template
needs no YOLO question. R-XRNS6 protects Replace with.

Show the new settings and enabled action before accepting a press.

**Acceptance criteria**

Bind clicks and keys to the displayed availability and applied template. Test delayed repair and preserve deliberate
Enter on a choice button under R-YPHS5.

**Approach**

Reuse displayed choice checks after repair, covering pointer and keyboard.

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- In the GUI launcher manifest add destructive-consent for the warning and guard that Replace with and Restart with
  dispatch.

Start with `crates/gui/farhelm-gui/src/launcher/view.rs`, `crates/farhelm-helm/src/sessions.rs`,
`crates/farhelm-proto/src/launcher.rs`, `crates/farhelm-helm/src/yolo_guard.rs`,
`crates/gui/farhelm-gui/src/templates.rs`, `CONTRACT/helm-connection.md`,
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `CONTRACT/launcher-composer.md`, `CONTRACT/templates-quick-launch.md`,
`CONTRACT/sessions-lifecycle.md`, `CONTRACT/sessions-delete.md`, `CONTRACT/harness-shells.md`.

### Validation

For each code change, verify the reported failure and a neighboring valid action with focused regression coverage. Reuse
existing tests where they demonstrate the behavior. The paths above identify evidence, not mandatory edits. Choose
checks per root AGENTS.md, “Tests and validation”, `.agents/validation.md` and `.agents/test-evidence.md`.

For specification-only outcomes, change only the specification and outcome bookkeeping. Check wording against the
existing implementation and related rules. Verify formatting and run `python3 -B scripts/spec-for check`. Skip runtime
tests for these PRs. Block if the decision would require a behavior change.

## Scope changes and blocking

For every code fix in this stack, if execution reveals significant complexity the plan didn’t anticipate, block this
plan through `queue block`. Name the affected outcome, the requirement causing the complexity, why the simpler approach
fails and what decision is needed. Continue the drain with other eligible plans. Judge actual complexity. There is no
line-count gate.

Work unattended. Decide routine forks within the agreed scope and log them. Remove unnecessary machinery. A material
expansion, waived guarantee, missing required behavior or decision reserved for the maintainer without an agreed
fallback goes through step 10 of `plans/.agents/executing.md`. Push consistent work under step 9. Explain the tradeoff,
get the required cold read, push the records, use `queue block visible-control-actions --claim <id> --question <file>`
and close under step 12. In a drain, continue with other eligible plans. Never ask in conversation, even to offer
optional work. Put things to know and possible follow-ups in the report. A review or log entry cannot authorize a
change. If scope shrinks, remove the excluded work and its gates.

Before substantial departures or another round of repeated repairs, use a fresh reviewer at your model and effort. Name
a private findings file and supply the request, decisions, outline, diff, proposed change, reason and rejected simpler
alternative. Reuse an existing independent review when it answers this question. Reassess necessity before implementing,
decide close calls within scope after review and apply the blocking rules above. Give the reviewer this charter.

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

## Execution and review

No-workhorse mode. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`. If already active and the
conflict is unresolved, use the block procedure. Never delegate implementation to a weaker model or lower effort.
Consider same-model, same-effort agents for independent work when useful, with separate workspaces for conflicting
writers. Keep assignments within the outline. Have agents return unapproved mechanisms unimplemented with evidence,
checks and gaps. You own integration and PRs. The resume check, specification reviews and cold reads in
`plans/AGENTS.md`, “Sub-agents this file requires”, remain mandatory and exempt from delegation limits. Use native
agents where available and `scode-harness-shellout` for unavailable model types.

Immediately after resume and before delegation start a fresh resource watchdog for this run. Resolve the
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-visible-control-actions-watchdog.json` in
the executing checkout's parent directory, outside records. Log the handles, delivery method, watched paths and status
location and keep them in handoffs. Reconcile an earlier fresh heartbeat by stopping the recorded monitors through their
handles or the verified sampler pid before starting yours. Ignore other sessions' callbacks.

Prove delivery each session on throwaway status files in scratch using the same mechanism and `--interval 5`. Check for
ALERT with `--synthetic-alert`, exit on killing your test sampler by its status pid, and STALE within two intervals of a
missed sample with observer first and `--stall-after 2`. Stop the trials. For the run use 60 seconds. Start
`watchdog observe --status <file>` before `watchdog sample --status <file>`, passing the sampler a separate `--path` for
checkout root, home, system temp, status directory and scratch. Restart with any additional build directories or
worktrees on other filesystems. Use default alerts for disk below 5 GiB (a quarter on disks smaller than 20 GiB) or
below both 10% and 20 GiB, and memory including cgroups below both 10% and 4 GiB. Expect one alert, another for each
further quarter lost and one on recovery.

In Claude Code use paired 30-minute Monitors. Treat output as notifications, rearm both on expiry or restart, observer
first, and check. An exit is a failure. In interactive Codex use separate `skillette-codex-wake-on-exit` runs with
`--exit-on-event` on the observer. Callbacks arrive at turn ends. Acknowledge observer exit 10 and rearm. On STALE also
stop your sampler by its wake-on-exit handle, inspect its output for missed alerts and restart. Check after arming.
Without working delivery, including noninteractive Codex, log the limitation and use a background sampler with explicit
checks. Never poll on a timer or rely on exit to relay intermediate events.

Run `watchdog check --status <file>` before launches and at natural boundaries including handoffs and after rearming. On
ALERT, WORSE or shortage pause launches, reclaim owned finished workspaces and caches, wait for or halt the responsible
owned work, and resume only on a passing check. Recheck RECOVERED and FRESH. On STALE, ERROR, monitor exit, missing Deno
or failed check pause launches until restored and checked. Stop a hung sampler before replacing it. Log unresolved
shortages or repeated startup or source failures as blockers, defer further retries to the next boundary and use the
executor's inability-to-continue procedure as applicable. Stop your own monitors by their recorded handles on close.

Use `jjstack` for one linear stack on `main@origin`, resuming only this plan’s own open work under step 6. Give each
outcome one commit and one draft PR. Use `plan/visible-control-actions/<nn>-<short-name>` with the two-digit number
below and base each PR on the preceding bookmark. Restructure corrections in the affected commit, including on resume.
Follow root AGENTS.md for commits, changelog fragments, documentation and validation, and step 8 for the release note.
In each outcome’s own PR remove the finding and its index line, move the outcome to the end of the archive with final
Execution, change ID and bookmark, then amend it with the PR URL. Follow the queue lifecycle. Never edit the plans
directory, mark ready or merge. Before each push verify the claim and push records under step 9.

Require Opus 5.5 at high effort for each PR’s independent review. Start the reviewer with no prior context. Give the
reviewer the checkout root, commit range or bookmark, goal and criteria, a private findings file and this charter.
Review correctness, bugs, missed cases, broken invariants, compliance with acceptance criteria, design fit,
simplifications and idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write
only findings and touch no version-control state. Address findings before moving to the next PR. The goal is met when
all drafts are open, every PR has passed review and validation, and the stack delivers all outcomes and satisfies the
latest Decisions. Include the outcome-to-PR mapping in the report. Delivery and close follow under steps 11 and 12.

## Spec compliance

Run `scripts/spec-for` for actual paths and affected parts and read all required material. Run the independent review in
`.agents/spec-compliance-review.md` before each PR’s first push carrying a spec edit and on the whole stack before
delivery under steps 8 and 11. Fix findings and repeat as required. Never deliver on incomplete coverage. Block on any
unlisted change needing approval, quoting the current and proposed rule.

### Must honor

Numbers refer to the PRs above. Apply each requirement to its listed steps, including amendments made earlier in this
stack.

- All · R-KJ5VF — Controls for the same target and operation share state and behavior, including any pending
  confirmation.
- 01, 02, 04, 05 · R-0GZCQ — Show actionable failures and keep failed dialogs from appearing successful. Preserve the
  narrow local log-only exception.
- All · R-569FE — Protect against plausible accidental actions and agent output. Deliberate setup never waives specific
  remote-host safeguards.
- 01 · R-P8B0C — Keep trust choices independent and default off, without changing the path-preview revision.
- 01 · R-F6ZGS — Keep the per-harness trust route and existing Claude request shape.
- 01 · R-RPWDP — Use the existing ordered configuration save path for trust changes.
- 01 · R-48XTJ — Keep harness and provider decisions in their named exhaustive homes.
- 01 · R-83Q6H — Keep structured Claude trust off by default.
- 01 · R-H5FQP — Claude trust on hosts following Settings stays opt-in and best effort.
- 01 · R-83YSA — Codex, Muse and Pi keep separate off-by-default trust choices.
- All · R-G9KB0 — Use the shown target, consent and preconditions, or ignore the gesture, subject to named exceptions.
- All · R-5NHH8 — Sub-second early input may act as delivered except where a specific guard applies. Preserve specific
  protections.
- 01 · R-E2H8W — Keep ordered window commands and apply their changes before the reply.
- 01, 04, 05 · R-RBT5F — Refreshes leave the user's draft, caret and focus intact.
- 01 · R-7X2TV — A failed corrective trust read leaves the switch unavailable.
- 01, 04 · R-ZAXXN — Report failed saves, restore authoritative values and retain editable drafts where specified.
- 01, 04 · R-9VCZC — Do not automatically replay a failed GUI save.
- 01 · R-FN7TM — A superseded result neither reverts nor reports over a newer choice.
- 01, 03, 04, 05 · R-F8C4B — Use the existing owners of focus, layers, questions, work, controls, time and host text.
- 01, 03, 04, 05 · R-T2TN6 — Verify GUI behavior without manual interaction.
- 01, 03, 04, 05 · R-T7BJX — For in-process tests flush outside updates and render before querying.
- 01, 03, 04, 05 · R-HSMRA — Use a fake ordered channel and executor time with deterministic GPUI scheduling.
- 01, 03, 04, 05 · R-BN9KY — Treat remote data and agent text as untrusted and preserve existing redaction.
- 01 · R-XMES4 — Save through the operation store with the existing resource key.
- 01 · R-68T9A — Report a failed save and never silently retry or present it as saved.
- 01 · R-8WHZV — Keep trust and hint-dismissal saves serialized under the preference key.
- 01 · R-5QYXT — Record a switch refusal as soon as it arrives.
- 01 · R-4EZSC — Close waits for switch completion and follow-up state updates.
- 01 · R-FCTN5 — A failed save encountered on closing leaves Settings open on that page.
- 01, 03, 04, 05 · R-DT3YT — Bind the action to the shown target, skip preference and command-determining state from its
  initiating control.
- 01, 03, 04, 05 · R-TS3VJ — Use the existing presentation signal. A newly drawn frame alone cannot establish that a
  user saw an action.
- 01, 03, 04, 05 · R-2TZ5M — Live state may refuse the shown action, never substitute a different one.
- 01, 04, 05 · R-6XCCZ — Keep collection pushes before command replies. Replies do not establish presentation.
- 01 · R-FTYYM — Keep Claude's enabled and dismissal read and enabled-only save.
- 01, 02 · R-YT23K — Keep explicit safety delays and preconditions against early input.
- 01, 04 · R-7P3DR — Keep focus and tab position on a busy Save, ignoring presses.
- 01, 04 · R-67WK1 — Pushed changes must leave touched draft fields alone.
- 01 · R-RWNV7 — Antigravity TUI retains a separate off-by-default trust switch.
- 01 · R-C30Z4 — Antigravity ACP has no trust or hook switches.
- 01 · R-7GS15 — Trust hints focus the switch once available.
- 01 · R-2743Q — An admitted switch press still saves immediately.
- 01 · R-NR1D5 — Closing waits for an outstanding switch save and a refusal keeps Settings open.
- All · R-J71VR — Keep focus moves in the coordinator.
- 01, 03, 04, 05 · R-V4D20 — Keep late and inline dialog focus moves in the current layer.
- 01, 03, 04, 05 · R-895Y0 — Do not move focus after the user moved on.
- 01, 02 · R-CEG08 — Ignore synthetic keyboard clicks on controls that handle the key.
- 02 · R-8ZHNE — Host Delete sandbox still requires its named warning and confirmation.
- 02 · R-9953G — Host Delete sandbox retains the whole-sandbox path.
- 02 · R-0RC7R — Host Delete container still confirms destruction of the whole container.
- 02, 03, 04, 05 · R-MSEN9 — Only the shown consequence and target are authorized, including skipped confirmation.
- 02, 03, 05 · R-SBZ3E — Refusal does not tear down or auto-prompt. A replacement already created remains and both
  sessions are reported.
- 02 · R-8E0C9 — Escape, Close and backdrop presses while busy count as moving on and prevent a later move to Cancel.
- 02 · R-6V6DF — A fresh press after a dismissal, answer or submission reaches the new focus.
- 02, 03, 04, 05 · R-9K1CK — Held or composing Enter cannot confirm a dialog or answer a newly shown question.
- 02 · R-V4P1S — After the user moves on a late result moves no focus and opens nothing, subject to the Replace
  exception.
- 02, 05 · R-CYFE7 — Freeze a confirmation's targets, consequences and conditions with its displayed value, preserving
  existing exceptions.
- 02 · R-HJR7J — After a refusal focus Cancel only if the user has not moved on.
- 02 · R-GYPW2 — Keep answers frozen through the attempt, show any refusal in the question and then re-arm answers.
- 02, 03, 04, 05 · R-8GH0R — Retain a single drawn focus target after each test step under the existing modal rules.
- 02, 04 · R-XRNS6 — A late update cannot silently change consent for a destructive operation.
- 03, 05 · R-48XTJ — Keep any harness or provider decisions in exhaustive dispatch at the designated owners.
- 03, 05 · R-NNPK9 — Restart and Replace stay in the source sandbox.
- 03, 05 · R-6P0SX — Keep the full displayed target through waiting cards and confirmations.
- 03, 05 · R-VBXRE — Applying a template remains equivalent to making its edits by hand.
- 03, 05 · R-5D77E — Accepting a template search result applies the template.
- 03, 05 · R-94924 — An incompatible or fixed field refuses the whole template and names the field.
- 03, 05 · R-9BG71 — Check the displayed liveness precondition at action time and retain Restart's working-agent guard.
- 03, 04, 05 · R-2SRFP — Keep displayed destructive and launch preconditions current.
- 03, 04, 05 · R-HQ281 — Preserve last-write-wins GUI saves and name-addressed template deletion.
- 03, 05 · R-MDN9D — Validate the assembled launch on application even when template storage was valid.
- 03 · R-ZHVGQ — Use the agent's own working status for consent, respecting skipped confirmations.
- 03 · R-4ANQM — Status decides whether Restart asks before stopping a working agent.
- 03, 04, 05 · R-YT23K — Enforce named guards even against early input.
- 03, 05 · R-XRNS6 — Destructive consent and launches retiring a session act only on the shown action and consent.
- 03 · R-P2EH0 — Enter may act on an explicit arrow-key highlight scrolled out of view.
- 03 · R-QH32R — A stale, held or disabled choice stays unavailable after scrolling.
- 03 · R-6S5D7 — Restart with needs consent for a working agent.
- 03 · R-19H3A — Validate before stopping and leave refused edits available with the reason.
- 03 · R-0B625 — Keep named Restart with available for resumable direct launches without a captured ID.
- 03 · R-V600X — Restart with uses the ordinary launcher Enter and template rules.
- 03 · R-X617Z — Enter applies a highlighted template in the empty field.
- 03 · R-WHFSN — A vanished explicit choice clears the highlight, keeps the query and refuses without launching.
- 03, 05 · R-ZVB57 — Enter on empty search launches only a complete valid unhighlighted selection, with refusal beside
  Launch.
- 03, 05 · R-9RDJC — Holding Enter never launches.
- 03, 05 · R-EC8PY — Keep launcher focus in the field while the selection moves.
- 03 · R-VE9DD — Use real text layout when testing clipping, wrapping, truncation or grid geometry.
- 03, 05 · R-397JH — Keep source and folder guards through Replace with and Restart with and scope one-use consent to
  its dispatch.
- 03, 05 · R-SK9D8 — A launch answer acts only after its source warning was shown.
- 03, 05 · R-DTNEW — Retain highlight by identity and resolve it again at dispatch.
- 03, 05 · R-KSDXN — A stale choice leaves the query intact and shows its refusal.
- 03, 05 · R-0QTCA — Applying a template to an open launcher leaves launching to a separate user action.
- 03, 05 · R-TZDNA — Keep template batches in order during catalog loads and drop waiting ones only on actual launch
  submission.
- 03, 05 · R-P14BV — Apply each batch all or none through the shared draft-edit path.
- 03, 05 · R-XWHTV — Keep Replace with and Restart with held-field checks and equal-value exceptions.
- 03 · R-2AHS7 — Refuse to stop newly working agents without consent.
- 03 · R-YPT41 — Retain held and modified Enter treatment on choice controls.
- 03 · R-FD7CR — Keep deliberate choice activation with the shown values.
- 03, 05 · R-2ZPSB — Bind a YOLO answer to the original dispatch.
- 03, 04, 05 · R-NJES0 — Keep controls labelled, with roles and hover help.
- 03, 05 · R-CEG08 — Keep the shared click path.
- 03 · R-CYFE7 — Freeze targets, consequences and preconditions when asking, retaining specific exceptions.
- 03, 05 · R-DRQ71 — Use operation-specific guards. Do not introduce generic preconditions.
- 03 · R-2ZREY — Preserve existing route-specific refusals for changed targets.
- 03 · R-M29V6 — Guarded Replace keeps original incarnation and Delete guard.
- 03, 05 · R-2GRVD — The ordinary concurrent rename exception for guarded Replace still applies.
- 03 · R-WCVME — Refuse a guarded replacement on a changed source or launch.
- 03 · R-WBB7X — Tell apart two existing sessions from an uncertain deletion if create already succeeded.
- 03, 05 · R-12H9H — Use raw supervisor status for lifecycle guards.
- 03, 05 · R-Y35VV — Keep editor keys with the editor except for its own ask bar and menu.
- 03, 05 · R-Q9RWS — Refused template application leaves launch choices unchanged.
- 03 · R-YPHS5 — Keep explicit Enter on a choice applying it then launching with the Custom exception.
- 03, 05 · R-E3V4R — Keep initial focus on Cancel in Restart with and the command field in Replace with.
- 04 · R-1RSBF — Preserve explicit saving and focus on Save.
- 04 · R-W310D — Preserve the existing leave prompt and its default focus.
- 04 · R-NNAQK — The displayed deletion kind controls undo. Delete still operates on the named template at its current
  revision.
- 04 · R-F116A — A valid ordinary deletion remains immediate with its existing undo window.
- 04 · R-KG4WS — A successful template deletion still removes its shortcuts and quick-launch mark.
- 04 · R-ERVXQ — Rename repoints and Delete clears the quick-launch mark.
- 04 · R-NE523 — Keep the number key on rename and free it on real deletion.
- 04 · R-CEG08 — Do not let a synthetic click answer again after a key.
- 04, 05 · R-9CBSD — Test focus-listener reactions in an activated in-process window.
- 04, 05 · R-2ZREY — Preserve each route's refusal when a target changes beyond consent.
- 04 · R-Y3VFW — A rename saves a free new name before deleting the old one.
- 04 · R-1AB5B — Keep one departure prompt and pending navigation.
- 04 · R-MFVYP — Serialize editor writes and hold navigation until the result.
- 04 · R-QXHSW — Save updates the baseline and retains the selected editor until an authorized departure.
- 04 · R-TY8RF — Preserve existing API concurrency semantics.
- 04 · R-DP1WE — Keep Undo tied to the mounted dialog and deletion generation.
- 04 · R-AH1B8 — Keep uncertain deletes distinct from success.
- 04 · R-Y9CTY — Keep historical names recoverable by Undo.
- 04 · R-68T9A — Never retry a failed save or treat it as committed. Separate a committed save from delivery.
- 04 · R-RDBA3 — Keep last-write-wins GUI template editing and the existing agent exception.
- 04 · R-TSDZ2 — Do not add a revision check for concurrent CLI or agent writes.
- 05 · R-9XTR3 — In a sandbox create the replacement before source removal and never destroy the sandbox on Replace.
- 05 · R-MSM0D — A failed or ambiguous Replace preserves the sandbox and names what is known.
- 05 · R-ZKWC6 — Container Restart and Replace stay in place and any failed Replace preserves the container.
- 05 · R-KNJ10 — A re-added host has a different UUID. Retarget and adoption keep the entry.
- 05 · R-QT4W7 — Read Replace's source live and keep one claim and client through create and delete.
- 05 · R-WBB7X — Report a failed delete after Replace's create with both IDs and the correct certainty.
- 05 · R-43TD4 — Replace with uses the ordinary replace endpoint.
- 05 · R-J31VM — Keep the source directory in Replace with, including after a template repair.
- 05 · R-5ET5A — Create before deleting the source. Report both sessions on removal failure and never roll back the
  replacement.
- 05 · R-FZD2N — Replace with retains Replace's creation and partial-failure contract.
- 05 · R-2PHC8 — Replace with carries the displayed source warning and precondition to deletion, including if the source
  changes after creation.
- 05 · R-YPHS5 — A fresh Enter on a choice still applies and launches except Custom, which goes to its editor.
- 05 · R-FD7CR — Apply a segment or chip first. Other choice controls use their displayed values.
- 05 · R-YPT41 — Retain held and modified Enter handling and choose-only Space and click.
- 05 · R-88QMK — Preserve a fresh Enter's main action on the closed picker and prevent repeat launches.
- 05 · R-8TXJ4 — Shell launches have no permission choice or agent options.
- 05 · R-BJAP4 — Templates can still select either shell.
- 05 · R-JEEEJ — Keep the 20-second helm reply bound and allow dispatched work to finish.
- 05 · R-S6GA7 — Once the server accepts a mutation, loss of the requesting connection costs only the reply.
- 05 · R-FG7RX — Refuse self-replacement replay before bookkeeping.
- 05 · R-APG16 — Carry the source deletion notice through replacement.
- 05 · R-WFG7C — A Delete refusal cannot retire a replacement as unaccepted.
- 05 · R-2K7GT — Deny pending and incoming cards during teardown.
- 05 · R-4TE2D — Honor the asking session's mutation fence, including Replace.
- 05 · R-M29V6 — Preserve the Delete guard and host incarnation through the guarded YOLO path.
- 05 · R-WCVME — A changed source launch invalidates a pending guarded Replace answer.
- 05 · R-CA47T — Keep interrupted-card replacement on the shared path.
- 05 · R-ENS24 — Never route Replace with to a changed destination or stale incarnation.
- 05 · R-VG5KV — Keep the literal source directory.
- 05 · R-85V5V — Do not queue operations on disconnected hosts.
- 05 · R-X617Z — Enter on the highlighted template applies it.
- 05 · R-WHFSN — A vanished explicit choice leaves the query, clears the highlight and launches nothing.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 02 · R-VMEW7 in `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`

Current wording at planning

> Why: so the refusal can be dismissed with Enter or Escape rather than Enter sending the refused action again.

Planned wording for this case

> After a centered question moves focus to Cancel, Enter dismisses the refusal. If focus stays on the answer, a fresh
> Enter can retry it. Escape dismisses the question once the attempt has settled.

#### PR 02 · R-53Q3V in `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`

Current wording at planning

> so the refusal does not move focus to Cancel and focus stays on the re-armed answer.

Planned wording for this case

> so the refusal leaves focus on the re-armed answer. A fresh Enter there retries even if the intervening press tried to
> dismiss the question.

#### PR 04 · R-95N90 in `crates/gui/farhelm-gui/src/templates/CONTRACT.md`

Current wording at planning

> The Delete button's handler holds the kind its drawn label said (`DeleteKind` in `editor.rs`), since a GPUI handler
> belongs to the frame that drew it, so a press can never carry out a kind whose label the user did not see.

Planned wording for this case

> Delete acts only when the same editor, stored name, deletion kind and enabled button were presented together and still
> match. A newly drawn handler cannot establish that the user saw them (R-TS3VJ).

### Concern checks

- All · R-3BX7G — No. The plan adds no supervisor wire requirement.
- All · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- All · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains transient.
- All · R-QMPWJ — No earlier launch needs a retired path or a changed input.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- All · No change to taught CLI commands or terminal input and output. Existing command and terminal contracts still
  apply.
- 01 · No new outbound service, credential flow, trust decision or destructive action. Keep existing authority limited
  to the intended target under the security and agent integration contracts.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.
- 02, 03, 04, 05 · No new outbound service, credential flow, trust decision or destructive action. This covers existing
  actions and their preconditions under the consent and interaction rules.

## Release note

No release note needed.
