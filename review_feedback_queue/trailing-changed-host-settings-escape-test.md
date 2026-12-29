# The changed Host settings Escape test can pass even when Save ignores intervening input

Reviewed commit: 65a90984e2df4c64f00ac571c172c563b14fbcd8

## TLDR

The test no longer catches a save that takes focus back after the user moved on.

## Details

Review settings-4/f2 at 65a90984e2df4c64f00ac571c172c563b14fbcd8

crates/gui/farhelm-gui/src/hosts/settings/tests.rs:1173-1217 says focus must follow recovery after Escape. It now checks
an independent mark before the answer and expects Edit destination, the same target as the save completion in
hosts/settings.rs:1107. A completion using a new mark would pass both assertions. Previously recovery landed on
Tailscale and could distinguish the two. Keep the Escape assertions and add a case moving focus to a different surviving
control before the answer, or arrange geometry so recovery picks a different target. Verify that an unconditional move
back would fail the assertion.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: none.
