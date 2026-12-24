# Files saved from a host carry no macOS downloaded-from-the-internet mark

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A file written by an agent on another machine and saved to the Mac's Downloads folder is not marked as downloaded from
the internet. If the user later opens it from Finder, or has added its type to the list of types to open, macOS does not
show the prompt it would show for a browser download.

## Details

Bucket: `other`. It removes an operating-system warning and does not cause a compromise by itself: the user still has to
open the file, or have added its type to the list of types to open. An established harm without that act would make it
highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-hosts-3/l3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-4NRBB's summary says the app 'deliberately does not set the macOS quarantine flag on
files it downloads', and its detail repeats the effect. It matches fully but gives no reason and does not say that the
behavior is accepted, so it does not pass the test for acceptance. If the maintainer confirms the choice, only the
missing reason is left to write down. (CONTRACT/file-links.md R-4NRBB)

Location: `crates/farhelm-helm/src/downloads.rs:376`.

`save_download` writes the host's bytes to staging and publishes them with a link
(`crates/farhelm-helm/src/downloads.rs:376-396`). `download_file` may then pass the saved path to the opener
(`downloads.rs:200-235`), which on macOS runs /usr/bin/open (`crates/farhelm-desktop/src/lib.rs:76-89`). No code in the
helm, desktop or GUI crates mentions quarantine, and a search for LSFileQuarantine in packaging, crates, scripts and
releasing, which includes the installer that writes the app's Info.plist (`scripts/install.sh:450-484`), had no match.
Established route: a file-link click saves the file. Not established: harm without a further user act. Opening needs a
separate Finder open, or a Cmd-click on a type in the user's list; the default list is plain text and raster images
(`crates/farhelm-proto/src/open_extensions.rs:12`), and Settings warns that opening other types may run code
(`file_types.rs:69-70`).

Verify: read the cited code; no run was made on macOS.

Fix: set the quarantine attribute on the staged file before publishing it, or keep the behavior and state the reason in
the rule.

Confidence: confirmed that the code sets no marking and that the spec says so; the effect on macOS prompts is taken from
the rule's own text, not observed.

Possible cover: R-4NRBB (`CONTRACT/file-links.md:78, 414-418`), summary: 'The desktop app deliberately does not set the
macOS quarantine flag on files it downloads.' Detail: 'Files the desktop app saves do not carry the "downloaded from the
internet" prompt a browser save would carry.' The detail gives no reason and does not call it an accepted risk.
