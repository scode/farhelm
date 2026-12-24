# Pressing Discard on a Settings page brings back an old "saved" message

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Save the ntfy alert settings, change something else, then press Discard. The change is thrown away, but "ntfy alert
settings saved" appears right after the press, as if the discarded change had been saved. The same happens with the file
types, checkout folder and post-clone command forms.

## Details

Bucket: `other`. Misleading status text; the stored settings are right and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-core-5/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Not covered. The forms' own docs say the line lasts until the next edit.

Location: `crates/gui/farhelm-gui/src/settings/ntfy.rs:867`.

Each form keeps a `saved` flag and draws the line while `saved && !saving && !draft.is_touched()`. Typing hides the line
only because it marks the draft touched. Discard makes the draft untouched again and leaves `saved` true, so the hidden
line is drawn again.

- ntfy: crates/gui/farhelm-gui/src/settings/ntfy.rs:867 (NtfyAlerts::discard) replaces the draft with Draft::load, which
  is untouched (crates/gui/farhelm-gui/src/drafts.rs:84-91), and does not clear self.saved. The flag is set at
  ntfy.rs:904 and cleared only when a save starts (919) or a test starts (961). The line's condition is ntfy.rs:1390.
- file types: crates/gui/farhelm-gui/src/settings/file_types.rs:205-209 (FileTypes::discard) calls DraftInput::discard
  (touched = false) and clears only `invalid`; the flag is set at 236 and cleared at 216, in save; the line's condition
  is crates/gui/farhelm-gui/src/settings/file_types.rs:339.
- both checkout fields: crates/gui/farhelm-gui/src/settings/checkout_field.rs:432-435 calls input.discard only; the flag
  is set at 536 and cleared at 525; the line's condition is crates/gui/farhelm-gui/src/settings/checkout_field.rs:687.

Forms without the defect: the Tensorlake key form sets outcome = None in discard
(crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:457-461), and the voice preamble draws no saved line. The recipe,
credential and custom agent editors do not use the footer Discard
(crates/gui/farhelm-gui/src/settings/editing.rs:480-490).

Route: edit a field, footer Save, wait for the answer, edit again, footer Discard.
crates/gui/farhelm-gui/src/settings/editing.rs:712-734 (discard_page) calls each form's discard.

Why it is wrong: the forms' own contract is that the line lasts until the next edit (ntfy.rs module docs: 'A done save
shows "ntfy alert settings saved" until the next edit'; file_types.rs:116: 'Whether the last save was done and nothing
has been typed since'). settings/tests.rs:4505-4510 pins that an edit hides the line; no test presses Discard after a
save (discarding_an_ntfy_clear_unlocks_the_token_field, tests.rs:5076, discards without an earlier save).

Verify: in that test, make a done save first, then edit, Discard, and assert that ntfy-saved is not drawn.

Fix: set saved = false in each discard, or when an edit is taken.

Confidence: confirmed by reading the source, not run.
