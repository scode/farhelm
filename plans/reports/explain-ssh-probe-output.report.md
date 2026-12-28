### What this was about

During Setup, Update or Uninstall, a host could print a greeting and then close the SSH connection before Farhelm saw
its command start. When SSH exited with status 255, the report could suggest a connection or login failure and omit the
greeting. That hid a clue that a shell startup file might have interrupted the check for a supervisor.

### Things you should know

On ordinary SSH and Tailscale hosts the app now shows the SSH status and diagnostic first, then a short excerpt of the
early text and advice about shell startup files. The excerpt stops at the first NUL or 128 bytes. It stays out of logs
and agent replies.

The greeting alone cannot tell you why SSH exited. The check still fails and cannot authorize installation or removal.
Timeouts, later inspection commands, container and sandbox checks keep their existing behavior.

### Open questions and possible follow-ups

None.

### PRs

- [#7094](https://github.com/scode/farhelm/pull/7094/changes) Show early host output alongside SSH failures during
  supervisor checks.

### Checks run, reused and skipped

- All 630 tests selected by
  `cargo nextest run --locked -p farhelm-helm --lib -E 'test(provisioning::) | test(ssh::startup_banner::)'` passed on
  Linux x86-64 at `dcfa9d891772` (identical tree to the final PR `cba25187b667`) with four slots and no retries
  (recorded run `920d2040-cc9e-4a5c-b188-9b6166676b6d`). This covered discovery, Update logs, offline Uninstall,
  confirmation, startup scanning and the separate handling of other commands.
- An earlier revision dropped the final period of the shared explanation. Four tests failed in run
  `6853d5cb-54e9-4061-b4ee-99fc669a0ee5`. All four passed in the focused rerun `166b9d12-007c-4079-9903-eb9f0ace5f16`
  and in the final selection.
- Formatting, whitespace, changelog, spec structure and test-delay checks passed. No earlier results reused. The tests
  used stand-ins to control output and exit timing. Skipped live host operations and the full workspace suite because
  the change is confined to interpreting and displaying probe failures.

### Review gate

Opus high review led to keeping binary replies out of shell advice, putting the evidence before the advice, and testing
both an oversized greeting and one that Farhelm successfully skipped. Scope review caught a greeting hidden behind more
whitespace than fits in the excerpt. The check now considers the entire buffered prefix while keeping the excerpt short.

The full spec review was clean at `d63b05e18d09`. The wording review led to separating the sign-in warning from the
host’s error and matching the two output labels. These wording changes and the accompanying assertion were verified
locally through the final revision.

### Landing

If an ordinary SSH or Tailscale host prints readable text before Farhelm starts and SSH then exits with status 255
during Setup, Update or Uninstall, the app now shows SSH's error, a short excerpt of the text and advice.

This landed together with seven other plans. #7089 does the same for session connections, without quoting the text.
Since this work was built, main had gained three earlier plans (#7090, keeping the typing line in view, #7091, clearing
setup advice when you adopt a replacement host, and #7092, when Farhelm offers to forget a container host), the v0.48.1
release notes and planning text. #7091 and #7092 change nearby code for adopting and forgetting hosts. An independent
reviewer checked that both still make their own decisions from the same evidence as before, and that adopting a host
keeps this explanation. No conflict in behavior was found. The only conflict was in the TODO list, where I removed only
this plan's entry and kept the others.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One more
independent reviewer read all of it here, together with the rules for its main behavior, and found nothing to fix.

One small difference remains between sessions and setup checks. If a host prints only blank lines or unreadable data
before SSH exits with status 255, a session's error suggests that the server may force a different command, but the
setup check says nothing extra. I left it because this plan asked to keep unreadable replies out of the startup file
advice and didn't ask for other advice in its place. It has no TODO entry, so it needs one if you want the two to match.

The only other things I left are three older style warnings, described with the checks below.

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
