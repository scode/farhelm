+++
summary = "Launcher submission, wake, goal, YOLO, sandbox and hook questions, escalation notice, and Replace with / Restart with dispatch."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher/model","crates/gui/farhelm-gui/src/launcher/recents","crates/gui/farhelm-gui/src/launcher/search","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/session_pane","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/templates"]
wire_depends = ["crates/farhelm-helm/src/environment","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel"]
implements = ["launcher-composer","launcher-flow","launch-agent-options","session-creation","checkouts","environments-sandbox-sessions","environments-containers","sessions-restart","sessions-lifecycle","destructive-consent","keyboard-focus","desktop-chrome-and-ui","harness-custom","harness-grok","harness-codex","tensorlake-hosts","templates-quick-launch","agent-integration","direct-agents","session-view","helm-connection","session-identity"]
implements_rules = ["R-ZTSHZ","R-JWFRY","R-07RYQ","R-R541Y","R-3PHWN","R-1Q83D","R-9BKQW","R-ZAXXN","R-9VCZC","R-HPYP7","R-WQSFF","R-4VP47","R-7H7DZ","R-TNNA4","R-1AZV3","R-SD8RV","R-WP6AH","R-3YMM2","R-74JV4","R-83Q6H","R-DZD9X"]

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/launch.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/launch_tests.rs"
tag = "move"
reason = "launch dispatch tests; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/wake_tests.rs"
tag = "move"
reason = "wake and YOLO binding tests; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/request.rs"
tag = "move"
reason = "launch request builder; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/request_tests.rs"
tag = "move"
reason = "launch request tests; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/yolo.rs"
tag = "move"
reason = "YOLO confirmation binding; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/yolo_tests.rs"
tag = "move"
reason = "YOLO confirmation tests; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/escalation_tests.rs"
tag = "move"
reason = "permission escalation tests; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs"
tag = "move"
reason = "Replace with launch tests; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs"
tag = "move"
reason = "Restart with launch tests; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs"
tag = "move"
reason = "environment launch tests; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs"
tag = "move"
reason = "sandbox question view tests; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs"
tag = "move"
reason = "YOLO confirmation question view; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs"
tag = "move"
reason = "sandbox confirmation question view; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/view/hook_question.rs"
tag = "move"
reason = "hook setup question view; belongs with launcher/launch"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/view/escalation.rs"
tag = "move"
reason = "permission escalation notice view; belongs with launcher/launch"
+++

# Launcher dispatch and wake: contract

What the helm and other GUI areas rely on when the launcher dispatches New, Clone, Replace with, Restart with, or quick
launch. This covers what binds each answer and what every create carries.

## Summary

**Goal and YOLO answers**

- R-81NH1: Refuse named Codex (Farhelm) starts in new environments before provisioning. Inspect each resume and retry.
  Ask separately for active or unknown goals. Echo the result unchanged.
- R-2ZPSB: A launcher's YOLO question binds to the original New, Clone, Replace with or Restart with dispatch.
- R-0AXBD: On a verified installation a YOLO answer survives a reconnect to that installation, can wake a suspended host
  or a stopped container, and can use a fresh connection to it once the launcher has seen it.
- R-M542Q: On a host with no recorded identity, a YOLO answer applies only while the original connection is live.
- R-ZAP3G: The helm checks the connection named by the initial request and by its retry against the routed claim;
  Restart with pins each dispatch, as Create and Replace with do.
- R-WEMXD: After a wake, reconnect or installation change outside the answer's binding, a fresh launch needs its own
  confirmation.
- R-JKVMN: All YOLO approvals keep the checkout path across reconnects. Stop asking checks the current preview before
  saving and launching. Only a disclosed allocation after the answer's own wake can change it (detail).
- R-397JH: Replace with and Restart with keep the same source warning and folder guards, and the one-time permission
  leaves with the launch that carries it.

**What a create carries**

- R-G1BPM: Create and launch binds recipe, place, ownership, billed work and resources. The helm refuses missing or
  mismatched scope before registration or provider work. Allow conditional preparation within scope, never a missing
  software build (detail).
- R-EPZTY: Unconfirmed container launches and launches that skip the sandbox question under the Tensorlake skip setting
  send no confirmed size; enabling that setting authorizes a skipped launch to create from the chosen recipe at its
  current saved size at admission without pinning a pre-press preview (detail).
- R-VKBN0: The full raw initial prompt is sent by one body builder for every kind of create.
- R-EY9J7: The initial prompt never enters `LaunchSelection`, `SessionLaunch` or recent history, and Restart controls
  have no prompt. The desktop keeps a recovery copy in memory only (R-P62NG).
- R-GJ2XP: The desktop app and the helm share one literal conversation-selector check.
- R-RH01T: Quick launch uses New's submission path. Every direct template launch outside New builds its snapshot from
  intrinsic defaults and the ordered templates. In New the sequence edits the visible draft.

## Rules

### R-81NH1: A goal answer applies to one submission

Send the proposed request to `POST /api/inspect-resume-goal` before a Codex (Farhelm) Restart with, even when the user
keeps the captured conversation. For a create, inspect only a named conversation. Replace with inspects its nested
create. Refuse a named Codex (Farhelm) start in a new environment before provisioning it, since it has no saved roots.

For an active goal or unknown goal state, ask about autonomous work and spending before the first prompt. Start on
Cancel (R-4PAGG). Neither a YOLO answer nor permission to stop or replace the source can stand in for this answer. Send
the inspection unchanged with the request it describes, including the host binding, thread, goal state and launch. An
inactive goal follows the same rule without asking. Without a usable inspection, send nothing further.

No answer carries over to another submission. In particular, retrying after a YOLO question can change permissions, so
inspect again even when the host and conversation are unchanged.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/launch.rs::a_goal_answer_belongs_to_the_resuming_request_only,
review

### R-2ZPSB: The YOLO answer's dispatch

enforced_by: test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::new_keeps_one_yolo_confirmation_through_wake,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::clone_keeps_one_yolo_confirmation_through_wake, review

### R-0AXBD: A verified installation's YOLO answer

After a wake the answer follows the resulting connection through a checkout preview.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_confirmed_checkout_keeps_yolo_consent_through_wake_and_preview,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::a_stale_one_time_answer_does_not_launch_after_reconnect,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::checkout_yolo_consent_waits_for_the_preview_after_an_independent_reconnect

### R-M542Q: A host without identity

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::an_unverified_installation_accepts_yolo_on_the_same_connection,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::an_unverified_yolo_answer_cannot_wake_a_host,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::an_unverified_yolo_answer_cannot_follow_a_reconnect

### R-ZAP3G: The helm checks the routed claim

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::restart_with_pins_the_connection_when_the_host_has_no_identity,
review

### R-WEMXD: Outside the binding, ask again

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_stale_yolo_answer_cannot_wake_a_replacement_installation,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::replacing_the_installation_during_wake_retires_yolo_consent,
review

### R-JKVMN: A checkout retry keeps its directory

All three approving answers to a launcher's YOLO question keep the first request's checkout directory. Stop asking
checks it before saving the host setting and again before dispatch, waiting for a pending preview. Only an answer that
itself starts a wake from a frame offering allocation after wake may use another directory. A reconnect to the same
installation keeps the original directory binding, even if the launcher has since shown a different preview. An
independent reconnect does not count as a wake started by the answer. Compare the effective directory, since the same
repository and naming choices can yield another directory.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::stop_asking_checks_the_folder_before_saving,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::stop_asking_rechecks_the_folder_after_saving,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::stop_asking_waits_for_the_same_folder_after_reconnect,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::stop_asking_may_change_folder_through_its_own_wake,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::stop_asking_keeps_its_folder_once_the_host_connected,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::checkout_yolo_consent_expires_when_the_awaited_preview_changes_the_path,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::checkout_yolo_consent_expires_when_a_ready_preview_changes_the_path,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::the_guarded_answer_does_not_launch_in_another_folder,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_guarded_checkout_answer_keeps_its_folder_once_the_host_connected,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_guarded_checkout_answer_may_change_folder_through_its_own_wake,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_guarded_checkout_answer_before_the_wake_notice_cannot_resume,
review

### R-397JH: Guards travel with the launch

The one-time permission is not kept for later launches.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::replace_with_carries_yolo_and_source_guards_through_wake,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::restart_with_carries_yolo_and_stop_consent_through_wake, review

### R-G1BPM: The confirmed sandbox size

Beyond R-NHF77 (the helm refuses a changed size before registering or creating), the size is the displayed CPU, memory
and disk from the answered question, a confirmed request to `POST /api/environment-sessions` requires it, the helm
compares it against the recipe definition used for registration and creation, and a confirmation that names no size is
refused too. A Tensorlake preparer may use the confirmed CPU and memory and up to the confirmed disk size. Say so before
asking. Check the actual source disk against that limit before use, including after joining a build. A stale answer
leaves the draft for a fresh press.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::create_and_launch_sends_the_size_shown_before_a_catalog_edit,
review

### R-EPZTY: When no size is sent

The skip setting is **Create Tensorlake sandboxes without asking**. For a launch that skips the question under it, the
launcher reads the live recipe state at submission rather than pinning a preview from before the press, and the helm
creates at the size saved when it admits the launch (R-H5QV0). Turning the switch on authorizes that with no per-launch
size confirmation, so acting on what was shown (R-DT3YT) does not tie the launch to the size last shown. That includes a
launch that continues after an inline hook-setup question, whose destination check (R-5BEXS, R-ZZS4P) pins the recipe
and the place, not the size. A launch that still asks while the switch is on sends the size its question showed
(R-G1BPM).

enforced_by: review

### R-VKBN0: One body builder sends the prompt

The one body builder serves ordinary, named, fresh-checkout, new-environment and Replace-with creates (the GUI sends no
create request keys, R-8BYNK, R-QH0VN).

enforced_by: review

### R-EY9J7: The prompt stays out of the stored launch

Beyond R-EA1D2, keep the submitted first message in desktop memory while delivery is unresolved or after a failed start.
Bind the copy to the session the host accepted when identified. Otherwise offer Copy through the launcher (R-1ZYR9).
Restart controls omit the prompt callback.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::an_accepted_launch_keeps_the_first_message_on_the_failure_card

### R-GJ2XP: One conversation-selector check

enforced_by: review

### R-RH01T: Quick launch is New's path

After composing the draft (R-JAC03), quick launch takes the same snapshot as New and submits it through the same checks.

enforced_by: review
