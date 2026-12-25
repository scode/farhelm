# The setup question for an SSH host has no way back to what was typed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user fills in Add host, waits for the check, perhaps signs in, and then reads the setup plan. They notice the wrong
account name or a forgotten alias. The only way out is Cancel, and Add host then opens empty. For a sandbox the same
question offers Back and keeps the entries.

## Details

`confirm()` in `crates/gui/farhelm-gui/src/hosts/setup.rs` (about 200 to 363) offers Cancel, 'Set up, don't ask again'
and Set up; only `confirm_creation()` adds Back. The offer already holds the destination, the alias and the Tailscale
choice, and `reopen()` in `crates/gui/farhelm-gui/src/hosts/add.rs` restores them after a refused setup, so the pieces
exist.

Verify: compare the two functions. Fix: add Back through `reopen()`, except when an agent asked for the host.

Suggested bucket: `other`, because only two short fields are lost.

Confidence: Confirmed from source.

Possible cover: R-J6JKN and R-HW2HV specify the question and the sandbox's Back and give no reason for SSH having none.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
