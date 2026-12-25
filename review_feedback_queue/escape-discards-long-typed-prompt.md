# One Escape or Cancel throws away a long typed first message without asking

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The first message to an agent is the longest text many users write in Farhelm. A single Escape while typing in that box
closes the New session dialog and discards everything, without a question. Cancel does the same. Opening New again shows
an empty form. A user who presses Escape to leave a field, or once more after closing a list, loses several paragraphs.

## Details

The dialog's `on_dismiss` (`crates/gui/farhelm-gui/src/launcher/view.rs:236-257`) keeps the launcher open only while a
write is in flight, while the search results are open or while the Save as template panel is open. Otherwise it returns
`Close`. `cancel` (`view.rs:1808`, documented as "close the launcher, discarding its draft") behaves the same way.
Neither checks whether anything was typed. A draft is restored only after a refused launch or a follow-up question
(R-1ZYR9). A text field passes Escape on (`crates/gui/farhelm-gui/src/components/text_input.rs:84-88`), and the launcher
registers no handler for it.

The Templates editor asks Keep editing, Discard or Save before discarding edits (R-W310D), usually for less text. To
verify, type in Initial prompt and press Escape once. This was read from source and not run.

A fix asks before discarding when the user typed a prompt or a command in this opening, or keeps the last discarded
draft and offers it on the next New.

It is not `highest` because the lost text is unsent form input, which the bucket rules keep out of that bucket when it
can be recreated in a moment. A long message takes longer than a moment, so triage may see it differently.

Possible cover: `held-escape-on-launcher-list-discards-draft.md` loses the same draft through a held key that repeats.
Its fix ignores repeats and leaves a deliberate or habitual single press as it is. No rule found accepts the loss.

Confidence: confirmed from source, not run. Suggested bucket: `high`. This came from the whole-product user-experience
review at the reviewed commit. The problem is still in the source on main as of 2026-12-24.
