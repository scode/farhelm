# The shortcut help omits when the extra confirmation expires

Reviewed commit: e4537b847a2f62ea794cf613b145b1702b001e66

## TLDR

On a Mac, closing a shell tab can leave you expecting the next Command-W to ask before deleting the session. Another
click or key press can already have ended that protection.

## Details

The help now distinguishes a natural exit from repeated tab closes. The next-input qualification applies to closing
another shell, leaving the separate session deletion sentence unclear.

### Evidence at the reviewed revision

The help now distinguishes a natural exit from repeated tab closes. The next-input qualification applies to closing
another shell, leaving the separate session deletion sentence unclear.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `confirm-1/f1` at `crates/gui/farhelm-gui/src/environment_ui.rs:1740`.

Synthesis corrected the test line after later additions to the file. crates/gui/farhelm-gui/src/environment_ui.rs:1740
and settings/transfer_tests.rs:1780 omit the main-terminal and first-input conditions in
CONTRACT/desktop-chrome-and-ui.md:432-435 R-X3S14. Compare terminal/set/tests.rs:5203-5211. Limit help and assertion to
session deletion when the main terminal takes over without intervening input.

Suggested bucket: other, misleading guidance. Loss would depend on reliance on inaccurate help, not an unauthorized
dispatch under the shortcut contract.

Confidence: confirmed by source, not executed.

Possible cover: R-0CP42 requires naming the exclusion.

Proposed drop: none
