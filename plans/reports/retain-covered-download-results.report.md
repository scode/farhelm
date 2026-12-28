### What this was about

A disconnect could hide the confirmation just after a file was saved. Users could miss the final file name or an error
opening it. Switching sessions could also lose an undismissed download failure, or bring it back later on a parked tab.

### Things you should know

Downloads now keeps a confirmation that a stream reconnect, unreachable host or window reset covers while it is still
visible. It includes the final path and any opening error without adding a banner. A voluntary session switch moves only
undismissed download failures, including those on hidden tabs. Clipboard copy errors stay with their original surface.

A result leaves Downloads when the user closes the list after the row has come into view. Returning to the session
cannot add it again. Waiting results survive a connection reset and end at Quit.

### Open questions and possible follow-ups

A save that finishes between a reply replacement and the next draw can still produce a background notice while the chat
is visible. This predates the change. I left it for separate investigation because the same visibility check governs
clipboard copies, and this plan preserves background reporting while rescuing results already shown.

### PRs

[Keep download results hidden by session changes (#7111)](https://github.com/scode/farhelm/pull/7111/changes)

### Checks run, reused and skipped

The worker ran the following GUI checks to verify what survives disconnection, dismissal and session changes.

- Compilation stopped on a test callback signature during integration (`bf86b174-4fb0-4320-b65f-1c1dad803ca5`).
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection dl1 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/terminal::files::tests::|layers::downloads::tests::/)'`
- Compilation stopped on a dynamic row ID passed to a static selector (`2bf20300-8678-4d1c-b0bc-bf8cb41b25c7`).
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection dl2 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/sidebar_departure_moves|leaving_chat_|a_disconnect_keeps_only|departure_|a_fading_save|a_shown_fading_save|hidden_tab_leaves|disconnect_after_the_fade/)'`
- After correcting both test issues, all 23 focused tests passed (`7037351c-ca27-430c-b464-207d1e3f5e53`).
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection dl3 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/sidebar_departure_|a_reset_keeps_the_save|a_reconnect_notifies|a_reset_leaves_hidden|leaving_chat_|a_disconnect_keeps_only|departure_|a_fading_save|a_shown_fading_save|hidden_tab_leaves|disconnect_after_the_fade/)'`
- All 1,589 selected terminal, chat, Downloads and session pane tests passed (`1f5be9d7-13c5-4ff8-9cbe-5b8414508d73`).
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection dl4 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/terminal::files::tests::|layers::downloads::tests::|store::downloads::|direct_agent::tests::|terminal::set::tests::|session_pane::tests::/)'`
- The new reply-replacement test reproduced the missing row on the first draft (`4c806ccb-e485-4612-80bb-f7639f9b9c4c`).
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection dl5 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/a_replaced_reply_does_not_hide_the_chats_fading_save/)'`
- All 1,590 selected tests passed on the corrected tree (`6b2c84bf-dfa2-4105-abf4-9785d7c7217f`), including the failing
  case. Same command as `dl4` with `--selection dl6`.

The final run used `1405f910`, identical in content to `fcb8ccb1`. No earlier runs reused. Diff whitespace, rustfmt,
dprint, test-delay, instruction, changelog and spec checks passed. The spec check reported 370 warnings. I skipped live
network and manual desktop tests because the GUI tests exercise the real pane and Downloads panel with controlled
connection loss and transfer replies.

### Review outcome

Code review led to a redraw fix, removal of a potential panic and additional tests that let the pane release its views
during reset. The copy error uses the same words as before, so the in-app wording review was skipped.

The whole change was reviewed, then verified via delta review. The review caught a lost save when a reply changed just
before the host disconnected. The fix checks whether the chat tab is visible even while its links are being redrawn.

### Landing

If a disconnect hides a download's confirmation, or you switch sessions with a failed download still showing, the result
now waits in Downloads.

This landed together with nine other plans. #7101 (double-clicking Dismiss on an upload message) changes the same chat
and terminal code, and both still work together. Since this work was built, main had gained eight earlier plans (#7087,
#7088, #7089, #7094, #7095, #7097, #7102 and #7103), a change to the plan review page (#7115) and planning text. None of
it changes downloads. An independent reviewer compared all of these and found no conflict in behavior. The change went
onto the new main as delivered. In the TODO list it removes only this plan's entry.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One more
independent reviewer read all of it here, together with the rules for its main behavior, and found nothing to fix.

Two gaps remain:

- If a download fails and the app then loses its connection to the helm, the failure on screen is lost. A successful
  save in the same place is now kept. The reviewer found this by reading the code. I left it because the plan asked to
  keep failures only when you switch sessions.
- As the executor reported, a save that finishes just as a reply is being replaced can still show a background notice
  while the chat is visible. The executor left it because it is older and needs its own investigation.

Neither has a TODO entry, so they need one if you want them fixed. The only other things I left are three older style
warnings, described with the checks below.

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
