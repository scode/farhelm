# Pressing a terminal tab's close button twice stacks two identical close questions

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Clicking a shell tab's × asks 'Close Terminal 1?' under the ×. Clicking the same × again, or double-clicking it to begin
with, opens a second copy of the question exactly over the first. Cancel or Escape closes one copy and the same question
is still there; it has to be answered twice.

## Details

Bucket: `other`. A confusing duplicate question. No other tab can be closed this way.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-layers-focus-1/l14`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:720`

Confirmed by reading; not run.

1. An open anchored question closes on a press outside it, except a press on its own anchor: close_on_outside_press
   returns without closing when the anchor's bounds contain the press (crates/gui/farhelm-gui/src/layers.rs:1642). The
   reason given is that the anchor toggles its own popover, so its handler must deal with the open layer.
2. The tab × is the question's anchor (the anchor's tracker fills the slot around the ×), but its click handler is not a
   toggle: it calls ask_to_close unconditionally (terminal/set.rs, on_click at 1968). ask_to_close (set.rs:720) never
   looks at set.asking or at an open layer, takes a fresh mark, and calls prompt::ask_anchored. layers::open has no rule
   against a second layer on one anchor.
3. The question has no veil and is placed below the ×, so the × stays clickable. A double click is two clicks and
   reaches the same state.
4. set.asking is overwritten with the second layer, so once that is answered the strip no longer treats the tab as
   asking, although the first question is still open. The other owners of anchored questions do guard: the session
   header refuses while open_question is some (session_pane/header.rs:735, 811, 861), and a session row's button is
   inert while its question is open (session_list/menu.rs, ask_about_row's Opened::Question). The close chord is refused
   while any layer holds focus. What it does not do: both questions name and act on the same tab id, and a repeated
   close of a tab whose close is in flight is refused by the operation key, so no other tab can be closed this way. When
   the close succeeds the leftover question goes with its anchor. If the close is refused the leftover stays. Test gap:
   terminal/set/tests.rs, a_second_tabs_close_takes_over_the_question_and_enter_closes_that_tab, says a guard inside
   ask_to_close against an open question 'never runs', because the press closes the question first. That holds for
   another tab's ×, the only case it tests, and not for the same ×. How to verify: a test that clicks one ×, clicks it
   again, and expects one question. Fix: in ask_to_close, do nothing while set.asking names this tab and its layer is
   open, or close that layer so the × acts as a toggle.

Reviewer's bucket suggestion: other. A confusing duplicate, with no wrong action. Confidence: confirmed.

Possible cover: none known.
