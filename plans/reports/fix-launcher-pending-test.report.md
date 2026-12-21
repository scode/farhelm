### What this was about

The desktop test for using the window during a pending launch failed when it tried to stop a different session. The test
registered only the local launch target. The session ran on an SSH host missing from the test's host list, so Stop
stayed disabled and the test saw no request.

### Things you should know

The test now registers both hosts and checks that the session's host allows plain Stop before launching. It still checks
the Stop request and verifies that completing the launch preserves the open menu, focus and selection. Production
behavior is unchanged. Farhelm still withholds plain Stop when it cannot tell whether a session runs in a dedicated
sandbox.

### Open questions and possible follow-ups

No product decisions remain. Repository-wide `dprint check` failed only on `TRIAGE_OUTCOMES_ARCHIVE.md`. I verified that
file is identical to the base revision and left it alone because the archive is frozen.

### PRs

- [#5831](https://github.com/scode/farhelm/pull/5831/changes) registers the session host in the pending-launch tests.

### Checks run, reused and skipped

- All six passed under `cargo nextest run -p farhelm-gui -E 'test(launcher::pending_tests)'` on Linux (recorder run
  `260d42b3-f221-45ca-b131-3599ca5fdf5e`, four slots, no retries). The recorder refused the positional filter before
  running tests. The equivalent expression selected the full module. An earlier pass
  (`6a762e7e-2724-4314-949d-e086392b60dc`) overlapped edits, so I repeated it at the final revision.
- `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all -- --check` and `scripts/spec-for check` passed for Rust
  lint, formatting and rule citations. The spec checker reported only existing warnings.
- Reused passing `dprint check TODO.md` and `scripts/todo-picker.py check` from `1925e30f` for the unchanged TODO
  removal and `scripts/check-test-sleeps.py` from `dbeaaebe` because only a comment changed afterwards.
- Skipped broader runtime tests because the fixture is private to the six tests and production code is unchanged.

### Review gate

Opus 5.5 at high effort found no blockers. I added the fixture check and clarified the setup as suggested. The combined
PR and whole-stack spec review found one comment to correct. I cited the command ordering rules and verified the
correction locally at `5a8f2012`. No in-app wording changed, so the user-facing text review did not apply.

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained only plan queue bookkeeping: two other plans
being claimed and this plan's own delivery. The rebase applied without conflicts and left the plan's change exactly as
delivered. A separate reviewer checked the plan against what main gained and found nothing that interacts with it. It
also confirmed that the shared test setup the fixed test now builds on still behaves as the test assumes.

#### The landing's spec review

It was skipped because each condition for skipping it held. The executor's whole-stack spec review finished with nothing
left open (it found one comment to correct, which the executor fixed). This was the only plan in the round. Main gained
only plan queue bookkeeping since the stack's base. The rebase changed nothing in the plan's own diff, which the landing
confirmed by comparing the diffs before and after.

#### Fixes the landing made

None.

#### Left over

Nothing.

#### Checks

Checks run now, on the stack rebased onto the latest main, all passing:

- `python3 -B scripts/spec-for check` (no errors; the only warnings naming a file this plan touched are two older ones
  about how TODO.md is routed, unrelated to this change)
- `cargo fmt --all -- --check`
- `dprint check TODO.md`
- `python3 -B scripts/todo-picker.py check`
- `python -B scripts/check-test-sleeps.py` (no unexplained delays)
- `git diff --check` on the stack's changes
- On an arm64 Linux test machine, the whole desktop app library suite,
  `cargo nextest run --locked -p farhelm-gui --lib`, passed all 4,559 tests (`46a62ba9-d531-4bfb-aa73-c07d44dc0415`).
  That includes the launcher test this plan fixes, which had failed on main since #5797 made plain Stop require the
  session's host to be known to Farhelm. The executor ran only the six pending-launch tests, so this was the first run
  of all the desktop app's library tests with the fix, and they all pass again.

After the merge, the landing confirmed that main matches the tested tree outside the plan queue's own files.

Reused: the executor's `cargo clippy --all-targets -- -D warnings` pass at the delivered revision. The rebase left the
plan's change byte for byte the same, and main gained only plan queue bookkeeping, so the code clippy checked is
unchanged.

Skipped: the GUI screenshot comparison, end-to-end and browser suites. The change is confined to one test file's
fixtures and touches no rendered scene and no product code. On-demand CI was skipped because landing does not require
it.
