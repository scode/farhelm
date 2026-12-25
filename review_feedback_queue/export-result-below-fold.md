# The result of an export appears under the Import card, where it can be out of view

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Export configuration, picks a place, and the page may show no change. 'Exporting…', the success line
and the reason for a failure all appear at the bottom of the page, under the separate Import card. With the credentials
warning open the page is tall, so that line can be below the visible part, and the page does not scroll to it. If the
file could not be written, the button simply becomes usable again. The user may set off for the new machine without an
export.

## Details

`Transfer::render` (`crates/gui/farhelm-gui/src/settings/transfer.rs:1334`) draws the export card, the import card and
then `status_line` (line 1346). `set_outcome` (line 251) only stores the line. Once a file is chosen, an import's
outcomes are scrolled into view (`reveal_outcome`). An export's are only in `settled`, and only for a failure that stops
a waiting close of Settings; its comment says that, shown from its top, the page 'can leave the line below the fold in a
short window'. The test `a_failed_export_that_stops_a_close_is_scrolled_into_view` (`settings/transfer_tests.rs`) covers
that close and nothing else. An export that fails before the user presses Discard, or closes Settings from another page,
leaves its reason on a page that then closes unseen.

Even when the line is visible, an export's result sits under Import, away from the button that was pressed.

A fix draws each card's progress and result inside that card, under its button, and scrolls it into view when it
changes. Verify by rendering the page at the default and minimum window sizes with Include credentials checked,
answering an export with a failure, and comparing the line's bounds with the visible part of the dialog body.

Confidence: likely. The order and the missing scroll are confirmed from source; the unverified premise is that the line
is out of view at common window sizes, which was not measured. Suggested bucket: `other`. An unnoticed failed export
would matter in a move, and a rendering that hides the line at the default window size would make it `high`. Possible
cover: `R-FCTN5` covers only the waiting close, and `R-GP73S` asks for an adjacent error for other settings. The plan
`config-transfer-is-safe` made the result of an import visible and did not change an ordinary export.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
