# A save refused while closing Settings switches pages under a user who has moved on

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

Close Settings with unsaved changes and choose Save. Settings stays open while the changes are saved one by one. If the
user opens another page or starts typing in that time and a save is refused, Settings jumps to the refused page, clears
the search and takes the keyboard away from the field in use. What was typed is kept.

## Details

Bucket: `other`. It interrupts the user, but no input is lost, and it needs a refusal within a normally very short wait.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `refused-page-save-steals-page-and-focus.md` is the same problem for a page's own Save. Its fix in the plan
  `settings-pages-keep-edits` says that saves started from the close question behave as today.
- The plan `replaced-key-keeps-sandboxes` edits R-MBG7X, for the Tensorlake key question. The proposed text doesn't
  address a user who moved on.
- No TODO.md or BUGS.md entry covers it. For the rules, see "Possible cover".

Location: `crates/gui/farhelm-gui/src/settings/editing.rs:909` (`edit_finished`) and `:1021` (`reveal_save_failure`)

`edit_finished` shows the refused form's page after every refused save, without asking whether the user has moved on.
For a close it also scrolls to the refusal. The information needed is there: the save loop keeps the press that started
the close (`SaveLoop::close`). A close that waits for work already out does check, in `close_settled` (`:1382`), and
then does nothing.

`advance_loop` (`:851`) has the same gap in two places: when a draft was changed after the user chose Save, and when a
Test or Clear holds the next form. In the first, the user's own typing in a listed form is what leads to the switch.

What the rules say: they conflict. R-MBG7X says that the first failure keeps Settings open and shows the affected page
with its error, and R-4ZHP5 returns to the failed form. R-V4P1S and R-8E0C9 say that a result arriving after the user
moved on must not move focus. R-NR1D5 has any input cancel a close that waits for outstanding work, but doesn't speak of
the saves the close itself sends.

Verify: start from `close_save_stops_at_the_first_failure_and_shows_that_page` (`settings/tests.rs:5153`). After
choosing Save, open another page and focus a field before refusing the save. The page and focus should stay.

Fix: this needs a decision first, and probably a change to the rules and the code. One option is to stay where the user
is once they have moved on, keep the error on its page and mark that page in the list. The other is to keep today's
behavior and state the exception in R-V4P1S.

Confidence: confirmed from source that nothing checks for a user who moved on. Not confirmed: how long the wait is in
practice; it is one or more round trips to the helm, and longer for a credential that is delivered to hosts. Not
executed.

Possible cover: R-MBG7X and R-4ZHP5, read alone, ask for today's behavior. Neither mentions a user who has moved on.
