# A host menu's Retry can send a deletion although the menu said it would reconnect

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a sandbox or container host, Retry can mean 'try the connection again' or 'finish deleting this machine'. If the host
changes state as the user presses it, Farhelm does the other one than the menu said.

## Details

Bucket: `other`. The helm deletes again only a machine whose deletion was already confirmed and failed, so no deletion
beyond an authorized one is established. It would move to `highest` if a deletion could reach a machine the user had
decided to keep, or if the state change were shown to skip the frame that takes Retry away.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-hosts-manage-1/f2`, `gui-hosts-manage-2/f1`, `gui-hosts-manage-3/f3`,
`gui-hosts-setup-2/f2`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-5NHH8 and R-NX2GG (`CONTRACT/helm-connection.md`). R-NX2GG accepts a stale control 'as
long as the helm refuses what is no longer valid or the result is trivially undone'; here the helm accepts the request
and a deletion is not undone. The `remedies.rs` module docs say the request is 'chosen by the phase the host shows when
Retry is pressed', which conflicts with R-DT3YT.

Location: `crates/gui/farhelm-gui/src/hosts/remedies.rs:180`.

`menu.rs:326-355` draws the item's help and description from the phase in that render ('Try the connection again' or
'Finish the deletion'), then its handler calls `remedies::retry`(host, mark, ..) with the id only. `remedies.rs:179-186`
reads listed(host) at the press and chooses `Remedy::DeleteAgain` or `Remedy::Retry` from the live phase. R-DT3YT
(`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`) has control handlers carry the state that determines the command as
drawn. Nothing shared closes the gap: MenuItem refuses a key only while `menu_highlight_shown` (`focus.rs:1896`) reports
that the pointer's latest highlight has not been shown; it does not track the item's words, so a resting highlight on
Retry passes. Pointer clicks have no such check. Re-run and Remove in the same menu use an ActionFrame; Retry does not.
Fix: carry the drawn meaning in an ActionFrame and refuse when the live phase no longer matches.

Limit on harm: the helm's retry-delete (`crates/farhelm-helm/src/sessions/sandbox.rs`, `retry_failed_seal`) refuses
unless the host is sealed with a failed deletion, so the machine deleted is one whose deletion was already authorized.

Confidence: confirmed that the choice is made from live state; the timing is from source, not observed.

The change can reach an open menu in one step. While a deletion runs, `offers.rs:622` withholds Retry, so a drawn
Deleting frame would take the item away. That frame can be skipped, from source: (1) The helm's event feed is a watch
counter, not a queue. `run` in `crates/farhelm-helm/src/ui_channel.rs` marks the latest value seen and then reads the
collections as they are now. `note_sealed` or `sealed_attempt` (Deleting, no failure) and `sealed_outcome` (failure) in
`crates/farhelm-helm/src/manager.rs` each bump the counter, so if both land before the read, only the failure is sent.
(2) Even when both are sent, `crates/gui/farhelm-gui/src/session.rs:283` applies each to the store as it arrives, and
nothing makes the window draw between them. A deletion can fail early, for example when the provider cannot be used, but
it first saves the seal, holds the connection and closes shared SSH connections, so the step usually takes long enough
to be drawn. How often it is skipped is not established and was not observed. A reconnect or helm restart can also show
the failure first, but a reset closes the open menu.

In the other direction, the menu shows 'Finish the deletion', another window's Retry has just restarted the deletion,
and the press sends a plain connection retry, which is harmless. Both meanings share the element id `host-menu-retry`
and the same focus handle, so a focused Retry can change meaning without focus moving. The helm makes one deletion
attempt itself after a restart (R-TDR5H). The other caller, `sign_in.rs:556`, checks SignInNeeded in the same handler
and cannot reach the deletion. R-2TZ5M lets live state refuse a press, not change the request.

Test gap: `retry_on_a_failed_deletion_deletes_again_and_a_late_answer_is_a_refusal` (`hosts/environment_tests.rs:430`)
opens the menu already in the failed state, so it passes either way. Add a test that changes the host's state before a
raw key press.

Possible cover: R-5NHH8 and R-NX2GG (`CONTRACT/helm-connection.md`). R-NX2GG accepts a stale control 'as long as the
helm refuses what is no longer valid or the result is trivially undone'; here the helm accepts the request and a
deletion is not undone. The `remedies.rs` module docs say the request is 'chosen by the phase the host shows when Retry
is pressed', which conflicts with R-DT3YT.
