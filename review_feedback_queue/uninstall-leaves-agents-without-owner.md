# Uninstall can leave agents running with nothing to show or stop them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Quitting Farhelm keeps agents running, which is intended. A user who then uninstalls and answers yes removes the only
program that shows those agents or can stop them. They may go on editing files and spending money. The only warning is a
dense paragraph before the question. It does not say how to stop a session or that Farhelm has to be opened again for
that, and the closing message says only that Farhelm was uninstalled.

## Details

The paragraph is at `crates/farhelm/src/uninstall.rs:97-99` and the closing text at `:208`. Uninstall does not look for
sessions (R-FTFT2). The processes that hold sessions deliberately take no version lock (`hold_own_version`,
`crates/farhelm/src/main.rs:1836-1848`), so the check for programs in use does not notice them either.

A second ordinary way in: the user runs uninstall while Farhelm is open. It refuses and says to quit Farhelm and retry,
without mentioning sessions. They quit, retry, and it succeeds with the agents still running.

Fix within the current rules: put the consequence on a line of its own next to the question, say how to avoid it (open
Farhelm, stop the sessions, then quit), and say after success that any session left running still runs and that
reinstalling Farhelm shows it again. Checking for live sessions would need R-FTFT2 to change.

Confidence: confirmed from source that uninstall goes ahead and that the agents keep running. That a reinstall shows
them again follows from the kept data folder and R-4EKRW and was not traced.

Suggested bucket: `high`. An ordinary sequence with a lasting effect that nobody sees. It is not `highest`, because the
prerequisite is stated before the question and no lost work was established.

Possible cover: R-3A4GF makes stopping sessions the user's prerequisite. R-CR8RW, R-TKN0C and R-81WC2 say that uninstall
ends no terminal and explains the prerequisite. None accepts leaving out how to do it, or the silence at the end.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
