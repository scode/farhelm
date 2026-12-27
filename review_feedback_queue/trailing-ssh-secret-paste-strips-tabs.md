# Pasting an SSH password or passphrase silently drops embedded tabs

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

Users with a tab in their password or key passphrase can no longer paste the correct answer into SSH sign-in. The masked
field conceals the change.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `gpui-1/l6` at `crates/gui/farhelm-gui/src/components/text_input.rs:595`.

crates/gui/farhelm-gui/src/sign_in_form.rs:42,102-111 uses the masked one-line field and submits its text.
crates/farhelm-helm/src/askpass.rs:166-174 allows tabs. Compare gpui-base 0.9.1
src/input/base/state.rs:3269-3288,4143-4147 with 1.1.0:3795-3813,5062-5074,5773-5778. The new normalization removes tabs
from pasted strings. crates/gui/farhelm-gui/src/components/text_input.rs:595-605,1418-1437,1657-1662 uses that mode even
for the custom replace path. Preserve valid characters in a masked SSH answer field, with a test checking the exact
submitted text on both paste paths. R-REZPK covers password and key passphrase questions.

Suggested bucket: high, rare but can prevent sign-in entirely for that host.

Confidence: confirmed by source, no execution.

Possible cover: R-5W6NH discusses line endings on Wayland, not tabs.

Proposed drop: none
