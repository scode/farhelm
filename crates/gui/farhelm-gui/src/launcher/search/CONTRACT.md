+++
summary = "Launcher Command field, search results pane, and the pane's quick-start behavior."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/launcher/model","crates/gui/farhelm-gui/src/launcher/recents","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/templates"]
wire_depends = ["crates/farhelm-helm/src/launches","crates/farhelm-helm/src/ui_channel"]
implements = ["launcher-composer","launcher-flow","launch-agent-options","checkouts","desktop-chrome-and-ui","destructive-consent","direct-agents","environments-containers","harness-custom","harness-goose","harness-grok","harness-shells","keyboard-focus","session-creation","sessions-lifecycle","templates"]
implements_rules = ["R-07RYQ","R-G9KB0","R-GXK7M","R-HPYP7","R-WQSFF","R-XCQ5R","R-SM6K2","R-P8CTX","R-X68AF"]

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

No rules yet.
