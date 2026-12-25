# Escape does nothing when a file is attached and a prompt is queued

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent waits for an approval and one prompt is queued. You attach a screenshot for a follow-up, then change your mind
about the queued prompt and press Escape. Nothing happens, however often you press it. Nothing says that the attached
file is what stands in the way, or that Ctrl+C would stop the turn.

## Details

`escape` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4221-4246`) takes the newest queued prompt back only when the
editor has no files and no upload under way. Otherwise it swallows the key without setting a refusal. The same silence
covers a press while the newest prompt still reads "sending…". The row above the editor that explains a refused Enter
could explain this too.

A fix is one sentence there, such as "Remove the attached file to take back the queued prompt, or press Ctrl+C to stop
the turn."

Confidence: confirmed from source.

Suggested bucket: `other`. It needs a queued prompt and an attachment together, and there is a way out.

Possible cover: `R-DBDAA` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` gives the reason for holding the
prompt back: it "would otherwise come back beside them as text alone". That accepts the key not acting. It doesn't say
why the user isn't told.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
