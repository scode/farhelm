# On Linux, Ctrl+C with conversation lines highlighted interrupts the agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While the agent works, you drag over some lines of its reply on Linux. They stay highlighted, so you press Ctrl+C to
copy them, as in most desktop applications. Farhelm takes it as an interrupt: with an empty editor the agent's turn is
cancelled, and with a draft the draft is cleared. The drag had already copied the lines, but nothing told you.

## Details

Ctrl+C in the prompt editor with nothing selected in the editor itself runs `interrupt`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:4294`). It clears a draft if there is one and otherwise calls
`cancel_turn`. It never asks whether transcript rows are selected. The copy chord on Linux is Ctrl+Shift+C (`key_down`,
`view.rs:4612-4632`). `select_end` (`view.rs:6080`) copies on release and leaves the rows highlighted. On a Mac, Cmd+C
copies highlighted rows, so this is Linux only.

Verify by reading those functions. Fix: when rows are highlighted, let the first Ctrl+C copy them and clear the
highlight, so that the next one interrupts.

Suggested bucket: `other`. The key is the documented interrupt and terminals behave the same way. A cleared draft stays
in the prompt history. Stopping a turn also ends the command it is running, which has to be asked for again; that was
considered for a higher bucket and judged recoverable. Confidence: confirmed from source.

Possible cover: R-DBDAA and the website's keyboard shortcuts page specify the interrupt. Neither mentions highlighted
rows. `ctrl-insert-interrupts-direct-agent.md` in the queue is about the other copy key with nothing selected.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
