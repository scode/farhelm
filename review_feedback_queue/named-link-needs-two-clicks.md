# A named link in a reply needs two clicks in two places

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent answers with a table of pull requests, each cell a link named "PR 123". You click one and no page opens.
Instead the row grows to show the address, wrapped over several lines in its narrow column, and you have to click that.
Clicking the name again closes the row. For ten pull requests that is twenty clicks. In a terminal, Farhelm shows where
such a link leads when you point at it and opens it with one click.

## Details

A label whose text differs from its target only opens or closes its line
(`crates/gui/farhelm-gui/src/direct_agent/links.rs:231-235`; `line_control`, `view.rs:7381-7431`). `markdown_line`
(`view.rs:6637-6687`) adds the address only while the line is open. Holding Cmd changes nothing. A second click in the
same place right after the line opened does nothing until the pointer moves. Tests pin it:
`a_label_discloses_its_escaped_target_without_opening_it` (`tests.rs:11611-11650`) and
`opening_and_closing_a_line_hold_back_the_link_under_the_pointer` (`tests.rs:11721-11775`).

The user guide says links here "work the same as in a terminal" (`work-in-a-session.mdx:151`). There, a link whose text
differs from its target shows the target on hover, warns about misleading labels and opens on one click. A remote
loopback address in the conversation already works that way too (R-99F5K).

Fix: show the destination in the same hover display, and open on a click once that display has been shown.

Suggested bucket: `other`. It is met often but works in two steps, and nothing is lost. Confidence: confirmed from
source and tests.

Possible cover: R-Z6HX9 says "clicking it with or without modifiers reveals the line's full text".
`spec-lore/HISTORY.md` (2026-12-21, R-Z6HX9) says the maintainer confirmed that such a click "only reveals the full
line", and that "This keeps the destination visible before a click can open it or download a file." Triage should decide
whether that settles it. The hover display would keep the destination visible as well, and the record does not compare
the two.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
