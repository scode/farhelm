### What this was about

Double-clicking Continue on a saved voice recording could send unfinished speech. The recording controls replace
Continue between clicks, so the second click could also cancel the new take.

### Things you should know

The earlier fix protected buttons on saved recordings. The follow-up closes the gap when the microphone opens or is
already listening. Both Send and Cancel ignore later clicks in the same double-click. A fresh click works immediately.
Send combines the takes and Cancel restores the earlier recording. Keyboard and screen reader activation are unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#7103](https://github.com/scode/farhelm/pull/7103/changes) keeps a double-click on Continue from ending a recording.

### Checks run, reused and skipped

- On Linux, all 119 selected tests passed at `b0bdf72fa1f9` (recorded run `72417307-57a5-4da7-b8d7-b3ea8819fa96`,
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(session_pane::tests::voice::)'`). The regression moves each
  live button under the original click in both microphone states, then checks the audio after a fresh click.
- Diff, Rust and Markdown formatting, changelog format and test-delay checks passed. The spec tree check found 370
  warnings and no errors.
- No checks reused. Skipped screenshot comparisons because the controls look the same. The targeted tests exercise the
  shared button behavior, so I skipped the full workspace suite.

### Review gate

Opus high found no issues. Both parts of the full spec review were clean at `b0bdf72fa1f9`. Skipped the wording review
because no in-app text changed.

### Landing

Double-clicking Continue on a saved recording no longer sends or cancels the new take.

This landed together with seven other plans. None of them changes voice recording. Since this work was built, main had
gained three earlier plans (#7090, keeping the typing line in view, #7091, clearing setup advice when you adopt a
replacement host, and #7092, when Farhelm offers to forget a container host) and planning text. None of that changes
voice recording either. An independent reviewer compared all of these and found no conflict in behavior. The change went
onto the new main as delivered. In the TODO list it removes only this plan's entry.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One more
independent reviewer read all of it here, together with the rules for its main behavior, and found nothing to fix.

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
