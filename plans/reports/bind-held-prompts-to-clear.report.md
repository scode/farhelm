### What this was about

If you typed during `/clear`, disconnected and missed another window clearing the chat again, Farhelm could send those
messages to a later conversation. The request was to send only into the next conversation in the same run and return
messages when that destination was missed.

### Things you should know

Farhelm now waits for a complete reconnect and checks the destination again before sending. When the conversation has
moved past the target, the recovery note explains why the messages stayed unsent. The oldest message can return to an
empty editor with its attachments. If there's a draft, Farhelm leaves it alone. History keeps text only and the note
counts files to attach again.

Review caught a case where the first clear failed and another started without changing the conversation number. A
different pending request now returns the first batch. A later batch can still follow that second clear. The shared
supervisor counter advances once per opening and the Codex integration uses that same rule.

### Open questions and possible follow-ups

No decision needed. If a failed clear and a replacement opening both happen entirely offline, a single advance in the
same run still counts as the next conversation. The settled request permits this. Proving which request opened it would
require additional information across reconnects, beyond this change.

### PRs

- [Keep held messages out of later conversations after /clear (#7088)](https://github.com/scode/farhelm/pull/7088/changes)

### Checks run, reused and skipped

- The focused outbox and clear tests passed before and after the review fixes (22 in
  `34b6973f-ddc1-4a34-8c3c-8b02ea0217ac`, 24 in `de3bbb62-520d-4c28-8b3f-269640e77b37`). The latter includes a narrow
  pane at the largest text size, so the explanation can't hide the count of other messages.
- All 1,212 selected chat and supervisor tests passed on the tree at `fc2049e2d3` (identical worker tree `45e76ae66c`,
  run `a9258e37-4a49-4f1d-b08b-378633bd20d0`). This covers repeated reconnects, uncertain runs, attachments, literal
  messages, recovery and the supervisor's checks for duplicate delivery. Command
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection held3 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor --lib -E '(package(farhelm-gui) & test(/direct_agent::/)) | test(/one_prompt_has_one_fate|runtime::tests::outbox::/)'`.
- After moving the explanation above the quoted message and then editing the wording, all 1,198 GUI tests in the
  selection passed on both runs (`1eed542b-8708-44fd-b560-ae0b253e11d3` at `79fa82455c` and
  `75c82f53-b9c5-4a3b-a195-dfd07396ca61` at final `8188804a34`). The final command was
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection held5 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::/)'`.
  I reused the 14 supervisor results from `fc2049e2d3` because the later edits only affect GUI notices and their tests.
- Rust and Markdown formatting, whitespace, instructions, changelog and test delay checks passed. The spec checker
  reported zero errors and 370 warnings. No live vendor sessions or unrelated workspace suites ran because the change is
  local to message handling and recovery and the tests control reconnect timing directly.

### Review outcome

Resolved the Opus findings on replacement requests, warning placement and test coverage. The full spec review caught a
clipped explanation when a different prompt came back first. The fix passed independent delta review. Antigravity's
wording review led to two edits, consistent counts and a shorter editor message. I verified the wording and label
assertions locally against the reviewed rule.

### Landing

Messages you type during `/clear` now go only to the very next conversation. If that one was missed, they come back with
an explanation.

This landed together with seven other plans. #7087 (Enter on a bare `/model` or `/effort`) changes the same chat pane,
but not how held messages are kept, sent or returned. An explanation about returned messages and #7087's note can both
be on screen. Since this work was built, main had gained three earlier plans (#7090, keeping the typing line in view,
#7091, clearing setup advice when you adopt a replacement host, and #7092, when Farhelm offers to forget a container
host), the v0.48.1 release notes and planning text. An independent reviewer compared all of these and found no conflict
in behavior. The change went onto the new main as delivered. In the TODO list it removes only this plan's entry.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. An independent
reviewer read all of it again here and found nothing to fix.

The limit in the report still holds, and the reviewer found one more way to reach it. Say your connection drops just
after you run `/clear`, before the host has told the app which clear is yours. If someone else's clear is waiting when
you reconnect, your message goes into the conversation that one opens. The executor left this kind of case because the
request accepts exactly one step forward as proof. Telling the two apart would take more information from the host. If
another clear replaces yours without a conversation being skipped, the message comes back with the ordinary "wasn't
sent" note and no reason. I left that because the plan asks for a reason only when a conversation was skipped.

Neither case has a TODO entry, so they need one if you want them changed. The only other things I left are three older
style warnings, described with the checks below.

One of the supervisor's test files includes the message-holding code directly, so for this plan I also ran the
supervisor's tests of direct chats. All 723 passed on the final code (`fb90eef3-fd52-4290-806c-fe3629591b64`), and so
did the linter for the supervisor. The filter left out the supervisor's 2,294 other tests.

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
