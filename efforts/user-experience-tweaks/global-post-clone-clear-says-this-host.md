# The checkout command names its settings differently from the app

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The command that sets where managed checkouts go calls the settings by other names than the app does, and it does not
say that new checkouts are refused while no folder is set. Someone sent from the app's error to the command cannot tell
that they are about the same setting.

## Details

Bucket: `other`. Confusing wording; the stored values are right.

This was the second part of a finding whose first part, a confirmation that said "this host" when the post-clone command
was turned off for every host, is fixed (`TRIAGE_OUTCOMES_ARCHIVE.md`, `global-post-clone-clear-says-this-host.md`).
This part was added after that one was triaged and is undecided.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 found this. The command calls the
two settings by other names than the app does. The app refuses a managed checkout with "no checkout folder is
configured; set one in this host's settings or a default in Settings", under Checkouts
(`crates/farhelm-helm/src/sessions.rs:277`). Someone who then runs `farhelm helm checkout-config show` reads "root:
unset". Nothing connects the two, and `show` does not say that new checkouts are refused while it is unset. The help
says "working-copy root" and "hook" (`crates/farhelm/src/main.rs:1335-1420`) where the app says "checkout folder" and
"post-clone command".

Fix: use the app's two names in the help and in the output, and keep the names of the subcommands. Have `show` say that
checkouts are refused while no folder is set. Confidence: confirmed from source, not executed. Suggested bucket stays
`other`.
