# All heading levels in a reply look the same

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You ask for a design review. The reply has three sections with several subsections each. Every heading is the same bold
colored line at the left edge, so "Risks" under "Option A" looks like a section of its own beside it. The marks that
told the levels apart in the agent's text have been removed.

## Details

`heading` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:3146-3156`) counts the hashes only to check that there
are one to six, and returns the text. `reply_into` turns each into a row of the same kind and tone, and no level is
kept. The view makes such a row bold (`view.rs:6577`), and neither color nor spacing differs.

Verify by following a second-level and a third-level heading through those places. Fix: keep the level and show it
within the monospace grid by color, weight, underline or space above.

Suggested bucket: `other`. It is common in long replies, but the text is all there. Confidence: confirmed from source.

Possible cover: R-Z6HX9 says headings "are styled within the monospace grid". It does not say that levels should look
alike.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
