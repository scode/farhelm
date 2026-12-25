# Coming back to a long session shows less of its conversation than before

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent has worked for hours, editing files and running builds. You scroll up to a decision from the morning, glance
at another session and come back. The conversation now starts later, with the dim line "Earlier transcript not shown",
and the part you were reading is gone. The same happens after the laptop sleeps or the app restarts. Farhelm still has
the text on the host, but scrolling, clicking the line and Reconnect bring nothing back. Prompts from that part also
disappear from the prompt history.

## Details

The host keeps up to 2 MiB or 8,192 entries (`crates/farhelm-supervisor/src/direct_agent/transcript.rs:57-60`), and an
open view holds itself to the same. A new attachment gets one snapshot of at most 1 MiB less 4 KiB, taking the newest
entries that fit (`snapshot`, from `transcript.rs:1052`; the bound is in `crates/farhelm-proto/src/grid.rs:417`). No
message asks for the rest. The app drops a session's view on a switch unless a prompt is on its way
(`crates/gui/farhelm-gui/src/session_pane.rs:675-717`), so every return is a new attachment.

An edit can store up to about 32 KiB, so some 32 such entries fill a snapshot. Since the outcome
`cut-diff-shows-untouched-lines-changed.md` (`TRIAGE_OUTCOMES_ARCHIVE.md`) an edit stores only its changed lines, which
makes this rarer without removing it.

Verify by comparing the limits. Fix: let the app fetch the earlier part in further pieces, from the line that marks the
cut, and say what was left out.

Suggested bucket: `high`. It needs a long or output-heavy session, but then ordinary session switching hides what the
user was reading, with no remedy. Nothing is lost on the host. Confidence: confirmed from source for the bounds and the
reload; how soon a session reaches 1 MiB was not measured.

Possible cover: R-6A50T says the snapshot holds the most recent transcript that fits, and R-PS4ZX calls the oldest
transcript "only display history". Neither accepts that the history shrinks on return.
`earlier-history-gone-without-reason` from the same review is about text the host has dropped too.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
