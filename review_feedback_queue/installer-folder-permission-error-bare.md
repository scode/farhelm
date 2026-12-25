# If ~/.local/bin can't be written, the installer stops with a bare 'Permission denied'

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some Macs have a `.local` folder that belongs to the administrator, left by another tool installed with sudo. Farhelm's
installer then stops with one system error line. It does not say that Farhelm needs the folder, who owns it, or how to
repair it. The likely next guess is to run Farhelm's installer with sudo, which causes other trouble.

## Details

`scripts/install.sh:1008` creates `~/.local/bin` and `:1017` creates a temporary folder inside it. Neither has a failure
message, so the script ends with the line that `mkdir` or `mktemp` printed. Creating `~/Applications` at `:1172` does
have one.

To verify, read those lines, or run the script's test mode with a folder that can't be written.

Fix: give both steps an error that names the folder, says that it can't be written, and shows the command that gives it
back to the user (`sudo chown` with their own name). What happens after an install with sudo is recorded in
`installer-accepts-sudo-silently.md`.

Confidence: confirmed from source for the missing message.

Suggested bucket: `other`. An uncommon dead end with a short repair. Nothing is lost.

Possible cover: no rule, plan, queue entry or filter was found that covers this.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
