# The warning about a withdrawn waiting update says to reinstall but not how

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The maintainer withdraws a release that Farhelm has already installed and that waits for a restart. Farhelm warns the
user to reinstall by hand before restarting, and says that reopening the app may start the bad version. It gives no
command, does not name a safe version and links to nothing. The install command from the website may fetch the same
withdrawn version again.

## Details

`readout()` builds the text at `crates/farhelm-desktop/src/updater.rs:547-552`. The refusal of a check by hand repeats
the same advice (about `:1155-1158`). The warnings for an interrupted install and for an update that cannot be verified
end with a command (`:560-590`), but this one does not.

Adding the plain install command would be wrong. The installer takes whatever `/latest` names and does not read
withdrawals (`scripts/install.sh:841-872`, R-WE41H), so while `/latest` still names the withdrawn release the command
installs it again. The documentation page says only that the version readout explains what to do
(`website/src/content/docs/docs/using/update-and-uninstall.md:31-33`).

Fix: end the text with a command pinned through `FARHELM_VERSION` to a version known not to be withdrawn, or say to keep
Farhelm open until a fixed release arrives, and link a documentation section. The updater cannot prove that going back
to the running version is safe (R-FG2CB), so the text should not promise that.

Confidence: confirmed from source for the texts and the installer's default. Whether `/latest` still names a withdrawn
release at that moment depends on how releases are run.

Suggested bucket: `high`. It is rare, but it is the moment when users must avoid a harmful release, and the advice
cannot be followed as written.

Possible cover: R-ZNCTS specifies the warning and records as a known gap that an ordinary relaunch can open the
withdrawn version. R-DCHSH and R-FG2CB cover not replacing it automatically. None accepts leaving out how to recover.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
