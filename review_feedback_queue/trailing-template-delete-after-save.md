# Delete can run on an unseen completion of the editor’s own save

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

After Save, pressing Delete before redraw can remove a different template, possibly permanently.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

The same-name repair alone gives an extra Undo option. The cross-editor case below can remove a different template
permanently, which determines the bucket.

### Delete can run on an unseen completion of the editor’s own save

Reviewer `picker/p11`, log line 34, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/templates/editor.rs:1333-1351`

At tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61 an existing ordinary template suffices. Start Save, then move keyboard
focus from Save to the busy Delete while waiting. templates/editor.rs:1287-1289,1333-1353 retains both controls.
components/button.rs:992-998,1124-1135,1465-1468 and focus.rs:1932-1940 keep a tab stop by ID.
templates/editor_tests.rs:1361-1429 pins keyboard movement while busy. templates/editor.rs:878-905,925-930 clears
writing and on rename changes previous to the new name. templates/dialog.rs:520-527 leaves focus where it was on a
direct Save. When the key triggers a dirty redraw before presentation
(vendor/gpui-pre/src/window.rs:6509-6515,3855,3893), the enabled handler uses the current name. dialog.rs:486-504 and
editor.rs:801-821 now admit Delete. Require a shown enabled action with the same name and kind.

Check keyboard activation immediately after same-editor save and rename completion. A first-ever save lacks the old
Delete control and is not this route. templates/dialog.rs:1298-1300 and editor.rs:842-857 track pending state and dirty
the dialog on completion. templates/CONTRACT.md:144-148 R-TZWDV confirms the stored result precedes the reply. On
rename, the earlier footer would delete the old name only and be rejected per dialog.rs:496-501. A keyboard redraw
retargets it to the new name while preserving focus. crates/farhelm-helm/src/store.rs:6480-6499 removes both template
and bindings. templates/dialog.rs:685-695,707-735 restores only the fields, only if the name remains free and while the
notice lasts. This route needs neither an old Cursor template nor an external writer. With a same-editor Cursor repair,
a press as the busy permanent label becomes an enabled ordinary Delete can also produce p8.

**tldr** — Pressing Enter while Delete still looks busy can delete the template you just saved, including a newly
renamed template.

**bucket** — highest

**confidence** — confirmed

**basis** — crates/gui/farhelm-gui/src/prompt/CONTRACT.md:154-169,175-180 R-DT3YT, R-TS3VJ and R-2TZ5M require a shown
action snapshot. CONTRACT/templates.md:395-400 R-NNAQK allows revisions of the named template, not a disabled control
switching to enabled on an unseen frame.

**possible cover** — Pre-existing machinery in p8. Same missing presented-action guard.
CONTRACT/helm-connection.md:310-325,343-348 R-G9KB0, R-5NHH8, R-NX2GG allow some early actions. R-5NHH8 detail only says
‘Accepted: confirmed by the maintainer on 2026-10-10.’ No explicit rationale for retargeting a busy destructive control.
Undo does not restore bindings and expires. No coverage search.

**proposed drop** — false

**caveats** — Source only. The confirmed route requires focus moving to the busy control and an unmodified activation
key before the enabled frame is shown. The new name may be visible in the draft. Highest for possible lasting loss of a
saved template, not a claim that a shown ordinary Delete can remove its Undo. The early-input exception is a possible
overlap for parent adjudication.

### An unseen template footer can delete another template permanently

Reviewer `picker/p8`, log line 41, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/templates/editor.rs:1333-1351`

A saved Cursor template now fails check_template_shape and the footer shows Delete permanently. An external same-name
repair changes the stored kind to Restorable (editor.rs:424-438, crates/farhelm-helm/src/templates.rs:87-109,126-150).
If GPUI draws the dirty frame to dispatch Enter or Space while the Delete button has focus, templates-delete keeps its
identity and installs the new closure with no shown-frame gate. components/mod.rs:456-471 invokes the handler,
dialog.rs:486-504 checks only the name and in-flight write, and editor.rs:814-817 offers Undo based on the newly drawn
kind. Compare prompt.rs:1205-1225,1238-1255. Freeze the name and DeleteKind in ActionFrame and require shown() or reject
the keystroke.

Check keyboard redraw after repairing a marked Cursor template. leave_tests.rs:546-577 hands the kind to delete_editor
directly and 579-610 tests only the old pointer listener. components/button.rs:992-998,1465-1468 and focus.rs:1932-1940
key the tab stop by the stable button ID and route activation keys through the handler.
vendor/gpui-pre/src/window.rs:6509-6515 redraws a dirty frame before resolving the focused node, with presentation still
pending (3855,3893). The press can thus activate the unseen handler. An approved conditional update at
crates/farhelm-helm/src/store.rs:6357-6392 supplies the same-name transition. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: the Cursor-specific label change requires an older persisted Cursor template,
a successful repair and a key before presentation, with focus on the control. No mark is required. External repair can
use an approved Agent template edit (crates/farhelm-helm/src/agent_requests.rs:3487-3539,3563-3575). A local repair with
focus moved while busy is also possible, see p11. The same Permanent-to-Restorable issue extends to other legacy invalid
templates such as the previously permitted commands in templates/leave_tests.rs:530-542. The inverse simulated in
leave_tests.rs:540,546-576 is not a shipped write: crates/farhelm-helm/src/templates.rs:47-56,87-149 runs the same
check_template_shape as editor.rs:424-438 before every GUI and agent write, including Undo (dialog.rs:707-735), and
crates/farhelm-proto/src/launcher.rs:598-603,686-716 rejects retired choices and invalid command text. Rename validates
before writing (editor.rs:728-745,764-781), and a missing row cannot be deleted (editor.rs:804-810). No same-version way
found to save a new Cursor template, or change a shape-valid stored template to shape-invalid under the same name. A
rename retargeting Delete while busy is different from losing promised Undo. Broader shipped inverse found during
synthesis, see p13 for the same defect. Synthesis of p8 inverse at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Edit
existing ordinary A, select existing B and accept Save. templates/dialog.rs:615-620 stores departure with a focus mark.
While that save is pending, Tab to the busy Delete on A (templates/editor.rs:1333-1351,
components/button.rs:992-998,1124-1135, focus.rs:1932-1940, templates/editor_tests.rs:1361-1429). A fresh Tab advances
the mark (focus.rs:303-338). Success still opens B (dialog.rs:520-525,641-660,678-680,804-818), but focus_in_layer
refuses the move to the name field because of the changed mark (focus.rs:621-640,762-765). Both editors have the same
templates-editor and templates-delete element IDs (editor.rs:1052,1112,1346), preserving the focused button. GPUI
redraws on the pending Enter before presentation (vendor/gpui-pre/src/window.rs:6509-6515,3855,3893). The new handler
has B's name, kind and enabled state, so dialog.rs:486-504 and editor.rs:801-821 delete B. B can be an older Cursor
template that fails check_template_shape (crates/farhelm-proto/src/launcher.rs:598-603), switching from the busy plain
Delete on A to permanent deletion on B without showing the label. Ordinary B can be created at this version and is
deleted with temporary field-only Undo (crates/farhelm-helm/src/store.rs:6480-6499). Gate the handler on presentation of
enabled state, editor identity, stored name and kind.

Check deferred Save while focus moves and the subsequent activation reaches an unshown new editor. The dialog renders
the same editor path on successive frames (templates/dialog.rs:1383-1386, editor.rs:1051-1053,1106-1113,1265-1278).
vendor/gpui-pre/src/window.rs:4798-4815 reuses state by global element ID. components/button.rs:1446-1468 tracks the
busy control because enabled remains true, components/mod.rs:456-471 activates on a fresh Enter or Space.
editor.rs:842-857 notifies on completion. dialog.rs:403-411 finds the new editor idle. templates/leave_tests.rs:327-355
covers a successful leave without intervening focus movement. Its :579-610 pointer case uses an old name and cannot
exercise a freshly redrawn handler.

**tldr** — While saving one template before switching to another, pressing Enter on the still-busy Delete control can
delete the next template before it appears. An older Cursor template can be deleted permanently.

**bucket** — highest

**confidence** — confirmed

**possible cover** — p11 and p13 are supporting routes under p8, not separate reports. Pre-existing keyboard handling in
a touched footer. R-NNAQK explicitly covers kind across changes. The by-name exception cannot cover another editor.

**proposed drop** — false

**basis** — CONTRACT/templates.md:395-400 R-NNAQK ‘A click on “Delete permanently” never offers undo’.
crates/gui/farhelm-gui/src/templates/CONTRACT.md:152-160 R-95N90 says ‘a press can never carry out a kind whose label
the user did not see.’ prompt/CONTRACT.md:154-171 R-DT3YT and R-TS3VJ. CONTRACT/templates.md:395-400 R-NNAQK ‘a press
never carries out a kind whose label the user did not see’ and the by-name exception only covers revisions of the named
template. crates/gui/farhelm-gui/src/templates/CONTRACT.md:152-160 R-95N90. prompt/CONTRACT.md:154-169 R-DT3YT and
R-TS3VJ. CONTRACT/helm-connection.md:87-90 R-YT23K preserves explicit guards against early input.
CONTRACT/keyboard-focus.md:179-200 R-8E0C9 ‘Moving on means any key press or any click inside Farhelm’ and R-6V6DF
protect a fresh key after a dismissal. The solution should leave focus policy intact and guard the action.

**caveats** — Source only. Same-name repair alone only adds unexpected Undo and requires a stored invalid template.
Different-editor departure after Save can lose a template, with temporary Undo if valid and no Undo if invalid. A valid
target can be created at this version. Permanent Cursor variant needs an older saved Cursor template. Neither route
requires reproducing a malformed write.

### A pending Save before leaving can redirect Delete to a different template

Reviewer `picker/p13`, log line 40, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/gui/farhelm-gui/src/templates/dialog.rs:522-525,615-620,804-818`

Synthesis of p8 inverse at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. Edit existing ordinary A, select existing B and
accept Save. templates/dialog.rs:615-620 stores departure with a focus mark. While that save is pending, Tab to the busy
Delete on A (templates/editor.rs:1333-1351, components/button.rs:992-998,1124-1135, focus.rs:1932-1940,
templates/editor_tests.rs:1361-1429). A fresh Tab advances the mark (focus.rs:303-338). Success still opens B
(dialog.rs:520-525,641-660,678-680,804-818), but focus_in_layer refuses the move to the name field because of the
changed mark (focus.rs:621-640,762-765). Both editors have the same templates-editor and templates-delete element IDs
(editor.rs:1052,1112,1346), preserving the focused button. GPUI redraws on the pending Enter before presentation
(vendor/gpui-pre/src/window.rs:6509-6515,3855,3893). The new handler has B's name, kind and enabled state, so
dialog.rs:486-504 and editor.rs:801-821 delete B. B can be an older Cursor template that fails check_template_shape
(crates/farhelm-proto/src/launcher.rs:598-603), switching from the busy plain Delete on A to permanent deletion on B
without showing the label. Ordinary B can be created at this version and is deleted with temporary field-only Undo
(crates/farhelm-helm/src/store.rs:6480-6499). Gate the handler on presentation of enabled state, editor identity, stored
name and kind.

Check deferred Save while focus moves and the subsequent activation reaches an unshown new editor. The dialog renders
the same editor path on successive frames (templates/dialog.rs:1383-1386, editor.rs:1051-1053,1106-1113,1265-1278).
vendor/gpui-pre/src/window.rs:4798-4815 reuses state by global element ID. components/button.rs:1446-1468 tracks the
busy control because enabled remains true, components/mod.rs:456-471 activates on a fresh Enter or Space.
editor.rs:842-857 notifies on completion. dialog.rs:403-411 finds the new editor idle. templates/leave_tests.rs:327-355
covers a successful leave without intervening focus movement. Its :579-610 pointer case uses an old name and cannot
exercise a freshly redrawn handler.

**tldr** — While saving one template before switching to another, pressing Enter on the still-busy Delete control can
delete the next template before it appears. An older Cursor template can be deleted permanently.

**bucket** — highest

**confidence** — confirmed

**basis** — CONTRACT/templates.md:395-400 R-NNAQK ‘a press never carries out a kind whose label the user did not see’
and the by-name exception only covers revisions of the named template.
crates/gui/farhelm-gui/src/templates/CONTRACT.md:152-160 R-95N90. prompt/CONTRACT.md:154-169 R-DT3YT and R-TS3VJ.
CONTRACT/helm-connection.md:87-90 R-YT23K preserves explicit guards against early input.
CONTRACT/keyboard-focus.md:179-200 R-8E0C9 ‘Moving on means any key press or any click inside Farhelm’ and R-6V6DF
protect a fresh key after a dismissal. The solution should leave focus policy intact and guard the action.

**possible cover** — Same root cause as p8/p11 with a stronger consequence. Report once. Existing footer machinery in
the touched path. No coverage search.

**proposed drop** — false

**caveats** — Source only. Requires moving focus while the leave save is pending then activating after its completion
before presentation. This inverse changes editors. It is not an invalid same-name write. Permanent variant needs a
pre-existing invalid template, not necessarily Cursor. Ordinary wrong-target deletion requires no legacy state.
