## What this was about

Three terminal integration test binaries had their own copies of the same wait loop. Changing one could have left the
others using a different timeout. The spawn, client and stop test binaries now use the existing shared poll.

## Things you should know

The poll tries the condition before checking the ten-second deadline and waits 20 ms between attempts. Each test still
decides how to tell whether its process is alive. A successful stop must still have ended the host by the time the
command returns. The tests allow its child to exit later. No product behavior changed.

## Open questions and possible follow-ups

An older comment in the stop tests says a sleeping program would outlive its agent host until the sleep finishes.
Ordinary shutdown also sends the child's group a hangup signal, which can end the sleep early. The test uses `cat` and
checks that it exits, regardless of the cause. The comment can be dropped separately.

## PRs

- [#5731](https://github.com/scode/farhelm/pull/5731/changes) shares the terminal host polling helper.

## Checks run, reused and skipped

- All 31 tests passed on Linux with no skips in recorded run `de068179-3e6e-4e85-89fb-8def02893bbb`.
  `cargo nextest run -p farhelm --test terminal_host_spawn --test terminal_host_client --test terminal_host_stop` ran
  each test in its own process so the zombie checks see only that test's children.
- Clippy with warnings denied passed on all three targets, including the two newly compiling the support module.
  Formatting for the farhelm crate, the test sleep checker and diff whitespace checks passed.
- No earlier checks reused. Skipped other suites because only these three binaries changed how they call the poll. The
  support module itself changed only in comments.

## Review gate

Opus 5.5 at high effort found no correctness issues. I clarified which waits use the shared timeout and updated the
fixture comments. The whole-stack spec review was clean at `3057b8892e57`. Skipped wording review because no user-facing
text changed.

### Landing

#### What else landed

Two other plans landed in the same round, just before this one: prompt-history-exit (the prompt editor of directly
integrated agents) and failed-restart-cleanup-record (the supervisor's cleanup record after a failed Restart). Since
this PR's base, main had also gained the desktop's login shell PATH startup error (#5728). A fix to a flaky terminal
host test (#5727) was already in its base; it changed the terminal host's own tests, not the integration tests this plan
changes, and the two share no helper or flake record. The cross-plan review found no interaction. The only conflict was
in TODO.md, where the plans and main each removed a different entry; all removals were kept.

#### The landing's spec review

It ran, because the round held three plans and main had gained code since the PR's base. It was clean: the shared helper
has the same contract as the three copies it replaces (it checks the condition before giving up, waits up to 10 seconds
and polls every 20 ms), every condition, timeout and test name is unchanged, and no rule or product behavior is touched.

#### Fixes the landing made

None. The cross-plan review noted for the record that the shared poll's 10-second limit is now defined once. Each of the
three test files still keeps its own separate 10-second limit for its other waits, as the plan asked, so those values
match by choice, not by sharing one setting.

Nothing in the executor's report was made untrue.

#### Checks

Checks run now, once for the whole round, on the three plans stacked together on the latest main in queue order
(prompt-history-exit, then failed-restart-cleanup-record, then terminal-test-polling), which is the tree that landed:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on the changed Markdown
  files, `python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` (one unrelated warning about an
  old citation in the triage archive) and `python -B scripts/check-test-sleeps.py` (319 delays inspected, none lacking a
  rationale).
- On the test worker (arm64 Linux):
  `cargo clippy -p farhelm-gui -p farhelm-supervisor -p farhelm --all-targets -- -D warnings`, clean. Then, through the
  recorder, each executor's own selection again on the combined tree:
  - `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'` (49e11964-326b-48fc-8c5f-2c007bcac764, 470
    passed);
  - `cargo nextest run -p farhelm-supervisor --lib -E 'test(host_restart::)'` (b4c7b27e-2bed-4273-8bb8-44f7fe9c9b57, 14
    passed, no runtime skips);
  - `cargo nextest run -p farhelm --test terminal_host_spawn --test terminal_host_client --test terminal_host_stop`
    (3d350e1f-fd2f-44f4-8f53-65479d173d55, 31 passed, none skipped).

  In the first two, the tests reported as skipped are only those outside the selection, not tests that skipped
  themselves at runtime.

Reused: the executors' diff whitespace checks, since the rebase left each plan's own diff unchanged. Their test, Clippy
and formatting runs are superseded by the reruns above on the landed tree.

Skipped: other crates' tests and the end-to-end suites, since each plan is confined to the code its selection covers;
and macOS, which an unattended landing cannot reach.
