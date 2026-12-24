# Restart with does not mark an edited wrapper prefix or edited custom permission flags as changed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Restart with puts a 'Changed' line under each setting that differs from the session's current one. Two settings that
decide what runs never get that line: the wrapper prefix, and the text of the custom permission flags. Editing either
enables Restart and is applied, with nothing marked.

## Details

Bucket: `other`. The restart does what the form shows and the values themselves are visible. Only the review aid is
incomplete.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-form-2/f2`, `gui-launcher-form-4/f9`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-RXD4A is the rule contradicted; it names no exception.

Location: `crates/gui/farhelm-gui/src/launcher/view/changed.rs:25`,
`crates/gui/farhelm-gui/src/launcher/view/changed.rs:24`

Enum Changed (changed.rs:25-32) has only Model, Effort, Permissions, Command, Yolo and Resume. The Permissions arm
(changed.rs:83-87) compares only the permission mode, so going from Custom with one set of flags to Custom with another
shows nothing. The editors for these two values draw no marker: more_options (more_options.rs, the launcher-wrapper-row
block) and flags_editor (choices.rs, launcher-flags-row). A search for changed_marker( finds only view.rs:2390, 2433 and
2622, choices.rs:245, 250 and 296, and model_field.rs:365. Both values are part of the stored selection (draft.rs
restore_selection reads permission_flags and wrapper_prefix). R-RXD4A (CONTRACT/sessions-lifecycle.md) says the Restart
with launcher 'marks edited fields', without exceptions. When More options is folded, its summary shows the wrapper's
current value but not that it changed.

How to verify: list the changed_marker callers. The rule's only named test, restart_with_marks_an_edited_command, covers
the command line alone.

Fix: add Wrapper and Flags variants that compare with the baseline selection's words, drawn under their editors, and
show a changed wrapper in the folded summary too.

Confidence: likely. The unverified premise is that 'edited fields' is meant to include these two; the module doc's own
wording is 'each setting the user has edited away from the session's stored launch'.

Possible cover: R-RXD4A is the rule contradicted; no accepting text found in it.

restart_edit compares the whole LaunchSelection, which includes permission_flags and wrapper_prefix (request.rs:515-540,
667-676), so either edit alone lifts 'Change a setting before restarting'. Custom flags can widen what the agent may do,
so that unmarked edit matters most. restart_with_tests.rs covers the markers for model, effort, permission mode and the
three command fields; none edits the flags or the wrapper and looks for a marker. The six markers were carried over from
the old launcher, so the gap may be inherited.
