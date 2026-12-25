# Switching agents by search from the Command tab can turn Guarded into YOLO without the red warning

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user chooses Codex and Guarded, looks at the Command tab, then types "opencode" in the command box. The launcher goes
to the Agent tab with OpenCode, which has no Guarded mode, set to YOLO. The same pick from the Agent tab shows a red
"Permissions changed" banner with Undo. Here the user gets only a plain line further down saying the permission switched
to YOLO.

## Details

`escalation_since` (crates/gui/farhelm-gui/src/launcher/draft.rs:1088-1097) returns nothing when the switch began on the
Command tab. For model rows the launcher switches tabs first and then drops the result on purpose
(crates/gui/farhelm-gui/src/launcher/view/search.rs:619 and 643). The Agent tab's choices are kept while the Command tab
is shown (R-RCSSY), so the earlier Guarded is still the user's choice.

Two things soften it. `reconciliation_notice` (crates/gui/farhelm-gui/src/launcher/draft.rs:1646) still writes
"Permissions switched to YOLO (this agent's default) because the previous mode isn't available." below the permission
buttons. A host that asks before YOLO still asks at Launch.

The behavior is deliberate in tests: `a_switch_from_the_command_tab_raises_no_banner` (draft_tests.rs) says "the user
was not looking at the permission it changed", and `a_model_row_from_the_command_tab_raises_no_banner`
(escalation_tests.rs) says a command launch has no permission to escalate. Neither reason holds for a permission chosen
explicitly before the detour, and no rule states the exception.

To verify, follow the steps above and look for the banner.

A fix would compare against the kept Agent-tab permission whenever it was chosen explicitly.

Confidence: confirmed from source. Bucket: `other`, since YOLO is shown in the form, the plain line explains it, and the
route is unusual. It would move up if a launch could run in YOLO with no display of it. R-5RZZ4 says a move to a later
danger group triggers the banner and names no exception for the Command tab. The queued
`stacked-templates-raise-permission-unwarned.md` is the same missing warning by another route and sits in `high`. This
finding came from the whole-product user-experience review and was read from source, not run.
