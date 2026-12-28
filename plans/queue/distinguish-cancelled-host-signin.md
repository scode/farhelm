# Distinguish cancelled SSH sign-in from failed host changes

## Settled request

- **Distinguish cancelled SSH sign-in from failed host changes.** For Uninstall, Update and Re-run, suppress failure
  notices, red lines and warning marks only on deliberate cancellation confirmed disconnected before confirmation or
  start. Report expiry, uncertainty, failure and cancellation after confirmation. Retain unrelated scope in
  declined-update-sign-in-reported-failed.md. From plan `host-setup-questions-hold`.

## Implementation and acceptance

1. In `crates/farhelm-helm/src/ssh_sign_in.rs`, keep a typed distinction through `InteractiveChild::run` and
   `SignIn::establish` for an accepted Cancel on a live question or notice. Include browser checks, where losing the
   reply sender must remain distinct. Keep deadline and child-exit precedence. While still holding the expanded
   control-path lock, require evidence that cancellation stopped SSH and left no setup connection. Check process-group
   termination and reap results and establish that the setup master is absent. A competing normal exit, a surviving
   socket or an inconclusive check cannot establish this. Do not infer it from the sessions connection, error prose,
   `SignInNeeded` or an arbitrary unsuccessful master check. Keep the existing redaction, session retry behavior and
   helper cleanup order.
2. In `crates/farhelm-helm/src/provisioning/setup_sign_in.rs`, publish a distinct `SshSignInOutcome::Cancelled` only for
   this result on the current manual registered-host planning attempt. Extend the existing push in
   `crates/farhelm-proto/src/ui_channel.rs`, including serialization and Debug. Check manual ownership at settlement,
   including an explicit Update or Uninstall joining automatic work. Keep the automatic retry settlement failed in that
   case, without publishing a second failure. Leave automatic-only reporting, Add, address edits, removal, opt-out,
   confirmed runs and Attach alone.
3. In `crates/gui/farhelm-gui/src/hosts/setup_sign_in.rs`, settle the matching wait once, release its hold and deadline
   and discard the planning continuation on that outcome. Trace `uninstall.rs`, `update.rs` and `setup.rs` through every
   entry point. No replay, confirmation, host change, synthetic success, failure line, notice or mark. Preserve
   unrelated warnings and the ordinary Update badge. Update authorizes planning and automatic consumption, so a
   cancelled planning check still qualifies before consumption. The same applies to Re-run with saved confirmation
   skipped. Keep every existing failure path for expiry, uncertain settlement, real failures and cancellations after
   confirmation or start.
4. Extend deterministic SSH and provisioning tests for live question and notice cancellation, lost sender, expiry, exit
   races, surviving master and inconclusive cleanup. Round-trip the new push. In
   `provisioning/tests/automatic_sign_in.rs`, change the manual join expectation in
   `cancelling_an_automatic_setup_question_waits_for_a_new_incarnation` and keep its retry assertions. Cover
   automatic-only failure separately. Exercise all three actions through GUI fake-channel tests with Hosts open and
   closed. Check immediate reuse, stale or early outcomes, ordinary Ready replay, fleet progress and visible errors on
   expiry, timeout, reset and post-confirmation failure. Verify the quiet case leaves earlier problems intact.
5. Remove the covered TODO in this PR. Follow `review_feedback_queue/AGENTS.md` to narrow
   `review_feedback_queue/declined-update-sign-in-reported-failed.md` and its index entry to the remaining
   automatic-update issues, including question purpose, cancellation reporting and expiry wording.

## Execution

First verify that the checkout the executing session runs in is Farhelm. Check the nearest Git worktree (including a
.git file) or jj workspace for root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never fall back to an enclosing checkout.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/distinguish-cancelled-host-signin` with `cargo xtask records path plan/distinguish-cancelled-host-signin` and
invoke `agent-resumeable` on the absolute path of its `log.md`. Start fresh only if absent. Otherwise read it all,
reconcile against VCS, open PRs and Decisions per step 7 and resume. Keep handoff material in the record per
`plans/.agents/outside-files.md`, "Files outside the repository".

Immediately after the resume protocol, before delegating, start your own memory and disk watchdog. Resolve
`scripts/watchdog` beside the installed `scode-build-goal` skill with `realpath`. Follow its “Resource watchdog”
instructions in full, including session verification, reconciling old handles, observer before sampler, fallback, alerts
and cleanup. Put `farhelm-plan-distinguish-cancelled-host-signin-watchdog.json` in the parent directory of the executing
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
step 6 base through delivery. Use `plan/distinguish-cancelled-host-signin/<nn>-<short-name>`. Restructure corrections
into the owning PR, including resumed PRs. Check the claim and push records before every bookmark push per step 9. Keep
all PRs drafts. Never mark ready or merge.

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

- R-0GZCQ keeps genuine failures actionable.
- R-KJ5VF gives equivalent controls the same outcome.
- R-R73TB requires explicit reasoning where SSH results become application outcomes.
- R-S6GA7 keeps accepted work server-owned on disconnect.
- R-5MTN3 keeps the push type shared.
- R-43VDK keeps the embedded helm and window on the same build.
- R-JXQ38 leaves the accepted request without a stored result.
- R-6XCCZ preserves publication before the corresponding reply.
- R-SWM7Z preserves the generic reset notice.
- R-2N7QS adds no per-action tracking across resets.
- R-V13MW retains the separate setup master and pending reply.
- R-MQHGT starts interactive work only when the pending answer wins.
- R-X5NMP replays the matching request once only after verified readiness.
- R-B4PFN shares one attempt for the same registered route.
- R-RF83A keeps draft and removal cleanup separate from deliberate answers.
- R-SWJ9D reports interrupted Attach as Sign-in needed.
- R-XERNH retains confirmed-run revalidation and sign-in.
- R-D9RM5 requires explicit confirmation for Uninstall.
- R-JG3W4 preserves setup confirmation and its saved exception.
- R-YPTV5 keeps the saved skip choice.
- R-WXT75 keeps Update authorized by the click.
- R-YG39B consumes a successful Update plan only once.
- R-6F85B preserves automatic failure and retry eligibility.
- R-ZEAR5 limits automatic attempts per host and connection incarnation.
- R-RTNHX gives the manual caller priority on a shared check.
- R-P94FS keeps a joined manual check on automatic opt-out.
- R-WG0C4 preserves first-answer accounting and independent Update all results.
- R-7G71N keeps Remove and Forget usable over the hold.
- R-REZPK preserves supported prompt and notice types.
- R-D1FSJ keeps live Cancel distinct from expiry dismissal.
- R-CVWH9 retains security-key cancellation.
- R-D7K2G binds each form to one question and makes expired forms inert.
- R-K0SBY keeps expiry, late-answer rejection and session retry rules.
- R-TEF1W serializes sign-ins by expanded path.
- R-W88EW kills the group before closing the helper connection.
- R-9AFPY protects answers and post-question diagnostics.
- R-9242Z preserves bounded local diagnostics for failed SSH attempts.
- R-6V03Q keeps existing warning triggers, exceptions and lifetimes.
- R-13RXQ keeps warnings distinct from connection status.
- R-7RRYK preserves failed and uncertain run expansion.
- R-XJVWX preserves actual attention conditions.
- R-X9NQB keeps ordinary Update eligibility and badging.
- R-ADE27 preserves prior run warnings.
- R-MBRDM, R-JC44E, R-2SENP, R-5SWCC keep the pending reply and the transport watchdog separate from SSH settlement.
- R-3FF5Q, R-Q2CWP, R-6XCCZ, R-898GY publish through the existing collection and feed, with no optimistic outcome.
- R-V13MW, R-MQHGT, R-X5NMP, R-B4PFN, R-945YG, R-RF83A keep attempt identity, pending admission, verified replay and
  removal.
- R-FPR86, R-JG3W4, R-YG39B, R-SX9JE, R-XERNH, R-SWJ9D keep confirmation, revalidation and Attach semantics.
- R-5PK8W, R-NS3AP, R-ZEAR5, R-P94FS, R-RTNHX keep automatic slots, manual ownership at pending publication and retry
  accounting.
- R-8R68W, R-NNKM3, R-6F85B, R-6WP69, R-ZXJSR, R-VCJH0, R-39HEM, R-R4XDT preserve shared priority, automatic-only
  failure display, eligibility and opt-out.
- R-67TBP, R-WXT75, R-D9RM5, R-B0KKN, R-YPTV5, R-ZCG2R, R-ADE27, R-3Y1Y9 preserve per-host results, consent, progress
  and prior warnings.
- R-WWEPC, R-AHFM9, R-09A25 keep unrelated work and Remove responsive.
- R-17698, R-RKE1Q, R-R1GH5, R-Q9DND, R-J6JCW, R-1664T, R-RRYM6 keep pending questions bound to the right action and
  host.
- R-REZPK, R-D1FSJ, R-CVWH9, R-K0SBY, R-9AFPY, R-H3RQE, R-S63TE, R-VE1SC keep sign-in forms, retry, redaction and
  separate masters.
- R-0NXFM, R-9RGY3, R-CGPVE, R-MX1T3, R-SKG2F, R-G3SZD, R-Q7XMP, R-07TAA, R-J37MS keep existing SSH invocation,
  deadlines and sessions freeze.
- R-SGMFC, R-18MN3, R-9242Z, R-TEF1W, R-1CMJN, R-W88EW, R-8MSQJ keep actual bounded local diagnostics, serialization and
  helper lifetime.
- R-FVDZW keeps host attention separate from the notification bell.
- R-9TEP1 keep the existing SSH route.
- R-2N1JJ keep other hosts moving.
- R-AZJV7 bound process-number checks.
- R-7NVTN reuse existing coordination.
- R-C3KTG keep the GUI independent of the helm crate.
- R-07KG1 communicate through the channel.
- R-59V36 use the existing channel.
- R-24ZQS serialize replies and pushes.
- R-E2H8W preserve delivery order.
- R-97RYH settle the user's action visibly by ending the wait.
- R-MJERP classify only the winning answer.
- R-PT9X1 use ordinary reset.
- R-YDC47 preserve accepted work on reset.
- R-JPHQX preserve unrelated problems.
- R-9ZQ3Y preserve question priority and release the retry hold.
- R-CCWQD preserve badge eligibility.
- R-TK8NV never auto-open Hosts.
- R-X1ZRS keep the Hosts fleet selection.
- R-KNYCP keep independent attention-row updates.
- R-B6TC1 retain inline authorization.
- R-TH874 preserve existing refusals.
- R-4NQ49 preserve Always update save ordering.
- R-RY5HT release only the held key.
- R-1ASHS settle after the view closes.
- R-PFA82 reject retired callbacks.
- R-1ZM6T dropping a waiter never signals manual Cancel.
- R-6HJWY retain operation task ownership.
- R-51X61 respect subsequent input.
- R-2HHWP preserve one-shot timeout behavior.
- R-48FS7 retain notice ownership.
- R-VBSGD keep rail and attention status shared.
- R-V4P1S prevent late focus theft.
- R-DJG9G keep safe default answers.
- R-AMC9A preserve SSH focus handoffs.
- R-0762X retain launch exclusion.
- R-X9EF2 retain busy control behavior.
- R-Q11V7 keep configured SSH authentication.
- R-6DKB4 keep existing provisioning access.
- R-1CA9Z use the common waiter and owners.
- R-4K6V3 detach no GUI tasks.
- R-8MRC4 keep GUI timers on the executor.
- R-G645K keep callbacks panic-free.
- R-T2TN6 automate GUI verification.
- R-N05K3 use seeded GPUI scheduling.
- R-HSMRA use fake channel and executor time.
- R-T7BJX flush outside updates and render before queries.
- R-RQX27 inject test dependencies.
- R-2CZJV keeps existing attention priorities.
- R-9Z36J removes a cleared condition.
- R-8TFXG retains uncertain Update warnings.
- R-JB20V keeps work independent of panel visibility.
- R-1JVBZ keeps eligible automatic updates enabled.
- R-89MR5 keeps actual identity and ownership refusal refreshes.
- R-4VKET keeps opt-out effective.
- R-17MA0 preserves command order.
- R-J76YW drops forms at reset.
- R-B403W adds no reconciliation.
- R-97TAW preserves server ownership.
- R-ZE16Y preserves connection sign-in display.

### Must change

In the same PR amend R-1AZV3 in `CONTRACT/hosts-ui.md` as follows. This follows directly from the settled TODO. Retain
the rest of each paragraph and add the covering tests to `enforced_by`.

- Current summary ending is “A refusal that raises the host warning mark (R-6V03Q) posts none.” Replace it with “A
  refusal that raises the host warning mark (R-6V03Q) posts none. For a user-started Uninstall, Update or Re-run, end
  SSH sign-in quietly, without a failure notice, red line or warning mark, only when the user cancelled and Farhelm
  confirms sign-in ended without connecting before confirmation or start. Report expiry, failure, uncertainty and
  cancellation after confirmation or start.”
- Current detail ending before Why is “A warning mark left by an earlier setup, Update or uninstall doesn't hold a
  notice back (R-6V03Q).” Replace it with “A warning mark left by an earlier setup, Update or uninstall doesn't hold a
  notice back (R-6V03Q). Cancelling the sign-in question during planning leaves earlier warnings alone. Pressing Cancel
  alone cannot establish that sign-in stopped. The quiet end also applies while planning Update or a Re-run that skips
  confirmation, before the change starts. Automatic retry rules still apply (R-6F85B).”

Pin R-1AZV3 in `implements_rules` in `crates/farhelm-helm/src/client/CONTRACT.md` because that module determines whether
SSH stopped without connecting. Check the other implementers and existing docs mappings against the exception.

### Concerns

- R-3BX7G has no cross-build change. The one changed message is the same-build window push. Checked
  `crates/farhelm-proto/src/gui_api/CONTRACT.md`, `crates/gui/farhelm-gui/src/desktop/CONTRACT.md` and
  `CONTRACT/helm-connection.md`. No supervisor protocol, version, persisted format, default or cross-version fixture
  changes.
- R-6D400 has no terminal or agent host, replay or checkpoint change.
- R-RDJKN has no site or feedback change.
- R-ZM4W8 has no restart or stored state change.
- R-QMPWJ has no running session or resumed conversation dependency change.
- R-C5698 has no installer, updater, uninstall layout, bundle or release change.
- No agent CLI or terminal behavior changes. No new outbound connection, credential flow, trust decision, permission,
  destructive action or harness or provider branch. The existing sign-in and confirmation boundaries stay intact.

Run the whole-stack spec review once at step 11 of `plans/.agents/executing.md`, "Executing one plan", from the step 6
base through the tip. Follow `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected runtime checks. Block under step 10 for an
unlisted change needing the maintainer unless a Decision covers it.

## Release note

No release note now; ask during the release.
