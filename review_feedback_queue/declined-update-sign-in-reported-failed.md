# Cancelling the sign-in for an update is reported as a failure

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Update, is asked for a code they do not have at hand, and cancels. The host shows a red error and, with
Hosts closed, a warning that something needs attention. It is stranger when Farhelm started the update by itself: a
question appears for a host that works fine, headed only 'For setup and updates'. The user did not start anything, so
they cancel, or they are away and it expires after two minutes. Farhelm then warns about a failed update.

## Details

A cancelled, an expired and a refused question reach the caller as the same `SignInNeeded`, and `gui_reason`
(`crates/farhelm-helm/src/provisioning/setup_sign_in.rs:668-684`) words them all as 'SSH sign-in stopped before the host
was connected'. The app's error branch (`crates/gui/farhelm-gui/src/hosts/update.rs:213-217`) writes the note and marks
a failure; `rerun` in `crates/gui/farhelm-gui/src/hosts/setup.rs` does the same.

For an automatic update, `AutomaticProgress::publish_failure`
(`crates/farhelm-helm/src/provisioning/setup_sign_in.rs:98-127`) publishes a failed Update run. The question's purpose
line is fixed (`crates/gui/farhelm-gui/src/sign_in.rs:574-577`).

Verify: read those branches. Fix: treat the user's own cancel as a quiet end that leaves the ordinary Update badge. Say
in an automatic question that Farhelm wants to update this host. For an expired one say 'The update is waiting for you
to sign in'.

Suggested bucket: `other`, because the host keeps working and Update can be pressed again.

Confidence: Confirmed from source.

Possible cover: R-6F85B says that a cancelled, expired or failed sign-in counts as a failed automatic update, which
settles retries. It gives no reason for warning a user who cancelled.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
