# Several places say to run plain farhelm uninstall, which a default Mac can't find

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm's command is placed in a folder that a Mac does not search by default, and the installer does not say so. The
message for an installation that is too old to update, the matching hover in the app and the website's update page all
tell the user to type `farhelm uninstall`. The terminal answers that there is no such command. The user may conclude
that uninstall is not available and delete things by hand.

## Details

The bare command is at `crates/farhelm-supervisor/src/installation/install.rs:632` (advice of the too-old refusal),
`crates/gui/farhelm-gui/src/update_readout.rs:315` (the hover) and
`website/src/content/docs/docs/using/update-and-uninstall.md:65` and `:89`. In the installer's refusal, a following line
covers the case that uninstall is unavailable with a removal by hand, so the wrong conclusion has a ready next step that
skips uninstall's checks.

The working spelling, `~/.local/bin/farhelm uninstall`, is already used in the installer's closing line
(`scripts/install.sh:1286`), in uninstall's own messages, in the updater's text about an interrupted uninstall
(`crates/farhelm-desktop/src/updater.rs:570-575`) and in `website/src/content/docs/docs/get-started/uninstall.md`.

Fix: use the full path in all four places. The installer's refusal already knows the folder (`bin_dir`).

Confidence: confirmed for the texts. The default `PATH` of a Mac is general platform knowledge.

Suggested bucket: `other`. It costs confusion and a rougher removal, and a full guide is one link away.

Possible cover: R-DPG2Z, R-2MV73 and R-E5MAA write the command as `farhelm uninstall` without speaking of the `PATH`.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
