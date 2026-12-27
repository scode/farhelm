# The notices generator’s spec routing misses the desktop window’s completeness requirement

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

A review of which credits ship with Farhelm can miss the requirement that the desktop window include all bundled code
notices. No missing credit established in this update.

## Details

The reviewer traced this behavior to an earlier change, 544980ebaa79180e4a6c77bb353d90b0b5d26cae. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 544980ebaa79180e4a6c77bb353d90b0b5d26cae. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `dependencies-1/l3` at `crates/farhelm/CONTRACT.md:5`.

Commit `544980ebaa79180e4a6c77bb353d90b0b5d26cae` (history shows the desktop promise added after the generator manifest
in f88ae17d5c234dda90e31d89b6a2df68bf33eef7). Reviewed 4807269dc35b24926d0978906709890a7981b099 touches this
pre-existing gap. Record only.

crates/farhelm/CONTRACT.md:5-6,21-28 owns the generator but omits R-NHE74. crates/farhelm-desktop/src/lib.rs:111,130-142
embeds its output directly. CONTRACT/desktop-chrome-and-ui.md:327-335 requires that window to contain the bundled
notices. Removing a crate from the generator changes whether that promise holds. Route
crates/farhelm/notices/dependencies.txt alone with scripts/spec-for and check for the missing rule. Pin R-NHE74 in the
owner's implements_rules. R-6SWP4 concerns the Linux entry point and parity, which share the same output.

Suggested bucket: other, review coverage only.

Confidence: confirmed by source.

Possible cover: R-BT1JW covers the binary commands, not the window.

Proposed drop: none.
