# The command, path or change in a permission request can't be copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to run a long command that the user doesn't know. They want to paste it into a search, a shell tab or a
message to a colleague before deciding. Dragging over the request selects nothing and there is no copy button. They
retype it by hand, or allow it unchecked.

## Details

`ask_bar` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:8436-8468`) draws the request's title and details with
`self.line` in a scroller of its own, without selection. Selecting works only on transcript rows, and `copy_selection`
(6118) reads only those. A waiting request adds no transcript row until it is settled
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1197-1210`).

There is no dependable way around it. A row for the tool call exists only if the agent reported the call before asking,
or if the request itself brings content or paths (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4190-4200`). A
request that has only a command as its title has none. Where there is a row, it is inside a folded work group.

A fix could add a copy button, as Farhelm's own approval cards have (`copy_button` in `approvals/card.rs`), or let the
request's lines be selected as transcript rows are. Copy the request's exact text, not its escaped form, or say which it
is.

Confidence: confirmed from source. Suggested bucket: `other`, though for a long command it pushes the user towards
approving without checking. `form-text-cannot-be-copied.md` reports the same lack for question forms.

Possible cover: R-N40W8 covers exact display and says nothing about copying. R-NZ6AQ lists what can be copied and leaves
this out without a reason.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
