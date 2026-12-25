# If this computer's background process dies, the whole app must be quit to start it again

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has sessions open on their own computer and on two servers. The background process that serves the local
sessions crashes, or the user kills an unfamiliar process. Local sessions turn unavailable, and the app says to quit and
reopen Farhelm. There is no button to start the process, although the app starts it at every launch and nothing else is
affected. Quitting closes the view of the work on the servers and throws away prompts that were typed and not sent.

## Details

Suggested bucket: `other`. It needs a crash or a killed process, and the sessions survive it.

The remedy is at `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:699-701`. The code that starts the process runs
only during the app's start, in `DesktopBootstrap::start` (`crates/farhelm-desktop/src/lib.rs`), and nothing offers it
to the running app.

Fix: let this computer's row and the session card offer Start, which runs the same step again. At the least, say that
sessions keep running and that unsent text will be lost. To verify, look for callers of the start step outside the
launch path.

Confidence: confirmed from source for the advice and for the start step having no other caller. How often the process
dies is unknown.

Possible cover: R-QG9WJ says "Nothing starts it at login or restarts it after a crash before the app is opened again",
without calling that accepted or giving a reason. R-8E43S specifies the quit-and-reopen instruction. The `TODO.md` entry
about running this process as the same launchd job that remote Macs get would remove most cases; it stands outside the
Planned bucket, so a fix here should be weighed against it.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
