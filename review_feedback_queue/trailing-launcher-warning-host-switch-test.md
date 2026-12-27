# The launcher warning test never changes hosts despite claiming to check that the warning follows the selection

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

The launcher warning test never changes hosts despite claiming to check that the warning follows the selection.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/f4` at `crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs:769`.

At crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs:767-825 only host1 is selected. The test would still
pass if placement.rs:328-332 always showed the first warning host. The separate disabled-host test at :188-205 explains
why the documented host2 step cannot work. Make a second host usable without a warning, select it and assert absence,
then return to host1 before enabling. Keep the unusable-host case in the existing disabled-host test.

Suggested bucket: other, regression coverage for which account the user sees.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
