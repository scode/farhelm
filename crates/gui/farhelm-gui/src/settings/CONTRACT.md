+++
summary = "The Settings dialog shell and shared sections: close-save sequencing, shared-preference switches, appearance, terminal, voice, checkouts, file types, per-agent pages with workspace trust, and the app's own update switch."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/ntfy","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/session_pane","crates/gui/farhelm-gui/src/settings/containers","crates/gui/farhelm-gui/src/settings/credentials","crates/gui/farhelm-gui/src/settings/custom_agents","crates/gui/farhelm-gui/src/settings/ntfy","crates/gui/farhelm-gui/src/settings/recipes","crates/gui/farhelm-gui/src/settings/search","crates/gui/farhelm-gui/src/settings/tensorlake","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/terminal","crates/gui/farhelm-gui/src/voice","crates/gui/farhelm-input-mapping","vendor"]
wire_depends = ["crates/farhelm-helm","crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel"]
exports = ["crates/gui/farhelm-gui/src/settings/containers","crates/gui/farhelm-gui/src/settings/credentials","crates/gui/farhelm-gui/src/settings/ntfy","crates/gui/farhelm-gui/src/settings/recipes","crates/gui/farhelm-gui/src/settings/tensorlake"]
implements = ["settings-and-preferences","launch-agent-options","agent-integration","environments-credentials","environments-containers","tensorlake-hosts","notifications-alerts","checkouts","file-links","app-updates","harness-custom","keyboard-focus","desktop-chrome-and-ui","harness-claude","harness-codex","harness-pi","environments-sandbox-sessions","destructive-consent","terminal-links","open-url-and-tunnels","terminal-core","hosts-provisioning","harness-antigravity","harness-grok","direct-agents","helm-connection","hosts-connection","launcher-flow","agent-cli-environments","hosts-ui","sessions-restart","templates-quick-launch","session-list","sessions-lifecycle"]
implements_rules = ["R-ZTSHZ","R-Q5RRJ","R-07RYQ","R-XJC7V","R-CC2S1","R-GTD84","R-AM5N4","R-CTAZT","R-PPJJJ","R-7Y32C","R-3PHWN","R-BDE4P","R-VBYPY","R-BVTTT","R-R541Y","R-1Q83D","R-88WM4","R-S3PE0","R-M56KF","R-P2A7C","R-PAD9D","R-BBMQG","R-RASPD","R-F17SX","R-C9QCN","R-G6YCY","R-AHFM9","R-08DR0","R-S63QS","R-H6N07","R-1E8H3","R-8YYQY","R-VYXY7","R-6PA0Z","R-W070H","R-VZESP"]

[[owns]]
path = "crates/gui/farhelm-gui/src/environment_ui.rs"
tag = "move"
reason = "the one exhaustive per-provider UI wording module (AGENTS.md Code rules); environment wording, not harness; moves under settings/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "the close sequence, each form's exceptions and the tests that cover them share this file with the transfer and layout rules, together over the 20 KB budget"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "dialog, footer and shared-key rule summaries exceed the 3.0 KB summary cap for a module INTERNALS; some govern several of this module's children, which the parent's INTERNALS reaches without extra edges"
+++

# Settings: contract

The Settings dialog shell. Section-specific contracts live in the child modules: `recipes/`, `credentials/`,
`tensorlake/`, `ntfy/`, `containers/`, `custom_agents/`, and `search/`.

## Summary

No rules yet.
