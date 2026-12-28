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

### Landing

This adds a test and changes nothing in the app.

This landed together with seven other plans. It covers the same connection code as #7089 (early output before SSH
exits), and still passes with that change in place. Since this work was built, main had gained three earlier plans
(#7090, keeping the typing line in view, #7091, clearing setup advice when you adopt a replacement host, and #7092, when
Farhelm offers to forget a container host), the v0.48.1 release notes and planning text. None of it affects this test.
In the TODO list I removed only this plan's entry and kept the others. #7089 had added the same test helper. I kept this
plan's version for both, as the report asked.

Because of that conflict, two independent reviewers together read the whole change against all the rules that apply to
it. They found nothing to fix. I changed nothing else in the PR.

This landing adds no follow-ups about the change itself. The only other things I left are three older style warnings,
described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface and the helm with all eight plans in
place. All 10,169 that ran passed (`f5c0b8ad-0740-4a9d-a096-75c5b6691abe`). I then made a small fix to #7087 and rewrote
a test in #7102 (their own reports have the details). After that I ran the desktop interface's tests again on the final
code, and all 7,273 passed (`8f41601f-77b1-4311-acd3-ef66c07672de`). Neither change touches the helm's code, so its
results still count. The first run skipped 21 tests that are marked to be run separately, mostly benchmarks. Two of them
need a real Mac.

The Rust linter passed for the desktop interface and the helm, and again for the desktop interface after those changes.
I allowed three style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a
roundabout error check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them
because they are unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the reference screenshots. None of them shows the new messages, and the controls that do appear in them, such
as Send and Cancel on a live recording, look the same as before. I skipped the protocol tests because no plan changes
that code, and for the supervisor I ran only its tests of direct chats, which include code that #7088 changes. I skipped
the end-to-end and installer tests because the unit tests cover the changed parts with stand-ins for SSH and the hosts.
I used no live hosts and ran nothing on a Mac because this round's test machine is a Linux machine with simulated hosts.

The spec check reported no errors and 370 warnings, all older. The formatting, whitespace, changelog, TODO and test
delay checks passed. While I was checking and merging, main gained only planning text, including #7107 and #7110, so the
test and linter results still count. Apart from that text, main now matches the tree I tested.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/direct_agent::/)'
cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
