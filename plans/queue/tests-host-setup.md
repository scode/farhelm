# Tests: host setup and updates

When you confirm a setup or an Update of a Linux host and its address now leads to a different machine, Farhelm notices
a different processor type, home folder or folder for the supervisor's startup file and stops, as it already does for
Macs. The rest of the plan repairs tests of host setup, Update and Uninstall that would have kept passing if the
protection they are named after had broken.

## Goal

For someone using Farhelm:

- Confirming a setup or an Update of a Linux host where no supervisor answers fails, with nothing changed on the host,
  when the host now has another processor type, home folder or systemd unit folder than the plan was made for, or no
  longer meets the requirements for setup. The message says that the host changed and to start setup or Update again, or
  names the requirement. Macs keep the check they have.

For the tests, each bullet names the promise that is now guarded. Each repaired test was seen failing with its guard
taken out, as "Proving a repaired test" below describes.

- A Mac supervisor's launchd configuration: losing any setting, such as starting at login or the program search path,
  fails a test.
- The Mac reboot measurement no longer fails only because its observation window reached its normal end.
- A setup command that runs too long or prints too much is stopped together with what it started in the background.
- Confirming Take over while adding a host makes the next connection ask for control, once.
- An Update planned before a sandbox was suspended is refused at confirmation.
- Uninstall of a Tailscale host whose supervisor has already stopped is refused when the name leads to another machine.
- Uninstall is refused when the machine reports another Farhelm installation than the recorded one.
- The opt-in test on a real remote machine fails when Update skips copying or installing the program.
- The safety net that removes a failed test's systemd units is what cleans up in its own test.
- The clean-up of old temporary install files leaves links and files with a second name alone, however old they are.
- Each setup step reaches the screen when it changes, not at the next unrelated update.
- Leftovers of an interrupted download are removed at the next use, also when another platform's files are fetched.
- Each size limit on checksum and saved control files fails its own test when it is removed.
- A saved download that cannot be read is fetched again.

## Outcomes

- `linux-setup-skips-host-recheck.md` (`fix code`, PR 1): inspect again on Linux too and compare processor and home
  folder. The entry also allows narrowing R-1NQV8 to Macs; this plan fixes the code.
- `abandoned-download-sweep-test-misses-part-files.md` (`fix code`, PR 2): plant the partial files of another platform's
  download than the one requested.
- `checksum-size-limit-tests-pass-without-limit.md` (`fix code`, PR 2): test each check alone: a false announced length
  with a small body, a stream with no announced length, and an oversized saved file that would otherwise be accepted.
- `unreadable-cached-binary-test-never-reads.md` (`fix code`, PR 2): use a regular file without read permission, and
  skip the case when the test runs as root.
- `staging-sweep-hard-link-test-too-fresh.md` (`fix code`, PR 2): give the hard link and the symlink an old modification
  time, as the stale file has.
- `uninstall-different-identity-untested.md` (`fix code`, PR 3): add a case with a different non-empty identity to the
  existing test and cite it from the rule.
- `offline-uninstall-peer-check-untested.md` (`fix code`, PR 4): add an unconnected case with a changed peer to the
  existing test.
- `stale-update-plan-lifecycle-check-untested.md` (`fix code`, PR 5): add an update-plan case to the existing test that
  confirms an older setup plan.
- `add-host-takeover-test-omits-request.md` (`fix code`, PR 5): let the test's fake host answer and assert that the
  connection asked to take over exactly once.
- `step-progress-test-ignores-feed.md` (`fix code`, PR 5): take the revision once the run is admitted and assert that a
  step change alone raises it.
- `timeout-kill-test-asserts-only-text.md` (`fix code`, PR 6): reuse the transfer test's check that a started child
  process is gone.
- `unit-guard-failure-cleanup-untested.md` (`fix code`, PR 6): let the planted failure bail out without cleaning up, so
  that only the guard's `Drop` can do it.
- `remote-update-test-accepts-skipped-install.md` (`fix code`, PR 6): assert that the copy and install steps ended as
  completed, not skipped.
- `mac-supervisor-plist-test-omits-settings.md` (`fix code`, PR 7): compare the whole generated configuration with an
  expected text. The untested start variant stays out.
- `mac-reboot-measurement-last-observation-times-out.md` (`fix code`, PR 7): end the window when less than one
  observation's budget remains, or give every observation a fixed budget.

None of these entries states a size gate.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, all of 2026-12-24:

- On tests that cannot catch what they claim to: "Fix the ones with an obvious repair that guard real behavior, drop the
  rest". Repairs that would need new test machinery are out.
- On faults in the maintainer's own tools: "Fix what gives a wrong result, touches your own settings or gets stuck, drop
  the rest". This covers the reboot measurement and the unit guard.
- On adding, updating, removing and resuming hosts: "Fix all, and let a container host's address change". This covers
  the Linux recheck.

The planner's:

- The Linux recheck is built instead of narrowing the rule, because the existing Mac code does it once its platform
  condition is gone.
- It compares processor, home and the path of the service file. The entry's criteria name the first two. The third is a
  fact the plan relies on as well (R-FPR86): it is frozen in the plan's actions, and the layout derives the current one
  from the same inspection answer. The distribution name is not compared, because it is only shown to the user.
- The recheck runs only when no supervisor answers, as on a Mac. When one answers, its recorded identity is compared, as
  today.
- R-1NQV8 now says that it applies when no supervisor answers. The code never compared these facts otherwise, and the
  outcome covers only that case.
- An older Update plan is tested against a suspended sandbox only, the one case the outcome asks for. A sandbox being
  deleted is refused by the same line of code.
- PRs 5 and 6 group small test repairs that share `provisioning.rs` and its fixtures, not one product function.
- Every observation of the reboot measurement gets the fixed budget the baseline observation already has. The other
  option would drop the last observation. The window can end one budget later.
- The rest of the plan changes no product code. A repaired test that turns out to fail on today's code has found a
  product fault: log it and block that outcome, and do not weaken the test.

## Implementation outline

Paths below are under `crates/farhelm-helm/src/`. `provisioning.rs` holds most of the tests.

### Proving a repaired test

For every repaired or added test in PRs 2 to 6 and the configuration test in PR 7, remove or invert the named guard in
the working copy, run that one test through `scripts/record-test-run.py`, see it fail for the expected reason, and
restore the guard. Log guard and result. No mutation is ever committed. Two exceptions cannot be run without a
particular machine: the real SSH test, when no target from `scripts/test-provision-centos.sh` can be used, and the Mac
reboot measurement. For those, read and compile, and say in the report that they were not run.

### PR 1: recheck a Linux host before setup or Update

- In `revalidate` (`provisioning/service.rs`), both `ProbeObservation::Absent` arms (Add and Update) call
  `backend.inspect` and compare the answer only under `if pending.plan.host_arch.is_macos()`. Remove that condition from
  both. Nothing else in the flow moves.
- `ProvisioningPlan::matches_mac_reach` (`provisioning/plan.rs`) already works for Linux: it compares processor, home
  and the launchd domain, which neither side has on Linux. Rename it `matches_reach` and let it also compare the service
  file's path: the one in the plan's `EnableSupervisor` action (on a Mac, `StartLaunchAgent`) with
  `self.layout.uninstall_paths(&reach).unit_path`, which the callers in `service.rs` pass in. That function builds the
  path the way `PlanLayout::plan` does and honors the layout overrides the real-transport tests use; comparing with
  `reach.user_unit_dir` directly would refuse those. A program or data path registered for the host does not affect it.
  Correct the comments on the function, on `host_arch` and in the two arms, which speak of Macs only: give the local
  reason and cite R-4G4QQ. The doc comment of `start_update` lists what confirmation rechecks; add the repeated
  inspection when no supervisor answers.
- The two messages lose the word Mac: "the host changed while setup was waiting for confirmation. Start setup again."
  and "the host changed after Update was planned. Start Update again." The existing Mac test looks for "target changed";
  adjust it.
- A Linux host that no longer meets the setup requirements now fails with the inspection's own reason, because the same
  call reports it. The cost is repeating the inspection's few read-only commands over the connection the confirmation
  already uses.
- Not built: a check when a supervisor answers, more compared facts, or a new stored field.
- Tests: move the part of `confirmed_mac_provisioning_refuses_a_new_app_or_changed_target` that plans a setup and an
  Update, changes the inspection answer, confirms both and expects two failures and no operation into a helper. Keep the
  Mac test's name, which three rules and `host-updates-land-safely` use. A new
  `confirmed_linux_provisioning_refuses_a_changed_target` calls the helper for a changed processor, home and unit
  folder, and for a host that no longer meets the requirements (`ReachOutcome::Manual`), which must fail with that
  reason. It fails today, because the runs proceed. The other setup and Update tests keep their constant inspection
  answer and are the check that an unchanged host still goes through.
- Rules: R-FPR86, R-4G4QQ, R-1NQV8, R-CAMDZ, R-0GZCQ. Changelog fragment, `kind: fixed`.
- Uncertain: whether a test that lists exact backend calls sees the extra "inspect". The peer test of Uninstall has such
  a list, but takes another path.

### PR 2: release files and caches

All in tests of `provisioning/release_payloads.rs`, except the last.

- `abandoned_staging_files_are_removed_on_first_use`: plant the `.part` and `.bin.part` files for
  `PayloadTarget::LinuxAarch64` while the test requests x86_64. The request then never touches those names itself.
  Guard: the sweep on first use.
- `an_oversized_sha256sums_is_refused_from_its_content_length`: use `Override::DeclaredLength(SUMS_MAX_BYTES + 1)`,
  which announces the length, sends no body and never ends it. Only the announced length can then cause the refusal. Put
  the request under a `tokio::time::timeout`: without the guard the test fails by that timeout. Guard: the
  announced-length check in `fetch_capped`. A stream without an announced length is already covered by
  `an_oversized_chunked_sha256sums_stops_reading_at_the_cap`; prove it and leave it as it is.
- `oversized_cached_control_files_and_markers_are_a_miss`: change only the filler. The marker becomes its valid digest
  followed by whitespace past `MARKER_MAX_BYTES`, which trimming would accept. `SHA256SUMS.minisig` becomes its valid
  content followed by a line end and filler past `SUMS_MAX_BYTES`: the decoder reads four lines and ignores the rest.
  `SHA256SUMS` itself stays as a recovery case, with a comment that its signature would refuse it anyway. Guard: the one
  limit check in `read_capped`, which all three share.
- `an_unhashable_cached_binary_is_discarded_and_refetched`: a regular file with mode 0 and its valid marker. Assert as
  the premise that opening it fails, skip as root the way `remove_if_present_reports_a_removal_it_could_not_perform`
  does, and require a fresh fetch. The folder case stays covered by
  `a_cached_binary_that_is_not_a_regular_file_is_discarded`. Guard: the handling of a read error in the cache check.
- `directory_payloads_sweeps_only_idle_farhelm_staging_files` (`provisioning.rs`): age the hard link and the symlink
  itself with `utimensat` and `AT_SYMLINK_NOFOLLOW`, through one small helper that also ages the stale file. The young
  file stays the only fresh one. Guards: the file-type and link-count checks in `prune_stale_staging`
  (`provisioning/payloads.rs`), removed one at a time.
- Rules: R-XK3WH, R-6JSN8, R-7NVTN (no sweep is added or widened).

### PR 3: Uninstall and a different installation

- `uninstall_refuses_an_unverified_peer_and_a_foreign_unit`: run its identity part for no reported identity and for
  another non-empty one. Both are refused with the same message and no host action. Add the test to the rule R-G0382.
  Guard: `host_identity != row.host_identity` in `uninstall_plan` (`provisioning/service.rs`), weakened to refuse only a
  missing identity.
- Rules: R-G0382, R-3ZEX9.

### PR 4: Uninstall without a connection

- `tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift`: add an unconnected case. Take the fake host down,
  wait until it is unreachable, let the probe find nothing, and leave only the lib folder with the unit file gone and
  the unit inactive. Plan with the first peer, confirm with another: refused with "The Tailscale peer changed", no host
  action, and only the peer lookup among the recorded requests. Guard: the pinning in `uninstall_plan`'s arm without a
  connection.
- Rules: R-HMDVC, R-HG9BC, R-P5MAK, R-7AFVB.

### PR 5: confirmation and live progress

- `a_plan_made_while_running_does_not_run_once_suspended`: also plan an Update while the sandbox runs, and confirm it
  after the suspension. The run fails with "resume the sandbox first", without another probe or any operation. Guard:
  `require_provisionable_lifecycle` in the Update arm of `revalidate`. If a later check refuses as well, the missing
  probe tells them apart.
- `takeover_discovery_waits_for_one_user_confirmation`: make the first dial after the confirmation fail
  (`take_down_next_host`), wait for the host to be unreachable, script it to answer with the owned identity over a
  duplex peer, and retry. The peer reads the hello and must see the confirmed owner in `take_over` and the recorded
  identity. After the host connects, drop the connection; the next hello must carry no `take_over`. The reading pattern
  is in `an_owned_elsewhere_host_refuses_setup_update_and_uninstall`. Guard: the request in `take_over_discovered`
  (`provisioning/service.rs`) and its use once in `manager.rs`.
- `per_step_progress_and_feed_transitions_are_observable`: while the first step is held running and the new host's
  connection has settled, take the feed revision. Sample it again when the second step's operation begins, through the
  fake backend's `on_operation` hook, and require a higher value. Only `set_step` runs in between. Guard: the feed bump
  in `set_step`. Unrelated host activity could at worst hide a missing bump, never fail a good build, so repeat the
  proof run a few times.
- Rules: R-C4QBW, R-WP8W5, R-T95MM, R-3FF5Q.

### PR 6: real processes, units and machines

- `child_capture_bounds_output_and_reaps_timeouts`: in both cases the script starts `sleep 300` in the background with
  its output closed, then creates a marker file, and stays alive until it is stopped. Wait for the marker, assert that
  the child's process group is alive, start the capture, and afterwards wait with `wait_for_exit` for the group to be
  gone. `child_capture_does_not_wait_for_a_lingering_pipe_holder` beside it takes the group the same way, and
  `KillGroupOnDrop` cleans up after a failure. Without the marker, the 20 ms limit could stop the shell before it
  started anything. Guard: `terminate_child` ending the whole process group (`provisioning/backend.rs`), changed to end
  the child alone.
- `planted_failure` keeps its `UnitGuard` but only fails; `teardown_guard_runs_on_failure` first asserts that the unit
  was active. Correct both docstrings. Guard: `Drop` of `UnitGuard`. The proof run leaves the test's own unit behind;
  stop and remove exactly that unit, by its random name. No other unit is touched.
- `real_provisioning_case`: after the remote Update, assert that the steps `upload-farhelm` and `install-farhelm` are
  `StepStatus::Completed`, and correct the comment that says a completed run means the files moved.
- Rules: R-GK76R, R-2S9FC, R-AZJV7, R-JZ3D1.

### PR 7: Mac tests

- `plist_preserves_children_and_escapes_arguments` (`provisioning/macos.rs`): compare the whole output of
  `supervisor_plist` with one literal text, with arguments that need escaping. Keep the name, because rules cite it.
  Guard for the proof: drop `RunAtLoad`, then `PATH`.
- `provisioning/tests/macos_real_tests.rs`: pass the reboot measurement's observations the fixed 30 seconds of the
  baseline observation instead of what is left of the window.
- Rules: R-GGEHB, R-PRQAD, R-NX6ZY, R-WV8T7. R-5Z512's untested start stays out, as the outcome says.

## PR stack

| # | Bookmark                     | Findings                                                                                                                                                                                 | Size           | Rule files                                                    |
| - | ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------- | ------------------------------------------------------------- |
| 1 | `01-linux-recheck`           | `linux-setup-skips-host-recheck`                                                                                                                                                         | about 60 lines | `crates/farhelm-helm/src/provisioning/CONTRACT.md`            |
| 2 | `02-release-file-tests`      | `abandoned-download-sweep-test-misses-part-files`, `checksum-size-limit-tests-pass-without-limit`, `unreadable-cached-binary-test-never-reads`, `staging-sweep-hard-link-test-too-fresh` | about 55       | none                                                          |
| 3 | `03-uninstall-identity-test` | `uninstall-different-identity-untested`                                                                                                                                                  | about 14       | `crates/farhelm-helm/src/provisioning/CONTRACT.md` (citation) |
| 4 | `04-offline-uninstall-test`  | `offline-uninstall-peer-check-untested`                                                                                                                                                  | about 20 to 55 | none                                                          |
| 5 | `05-confirmation-tests`      | `stale-update-plan-lifecycle-check-untested`, `add-host-takeover-test-omits-request`, `step-progress-test-ignores-feed`                                                                  | about 75       | none                                                          |
| 6 | `06-real-process-tests`      | `timeout-kill-test-asserts-only-text`, `unit-guard-failure-cleanup-untested`, `remote-update-test-accepts-skipped-install`                                                               | about 45       | none                                                          |
| 7 | `07-mac-tests`               | `mac-supervisor-plist-test-omits-settings`, `mac-reboot-measurement-last-observation-times-out`                                                                                          | about 35       | none                                                          |

PR 1 is a `fix`; the others are `test` and need no changelog fragment.

## Dependencies

None. These plans change nearby code or text, and either order works. The executor starts from what is on main, adds
only this plan's change, and lets a test follow the behavior and messages found there:

- `host-updates-land-safely`: moves the download before `revalidate`, extends the same Mac recheck test, changes the
  form of some refusals and R-FPR86, and adds a check of the installed version beside this plan's recheck in the Update
  arm. Both checks are needed; with both there, one inspection answer serves them.
- `host-uninstall-is-complete`: changes `uninstall_plan`, its inspection answer and the Uninstall fixtures. A connected
  host in a test then needs a matching data folder.
- `hosts-reconnect-with-reasons`: changes how refusals of the hello are reported and other rules in the same CONTRACT.
  The takeover request itself stays.
- `host-setup-questions-hold` and `host-commands-do-not-wait`: app and command side; no test of this plan is touched.
- `ssh-sign-in-completes`: changes the sign-in before the recheck and relies on R-4G4QQ and R-1NQV8, which stay true.
- `containers-leave-nothing-behind`: adds a check in `uninstall_plan`.
- `tests-installer-and-app` and `tests-helm-connections`: test plans for neighboring code, with no finding in common.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-host-setup`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-host-setup`, then invoke the `agent-resumeable` skill with that file's absolute
path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the version-control
state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-host-setup/<nn>-<short-name>`. Never mark a PR
ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-tests-host-setup-watchdog.json` in the parent directory of the executing checkout, never in the record.
Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory, and any
build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check` before
every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-FPR86, R-WXT75, R-KTTYS: one-use plans; planning only inspects, and confirming rechecks the facts the plan relied on
  before any planned action, within the limit R-1NQV8 states for a supervisor that answers.
- R-CAMDZ, R-5SQ6A: a Mac is still checked again for the desktop app.
- R-5TGQN, R-WSXKJ, R-AV7W7: a Linux host without a usable user manager or payload is refused, saying what it needs; a
  distribution is never a reason to refuse.
- R-JSKTR: the operating system is identified before any systemd command.
- R-S6Q48, R-320WH, R-HDW0V, R-XERNH: admission, locking and sign-in keep their order; the recheck comes after them.
- R-5JEKM, R-36WYV, R-0AYHN, R-DMXPN: an answering supervisor, also one with another protocol version, is handled as
  today.
- R-R7GRE, R-GK76R, R-2S9FC, R-CTVMY: a rerun on an unchanged host still converges; upload and install stay separate
  steps, skipped only for identical files.
- R-ZXJSR, R-6WP69: an automatic Update refused by the recheck is an ordinary failed attempt.
- R-MXNY1, R-PHV9M: no installation identity check is added for a changed entry, and Update keeps the recorded program
  and data paths.
- R-A3EK3, R-361EN: the recheck needs no root and nothing beyond SSH access.
- R-YG39B, R-GR876, R-B0KKN: one confirmed action starts the run, and dialog and progress show the same frozen steps.
- R-39HEM, R-R4XDT: automatic updates keep their skips and run one at a time.
- R-D9RM5, R-RZVT2: Uninstall's plan and its pointer to Remove stay.
- R-AZHTV, R-77V0C: transfers keep only a stall limit.
- R-0GZCQ: a refused run shows an error the user can act on.
- R-C4QBW, R-WP8W5: suspended, stopped, changing and deleting sandboxes are refused before any probe.
- R-T95MM: control moves only after the user confirms.
- R-G0382, R-3ZEX9, R-HMDVC, R-HG9BC, R-P5MAK, R-7AFVB, R-SJSYW, R-X4H7J, R-C8FF5: Uninstall's identity, peer, session
  and offline checks stay as they are.
- R-GGEHB, R-PRQAD, R-NX6ZY, R-WV8T7: the expected text in the Mac test states what these rules say.
- R-XK3WH, R-6JSN8, R-5EK31, R-Q86B5: download checks and limits stay; only their tests change.
- R-3FF5Q: every step change bumps the feed.
- R-7NVTN: no sweep is added or widened.
- R-AZJV7, R-JZ3D1: tests signal only processes they recorded themselves, within the run.
- R-WKWRY: clippy stays green for all targets.

### Must change

All follow from the outcomes. None needs the maintainer: no security boundary, cross-cutting principle or open product
choice changes, and the first makes a check stricter.

R-4G4QQ, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 1, follows from `linux-setup-skips-host-recheck`.

Current summary:

> R-4G4QQ: If Add or Update finds no answering supervisor on a Mac while revalidating, it repeats the desktop-app and
> reach checks before any planned action.

Proposed summary:

> R-4G4QQ: If Add or Update finds no answering supervisor while revalidating, it repeats the reach checks, on a Mac
> including the desktop-app check, before any planned action.

Current detail:

> ### R-4G4QQ: A Mac with no supervisor is checked again
>
> Beyond R-CAMDZ (the final probe finding no supervisor checks again for the desktop app before writing to the Mac): the
> reach checks are repeated as well, before any planned action.
>
> enforced_by:
> test:/crates/farhelm-helm/src/provisioning.rs::confirmed_mac_provisioning_refuses_a_new_app_or_changed_target

Proposed detail:

> ### R-4G4QQ: A host with no supervisor is checked again
>
> Beyond R-CAMDZ (the final probe finding no supervisor checks again for the desktop app before writing to the Mac): the
> reach checks are repeated as well, on Linux and Mac hosts alike, before any planned action.
>
> enforced_by:
> test:/crates/farhelm-helm/src/provisioning.rs::confirmed_mac_provisioning_refuses_a_new_app_or_changed_target,
> test:/crates/farhelm-helm/src/provisioning.rs::confirmed_linux_provisioning_refuses_a_changed_target

R-1NQV8, same file, PR 1, follows from the same outcome and from R-FPR86.

Current summary:

> R-1NQV8: A changed native target, home or launchd user fails revalidation; a new plan with those facts is needed.

Proposed summary:

> R-1NQV8: When Add or Update finds no answering supervisor while revalidating (R-4G4QQ), a changed native target, home,
> service folder or launchd user fails it; a new plan with those facts is needed.

Current detail:

> ### R-1NQV8: Changed native facts need a new plan
>
> enforced_by:
> test:/crates/farhelm-helm/src/provisioning.rs::confirmed_mac_provisioning_refuses_a_new_app_or_changed_target

Proposed detail:

> ### R-1NQV8: Changed native facts need a new plan
>
> When a supervisor answers, these facts are not compared. Add uses that supervisor as-is (R-5JEKM), or refuses when
> another helm owns it. Update compares its identity instead, if one was recorded or reported at planning; R-DMXPN has
> the skewed case.
>
> enforced_by:
> test:/crates/farhelm-helm/src/provisioning.rs::confirmed_mac_provisioning_refuses_a_new_app_or_changed_target,
> test:/crates/farhelm-helm/src/provisioning.rs::confirmed_linux_provisioning_refuses_a_changed_target

R-G0382, same file, PR 3, follows from `uninstall-different-identity-untested`. Summary and reason stay; the citation
becomes:

> enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_a_host_with_an_identity_problem,
> test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_an_identity_reported_for_a_host_with_none_on_record,
> test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_an_unverified_peer_and_a_foreign_unit

### Concerns

- R-3BX7G: no. No message, framing or hello changes; one test only reads the hello.
- R-6D400: no. Nothing about running terminal or agent hosts changes.
- R-RDJKN: no. What is fetched and from where stays; only tests of its limits change.
- R-ZM4W8: no. Nothing stored changes. Plans live in memory, and no field is added.
- R-QMPWJ: no. No path or launch of an existing session is touched.
- R-C5698: no. The launchd configuration and the installed files stay as they are; a test pins their text.
- What an older or newer component sees: no, as above.
- What survives a restart: no.
- Installer or updater layout, Mac bundle, release site: no.
- Command line or what an agent sees: no. A failed run's message in Hosts is the only changed text.
- Outbound connection, credential flow, trust decision or destructive action: no new one. The recheck repeats read-only
  commands over the connection the confirmation already uses, and it can only refuse.
- Per-harness or per-provider branch: no. A platform branch is removed.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 152888).
>
> ### What is done
>
> This plan makes Farhelm check a Linux host again when you confirm a setup or an Update and no Farhelm answers there,
> and repairs fourteen gaps in the tests of host setup, Update and Uninstall. It settles fifteen review findings.
> Everything is built and reviewed, and tested except for one measurement that needs a real Mac, in seven draft pull
> requests, [#6522](https://github.com/scode/farhelm/pull/6522/changes) to
> [#6528](https://github.com/scode/farhelm/pull/6528/changes). A finished draft of the delivery report is in the notes
> of the plan's record (`plan/tests-host-setup`).
>
> One step is left that this run can't do itself: the review of the wording.
>
> ### Question: how should the wording review be settled?
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account.
>
> The plan changes two messages. A setup or an Update shows one of them as the reason it failed, when the host turns out
> to be different at the moment you confirm. Until now only Macs were checked, so the messages spoke of a Mac. They now
> cover Linux hosts too. On 2026-12-24 you decided to fix all findings about adding, updating, removing and resuming
> hosts, and this check is one of them.
>
> - Setup, before: "the Mac setup target changed while awaiting confirmation. Start setup again." Now: "the host changed
>   while setup was waiting for confirmation. Start setup again."
> - Update, before: "the Mac Update target changed after planning. Start Update again." Now: "the host changed after
>   Update was planned. Start Update again."
>
> No other text in the app changes.
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer** (recommended).
>    The range is `3462c90d40f44bda418259d6b432da2c841a388f..1dd7a396aa5da79a64f4b993718039991b5ef920`. Earlier plans
>    that stopped for this reason were settled this way, on the machine of the agent that lands the plans. It needs
>    nothing from you while that machine is signed in, and one sign-in to Antigravity otherwise.
> 2. **Accept the two messages as they are, for this plan only.** The next agent delivers without the review, and the
>    report says so. The risk is small: each message keeps its shape and its advice, and names the host instead of a
>    Mac.
>
> If no machine is signed in and that can't change soon, take the second.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`3462c90d40..1dd7a396aa`, #6522 to #6528). Its findings follow in full. The list below says which to take. Keep the
meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Applying these findings needs no second wording review, also if you shorten the sentences as described below.
- Take both. The plan rewrites the two messages anyway, and today's words send the user to a control that the app
  doesn't have under that name.
- The suggested sentences are long. A shorter pair that says the same is fine, for example "This host is not the one
  that setup checked, or its user, folders, system or processor changed. Choose Re-run from the host's menu."
- First check in the app's code that the control is there, with that name, wherever each message can appear: in the
  host's menu, and in the Add host dialog when it is still open. If a place offers something else, word the advice so
  that it is true in all of them.
- Bring the changelog draft in line, as the notes after the findings say.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/farhelm-helm/src/provisioning/service.rs:3512` — Hosts panel -> open host row ->
   `Host setup Failed` (rendered standalone as both step 1's red failure message under `Create directories` and the
   muted run summary below the step list)
   - **Before**: `"the host changed while setup was waiting for confirmation. Start setup again."`
   - **After**:
     `"This host no longer matches what setup checked — another machine answered, or its user, folders, OS, or processor changed. Choose Re-run from this host's menu to try again."`
   - **Why**: Lowercase standalone error (nothing precedes it in either the failed step row or the run summary,
     violating composed-string hygiene); `"while setup was waiting for confirmation"` is inaccurate when the host
     changes during the post-confirmation download or when "Set up new hosts without asking" skips confirmation;
     `"the host changed"` leaves unclear what changed for either a different machine or a changed
     login/folders/OS/processor; and `"Start setup again."` does not match the control available once the host row is
     registered and the Add host dialog is closed — the host's actions menu offers `Re-run` ("Run this host's setup
     again"), whereas re-adding the same destination in Add host is refused as a duplicate. (No spec rule quotes this
     text verbatim; governed by `R-4G4QQ` and `R-1NQV8`.)

2. **Location**: `crates/farhelm-helm/src/provisioning/service.rs:3649` — Hosts panel -> open host row ->
   `Host update Failed` (rendered standalone as both step 1's red failure message under `Create directories` and the
   muted run summary below the step list)
   - **Before**: `"the host changed after Update was planned. Start Update again."`
   - **After**:
     `"This host no longer matches what Update checked — another machine answered, or its user, folders, OS, or processor changed. Choose Update from this host's menu to try again."`
   - **Why**: Lowercase standalone error (nothing precedes it in either the failed step row or the run summary,
     violating composed-string hygiene); `"after Update was planned"` refers to an internal planning step the user never
     sees because Update runs without a confirmation dialog; `"the host changed"` leaves unclear what changed across a
     different machine or changed user/folders/OS/processor; and `"Start Update again."` does not match the control
     label in the UI — the host's actions menu offers `Update` (and `Re-run`, which runs the same fresh Update). (No
     spec rule quotes this text verbatim; governed by `R-4G4QQ` and `R-1NQV8`.)

### Non-in-app notes (point 4)

- **Spec rules**: Neither `R-4G4QQ` nor `R-1NQV8` in `crates/farhelm-helm/src/provisioning/CONTRACT.md` (nor any other
  rule in `CONTRACT/` or the diff range) quotes either message verbatim, so no spec wording update is required.
- **Changelog draft** (`releasing/changelog.d/linux-setup-rechecks-host.md:5-7`): Not in-app text, but worth aligning if
  the findings above are folded in: `"by the time you confirm"` does not fit Update (which has no confirmation prompt)
  or skipped setup confirmation — `"before Farhelm makes any changes"` is true for both; and
  `"Farhelm says that the host changed and asks you to start again"` should match the updated in-app remedy (for
  example, `"Farhelm says the host no longer matches what was checked and asks you to try again from the host's menu"`).
