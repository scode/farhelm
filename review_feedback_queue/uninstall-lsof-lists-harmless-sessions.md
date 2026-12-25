# The command that finds what blocks uninstall also lists running sessions

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

If some program still uses Farhelm, uninstall refuses and gives a command that shows which one, with the advice to quit
it. If sessions are still running, that command also lists the hidden process behind each of them, under the same
program name. The user cannot tell them apart from the real cause. Ending one ends that session and its agent, and
uninstall still refuses.

## Details

The message is built in `hold_versions` (`crates/farhelm/src/uninstall.rs:264-272`): some running program holds this
version, `lsof <program>` shows which, quit it, then run uninstall again.

On a Mac the processes that hold sessions run from the version's own program file, but on purpose take no lock on it
(`hold_own_version`, `crates/farhelm/src/main.rs:1836-1848`), so they never cause this refusal. `lsof` lists every
process that has the file open or runs from it, not only those that hold a lock. A likely real cause is a `farhelm`
command that is still waiting in some terminal.

Fix: say that entries whose full command contains `internal terminal-host` or `internal agent-host` are running sessions
and do not block the uninstall, or offer a command that prints full command lines. Plan `host-uninstall-is-complete`, PR
2, changes how this command is quoted, so both edits meet in the same place.

Confidence: likely. Which processes run the program and which hold the lock is confirmed from source. That `lsof` lists
a process for the program file it runs from is documented behavior of the tool and was seen on Linux. Its output on a
Mac was not observed.

Suggested bucket: `highest`, uncertain. Following the app's own advice, "`lsof ...` shows which. Quit it", can end a
user's running agent, and that does not even help the uninstall. A statement that leads a reader into losing running
work belongs there however seldom a blocking program and running sessions coincide. `high` can be argued, because the
user was asked to stop sessions first and the Mac output was not observed.

Possible cover: R-697Z8 asks for the `lsof` command and R-61X00 explains why these processes hold no version. Neither
speaks of this side effect. `uninstall-lsof-command-escapes-accents.md` is about quoting the path.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
