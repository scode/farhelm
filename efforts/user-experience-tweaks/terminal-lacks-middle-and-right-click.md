# Right-click in a terminal does nothing, and on Linux middle-click neither pastes nor receives a selection

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

People bring two mouse habits from other terminals: a right click for a menu with Copy and Paste, and on Linux a middle
click that pastes what was last selected anywhere. In Farhelm's terminals both do nothing, with no hint about what works
instead.

On Linux it fails in both directions. A command selected in the browser does not paste with a middle click at a Farhelm
prompt. An error selected in Farhelm does not arrive with a middle click in another window, which pastes something
older. Selecting in Farhelm replaces the ordinary clipboard instead.

## Details

When the program does not use the mouse, `press` returns for every button but the left
(`crates/gui/farhelm-gui/src/terminal/attached.rs:4258`). No terminal code opens a context menu. `end_selection` (4448)
writes only the ordinary clipboard, and a search of the terminal module found no use of Linux's primary selection.
Session rows elsewhere in the app do have a right-click menu.

Fix: on Linux, also write a completed selection to the primary selection, and paste it on a middle click that the
program does not own. On both platforms, offer a small right-click menu with Copy, Paste and, over a link, Copy link,
which would also settle `terminal-link-address-cannot-be-copied.md`. The two parts can be done separately.

Confidence: confirmed from source. The habits are general knowledge.

Suggested bucket: `other`. Copying on selection and the paste keys do the same job.

Possible cover: `docs/gpui/parity/terminal.md` records both gaps. "Scheduled for M3" lists the Linux primary selection
as postponed because "the Linux app has no users yet", and "Deviations from the old app" says that a right click selects
nothing because the desktop app has no such menu. Neither is a rule or a TODO.md entry. R-376YQ is only about programs
writing the primary selection.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
