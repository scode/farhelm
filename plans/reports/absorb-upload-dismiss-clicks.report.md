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
