# A file name printed as a file:// hyperlink does nothing, while the same name printed plainly can be clicked

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm teaches users that file names in a terminal can be hovered and downloaded. Tools that go further and mark their
file names as links, such as `ls --hyperlink=auto` or a search tool with linked results, get the opposite: those names
are completely dead. There is no underline, no hover and no answer to a click, while the same name printed plainly by
another tool works. The user cannot tell why.

## Details

`TerminalView::link_at` (`crates/gui/farhelm-gui/src/terminal.rs:687-698`) returns nothing for a program's hyperlink
whose target is not http or https, and does not go on to look for a printed path in its text. The grid model keeps those
cells the hyperlink's (R-7RD79). The test `a_hyperlink_that_is_not_a_web_address_is_inert` pins that nothing is said.

The caution behind this is that a program chooses both the label and the target. That argues against trusting the
target, and says nothing against treating the visible text like any other printed text: the host checks it, and the
hover shows the full path before a click.

Fix, in order of preference: for a hyperlink with an inert scheme, look for a path in its visible text, so that what the
user sees is what is checked. Or accept a `file://` target that names the session's own host and send its path through
the ordinary check and hover. Or at least show on hover that Farhelm does not open this kind of link.

Confidence: confirmed from source and spec. How often users run tools with such links on was not surveyed.

Suggested bucket: `other`. The path can be copied by hand.

Possible cover: R-017WP (`CONTRACT/file-links.md`) states this behavior outright: hyperlinks are "explicitly limited to
http and https", any other "is inert", and "to offer a file for download, a program prints its path". It gives no reason
and does not name the effect as accepted. If triage finds that the maintainer meant to accept it, one sentence in the
rule would settle it.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
