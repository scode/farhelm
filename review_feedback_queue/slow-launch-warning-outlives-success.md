# After a slow launch succeeds, Farhelm still says that it timed out and offers to launch again

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a slow host the app stops waiting after 20 seconds. It brings the launcher back, or shows a banner, saying that the
start timed out and the session may still come up. If the session starts a few seconds later, it appears in the sidebar
but the message does not change and the session is not opened. The user sees a complete form, what looks like an error
and an active Launch button. Pressing it starts a second agent with the same prompt in the same folder. The banner stays
until it is dismissed, and even then the same action, such as New, opens the old form again.

## Details

`settle` in `crates/gui/farhelm-gui/src/launcher/launch.rs:856-893` handles the helm's 504 as a refusal with
`may_still_start`. `refused` and `come_back` (about 1190-1249) show the launcher, or keep it waiting and post
`Notice::WaitingLaunch` with `LaunchNotice::MayStillStart` (`notices.rs`). Nothing follows the launch afterwards.
`withdraw_idle_notices` takes the banner down when no form waits behind it any more, because the user opened it or after
a reset, and never because the session arrived. The create itself goes on in the helm (`within_host_reply_bound`,
`crates/farhelm-helm/src/sessions.rs`) and its row is pushed to the list.

For Restart with, a second press is refused with "This session's settings changed. Close this dialog and open Restart
with… again." (`launcher/request.rs:480-485`), which does not say that the restart worked. When only a conversation was
entered, the settings are unchanged and the second press goes through. Launches into new environments do not have this
problem, because they are accepted and followed to the end.

Fix: let the helm name the session it created late, or give ordinary launches the accepted-and-followed form. The
launcher or banner can then turn into "Started", offer to open the session and let go of the draft. As a smaller step,
the message can say to check the session list first.

Confidence: confirmed from source. How often an ordinary start passes 20 seconds was not measured, and it is not
established that the pushed session carries anything that identifies the launch. Suggested bucket: `other`; the words
are honest, and the extra session is visible and can be deleted.

Possible cover: the module docs of `launch.rs` call a duplicate after the timeout "an accepted risk like the one around
a lost connection (R-DEQC2)". That rule accepts a duplicate only around a lost connection to the helm, and R-VQ08N
allows no other case. The plan `launch-answers-tell-the-truth` rewords this notice, but does not make it end when the
session arrives. R-RY0KN covers a late launch that fails.

Found by the whole-product user-experience review. Source reading only; nothing was run.

## Further evidence through 6551db14

A late Restart can finish, clear the session’s waiting message and even report failure in Notifications while a banner
still says Farhelm is waiting for the host.

Review messages-12/l1 at 921dafaf5322a482e1b9afc969d0e3c0d5065d58

In crates/gui/farhelm-gui/src/, launcher/launch.rs:1274,1318-1325,1705-1719 stores StillWaiting on the returned form
when the user moved on. Refresh at 1757-1767 keeps the same kind until opening or reset. notices.rs:385-395 makes a
present-tense claim, even though session_list/outcome.rs:142-178 clears the shared line independently. Compare a marked
timeout followed by a late failure with the text generated on the next banner refresh. Keep the form but state that the
host had not confirmed by the deadline, preserving advice to check Notifications. That works even for creates with no
row.

Suggested bucket: other, misleading persistent status. Confidence: confirmed by source.

Possible coverage: R-B403W and R-G2CDR require retaining the draft and message but do not require a continuing claim
about current host status.
