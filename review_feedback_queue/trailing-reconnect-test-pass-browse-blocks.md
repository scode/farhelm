# The reconnect test can pass while Browse still blocks the form until the old reply arrives

Reviewed commit: e038d5218e76a37878124ad76a54b721d54a125c

## TLDR

The test promises that a reconnect immediately frees the launcher, but it only checks that the old list disappears.

## Details

Review launch-13/f1 at e038d5218e76a37878124ad76a54b721d54a125c

In crates/gui/farhelm-gui/src/launcher/browse_tests.rs:565-588 the pending case checks list absence then delivers the
old reply before doing anything else. Even the subsequent typing works during a pending read and cancels it
(browse_tests.rs:595-623, view.rs:1174). A regression that hid the stale panel but retained its pending hold would pass.
Check that Host opens or another Browse is admitted with the new incarnation before replying, then check the old reply
cannot release the new read. The current implementation does clear the read (view/browse.rs:254-261). This is a test
coverage defect only.

Suggested bucket: other, no demonstrated product failure. Confidence: confirmed by source

Possible coverage: none
