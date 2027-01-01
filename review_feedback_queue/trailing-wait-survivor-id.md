# The wait removal test reassigns the accepted prompt’s ID to the survivor

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The test can pass if the wrong message keeps a wait label after a queue update.

## Details

In crates/gui/farhelm-gui/src/direct_agent/tests/waits.rs:34-41,96-130 the two prompts start as guide (1) and later (2).
Rebuilding later alone starts at 1 again (tests.rs:815-836), violating the stable identity at
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:3778. A view that preserves the first row and replaces just its
reason can pass both text assertions. Retain the original second entry and check the surviving label by ID and the
removed entry’s absence. Source only.

Suggested bucket: other, test premise. Confidence: confirmed.

Possible cover: none

Introduced in 6ded7d91cbb569d51e213fc00649b588702678db.

Trailing review waiting/f3.
