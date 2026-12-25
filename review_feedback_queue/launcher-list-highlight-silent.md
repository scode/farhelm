# The launcher's command box does not tell screen readers which row is highlighted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A person using a screen reader opens New, lands in the command box and presses Down to go through recent setups,
templates or search results. Focus stays in the box while a highlight moves in the list, and nothing says which row it
is on. Enter applies that row, and on a recent setup it can start the session. The form's own fields still work, so they
can launch without the box, but the quick way is blind.

## Details

Paths are under `crates/gui/farhelm-gui/src/`. The rows of the empty box (`launcher/view/search/start.rs:373-400`) and
of typed results (`launcher/view/search.rs`, list role at 1111) are non-focusing option rows that set a selected state.
Nothing connects the focused field to the selected row, and the status lines in `launcher/view/search.rs` (866, 877 and
1081) carry messages, never the highlight. `docs/gpui/parity/launcher.md:1400-1401` records that the box does not report
the highlighted row, "as the model field does not".

To verify, look for the highlighted row in the accessibility tree while the box has focus. A fix announces the row on a
polite live label as the highlight moves, or wires the toolkit's link from the field to the row where the row's ancestor
has focus. In a wide window the list is part of the dialog and not a separate popover, so that link may work there. This
was not checked.

Two items from the same review have the same problem in other lists: `quick-switcher-highlight-silent` and
`slash-menu-silent-to-screen-readers`. One helper could serve all three, but each list needs its own change.

Confidence: likely. The missing link and announcement are confirmed from source; what a screen reader says was not
observed. Suggested bucket: `other`, because the form below the box is reachable. Triage may prefer `high`, as for the
quick switcher, since a blind Enter can start a session.

Possible cover: R-CE2QH (`crates/gui/farhelm-gui/src/launcher/model/INTERNALS.md:52-57`) accepts this gap for the model
input, with a reason that rests on its floating popover. It does not mention the command box.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
