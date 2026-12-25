# One failing shell startup file keeps the user out of Farhelm, with no way past

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm asks the user's shell for its search path when it starts, and refuses to open if that fails. A startup file that
works in a terminal can fail here: one that starts tmux, asks a question, or contacts a server that is down today. The
user then can't see, answer or approve anything in any session, including on remote hosts, until they have found the
fault in their shell files. If the cause is a network outage, there is nothing to repair.

## Details

`lookup` fails when the shell exits with an error, returns no value, or takes more than 30 seconds
(`crates/farhelm-desktop/src/login_path.rs:122-164`, `:205-209`). Startup turns each of these into the alert and an exit
(`crates/farhelm-desktop/src/lib.rs:207-221`, `:340-349`). The shell runs without a terminal and with empty input
(`crates/farhelm-desktop/src/login_path.rs:168-182`), so files that check only for an interactive shell behave as in a
terminal and fail.

The path is needed for programs that Farhelm starts by name, such as ssh. The app already has the path it was launched
with. Earlier versions carried on with that.

The updater starts only after a successful start (`crates/farhelm-desktop/src/lib.rs:277`), so a release that softens
this can't arrive by itself.

To verify, read those places, or start a development build with a shell file that exits with an error.

Fix: offer `Open anyway` in the alert, using the path the app was started with, and show a notice in the window that ssh
and other tools may not be found. Using the last path that worked is another possibility.

Confidence: confirmed for the refusal and for the missing way past it. The shell setups are ordinary examples and were
not run. What is uncertain is whether the maintainer's earlier decision was meant to include this.

Suggested bucket: `high`. Rare, but the user loses the whole app through something outside Farhelm. Sessions keep
running, so it is not `highest`.

Possible cover: R-0Q0JE, R-H3HCV and R-4XSVF specify the refusal and would have to change.
`spec-lore/crates/farhelm-desktop/HISTORY.md` (2026-12-19) says that the maintainer confirmed the 30-second limit and an
actionable refusal when the lookup fails. It gives no reason against a way past it.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
