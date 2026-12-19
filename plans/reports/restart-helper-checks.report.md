# Both Restart paths already check for a late replacement

## What this was about

I checked whether terminal and direct-agent sessions agree on when it's safe to restore the previous run after a failed
Restart. Farhelm first has to establish that the replacement can't still start. The first attempt to stop it can find
nobody listening while the launcher is still running. Restoring the old session then could leave a second run
unaccounted for.

## Things you should know

I found no difference in that decision. Both paths already check the recorded launcher by process identity and check for
a host again after the launcher is gone. If the launcher can't be accounted for, the socket is inconclusive or a host
answers late, neither path treats the replacement as gone. The second check leaves an answering host alone.

The new Linux tests start with a vacant socket and a live stand-in launcher. While the supervisor waits for it, the test
either starts a real host and waits for it to answer or lets the launcher exit without starting anything.

- The terminal test checks cleanup through its decision to allow restoration. On a late answer it verifies that Farhelm
  keeps the launch files and skips the process sweep. When nothing starts, cleanup sweeps and removes the files. The
  test stops before Restart applies that decision.
- The direct-agent test checks the initial stop attempt and the helper's decision, including that a late host still
  answers and its record survives. I traced the caller separately. It keeps the replacement as launching even if the
  subsequent process sweep succeeds. Existing caller tests cover restoration and sweep failure when no host remains.
  Direct spawn has no test hook to force this particular late start through the whole Restart operation.

## Open questions and possible follow-ups

I recommend stopping here. The paired tests catch either path trusting the first empty socket. Sharing more code would
hide differences in how long a terminal waits for a host to accept connections, how the direct path checks identity and
which processes each path can still clean up. The callers could still diverge in how they apply the verdict. If the
direct spawn code changes, a caller test for a late answer followed by a successful sweep would cover that gap. I would
leave restoration separate. Deletion after a successful start is a separate investigation.

## PRs

- [#5743](https://github.com/scode/farhelm/pull/5743/changes) checks for late hosts after a failed Restart.

## Checks run, reused and skipped

- On Linux, all 13 selected tests passed before and after review edits with
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(checks_again_after_the_starter_ends) | test(failed_restart) | test(failed_relaunch) | test(failed_replacement) | test(pending_restart_cleanup)'`.
  Recorder runs `a7bd2e5e-9943-4deb-8e24-30a282aa14f4` and `e7496b4d-640a-4fb0-9a28-f0d543306185` had no runtime skips.
  The hook ends the stand-in itself, so these runs exercise ordering and leave the forced termination fallback untested.
- Supervisor formatting and Clippy with warnings denied, the Rust test delay check, TODO formatting and diff whitespace
  checks passed. These cover the new tests and the removed TODO.
- No prior results reused. I skipped the wider suite and end-to-end tests because only test code and the TODO changed.

## Review outcome

Opus 5.5 at high effort found no correctness issue. I clarified where each test stops, checked that the terminal scope
starts empty and improved failure diagnostics. I kept the shared asynchronous helper so it can own and reap the launcher
without a separate guard. Spec review was clean at `ccd1e02f`. No user-facing wording changed, so the in-app text review
didn't apply.
