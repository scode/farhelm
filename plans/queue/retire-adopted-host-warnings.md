# Remove the old machine's failed-run warnings on Adopt

## Settled request

- **Remove the old machine's failed-run warnings on Adopt.** Clear obsolete step advice from failed setup and Update
  runs too. Keep the failure explanation and any newer run that began before Adopt completed. From plan
  `host-setup-update-and-uninstall-follow-ups`.

## Implementation and acceptance

Keep the fix in the helm. In the GUI, hosts.rs passes the retained run and any saved warnings separately to progress.rs.
The latter's run_section deduplicates only completed messages. Hiding all step advice whenever saved warnings are absent
would lose a failed run's advice before adoption and break the best-effort fallback for completed runs.

In crates/farhelm-helm/src/hosts.rs, adopt_host already captures run_before_adopt and calls clear_on_adopt only after
manager.adopt succeeds. Keep that order and the existing comparison under the provisioning memory lock. A replacement
can start before cleanup. No second guard, persistent field, lock across adoption, text matching, GUI filter or new task
is needed.

In crates/farhelm-helm/src/provisioning/service.rs, extend clear_on_adopt's completed Add and Update branch to failed
Add and Update too. Take only StepStatus::Degraded messages. Preserve step identities, order, names, statuses, skipped
information and failed-step messages. Clear the run message only for a completed run whose degraded messages were
removed. execute_actions builds its summary from warnings, whereas fail_action records the failure in both the failed
step and the run message. Preserve the failure even when the text happens to match warning text. Bump the feed once on
change. Leave no-ops, running work and the separate failed-uninstall removal alone. Update the helper's documentation
accordingly.

In crates/farhelm-helm/src/provisioning.rs, extend the fixtures around
adopt_retires_the_old_commands_but_keeps_the_completed_run and adopt_ends_only_the_failed_uninstall_pause. Exercise both
failed Add and failed Update with a degraded step followed by a failed step, a distinct run failure and unrelated
evidence, including a case with no saved warning. Use adopt_replacement and compare the entire resulting view against
the original with only degraded messages removed. Simulate delayed cleanup with a different previous run ID against
another failed run containing advice and assert full equality. Preserve completed and dismissed coverage. Use
ending_the_failed_uninstall_pause_wakes_a_scan's isolated feed setup to distinguish actual removal from unchanged failed
Update or repeated cleanup. No live host or timing-based race is needed.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the session (including a Git file) is Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If it isn't, stop before writing anything, including a log.
Never fall back to an enclosing checkout. All repository paths start at the root of the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/retire-adopted-host-warnings` record with `cargo xtask records path plan/retire-adopted-host-warnings` and invoke
`agent-resumeable` on its resolved `log.md`. A missing log means a fresh start. Otherwise read it all, reconcile with
the current claim, Decisions, bookmarks and open PRs, and resume under steps 5–7. Keep handoff material in the record's
`notes/`. Follow `plans/.agents/outside-files.md` for settings and pushes.

Immediately after log setup, before delegation, follow the full resource watchdog protocol in `scode-build-goal`, “What
the goal file must contain”. Resolve its bundled `scripts/watchdog` with realpath. Put
`farhelm-plan-retire-adopted-host-warnings-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile and stop any surviving sampler for this plan before starting your own. Verify alert, exit and stale
delivery with throwaway five-second runs. Arm observer before sampler using the skill's harness procedure or logged
background fallback. Sample every 60 seconds at default thresholds, covering checkout, home, system temporary directory,
status directory, session workspace for temporary files and any new worktree or build filesystem. Log paths, handles and
delivery method and carry them through handoffs. Run `check` before launches, on resume and at boundaries. Pause
launches on shortages or monitoring failure until corrected and checked, log unresolved blockers and stop owned monitors
at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate implementation or investigation to a weaker model or lower effort. Consider
bounded same-model, same-effort parallel work in isolated checkouts when useful. Integrate it yourself. The resume
check, cold reads of a block and report, spec-compliance review and final user-facing text review in `plans/AGENTS.md`,
“Sub-agents this file requires”, are exempt and keep their prescribed settings. Use `scode-harness-shellout` for
required models unavailable natively.

### Scope and decisions

Before a substantial departure or another round of repeated repairs, get a fresh-context review at your own model and
effort. Reuse an appropriate checkpoint. Give the reviewer the request, decisions, outline, constraints, relevant paths,
diff, proposed departure, why it's needed, simpler option ruled out and a private findings file. Use this charter.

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

Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and gaps. Remove unnecessary machinery.
Log consequential choices and alternatives as DECISION. Never ask in conversation, even for optional work. Decide
routine forks within scope. For an uncovered approval, expanded scope, weaker guarantee or omitted requirement, finish
independent work and block under step 10. A review or log entry grants no authority. Apply any later scope reduction to
code and checks. Put useful context and possible follow-ups in the report.

### Draft PRs and review

Use `jjstack` for a linear stack of small draft PRs on step 6's `main@origin` base or this plan's own resumed stack.
Never build on another plan or rebase mid-run or before delivery. Use
`plan/retire-adopted-host-warnings/<nn>-<short-name>`. Restructure the owning PR, including earlier runs, instead of
stacking corrections. Apply step 9 before each push. Never mark ready or merge. Only the queue script changes plan
state. Leave `plans/`, docs pages and screenshot specs untouched.

Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”, including targeted
regression checks and a final assessment of the combined diff. Remove the covered `TODO.md` entry in the last code PR.
Remove any open `review_feedback_queue/` item explicitly fixed in its fixing PR following that queue's rules.

Before finishing each PR require one fresh-context **Opus high** reviewer, with no author conversation. Supply checkout
root, range or bookmark, acceptance criteria, a private findings filename and the full test checklist for test changes.
Review general correctness, bugs, missed cases, invariants, goal compliance, design fit, simpler alternatives and
language idioms. Write findings only to that file, most severe first, with path, quoted code, defect and smallest fix.
Change nothing else, including VCS state. Address findings before moving on.

Done means the open draft stack passes every PR gate and meets the acceptance criteria and latest `## Decisions`, which
control on conflict. Finish reviews and deliver the report under step 11, then close under step 12.

## Spec compliance

Run `scripts/spec-for` on the actual paths and affected parts before editing. Check history, routing, consumers and
enforcement, and run `python3 -B scripts/spec-for check`. Apply every listed edit with the code it governs, keeping
summaries and details consistent. These routine changes follow directly from the settled request. No separate approval
is implied.

### Must honor

- R-QS055 and R-23V6X keep a refused linger step and its administrator advice visible on the installation concerned.
- R-ZCG2R, R-7RRYK, R-R0M7T, R-GR876 and R-0GZCQ keep the failed row open with its step history and concrete diagnostic.
- R-13RXQ, R-6V03Q, R-8TFXG, R-JPHQX, R-NBDPZ and R-QSNZS keep failure and uncertainty marks, saved-warning disclosure
  and acknowledgement distinct. Do not acknowledge a setup or Update failure as a side effect of scrubbing advice.
- R-39HEM, R-6WP69 and R-ZXJSR preserve failed Uninstall's separate pause and automatic Update's existing failure and
  retry behavior.
- R-NEN0F, R-B3258, R-3XSY1, R-MXNY1, R-NQMYN and R-3Y1Y9 preserve explicit adoption of the shown identity, the logical
  entry and existing transactional resets. Refusal or address editing cannot trigger cleanup.
- R-S6GA7, R-97TAW and R-448M9 keep cleanup in the router-owned task.
- R-3FF5Q, R-Q2CWP and R-6XCCZ keep the feed invalidation at mutation and the result visible before the reply.
- R-NCM7A, R-7D4YH, R-25TBR, R-T9NMW — Preserve entry identity, durable adoption, claim release and the distinction from
  an address change.
- R-7WGKD, R-FNM4N, R-KJ5VF, R-GNCXH, R-0WK6P — Preserve failure evidence, distinct connection errors, credential
  cleanup and optional linger.
- R-CM77P, R-S21X7, R-XJVWX, R-2CZJV, R-X9NQB, R-9Z36J, R-1AZV3, R-Y6P3D — Keep live advice, progress, required Update
  actions, attention and dismissal behavior.
- R-VBSGD, R-PQZHY, R-H800G, R-NY4Y2, R-G39MG, R-SHJD9, R-ZE775 — Keep host keys and publish the same facts through the
  existing channel.

### Must change

CONTRACT/hosts-provisioning.md R-ADE27. The 2026-12-26 decisions in spec-lore/HISTORY.md distinguish saved warnings and
their dismissal from failure marks. No current rule expressly covers degraded advice on a failed run after Adopt. The
fallback sentence also omits Adopt even though the completed case already clears it. The TODO settles this routine
extension.

Current summary fragment “A clean run or Adopt clears them.”

Replace with “A clean run or Adopt clears them. Adopt also removes the old installation’s warning advice from the steps
of a completed or failed Setup or Update. It keeps the failure explanation and leaves any newer run alone.”

Current detail “Saving the warning is best effort. If it fails, Farhelm logs it, the finished run still counts as done,
and the warning shows only in that run's steps in Hosts until Farhelm restarts or another run replaces it.”

Replace with “Saving the warning is best effort. If it fails, Farhelm logs it, the finished run still counts as done,
and the warning shows only in that run's steps in Hosts until Farhelm restarts, another run replaces it or the user
adopts a new identity. Adopt removes the old installation's warning advice even if a later step failed. Hosts keeps the
run, its step results and the reason it failed. A newer run that started while Adopt was in progress keeps its own
messages.”

Leave other clauses intact. Add the failed-run test to enforced_by under its actual name. No change to consent,
dismissal, discovery recovery, storage or failure marks.

### Concern checks

R-3BX7G and R-6D400 — No change to supervisor or host wire formats, snapshots or negotiation. R-ZM4W8 and R-QMPWJ — No
change to persisted data, defaults, restart survival or requirements on older sessions. R-RDJKN and R-C5698 — No change
to release services, installer or updater layout, uninstall reads or the Mac bundle. No new connection, credentials,
trust decision, destructive action or branch outside the harness and provider maps. No change to the taught agent CLI or
terminal content.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted rule change needing the
maintainer. Verified local wording and spec corrections do not restart ordinary review, scope reassessment or unaffected
runtime checks.

## Release note

No release note now; ask during the release.
