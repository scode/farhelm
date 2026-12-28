## What this was about

An SSH login can print a greeting and stall before Farhelm starts. The earlier test constructed the timeout itself, so
it couldn't catch a failure to carry that diagnosis through to Hosts when the real connection manager gave up.

## Things you should know

The new test lets the manager reach its 20-second deadline with the shell still running. During the first retry wait it
checks that Farhelm advises silencing shell startup output and leaves the exit status unknown. It checks the escaped
greeting in the report used by Hosts and Copy and checks for leaks in the retry error, the agent's refusal, debug output
and logs. No product behavior changed.

[PR #7089](https://github.com/scode/farhelm/pull/7089/changes) adds the same test helper in `sessions.rs`. When
combining the changes, keep the version of `session_refusal_for_test` from #7095. It checks every cause in the error
agents receive, so both tests catch a greeting that leaks through a nested error.

## Open questions and possible follow-ups

None.

## PRs

- [#7095](https://github.com/scode/farhelm/pull/7095/changes) tests the timeout through the first retry.

## Checks

I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'SSH manager startup and timeout' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(/^manager::tests::.*(ssh|greeting|shell|startup|timeout)/) | test(/^ssh::startup_banner::/)'`
to cover the session manager and the reader that handles shell output. All 30 selected tests passed twice, at `4827d51b`
in `da8af812-afe8-49ab-a5b5-5e659b458ecf` and after review at `83d406c6` in `2812dcc9-3231-4280-9d3d-f41a0c784a55`. I
reused the second run at `2ad6ccb3` because only a comment changed. A local process stood in for SSH. I skipped live
hosts, the GUI and wider suites because the change tests the report data and leaves production code untouched.

`cargo fmt --all -- --check`, `dprint check TODO.md`, `git diff --check`, `scripts/check-test-sleeps.py`,
`scripts/check-agents-md.py`, `scripts/todo-picker.py check`, `releasing/check-changelog.py format` and
`scripts/spec-for check` passed. The spec checker reported 370 warnings, including an unrelated TODO routing warning.

## Review gate

After the Opus review I checked the whole agent error chain and the host context in the log, ruled out an invented
termination signal and shared the greeting wait between tests. Both spec reviewers checked `83d406c6`. I corrected the
comment about which host data includes the private report and verified the diff and formatting. No user-facing wording
changed.

I verified locally that the corrected comment matches the fields the manager passes to the session caller. That closed
the only spec finding. No blocking findings remain.
