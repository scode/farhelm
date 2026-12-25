# A failed app update shows only an exit status and points to a log that does not exist

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When an update cannot be installed, for example because the disk is full or an old lock folder is in the way, the
installer writes a clear reason and often the remedy. The app throws that away. The user sees that the installer exited
with status 1 and is told to look in the app log, which a Mac app opened in the normal way does not keep. The same
failure returns every day and the user cannot learn why.

## Details

`spawn_installer` (`crates/farhelm-desktop/src/updater.rs:1537-1589`) copies the installer's output line by line to the
app's tracing output and returns only `the installer exited with {status}` (`:1587`). `run_installer` then deletes the
folder that held `install.log` (`:1531`). `install_failure_message` (`:1261-1290`) adds `(see the app log for details)`.

The app's tracing goes to stderr only (`init_tracing`, `crates/farhelm-desktop/src/lib.rs:479-487`). Nothing redirects
it, and no menu, setting or documentation page names an app log. The same pointer ends the refusal of an installation
that is too old (`crates/farhelm-desktop/src/updater.rs:1232`) and the failed automatic updates switch (`:278`), which
gives no cause at all.

What gets lost is useful. The locked install step writes a one-line reason and advice for each refusal
(`crates/farhelm-supervisor/src/installation/install.rs:131-150`), for example which leftover lock folder to remove, and
`scripts/install.sh:1230-1240` prints both to stderr.

Fix: carry the installer's error line and advice, shortened and escaped, into the reason shown in the hover, and put the
save error into the switch's message. Then either give the app a real log file and name it, or remove the pointer. Plan
`app-starts-and-explains` adds a bounded, escaped excerpt helper for the supervisor's log that could be reused.

Confidence: confirmed from source for the texts, the lost output and the stderr-only log. That macOS keeps no copy of
stderr for an app opened from the Dock is platform knowledge, not observed.

Suggested bucket: `high`. A failed update is an ordinary event, updates stop until the user acts, and what they need in
order to act is withheld.

Possible cover: R-R9AQJ records that file logging is not built. It gives no reason and says nothing about messages that
send the user to a log. R-68QRQ asks for the reason in the hover, and R-0GZCQ for a concrete, actionable error.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
