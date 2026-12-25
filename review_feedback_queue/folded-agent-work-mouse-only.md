# Folded agent work cannot be opened from the keyboard

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent that Farhelm shows directly finishes, and its work is folded into one line such as "Worked for 48s - 1 failed
command". A keyboard user wants to read the error. They can move to the transcript and scroll it, but no key opens that
line, a command's output or "… N more lines". What the agent did and why it failed is not on screen in any other form.

## Details

Suggested bucket: `high`. All of the agent's work starts folded, whatever failed (R-P2FZ3), so these users can never see
it. `other` is arguable, since only keyboard-only use is affected. Confirmed from source.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The only production callers that open and close a fold (`direct_agent/view.rs:7255-7268`) or a long output
(`:7388-7409`) are click handlers on the rows, and the rows are not tab stops.

Possible cover: R-7Q1B1 (`direct_agent/INTERNALS.md`) says that these rows "are click-only, with hover help. Making each
a tab stop could put hundreds of stops between the editor and the rest of the window." That is a reason against one tab
stop for each row. It does not say that keyboard users are meant to have no way at all. If the maintainer meant that,
this item is covered.

Verify by moving focus to the transcript and trying to open a fold without a mouse. Fix: keep the single tab stop and
let keys inside it move between the rows that can open, with Enter or Space to open and close. A smaller fix is one
command that opens and closes the newest work.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
