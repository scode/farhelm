# A click that slips a few pixels copies a whole paragraph and doesn't open the row

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You copy an error message from a browser and come back to paste it into the prompt. On the way you click a tool call to
look at it, and the pointer slips a few pixels before you release. The row is tinted but does not open. You click again,
it opens, and you paste. Instead of the error you get the row's summary line or a whole paragraph of the agent's,
because the slip counted as a selection and replaced your clipboard. Nothing said so.

## Details

Every left press on a row starts a selection (`select_start`, `crates/gui/farhelm-gui/src/direct_agent/view.rs:6030`).
Once the pointer has travelled more than `DRAG_SLOP`, 4 pixels (`view.rs:1282`), it counts as a drag, also inside the
same row (`select_over`, `view.rs:6047-6077`), and the release copies (`select_end`, `view.rs:6080`). Since selection is
by whole rows, the smallest slip copies a whole paragraph. The row's click handler does nothing while rows are selected
(about `view.rs:7270`), so the row does not open either.

Verify by following a press, a 5-pixel move and a release. Fix: ask for a longer travel while the pointer stays inside
the row it was pressed on, at least where the row opens on a click, or say briefly that lines were copied.

Suggested bucket: `other`. The original can usually be copied again. Confidence: confirmed from source; how often a
click slips that far is a judgement.

Possible cover: R-NZ6AQ (whole rows) and R-D132T (selecting copies, for terminals). Neither discusses a slip within one
row. See also `transcript-selects-whole-lines-only` from the same review.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
