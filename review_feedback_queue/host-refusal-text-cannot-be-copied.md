# Setup and update messages with commands and paths cannot be copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some messages ask the user to do something on the host. The refusal for a very old Farhelm gives the path of its program
and of its data; a failed step quotes the remote error. The text cannot be selected and there is no Copy button, so long
paths must be typed off the screen. The connection error on the same row does have Copy.

## Details

The refusal dialog (`crates/gui/farhelm-gui/src/hosts/refusal.rs`, about 248) has Close and in some cases Remove.
`run_section` (`crates/gui/farhelm-gui/src/hosts/progress.rs`, about 560) draws step messages without a control. In
Hosts, `copy_button` is used only for the last connection error (`crates/gui/farhelm-gui/src/hosts.rs`, about 1086),
Copy plan (`crates/gui/farhelm-gui/src/hosts/setup.rs`) and the kept data path
(`crates/gui/farhelm-gui/src/hosts/uninstall.rs`).

Verify: list the uses of `copy_button` under `crates/gui/farhelm-gui/src/hosts`. Fix: a Copy button in the refusal
dialog and beside a failed step's message, copying the text as shown.

Suggested bucket: `other`, because the text can be read, and messages with long paths are uncommon.

Confidence: Confirmed from source.

Possible cover: R-H3RQE and R-NBDPZ require Copy for the connection failure. Neither accepts its absence elsewhere.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.

`show_and_forget` (`crates/gui/farhelm-gui/src/hosts/refusal.rs:156-178`) drops the record as soon as the dialog has
opened. After Close the reason is nowhere in the window, and the user has to run the action again to read it.
