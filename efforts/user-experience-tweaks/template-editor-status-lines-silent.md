# Two status lines in the template editor don't reach screen readers

Reviewed commit: 938d65a9637a02e21af0f13df8500d18aa3c87ba

## TLDR

While a template is being edited, the editor shows "Unsaved changes", and a line that says whether the template can be
used for quick launch and why not. A screen reader finds neither line. Someone who uses one can miss that the edit isn't
saved yet, or why quick launch isn't available.

## Details

Bucket: `other`. Two short status lines are missing for screen reader users, and nothing is lost. Both facts can be
partly worked out from other controls (below).

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered. The plans `screen-readers-hear-changes` and `screen-readers-reach-controls`
and their findings name neither line. `template-hint-and-loading-lines-silent.md` was the same defect in other places,
now fixed: the hint above the Templates dialog and three loading lines. The plan `template-editor-refuses-bad-values`
fixes only those four and says that it doesn't add names to other status lines. `templates-apply-what-they-show` and
`trailing-template-shortcut-help-drops-uniqueness.md` change the words of the quick-launch line, not whether it is
exposed. These lines are not among R-R42A3's named gaps, and no TODO.md or BUGS.md entry covers them.

Locations, both in `crates/gui/farhelm-gui/src/templates/editor.rs`:

- `Editor::heading`, lines 1194-1201: "Unsaved changes", drawn while the draft differs from the saved template.
- `Editor::quick_state`, lines 1226-1231: the quick-launch line, with five possible texts. Among them are "Marked for
  quick launch, but it needs fixing before you can use it." and "Can't be used for quick launch yet. …".

Each is a `div` with a `debug_selector` and its words as a plain text child, without an id, role or accessible name. A
`div` without a role is not reported (`vendor/gpui/src/elements/div.rs:2019`), and text gets a role only when it has an
id (`vendor/gpui/src/elements/text.rs:183`). The doc comment of `hint` in the same editor
(`templates/editor/rows.rs:853`) gives this reason for naming its own line.

What the rules say: R-R6TZG (`CONTRACT/keyboard-focus.md`): "All consent, warning and status text shown in the desktop
app is exposed to assistive technology".

What a screen reader does get: Save is named "Save, no unsaved changes" when there is nothing to save and "Save"
otherwise (`editor.rs:1344`). The hover help of the ⚡ in the template list (`bolt_help`, `templates/shortcuts.rs:196`)
says why a template can't be marked. I did not check whether that help is exposed, and it describes the list's template,
not the draft.

Verify: an editor test that changes a draft and looks up both lines in the accessibility tree by id.

Fix: draw both with `rows::hint`'s method, an id, `Role::Label` and the words as the name, and keep their present look.
Whether "Unsaved changes" should also be announced when it appears is a separate choice. R-R6TZG asks only that it can
be read.

Confidence: confirmed from source; no screen reader was run.

Possible cover: none found.
