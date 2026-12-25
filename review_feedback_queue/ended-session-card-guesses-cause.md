# After a reboot, a finished session's card guesses why its terminal is gone

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user stops a session, or lets it finish, and keeps it to read later. The host restarts overnight. When they open the
session, a card stands where the last screen was: "This session's terminal is no longer running — it may have exited
outside Farhelm, never started, or been lost on the host". The bar below it says "Exited — stopped by user". Nothing
went wrong, and Farhelm knows how the session ended, but the card reads like a fault. It also doesn't say that the old
output is gone.

## Details

Bucket: `other`. It follows every reboot for every finished session that was kept, but nothing more is lost and the bar
shows the true status.

`text` in `crates/gui/farhelm-gui/src/session_pane/card.rs:269-286` has specific leads for an Interrupted session and
one general sentence for everything else, although the row carries the exit code, the note and a launch error. A session
that ended before the reboot keeps its status (R-CZ0W6), while its terminal contents do not survive one (R-8D35C), so
the supervisor reports the terminal as missing (`crates/farhelm-supervisor/src/service/status.rs:586-602`, `634-641`)
and the card shows.

The same sentence is wrong in more ways for three other kinds of session. A launch that failed has its error stored and
shown in the bar, while the card says that it may have "never started". When a launch failed while preparing its
checkout, Replace starts from the same settings, so the card should show the stored error before offering it. A directly
integrated agent has a chat and no terminal; what is gone is its transcript, which the card never says.

R-ZW3YM asks for "a recovery card explaining the missing terminal" and doesn't fix the words. R-2ASCV covers only
Interrupted.

A fix: when the status is Exited or Error, lead with it, for example "This session had already ended (stopped by user).
Its terminal output is no longer available, usually because the host restarted." Give directly integrated agents their
own sentence about the transcript, without promising that Restart brings it back. Keep the guess only for a session
whose end is unknown. Card tests in `card_tests.rs` can cover each. Confidence: confirmed from source.

This came from the whole-product user-experience review. It was read from source and not reproduced.
