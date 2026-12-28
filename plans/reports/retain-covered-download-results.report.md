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
