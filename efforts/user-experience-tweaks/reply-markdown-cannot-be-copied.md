# A reply can't be copied as the Markdown the agent wrote

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You ask the agent to write a pull request description or a README section, select its answer and paste it into GitHub.
Headings have become plain lines, code blocks have lost their fences so that their contents run together, a `# comment`
in a script turns into a heading, and tables arrive as words separated by tabs. You have to rebuild the formatting by
hand or ask the agent to write the text to a file. Farhelm still has the original, but nothing copies it.

## Details

By the time a reply is rows, `reply_into` in `crates/gui/farhelm-gui/src/direct_agent/transcript.rs` has taken out fence
lines, heading hashes, emphasis marks, link targets, table delimiters and quote marks. `copy_selection`
(`view.rs:6118-6153`) joins the rows' shown text, and `copy_table` (`view.rs:8013`) does so for a table. The reply's
source stays in its item, and no control copies it.

Verify by following a fenced block through `reply_into` to `copy_selection`. Fix: a control on a finished reply that
copies its original text, with characters that could deceive escaped as elsewhere. It would also give a way to copy a
long reply in one step (`transcript-drag-does-not-scroll` from the same review).

Suggested bucket: `high`, at the low end. Asking an agent for text to paste elsewhere is ordinary, and the damage shows
only after pasting. `other` can be argued, since asking for a file works. Confidence: confirmed from source.

Possible cover: R-Z6HX9 says "Copying gives what the surface shows", which specifies ordinary copying and does not speak
against offering the source as well. `efforts/direct-agent-experience.md` (around line 415) already lists a separate
Copy Markdown action as a later improvement outside the first table plan; it is not in the Planned part of `TODO.md`.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
