# Permission timeout omits that the helm is still waiting and the change may yet apply

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

The timeout tells users to check Permissions before retrying without saying that the original change is still in
progress. It can reach the host after that check.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review protocol/l11 at `crates/farhelm-helm/src/sessions.rs:3575`.

Resolved by tracing the live command. crates/farhelm-helm/src/sessions.rs:3548-3579 bounds even the preflight in
crates/farhelm-helm/src/client.rs:3900-3952. sessions.rs:4790-4796,4806-4813,4828-4843 keeps the task running on expiry.
The message only says the host has not confirmed the change and where to check.
crates/gui/farhelm-gui/src/operations.rs:928-930,953-958 passes refusal words and status through, and
direct_agent/view.rs:7295-7316,7342 ends the local wait and shows those words. R-JEEEJ in
crates/farhelm-helm/src/sessions/CONTRACT.md:228-230 (9aa187205d56180c4874c5069033aee1b120e79d) changes the destination
for this action but still requires explaining the continuing wait. State explicitly that the helm is still waiting and
keep the Permissions direction. Check the text as well as the marker in ui_channel_tests.rs:1688-1716.

Reviewer priority — other, incomplete timeout diagnostic. Confidence: confirmed by source only.

Possible overlap — R-JEEEJ
