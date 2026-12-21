+++
summary = "Settings search: live query filtering across Settings sections, controls, and keywords."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/ntfy","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/settings/containers","crates/gui/farhelm-gui/src/settings/credentials","crates/gui/farhelm-gui/src/settings/custom_agents","crates/gui/farhelm-gui/src/settings/ntfy","crates/gui/farhelm-gui/src/settings/recipes","crates/gui/farhelm-gui/src/settings/tensorlake","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-input-mapping"]
implements = ["settings-and-preferences","direct-agents","feedback-announcements-help","keyboard-focus","desktop-chrome-and-ui"]
implements_rules = ["R-G9KB0","R-AM5N4"]

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/search.rs"
tag = "permanent"
reason = "module file beside its directory"
+++

# Settings search: contract

Search across Settings sections and controls. Product rules live in `CONTRACT/settings-and-preferences.md`.

## Summary

No rules yet.
