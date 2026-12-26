+++
kind = "harness"
scope = "Custom agents: registration rules, always YOLO, model/effort literals, public contract page and changelog rule, report-conversation reporter and ancestry admission"
+++

# Custom agents

Programs the user registers as agents, and the public contract they integrate through. The contract page
(`website/src/content/docs/docs/agents/custom-agent-contract.md`) is itself a binding external contract: its text is
what custom integrations are written against.

## Summary

**Registration**

- R-X0YPF: Settings → **Custom agents** registers a user program for every host and environment of this helm, with an
  ID, a display name, one executable and switches for resumption and reporting. **Supports session resumption** starts
  unchecked. Its permanent help explains why Agent tab sessions need it to restart and Command tab sessions don't.
- R-8TTK1: A custom agent ID is lowercase letters or digits with internal hyphens, at most 32 characters, not a built-in
  harness name or reserved word, and never changes; one saved before its word became built-in is the exception in
  detail.
- R-VAHF4: A custom agent's command is a name on `PATH`, an absolute path or a path under ~/, without arguments or
  placeholders.

**Launching**

- R-DG1QC: Registered agents appear in the launcher's **Custom** group, searchable by display name and ID.
- R-MNKMN: Custom agents can use wrappers and templates, accept literal model and effort values up to 256 bytes from
  `[a-z0-9_-]`, and always count as YOLO.
- R-CER3K: Custom agents use screen activity for Running and Idle and have no initial prompt.
- R-XR5J9: The Command tab can declare a registered agent or generic **Custom**; the declaration counts as YOLO and
  supplies the YOLO answer for its command in the app and the CLI.
- R-ZKT83: A template that declares Custom cannot save an explicit No as its YOLO answer.
- R-H4WEE: Existing launches keep their commands and capabilities when a registration changes; Restart with recompiles
  using the current registration. For a deleted registration it names the exact required ID, escaped per R-07RYQ, and
  explains that Agent tab sessions require **Supports session resumption**.
- R-RJFDG: The session list shows a custom agent's current display name, falling back to the saved ID when the
  registration is deleted.

**The public contract**

- R-3QHX9: The custom-agent contract page defines the flags and reporter behavior for custom agents and has no stability
  guarantee yet.
- R-B7AM8: Every change to the public custom-agent contract updates the contract page and its **Contract changelog** in
  the same change.
- R-EQ1X3: `farhelm custom-agent spec` prints the custom-agent contract offline.

**Conversation reporting and Restart**

- R-BGB8Z: Custom agents report their conversation explicitly with `farhelm custom-agent report-conversation --id <ID>`.
- R-6GZAH: The custom-agent reporter stays silent and exits successfully even when it cannot write a report; only a lone
  `--help` or `-h` prints help.
- R-QFMDE: Valid custom-agent reports can be recorded while the supervisor is down.
- R-8FZZA: Custom-agent admission checks the current launch and process ancestry so a nested agent cannot replace its
  parent's capture; a recorded ancestor can correct a child-first selection with one notice per launch.
- R-1N9V1: A custom agent's plain Restart needs both a recorded conversation and a saved resume command.
- R-BHV21: A custom agent's named Restart with keeps the old capture until a report from the new launch replaces it, and
  clears it in the relaunch when the new launch has reporting disabled.

## Rules

### R-X0YPF: Registering a custom agent

Each registration has a stable ID, an editable display name, one executable name or path, and separate switches for
session resumption and for reporting. Only the user turns on **Supports session resumption**, even when adding a deleted
registration back. The help beside it always explains that sessions started from the Agent tab require it to restart and
that Command tab sessions use their own resume command.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::creating_and_deleting_a_custom_agent_follows_the_catalog,
test:crates/farhelm-helm/src/custom_agents.rs::the_catalog_keeps_registration_ids_stable

### R-8TTK1: Custom agent IDs

Saving an edit keeps the ID.

A registration saved before its ID became a built-in agent type's word keeps loading, launching from the app and being
editable; `--agent` with that word then names the built-in type, and the agents listing shows both.

enforced_by: test:crates/farhelm-proto/src/custom_agents.rs::custom_ids_exclude_existing_cli_choices,
test:crates/farhelm-helm/src/custom_agents.rs::the_catalog_keeps_registration_ids_stable,
test:crates/farhelm-supervisor/src/store.rs::a_custom_agent_row_whose_id_became_a_built_in_word_still_loads,
test:crates/farhelm-helm/src/custom_agents.rs::a_registration_whose_id_became_a_built_in_word_stays_editable, review

### R-VAHF4: The registered command

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::custom_agent_resolves_home_relative_command_with_and_without_a_wrapper,
review

### R-DG1QC: The launcher's Custom group

enforced_by: test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::custom_agent_search_matches_id_and_display_name

### R-MNKMN: Custom agent choices

The wrapper prefix is the ordinary one.

enforced_by: test:crates/farhelm-proto/src/custom_agents.rs::custom_model_and_effort_are_bounded_literals,
test:crates/farhelm-helm/src/launches.rs::custom_agent_compiler_pins_the_wrapper_contract,
test:crates/farhelm-helm/src/agent_launch.rs::custom_agent_choices_follow_template_and_command_rules

### R-CER3K: Status and initial prompts

enforced_by: review

### R-XR5J9: Declaring a custom agent in a Command launch

Either declaration carries its own command, optional resume command and reporting behavior. A later built-in or
undeclared command still uses the explicit YOLO answer the user or a template set, combined as R-GGHZ4 says.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::custom_escalation_marks_yolo_until_a_template_switches_registrations,
test:crates/farhelm-helm/src/agent_launch.rs::custom_agent_choices_follow_template_and_command_rules,
test:crates/farhelm-proto/src/launcher.rs::template_custom_declaration_only_drops_an_answer_with_a_new_line,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::generic_custom_command_template_clears_an_old_registration,
review

### R-ZKT83: No explicit No for Custom templates

enforced_by: review

### R-H4WEE: Registration changes and existing launches

Wherever Restart with… explains a deleted registration, including in the Restart menu, it names the exact ID the session
needs, escaped per R-07RYQ. For sessions started from the Agent tab it explains that **Supports session resumption**
must be on. Command tab sessions still need the registration they declared, but use their own resume command regardless
of that switch (R-XR5J9).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_deleted_agents_id_is_escaped_everywhere_restart_with_explains_it,
test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_deleted_agents_restart_menu_names_the_escaped_id, review

### R-RJFDG: The name in the session list

enforced_by: review

### R-3QHX9: The contract page

The page is `website/src/content/docs/docs/agents/custom-agent-contract.md`.

enforced_by: test:crates/farhelm/src/main.rs::custom_agent_spec_keeps_the_contract_and_omits_site_markup, review

### R-B7AM8: The contract changelog moves with the contract

Keep `website/src/content/docs/docs/agents/custom-agent-contract.md` and its **Contract changelog** in step with every
contract change: the change to the contract, the page and the changelog entry land together.

enforced_by: review

### R-EQ1X3: The contract offline

The command prints the same contract as the page, change history included, without network access.

enforced_by: test:crates/farhelm/src/main.rs::custom_agent_spec_keeps_the_contract_and_omits_site_markup

### R-BGB8Z: The custom-agent reporter

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::custom_agent_report_is_silent_and_preserves_the_last_valid_id,
test:crates/farhelm-proto/src/conversation.rs::named_conversation_ids_keep_the_custom_agent_contract

### R-6GZAH: The reporter is silent

A lone `--help` or `-h` is something a person types and no wrapper sends.

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::custom_agent_report_is_silent_and_preserves_the_last_valid_id, review

### R-QFMDE: Reports while the supervisor is down

enforced_by: review

### R-8FZZA: Custom-agent admission

If a nested process reports first, a recorded ancestor can correct the selection and post a correction notice once per
launch.

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::custom_agent_positional_report_corrects_to_the_parent_and_restarts_it

### R-1N9V1: Plain Restart for a custom agent

enforced_by: review

### R-BHV21: Named Restart with for a custom agent

enforced_by: review
