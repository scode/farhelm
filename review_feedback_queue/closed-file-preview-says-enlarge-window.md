# After Escape closes a file's preview, clicking the path advises enlarging the window

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user rests the pointer on a file path in a terminal or a chat, and its preview opens. They press Escape to put the
preview away. The path keeps its underline and pointing hand, so they click it, and Farhelm answers: "Can't download
file: the full file preview isn't visible. Enlarge the window and hover again." The window can already be full screen.
Its size has nothing to do with it. What works is moving the pointer off the path and back.

## Details

`Hidden::file_words` (`crates/gui/farhelm-gui/src/terminal/disclosure.rs:142-157`) gives `Hidden::Absent`, which means
that no preview is open, the same sentence as `Hidden::NotVisible`, which means that the preview does not fit. It does
so for a download and for a copy. `Hidden::link_words` (`:125`) separates the two for web links and says "Move the
pointer away and hover again".

Route: Escape closes the preview's layer while the file check stays ready, so the path is still underlined.
`click_visibility` (`crates/gui/farhelm-gui/src/terminal/attached.rs:3471`) returns `Absent`. The record of the drawn
panel remains, so `file_press_counts` lets the press count, and `FileLinks::clicked`
(`crates/gui/farhelm-gui/src/terminal/files.rs:325`) shows the words. In a terminal this needs the keyboard focus to be
elsewhere, because a focused terminal gives Escape to its program. In a chat the same words are used
(`crates/gui/farhelm-gui/src/direct_agent/links.rs:1419`).

The note above `TranscriptLinks::left` (`direct_agent/links.rs:1049-1054`) names two more cases in which a preview that
fits is held back, and says that web links do not advise a larger window there. File links still do.

Fix: give `Absent` its own file words for a download and a copy, as web links have, or stop drawing the path as
clickable once its preview was put away. To verify, open a file preview with focus outside the terminal, press Escape
and click. `a_click_after_escape_put_the_display_away_says_to_hover_again` pins the right advice for a web link only.

Confidence: confirmed from source. Suggested bucket: `other`, since the route is uncommon and nothing is lost.

Possible cover: R-FAJVX (`CONTRACT/file-links.md`) asks for the "enlarge the window" advice for a clipped or covered
preview, and this one is neither. R-7RPY1 (`CONTRACT/terminal-links.md`) gives that advice only when the size is the
reason, for web links. The plan `link-preview-refusal-advice.md`, whose change is in this code, says "File links do not
change: the same words". That limits what the plan built and gives no reason to keep advice that cannot work.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
