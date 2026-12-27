# Screen reader users cannot tell which host a Keep sessions running button changes in Settings

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

Screen reader users cannot tell which host a Keep sessions running button changes in Settings.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/l13` at `crates/gui/farhelm-gui/src/settings/containers/lingering.rs:102-125`.

For two usable hosts with the same account name and lingering off, compare the exposed rows. Under
crates/gui/farhelm-gui/src/, settings/containers.rs:445-490 draws each host name via host_text.rs:276-278,289, which
supplies no accessible name. The adjacent status only names Ready. The row has no named group, and the parent at
:649-654 names the whole collection. settings/containers/lingering.rs:88-145 repeats the same warning, button, scope and
administrator command across the two rows. components/button.rs:1181-1186 uses the visible label by default. Only the
element ids and callbacks distinguish these controls, and element ids are not their spoken names
(vendor/gpui/src/window/a11y.rs:74,202-209). The visible host identifies the subject of this account-wide consent under
CONTRACT/keyboard-focus.md:187-194 R-R6TZG. Include its accessible HostText spelling in the button name and associate
the warning with the named host row.

Suggested bucket: other, an accessibility gap on a persistent account preference with multiple eligible hosts.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
