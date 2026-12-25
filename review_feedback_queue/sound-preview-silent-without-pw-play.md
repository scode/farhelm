# On Linux without pw-play no sound ever plays, and the preview button does not say so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Linux machine that lacks PipeWire's `pw-play` program, the user opens the Notifications page and presses the play
button beside Session waiting. Nothing is heard and nothing changes on screen. They check the volume and the output
device and find nothing wrong. The switches still show that sounds are on, so they go on relying on a bell that can
never ring.

Only people running a Linux build meet this today, since no Linux app is shipped yet.

## Details

The Linux player runs `pw-play <file>` from the `PATH` (`PROGRAM`, `crates/farhelm-desktop/src/sound.rs:97`). A failed
start, an unset `XDG_RUNTIME_DIR` and sound files that cannot be written are logged at debug level only (`PwPlay::new`
and `serve` in the same file). The module docs give the reason: a machine without PipeWire would otherwise log a line
per sound. That holds for background sounds and not for a preview, which the user pressed to find out whether sounds
work. The preview calls `crate::sounds::play` (`crates/gui/farhelm-gui/src/settings/choices.rs`, about 832), and the
`Player` trait returns nothing.

The README and the website do not mention `pw-play` or PipeWire.

Fix: let the player say whether it can play, and show a line in the Sounds card when it cannot, for example "Sounds need
PipeWire's pw-play, which was not found". Name the requirement in the Linux build instructions.

Confidence: confirmed from source, not run. Which distributions lack `pw-play` was not checked. Suggested bucket:
`other`: Linux builds only, and only without the program.

Possible cover: none. R-EPBN2 specifies the play buttons and does not mention failure, and the list of silent exceptions
in R-0GZCQ (`CONTRACT/global.md`) does not include sounds.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
