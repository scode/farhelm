# A token added in Settings, Credentials is not offered by a recipe editor left open

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While writing a recipe you find a token missing, and the form tells you to add it in Settings, Credentials. You add it
and return to the recipe, whose draft is still open, but the new token is not in the list and nothing offers to reload
it. You have to save the recipe without the token, or discard the draft, and open it again.

## Details

Bucket: `other`. An awkward dead end with a workaround; a save naming a missing token is refused by the helm and nothing
is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-settings-env-3/f2`, `gui-settings-env-1/f8`, `gui-settings-env-2/l7`. Source
and contract analysis only, unless the text says otherwise.

Coverage check when recorded: Possible cover: docs/gpui/parity/settings-and-hosts.md, 'Deviations', records the choice:
'the migration's orchestrator kept that rule here on 2026-11-15 rather than re-reading when Recipes shows again'. That
is not a spec rule, BUGS, Planned or a triage outcome, and no rule repeats it (R-C5M7F and R-CNNSD are silent), so
triage should decide.

Location: `crates/gui/farhelm-gui/src/settings/recipes/editor.rs:381`.

Editor::new reads the catalog once (crates/gui/farhelm-gui/src/settings/recipes/editor.rs:381), and read_credentials'
only other caller is the Retry button (crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:311-320).
Catalog::state draws Retry only while the last read failed (crates/gui/farhelm-gui/src/settings/named_credentials.rs),
so a loaded catalog has no refresh. Switching Settings sections keeps the editor open by design
(crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs::switching_sections_hides_the_answers_and_keeps_the_open_editor).
A credential deleted meanwhile stays offered, and the helm refuses that save (R-NHFCJ), so that direction is safe.

`SettingsDialog::show` (crates/gui/farhelm-gui/src/settings.rs, the Section::Recipes branch, about 1158-1167) builds
Recipes once and reads nothing when it is shown again, unlike Section::Credentials, which reads the catalog each time
(1129-1132). The editor's help is at crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:431 and :448;
R-CNNSD requires it to point to Settings, Credentials. The module docs state the behavior as 'One catalog read per
opening'. No test covers the round trip.

Fix: read the catalog again when Recipes is shown with an editor open, or after a credential save. `Catalog::read`
(crates/gui/farhelm-gui/src/settings/named_credentials.rs:134) already replaces only what is offered and keeps the
chosen name.

Confidence: confirmed from source; not executed.

Possible cover: docs/gpui/parity/settings-and-hosts.md:1728-1734, 'Deviations', describes this exact case: 'this app's
rule for what is not pushed; the migration's orchestrator kept that rule here on 2026-11-15 rather than re-reading when
Recipes shows again', and 'a credential added there while the editor stays open is not offered until the editor's next
opening, which means Back and Edit again'. No module or product rule repeats that acceptance. One of the three reviewers
who found this proposed dropping it on that basis.
