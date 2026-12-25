# A new template tells the user to click a bolt that does not exist yet

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses "+ New template" and picks an agent. The line under the name changes to "Not marked for quick launch.
Click ⚡ in the list to mark it." The list has no row for the new template, so there is no bolt to click. The same
happens after Duplicate.

If they open a saved template that lacks an agent and add one, the row is there but its bolt stays disabled, with help
telling them to choose an agent, which they just did. In both cases the missing step is Save, and nothing says it.

## Details

Confidence: confirmed from source.

`quick_state` (`crates/gui/farhelm-gui/src/templates/editor.rs:1203-1231`) judges the unsaved draft, also when the
template has never been saved. The list's bolt is judged on the saved template (`templates/dialog.rs`,
`shortcuts::may_mark`), and is disabled when that copy does not qualify.

To verify: open a new template, add an agent type, and read the line under the name.

Fix: when the template is new, or its saved copy does not qualify while the draft does, say "Save this template, then
click ⚡ in the list to mark it."

Bucket: `other`. Confusing advice with no loss.

Coverage: `incomplete-marked-template-help-promises-launch.md` and the plan `templates-apply-what-they-show.md` change
the same line for a template that is already marked. Neither mentions an unsaved one, but the edits should be made
together.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
