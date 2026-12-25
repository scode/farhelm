# A Farhelm version chosen on purpose is replaced at the next automatic check

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone who installs a particular older release to avoid a problem gets the latest release installed again in the
background as soon as they open the app. After the next restart they are back on the version they wanted to leave. The
installer does not mention this, and neither does the page on the website that explains how to choose a version.

## Details

`automatic_due` is true at the updater's first wake (`crates/farhelm-desktop/src/updater.rs:923-934`), and the installed
older version is simply the baseline that the latest release beats. Nothing records that the version was chosen. The
user would have to turn off `Install updates automatically` in Settings within moments of the first start.

The installer knows that a version was given (`scripts/install.sh:841`) and says nothing about it at the end
(`:1261-1286`). `docs/install_uninstall.md:63-65` describes the replacement, but that file is not on the website. The
website's page mentions `FARHELM_VERSION` without it
(`website/src/content/docs/docs/using/update-and-uninstall.md:47-49`).

Where the older release cannot read the newer data, Farhelm does not open and never gets this far. The case left is a
first install of an older release, or two releases that share a data format.

Fix: when a stable version is chosen that is older than the latest, print one line, before handing over to that
release's own installer (`scripts/install.sh:951-989`), saying that automatic updates will replace it with the latest
release, and that Settings, App, Install updates automatically turns that off. Say the same on the website.

Confidence: confirmed from source and from the two pages; nothing was run.

Suggested bucket: `other`. Surprising, but recoverable and limited to users who choose a version.

Possible cover: R-8JGY2 says that a version can be pinned once automatic updates are off, and
`docs/install_uninstall.md` documents the replacement. Neither accepts that the user is not told.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
