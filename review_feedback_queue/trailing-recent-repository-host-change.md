# A recent repository setup follows a retargeted host after it fills New

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

After picking a recent setup for a managed checkout, the user can launch it on the replacement machine without choosing
that machine again.

## Details

The reviewer traced this behavior to an earlier change, cecad3ca26bfc28ee5db5a0116ae1dc49105ff3a. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, cecad3ca26bfc28ee5db5a0116ae1dc49105ff3a. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/l6` at `crates/gui/farhelm-gui/src/launcher/view/recents.rs:115`.

Commit `cecad3ca26bfc28ee5db5a0116ae1dc49105ff3a` (pre-existing repository branch, contract reaffirmed by
69b47a855328c6878b538a48227f92de213848d4)

Trace a click rather than Enter (CONTRACT/launcher-flow.md:311).
crates/gui/farhelm-gui/src/launcher/view/recents.rs:114-124 takes the repo without binding it. The display source is not
a launch check. draft.rs:1301 excludes checkouts from folder checks. view/checkout.rs:367-409 automatically obtains the
replacement host’s preview. request.rs:334,492-517 accepts the new preview. This contradicts
launcher/recents/CONTRACT.md:42,54-59 R-AQDRR and CONTRACT/hosts-connection.md:97 R-505C2. Keep a distinct applied setup
claim until re-selection, or narrow both promises if intentionally folder-only. folder_default_tests.rs:770 covers only
a plain folder.

Suggested bucket: other, rare wrong-machine choice with updated preview visible, no established loss.

Confidence: confirmed by source, not executed.

Possible cover: R-EJQPF covers folders only, not an explicit exception for recent repository setups.

Proposed drop: none
