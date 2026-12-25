# The installer calls going back to an older version an update and gives no warning

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The website tells users that they can install a specific release. Someone who goes back one version because a new one
misbehaves is told that Farhelm is ready and to reopen it to finish updating. After reopening, Farhelm usually does not
start, because the newer version has already converted its data. The installer could have compared the two versions and
did not.

## Details

The locked install step compares the target with the installed version only for runs that the app's updater starts
(`check_update_only`, `crates/farhelm-supervisor/src/installation/install.rs:513-567`). For a run from Terminal it
reports only that an installation existed (`:105-113`, `:326-334`), although `update()` reads the previous version
(`:695-698`). `scripts/install.sh:1269-1271` then prints `Farhelm X is ready` and
`Quit and reopen Farhelm to finish updating. Your sessions keep running.`

What follows is described in `older-app-on-newer-data-unexplained.md`: the older app refuses the newer data at startup.
The helm's data version differs between almost all minor releases, so this is the usual result of going back.
`docs/install_uninstall.md:102-105` says that going back works, and the website's page
(`website/src/content/docs/docs/using/update-and-uninstall.md:47-49`) offers it with no caution.

To verify, read those lines. `scripts/test-install-sh.sh:2826` pins a downgrade that ends normally.

A release older than the installer script is installed by that release's own installer (`scripts/install.sh:951-989`),
which cannot be changed any more. The current script prints only that Farhelm X is older than this installer, so its own
installer installs it. A warning therefore has to come from the current script before it hands over.

Fix: when the target is older than the installed version, say so, before the hand-over too: this replaces a newer
version, data written by the newer one may not open, and this command returns to it. Do not call it finishing an update.
Correct the two pages in the same way. Asking for confirmation is harder, because the script usually runs from a pipe.

Confidence: confirmed from source for the missing comparison and the closing text; nothing was run.

Suggested bucket: `high`. A documented command leaves the app unable to open without a warning. It is uncommon, and
installing the newer version again recovers, so it is not `highest`.

Possible cover: R-W63AJ allows the install and R-X436N says it does not prove local database downgrades safe. R-14F9Q
promises no downgrade path. None accepts the installer staying silent.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
