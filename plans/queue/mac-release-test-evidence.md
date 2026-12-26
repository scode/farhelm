# Check the evidence for Mac release test results

## Goal

Make the Mac release tests distinguish an update from a skipped install, an actual restart from an unchanged app, and
broken zoom from an inconclusive gesture. Keep enough evidence to diagnose a timeout after the disposable Mac is gone.

The request in `TODO.md`, "Plan follow-ups", is reproduced here.

- **Check the evidence for Mac release test results.** A skipped install or a failed relaunch can currently look like a
  pass, and the two ways of testing window zoom can disagree about a miss.
  - Require the full fresh-install completion message for the tested release. Test that a skipped install cannot pass.
  - In the guest-native test finish all four title-bar double-click measurements unless another failure stops the test.
    Judge complete saved measurements even on “could not run”. Excuse one miss, fail two or more.
  - In the supervised test give the final measurement button a distinct prompt to continue to the Finder check after one
    miss, without telling the operator to stop. Have independent verification reject an unchanged app process across
    quit and reopen for the test update source. Correct the simulation that hid this.
  - On an extra upgrade timeout export expected version, restart status and last app and local service versions to the
    operator's report. Name which stayed behind using fixed messages without copying arbitrary guest output.

  From plans `app-updates-keep-choices`, `tools-release-checks`.

The maintainer adopted the confident decisions in
`product-council/decisions/2026-12-26-app-updates-keep-choices-review.md` (6) and
`product-council/decisions/2026-12-26-tools-release-checks-review.md` (1–4). A version on disk alone cannot prove
installation or restart. Finder can help diagnose a lost click but cannot explain away repeated misses. A deadline alone
cannot establish a permanent failure. Keep the current optional automated test's P2 stops because a feedback send may
still be in progress. Leave the product, release gates, test scope and other recovery policies alone.

## Implementation and proof

Work inside `releasing/mac-vm-test/`. These are suggested PR boundaries. The outcomes and evidence are required.

1. **Prove the install and relaunch.** In `trial_guest.py` check the complete log message
   `updater: {tag} is installed; a restart finishes the update` for the candidate wherever pending requires updater
   evidence. Preserve log prefixes, supported tag spellings, independent version checks and manual installer paths. In
   `test_trial_guest.py` accept the full message and reject a different release, a fragment, and the real
   skipped-install line with the tested version in the installed position, even with matching disk state.

   Use `track_desktop` to compare the override launch with the previously verified app before replacing its identity.
   Require a changed process (PID and start time as a pair) on quit and reopen for the test update source. Enforce this
   in independent host replay in `skydive.py` as well as live checks. Keep the new identity through installation until
   the actual update restart. Fix the simulated sequence in `test_skydive.py` and exercise replay with otherwise
   convincing receipts for an unchanged process, a missing identity and a genuine relaunch. Cover other callers
   including trial replay so ordinary launches and restart checks still work.

2. **Judge the window measurements in both modes.** Align `checkpoint_contract.py`, `skydive_assignment.py` and the
   affected sections of `RECIPE.md` and `BRICK-TEST.md`. Finish all four double-click measurements even after an
   apparent miss, then complete the remaining observations. Keep separate failures and permission or uncertainty stops.
   Never retry a gesture to improve the trace.

   In `guest_tester.py` check the saved `managed-window-frames.json` on `could-not-run` too. Carry the result through
   validation and export as a product failure when a complete attributable trace proves broken zoom, even if the agent
   blames delivery. Reuse `window_geometry.py`'s `require_window_trace` and `require_frame_changes`. Retain the ten
   distinct image observations, window and process identity, intermediate samples, drag and stationary-control checks
   and the normal pass requirements. Missing or incomplete measurements alone leave an inconclusive run inconclusive.
   Never turn malformed evidence into a pass or a proven zoom failure.

   Two or more missed toggles on complete evidence fail even with an unresponsive Finder. One miss can be excused only
   when the other toggles show real enlargement and restoration and the delivery check also fails. Keep that outcome
   inconclusive. A working Finder leaves the observed failure in force. A miss can shift the remaining toggles by one.
   Preserve the independent checks for other frame violations.

   In `skydive_commands.py`, `trial_commands.py` and `skydive_control.py`, make the final measurement after one isolated
   missed double-click direct the operator to check Finder by double-clicking an unselected folder icon in icon view.
   The panel must show a distinct instruction without STOP, success, a retry or an unintended next action. Preserve the
   evidence for independent reconciliation in `skydive.py`. Distinguish this case from other `NoGestureEffect` cases
   such as a lost drag. Keep real stop signals intact. The button caption counts too. In `skydive_control.swift`, `show`
   currently labels an empty-token response “Stopped” unless the status starts with “Complete”.

   Exercise the actual final button response and replay as well as native result handling. Test clean traces, one miss
   at different positions with both Finder outcomes, multiple misses despite a blocked report, control motion,
   incomplete measurements and invalid provenance. Verify the retained verdict, not just the geometry helper's
   exception.

3. **Explain an extra upgrade timeout.** Preserve the last observation at the deadline in `guest_ui.wait_running` and
   carry it through the extra upgrade's failed step, `trial_commands.retained`, fixed failure messages and transfer into
   the operator's saved report. Include expected version, whether a replacement app was observed, last installed and
   bundle versions and observed local supervisor versions. Distinguish the app, service, both and unavailable
   observations without guessing the running app's version from disk. Export only bounded validated version data and
   fixed status messages. Exclude arbitrary guest text, exception strings, command output and paths. Keep the timeout as
   could not run and stop that upgrade run. Preserve the separate P0 readiness and local service checks.

   Use a controlled clock and simulated observations to test app-only, service-only and joint delays, missing data,
   hostile free text, and readiness before the deadline. Read the exported report without guest files and verify both
   the diagnosis and the original stop behavior. Remove the entire covered `TODO.md` entry in this last code PR.

In each fixing PR remove or narrow any covered `review_feedback_queue/` item per its `AGENTS.md`. Keep
`.agents/validation.md` and `.agents/run-all-tests.md` current in the same change as check or test script changes.
Follow `AGENTS.md`, "Tests and validation", including the portable brick-test harness in `.agents/validation.md`,
evidence recording and instruction checks. Use portable simulations. Do not run a release, launch a VM, touch a live
installation, publish or promote anything.

## Execution

First verify that the nearest Git worktree or jj workspace containing the session's working directory belongs to
`scode/farhelm` (a Git file counts). On mismatch stop before writing anything, including the log, without trying an
enclosing checkout. Report the need to start in a Farhelm checkout. Resolve project paths from the checkout the
executing session runs in. After claim, immediately find the record with
`cargo xtask records path plan/mac-release-test-evidence` per `plans/.agents/outside-files.md`, "Files outside the
repository". Invoke `agent-resumeable` on its resolved absolute `log.md` path. Read any existing log and reconcile it
with repository state and open PRs before resuming. Start fresh only if absent.

Immediately after resume and before delegating, resolve the installed `scode-build-goal` skill's `scripts/watchdog` with
`realpath`. Follow its "Resource watchdog" instructions throughout, including verification, observation, sampling,
checks, recovery, fallback, handoff and shutdown. Keep `farhelm-plan-mac-release-test-evidence-watchdog.json` in the
executing checkout's parent directory. Watch the checkout, home, system temporary directory, status directory, scratch
and any additional worktree or build filesystem every 60 seconds at default thresholds. Verify on throwaway status files
at five seconds with synthetic alert, sampler death and stale heartbeat. Arm the observer first and then sampler through
the harness mechanisms. If unavailable or verification fails log the fallback and run the background sampler with
explicit checks. Check before every workload launch and at boundaries. Pause launches on shortage or monitor failure
until owned resources are freed or monitoring restored and the check passes. Missing Deno or persistent failure blocks
launches. Record handles, paths and delivery method, reconcile old monitors on resume and stop only your own monitors at
completion.

Use no-workhorse mode. Stop any active galaxy-brain workflow. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate implementation to a weaker model or lower effort. Same-model, same-effort help is
optional for bounded work when it saves time without compromising quality. Isolate conflicting work in separate
worktrees or jj workspaces and integrate it yourself. Use `scode-harness-shellout` for non-native models. The named PR
review and the checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from delegation restrictions.
These include the resume check, blocked-question and report cold reads, spec-compliance review and applicable
user-facing text review.

Follow `plans/.agents/executing.md`, "Executing one plan". Use `jjstack` for a small linear stack from `main@origin` or
this plan's own resumed PRs only, with bookmarks `plan/mac-release-test-evidence/<nn>-<short-name>`. Restructure
corrections into the owning PR, including resumed work. Open drafts only. Never mark ready or merge. Follow `AGENTS.md`,
"Conventional Commits" and "Changelog fragments". Never edit `plans/`, `website/src/content/docs/` or
`scripts/docs-shots/`.

Before finishing each PR require one fresh-context **opus high** reviewer. Supply the checkout root, range or bookmark,
acceptance criteria, applicable test-authoring checklist verbatim, private findings path and this charter. Review
correctness, bugs, unhandled cases, invariants and acceptance criteria, design fit and simpler options, and idiomatic
use of each language. Write findings to the named file in severity order, giving file, quoted code, issue and smallest
fix. Edit nothing else and leave VCS state untouched. Address findings before continuing.

### Reassess departures

Before a substantial departure or another repair round after repeated corrective reviews, reassess necessity at an
existing checkpoint where possible. Use a fresh reviewer at your model and effort. Supply the original request,
decisions, outline, current diff, constraints, relevant code, proposed change, reason, simpler alternative ruled out and
private findings path with this charter.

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

Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and unfinished work at handoff. Decide
routine choices within scope, including close reuse calls after reassessment. Log major choices and alternatives as
DECISION. Remove unnecessary machinery while keeping agreed behavior. Follow `plans/AGENTS.md`, "Unattended means no
questions". Never ask anything in conversation, even optional questions or offers. For material expansion, a weakened
guarantee or omitted requirement without an agreed fallback, block per `plans/.agents/executing.md`, "Executing one
plan", and continue independent work where possible. Put follow-ups in the report. Neither a log nor a review grants
authority.

The goal is complete when the open draft stack meets the acceptance criteria and latest `## Decisions` entry if present
and every PR has passed review. Deliver the report as the closing step.

## Spec compliance

### Must honor

- **R-N25GD, R-656ZK** — preserve title-band drag, zoom, restoration and control interactions.
- **R-03PZA, R-0HWDW, R-8JGY2, R-YPVHK, R-A2W40** — preserve automatic and on-demand update behavior, verification and
  waiting updates.
- **R-NR7SZ, R-R5MY8** — distinguish the running application from the installed update and preserve restart semantics.
- **R-B5G4J, R-JRNFM, R-J5S4Z, R-EDQ5V, R-WVX02** — preserve launch-specific override selection, verification and
  removal.
- **R-SQDGV, R-K6TGZ, R-V1563, R-SY6RS, R-QG9WJ** — preserve normal quit, supervisor independence and orderly handover.
- **R-4ZYPQ, R-0PJT2, R-YSM2V, R-19ZMS, R-SMXDR** — preserve installation evidence and the distinction between the
  on-disk application and its running process.
- **R-MXG3S, R-BK4VE, R-S8TNV, R-8TBZK** — preserve independent supervisor version and identity evidence.
- **R-Q1FGJ, R-JPMV3** — preserve upgrade-floor coverage and existing compatibility decisions.
- **R-R73TB** — translate measurement, automation and timeout outcomes according to their actual evidence.
- **R-JZ3D1, R-6HKFY, R-AZJV7, R-WT3JB** — preserve tooling isolation and process-lifetime assumptions and validate the
  demonstrated evidence boundaries.

### Must change

None. The release test procedure and fixtures change within existing contracts. No product, module or shared rule
changes are planned.

### Concerns

- R-3BX7G and R-6D400 — no wire, version, host adoption, replay or session compatibility change.
- R-RDJKN and R-C5698 — no new fetch, feedback, release-site, installer, updater, bundle layout or uninstall behavior.
- R-ZM4W8 and R-QMPWJ — no product persistence, restart, older session or resumed conversation change. Internal evidence
  does gain timeout fields and changed simulated identities. Keep the writers, readers and fixtures together under the
  same-checkout procedure in `releasing/mac-vm-test/BRICK-TEST.md`. No product snapshots change.
- No public Rust API, schema, agent-facing CLI or terminal change. Only release test instructions, internal results and
  operator prompts change. No outbound connection, new trust or credential flow, destructive action, harness or provider
  dispatch. Preserve the existing guest data boundary.
- Existing release tooling owns these files. No new dependency, shared participant, contract edit, mapped product docs
  change or downstream product obligation. Recheck actual routing, manifests, consumers and comment scope at execution.

Run the whole-stack review once under `plans/.agents/executing.md`, "Executing one plan", step 11. Follow
`.agents/spec-compliance-review.md`, "Repeating a review". An unlisted rule change needing maintainer approval blocks.
Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
checks.

## Release note

No release note needed.
