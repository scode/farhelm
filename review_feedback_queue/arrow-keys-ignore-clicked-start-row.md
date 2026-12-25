# After a click in the launcher's side list, Down starts again at the top and two rows look selected

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user clicks the third template in the launcher's side list. It fills the form and stays highlighted. To try the next
one they press Down. The highlight appears on the first recent setup at the top while the clicked template also stays
highlighted. Only a small return symbol tells them apart. Enter now launches that top recent setup.

## Details

The row that filled the form and the row the arrow keys are on get the same accent fill, because `draw_start_rows`
computes `selected` from either (crates/gui/farhelm-gui/src/launcher/view/search/start.rs:296-297). The arrow keys start
only from the keyboard highlight (crates/gui/farhelm-gui/src/launcher/view/search/start.rs:93-109), which taking a row
clears, so Down goes to the first row. The accessible selection follows only the keyboard highlight, so a screen reader
is not misled.

To verify, click a template in the side list, press Down and look at the list.

A fix would start Up and Down from the marked row when there is no keyboard highlight, or draw the mark differently from
the highlight.

Confidence: confirmed from source. Bucket: `other`. R-7Y3X4 says the marked row has the same fill as a highlighted one,
and R-X617Z says Down moves a highlight into the list. Neither discusses the two together. This finding came from the
whole-product user-experience review and was read from source, not run.
