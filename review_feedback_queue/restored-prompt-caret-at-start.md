# Restored and recalled prompts put the caret before the text

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You type half a prompt to an Antigravity (Farhelm) agent, look at another session, come back and go on typing. The new
words land in front of the old ones, because the caret is now before the first letter. The same happens when you press
Up to bring back an earlier prompt and add to it, when Escape takes a queued prompt back, and when a dropped connection
puts one back. Shells and terminal agents leave the caret at the end. If you don't look before pressing Enter, the
jumbled prompt goes to the agent.

## Details

Three places put text into the editor with `set_text`: a view made again with the kept draft
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:8684`), each step through the prompt history (4935) and a prompt
handed back (5437). The component's own comment says that such a call leaves the caret at the start of a multi-line
field, "which would send the next keystroke in front of a completed command"
(`crates/gui/farhelm-gui/src/components/text_input.rs:802-805`). Tab completion was moved to `set_text_at_end` for that
reason. Nothing moves the caret in the other three.

Tests know about it. Their comments say that a put-back prompt "leaves the cursor at its start" and that a restored
draft "puts the cursor at its start", and they press End first (`direct_agent/tests.rs`, about 3998 and 17514). A test
for the history walk expects typed text to land first.

The view is made again on an ordinary session switch, since it is kept only while submitted work or a note about an
unsent prompt is outstanding (`R-CZFGC`).

A fix is to put the caret at the end after a recall or a put-back, and to restore the saved position, or the end, with a
kept draft. Up starts a history step only from the first line, so a recalled prompt of several lines needs care: a
second Up should still go on through the history while the entry is unedited.

Confidence: confirmed from source and the tests' comments.

Suggested bucket: `high`. The harm is moderate, but it meets everyone who switches sessions with a draft or extends a
recalled prompt.

Possible cover: none found. `R-F8PMQ` and `R-ATSYP` say what text comes back, not where the caret goes.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
