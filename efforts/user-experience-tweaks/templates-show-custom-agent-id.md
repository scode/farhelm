# Save as template and the template lists show a custom agent's ID instead of its name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user registers a custom agent "Claude work", whose ID becomes claude-work, and later renames it "Client reviewer". The
launcher's button says "Client reviewer". Save as template lists the agent type as claude-work, and the template lists
describe the saved template with claude-work too. The user wonders whether the wrong agent was saved. Without a rename
the lists still show an ID where the form shows a name.

## Details

`choice_text` (`crates/gui/farhelm-gui/src/templates/save.rs:203-207`) and `summary::parts`
(`crates/gui/farhelm-gui/src/templates/summary.rs:80-81`) use the stored ID and are not given the registered custom
agents. The ID can't change after registration. The launcher's button uses the display name
(`crates/gui/farhelm-gui/src/launcher/view/choices.rs`, near line 434), and the template editor's agent list shows the
display name followed by the ID (`crates/gui/farhelm-gui/src/templates/editor/rows.rs:313-317`).

To verify, read those places. A fix looks up the display name and shows it, with the ID when the agent is no longer
registered. The summary feeds the Templates list, the launcher's `tl:` results and the quick switcher.

The right agent is saved and launched, so this is `other`.

Possible cover: none found.

Confidence: confirmed from source, not run. Suggested bucket: `other`. This came from the whole-product user-experience
review at the reviewed commit. The problem is still in the source on main as of 2026-12-24.
