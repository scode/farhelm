# Users of shells other than bash and zsh are not told that Farhelm doesn't support theirs

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm needs bash or zsh as the login shell. One page of the website says so. Someone who copies the install command
from the front page and uses another shell, such as fish or Nushell, is told that Farhelm is installed. Farhelm may then
refuse to open, with an alert telling them to check their shell startup files. Those files are fine, and nothing says
that the shell itself is the problem.

## Details

The limit is on the website's install page (`website/src/content/docs/docs/get-started/install.md:17-18`: other shells
aren't supported, agents and terminal tabs may not start, and on a Mac Farhelm may not open).
`scripts/install.sh:1261-1286` prints its closing text without looking at the shell, and the command stands alone on the
front page (`website/src/components/InstallCommand.astro:16`).

At startup the app runs a command line in POSIX style in the login shell
(`crates/farhelm-desktop/src/login_path.rs:19-23`). Any unusable answer gives the text that the login shell did not
return a usable PATH and that the startup files should be checked (`:62-66`).

To verify, read both texts, and run that command line in Nushell and in fish.

Fix: when the login shell is neither bash nor zsh, have the installer print one line saying that Farhelm supports only
those two and what may not work. Say the same in the alert when the shell is another one.

Confidence: confirmed for the documented limit, the installer's silence and the alert's words. Unverified: which shells
give an unusable answer. From its syntax Nushell should, and fish probably does not.

Suggested bucket: `other`. A minority of users, but for them the first run fails with advice that can't help.

Possible cover: none for the silence; the website page documents the limit itself.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
