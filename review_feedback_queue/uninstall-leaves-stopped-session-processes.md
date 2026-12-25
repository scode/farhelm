# Following the uninstall steps still leaves a process for every stopped session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The uninstall steps say to stop sessions, close terminals, quit and uninstall. A stopped session keeps a small Farhelm
process that holds its last screen until the session is deleted. So someone who does exactly what they are asked still
has one Farhelm process per stopped session after `Farhelm uninstalled`, and the program that could end them is gone.
They stay until the Mac restarts.

## Details

Stop ends the agent but leaves its terminal process running with the final screen (R-EXVER). Uninstall ends no terminal
(R-CR8RW) and does not notice these processes, because they take no version lock (`hold_own_version`,
`crates/farhelm/src/main.rs:1836-1848`).

The preview says to stop local sessions and that sessions keep running otherwise
(`crates/farhelm/src/uninstall.rs:97-99`), which suggests that stopped ones leave nothing. The two website pages say the
same (`website/src/content/docs/docs/get-started/uninstall.md`, step 1, and
`website/src/content/docs/docs/using/update-and-uninstall.md:86-89`). Uninstalling a remote host is different: it stops
its terminal processes.

Fix: end the processes whose program has already ended, or at least tell users to delete their sessions, or say that the
leftovers go at the next restart. Ending them would need R-CR8RW and R-FTFT2 to change.

Confidence: confirmed from source and rule text; nothing was run.

Suggested bucket: `other`. No work is lost. The instructions simply do not give the clean removal they promise.

Possible cover: R-CR8RW, R-TKN0C and R-3A4GF do not speak of sessions that the user has already stopped.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
