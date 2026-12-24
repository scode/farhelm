# A template rename that stops partway leaves two copies, and Save refuses to finish it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Renaming a template takes several steps. If a later one fails, both the old and the new template exist, the dialog still
shows unsaved changes, and pressing Save again says the new name is already taken, by the copy the rename itself made.
One way to get there is renaming to a name that still holds an old number key.

## Details

Bucket: `other`. Nothing is lost by the failure itself, and the user can finish by hand, but deleting the new copy to
try again also removes a mark or key already moved to it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-templates-5/l3`, `gui-goldens-4/f4`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: `R-Y3VFW` accepts that "a failure in between leaves both" and that saving onto another
template's name is refused. It does not say an interrupted rename cannot be resumed, and does not cover this cause.
`R-1PGRT` lets a bound name have no template, so the leftover key is a legal state the rename must handle.

Location: `crates/gui/farhelm-gui/src/templates/shortcuts.rs:146`

keys_renamed (shortcuts.rs:146-157) gives the new name every key the old name held and keeps any key the new name
already holds, so the map names one template twice. crates/farhelm-helm/src/preferences.rs:177-199 refuses such a map.
editor.rs rename_from (about 988-1035) runs Put, Mark, Keys, Delete, so by then the new name is stored; settled() stops
at the refused step without finish_save, the editor's previous name stays the old one, and a retry meets taken_refusal
for the name it just wrote. Bindings::keys_with (shortcuts.rs:107) avoids the same duplicate by dropping the name's
other key first.

Fix: drop keys the new name already holds in keys_renamed before moving the old one's (R-W02KS). shortcuts_tests.rs
a_rename_moves_only_the_old_names_key covers only a new name without a key.

Route, checked in source. Both delete paths free the keys in the deletion's transaction (store.rs:6411-6430, 6959-7010),
and the agent's keyed template write is conditional on the bindings (store.rs:6910-6957), so neither leaves one. The
number-key menu closes itself once its row is no longer drawn (layers.rs drawn(), 'closes it when no longer drawn'), so
a menu cannot stay open over a deleted template. What remains: (1) dialog.rs choose_key (1086-1095) builds the whole map
from the store and writes it with no check that the named template, or any other holder in the map, still exists, so a
key choice sent before the push of an agent's, the command line's or another window's deletion arrives puts the freed
key back (concurrent whole-map writes are accepted by R-87X6Q / R-TSDZ2); (2) an imported configuration that carries
such a map, since config_bundle.rs:2648-2653 checks only shape and the export carries the map as stored. After (1) the
leftover persists until its key is reassigned, so the rename can come much later.

Confidence: confirmed from source, not run.

Possible cover: R-Y3VFW accepts that a failure in between leaves both templates, but not this cause. R-1PGRT allows a
bound name without a template, which makes the leftover a legal state the rename must handle.

### The general case: no interrupted rename can be resumed

Location: `crates/gui/farhelm-gui/src/templates/editor.rs:954`

A rename PUTs the new name, moves the mark, moves the key, then deletes the old name (editor.rs:197-228 steps, 980-1036
rename_from). finish_save, which sets previous and the baselines, runs only after the last step (editor.rs:944,
968-972). On a refusal at Mark, Keys or Delete, settled() sets only the status (editor.rs:953-956), and the
unreadable-bindings and not-started exits do the same (993-998, 1031-1035). previous stays the old name and the draft
stays dirty, so Save stays enabled. The helm has already pushed the new template. The next save() calls refusal()
(editor.rs:771-790), which calls name_refusal(previous=old, name=new, names) (fields.rs:568-583); previous differs from
name, and taken_refusal (fields.rs:592-606) finds new in the list: 'A template named "\<new>" already exists. Edit that
one or choose another name.' Closing or opening another row asks 'Save these changes before leaving?', whose Save hits
the same refusal and drops the departure (dialog.rs, ask_leave and save_editor). Choosing another name makes a third
copy. After a failed key move the mark is already on the new template, so deleting that copy to retry clears the mark
(R-ERVXQ: 'deleting clears the mark'). When the last step is refused, the status shows only the helm's words
(editor.rs:219), so nothing says the new name was saved. A PUT that was stored but whose reply was lost reaches the same
state.

How to verify: editor_tests.rs a_refused_mark_move_stops_the_rename_and_keeps_the_old_template, a_refused_key_move_...
and a_refused_delete_of_the_old_name_... reach the state and stop there; none presses Save again. Read from source; not
executed.

Fix: remember in the editor that this rename already stored the new name, and let the next Save under that name continue
from the PUT (which may rewrite its own copy) through the remaining steps. Any other taken name stays refused.

Confidence: confirmed (source).

Possible cover: R-Y3VFW (templates/CONTRACT.md) accepts that a failure in between 'leaves both' and that saving onto
another template's name is refused. It does not say the interrupted rename cannot be resumed.
