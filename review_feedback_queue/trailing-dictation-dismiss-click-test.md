# The session-pane Dismiss test cannot detect a second click selecting terminal text

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test claims to catch a click selecting text after a microphone error disappears, but a leaked selection still
passes.

## Details

Review report dictation-1/l1 on b91b32f63b213dca56d4b8fb7ad05183be06f259

crates/gui/farhelm-gui/src/session_pane/tests.rs:7761-7778 checks only focus and absent host input after click_again.
The fixture at 3053-3080,138-148,350-358 disables mouse reporting and supplies only a top-row prompt. A local selection
keeps terminal focus and sends nothing. Verify by comparing terminal/attached/tests.rs:13706 under the same source
directory, which independently covers reporting with a fresh-click control. For selection, put text under Dismiss,
establish a selectable hit and assert the selection itself, or narrow the claim to focus. The chat link case is distinct
since direct_agent/links.rs:1308-1316,1701-1713 only independently suppresses labelled links, not the bare URL at
direct_agent/tests.rs:10306.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
