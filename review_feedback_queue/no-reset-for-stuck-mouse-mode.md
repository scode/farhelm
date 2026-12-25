# After a dropped ssh connection, the mouse types codes into the shell and nothing in the app resets it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a shell tab the user has an ssh connection open with tmux or vim using the mouse. The laptop sleeps and the
connection drops. Back at the local prompt, every click and every turn of the wheel types codes such as `[<0;34;12M`
into the command line, and dragging no longer selects text. Typing `reset` blind or opening a new tab helps, but nothing
in Farhelm says so. Terminal and iTerm2 have a reset command in their menus.

## Details

The emulator tracks the mouse modes a program turned on until something turns them off; its module docs
(`crates/farhelm-terminal-emulator/src/queries.rs:121-129`) already treat such typed garbage as worth preventing in a
neighboring case. A program that dies with its connection never turns them off, and shells do not. The app's actions
(`crates/gui/farhelm-gui/src/actions.rs:346-462`) include no reset, and a search of the user docs found no advice.

To verify, print `\e[?1002h\e[?1006h` in a shell tab and click. A fix adds a Reset terminal action for shell tabs that
clears mouse reporting, bracketed paste, the alternate screen and similar modes, keeps the history and sends nothing to
the program. Without that, a line in the docs that names `reset` would help.

Confidence: confirmed from source for the modes and the missing action; not run. Suggested bucket: `other`: a known
command and a new tab both repair it.

Possible cover: R-XDFJ3 (`CONTRACT/terminal-core.md`) records wrong modes after Farhelm lost output as a known gap. A
program that died is a different trigger.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
