# Retire launch refusals once seen and the launch ends

## Settled request

- **Retire launch refusals once seen and the launch ends.** For setup, Update and removal, clear the line at launch
  completion if Hosts showed it or the window notice was dismissed. Otherwise keep both, put the line in past tense with
  retry advice and clear on dismissal or opening then closing Hosts. Preserve unrelated errors. Check
  launch-refusal-line-outlives-launch.md for the separate Retry and Adopt cases. From plan `host-setup-questions-hold`.

## Implementation and acceptance

In one PR, change only the refusal lines at the top of Hosts for Add host setup, Set up, Re-run, Update, Update all and
removal when a pending session launch prevented dispatch. Keep the current action, host and reason while blocked. Send
nothing, including on completion. Retry advice means a fresh user action.

- In `crates/gui/farhelm-gui/src/hosts/setup.rs`, `hosts/update.rs` and `hosts/remove.rs`, distinguish the cause at
  refusal time. Keep the two existing `PanelLines` slots and their separate replacement rules. Share the launch-specific
  transition and wording, retaining the action and host as a sentence. Don't parse text or clear whole slots on every
  launch. Keep the setup fallback deferred, tied to its original operation store, and handle a launch already over when
  that line arrives.
- In `hosts.rs` and `hosts/status.rs`, use the existing Hosts visit hooks and record whether Hosts showed this line,
  including when already open. Observe the current operations through `HostsPanel::follow_runs` even when hidden. Also
  let Hosts subscribe to the existing slot notifications in `launcher/launch.rs` alongside the launcher. Recheck
  `launch_in_flight` after changes. A wake handing off to creation, a 202 followed by an environment run, or one of
  several launches finishing may still leave host commands blocked. Settle once the last blocker ends, success or
  failure, even without another operation reply. Update through the existing line and notice machinery without
  recursively settling, and never revive an old line on the next launch.
- If Hosts showed the line or the user dismissed its notice while blocked, clear the line at completion. Otherwise leave
  the notice posted and change the line to say the action didn't start because a session was starting and to try again.
  Dismiss then clears both. Opening Hosts by any route withdraws the notice but leaves that past-tense line readable
  through this visit. Clear it on leaving. Keep existing supersession, host departure and reset rules.
- Handle explicit Dismiss in `main_view.rs` through Hosts, matching the shown notice's existing post sequence. Host
  notices compare by host, and another command can withdraw or replace one without the user dismissing it. Never
  acknowledge or withdraw a newer or unrelated report. Preserve busy, changed-address, permanent-answer and helm errors,
  row failures, warning marks and removal progress. Leave in-dialog refusals, Uninstall, Retry, Adopt and host settings
  unchanged.

Extend the in-process fake-helm tests in `hosts/notice_tests.rs`, `hosts/setup/tests.rs` and `hosts/remove/tests.rs`.
Drive refusal before send, completion while open and after leaving, dismissal before and after completion, unseen
completion followed by Open Hosts or ordinary entry then close and reopen. Assert actual line text, banner lifetime and
no dispatch. Include the new-host deferred fallback, Update all, a pending environment create through its final push, an
overlapping launch, a later launch, replacement including another notice for the same host, unrelated errors and reset.
Keep the existing command-withdrawal test's distinction between a withdrawn notice and a dismissed one.

Under `review_feedback_queue/AGENTS.md`, narrow `review_feedback_queue/launch-refusal-line-outlives-launch.md` and its
index summary to unresolved cases including Retry and Adopt. Preserve any outstanding Uninstall scope. Remove only the
covered TODO in this PR.

## Execution

First verify that the checkout the executing session runs in is Farhelm. Check the nearest Git worktree (including a
.git file) or jj workspace for root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never fall back to an enclosing checkout.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/retire-host-launch-refusals` with `cargo xtask records path plan/retire-host-launch-refusals` and invoke
`agent-resumeable` on the absolute path of its `log.md`. Start fresh only if absent. Otherwise read it all, reconcile
against VCS, open PRs and Decisions per step 7 and resume. Keep handoff material in the record per
`plans/.agents/outside-files.md`, "Files outside the repository".

Immediately after the resume protocol, before delegating, start your own memory and disk watchdog. Resolve
`scripts/watchdog` beside the installed `scode-build-goal` skill with `realpath`. Follow its “Resource watchdog”
instructions in full, including session verification, reconciling old handles, observer before sampler, fallback, alerts
and cleanup. Put `farhelm-plan-retire-host-launch-refusals-watchdog.json` in the parent directory of the executing
checkout, outside the record. Sample every 60 seconds with default thresholds on the checkout, home, system temporary
directory, status directory, session scratch and any additional worktree or build filesystem. Log handles, paths and
delivery state through handoffs. Check before each launch and at boundaries. Pause launches on shortage or monitoring
failure until remedied and checked. Stop owned monitors at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`, or delegate any work to a weaker model or lower effort than your own. Consider bounded parallel
work at your own model and effort when useful, with separate worktrees or jj workspaces for writers. You own integration
and the PRs. The PR gate and the checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt (resume check,
Blocked and report cold reads, spec compliance, user-facing text and landing checks). Use native agents or
`scode-harness-shellout` for unavailable models where allowed.

### Scope and decisions

Treat the TODO above and subsequent Decisions as requirements. The outline is a proposed way to meet them. Before a
substantial departure or another round of repeated repairs, get a fresh-context scope review at your model and effort.
Reuse a suitable checkpoint. Supply the request, decisions, outline, current diff, proposed departure, why it is needed
and the simpler option ruled out. Use this charter.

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

Have delegates leave unapproved mechanisms unbuilt and report the dependency, checks and incomplete work. Drop
unnecessary machinery. Decide routine forks, including close reuse calls within scope after review, and log
consequential choices and alternatives as DECISION when made. Never ask conversational questions or make offers. Put
information and possible follow-ups in the report. A scope expansion, weakened guarantee or omission without an agreed
fallback needs a decision. Continue independent work, then block under step 10 with the concrete tradeoff. Neither
review nor logging grants approval. Remove excluded work and its gates when a Decision narrows scope.

### Delivery

Aim for one small PR. Use `jjstack` for a linear stack on `main@origin` or this plan's own resumed PRs only. Keep the
step 6 base through delivery. Use `plan/retire-host-launch-refusals/<nn>-<short-name>`. Restructure corrections into the
owning PR, including resumed PRs. Check the claim and push records before every bookmark push per step 9. Keep all PRs
drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Leave `plans/`
to the queue script and leave user docs and `scripts/docs-shots/` alone. Remove the covered `TODO.md` entry in the last
code PR. In the PR fixing an open `review_feedback_queue/` item, remove the file and index entry for complete coverage
or narrow both to the remainder per `review_feedback_queue/AGENTS.md`.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Supply the
executing checkout root, range or bookmark, acceptance criteria, a private findings filename and, for tests or fixtures,
the full `.agents/test-authoring.md` verbatim. Give this charter. Review correctness, bugs, missed cases, broken
invariants, behavior against acceptance criteria, design fit, simpler options and language idioms. Write findings only
to the named file, most severe first, each with path, quoted code, failure and smallest fix. Make no other edits or VCS
changes. Resolve findings before proceeding.

The goal is met when the open draft PRs collectively satisfy the request and latest `## Decisions`, if any, and each has
passed its gate. Finish under steps 11 and 12, including the applicable wording review. Delivery of the report is a
closing step.

## Spec compliance

### Must honor

- R-0GZCQ keeps failures actionable, including when the user moved on.
- R-KJ5VF gives each entry point the same result for the same action and target.
- R-0762X keeps session launches and host registry changes mutually exclusive.
- R-X9EF2 preserves which controls wait and which explain refusal on a press, across all window launches.
- R-XTSRJ retains the store-wide exclusion without a new lock.
- R-V608W uses the existing exhaustive work classifications.
- R-WG0N3 preserves launch-slot observation and presentation guards on waiting confirmations.
- R-MQ2SJ keeps the launch pending through wake.
- R-TH874 preserves the attention list's Update confirmation and refusal paths.
- R-WG0C4 keeps accepted Update all results separate per host.
- R-TRBNN leaves Remove and Forget refusals inside their questions and preserves continuing work and late results.
- R-NFHE1 keeps busy refusals distinct.
- R-GP73S keeps failed permanent answers visible.
- R-6V03Q preserves independent warning lifetimes.
- R-TK8NV never opens Hosts automatically.
- R-Q4HRN preserves selection, query, sort, details and focus on the Hosts toggle.
- R-84SW3 honors all routes back to Sessions.
- R-8E0C9 keeps the existing moved-on test for setup.
- R-V4P1S lets late results wait without taking focus.
- R-G9KB0 applies Dismiss to the notice shown.
- R-48FS7 keeps the notice center as the only posting and withdrawal mechanism.
- R-M97AP keeps refusal banners red and continuing removal neutral.
- R-V5WP6 keeps host values typed in notices.
- R-3YMM2 preserves environment names and aliases.
- R-07RYQ escapes host text including accessible names.
- R-N9C6S combines host text with app words only in a host sentence.
- R-R6TZG exposes the updated line to assistive technology.
- R-AMCX3 announces a banner on posting without replay on redraw.
- R-TA0MY follows the current UI session's store.
- R-XC6EG drops stale state through the existing reset path.
- R-1CA9Z keeps one owner for each shared GUI concern.
- R-6A4K7 requests redraws in updates.
- R-T2TN6 verifies the GUI without manual intervention.
- R-HSMRA uses the ordered fake channel under GPUI's deterministic scheduler.
- R-T7BJX flushes effects outside window updates and draws before querying.
- R-JB20V keeps work running behind Hosts.
- R-Q9DND keeps work and confirmation dialogs alive on exit.
- R-2TZ5M preserves live refusal of unavailable targets.
- R-51X61 checks the input mark before reopening.
- R-PNXHJ retains reachable Dismiss buttons and focus.
- R-7KPFS keeps host data typed.
- R-BHA03 draws it through the escaping element.
- R-J76YW drops transient dialogs on reset.
- R-KD04V never replays transient state on reset.
- R-1ASHS keeps operations independent of view lifetime.
- R-NY4Y2 notifies observers of shared changes.
- R-F8C4B uses foundation owners for shared concerns.
- R-QSNZS preserve attention reveal and focus.
- R-K8ZS0 count a metered-host visit too.
- R-X1ZRS preserve the Hosts Update all scope.
- R-KNYCP preserve the attention Update all scope.
- R-4NQ49 leave Always update behavior alone.
- R-67TBP keep accepted results per host and skip busy hosts.
- R-Q8HQG preserve the launcher's own error.
- R-74FT7 wait for the environment run after acceptance.
- R-0NTQR retain the whole failed launch message.
- R-17MA0 keep ordered commands ordered.
- R-PFA82 reject retired callbacks.
- R-H800G read live work from its owner.
- R-13RXQ keeps warning acknowledgement independent of diagnostics.
- R-7RRYK keeps failed Update rows expanded.
- R-B6TC1 keeps inline Update disabled while waiting.
- R-0MWZD preserves launcher ownership of wake.
- R-NADRT preserves the wake outcome check.
- R-S5F31 keeps the submitted launcher busy.
- R-G2CDR preserves waiting forms and their fresh-press requirement.
- R-1ZYR9 preserves the launcher's draft and error.
- R-45WFZ retains answer presentation checks.
- R-HJR7J preserves refusal focus rules.
- R-1AA63 leaves keyboard focus alone on settlement.
- R-JEQ5E preserves separate launch failure notices.
- R-N05K3 exercises asynchronous completions under seeded scheduling.
- R-765KA and R-2N1JJ keep the exception explicit and avoid a launch timeout.
- R-F64VS preserves the existing notice and Uninstall decisions.
- R-QDBET, R-5HAG9 and R-48XTJ keep the GUI and provider boundaries intact.
- R-ADE27 and R-ZCG2R separate host warnings and progress from refusals.
- R-JXQ38 distinguishes acceptance from completion.
- R-53H0K, R-HNHN8 and R-3G09N retain unrelated banners and their identities without adding an overlay.

### Must change

In this PR extend R-1AZV3 in `CONTRACT/hosts-ui.md` and add the new tests to its enforcement list. This follows directly
from the settled TODO. Keep the existing summary and detail, including all ordinary withdrawal and replacement
conditions. Neither currently specifies launch completion or dismissal of the line.

- Current summary ends “A refusal that raises the host warning mark (R-6V03Q) posts none.” Append “When launches stop
  blocking host changes, clear a launch refusal at the top of Hosts for setup (including Re-run), Update (including
  Update all) or removal if Hosts showed it or the user dismissed its notice. Otherwise keep any notice still posted for
  it, put the line in past tense with retry advice and clear it on dismissal of that notice or at the end of the next
  Hosts visit. The usual replacement and withdrawal rules still apply (detail). Leave unrelated errors alone.”
- Current detail ends before the rationale with “A warning mark left by an earlier setup, Update or uninstall doesn't
  hold a notice back (R-6V03Q).” Append “For these setup, Update and removal lines, showing the line in Hosts or
  dismissing its notice while a launch still blocks the action counts even if Hosts is closed when the wait ends. Clear
  that line then. Otherwise any notice still posted for it stays and the line explains that the action did not start
  because a session was starting and suggests trying again. Dismissing that notice clears the line. Opening Hosts
  withdraws the notice and keeps the explanation until the user leaves Hosts. Automatic withdrawal does not count as
  dismissal. The ordinary replacement and withdrawal rules still apply. A later launch never revives an earlier
  refusal.”

In the same PR pin R-1AZV3 in `implements_rules` in `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`. Hosts
relies on launch slot notifications to learn when a wake or accepted environment launch ends. Preserve the separate SSH
cancellation clause if already present.

### Concerns

R-3BX7G and R-6D400 are no. Only window feedback changes, with no wire, snapshot, replay or running host change. R-ZM4W8
and R-QMPWJ are no. No persistent state, defaults, restart behavior, older session inputs or paths change. R-RDJKN and
R-C5698 are no. No endpoint, release site, install, update layout or Mac bundle changes. No CLI, terminal, network,
credential, trust, destructive action, consent or harness/provider branch changes. The affected contract is Hosts in
`CONTRACT/hosts-ui.md`. The GUI Hosts, store, layers, launcher and prompt contracts retain their existing boundaries.
The mapped Manage hosts and Session list docs need no code-PR edits.

Run the whole-stack spec review once at step 11 of `plans/.agents/executing.md`, "Executing one plan", from the step 6
base through the tip. Follow `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected runtime checks. Block under step 10 for an
unlisted change needing the maintainer unless a Decision covers it.

## Release note

No release note now; ask during the release.
