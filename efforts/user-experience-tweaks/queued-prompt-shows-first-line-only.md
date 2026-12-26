# A queued prompt shows only its first line

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While a permission request waits, you send a prompt of several paragraphs that begins with "Two things:". The screen
shows "Two things: queued" and nothing else. You can't check whether the second item or the whole paste went, and
clicking the row does nothing. To look, you have to take the prompt out of the queue with Escape or copy it into the
editor with Up. Several waiting prompts that begin alike can't be told apart.

## Details

`waiting_prompt` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:9037-9058`) draws the first line with visible text
and then "queued" or "sending…". Nothing marks the cut, and its comment says that a waiting prompt has no drawer.
`local_rows` (9079-9103) uses it both for prompts the host holds and for those on their way. The app has the full text
in both cases.

A fix is to draw the prompt as it will look once sent, or to fold it with a row that says how many more lines there are,
as the conversation does for long content.

Confidence: confirmed from source.

Suggested bucket: `other`. The text is safe, only out of sight.

Possible cover: none. `R-ATSYP` in `CONTRACT/direct-agents.md` says that a held prompt shows as queued and doesn't say
how much of it.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
