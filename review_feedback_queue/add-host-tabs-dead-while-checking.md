# Add host's kind choice looks usable during the check but does nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user mistypes an address that does not answer, presses Add and decides to make a sandbox instead. The kind choice
above the form looks as usual, but clicking it does nothing, and nothing says why. Only Cancel, which closes the whole
dialog, or waiting for the check to end gets them on.

## Details

`choose_kind` (`crates/gui/farhelm-gui/src/hosts/add.rs:805-808`) returns silently while the dialog is busy. The
control, `TabStrip` in `crates/gui/farhelm-gui/src/components/tab_strip.rs`, has no disabled form. The Tailscale
checkbox next to it is disabled while busy.

Verify: read both. Fix: give the control a disabled state whose help says 'Wait for the check to finish, or cancel'.

Suggested bucket: `other`, because the check ends within seconds and Cancel works.

Confidence: Confirmed from source.

Possible cover: No rule or record was found that covers it.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
