### What this was about

Double-clicking Dismiss on an upload message could select text and replace a freshly copied file path on the clipboard.
The button disappeared after the first click, leaving the second click to act on whatever moved under the pointer.

### Things you should know

The
[product council](https://github.com/scode/farhelm/blob/main/product-council/decisions/2026-12-26-file-transfer-errors-and-banners-review.md)
was confident the entire double-click should belong to Dismiss. That protects the copied path even if the chat updates
or you switch tabs by keyboard and come back. It also means an intentional second click on the newly exposed spot has no
effect if the system counts it as part of the same double-click.

Terminals and chats now ignore the rest of that click sequence. A fresh click works immediately. Dismiss still leaves
active uploads running and keeps any result that arrived after the button was drawn. Keyboard dismissal leaves the next
mouse gesture alone.

In a short chat with a tall form open, even a form button can move into the space Dismiss vacated. The protection covers
that case and the button that jumps to new lines. An unrelated download failure stays visible.

### Open questions and possible follow-ups

None.

### The PRs

- [#7101](https://github.com/scode/farhelm/pull/7101/changes) keeps repeated Dismiss clicks out of the session
  underneath.

### Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(terminal::(attached|files|attachments)::|focus_tests::|direct_agent::tests::)/)'`
  passed all 1,521 selected tests on `dec39e0a`, the same tree as `93ff8a98` (`96c36b09-ff28-47c0-a589-641bca03a69d`).
  The real-text tests send presses and releases through layout changes and check selection, clipboard writes, links,
  terminal input and fresh gestures.
- The same command with `test(/repeated_upload_dismiss_clicks/)` initially failed on `f5332118`
  (`81ee191b-1e3b-4f5c-a216-852970c9c321`). A helper expected an exact link height from a simulated font. I switched to
  the rendered link. The focused rerun with
  `test(/repeated_upload_dismiss_clicks_keep_the_download_failure|a_second_upload_dismiss_click_cannot_minimize_the_form/)`
  passed both cases on `cad3cd79` (`4a7ece8c-78ce-46d2-aa59-85d1d13fe57c`).
- Rust and Markdown formatting, whitespace, instruction, TODO and changelog checks passed. The spec checker found no
  errors. The test delay checker timed out twice locally and passed on the worker, then passed locally on the final
  revision. No earlier runtime results reused. Skipped unrelated backend and screenshot suites because this changes
  pointer handling without changing the layout or drawing.

### Review gate

Opus high caught the form overlap, a download notice cleared too soon and an assertion that missed the second press of a
fresh double-click. All three have regression coverage. The full spec review and first delta review caught the
distinction between switching tabs by keyboard and starting another click while the tab is hidden. A second independent
delta review verified the corrections through `93ff8a98`. The tests hide and show tabs directly and exercise a live chat
rewrite. Reviewers checked the keyboard shortcut path in code. The decision history now credits the plan for the
extension to uploads. No in-app wording changed, so the wording review did not apply.

### Landing

Double-clicking Dismiss on an upload message no longer reaches the chat or terminal behind it.

This landed together with nine other plans. #7111 (keeping download results when a session goes out of view) changes the
same chat and terminal code, and both still work together. Since this work was built, main had gained eleven earlier
plans (#7087 to #7092, #7094, #7095, #7097, #7102 and #7103), the v0.48.1 release notes, a change to the plan review
page (#7115) and planning text. One of them, #7103, makes the live recording's Send and Cancel ignore repeated clicks.
Those buttons and the upload message share a spot, and both protections stay in place. An independent reviewer compared
all of these and found no conflict in behavior. The conflicts were in the TODO list, where I removed only this plan's
entry, and in one keyboard rule that both this plan and #7103 extended. I kept both additions.

I made one fix. Dismissing the message can leave the pointer on a link to a file, and its preview can open before the
second click. That second click then closed the preview, and your next click on the link was refused with advice to move
the pointer away and back. Now the preview comes back and your next click downloads the file. I added a test for chat
and one for the terminal, and checked that both fail without the fix.

This also covers the terminal's scrollbar. If a link lies under it, pressing the scrollbar no longer leaves that link's
preview closed. That needs a terminal wider than its pane.

Because of the conflict in the rule, two independent reviewers together read the whole change against all the rules that
apply to it, and both found the problem. Two fresh reviewers then checked the fix and found nothing more to fix.

This landing adds no follow-ups about the change itself. The only other things I left are three older style warnings,
described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the helm, the supervisor and the
protocol with all ten plans in place. All 13,727 that ran passed (`39a5e22c-e0a8-4677-bd8a-86560041d437`). So did 196
tests of the command line tool (`64a650e9-50a5-409d-b852-a76893956a49`). I fixed #7101 and #7113 and made small edits to
#7098, #7106 and #7108 during these checks (their own reports have the details). After the last edit I ran the desktop
interface's and supervisor's tests again on the final code, and all 10,346 passed
(`bd6579cf-3ca4-458c-ab38-2c4cd29e0b6b`). None of those changes touches the helm, the protocol or the command line tool,
so their results still count. The first run skipped 34 tests that are marked to be run separately, mostly benchmarks and
helpers that other tests start. Two of them need a real Mac.

On an x86_64 Linux test machine, all 96 tests of applying templates and dismissing upload messages passed on the final
code (`fa29555f-4ac3-4750-9b1c-eaed002dc829`). With my two fixes taken out, the four tests that cover them failed, as
they should (`9a5ae573-d6b4-4650-87b7-b46a3422ffe1`). An earlier version of the new chat test failed because its setup
never put a link under the button (`4332a463-af25-4cea-9d43-12f0221f5c71`). It failed the same way in a longer run that
I then stopped (`0a105c41-e118-4301-8a2e-cb73c97d8075`). I corrected the setup.

The reference screenshots all matched (`a9ebe206-3761-41f1-a3f5-c41e5ac8f138`). I made my last edits after that run.
They change tests, the limit raised in #7098 and the wording of one message. No screenshot shows any of these.

The Rust linter passed for the whole project, and again for the desktop interface on the final code. I allowed three
style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a roundabout error
check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are
unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the end-to-end and installer tests because the unit tests cover the changed parts with stand-ins for the
hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO and
instruction checks passed. The test delay check first stopped at its size limit. It passed after I raised the limit in
#7098, and its own tests passed too. While I was checking and merging, main gained a corrected Mac test of dragging the
window, the draft v0.48.2 release notes and planning text. None of that touches this work, so the results still count.
Apart from those, main now matches the tree I tested.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-supervisor -p farhelm-proto --lib
cargo nextest run --locked -p farhelm --bins --test spawn_cli
cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor --lib
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(upload_dismiss) | test(direct_sequence) | test(a_listed_model_takes_the_blame)
      | test(templates::apply_tests)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
