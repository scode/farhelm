+++
summary = "Settings → Containers: per-host Podman check status and the Containers not on this helm list with confirmed Delete."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/store"]
wire_depends = ["crates/farhelm-helm/src/environment","crates/farhelm-helm/src/ui_channel"]
implements = ["environments-containers","settings-and-preferences","keyboard-focus","desktop-chrome-and-ui"]
implements_rules = ["R-ZTSHZ","R-JWFRY","R-QXVGM","R-07RYQ","R-AHFM9","R-G9KB0","R-MXNY1","R-MSEN9","R-SD8RV","R-T55JR"]

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/containers.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/containers_tests.rs"
tag = "move"
reason = "containers section tests; belongs with settings/containers"
+++

# Settings containers: contract

The Containers section and its shared container-host Podman check helper. Product rules live in
`CONTRACT/environments-containers.md`.

## Summary

No rules yet.
