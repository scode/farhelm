# The "this drag did not copy anything" notice covers the terminal for 30 seconds after any drag, and can be wrong

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a terminal running vim, tmux or another program that uses the mouse, the user drags a split border or a scroll bar. A
second and a half later a card appears near the pointer, saying that the drag did not copy anything and how to copy
instead. The user was not copying. The card stays over their text for 30 seconds, does not go away when they type on,
returns after every such drag, and cannot be turned off.

It can also be untrue. If the program put the text on the clipboard through a system tool, or the copy arrived a little
late from a slow host, the card still says that nothing was copied.

## Details

`crates/gui/farhelm-gui/src/terminal/attached.rs:3651` (`drag_notice_released`) treats any primary drag of at least 4
pixels that a mouse-reporting program took as a failed copy, unless a clipboard write came through the terminal.
`drag_grace_over` (3676) raises the notice 1.5 seconds later. It does not consider how often the notice was already
shown. The words and times are in `terminal/drag_notice.rs`: `GENERIC_FIRST` says "this drag did not copy anything",
`SHOWN_FOR` is 30 seconds and `GRACE` 1.5 seconds. Only the time, the ×, the next mouse press in that terminal, or the
terminal being hidden puts it away.

Farhelm can see only copies made through the terminal (OSC 52). A tmux setup that pipes a selection to the system's
clipboard tool on the user's own machine copies without that. A write that arrives after the notice opened only raises a
counter (1171), so the notice stays up after the copy landed, including when the user followed its own advice.

Fix, keeping the useful first showing: close the notice on the next key sent to the program and on a late clipboard
write; say what Farhelm knows, for example "may not have copied anything"; and show it a limited number of times or
offer "Don't show again". The docs call it "a brief reminder"
(`website/src/content/docs/docs/using/work-in-a-session.mdx:60`).

Coordinate with `copy-key-suppresses-drag-notice.md`, whose decided fix lets the notice open even after a key press
within the 1.5 seconds. Without the limits above, that change makes this complaint more frequent.

Confidence: confirmed from source for when it opens, closes and what it says. The false case is likely; it rests on a
program copying only through a system tool, which is a common tmux setup and was not checked.

Suggested bucket: `other`. It is a repeated annoyance that a click clears.

Possible cover: R-5QGED ("It appears on every such drag") and R-CVZHA (30 seconds) specify this without a reason or an
acceptance. Both would change.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
