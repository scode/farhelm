# On a Mac, Escape after marking sessions goes to the open agent instead of clearing the marks

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Mac user is working in one session, so its terminal has the keyboard. They Cmd+click two other sessions in the list to
mark them, change their mind and press Escape. The tooltip of the Clear button and the documentation both say that
Escape in the list clears the marks.

The marks stay. The key goes to the terminal, and coding agents commonly take Escape as the order to interrupt what they
are doing. So the documented way out does nothing visible in the list and can stop the open agent in the middle of its
work.

## Details

On macOS a click gives no keyboard focus to controls that act like buttons (`CLICK_FOCUSES_CONTROLS`,
`crates/gui/farhelm-gui/src/focus.rs:142`), and the list's rows are such controls
(`crates/gui/farhelm-gui/src/components/list_row.rs:166`). A click that marks a session does not open it, and only an
opening click moves the focus (`crates/gui/farhelm-gui/src/session_list/row.rs:530-543`). Marking by Shift+drag moves no
focus either. Escape clears the marks only when the key reaches the list (`escape_in_list`,
`crates/gui/farhelm-gui/src/session_list/marking.rs:851`), and the terminal is outside it. On Linux the click focuses
the row, so the problem doesn't occur there.

The tests `escape_in_the_list_clears_the_marks_and_goes_on`
(`crates/gui/farhelm-gui/src/session_list/marking_tests.rs:1036`) and the one after it first put the focus on a control
of the list. The promise to the user is in the tooltip at `marking.rs:1042` and in
`website/src/content/docs/docs/using/session-list.mdx`, lines 101-104.

How to verify: in a test, turn click focus off as on macOS, focus the terminal, Cmd+click a row and press Escape. The
marks should go and the terminal should receive nothing.

Fix: move the focus to the list or the marked bar after a click that marks, or let the first Escape after a marking
gesture clear the marks. At least the tooltip should not promise a key that goes elsewhere.

Possible cover: R-14JB5 says that Escape clears marks in the list, R-WRNKE says that on macOS no click focuses a
button-like control, and R-Y35VV says that a focused terminal keeps Escape. Each specifies its own part. None accepts
what they do together.

Suggested bucket: high. The documented key fails on a main platform and can interrupt an agent. Confidence: confirmed
from source that Escape goes to the terminal when it had the keyboard. What the agent does with it depends on the agent
and was not checked.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
