# 'Set FARHELM_VERSION' doesn't say where, and the natural place is ignored

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Users who want a certain version are told to set `FARHELM_VERSION`. The obvious way is to type it in front of the
install command from their history. In a pipe that gives the variable to the download tool and not to the installer, so
the newest version is installed. Nothing shows that a version was asked for, apart from the version number in the
output.

## Details

The advice is in three messages (`scripts/install.sh:863`, `:865`, `:871`). `docs/install_uninstall.md:31-35` knows the
trap and says to set the variable on the `sh` side of the pipe. The website's page shows the right form in its section
on old releases (`website/src/content/docs/docs/using/update-and-uninstall.md:59`), but where it introduces the variable
(`:47-49`) it only names it.

Fix: print the whole command in the messages,
`curl -fsSL https://get.farhelm.io/install.sh | FARHELM_VERSION=vX.Y.Z sh`, and show the same line where the website
introduces the variable.

Confidence: confirmed from source; the shell behavior is ordinary and was not run.

Suggested bucket: `other`. A small trap that wastes a download and can bring back the version that the user wanted to
avoid.

Possible cover: no rule, plan, queue entry or filter was found that covers this.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
