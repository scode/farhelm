+++
summary = "Launcher Command field, search results pane, and the pane's quick-start behavior."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/launcher/model","crates/gui/farhelm-gui/src/launcher/recents","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/templates","crates/gui/farhelm-gui/src/store"]
wire_depends = ["crates/farhelm-helm/src/launches","crates/farhelm-helm/src/ui_channel"]
implements = ["launcher-composer","launcher-flow","launch-agent-options","checkouts","desktop-chrome-and-ui","destructive-consent","direct-agents","environments-containers","harness-custom","harness-goose","harness-grok","harness-shells","keyboard-focus","session-creation","sessions-lifecycle","templates"]
implements_rules = ["R-SD8RV","R-07RYQ","R-G9KB0","R-GXK7M","R-HPYP7","R-WQSFF","R-XCQ5R","R-G5A4N","R-SM6K2","R-43XN2","R-P8CTX","R-X68AF","R-505C2","R-YT23K","R-P2EH0","R-QH32R","R-5BEXS"]

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/search.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/search_tests.rs"
tag = "move"
reason = "launcher search tests; belongs with launcher/search"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/search_view_tests.rs"
tag = "move"
reason = "launcher search view tests; belongs with launcher/search"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/view/search.rs"
tag = "move"
reason = "launcher search pane view; belongs with launcher/search"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/view/search/start.rs"
tag = "move"
reason = "launcher search start action; belongs with launcher/search"
+++

# Launcher search: contract

Command field search and quick-start pane. Product rules live in `CONTRACT/launcher-composer.md` and
`CONTRACT/launcher-flow.md`.

## Summary

- R-RJ347: The launcher's command field is the dialog frame's control heading; its rocket and Return hint share the
  input's focus outline and send clicks to its editor, and Close stays aligned to the input.
- R-SSYB3: At a wide size the launcher has two independently scrolling regions, the command pane painting the narrow
  popover's grouped search rows; narrow windows keep the popover.
- R-N11WK: Tab, Escape, header Close and outside clicks first clear the highlight or close results before the dialog
  handles dismissal; repeats of an Escape that cleared the empty pane's highlight keep the form open.
- R-GCKJP: The form remembers the last applied template or setup across hand edits; Reset clears that mark and
  permission Undo restores the earlier one.

## Rules

### R-RJ347: The command field in the frame heading

Mode guidance can wrap beneath that row.

enforced_by: review

### R-SSYB3: The wide command pane

The wide layout is `DialogFrame` with two scrolling regions; the pane uses the search's default row and ordering, and
its empty state reads the ordinary history filter and template catalog. Narrow windows use the existing popover and
field anchor.

enforced_by: review

### R-N11WK: Dismissal order in the command pane

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_held_escape_clears_the_template_highlight_without_closing_the_launcher,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::a_held_escape_closes_inline_results_without_discarding_the_launcher,
test:crates/gui/farhelm-gui/src/templates/save_tests.rs::close_dismisses_one_part_of_the_launcher_per_click, review

### R-GCKJP: The applied-template mark

The mark records an applied template with its edits, or the setup that filled the form.

enforced_by: review
