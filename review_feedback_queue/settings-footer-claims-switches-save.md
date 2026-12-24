# Settings' footer says "Switches save right away" on a page where most switches wait for Save

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Open Settings, Notifications, and the footer reads "Switches save right away. Form changes wait for Save." The sound and
announcement switches do save at once, but Enable ntfy alerts, the two alert switches, asking agents when blocked, and
Quiet hours look the same and wait for Save.

## Details

Bucket: `other`. A wrong sentence that the unsaved-changes footer corrects right after the press.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-core-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/settings.rs:220`.

FOOTER_NOTE (crates/gui/farhelm-gui/src/settings.rs:220) is drawn on every page whose footer has no unsaved form and no
custom agent editor (settings.rs:2164-2174), Notifications included. The ntfy form draws its switches with the same
Checkbox .switch() and Role::Switch as the save-at-once ones (crates/gui/farhelm-gui/src/settings/ntfy.rs:1255-1270);
on_toggle only edits the form. CONTRACT/settings-and-preferences.md R-2743Q limits the promise to 'Switches outside
forms', and R-8BSR6 and R-FN3SH make these switches one explicitly saved form. The custom agent pages already leave the
note out for this reason (settings.rs:2169-2170: 'A custom registration stores its capability checkboxes together with
the other draft fields'). The false line is up only until the first form edit: after a toggle the footer names the
unsaved form and offers Save and Discard, the control and section get a changed mark, and Close asks. So the choice is
not lost silently.

Verify by reading the two places.

Fix: use R-2743Q's words, for example 'Switches outside a form save right away', or a note of its own for Notifications.

Confidence: confirmed from source, not seen on screen.

Possible cover: none found; no rule was found that quotes the note.
