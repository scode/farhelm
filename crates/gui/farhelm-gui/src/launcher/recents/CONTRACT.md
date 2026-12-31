+++
summary = "Launcher recent setups, saved folder history, and installation-claim checks when applying remembered choices."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/launcher/model","crates/gui/farhelm-gui/src/launcher/search","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/store"]
wire_depends = ["crates/farhelm-helm/src/launches","crates/farhelm-helm/src/ui_channel"]
implements = ["launcher-composer","launcher-flow","launch-agent-options","checkouts","desktop-chrome-and-ui","direct-agents","environments-containers","environments-sandbox-sessions","harness-grok","sessions-lifecycle"]
implements_rules = ["R-07RYQ","R-WQSFF","R-P8CTX","R-XCQ5R","R-8E0C9","R-GV6GH","R-505C2","R-G9KB0","R-YT23K","R-5BEXS"]

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/recents.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/recents_tests.rs"
tag = "move"
reason = "launcher recents tests; belongs with launcher/recents"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs"
tag = "move"
reason = "launcher recents view tests; belongs with launcher/recents"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs"
tag = "move"
reason = "environment recents tests; belongs with launcher/recents"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/view/recents.rs"
tag = "move"
reason = "launcher recents view; belongs with launcher/recents"
+++

# Launcher recents: contract

What the launcher and history refresh rely on for remembered setups, saved folders, and installation claims.

## Summary

**Installations and history**

- R-AQDRR: An applied recent setup or saved folder keeps its installation claim; after a replacement installation under
  the same registry row Launch is refused until the user chooses the host or folder again.
- R-CK99T: A host history pick carries the recorded installation that offered it, so a replacement installation with the
  same rows cannot satisfy it (models from new-environment history excepted).
- R-M1HSH: The launcher has no workspace-trust state, segment or search action; recent setups ignore and omit historical
  trust and clear it when applied.
- R-28N2Z: The launcher re-reads launch history on opening, on a destination connection change, when inline setup saves
  or reloads a different checkout folder or Settings closes while that setup is needed, and waits for the refreshed
  revision before asking for a new preview (exceptions in detail). When the helm forgets a container host's setups, the
  launcher withdraws the old environment history and ignores outstanding replies, then reads it again without changing
  the draft. While preferences are unavailable it offers no environment setups.

## Rules

### R-AQDRR: Applied recents keep their installation

Beyond R-EJQPF (a folder from a host's history stays bound to its installation), the claim holds after the setup or
saved folder is applied, not only while it is offered; the refusal is `FOLDER_INSTALLATION_MOVED`, checked by
`LaunchDraft::launch_refusal` in `crates/gui/farhelm-gui/src/launcher/request.rs`, and the same installation
reconnecting keeps the claim valid.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::a_recent_setups_folder_refuses_launch_on_a_retargeted_host,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::a_saved_folder_from_search_refuses_launch_on_a_retargeted_host,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::a_reconnect_to_the_same_installation_keeps_the_folder

### R-CK99T: History picks carry their installation

The recorded installation comes from the frame or keypress that offered the pick. A model also offered by the helm's
history of launches into new environments does not depend on the host's installation.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::enter_refuses_a_folder_from_the_previous_installation,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::a_recent_folder_click_after_a_retarget_keeps_the_offering_installation,
test:crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs::a_past_model_from_environment_history_survives_host_retargeting

### R-M1HSH: No trust state in the launcher

Beyond R-3WWNF (no per-launch trust choice; the old remembered trust value is ignored), recents clear historical trust
before composing a new launch.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/recents_tests.rs::trust_neither_splits_nor_shows,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::a_stored_trust_choice_is_never_sent_again

### R-28N2Z: History re-reads and the checkout revision

The re-read is `crates/gui/farhelm-gui/src/launcher/view/history.rs`. It keeps the setup field in place and discards
earlier answers for the same connection; the old preview loses authority as soon as the folder changes. Exception: if
the history read fails, the launcher still requests the preview, using the last observed revision as its lower bound.

Environment history is independent of the chosen host's connection. A reset in the pushed preferences invalidates both
the setups already offered and any outstanding answer. The launcher reads them again without changing the draft
(R-9E7MH). While preferences are unavailable the last reset may be stale, so no environment setups are offered.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::switching_hosts_during_checkout_setup_waits_for_the_new_hosts_revision,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_failed_checkout_folder_recheck_still_retries_the_preview,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_folder_saved_in_settings_ends_the_setup,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::closing_settings_rechecks_no_folder_that_is_not_needed,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::closing_settings_leaves_a_checkout_waiting_for_its_host_alone,
test:crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs::a_late_environment_history_reply_cannot_restore_a_forgotten_setup,
test:crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs::a_click_after_a_history_reset_refuses_the_setup_before_redraw
