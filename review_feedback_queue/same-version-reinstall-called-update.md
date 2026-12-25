# Running the installer when already up to date says to reopen Farhelm to finish updating

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm updates itself in the background, so a user who runs the installer by hand often has the latest version already.
The installer downloads everything again and says that Farhelm is ready and must be reopened to finish updating. The
user interrupts their work, reopens the app and sees the same version. They can't tell whether something went wrong or
whether they were up to date all along.

## Details

The locked install step reports `updated` for any run over an existing installation
(`crates/farhelm-supervisor/src/installation/install.rs:105-113`, `:326-334`). It reads the previous version
(`:695-698`) and does not report it. `scripts/install.sh:1247-1249` knows only updated or fresh, and `:1269-1271` prints
the same text for every version. The advice to quit appears even when Farhelm is not open.

To verify, read those lines. `scripts/test-install-sh.sh:834` pins the restart advice after installing 1.2.3 over 1.2.3.

Fix: pass back the version that was installed before. If it is the same, say that this version was already installed and
its files were checked, and that Farhelm needs reopening only if it still shows an older version. For a real update,
naming both versions would help. Word the advice as `If Farhelm is open, quit and reopen it`.

Confidence: confirmed from source; nothing was run.

Suggested bucket: `other`. Common and untrue, but harmless.

Possible cover: R-B2P89 and R-19ZMS describe updating and do not address a run with the same version.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
