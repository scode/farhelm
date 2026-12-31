+++
summary = "Settings → Credentials, its secret editor, and the shared metadata-only credential catalog reader feeding credential pickers."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/settings/tensorlake","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-input-mapping"]
wire_depends = ["crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel"]
implements = ["environments-credentials","environments-recipes","security","tensorlake-hosts","settings-and-preferences","keyboard-focus","desktop-chrome-and-ui"]
implements_rules = ["R-MSEN9","R-G9KB0"]

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/credentials.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/named_credentials.rs"
tag = "move"
reason = "shared metadata-only credential catalog reader; belongs with settings/credentials"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/credential_tests.rs"
tag = "move"
reason = "credentials section tests; belongs with settings/credentials"
+++

# Settings credentials: contract

What Settings, Add host and Host settings may rely on from the Credentials section and its shared catalog reader.

## Summary

- R-C5M7F: The metadata-only credential catalog reader also feeds the credential pickers in Settings, Add host and an
  ordinary SSH host's Host settings, whether or not Credentials is mounted. A recipe editor open in Settings reads it
  again whenever Recipes is shown; a failed refresh keeps the last good list.

## Rules

### R-C5M7F: The credential catalog feeds credential pickers

The metadata-only credential catalog reader also populates the endpoint pickers in Settings and in Add host, and the
GitHub token and endpoint token pickers of an ordinary SSH host's Credentials section in Host settings (R-WTKZZ),
independently of whether the Credentials section of Settings is mounted. A recipe editor left open in Settings reads the
catalog again whenever Recipes is shown, so a credential added or removed meanwhile shows there; the draft and its
chosen names stay as they are. A failed refresh keeps the last good list.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs::returning_to_an_open_editor_offers_a_credential_added_meanwhile,
test:crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs::returning_to_an_open_editor_marks_a_credential_removed_meanwhile,
test:crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs::a_failed_read_on_return_keeps_the_offered_credentials,
review
