# Agent requests: internals

Rules for changing the agent verb handlers: what they trust, the fences and keys they keep, how create resolution and
the managed-checkout pipeline are ordered, where a delete's guard comes from, how confinement is decided, how the host
verbs write, and the dormant running-agent prompt path. What callers and agents may rely on is this module's CONTRACT.

## Summary

**Trust, fences and keys**

- R-RQJ4A: A forwarded session claim does not make supervisor messages trusted or authorize cross-host effects beyond
  approved fleet operations.
- R-RZRFT: The registry namespace is read only for keyed agent requests, so offline commands can open older schemas
  without migrating.
- R-TWMHK: The fixed-length hash keeps any agent key within the target's intent-key limit.

**Resolving creates**

- R-WKNSN: The helm applies the templates, then the flags, to an empty launcher using the same `apply_template` as the
  GUI, so the CLI and `tl:` agree. A refused flag or template is named in command-line terms, not the GUI's launcher or
  tab terms.
- R-4DWBD: A CLI-resolved launch is validated by the same `sessions::resolve_launch_request` as a REST create.
- R-WGTQK: A managed-checkout agent create completes keyed recovery, then previews a Base name; only a supervisor-reply
  Conflict advances the name (exceptions in detail).
- R-M3MM8: Before preview or approval of a managed-checkout create, the helm resolves request and host, checks the agent
  YOLO rule and does lookup-only reconciliation; an unknown key proceeds to the shared claim-bound preview, card and
  fresh-create pipeline.
- R-5TZVK: A known key exposes its original launch and checkout to the wrapper guard; an unallowed agent prefix gets a
  card for those original facts if the host now asks before YOLO.
- R-NSEAG: The later launch-capable reconciliation requires the exact fingerprint inspected for the card, so no other
  accepted snapshot can replace what the card showed.
- R-YCK9P: An Allow is recorded with the reservation under the admission lock before recovery, and its approval bit does
  not change the original create's identity.
- R-H12VN: Agent fresh dispatch does no second launch-capable lookup after approval; supervisor admission compares the
  full checkout fingerprint and revalidates, as an Agent-origin create.
- R-18QQW: A local failure leaves an agent's key for an exact guarded retry rather than a user-origin create's durable
  refusal settlement.
- R-W3R1G: Agent template writes store managed-checkout destinations through the same editor path as folder
  destinations.

**Delete**

- R-AAJ6Z: The helm derives an agent delete's guard from the target state shown on its approval card and passes it
  unchanged to the supervisor.

**Environments**

- R-JM131: An agent request's origin is confined when its host row is session-owned, read from the liveness check's
  manager status, after the prompts-off and liveness gates.
- R-YS4YP: The confinement check names no provider: any session-owned row is confined, so a new provider inherits the
  rule.
- R-DH91G: Confined agents keep local help, conversation reporting and the ordinary disconnected-helm relay; no
  restriction metadata, acknowledgement, membership or notification bookkeeping is added.
- R-8VKYT: Agent requests in sandbox sessions add no notification kind, generation bookkeeping, supervisor metadata or
  acknowledged connection policy.
- R-YQABS: The card's Allow stands in for the launcher's creation confirmation; the helm calls
  `ProvisioningService::start_session_environment` directly.
- R-5C6XA: The agent YOLO rule is satisfied by construction for environment launches, since a new environment row starts
  with `yolo_without_asking` on.
- R-C1G84: Shared template encoding changes must keep the strict-decoder and older-client failure behavior.

**Template writes**

- R-CRWGR: Before any card, the helm refuses a template edit with nothing to change or clear, a field both set and
  cleared, a `--command` or nonblank `--resume-command` without a YOLO assertion, a switch of launch kind even when
  clearing the last agent-only setting (R-4BFBR), a result that would mix agent-launch and command-launch choices, and a
  result that fails the shared value check.
- R-NA2KE: An approved agent template write or delete lands only on the template the card was built from; a change while
  the card waited is refused (agent path only).
- R-VAWDN: On approval the store checks the named template and the whole ⚡/number-key snapshot from the card in one
  immediate transaction, then writes the template and both binding columns together.

**Host verbs**

- R-GPVEN: Before showing a card the helm resolves the host by display name and canonicalizes a new alias. For this
  machine and the asking session's own host, only removal is refused without a card. Edits still need approval.
- R-KVPYX: An edit holds the host write lock (plus the provisioning lock first for an alias change); a remove takes the
  provisioning lock without waiting, so a busy host is refused promptly.
- R-JRAN7: The appearance write takes icon and color together, writing back the unedited one from the protected read.
- R-P7K6N: The approval table's take elects the single window whose answer counts.
- R-8BN70: The helm checks a Tailscale destination at parse time (no card for a refusable request) and again on an Allow
  with an edited destination, before taking the entry.

**Running-agent prompts (dormant)**

- R-J7ZD1: While `AGENT_PROMPTS_ENABLED` is false the helm refuses every `AgentVerb::Prompt` first, before liveness and
  validation checks.
- R-H5FSH: The dormant prompt path keeps compiling and shipping, protocol included; helm unit tests reach it via a
  test-only handler, and its end-to-end tests stay ignored until re-enabled.
- R-JPYRV: (Dormant) Prompts have their own verb, reply and approval kind; the helm resolves the target, then reads
  `PromptTargetInfo` with every terminal's attachment from its supervisor.
- R-4WWN3: (Dormant) The supervisor's attachment table, not the helm's channel registry, is the authority on which
  terminals are held.
- R-04TZ5: (Dormant) The prompt card shows the full message in the escaped scrollable peer block and reuses the session
  list's permission-shield classification.
- R-VH0PT: (Dormant) After approval both the requesting and target connections are revalidated; the prompt path never
  composes a launch or applies the launch-only YOLO guard.

## Rules

### R-RQJ4A: A session claim adds no trust

Beyond R-KT45S (the helm believes a supervisor only about its own host): the host already controls its own sessions, so
their credentials provide no containment from that host. The named fleet operations act across hosts only with the
user's approval or the requesting host's setting. Provisioning a supervisor does not establish trust in its responses.

enforced_by: review

### R-RZRFT: The namespace is read lazily

enforced_by:
test:crates/farhelm-helm/src/store.rs::schema_54_namespaces_existing_registries_without_breaking_offline_open

### R-TWMHK: Keys fit the target's limit

The stored form is R-XYRYT's.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::agent_intent_keys_are_scoped_to_the_registry_host_and_session, review

### R-WKNSN: One template application

The helm uses `apply_templates` for the named templates and `apply_template` for the flags (R-RWJSJ). The former calls
the latter for each template, as the GUI does. A flag refusal names the flag rather than an unnamed template. For wrong
launch kind or an undeclarable command agent, the CLI uses the shared refusal constants and `command_agent_refusal` to
phrase the refusal in command-line terms rather than GUI launcher or tab terms.

Why: so the CLI and `tl:` cannot disagree about what a template means.

enforced_by: test:crates/farhelm-helm/src/agent_launch.rs::flags_edit_the_templates_result_and_win_over_it,
test:crates/farhelm-helm/src/agent_launch.rs::refusals_name_the_template_or_flag_at_fault, review

### R-4DWBD: One launch validation

Beyond R-64YSH (a CLI launch is validated like a GUI launch).

enforced_by: review

### R-WGTQK: Naming a managed checkout

Beyond R-WYPWZ (only previews search for a free name, and nothing resubmits automatically): `create_checkout_for_agent`
previews the Base name through the shared `CheckoutNameSequence` before approval. This endpoint maps Occupied to
Conflict, while helm-side conflicts such as a missing install identity refuse immediately. Other errors and the name cap
refuse too.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::template_base_checkout_names_are_previewed_before_approval_and_replayed

### R-M3MM8: The managed-checkout create's first steps

Beyond R-ND66R (an approved first attempt is reconciled before another preview or card).

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::managed_checkout_recovery_cannot_borrow_another_hosts_approval, review

### R-5TZVK: A known key and the wrapper guard

Beyond R-811C1 (the product rule for a retried checkout create with an agent-supplied prefix): the card covers the
original facts when no Allow was retained for the pending prefix.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::guarded_wrapper_checkout_retry_cards_the_retained_launch

### R-NSEAG: The card's snapshot is the one reconciled

enforced_by: review

### R-YCK9P: Recording an Allow

Beyond R-6EGPM (a prior Allow for that attempt stays valid across another interrupted retry).

enforced_by: review

### R-H12VN: Fresh dispatch after approval

Supervisor create admission compares the complete checkout fingerprint when concurrent requests reach it. It revalidates
configuration and the accepted installation, and uses `CreateOrigin::Agent`, including the dispatch-time YOLO guard and
no remembered GUI selection.

enforced_by: review

### R-18QQW: Local failures keep the key retryable

enforced_by: review

### R-W3R1G: Managed destinations in agent template writes

Beyond R-VEA30 (agents may write checkout templates).

enforced_by: review

### R-AAJ6Z: The delete guard comes from the card

Beyond R-WEFWM (deletion is held to the state its card displayed): the helm reads the target from the supervisor's
listing, builds both the card and the guard from that one row, and sends that guard with the delete.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_preserves_the_card_guard_and_checkout_notice,
test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_guard_covers_ended_tabs_live_and_unknown_states

### R-JM131: When an origin is confined

Beyond R-JGA9J (the helm decides by the session-owned host entry the request arrived on).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::confined_agents_reach_only_their_own_environment, review

### R-YS4YP: Confinement is provider-neutral

Beyond R-JGA9J (the rules are the same for every provider): a third provider inherits the rule without a branch.

enforced_by: review

### R-DH91G: Nothing else changes for confined agents

Beyond R-TQG7C (no notification, metadata or acknowledgement for the refusal).

enforced_by: review

### R-8VKYT: No bookkeeping for sandbox sessions' requests

Beyond R-DH91G: no generation bookkeeping or acknowledged connection policy either. All policy belongs to the owning
helm.

enforced_by: review

### R-YQABS: Allow is the creation confirmation

After Allow (R-VC2HW), the helm passes the approved scope and place pin directly to `start_session_environment`. The
REST route checks the shape of the user's answer and passes it to the same method, which checks the scope or current
skip authorization at admission. The route cannot supply an agent approval.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_environment_launch_runs_the_launch_task,
test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_tensorlake_launch_needs_no_second_confirmation

### R-5C6XA: YOLO for environment launches

Beyond R-9C0RS (the YOLO rule judges by the new environment's defaults): the rule needs no host row, the new row's
`yolo_without_asking` vouches for every launch, and the direct-Allow card already covers an agent-supplied wrapper.

enforced_by: review

### R-C1G84: Template encoding changes

A protocol bump, if one is needed for that encoding, is a separate change.

enforced_by: review

### R-CRWGR: Template writes refused before the card

The YOLO assertion for a command line or nonblank resume command in a template write is `--yolo` or `--no-yolo`
(R-HC4R4). An edit cannot add a command to an agent template by clearing its last agent-only setting (R-4BFBR).

Why: a template mixing agent-launch and command-launch choices could never be applied by
`farhelm_proto::launcher::apply_template`. One whose agent type does not offer its settings is usually refused there
too, so the agent hears it before the user is asked to approve it.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::template_writes_create_merge_and_delete,
test:crates/farhelm-helm/src/agent_requests.rs::a_template_edits_resume_command_needs_its_own_yolo_answer,
test:crates/farhelm-helm/src/agent_requests.rs::a_template_creates_resume_command_needs_its_own_yolo_answer,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_refuse_setting_and_clearing_the_same_field,
test:crates/farhelm-helm/src/agent_requests.rs::clearing_agent_choices_cannot_switch_a_templates_launch_kind,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_creates_report_all_bad_values_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_check_retained_fields_before_approval, review

### R-NA2KE: Template writes land on what the card showed

Beyond R-EAS4J (an approved write lands only on what the card showed): the conditional store operations
`put_launch_template_if` and `delete_launch_template_if` compare the stored template with the expected one and write in
one immediate transaction. A mismatch is refused with a message saying the template changed while this request waited,
and nothing is written. The GUI's ordinary template saves and deletes still carry no precondition (last write wins). Its
atomic rename checks only that the old name exists and the new one is free (R-HQ281).

Why: the approval covers exactly what the card showed.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_approved_template_write_lands_only_on_what_its_card_showed,
test:crates/farhelm-helm/src/store.rs::conditional_template_writes_refuse_any_other_template

### R-VAWDN: Shortcut writes are checked as one

Beyond R-M2T0G (a binding write refuses if any binding changed while its card waited, and writes all or nothing).

enforced_by: test:crates/farhelm-helm/src/store.rs::conditional_template_and_bindings_write_is_atomic,
test:crates/farhelm-helm/src/agent_requests.rs::a_shortcut_card_shows_moves_and_refuses_stale_bindings

### R-GPVEN: Host verbs resolve before the card

Beyond R-H806G (removing this machine or the asking session's own host is refused without a card): resolution uses the
creating verbs' `resolve_host`, this machine is refused with the store's own `LocalHostImmutable` refusal, and the new
alias is canonicalized with the store's `validate_alias`.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::host_remove_refuses_this_machine_and_the_asking_host_without_a_card,
review

### R-KVPYX: Host writes hold the GUI's locks

The host write lock is the one the alias, retarget and appearance routes all write under; the provisioning lock is the
one every retarget holds, and the alias route takes it first too. A remove takes it without waiting so a busy host gets
the GUI remove's prompt refusal. A test-only gate in the approval table (`HostWriteGate`, whose docs say where it stops)
lets the tests land a GUI write between the Allow and the locks.

Why: a comparison made before taking the locks would let a GUI retarget or appearance change land after the check and
then be overwritten or acted on.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_host_remove_racing_a_gui_retarget_is_refused, review

### R-JRAN7: Icon and color are written together

An alias and appearance edit is not split by another writer.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::an_icon_edit_racing_a_gui_color_change_keeps_the_color

### R-P7K6N: One answering window

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::host_add_validates_edits_and_has_one_receipted_winner

### R-8BN70: The Tailscale destination is checked twice

Beyond R-M0M1Z (a Tailscale request with an unacceptable destination is refused before any card): the parser is
`ssh::tailscale::destination_host`, run in `ParsedAgentVerb::parse` and on an Allow whose answer pairs `tailscale` with
an edited destination. The helm does not take the client's word for the edit and never reports to the agent as accepted
a pair the probe must refuse.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::host_add_tailscale_is_checked_before_the_card_and_answered_by_the_user

### R-J7ZD1: Prompts are switched off here

Beyond R-JWP00 (the product refuses agent prompts while they are turned off): flipping
`agent_requests::AGENT_PROMPTS_ENABLED` is the helm side of a re-enable.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::prompt_is_refused_before_any_card_or_supervisor_contact_while_turned_off

### R-H5FSH: The dormant path stays built

R-JPYRV, R-4WWN3, R-04TZ5 and R-VH0PT describe the dormant path that a re-enable restores.

enforced_by: review

### R-JPYRV: (Dormant) The prompt verb

The verb is `AgentVerb::Prompt`, answered by `AgentReply::Prompted`. The target is resolved before asking. The
supervisor's `PromptTarget` reply carries the current `SessionInfo` and an attachment snapshot across every terminal
belonging to that session, terminal tabs included.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::prompt_approval_binds_full_text_and_authoritative_target_facts

### R-4WWN3: (Dormant) Who knows which terminals are held

The helm's channel registry cannot answer that question.

enforced_by: review

### R-04TZ5: (Dormant) The prompt card

The peer block is the same one an initial prompt uses.

enforced_by: review

### R-VH0PT: (Dormant) After a prompt's approval

The launch-only YOLO guard does not apply because a prompt starts no agent.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::prompt_refuses_a_target_connection_replaced_during_approval
