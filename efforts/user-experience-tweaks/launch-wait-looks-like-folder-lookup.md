# A queued launch looks like an ordinary checkout folder lookup

Reviewed commit: ca52fce61a389d03d6dd0e6e7a7bf5eb61419f71

## TLDR

After choosing Start guarded session instead, the user sees a folder lookup. Nothing says the session will start on its
own. Editing the form while waiting can cancel the launch.

## Details

In `crates/gui/farhelm-gui/src/launcher/view/checkout.rs`, `submit_or_wait_for_preview` already keeps the pending launch
and handles repeated presses. While that launch is queued, say beside Launch that the session will start once the folder
is known. Announce it to screen readers. Keep controls still during a fast lookup and clear the hint on dispatch or
cancellation. Check an ordinary lookup too. It must make no such promise.
