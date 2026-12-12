+++
summary = "The session launcher (New, Clone, Replace with, Restart with): draft, recents, folder check, host picker, model field, escalation notice, YOLO and sandbox questions, launch and wake."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/session_pane","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/templates"]
wire_depends = ["crates/farhelm-helm/src/environment","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel"]
implements = ["launcher-composer","launcher-flow","launch-agent-options","session-creation","checkouts","environments-sandbox-sessions","environments-containers","sessions-restart","sessions-lifecycle","session-identity","destructive-consent","keyboard-focus","desktop-chrome-and-ui","harness-custom","agent-cli-launch","tensorlake-hosts","templates-quick-launch","agent-integration","templates","harness-shells","direct-agents","session-view","harness-grok","harness-antigravity","harness-cursor","harness-goose","harness-omp","harness-opencode","harness-pi","session-status-row","security","durability-and-upgrades","helm-connection"]

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "66 launcher rules from the composer, launch-template and wake units, one per reviewable promise"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "66 rule summaries come to 10.7 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "18 rule summaries come to 2.9 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Session launcher: contract

What the helm and the other GUI areas that open the launcher (New, Clone, Replace with, Restart with, quick launch) may
rely on: what a launch request carries, how a YOLO answer is bound, and which installation a remembered choice belongs
to. The product promises are the launcher-composer, launcher-flow and launch-agent-options parts, among others this
module implements.

## Summary

**YOLO answers and their binding**

- R-2ZPSB: A launcher's YOLO question binds to the original New, Clone, Replace with or Restart with dispatch.
- R-0AXBD: On a verified installation a YOLO answer survives a reconnect to that installation, can wake a suspended
  sandbox or stopped container, and can use a fresh connection to it once the launcher has seen it.
- R-M542Q: On a host with no recorded identity, a YOLO answer applies only while the original connection is live.
- R-ZAP3G: The helm checks the connection named by the initial request and by its retry against the routed claim;
  Restart with pins each dispatch, as Create and Replace with do.
- R-WEMXD: After a wake, reconnect or installation change outside the answer's binding, a fresh launch needs its own
  confirmation.
- R-JKVMN: A connected checkout retry uses the first request's directory; only an answer that starts a wake from a frame
  offering allocation after wake may use another.
- R-397JH: Replace with and Restart with keep the same source warning and folder guards, and the one-time permission
  leaves with the launch that carries it.

**What a create carries**

- R-G1BPM: Create and launch carries the sandbox size the question displayed; the helm refuses a size that differs from
  the recipe, or no size, before registering a host or calling the provider.
- R-EPZTY: Unconfirmed container launches and launches under the Tensorlake skip setting send no size.
- R-VKBN0: The full raw initial prompt is bound to the create key and the fresh-checkout retry identity and sent by one
  body builder for every kind of create.
- R-EY9J7: The initial prompt never enters `LaunchSelection`, `SessionLaunch` or recent history, and Restart controls
  have no prompt.
- R-GJ2XP: The desktop app and the helm share one literal conversation-selector check.
- R-RH01T: Quick launch uses the same snapshot and submit path as New.

**Installations and history**

- R-AQDRR: An applied recent setup or saved folder keeps its installation claim; after a replacement installation under
  the same registry row Launch is refused until the user chooses the host or folder again.
- R-CK99T: A host history pick carries the recorded installation that offered it, so a replacement installation with the
  same rows cannot satisfy it (models from new-environment history excepted).
- R-M1HSH: The launcher has no workspace-trust state, segment or search action; recent setups ignore and omit historical
  trust and clear it when applied.
- R-28N2Z: The launcher re-reads launch history on opening, on a destination connection change or when inline setup
  saves or reloads a different checkout folder, and waits for the refreshed revision before asking for a new preview
  (exceptions in detail).

**The model filter**

- R-6S398: The model field orders selectable rows by generation, then agent order and catalog row order; the template
  editor's model buttons use the same filter.

## Rules

### R-2ZPSB: The YOLO answer's dispatch

enforced_by: test:wake_tests.rs::new_keeps_one_yolo_confirmation_through_wake,
test:wake_tests.rs::clone_keeps_one_yolo_confirmation_through_wake, review

### R-0AXBD: A verified installation's YOLO answer

After a wake the answer follows the resulting connection through a checkout preview.

enforced_by: test:checkout_tests.rs::a_confirmed_checkout_keeps_yolo_consent_through_wake_and_preview,
test:checkout_tests.rs::checkout_yolo_consent_waits_for_the_preview_after_an_independent_reconnect

### R-M542Q: A host without identity

enforced_by: test:wake_tests.rs::an_unverified_installation_accepts_yolo_on_the_same_connection,
test:wake_tests.rs::an_unverified_yolo_answer_cannot_wake_a_host,
test:wake_tests.rs::an_unverified_yolo_answer_cannot_follow_a_reconnect

### R-ZAP3G: The helm checks the routed claim

enforced_by: test:request_tests.rs::restart_with_pins_the_connection_when_the_host_has_no_identity, review

### R-WEMXD: Outside the binding, ask again

enforced_by: test:wake_tests.rs::a_stale_yolo_answer_cannot_wake_a_replacement_installation,
test:wake_tests.rs::replacing_the_installation_during_wake_retires_yolo_consent, review

### R-JKVMN: A checkout retry keeps its directory

enforced_by: test:checkout_tests.rs::checkout_yolo_consent_expires_when_the_awaited_preview_changes_the_path,
test:checkout_tests.rs::checkout_yolo_consent_expires_when_a_ready_preview_changes_the_path, review

### R-397JH: Guards travel with the launch

The one-time permission is not kept for later launches.

enforced_by: test:wake_tests.rs::replace_with_carries_yolo_and_source_guards_through_wake,
test:wake_tests.rs::restart_with_carries_yolo_and_stop_consent_through_wake, review

### R-G1BPM: The confirmed sandbox size

Beyond R-NHF77 (the helm refuses a changed size before registering or creating), the size is the displayed CPU, memory
and disk from the answered question, a confirmed request to `POST /api/environment-sessions` requires it, the helm
compares it against the recipe definition used for registration and creation, and a confirmation that names no size is
refused too.

enforced_by: test:sandbox_view_tests.rs::create_and_launch_sends_the_size_shown_before_a_catalog_edit, review

### R-EPZTY: When no size is sent

The skip setting is **Create Tensorlake sandboxes without asking**.

enforced_by: review

### R-VKBN0: The prompt is bound to the create

The prompt is re-read after asynchronous key minting, and the one body builder serves ordinary, named, fresh-checkout
and Replace-with creates.

enforced_by: review

### R-EY9J7: The prompt stays out of the stored launch

Beyond R-EA1D2 (an initial prompt is sent once at creation and never stored), this names the GUI and protocol places it
never enters, and Restart controls omit the prompt callback.

enforced_by: review

### R-GJ2XP: One conversation-selector check

enforced_by: review

### R-RH01T: Quick launch is New's path

Beyond R-JAC03 (a direct quick launch uses New's launch path), quick launch uses the same snapshot as New.

enforced_by: review

### R-AQDRR: Applied recents keep their installation

Beyond R-EJQPF (a folder from a host's history stays bound to its installation), the claim holds after the setup or
saved folder is applied, not only while it is offered; the refusal is `FOLDER_INSTALLATION_MOVED`, checked by
`LaunchDraft::refusal` in `crates/gui/farhelm-gui/src/launcher/request.rs`, and the same installation reconnecting keeps
the claim valid.

enforced_by: test:folder_default_tests.rs::a_recent_setups_folder_refuses_launch_on_a_retargeted_host,
test:folder_default_tests.rs::a_saved_folder_from_search_refuses_launch_on_a_retargeted_host,
test:folder_default_tests.rs::a_reconnect_to_the_same_installation_keeps_the_folder

### R-CK99T: History picks carry their installation

The recorded installation comes from the frame or keypress that offered the pick. A model also offered by the helm's
history of launches into new environments does not depend on the host's installation.

enforced_by: test:search_view_tests.rs::enter_refuses_a_folder_from_the_previous_installation,
test:environment_recents_tests.rs::a_past_model_from_environment_history_survives_host_retargeting

### R-M1HSH: No trust state in the launcher

Beyond R-3WWNF (no per-launch trust choice; the old remembered trust value is ignored), recents clear historical trust
before composing a new launch.

enforced_by: test:recents_tests.rs::trust_neither_splits_nor_shows,
test:request_tests.rs::a_stored_trust_choice_is_never_sent_again

### R-28N2Z: History re-reads and the checkout revision

The re-read is `crates/gui/farhelm-gui/src/launcher/view/history.rs`. It keeps the setup field in place and discards
earlier answers for the same connection; the old preview loses authority as soon as the folder changes. Exception: if
the history read fails, the launcher still requests the preview, using the last observed revision as its lower bound.

enforced_by: test:checkout_tests.rs::switching_hosts_during_checkout_setup_waits_for_the_new_hosts_revision,
test:checkout_tests.rs::a_failed_checkout_folder_recheck_still_retries_the_preview

### R-6S398: Model row order

enforced_by: review
