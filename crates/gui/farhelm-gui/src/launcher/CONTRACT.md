+++
summary = "The session launcher shell, draft, folder check and defaults, host picker, More options, and entry points; dispatch/wake, search, recents and model field live in child modules."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/launcher/model","crates/gui/farhelm-gui/src/launcher/recents","crates/gui/farhelm-gui/src/launcher/search","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/session_pane","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/settings/recipes","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/templates"]
wire_depends = ["crates/farhelm-helm/src/environment","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel"]
exports = ["crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/launcher/model","crates/gui/farhelm-gui/src/launcher/recents"]
implements = ["launcher-composer","launcher-flow","launch-agent-options","session-creation","checkouts","environments-sandbox-sessions","environments-containers","sessions-restart","sessions-lifecycle","session-identity","destructive-consent","keyboard-focus","desktop-chrome-and-ui","harness-custom","agent-cli-launch","tensorlake-hosts","templates-quick-launch","agent-integration","templates","harness-shells","direct-agents","session-view","harness-grok","harness-antigravity","harness-codex","harness-cursor","harness-goose","harness-omp","harness-opencode","harness-pi","session-status-row","security","durability-and-upgrades","helm-connection"]
implements_rules = ["R-JWFRY","R-VBYPY","R-045QW","R-BVTTT","R-R541Y","R-3PHWN","R-1Q83D","R-88WM4","R-9BKQW","R-5YFKT","R-505C2","R-TNNA4","R-SD8RV","R-WP6AH","R-C4076","R-XAMK5","R-VMD4Q","R-83Q6H","R-CF5ZA"]

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "folder, host-picker, options, footer, search and launch rule summaries exceed the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "The focus rule for disappearing Settings buttons (R-FSGZE) and its test references take the file past 20 KB. The setup line, refusal and snapshot rows share one focus target, so the rule belongs with the launcher."
+++

# Session launcher: contract

The session launcher shell and draft. Dispatch/wake (`launch/`), recent setups (`recents/`), model filtering (`model/`),
and command search (`search/`) live in child modules.

## Summary

No rules yet.
