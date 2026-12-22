# A long recipe label pushes the sandbox size out of the New sandbox form

Reviewed commit: b0f6112436cd59e7108ffe899fa2f1cc6779ddaf

## TLDR

After choosing a recipe that has a descriptive label, the New sandbox form can stop showing how many CPUs and how much
memory the billed sandbox will have. The size is cut off the end of the Recipe box, and hovering the box shows only a
general sentence. With "Create Tensorlake sandboxes without asking" on, the user can launch without having seen the
size.

## Details

Bucket: `other`. Display only, and the question before creation still shows the size unless it is skipped.

From the trailing review of `ee83080ac531a020e31579c8274936a4ec8ba21a..b0f6112436cd59e7108ffe899fa2f1cc6779ddaf` (run
`e8b5f226-58d4-447b-8d4a-899122f1c799`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only.

### The closed Recipe control cuts the size, and its help does not repeat it

Reviewer record `recipe-labels/l1` (finding, log line 3, revised at line 8); location:
`crates/gui/farhelm-gui/src/launcher/destination_rows.rs:190`.

- Introduced by: `4373fd904fe411355993e8e98e3791ee708496ee` (#5917)
- Confidence: likely. The widths of the boxes are exact from source, but the widths of the characters are assumed and
  nothing was rendered.
- Proposed drop: none
- Possible cover: none known. The doc comment on `recipe_words` (`environment_ui.rs`, above line 1728) accepts that a
  choice too long for its control loses its size first, "which is why the choice's help repeats all of it". Only the
  options in the open list have that help.

`destination_rows.rs:190-192` builds "name (label) · size". The closed control (`components/select.rs`) draws it with
`truncate()`, which cuts from the end, and keeps the general `RECIPE_HELP`. In the normal two-column layout the control
has about 410 px for this text, about 63 Latin characters at an assumed 6.5 px each. The size takes about 23, so a
10-character name with a label of about 28 characters already starts to lose it. Labels may have 64 characters. Before
labels, the name (at most 32 characters) and the size fit.

R-X40DV says "Recipe shows CPUs and memory for each base Tensorlake can run". R-3PHWN's detail promises that a label
cannot hide "the size beside it", but it is about text direction, not length. The full text is in the control's
accessible value and in the open list's help.

#5921's new reason for a disk that is too small is drawn in the same control and can be cut the same way. That one is
also given in full in the option's help, in Launch's help and in the footer after a refused press, so it is only a point
to include in the fix.

`labeled_recipes_are_chosen_by_name` (`launcher/sandbox_view_tests.rs`) uses a 9-character label and checks the closed
control only by its accessible value, which is never cut.

How to verify: draw the launcher with a 40-character label and look for the size in the closed control.

Fix: let only the label shrink while the name and the size keep their width, or give the closed control the chosen
option's help.
