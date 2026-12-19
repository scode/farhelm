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

### Landing

#### What else landed

Two other plans landed just before this one in the same round: hidden-clear-history (#5742), which stops the desktop's
prompt editor from forgetting that the user picked the agent's `/clear` when browsing prompt history closes a menu that
was hidden because the pane was too small, and two-prompt-retractions (#5741), which added supervisor tests for taking
back two queued prompts across a lost connection. Neither touches Restart or the files this plan's tests live in, so the
landing's cross-plan review found no interaction. Apart from those two plans, main had gained only queue bookkeeping
since this plan's base. The only rebase conflict was in TODO.md, where each plan removed its own entry; all removals
were kept.

restart-delete-processes, still being worked on, investigates whether deleting a session during Restart can leave
programs running (the separate investigation this report's last follow-up mentions). It works in the same two supervisor
files these tests went into and does not depend on them; its own landing will rebase onto them. Nothing needs doing now.

#### The landing's spec review

It ran (it may be skipped only for a lone plan whose rebase changed nothing) and was clean. The plan adds tests only and
changes no rule. The reviewer checked that what the tests pin down is what the specs already promise for a failed
Restart: a socket nobody answers on while the launcher still runs does not show the replacement is gone, a host that
answers late is left running with the failed launch's files kept, and only when nothing started does cleanup sweep and
remove those files. It recorded two optional points: the new tests could be listed among those that enforce these rules,
and the spec's one-line summary of how Restart cleans up after a failed terminal launch could say outright that nothing
more is removed while the replacement may still be running; the spec's longer text already says so. Neither needs a
follow-up unless you want them.

#### Fixes the landing made

None.

Nothing in the executor's report was made untrue.

#### Checks

Checks run now, on the round's three plans (hidden-clear-history, two-prompt-retractions and restart-helper-checks),
each rebased onto the latest main and stacked in that order. Each plan lands from its place in that stack, and after
each merge so far the landing confirmed that main matches the tested tree up to that plan, apart from queue bookkeeping:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on the changed Markdown
  files, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 scripts/check-agents-md.py` (one unrelated warning about an old citation in the triage archive) and
  `python -B scripts/check-test-sleeps.py` (319 delays inspected, none lacking a rationale).
- On the test worker (arm64 Linux): `cargo clippy -p farhelm-gui -p farhelm-supervisor --all-targets -- -D warnings`,
  clean. Then, through the recorder, `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`
  (0ddeb358-c797-4e73-bc44-244f27ce1d23, 472 passed), the desktop's tests for the prompt editor of directly integrated
  agents, and
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::/) | test(checks_again_after_the_starter_ends) | test(failed_restart) | test(failed_relaunch) | test(failed_replacement) | test(pending_restart_cleanup) | test(host_restart::)'`
  (25ba9db0-df69-4465-9b19-94d55b6fd929, 270 passed), the supervisor's tests for directly integrated agents and for a
  failed Restart. Every new test from the three plans ran and passed. nextest's skipped count is only the tests the
  filters excluded; none skipped itself at runtime.

Reused: the executors' `git diff --check` runs, since the rebase left each plan's own diff unchanged. Their test, Clippy
and formatting runs are superseded by the reruns above.

Skipped: other crates' tests and the end-to-end suites, since the three plans change only the desktop's prompt editor
and add supervisor tests, with no saved format, wire message or interface changed; screenshot comparisons, since no
layout changed; and macOS, which an unattended landing cannot reach, while the change is platform-independent editor
logic and Linux-only or portable supervisor tests.
