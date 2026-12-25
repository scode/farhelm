# A chat transcript can only be copied in whole lines

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You ask an agent in the Farhelm interface for a command and it answers in a sentence: "Run cargo test -p foo and check
the log." You drag over the command to copy it. The whole paragraph is highlighted and lands on your clipboard,
replacing what was there. There is no way to select less: no character selection, no double-click for a word, no copy
control for a command, an address or a single table cell. A shell tab in the same session selects by character.

## Details

The selection holds only the row where the drag began and the row it has reached (`Selection`,
`crates/gui/farhelm-gui/src/direct_agent/view.rs:2147`). `select_start` (`view.rs:6030`) and `select_over`
(`view.rs:6047-6077`) take the row under the pointer and nothing finer. Travel of more than `DRAG_SLOP`, 4 pixels
(`view.rs:1282`), counts as a selection, also inside one row, and `select_end` (`view.rs:6080`) copies at once.
`copy_selection` (`view.rs:6118-6153`) joins the text of whole rows. A row is one line of the reply as the agent wrote
it, so a paragraph is one row however often it wraps. In a table a row is all of its columns, those out of view
included.

The only copy control in the transcript is Copy table. The view, link and table files have no context menu and no copy
action for a link. The user guide (`website/src/content/docs/docs/using/work-in-a-session.mdx:151`) lists "selecting
text" among what works here and does not mention the limit.

Verify by following a drag inside one row through those functions. Tests pin it: `a_selection_copies_whole_table_rows`
(`tests/tables.rs`) and `a_label_discloses_its_escaped_target_without_opening_it` (`tests.rs:11611-11650`).

Fix: keep a character position beside the row at both ends (rows with links already have a text probe that maps the
pointer to an offset), and select a word on a double-click. A smaller step is a copy action for inline code, code blocks
and links.

Suggested bucket: `high`. Copying part of an answer is an everyday action, it fails every time, and each attempt
overwrites the clipboard. Confidence: confirmed from source.

Possible cover: R-NZ6AQ says "selection is by whole rows" and R-Z6HX9 describes what a copy holds. Neither gives a
reason or accepts the cost. Related records from the same review: `copied-reply-carries-its-age`,
`transcript-has-no-right-click-menu` and `slipped-click-copies-whole-paragraph`.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
