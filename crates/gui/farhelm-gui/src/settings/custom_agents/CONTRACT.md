+++
summary = "Settings → Custom agents: helm-wide custom agent registrations list, draft editor, and confirmed Delete."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/store"]
wire_depends = ["crates/farhelm-helm/src/launches","crates/farhelm-helm/src/ui_channel"]
implements = ["harness-custom","launch-agent-options","settings-and-preferences","keyboard-focus","desktop-chrome-and-ui"]
implements_rules = ["R-G9KB0"]

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/custom_agents.rs"
tag = "permanent"
reason = "module file beside its directory"
+++

# Settings custom agents: contract

The Custom agents section of Settings. Product rules live in `CONTRACT/harness-custom.md` and
`CONTRACT/settings-and-preferences.md`.

## Summary

No rules yet.
