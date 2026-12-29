# The unseen-command arrow test never adds a row to the open menu

Reviewed commit: 52dfe9ad3074ea1c204f3b48a8b90af782efa9c6

## TLDR

The test for skipping new commands before they appear would still pass if Down picked an unseen command.

## Details

Review composer-4/l6 at 52dfe9ad3074ea1c204f3b48a8b90af782efa9c6

Static review under crates/gui/farhelm-gui/src/direct_agent. tests.rs:29493-29524 starts with clean already listed.
slash.rs:463-466 ignores subsequent lists and the test asserts only two rows exist. The presented and current counts are
identical. Replacing slash.rs:1371-1374 with the current count would pass it. tests/slash_menu.rs:333-357 and
tests/draft_kind.rs:382-403 allow presentation before acting. Keep the second-batch check and separately check an
initially empty agent section, first arrival with more matching rows drawn than presented, and arrow behavior on either
side of presentation. R-51AQN expressly requires skipping unseen additions and names the changed test.

Suggested bucket: other, coverage regression only. Confidence: confirmed.

Possible coverage: none
