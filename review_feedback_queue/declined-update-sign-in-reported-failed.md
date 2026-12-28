# Cancelling or missing an automatic update's sign-in is reported as a failure

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm starts an automatic update. A question appears for a host that works fine, headed only 'For setup and updates'.
The user did not start anything, so they cancel, or they are away and it expires after two minutes. Farhelm then warns
about a failed update.

## Details

This finding concerns automatic updates that no manual action joined. `AutomaticProgress::publish_failure`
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
