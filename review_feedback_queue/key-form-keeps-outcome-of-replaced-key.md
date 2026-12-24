# A Tensorlake key form keeps its old Test or Save result after the key changed in the other form

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Settings has the same Tensorlake key form on two pages. If you test the key on the Tensorlake page and then replace or
clear it on the Credentials page, the Tensorlake page still shows the old result. It can say "The key works" with no key
saved, or show the old key's rejection beside a new key that was never tested.

## Details

Bucket: `other`. A wrong status line that a new Test corrects.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-4/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6Z0H7 (settings/INTERNALS.md) says each editor's 'outcomes stay local to that editor',
which forbids sharing an outcome but does not say it stays after the key it describes is gone. The queued
trailing-settings-secret-error-resurrection.md concerns the same outcome() function but a different trigger, editing the
text back.

Location: `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:371`.

outcome() (crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:371) hides the last outcome only when this form's own
typed text changes. The other form's Save or Clear calls TensorlakeAccount::key_saved, which bumps key_saves and
notifies. This form's observer in new() (line 335) then updates only the placeholder and the lock. The outcome is never
tied to the key it was about, although key_saves() is there to compare against and Sandboxes already uses it for that.

Route: open Tensorlake with a saved key and press Test, then open Credentials, save another key or press Clear, and
return to Tensorlake. The section view is kept across page changes, so the line is still drawn. 'API key saved' goes
stale the same way after a Clear in the other form.

How to verify: a test doing that sequence and asserting tensorlake-key-outcome is not drawn.
a_save_in_either_key_form_shows_in_both_and_each_keeps_its_own_typed_key covers the shared metadata and the drafts, but
never an outcome.

Fix: store the account's key_saves with the outcome and show it only while the count is unchanged.

Confidence: confirmed from source, not run.

Possible cover: R-6Z0H7 says each editor's 'outcomes stay local to that editor'. That forbids sharing an outcome; it
does not say one stays after the key it describes is gone. R-DHQA5 describes Test as reporting on the saved key.
