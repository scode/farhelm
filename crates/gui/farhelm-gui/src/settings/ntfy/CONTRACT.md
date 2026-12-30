+++
summary = "Settings → Notifications: the Blocked agents and ntfy alerts cards over one shared NtfyAlerts form."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/ntfy","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/session_pane","crates/gui/farhelm-gui/src/store"]
wire_depends = ["crates/farhelm-helm/src/notices","crates/farhelm-helm/src/ui_channel"]
implements = ["notifications-alerts","agent-integration","settings-and-preferences","keyboard-focus","desktop-chrome-and-ui"]
implements_rules = ["R-TJ3KT","R-NBT3T","R-07RYQ","R-S7722"]

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/ntfy.rs"
tag = "permanent"
reason = "module file beside its directory"
+++

# Settings notifications: contract

What Settings and the Notifications section promise about the Blocked agents and ntfy alerts cards.

## Summary

- R-84MEN: Settings draws a Blocked agents card above the ntfy alerts card from the one `NtfyAlerts` form, its one read
  and its one Save; there is no second form, route or stored row.

## Rules

### R-84MEN: The Blocked agents card is part of the ntfy form

Beyond R-8BSR6: The card draws the choice and the criteria for blocked-agent alerts.

enforced_by: review
