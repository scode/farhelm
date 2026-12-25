# The 'too old to update' messages leave out the update that keeps everything

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone who returns to Farhelm after some months runs the installer and reads that their version is too old, that they
must stop their sessions and uninstall, and that their data may not carry over cleanly. The website describes a safer
way first: install 0.39.0, open it, then update normally. The message does not mention it, so users end sessions and
risk their history for nothing.

## Details

`check_upgrade_floor` (`crates/farhelm-supervisor/src/installation/install.rs:577-642`) gives one fixed list of steps
for every installation below the floor (`:632-638`), although it often knows the installed version.
`docs/install_uninstall.md:38-46` and `website/src/content/docs/docs/using/update-and-uninstall.md:53-67` describe the
step through 0.39.0 for versions from 0.23.0 to 0.38.x, and the website puts it before uninstalling.

The app's warning for the same refusal has the same gap (`crates/gui/farhelm-gui/src/update_readout.rs:312-318`). This
build is newer than today's floor, so its hover can appear only after a later release raises the floor. Users who have
this build then will read this text.

Both texts also say plain `farhelm uninstall`, which many Macs do not find. That is recorded in
`uninstall-command-not-on-path.md`.

To verify, read the list of steps and look for `FARHELM_VERSION` in it. `scripts/test-install-sh.sh:1391` pins the
present advice.

Fix: when the installed version is known and can step through, lead with
`curl -fsSL https://get.farhelm.io/install.sh | FARHELM_VERSION=0.39.0 sh`, then open Farhelm once, then run the
installer again. Keep uninstalling as the fallback. The app cannot know a later stepping release, so its hover should
link to the upgrade section of the website, or show a step that the installer passes back.

Confidence: confirmed from source and from both pages; nothing was run. That a later floor will again have a stepping
release is likely (R-52R0D), not certain.

Suggested bucket: `high`. It steers everyone who skipped enough releases to the way that is riskier for their data, at a
moment when they can't judge it. The data stays on disk, so it is not `highest`.

Possible cover: R-DPG2Z, R-2MV73, R-JJ8B8, R-E5MAA and R-AXW72 specify the uninstall-then-install steps. None gives a
reason for leaving out the other way.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
