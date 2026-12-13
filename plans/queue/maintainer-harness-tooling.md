# Fix maintainer drift, brick-test, boat, and screenshot harnesses

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `maintainer-harness-tooling`
- Dependencies: none.

## The goal

Execute the 12 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/maintainer-harness-tooling/01-screen-fixture-publication-unrecover`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-screen-fixture-publication-unrecoverable-after-upgrade.md`
   (`review_feedback_queue/trailing-screen-fixture-publication-unrecoverable-after-upgrade.md`)
2. PR 02 (`plan/maintainer-harness-tooling/02-drift-runner-budget-too`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-drift-runner-budget-too-short.md` (`review_feedback_queue/trailing-drift-runner-budget-too-short.md`)
3. PR 03 (`plan/maintainer-harness-tooling/03-rotation-driver-echo-matches`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-rotation-driver-echo-matches-menu-row.md`
   (`review_feedback_queue/trailing-rotation-driver-echo-matches-menu-row.md`)
4. PR 04 (`plan/maintainer-harness-tooling/04-brick-override-launch-after`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-brick-override-launch-after-quit-fatal.md`
   (`review_feedback_queue/trailing-brick-override-launch-after-quit-fatal.md`)
5. PR 05 (`plan/maintainer-harness-tooling/05-brick-managed-envelope-feedback`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-brick-managed-envelope-feedback-guard.md`
   (`review_feedback_queue/trailing-brick-managed-envelope-feedback-guard.md`)
6. PR 06 (`plan/maintainer-harness-tooling/06-brick-addendum-checks-after`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-brick-addendum-checks-after-window-drag.md`
   (`review_feedback_queue/trailing-brick-addendum-checks-after-window-drag.md`)
7. PR 07 (`plan/maintainer-harness-tooling/07-docs-shots-marks-left`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-docs-shots-marks-left-after-failure.md`
   (`review_feedback_queue/trailing-docs-shots-marks-left-after-failure.md`)
8. PR 08 (`plan/maintainer-harness-tooling/08-drift-codex-server-outlives`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-drift-codex-server-outlives-killed-case.md`
   (`review_feedback_queue/trailing-drift-codex-server-outlives-killed-case.md`)
9. PR 09 (`plan/maintainer-harness-tooling/09-boat-harness-comment-and`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-boat-harness-comment-and-test-overclaims.md`
   (`review_feedback_queue/trailing-boat-harness-comment-and-test-overclaims.md`)
10. PR 10 (`plan/maintainer-harness-tooling/10-boat-pool-and-lease`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-boat-pool-and-lease-bugs.md` (`review_feedback_queue/trailing-boat-pool-and-lease-bugs.md`)
11. PR 11 (`plan/maintainer-harness-tooling/11-drift-and-screen-test`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-drift-and-screen-test-gaps.md` (`review_feedback_queue/trailing-drift-and-screen-test-gaps.md`)
12. PR 12 (`plan/maintainer-harness-tooling/12-codex-reviewer-drift-control`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-codex-reviewer-drift-control.md` (`review_feedback_queue/trailing-codex-reviewer-drift-control.md`)

### Acceptance criteria and execution complexity gate

Each PR must satisfy the verbatim **Completion criteria** recorded in its `TRIAGE_OUTCOMES.md` entry (quoted below under
`## Decisions already made`), the maintainer's 2026-12-13 planning answers below, and all applicable spec rules in
`## Spec compliance`.

**Execution complexity gate:** On every code-changing outcome, if implementing the fix reveals significant complexity
that this plan did not anticipate, stop before building complex unapproved machinery, push consistent earlier PRs, and
use `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10) to explain the cause so the maintainer
can decide whether to simplify, drop, or accept the complexity. This is a judgment gate on actual complexity, not a
line-count threshold.

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Complexity gate:** Actual-complexity gate only (block via `queue block` on unexpected significant complexity; no
  line-count gate).

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-screen-fixture-publication-unrecoverable-after-upgrade.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In scripts/capture-agent-screens.py:927-935, capture_harness computes
  `version = harness_version(version_argv)` and `target = FIXTURES_ROOT / name / version`, and only calls
  recover_fixture_publication(target); publish_fixture_pairs (lines 866-874) likewise only recovers `target`. Nothing
  else invokes recover_fixture_publication, and parse_args (lines 989-1004) provides no recovery flag or version
  override. Meanwhile, load_version_fixtures in crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs:121-140
  scans every version directory under the harness and panics if `.capture-publish` exists, printing "fixture publication
  is unfinished in <dir>. Run the capture tool again to recover it". docs/agent-screen-fixtures.md:45-48 says "rerun
  capture for the same installed version", which is prose rather than a spec acceptance. docs/harness-drift-tests.md:5
  and scripts/harness_upgrades.py confirm upgrades of claude and codex are routine. scripts/INTERNALS.md (R-Z9TZJ) has
  no rule accepting this gap. No runtime checks were executed.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Scanning every existing version directory for a leftover
  journal before capturing is a small, clean improvement in the capture script that makes the fixture test's recovery
  advice true even after routine agent upgrades.) on the 2026-12-12 triage page (submission 1). The maintainer requires
  an actual-complexity gate.
- Completion criteria: Update scripts/capture-agent-screens.py so capture_harness (and/or a dedicated --recover mode)
  scans all existing version directories under FIXTURES_ROOT/<harness> for an unfinished `.capture-publish` journal and
  runs recover_fixture_publication under each directory's version lock before capturing. Add a unit test verifying
  recovery of version A's journal when the installed harness reports version B, and update docs/agent-screen-fixtures.md
  (and the panic message in crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs if appropriate). If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-drift-runner-budget-too-short.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) for the source-level budget mismatch; live slow-day run duration remains
  unverified (no live drift runs executed). scripts/run-harness-drift.py:136-138 still enforces a single fixed
  `--timeout 720` for every drift category/harness, with an outdated comment sizing it for a base case's two turns and
  startups. For conversation_rotation (crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs and
  docs/harness-drift-tests.md:155-157), Pi and OMP run 6 turns (6 x 180s TURN_LIMIT = 1080s alone, plus 4 startups x 90s
  START_LIMIT and 60s COMMAND_LIMIT steps) and Codex/Muse run 5 turns (900s alone). For the Codex base case
  (crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:25-32, 305-516), commit 45b365c2a (#5219) shortened the
  probe's chain wait from TURN_LIMIT (180s) to CHAIN_LIMIT (30s, line 709), but also expanded codex_command_tree_probe
  to run a private shared server (DAEMON_LIMIT 60s + daemon_answers checks) and TWO probe sessions (positive + negative
  control, each with attach + two START_LIMIT 90s waits + shell mode + CHAIN_LIMIT 30s) on top of base_session's ~600s
  inner limits — so Codex base's worst-case inner sum still far exceeds 720s. Note also that base.rs:314
  (`DAEMON_SCOPE_MAX = "--property=RuntimeMaxSec=720"`) and docs/harness-drift-tests.md:75-76 both hardcode 720s, so any
  budget change must keep those aligned. No module spec rule governs the drift timeout.
- Decision: Accepted Q6 per-item recommendation (`fix code`: When a live drift run spends real vendor turns, getting cut
  off by an undersized outer timeout loses the exact step diagnostic and forces a re-run; sizing the budget per category
  (or raising it for multi-turn cases and aligning the Codex server scope cap) is a small, clean fix.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Size the per-case `--timeout` in scripts/run-harness-drift.py per category (or per
  category/harness) so multi-turn categories like conversation_rotation and the Codex base case fit their inner step
  limits, update the budget comment in run-harness-drift.py, keep `DAEMON_SCOPE_MAX` in
  crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs (if Codex base's budget changes) and
  docs/harness-drift-tests.md aligned, and update tests for scripts/run-harness-drift.py if applicable. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-rotation-driver-echo-matches-menu-row.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) in source; live partial-render timing and Muse menu highlight order remain
  unverified. In crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs:393-403, typing_step sets
  echoed = screen.matches(rotation.command).count() > baseline.command and returns Typing::Matched when echoed &&
  baseline.menu_open(screen, rotation). Real vendor slash menus render the command name on the same line as its
  description (as shown in the fixture at line 1626), so a single menu row increments both counts even if the composer
  holds only a prefix. Muse (lines 256-266) assigns identical menu descriptions ("clear terminal and start a fresh
  session") to /clear and /new. Unit test pre_prompt_checks_agree_with_the_declared_capture_timing (lines 1408-1445)
  asserts !rotation.menu.contains(rotation.command) while claiming "The menu line never contains the command, so the
  echo and the menu remain independent evidence", and an_open_menu_without_a_counted_echo_is_not_retyped (lines
  1650-1655) omits the command name from its menu row fixture. No module spec rule governs this drift-test matching
  heuristic (crates/farhelm/INTERNALS.md R-J8PDG/R-TX2BM/R-7241Y cover only private vendor config mirrors).
- Decision: Accepted Q6 per-item recommendation (`fix code`: Tightening the echo check to the composer line and making
  the unit fixtures realistic is small and prevents false passes (especially on Muse, where /clear and /new share a
  description) and flaky mid-burst failures.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update typing_step in crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs
  to check for the command echo on the composer line (independent of menu rows), and update the unit-test fixtures
  (including an_open_menu_without_a_counted_echo_is_not_retyped and
  pre_prompt_checks_agree_with_the_declared_capture_timing) to render realistic menu rows that include the command name.
  If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the
  cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-brick-override-launch-after-quit-fatal.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In releasing/mac-vm-test/guest_ui.py:203-204, structured Quit on an override
  update records 'override_quit' in self.operations.completed, and guest_ui.py notes Quit is asynchronous (the provider
  only acknowledges the key press). In releasing/mac-vm-test/guest_operations.py:751-755, perform() checks
  stopped['desktop_running'] and raises ObservationNotReady only when check in ('p2-announcements', 'reopen'); for
  update-discovery/update-relaunch (launch_override), it raises RuntimeError('quit the app normally through native UI
  before managed launch'). dispatch() (lines 487-498) treats non-ObservationNotReady exceptions as fatal via
  self.fail(...), closing the gate for the attempt. How often a model tester ignores the instruction to poll versions
  before calling launch_override is unverified from source. No module spec rule in releasing/CONTRACT.md or
  releasing/INTERNALS.md governs brick-test harness internals.
- Decision: Accepted Q6 per-item recommendation (`fix code`: It is a tiny consistency fix that prevents an unnecessary
  failed brick-test attempt if a tester calls launch right after quit.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: In releasing/mac-vm-test/guest_operations.py perform(), when launch_override sees desktop_running
  and 'override_quit' is in self.completed, raise ObservationNotReady instead of RuntimeError (mirroring
  reopen/p2-announcements), and add a unit test in releasing/mac-vm-test/. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-brick-managed-envelope-feedback-guard.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In releasing/mac-vm-test/guest_workflow.py:399-412, instructions() appends
  "Do not select Send feedback now or begin P2 early." to app-start and update-relaunch with the comment "The Send
  feedback guard stays on every startup checkpoint: the inline Welcome still offers Send feedback, and the live send
  belongs to P2 alone." That function builds only the plain envelope. managed_instructions() (lines 424-461) returns
  contracts['app-start'] (lines 458-461) and update_instructions()
  (releasing/mac-vm-test/checkpoint_contract.py:390-438) for update-relaunch, neither of which contains the Send
  feedback guard. test_guest_workflow.py:138-152 (test_every_plain_startup_keeps_the_tester_off_send_feedback)
  explicitly notes the managed envelope lacks the guard on candidate starts. Whether a model tester would actually click
  Send feedback unprompted during candidate startup is unverified. No spec rule governs brick-test instructions.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Adding one sentence to the managed startup instructions and
  updating the test is trivial and removes the risk of an accidental live feedback submission during early checkpoints.)
  on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Append the Send feedback guard to the managed app-start and update-relaunch instructions in
  releasing/mac-vm-test/guest_workflow.py and releasing/mac-vm-test/checkpoint_contract.py, ensure comments accurately
  match scope, and extend test_guest_workflow.py to pin the managed envelope too. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-brick-addendum-checks-after-window-drag.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In releasing/mac-vm-test/brick_test.py:327-333, required_checks() orders
  'fresh' as ... 'remote-terminal', 'addendum', 'window-drag' with the comment "Keep it after the addendum too, since a
  missing gesture ends the pass and those earlier checks use different input." However, add_check() (lines 1408-1421)
  inserts entry['required'][check_id] = {...}, appending extra-* checks after 'window-drag' in dict order. The
  dispatcher (lines 952-953) iterates entry['required'] in dict order, and require_no_failure() (lines 1456-1474)
  refuses further work after any non-pass bonus result. Thus any extra-* check added to 'fresh' runs after 'window-drag'
  and is skipped if 'window-drag' fails or cannot run. No spec rule governs brick_test.py ordering.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Small, clean fix that delivers the exact protection the
  recent window-drag reorder intended to achieve.) on the 2026-12-12 triage page (submission 1). The maintainer requires
  an actual-complexity gate.
- Completion criteria: Update releasing/mac-vm-test/brick_test.py so extra checks added via add_check() on the fresh
  pass run before window-drag (either by inserting before window-drag in add_check or ordering window-drag last at
  dispatch), and add a unit test verifying window-drag remains last after add-check. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-docs-shots-marks-left-after-failure.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In scripts/docs-shots/release-notes.py:486-497, restart_replace_bar marks
  each session in STOPPED_SESSIONS via mark_stopped_session, waits for "2 marked" and id:session-marked-start, and only
  returns clear_marks at line 497. In scripts/docs_shots.py:423-449, capture_pages runs cleanup() only after
  shot.steps(bridge) returns; an exception inside steps logs the failure and continues to the next shot. reset()
  (docs_shots.py:305-325) only sends Escape while layer-* entries exist and toggles hosts-panel / clicks
  session-terminal-tab-agent; it never clears session-list marks. Contrast terminal_tab_close
  (release-notes.py:515-539), which wraps post-mutation waits in try/except and calls close_tab() before re-raising.
  Minor unverified runtime detail: whether any subsequent shot's clicks happen to clear marks before capture (reset()
  itself does not, and the immediately following right_click_session right-clicks another row without clearing marks).
  No spec rule governs docs-shots cleanup.
- Decision: Accepted Q6 per-item recommendation (`fix code`: A few-line cleanup guard matches the pattern already used
  right below it in the same file and prevents one failed screenshot from contaminating later ones.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Wrap the marking and wait steps of restart_replace_bar in scripts/docs-shots/release-notes.py in
  try/except that clears any applied marks before re-raising (matching terminal_tab_close), or clear marks in reset() in
  scripts/docs_shots.py. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-drift-codex-server-outlives-killed-case.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:25-31,
  execute() runs base_session() first and then codex_command_tree_probe(). DAEMON_SCOPE_MAX (lines 310-314) is hardcoded
  to "--property=RuntimeMaxSec=720" with the comment "The whole case cannot outlive that limit, so neither may the
  server." In with_private_codex_daemon (lines 612-631), that fixed 720 s property is inserted into the transient scope
  created only once codex_command_tree_probe() begins. Because systemd counts RuntimeMaxSec from scope activation, if
  base_session() ran for T seconds before the probe started and the drift runner's 720 s timeout kills the test process,
  the detached private Codex server can live up to T additional seconds past the case's timeout (and similarly up to 720
  s after a Ctrl-C). Systemd's RuntimeMaxSec semantics are confirmed by documentation, not executed here. No spec rule
  governs this drift-test helper timeout.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Passing the remaining budget from case start is a few lines
  and makes the timeout match what the comment already promises.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs, either record the case start time
  in execute() and pass the remaining 720-second budget (clamped to a small floor) as RuntimeMaxSec to
  with_private_codex_daemon, or update the DAEMON_SCOPE_MAX comment (and docs/harness-drift-tests.md if it states the
  tighter bound) to describe the actual per-scope 720-second bound accurately. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-boat-harness-comment-and-test-overclaims.md`

- Outcome: `fix code`.
- Assessment: Both (2 of 2) sub-items confirmed on main (04a8d5a6). (1) c18/f1: In scripts/boat/boat-tests.ts:1013-1063,
  the target-directory test docstring still states "Pins when a link is made, that a path which would clobber the source
  or the tree is refused before anything is packed, and that the command lists what it creates for reset.sh before
  creating it", but the test calls only pure helpers (targetAlias, unpackCommand, warmTreeCommand). The actual pre-pack
  refusal lives in the untested import.meta.main block (lines 815-821) and runLease (lines 551-552); removing lines
  815-821 would leave all tests passing and delay refusal until sandbox unpack after build, upload, and reset. (2)
  c18/f2: scripts/boat/sandbox/reset.sh:9-11 still opens with "Nothing here touches /tmp/farhelm-tmp", directly
  contradicting lines 49-53 (pkill on recorded tree paths) and lines 65-70 (`sudo -n rm -rf -- "$path"` on recorded
  paths from $H/stage/tree, which for agent workspaces live under /tmp/farhelm-tmp) and the later accurate comment at
  lines 59-64. No spec rule governs these comments/tests.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Both fixes are tiny and prevent future maintainers from
  misreading what the root-privileged reset script deletes or assuming the pre-pack guard is pinned by tests.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In scripts/boat/sandbox/reset.sh, reword lines 9-11 to state that reset never wipes
  /tmp/farhelm-tmp wholesale, only the recorded tree and target symlink from the last unpack. In
  scripts/boat/boat-tests.ts, either extract the pre-pack path check from import.meta.main into an exported preflight
  helper and cover it in the test, or narrow the test docstring at line 1013 so it no longer claims to pin the pre-pack
  ordering. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 10: `trailing-boat-pool-and-lease-bugs.md`

- Outcome: `fix code`.
- Assessment: All 6 of 6 sub-items confirmed on main (04a8d5a6) (sub-item 4's external `boat` CLI
  exit-0-without-exit-frame behavior is unverified from source, though the missing code guard is confirmed): (1) g01/f1:
  runRenew (scripts/boat/boat-tests.ts:601-614) commits writeLease inside withPoolLock before running ensureTtl outside
  the lock, fails to exclude m.dirty (as does extend at line 835), and succeeds even with zero usable members in
  pool.json. (2) g01/f2: down() (scripts/boat/pool.ts:688-720) reads const pool = readPool() at line 689 before
  acquiring withPoolLock at line 690, deletes readPool() inside the lock (line 703), then checks listing.sandboxes and
  logs deleted count against the stale pre-lock pool (lines 713-719). (3) g01/f3: runRelease
  (scripts/boat/boat-tests.ts:618-634) prints the full doomed list as deleted (line 625) instead of excluding stuck, and
  prints "the lease had expired" (lines 626-630) whenever a.delete && !doomed.length && !lease.disposable even when the
  lease is live and releaseDeletions (pool.ts:400-405) returned [] because members were already gone or shared. (4)
  g01/f4: bexec (pool.ts:109-116) keeps r.code when !res.sawExit without forcing nonzero; if local boat exec exits 0
  without an exit frame, bexecOk (pool.ts:119-124) deletes the sandbox via markDirty and returns success, runExec
  (boat-tests.ts:769-773) deletes it and exits 0, and runRust (boat-tests.ts:367) checks only r.code === 0 without
  checking r.staged. (5) g01/f5: boat-tests.ts:811 sets config.budget = Number(a.budget) without validation; malformed
  input yields NaN so room < missing (pool.ts:603) is false and bypasses the budget guard (up --count at line 823 is
  similarly unvalidated). (6) g01/f6: create() (pool.ts:489-495) uses unguarded .map((l) => JSON.parse(l)) on boat new
  stdout, so a non-JSON or truncated line throws before writePool (line 494) records an already-emitted sandbox ID and
  hides r.stderr. No spec rule governs scripts/boat/.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Several of these bugs can silently leave billing sandboxes
  orphaned, extend broken sandboxes, or bypass the sandbox budget cap, and all six are small, self-contained fixes in
  two scripts.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Fix all six defects in scripts/boat/boat-tests.ts and scripts/boat/pool.ts with unit tests: (1)
  in runRenew, validate usable (!m.dirty) members, push TTLs before committing writeLease under withPoolLock
  (re-checking lease liveness), and skip m.dirty in extend; (2) in down(), read the pool snapshot inside withPoolLock
  right before deleteMembers and use that snapshot for post-delete verification and count; (3) in runRelease, exclude
  stuck from the deleted output and gate the expired message on !leaseLive(lease, now); (4) in bexec, force a nonzero
  code when !res.sawExit (and check staged in runRust); (5) validate --budget and up --count as positive safe integers
  and invert the claim() room guard to !(room >= missing); (6) parse boat new stdout lines safely with try/catch in
  create() so emitted IDs are recorded and stderr is surfaced. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 11: `trailing-drift-and-screen-test-gaps.md`

- Outcome: `fix code`.
- Assessment: All 3 of 3 sub-items confirmed on main (04a8d5a6): (1) g02/f1: in
  crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs:788-826, native_phase polls up to NATIVE_LIMIT
  (180 s) via settled_snapshot(env, id) without calling term.check(&screen, true).await?, so an agent crash/exit or
  refusal stalls for the full 3 minutes before failing with a generic missing-script/missing-witness timeout. (2)
  g02/f2: OMP_HELPER_SOURCE (subagent_rejection.rs:478-489) loops over (SIGTERM, SIGKILL), calls os.killpg(pid, sig),
  polls os.waitpid(pid, os.WNOHANG)[0], and breaks out of both loops once direct child pid is reaped—skipping SIGKILL
  for any surviving descendants in process group pid that ignored SIGTERM (contradicting lines 430-434 "Nothing it
  starts outlives it (R-NVVVC)"; systemd scope teardown on session Delete still acts as outer backstop on systemd
  hosts). (3) g02/f3: Session::idle_after (crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs:804-820)
  documents "Idle as [Self::idle] reads it, with the turn's evidence present", but checks only seen.reading ==
  anchored(ScreenState::Idle) && seen.status == SessionStatus::Idle, omitting !seen.workspace_trust_prompt &&
  !seen.claude_trust_prompt that Session::idle (lines 679-690) asserts.
- Decision: Accepted Q6 per-item recommendation (`fix code`: All three fixes are small and clean, make drift failures
  faster to diagnose, keep the helper cleanup honest, and ensure stuck trust flags after a turn cannot slip past the
  screen-status drift check.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity
  gate.
- Completion criteria: (1) Call term.check(&term.host.screen_tail(SCREEN_BYTES).to_lowercase(), true).await? in
  native_phase's polling loop in crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs; (2) in
  OMP_HELPER_SOURCE (same file), probe os.killpg(pid, 0) after reaping pid on SIGTERM and escalate to SIGKILL if any
  process-group member remains (handling ChildProcessError on waitpid); (3) include !seen.workspace_trust_prompt &&
  !seen.claude_trust_prompt in Session::idle_after (or share an is_idle predicate with Session::idle) in
  crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs. If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 12: `trailing-codex-reviewer-drift-control.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a68) by source inspection; no live Codex drift run executed. In
  crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:350-366, codex_command_tree_probe builds a LaunchSelection
  for LaunchHarness::Codex with permissions: None, model: None, effort: None, workspace_trust: None, and
  AgentHooks::None, then compiles it via farhelm_helm::compile_agent_launch (drift/mod.rs:1648).
  crates/farhelm-helm/src/launches.rs:458-463 (normalize_selection) fills omitted permissions via
  LaunchHarness::Codex.omitted_permission() -> Some(LaunchPermission::Guarded)
  (crates/farhelm-proto/src/launch.rs:622-639, per R-MH24P/R-53A55), and launches.rs:596-604 appends
  LaunchHarness::Codex.guarded_flags() (launch.rs:713-728), which since commit 3edd3e9d7 (#5293, per R-ANTM3/R-50PZM) is
  &["-a", "on-request", "-s", "workspace-write", "-c", "approvals_reviewer=\"auto_review\""]. Meanwhile the supervisor
  expands {farhelm_args} to ["--no-daemon"] with hooks off (agent_kind/mod.rs:1738, per R-ZW5KV/R-07Q6M/R-RA9ED). When
  the probe checks the running child's /proc/<pid>/cmdline at drift/base.rs:380 via check_child_lacks_words(&terminal,
  &["-c", "--dangerously-bypass-hook-trust"]) (drift/mod.rs:1079-1095, whole NUL-separated word match), "-c" triggers an
  immediate deterministic error before probe_shell_tree (line 383) or the negative control (lines 397-431) runs. Both
  base.rs:328-332 and docs/harness-drift-tests.md:65-66 still state that the omitted-permission Guarded launch has no -c
  override. Unverified without a live run: whether Codex's shared background server would accept -c
  approvals_reviewer="auto_review" in the negative control if line 380 were merely removed
  (spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md:33-41 notes Codex rust-v0.163.0 excluded
  non-allowlisted -c overrides from daemon mode, without recording approvals_reviewer). Note also TODO.md (## Immediate,
  not ## Planned) has "Move Codex launches off the deprecated `-c` flag" using --approve-for-me for Guarded, which would
  independently remove -c from Guarded launches once planned and landed.
- Decision: Accepted Q6 per-item recommendation (`fix code`: Fixing the probe is a small test-only change that
  immediately restores Codex's live process-isolation drift check and adds a fast unit check on the compiled probe
  launch so future launch-flag changes cannot silently break it again. Discarding is also reasonable if you plan to move
  Codex's Guarded mode off configuration overrides soon via the Immediate TODO item.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Update `codex_command_tree_probe` in `crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs`
  to launch Codex with `LaunchPermission::Custom` and
  `permission_flags: Some(vec!["-a", "on-request", "-s", "workspace-write"])` (preserving the no-`-c` and
  no-`--dangerously-bypass-hook-trust` assertion and the negative control for R-RA9ED/R-ZW5KV), add a non-ignored unit
  test verifying that the probe's compiled `SessionLaunch` carries `{farhelm_args}` and contains neither `-c` nor
  `--dangerously-bypass-hook-trust`, update the probe doc comment in `drift/base.rs` and the corresponding paragraph in
  `docs/harness-drift-tests.md`, and remove `review_feedback_queue/trailing-codex-reviewer-drift-control.md` and its
  `INDEX.md` entry. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## Implementation outline and requirement sources

Keep the three requirement sources below distinct during execution and review:

1. **Maintainer requests and settled decisions:** The verbatim `TRIAGE_OUTCOMES.md` entries and 2026-12-13 planning
   decisions in `## Decisions already made`, plus the approved rule texts in `## Spec compliance`. Only the maintainer
   (or a `## Decisions` entry added later) may relax or reverse these.
2. **Binding repository constraints:** `AGENTS.md` (especially "The live install is off-limits", "Sharing the machine
   with other agents", "Code rules", "Conventional Commits", "Changelog fragments", and "Tests and validation"),
   `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md`,
   `review_feedback_queue/.agents/execute-outcomes.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
   `.agents/test-evidence.md`, `.agents/test-authoring.md` (whenever changing tests or fixtures), and every applicable
   module spec in `## Spec compliance`.
3. **Planner-proposed implementation outline (below):** Repository-grounded guidance from the fresh-context planning
   scope review, identifying existing mechanisms to reuse, traps to avoid, and stack ordering. The executor may replace
   or simplify planner-proposed mechanics when a smaller coherent design still satisfies all maintainer decisions and
   binding constraints (logging consequential choices as `DECISION`).

### Planner-proposed outline and reuse guidance

All 12 outcomes are small, well-bounded maintainer-harness fixes with no new subsystems or spec edits, and no open user
decisions. Found two plan-level simplifications (drop 8 unedited citation-only files from draft.md's spec-for command to
cut ~113 KB of spec summaries and eliminate a false supervisor-wire trigger; place PR 08 right after PR 02 so shared
DAEMON_SCOPE_MAX / Codex base budget edits stay adjacent) plus targeted scope-narrowing and reuse guidance across 9 PRs
(skip --recover and screen_fixtures.rs edits in PR 01; use a small category override map in PR 02; filter non-menu lines
instead of adding composer-prefix tables in PR 03; keep one SEND_FEEDBACK_GUARD constant in guest_workflow.py without
touching checkpoint_contract.py in PR 05; insert before window-drag in add_check() rather than dispatch-only in PR 06 to
preserve retry_checkpoint/order_block ordering; clear stray marks in docs_shots.py reset() in PR 07; avoid extracting a
pure preflight helper that still leaves import.meta.main untested in PR 09; put the missing-exit-frame guard in
readFrames() and consolidate positiveInt() in PR 10; share Observed::is_idle() in PR 11).

Recommended stack order: keep one draft PR per outcome per review_feedback_queue/.agents/execute-outcomes.md, placing PR
08 immediately after PR 02 (and optionally PR 12 next) so shared edits to drift/base.rs (DAEMON_SCOPE_MAX / case budget)
and docs/harness-drift-tests.md stay adjacent. Narrow draft.md's spec-for path list to the 17 actually edited files
(drop launches.rs, launch.rs, harness_upgrades.py, guest_ui.py, screen_fixtures.rs, and the 4 unedited
CONTRACT/INTERNALS files).

- PR 01 (screen-fixture recovery): Extend capture_harness() in scripts/capture-agent-screens.py to scan sorted version
  directories under FIXTURES_ROOT/<harness> (guarded by publication_path_exists) and reuse lock_fixture_version() +
  recover_fixture_publication(); no new --recover CLI flag and no edit to
  crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs. Update docs/agent-screen-fixtures.md and add a
  cross-version test in scripts/test-capture-agent-screens.py.
- PR 02 (drift runner budget): Replace the fixed "720" in scripts/run-harness-drift.py:recorded_case() with
  DEFAULT_TIMEOUT = 720 plus a small category/(category, harness) override dict covering multi-turn cases exceeding 720s
  (conversation_rotation, subagent_rejection, and base/codex); align DAEMON_SCOPE_MAX in
  crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs and docs/harness-drift-tests.md, and update
  scripts/test-run-harness-drift.py. Do not add a Python->Rust timeout env var.
- PR 08 (codex server remaining budget — place right after PR 02): Record case start in execute() in
  crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs and pass remaining seconds from PR 02's Codex base budget
  (clamped to a small floor via a unit-tested pure helper) into codex_command_tree_probe() ->
  with_private_codex_daemon() for --property=RuntimeMaxSec=<secs>; update the comment and docs/harness-drift-tests.md.
- PR 12 (codex probe LaunchPermission::Custom — adjacent to PR 08): Extract codex_probe_selection(kind, home_entry) in
  crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs using LaunchPermission::Custom with ["-a", "on-request",
  "-s", "workspace-write"]; reuse it in both codex_command_tree_probe() and a new non-ignored unit test calling
  farhelm_helm::compile_agent_launch(); update base.rs:328-332 and docs/harness-drift-tests.md:65-66.
- PR 03 (rotation echo vs menu row): In crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs
  (Baseline::of and typing_step), count rotation.command only on non-menu lines (!line.contains(rotation.menu)) rather
  than adding per-harness composer-prefix tables to RotationSpec; update
  pre_prompt_checks_agree_with_the_declared_capture_timing's docstring and
  an_open_menu_without_a_counted_echo_is_not_retyped fixtures to include command names in menu rows.
- PR 04 (brick override quit-then-launch): In releasing/mac-vm-test/guest_operations.py:perform(), raise
  ObservationNotReady when operation == 'launch_override' sees desktop_running and 'override_quit' in self.completed
  (keeping RuntimeError without override_quit); add a unit test in releasing/mac-vm-test/test_guest_operations.py
  mirroring test_reopen_requires_a_quit_and_new_app_between_exported_samples.
- PR 05 (brick managed Send feedback guard): Define one SEND_FEEDBACK_GUARD constant in
  releasing/mac-vm-test/guest_workflow.py, use it in instructions(), and append it in managed_instructions() for
  app-start and update-relaunch (leaving checkpoint_contract.py untouched and preserving old-fixture's existing 'No
  session or feedback yet.'); extend test_every_plain_startup_keeps_the_tester_off_send_feedback in
  releasing/mac-vm-test/test_guest_workflow.py for managed=True.
- PR 06 (brick extra checks before window-drag): Insert check_id before 'window-drag' inside add_check() in
  releasing/mac-vm-test/brick_test.py (when 'window-drag' is present and unrecorded) rather than reordering only at
  dispatch, so entry['required'] stays canonical for retry_checkpoint() and order_block(); add a unit test in
  releasing/mac-vm-test/test_brick_test.py.
- PR 07 (docs-shots stray marks): Clear stray marks in reset() in scripts/docs_shots.py (if "session-marked-clear" in
  names: bridge.click("id:session-marked-clear"), reusing reset()'s snapshot pass alongside hosts-panel) rather than
  duplicating per-shot try/except in scripts/docs-shots/release-notes.py; add a unit test in scripts/test-docs-shots.py
  mirroring test_reset_hides_the_hosts_panel.
- PR 09 (boat reset comment & pre-pack test): Reword scripts/boat/sandbox/reset.sh:9-11; in scripts/boat/boat-tests.ts,
  either pin the real import.meta.main pre-pack refusal with a ~5-line subprocess invocation on a bad --repo in the
  existing Deno.test (line 1018) with zero new helper, or narrow the docstring at line 1013.
- PR 10 (six boat pool/lease bugs): In scripts/boat/pool.ts, add `if (!sawExit && code === 0) code = 1` inside exported
  readFrames() (reusing its existing unit test), move readPool() inside withPoolLock in down(), invert claim()'s room
  guard to !(room >= missing), and add a small pure parseNewFrames() (separate from readFrames) for create(). In
  scripts/boat/boat-tests.ts, extract one positiveInt() helper reused across --budget, up --count, lease --count, and
  docsMemberLimit --members; check r.code === 0 && r.staged in runRust(); filter !m.dirty in extend and runRenew()
  (matching execTarget(), pushing ensureTtl outside withPoolLock before re-checking and committing writeLease); exclude
  stuck from deleted output and gate the expired message on !leaseLive(lease, now) in runRelease().
- PR 11 (drift wait/cleanup/idle gaps): In crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs, call
  existing term.check() inside native_phase()'s loop and probe os.killpg(pid, 0) (handling ChildProcessError) in
  OMP_HELPER_SOURCE so surviving descendants escalate to SIGKILL. In
  crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs, add Observed::is_idle(&self) shared by
  Session::idle and Session::idle_after.

## Scope reassessment

Before implementing any substantial departure from the planner-proposed outline — for example a new parser, registry,
recovery protocol, compatibility layer, a new mechanism duplicating an existing one, or an unplanned generalization —
run a fresh-context review at your own model and effort with this exact charter:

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

Supply the maintainer's request and settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Reuse an existing review checkpoint where it can answer this question rather than adding extra
swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task, and if discovered mid-unit they must leave that part unimplemented and report the dependency honestly.

## Checkout check

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never walk past it to an enclosing checkout) has a remote pointing to
`scode/farhelm` on GitHub (SSH or HTTPS, with or without `.git`). If it does not, stop before the resume protocol, write
nothing (not even a log), and report the wrong checkout. Every project file path in this goal file is relative to the
root of the checkout you are running in.

## Resume protocol

Right after the checkout check (and after claiming the plan and reading the freshly fetched plan file from `main@origin`
with any `## Decisions`), obtain this plan's record directory with
`cargo xtask records path plan/maintainer-harness-tooling` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open `plan/maintainer-harness-tooling/*`
PRs exist on GitHub, read the entire log, all open `plan/maintainer-harness-tooling/*` PRs, and any `## Decisions`
section on `main@origin`, cross-check against GitHub (GitHub is authoritative for what was pushed), and complete the
resume check per `plans/.agents/executing.md`, "Executing one plan", step 7 before doing new work. If neither exists,
this is a fresh start.

## Execution mode

**No-workhorse mode** (explicit maintainer choice on 2026-12-13). Do not send any unit of your own decomposition to a
weaker model or lower effort than your own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point; if `scode-galaxy-brain` is already active when this run starts, this
explicit choice is the maintainer's instruction to stop it.

Same-model, same-effort sub-agents are allowed whenever they are likely to finish the work sooner without costing
quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and merging results back if
needed; you still own the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, the cold reads of Blocked questions and reports, and the mandatory
spec-compliance reviews — are exempt from any delegation restriction and run as fresh-context, read-only native
sub-agents at your own model. The per-PR review gate below runs at its demanded model and effort, and scope reassessment
runs at your own model and effort. When a demanded model is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan". Build a single linear stack based
  on `main@origin` (or on this plan's own open `plan/maintainer-harness-tooling/*` PRs when resuming, after a careful
  rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/maintainer-harness-tooling/<nn>-<short-name>` (for example
  `plan/maintainer-harness-tooling/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/maintainer-harness-tooling/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/maintainer-harness-tooling executor -m 'push <bookmark>'`), then push the
  bookmark, and log the pushed commit ID in `plan/maintainer-harness-tooling`'s `log.md` (`plans/.agents/executing.md`,
  step 9).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` when touching tests or fixtures).
  Note that `## Release note` below is for release curation, not a substitute for per-PR changelog fragments
  (`plans/.agents/executing.md`, step 8).
- Record each PR's jj change ID and bookmark in its graduated `TRIAGE_OUTCOMES_ARCHIVE.md` entry before creating the PR,
  then backfill the draft PR URL into the same commit and re-push via `jjstack amend`.

## Review gate

Before finishing any PR in the stack, run an independent review as an explicit demand: a **single fresh-context Opus 5.5
agent at high effort** (no skill, no swarm) with this complete general charter: review the PR's changes for general
correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design
(whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to a named file in the executor's scratch directory, most severe first, with
the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Launch the reviewer natively if Opus 5.5 at high effort is available as a native sub-agent, otherwise through
`scode-harness-shellout` (never hardcode a CLI command here; follow that skill's harness files). Give the reviewer the
full charter above, the repo root resolved at run time, the commit range or bookmark to review, the relevant acceptance
criteria (and `.agents/test-authoring.md` verbatim when the PR changes tests or fixtures), and a private findings file
path in your scratch directory. Address what it finds before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved via `realpath` at run time; requires `deno`)
per `scode-build-goal`, "Resource watchdog" and `plans/.agents/outside-files.md`, "Files outside the repository".

- **Status file:** `farhelm-plan-maintainer-harness-tooling-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/maintainer-harness-tooling`
  record directory.
- **Watched paths (`--path`):** the executing checkout root, your home directory, the system temp directory (`/tmp`),
  the directory holding the status file, your session scratch directory, and any worktree or build directory later
  created on another filesystem (restart the sampler with it added). Sampling interval: 60 seconds; default alert
  thresholds.
- **Verification and operation:** Verify the mechanism first on throwaway status files in your scratch directory
  (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`), then stop the throwaway runs. Arm observer
  first, then sampler (Claude Code Monitor tools at 30-minute timeout, Codex `skillette-codex-wake-on-exit`, or plain
  background fallback if neither mechanism is available or verification fails). Run `watchdog check --status <file>`
  before every new workload launch and at natural boundaries. On `ALERT`, `WORSE`, `STALE`, or `ERROR`, pause new
  launches immediately and reclaim owned worktrees/caches or restart a dead/hung sampler before resuming. Record monitor
  handles, watched paths, and delivery mode in `log.md`, reconcile any fresh earlier sampler on resume, and stop owned
  monitors when done.

## Decision logging

Log major design and implementation decisions in `plan/maintainer-harness-tooling`'s `log.md` as they happen with a
scannable `DECISION` label and the alternatives considered, especially choices that could reasonably have gone another
way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation: no direct questions, no harness question
tool prompts, no offers of extra work, and no turns left waiting for confirmation (`plans/AGENTS.md`, "Unattended means
no questions").

- **Routine implementation forks** within the agreed scope, settled decisions, and module specs are yours to decide:
  pick the simplest option that fits, log it as `DECISION`, and keep going. Remove unnecessary planner-invented
  machinery when the requested behavior and repository constraints still hold.
- **Decisions only the maintainer can make** — a material scope expansion, a weakened guarantee, an omitted required
  behavior, an unlisted product-rule or approval-gated rule change, a rebase conflict needing a design choice, or an
  unexpectedly complex fix that trips the execution complexity gate — must **block** per `plans/.agents/executing.md`,
  "Executing one plan", step 10: push consistent work, write a clear maintainer-facing question (cold-read by a
  sub-agent for completeness and public-repo hygiene), push records, run `queue block`, and close. Never log a required
  authorization as a `DECISION`.
- **Notes and possible follow-ups** are never questions or blocks: record them as statements in the closing report
  (`plans/.agents/executing.md`, step 11).

## Done criterion

This goal is done when the linear stack of open draft `plan/maintainer-harness-tooling/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for crates/farhelm-helm/src/launches.rs crates/farhelm-proto/src/launch.rs crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs crates/farhelm/INTERNALS.md crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs crates/farhelm/tests/e2e/real_agent_capture/drift/subagent_rejection.rs docs/agent-screen-fixtures.md docs/harness-drift-tests.md releasing/CONTRACT.md releasing/INTERNALS.md releasing/mac-vm-test/brick_test.py releasing/mac-vm-test/checkpoint_contract.py releasing/mac-vm-test/guest_operations.py releasing/mac-vm-test/guest_ui.py releasing/mac-vm-test/guest_workflow.py scripts/INTERNALS.md scripts/boat/boat-tests.ts scripts/boat/pool.ts scripts/boat/sandbox/reset.sh scripts/capture-agent-screens.py scripts/docs-shots/release-notes.py scripts/docs_shots.py scripts/harness_upgrades.py scripts/run-harness-drift.py
```

### Must honor

- R-JZ3D1: Keep development tooling changes within single-user-machine, single-run process and naming assumptions.
- R-6HKFY: Keep tooling assumptions scoped to one tooling run per checkout.
- R-NVVVC: Clean up marks, private test servers, and helper process groups on quit/failure paths (PRs 07, 08, 11).
- R-7NVTN: Keep startup fixture-directory recovery scans (PR 01) and pool lock fixes (PR 10) confined to maintainer
  tooling.
- R-AZJV7: Keep PID/PGID signalling in OMP_HELPER_SOURCE (PR 11) within the short bounded post-reap window.
- R-T9XA9: Do not modify or republish any published release notes or release screenshots (PR 07).
- R-X654M: Keep live feedback submission gated on explicit P2 steps in managed brick-test startup instructions (PR 05).
- R-WKWRY: Keep `cargo clippy --all-targets -- -D warnings` green across all Rust test edits (PRs 01, 02, 03, 08, 11,
  12).
- R-B7SE2: Keep drift tests using farhelm-teststate run directories so host teardown stays intact.
- R-ZW5KV: Keep PR 12's Codex drift probe verifying `{farhelm_args}` expands to `--no-daemon` with hooks off.
- R-A47QM: Keep real-terminal-host capture behavior and existing screen fixtures intact (PR 01).
- R-K29Q0: Preserve screen_fixtures.rs anchored-reader assertions (PR 01) and trust-flag checks in screen_status.rs (PR
  11).
- R-SGKRV: Preserve Claude working-line assertions in screen_fixtures.rs (PR 01).
- R-H5DBS: Preserve Codex title-based activity assertions in screen_fixtures.rs (PR 01).
- R-B2YZD: Preserve dedicated-reader precedence assertions in screen_fixtures.rs (PR 01).
- R-H5FRR: Preserve Muse screen-reader assertions in screen_fixtures.rs (PR 01).
- R-554ZY: Preserve real-screen fixture oracle tests in screen_fixtures.rs (PR 01).
- R-R1C0V: Require `!seen.claude_trust_prompt` in Session::idle_after (PR 11).
- R-PQ813: Require `!seen.workspace_trust_prompt` in Session::idle_after (PR 11).
- R-DRWQE: Keep screen_fixtures.rs::screen_fixtures_read_the_same_from_the_emulator intact (PR 01).
- R-ANTM3: Leave Codex Guarded flags unchanged; update only the drift probe's input selection (PR 12).
- R-QTED7: Pass valid literal Custom permission flags for Codex inside PR 12's drift probe.
- R-RRFDG: Keep Custom-permission YOLO classification unchanged outside PR 12's isolated drift probe.
- R-RA9ED: Preserve positive and negative `--no-daemon` process-isolation checks in drift/base.rs (PRs 02, 08, 12).
- R-EFH4B: Keep drift/conversation_rotation.rs::drift_codex intact while tightening composer-line echo detection (PR
  03).
- R-XW9NN: Keep drift/conversation_rotation.rs::drift_muse testing `/clear` and `/new` independently (PR 03).
- R-D3WQT: Keep OMP subagent-rejection assertions intact in drift/subagent_rejection.rs (PR 11).
- R-KZNCQ: Keep OMP ownership-proof drift checks intact in drift/subagent_rejection.rs (PR 11).
- R-G66Q2: Leave OpenCode's drift_opencode and opencode_requires_its_own_root_but_allows_nested_session_leaders tests
  untouched in drift/base.rs.
- R-Z9TZJ: Preserve author-name scrubbing in capture-agent-screens.py and the manual-diff-read backstop in
  docs/agent-screen-fixtures.md (PR 01).
- R-ZF3K2: Keep bare `farhelm supervisor run` startup in the docs media stack untouched (PR 07).
- R-12NBF: Keep the test-automation bridge out of shipped builds exercised by releasing/mac-vm-test/ (PRs 04-06).
- R-SKSR3: Keep the bridge's private 0700 directory untouched in docs-shots cleanup (PR 07).
- R-7NVTN (INTERNALS.md): Keep startup recovery scans and pool locks confined to maintainer tooling, never the
  user-facing product.
- R-NVVVC (INTERNALS.md): Clean up marks, private daemons, and child process groups on exit/failure paths.
- R-JZ3D1 (INTERNALS.md): Keep process signaling within one run and avoid persisting cross-run PID files in boat or
  drift tooling.
- R-AZJV7 (INTERNALS.md): Do not introduce stored PIDs or unbounded-wait bare PID signaling in boat or drift tooling.
- R-6HKFY (INTERNALS.md): Keep tooling aligned with one-run-per-checkout assumptions (shared-scratch boat pool locking
  stays explicit via flock).
- R-48XTJ (INTERNALS.md): Do not add per-harness or per-provider branches outside the exhaustive maps in shared product
  code.
- R-039HR (CONTRACT/global.md): Preserve strict UTF-8 path handling in touched drift tests.
- R-T9XA9 (CONTRACT/global.md): Leave published release notes and screenshots untouched.
- R-J8PDG (crates/farhelm/INTERNALS.md): Keep drift tests from writing Farhelm hooks or state into the user's real
  vendor configuration.
- R-TX2BM (crates/farhelm/INTERNALS.md): Preserve private vendor-directory mirroring for persistent-hook drift cases.
- R-7241Y (crates/farhelm/INTERNALS.md): Preserve the persistent-hooks drift guard tests.
- R-2NW45 (crates/farhelm-proto/src/launch/CONTRACT.md): Keep LaunchPermission::Custom paired with nonempty
  permission_flags in codex_command_tree_probe.
- R-EC7RJ (crates/farhelm-proto/src/launch/CONTRACT.md): Keep custom flags in codex_command_tree_probe free of reserved
  supervisor placeholders.
- R-MH24P (crates/farhelm-proto/src/launch/CONTRACT.md): Rely on explicit LaunchPermission::Custom in
  codex_command_tree_probe without altering omitted-permission filling.
- R-50PZM (crates/farhelm-proto/src/launch/CONTRACT.md): Keep LaunchHarness::guarded_flags unchanged as the single
  source of Guarded flags.
- R-NQHRB (crates/farhelm-proto/src/launch/CONTRACT.md): Preserve wrapper_prefix placement ahead of the compiled Codex
  probe command.
- R-DHX8N (crates/farhelm-helm/src/launches/CONTRACT.md): Keep {farhelm_args} placed last in compiled Codex probe
  launches.
- R-NZB2S (crates/farhelm-helm/src/launches/CONTRACT.md): Compile the Codex probe launch purely from LaunchSelection via
  compile_agent_launch.
- R-A8HRH (crates/farhelm-supervisor/src/service/status/CONTRACT.md, not routed): Assert !seen.workspace_trust_prompt in
  screen_status.rs Session::idle_after.
- R-VJZ1J (crates/farhelm-supervisor/src/service/status/CONTRACT.md, not routed): Assert !seen.claude_trust_prompt in
  screen_status.rs Session::idle_after.
- R-B5G4J (crates/farhelm-desktop/src/updater/CONTRACT.md, not routed): Preserve
  FARHELM_DESKTOP_UPDATE_LATEST=v<version> launch behavior in releasing/mac-vm-test/guest_operations.py launch_override.

### Must change

None. No spec rule edits are planned for this plan.

### Planning spec-compliance findings carried into execution

- Manifest honesty / not-routed (`R-A8HRH`, `R-VJZ1J`): add `"crates/farhelm-supervisor/src/service/status"` to
  `depends` in `crates/farhelm/CONTRACT.md` so `crates/farhelm-supervisor/src/service/status/CONTRACT.md` is routed when
  `crates/farhelm/tests/e2e/real_agent_capture/drift/screen_status.rs` (PR 11) is touched, and verify with
  `python3 -B scripts/spec-for check`.
- Manifest honesty / not-routed (`R-B5G4J`, plus `R-PZE0Q`): add `"crates/farhelm-desktop"` and
  `"crates/farhelm-desktop/src/updater"` to `depends` in `releasing/CONTRACT.md` so the desktop release-test contracts
  consumed by `releasing/mac-vm-test/guest_operations.py` (PR 04) are routed, and verify with
  `python3 -B scripts/spec-for check`.

### Concern checklist answers

- **R-3BX7G (supervisor wire):** no — no changes to helm-supervisor messages, framing, hello, grid/direct-agent streams,
  or stored launches; PR 12 changes only the test LaunchSelection built inside drift/base.rs.
- **R-6D400 (terminal and agent host wire):** no — no changes to terminal or agent host protocol, client tags, hello
  negotiation, adoption/replay, snapshots, or checkpoints.
- **R-RDJKN (release site and web):** no — no changes to what the app or helm fetches from get.farhelm.io or farhelm.io,
  or what the feedback endpoint accepts; PR 05 only adds a reminder in brick-test tester instructions not to select Send
  feedback early.
- **R-ZM4W8 (persisted state):** no — no changes to helm.db, supervisor.db, persisted file formats, state-directory
  layouts, stored data meanings, or defaults.
- **R-QMPWJ (running sessions):** no — no changes to what a session started by an older farhelm or a resumed
  conversation hands this build, and no runtime paths moved or deleted.
- **R-C5698 (installer and updater layout):** no — no changes to what install.sh writes, what the updater or farhelm
  uninstall reads, what a release publishes, or what an older installer/app expects; PRs 04-06 touch only the brick-test
  harness under releasing/mac-vm-test/.
- **Older/newer component wire, persisted format, field meaning/default, or snapshot fixture:** no — all 12 PRs touch
  only maintainer harnesses/scripts/tests and maintainer docs; no wire format, schema, default, or committed snapshot
  fixture changes.
- **What survives a restart of helm, supervisor, or desktop app, or what a running session needs after an update:** no —
  no product runtime or durability code changes.
- **Installer/updater layout, Mac bundle, or release site:** no — PRs 04-06 edit only the Mac VM brick-test harness
  (releasing/mac-vm-test/), not install.sh, the updater, Mac bundle layout, or release site.
- **CLI surface agents are taught or what an agent sees in its terminal:** no — no changes to farhelm CLI commands,
  flags, manuals, hooks, or terminal rendering.
- **Outbound connection, credential flow, trust decision, or destructive action:** no — no product outbound connections,
  credential flows, trust decisions, or user-facing destructive actions change; PR 10 fixes existing boat CLI pool calls
  in scripts/boat/ and PR 09 corrects reset.sh's header comment.
- **Per-harness or per-provider branch outside AGENTS.md Code rules:** no — no shared product code is touched; PRs 02,
  03, 11, and 12 only update drift tests and the Python drift runner.

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

No release note needed.
