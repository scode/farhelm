# Enter can confirm Delete permanently in Trash while the button is scrolled out of view

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In Checkout Trash, Delete all asks its question in a small scrolling area, with the keyboard already on 'Delete
permanently'. If the text is longer than the area, pressing Home to read it from the top scrolls the buttons out of
sight, but Enter still deletes everything for good. Farhelm already stops exactly this for the question about creating a
billed sandbox, and for no other question of this kind.

## Details

Bucket: `highest`. It permanently deletes folders whose uncommitted work is lost, with the button out of view and focus
put there by Farhelm. The user asked for Delete all just before, so high is arguable. That the Trash text outgrows its
area by the height of the answers was estimated, not rendered.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-prompt-operations-1/f7`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: The queue file trailing-scrollable-question-drawn-bounds-clipping.md is about gaps in the
guard that the sandbox creation question has. This is about the questions that have no such guard. R-SD38R and R-YNKQ8
want the region scrollable and focus on the confirming answer, but neither accepts an answer given out of view.

Location: `crates/gui/farhelm-gui/src/trash/dialog.rs:733`

Read from source, not executed. The prompt draws an inline question and leaves its scrolling to the owner.
Prompt::answer (prompt.rs:839-861) checks that a frame with the words was shown, not that the pressed answer is in view,
and the buttons' Enter handler does not check either (components/mod.rs, activate_on_enter_or_space).

- Trash: the global question goes in the dialog's notices region with notices_stop (trash/dialog.rs:733-738), which is
  capped at 24% of the window's height (components/dialog.rs:71, 644) and scrolls on Home, End, Page Up and Page Down
  from a focused answer. Focus starts on Delete permanently (trash/dialog.rs:967-998, with no starts_on_cancel). The
  text has the count and warning, naming every host on one wrapping line, and two longer lines more when a host listed
  entries it could not check (trash/listing.rs:231-283). By estimate those lines make it outgrow the region by more than
  the answers at the default 1100 by 760 window; without them it takes a small window or many hosts. Home then hides the
  answers completely while focus stays.
- The launcher's YOLO and hook setup questions sit in the same kind of region without the guard
  (launcher/view.rs:3202-3216 wraps only the sandbox question). They start on Cancel and scroll by the wheel only, so
  the user must first Tab to the risky answer. At the smallest window (720 by 560) the YOLO question outgrows the
  region.
- Settings' 'Delete container?' (settings/containers.rs:557-564) and leftover sandbox question are drawn in the page's
  scrolling body; also start on Cancel. Why wrong: R-G9KB0 (CONTRACT/helm-connection.md:81) says an action is ignored
  when 'its target is no longer in view'. Its listed exceptions, arrow-key highlights and controls the helm will refuse,
  do not cover these. The code reads the rule the same way for the sandbox question: scrollable_question
  (launcher/view/sandbox_question.rs:198-214) makes the first Enter or Space on a fully hidden answer only reveal it,
  citing R-G9KB0, and two tests pin that. Tests: page_keys_scroll_the_global_questions_region_from_its_focused_answer
  (trash/dialog/tests.rs:1755) checks that Home scrolls and that focus stays on the delete answer, and never presses
  Enter there. How to verify: extend that test with a host that lists unchecked entries, so that the answer is hidden,
  press Home, check that the answer's visible bounds are empty, press Enter, and check that no delete is sent. Fix: move
  the sandbox question's guard into the prompt's inline drawing, so every inline question has it.

Reviewer's bucket suggestion: highest, for Trash: it permanently deletes folders whose uncommitted work is lost, with
the button out of view and focus put there by Farhelm. The user did ask for Delete all just before, so high is arguable.
The other questions alone would be high or lower. Confidence: likely. Unverified premise: that the Trash text really
outgrows its region by the answers' height was estimated, not rendered; the existing test only pins that it outgrows it.
Possible cover: R-SD38R wants the region keyboard-scrollable and focused on open, and R-YNKQ8 has focus start on the
confirming answer; neither accepts an answer given out of view. R-P2EH0 is about highlighted list items.
