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
