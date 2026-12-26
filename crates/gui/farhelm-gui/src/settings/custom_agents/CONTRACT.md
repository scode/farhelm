+++
summary = "Settings → Custom agents: helm-wide custom agent registrations list, draft editor, and confirmed Delete."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/store"]
wire_depends = ["crates/farhelm-helm/src/launches","crates/farhelm-helm/src/ui_channel"]
implements = ["harness-custom","launch-agent-options","settings-and-preferences","keyboard-focus","desktop-chrome-and-ui"]
implements_rules = ["R-G9KB0", "R-07RYQ"]

[[owns]]
path = "crates/gui/farhelm-gui/src/settings/custom_agents.rs"
tag = "permanent"
reason = "module file beside its directory"
+++

# Settings custom agents: contract

The Custom agents section of Settings. Product rules live in `CONTRACT/harness-custom.md` and
`CONTRACT/settings-and-preferences.md`.

## Summary

- R-FNTWK: `Editor::prefill_id` takes a restart ID that Save would accept, only on an empty, idle Add form. Leave
  resumption unchecked. The supplied ID alone and the empty form both count as clean for dots, footer actions and close.
  Typing a name keeps the ID. Discard restores it. Only a successful Add returns to generating IDs from names.

## Rules

### R-FNTWK: A restart link supplies Add's initial ID

`Editor::prefill_id` leaves saved registrations, pending saves and existing drafts (including an earlier prefill) alone.
Display text escapes the ID (R-07RYQ). The editable field takes the raw value only if `validate_id` accepts it. Other
values leave the form alone. With `generated_id = None`, typing Display name cannot change it. **Supports session
resumption** remains an explicit choice.

The field and section dots (R-EV4ZQ), footer actions and close question agree that either the supplied ID alone or an
empty form is clean. Discard restores the supplied ID and keeps generation off. A successful Add clears that starting
value so the next registration starts empty and generates its ID from Display name.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::an_unusable_restart_id_leaves_add_blank,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_restart_id_and_an_empty_add_form_both_close_without_a_question,
test:crates/gui/farhelm-gui/src/settings/tests.rs::discard_keeps_the_restart_id_and_save_releases_it,
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_restart_link_never_overwrites_an_add_draft, review
