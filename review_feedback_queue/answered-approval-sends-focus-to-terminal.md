# After answering one of several requests, the keyboard is back in the terminal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Two agents ask for approval. A keyboard user tabs to Allow on the first card and presses Enter. The card goes, the
second request opens in the same place, and it looks as if the next Enter would answer it. But the keyboard is now in
the session's terminal. That Enter can submit a half-typed prompt or accept what the agent there has highlighted. To
answer the second request the user has to find the way back to the cards, and from a terminal no key leads there.

## Details

Suggested bucket: `other`, though `high` would be more consistent: triage gave `high` to
`choosing-waiting-request-sends-focus-to-terminal.md`, where the same stray key can reach a running agent. It needs
keyboard use of the cards and more than one request. Triage could rate it higher for the stray Enter. Confirmed from
source.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

The ids of the answer buttons contain the request's id (`approvals/card.rs`, `answer_button`), so the focused button
disappears with its request. Focus then goes to the closest control of an open dialog or, without one, to the selected
session's terminal (`focus.rs:2208`). The cards are not a layer and are passed over (`focus.rs:115-119`). Repeats of a
held Enter are stopped, but a fresh press is ordinary input (R-6V6DF).

Possible cover: R-S0XCJ (`CONTRACT/keyboard-focus.md`) accepts that "because focus returns home on its own, a key the
user presses then can occasionally land in a terminal unexpectedly". That speaks to the stray key. It does not speak to
losing the place among the waiting requests after every answer. `choosing-waiting-request-sends-focus-to-terminal.md` in
this queue is about opening another request, and the plan for it (`plans/queue/approval-cards-tell-everything.md`) does
not move focus after an answer.

Verify with a test that answers the first of two requests by keyboard and checks where focus is. Fix: when focus was on
the answered card and another request opens in its place, move focus to that card, but not onto one of its answers, so
that a repeated Enter allows nothing. The planned change already gives the opened card such a target (its Copy ID
button).

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
