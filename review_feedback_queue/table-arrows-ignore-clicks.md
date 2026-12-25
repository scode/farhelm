# The arrows beside a wide table's scrollbar do nothing when clicked

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent's reply holds a table wider than the pane. Under it is a bar with an arrow at each end. You point at the right
arrow, read "More columns to the right" and click it, as on any scrollbar with arrows. The table doesn't move. You may
think it is stuck before you try to drag the bar.

## Details

`table_rail` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:7858-7884`) builds each arrow as a plain label with hover
help and no click handler. The bar between them is the only part that moves the table by pointer, and Left and Right do
it once Tab has focused the table. The arrow disappears at its end of the table, as a button that no longer applies
would.

Verify in the closure named `arrow` at the top of `table_rail`. Fix: let a click move the table by a column or most of a
view, through `pan_table`, which the keyboard already uses.

Suggested bucket: `other`. The bar beside the arrow works. Confidence: confirmed from source; that users take the arrows
for buttons is a judgement.

Possible cover: R-PW8TS says "marks show on which side more remains". It specifies the marks and does not say they are
meant to ignore a click.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
