# The note about an unconfirmed prompt doesn't say that Up recalls it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You send a prompt, start typing the next one, and the connection drops for a moment. Afterwards an amber line above your
draft reads "Connection dropped before confirmation: refactor the…". It doesn't say whether the agent may already be
working on it, whether to send it again, or where the rest of the text is. One Up would bring it back. The notes for a
prompt you took back and for one the host refused say so, but this one doesn't. If the prompt had a file, the line tells
you to attach its file again without saying to what.

## Details

`before_quote` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:1052-1085`) builds these notes. For a prompt cut off by
a dropped connection, and for one cut off by a restart, it leaves out "(Up recalls it)" unless other prompts came back
too. Its comment gives the reason as leaving more of the quote in view. The text is in the prompt history in each case
(`settle_stale` at 3449, `bind_run` at 3534 and 3548, `put_back` at 5450).

A test in `direct_agent/tests.rs` (about 19050) pins the wording, and its own comment claims that the history skips the
prompt, which shows how the note reads.

A fix can be shorter than today's words, for example "May not have been sent (Up recalls it): …", and should cover the
restart notes too.

Confidence: confirmed from source.

Suggested bucket: `other`. Nothing is lost, but the user is left to guess at a moment of doubt.

Possible cover: `R-A70GF` asks for a note that names the prompt and says nothing about leaving Up out while the editor
is there. The queue item `trailing-cutoff-prompt-note-claims-not-received.md` is about the note for an empty editor.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
