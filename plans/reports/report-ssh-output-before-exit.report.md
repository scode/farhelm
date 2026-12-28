### What this was about

If a host printed a greeting and SSH then exited with status 255 before Farhelm saw its command start, the connection
error could say only that SSH could not connect or log in. Now the error also explains what Farhelm observed and
suggests checking shell startup files. This applies both to direct connections and to sessions inside containers reached
over SSH.

### Things you should know

The greeting alone cannot tell us why SSH failed. SSH's own error comes first. If a container host refused a session
channel, Farhelm still names that host and explains the possible session limit. If the server appears to have forced a
different command, the advice points to that instead of shell startup files.

The text printed by the host stays in the private connection details in Hosts and Copy. The log and a session refusal
can include the explanation without quoting that text. No extra wait or retry was added.

### Open questions and possible follow-ups

No decision needed. Setup, Update, Uninstall and container cleanup checks have separate diagnostics and are outside this
session connection change.

### PRs

- [#7089 Explain early host output when SSH exits with status 255](https://github.com/scode/farhelm/pull/7089/changes)

### Checks run, reused and skipped

- All 198 selected tests passed on the tree published as fa4d6081 (run c988e372-4b25-4ab0-a1bc-17201fc52515). The filter
  excluded 2,695 tests. No runtime skips. Ran
  `env CARGO_BUILD_JOBS=2 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Session SSH diagnostics, agent refusals and private evidence' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(manager::tests::) | test(transport::tests::) | test(startup_banner::) | test(agent_discovery_omits_private_connection_failures) | test(a_refusal_about_an_aliased_host) | test(refusal_text_names_every_non_connected_state)'`.
- A stand-in SSH process emitted a private greeting. Tests checked the captured log, the refusal returned by session
  routing and the private report. Controlled observations covered both routes with and without stderr, overflow,
  timeout, forced commands and output after the command started.
- Formatting, diff, instructions, TODO and changelog checks passed. All 335 test delays had a rationale. The spec
  checker found no errors and 370 warnings. Those mentioning touched files concern existing process cleanup routing,
  version history and an unrelated TODO.
- No earlier results reused. Skipped live SSH hosts because a controlled process can supply known text and exit codes.
  No GUI rendering changed.

### Review gate

The Opus high review led to checks of the actual log and session refusal, coverage of both SSH routes and a fix for
repeated startup advice when a session channel was refused. Both spec reviewers found the draft clean at c2439469. The
wording review caught that saying SSH could not connect sounds odd after the host answered. I corrected both messages
locally and verified the wording and tests at the delivered revision. The conditions for showing the advice stayed the
same.

### Landing

When SSH exits with status 255 after a host prints something, the session's connection error now also explains that
output.

This landed together with seven other plans. #7094 does the same for the checks during Setup, Update and Uninstall, and
#7095 adds a test of a greeting that stalls. All three share the code that recognizes early output, and an independent
reviewer found that they agree. Since this work was built, main had gained three earlier plans (#7090, keeping the
typing line in view, #7091, clearing setup advice when you adopt a replacement host, and #7092, when Farhelm offers to
forget a container host), the v0.48.1 release notes and planning text. None of it changes these errors. In the TODO list
I removed only this plan's entry and kept the others. #7095 added the same test helper as this plan. I kept #7095's
version for both, as its report asked, because it checks every nested cause of the error.

I made one addition: the rule about SSH exits now also names the new test that protects it. I checked that locally,
since it changes no behavior or wording. The executor had already had the whole change reviewed against the rules. One
more independent reviewer read all of it here, together with the rules for its main behavior, and found nothing to fix.

One small difference remains between sessions and setup checks. If a host prints only blank lines or unreadable data
before SSH exits with status 255, a session's error suggests that the server may force a different command, but the
setup check says nothing extra. I left it because this plan covers sessions only, and the setup plan (#7094) asked to
keep unreadable replies out of its startup file advice without asking for other advice in its place. It has no TODO
entry, so it needs one if you want the two to match.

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
