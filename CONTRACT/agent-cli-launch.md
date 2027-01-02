+++
kind = "area"
scope = "Agent create/replace/spawn launch flags, template application, --gh naming, idempotent retry matching, initial prompt flags, agent template writes, agent host add/edit/remove requests"
+++

# Agent CLI: launches, templates and hosts

This part is what an agent can ask for through `farhelm agent create`, `farhelm spawn`, `farhelm agent clone`,
`farhelm agent replace`, the `farhelm agent template` verbs and the `farhelm agent host` verbs: which flags they take,
how templates and flags combine, how a retry under an idempotency key is matched, what an initial prompt does, and how
template and host changes reach the user for approval. How agents ask and are approved in general is the agent-cli-core
and agent-cli-approvals parts; the GUI launcher's own rules are the launcher parts.

## Summary

**Launch flags**

- R-M69AZ: `agent create`, `agent replace` and `spawn` take the launcher's fields as flags (`--template` repeatable,
  `--agent`, `--model`, `--effort`, `--permissions`, `--wrapper`; details in detail).
- R-T0VGE: `--command` makes a command launch, optionally with `--agent <type>` as declared type and `--resume-command`
  to opt into Resume.
- R-YHNGN: A command launch refuses a directly integrated agent type as its declared agent
  (`--command ... --agent antigravity-acp`), as it refuses the shells (R-8TXJ4); such an agent runs only as an agent
  launch.
- R-QWGG7: For agent requests for Claude (Farhelm), require an ordinary local or SSH host running Linux x86-64 or macOS
  on Apple silicon, current helm consent and folder trust before asking and again before acting, including a retained
  launch that can still start. Approval grants none of these. See detail for refusals.
- R-3R2PJ: For a command launch, a custom agent declaration supplies the YOLO answer; otherwise `--yolo`, `--no-yolo` or
  a template does.
- R-HVVWM: Templates apply first, in order, then the other flags act as further edits.
- R-64YSH: CLI launches are validated by the same rules as GUI launches. A refused flag or template is named in
  command-line terms, a template together with its field. Checks on the assembled launch keep the shared field names.
  Remembered GUI defaults never fill a gap.
- R-RWJSJ: A verb-required flag (`--cwd`, target host) may be omitted when an applied template sets it; an explicit flag
  wins except that a separate `--host` is refused when the templates in order end on a sandbox or container. Tell the
  agent to check `farhelm agent sessions` if an earlier attempt might have succeeded, then omit `--host` and
  `--idempotency-key` to create there.
- R-4FDET: `spawn` refuses a template that sets a host, because spawn targets its own host.
- R-D5BQ2: `--inherit-agent` is exclusive with every launch flag.
- R-N1E3P: `--trust` is not accepted for create, spawn, replace or template writes; workspace trust follows the
  destination policy.
- R-P4V7C: A repeated flag (other than `--template`) or a contradictory one (`--yolo` with `--no-yolo`) is refused, not
  resolved by order.
- R-BA5NJ: Removed selectors (`--profile`, `--profile-id`, `agent restart --mode`) are refused naming their replacement.
  `--agent cursor` and `--agent grok` are refused with a remedy even for agents taught the old choices. For Grok Build
  2.x use `--agent grok-build`. An unknown `--agent` lists the agent types.
- R-CYK8Y: A known model ID with a single owner supplies the agent type when none is chosen (current and older catalog
  models); a variant borrowing another agent type's catalog is not an owner (detail).
- R-4R0NA: `--agent` accepts a registered custom agent's ID (except one a built-in type's word took over, R-8TTK1); a
  command launch may declare `--agent custom` without a registration.
- R-HQ0R3: `agent create` and ordinary `spawn` take `--conversation <ID>` for a one-time named start; commands, managed
  checkouts, Claude (Farhelm) and inherited spawns refuse it. Codex (Farhelm) requires a current root capture in this
  folder on the destination host and a goal check, even when a template supplies the launch (R-93YG7, R-D5TWK).
- R-1T5YZ: For a registered custom agent, the same `--resume <ID>` contract applies to a `--conversation` start and to
  Restart.

**Managed checkouts and session names**

- R-MENHR: `agent create` takes `--gh`/`--github <owner/repo>` (exclusive with `--cwd`) or a checkout template, with the
  launcher's checkout rules and naming.
- R-PM10G: A template base name uses the literal title when free, else `-2` through `-50` like the launcher; the card
  shows the resolved title and directory.
- R-2G3Q7: Fixed template names and `--title` stay exact: a taken or over-long name is refused without a suffix; invalid
  or over-long base-name candidates are refused too.
- R-WYPWZ: Only previews search for a free name; a create that loses its approved directory reports the conflict and
  never resubmits automatically.
- R-MA7AJ: `spawn` never creates a managed checkout. It refuses a checkout destination that remains after applying
  templates in order and then flags. A later template or `--cwd` may supply an existing folder instead. Any template
  setting a host, sandbox or container is still refused. For an ordinary source, `agent clone` uses an existing folder
  on the destination host, defaulting to the source path (R-06X43). Sandbox and container sources follow R-PQX7A.

**Retries under an idempotency key**

- R-9XRNS: While its retry record is retained, a keyed retry is matched by the request as sent (key, host, templates,
  flags and more). Current YOLO and Claude launch rules can refuse it (R-ND66R, R-WS66A, R-QWGG7). Inherited spawns
  compare differently (R-3VCPS).
- R-WAKXR: A keyed retry that no longer resolves (template gone or refused, unconnected host, clone source gone,
  unreachable or legacy) is refused, never a second session.
- R-H61H7: The same key with a different request is refused as key reuse, including a template destination switched
  between folder and checkout.
- R-ND66R: For managed-checkout creates, an approved first attempt is reconciled before any new preview or card; the
  YOLO rule still checks today's launch.
- R-WS66A: For other keyed creates, the approval card and agent YOLO rule judge by what the request resolves to now; a
  changed launch, folder or title after an interrupted first attempt is refused (exception: R-3VCPS).
- R-3VCPS: A keyed `spawn --inherit-agent` retry is compared by its inherited launch after trust normalization, so a
  Settings change can refuse the key.
- R-1ZFG0: A keyed `agent create` on a fleet host requires `--host`; without it the helm refuses the create.
- R-NZY6Z: If a host name comes to mean another machine between attempt and retry, the keyed retry creates a second
  session there (accepted).

**Replace and Clone**

- R-NSDWM: With a launch flag other than `--prompt` or `--prompt-file`, or with `--template`, agent replace resolves the
  whole new launch as `agent create` does and keeps none of the old launch. Otherwise it copies the stored launch,
  changing only workspace trust (destination policy). See detail for refusals before approval involving retired
  sessions, uncopyable launches, unsupported first messages or changed folders, and for older sessions without a
  recorded directory. Host, folder and checkout stay. Check the session folder and every template folder, even one
  overridden later, under one host read deadline. A nonempty literal match ignoring trailing slashes needs no extra
  lookup. Otherwise the host must resolve the same verified folder. Keep the host's reason if resolution fails. Outside
  a session-owned sandbox or container a template may repeat the host. Refuse another host, an empty, different or
  unresolvable folder, or any repository or recipe. The title stays unless `--title` or a template sets it.
- R-P3M2C: `agent clone` refuses a source from before launch kinds or one that selected or declared Cursor or old Grok
  (`grok`), with a remedy. Otherwise it copies the selected source's stored launch, changing only workspace trust
  (destination policy). Name the source explicitly, and the destination host too for an ordinary source. For an
  environment source R-PQX7A applies.
- R-FE9CH: Clone does no cross-host translation: the copied command may name a missing binary, another build, or one
  with different flags (accepted).

**Initial prompts**

- R-CJ1T5: `agent create`, `agent replace`, ordinary `spawn` and `agent template create` and `edit` take either
  `--prompt` or `--prompt-file` for the same prompt field. A lone `-` for `--prompt-file` reads stdin. On Unix the CLI
  uses the exact local path even for a non-UTF-8 name (R-039HR). File and stdin text must be UTF-8. The hidden
  `agent prompt` parser shares this file handling and the command stays disabled.
- R-HTJXG: An initial prompt shares the 64 KiB launch budget, allows newline and tab, and refuses other control
  characters; a `--prompt-file` must fit that budget as read, and its Windows (`\r\n`) and bare `\r` line endings then
  become `\n` before the control-character check.
- R-EA1D2: An initial prompt is sent once at creation and kept out of the stored launch: Restart, Clone, Replace and
  recent setups never resend it; templates supply theirs each create. The desktop can keep a failed start's first
  message in memory for copying only (R-P62NG).
- R-83CE3: Command launches and inherited spawns refuse prompt flags.
- R-26DT9: Initial prompts work for Claude, Claude (Farhelm), Antigravity (TUI), Antigravity (Farhelm), Codex, Codex
  (Farhelm), Grok, Muse, OMP and OpenCode. Goose, Pi and custom agents refuse them (Muse limit in detail).
- R-2Q33Z: A create's, replace's or template's approval card shows the full escaped prompt in a scrollable block, and a
  launch or replacement that sends one says so in its heading.
- R-1K3Z6: Prompt-bearing create cards, Replace cards and template cards use a kind or fields an older UI cannot decode,
  so it cannot approve an unseen prompt.
- R-452P4: A completed keyed create replays even if its template's prompt changed; an interrupted ordinary agent create
  refuses a changed prompt.

**Agent template writes**

- R-XNJQT: Agents can write launch templates, but only behind the same approval card as other acting verbs.
- R-62JFN: `agent template create` sets the fields given (destination, title, title kind, host, launch flags but
  `--template`); `--host` is stored as that host's install.
- R-43G42: Template create stores the agent kind for any agent choice and the command kind for command choices;
  host/destination/name alone don't set a kind.
- R-FVC4K: `agent template edit` changes only the fields given or cleared (R-WVMVV), apart from save-time normalization
  such as trimming a retained model ID (R-V8RAK). A new name kind defaults to base and changes only as given. A kind
  without a name is refused.
- R-WVMVV: An agent's template edit can remove only the model, effort, permissions and initial prompt, each with its own
  `--clear-` flag. For other fields, direct the user to edit the existing template in Templates. The agent cannot
  recover command text from its listing.
- R-D3VJ6: An agent's template write that fails the save checks (R-V8RAK) is refused before any approval card, naming
  every failing field and how to fix or clear it.
- R-4BFBR: Refuse an agent edit that switches between agent and command launch, judging the saved kind before any clears
  and inferring it when absent. To add a start or resume command where the saved choices imply an agent and hold no
  command, tell the caller to delete and recreate the template. Otherwise direct the user to edit it in Templates.
- R-HC4R4: A command line or a nonblank resume command in a template write needs `--yolo` or `--no-yolo` with it.
- R-VEA30: Agent template writes may set a managed checkout destination, with the same repository spellings as create.
- R-2AB7P: Template create and edit take `--quick-launch` and `--key DIGIT` (edit also the `--no-…` forms); assigning
  moves the binding, and clearing one not held is refused.
- R-FQ8HD: ⚡ requires the template to choose an agent or a nonblank command after the write; a number key has no such
  requirement.
- R-EAS4J: An agent's template write or delete lands only on the template its card showed. A change while waiting
  refuses it (unlike ordinary GUI saves and deletes, which are last-write-wins).
- R-M2T0G: A write changing ⚡ or a key is refused if the mark or any number-key binding changed while its card waited;
  template and bindings commit together.
- R-XXCZZ: Template deletion clears the template's bindings through the shared delete path.
- R-D3JF5: An agent-launch template that chooses Custom needs a registration ID to hold ⚡ after a write.

**Agent host requests**

- R-M0M1Z: `agent host add` asks to add an SSH host (optionally as a Tailscale host); a Tailscale request with an
  unacceptable destination is refused before any card.
- R-P4Z9C: A host-add request shows its card without opening a dialog or moving focus on arrival (keyboard focus already
  on a card may move on to it, R-613A0). The card's action opens the prefilled Add host dialog, labelled with the asker,
  with **Tailscale host** checked when the agent asked for it; the card lists **Tailscale host: Yes** only then.
- R-G4PW5: A host-add request never opens the dialog by itself, opening it is not approval, and an existing draft or
  modal is kept; while another dialog is open or host work is in flight, the card's action is refused with a reason that
  clears once that dialog closes, that other waiting request finishes, or the host change ends (for another waiting
  request's dialog, to finish it, since closing it denies that request), but while the request's own dialog is open it
  does nothing.
- R-DJJX6: The dialog spells out what Add approves; Add answers Allow with the dialog's current values; Cancel, close
  and Escape answer Deny.
- R-B5TAA: An Allow pairing Tailscale with an unacceptable destination is refused and the request keeps waiting.
- R-BMVF5: Only an accepted Allow starts the ordinary discovery-first add with the edited values and usual refusals; a
  late or refused answer starts nothing.
- R-5VGK6: `agent host add` reports the approved destination (and Tailscale choice, which may differ) as accepted as
  soon as the user answers, not after discovery or installation.
- R-V2D3B: Accepted is not installed: the add may still fail or need setup; the hosts listing says whether each host is
  a Tailscale host (the table's last column, JSON).
- R-K4QZE: An agent host add always shows the setup confirmation when installation is needed, whatever the setup
  preference says.
- R-GAN9M: Cancel after an accepted agent host add is ordinary add cancellation and sends no further approval answer.
- R-RFQ34: `agent host edit` changes only a host's alias, icon and color, never its permissions or destination.
- R-ZXC3S: `agent host remove` forgets a host exactly as the GUI's remove; `<host>` is the listing's display name,
  resolved like `--host`.
- R-P0GA9: Agent host add, edit and remove always need the user's own Allow: commands-without-asking never covers them
  and there is no Always allow.
- R-PQVVZ: A host edit card shows each changed field old and new; an edit that changes nothing is refused without a
  card.
- R-H5QRN: A host remove card repeats the GUI remove dialog's own words.
- R-H806G: Agent removal of this machine or of the asking session's own host is refused without a card.
- R-1CX33: On Allow, host edit and remove write through the same routes as the GUI's settings dialog and remove, with
  their refusals.
- R-4H358: A host edit or remove is refused if the host was retargeted while its card waited (even just after Allow). An
  edit is also refused if a field its card shows changing was changed in the GUI meanwhile; a removal compares only the
  destination.

## Rules

### R-M69AZ: Launch flags

`--template <name>` applies a template by its exact name and may be repeated to apply several in order. `--agent <type>`
sets the agent type; `--model`, `--effort`, `--permissions` and `--wrapper` set an agent launch's choices. `--wrapper`
is one shell-style command line split into raw prefix words with quotes and escapes retained, interpreted by Bash, with
no placeholders.

Replace takes none that choose a destination.

enforced_by: test:crates/farhelm/src/main.rs::launch_flags_become_the_launcher_edits,
test:crates/farhelm/src/main.rs::wrapper_flag_is_a_shared_launch_edit,
test:crates/farhelm/tests/agent_cli.rs::create_sends_every_flag_and_prints_only_the_new_id_on_stdout

### R-T0VGE: Command launches

enforced_by: review

### R-YHNGN: Command launches cannot declare a directly integrated agent

A declared agent type promises that type's integration for the user's command, and a directly integrated agent's
integration is its protocol, which Farhelm cannot speak to whatever an arbitrary command line starts. The create and a
template declaring it on a command launch refuse it.

enforced_by: test:crates/farhelm-proto/src/session_launch.rs::command_launches_refuse_direct_agents,
test:crates/farhelm-proto/src/launcher.rs::a_command_template_cannot_declare_a_direct_agent

### R-QWGG7: Claude (Farhelm) needs the user's settings on the destination

Use `--agent claude-direct` to choose the pane. Check the resolved launch even when the choice comes from a template,
Clone, an inherited spawn or a saved session. Refuse recipes, containers and persistent sandboxes before asking for
approval. Require platform support from the connected destination (R-MGFDA). Check both switches in Settings → Agents →
Claude Code (R-VMD4Q, R-83Q6H) before asking and again before acting, including after Allow and before stopping a
session. Name the missing setting. Report a read failure separately. Never offer to enable either switch on the card.

On a keyed retry check the original launch too if it can still start. A change can prevent that start but cannot add
trust to the approved launch. Keep the original checkout snapshot and never launch twice (R-ND66R).

enforced_by: test:crates/farhelm-helm/src/launches.rs::claude_admission_rechecks_both_switches,
test:crates/farhelm-helm/src/agent_requests.rs::claude_create_checks_policy_before_and_after_approval,
test:crates/farhelm-helm/src/agent_requests.rs::claude_cards_refuse_a_launch_resolved_without_trust,
test:crates/farhelm-helm/src/agent_requests.rs::claude_restart_checks_policy_before_and_after_approval,
test:crates/farhelm-helm/src/agent_requests.rs::claude_restart_requires_destination_support_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::checkout_recovery_rechecks_claude_trust_after_wrapper_approval,
test:crates/farhelm/src/agent_instructions.rs::claude_launch_help_distinguishes_restart_from_a_named_start, review

### R-3R2PJ: Where the YOLO answer comes from

enforced_by: test:crates/farhelm-helm/src/agent_launch.rs::custom_agent_choices_follow_template_and_command_rules,
review

### R-HVVWM: Templates first, then flags

So `--template my-codex --model gpt-6-luna` is `my-codex` with a different model.

enforced_by: test:crates/farhelm-helm/src/agent_launch.rs::flags_edit_the_templates_result_and_win_over_it,
test:crates/farhelm-helm/src/agent_launch.rs::placement_templates_stack_and_the_last_one_decides

### R-64YSH: Validated like a GUI launch

The checks and the field at fault are the same as in the app (R-AZKKN). Where the two surfaces spell agent types,
permissions, or remedies differently, the command line uses its flags and the values they accept, and a launch refusal
never points to a tab. Reasons shared verbatim (such as a retired agent type's) keep their shared wording.

The same templates can therefore launch differently from the CLI than from a GUI that preselected a remembered
permission.

enforced_by:
test:crates/farhelm-helm/src/agent_launch.rs::a_launch_without_its_required_fields_is_refused_naming_the_flag,
test:crates/farhelm-helm/src/agent_launch.rs::refusals_name_the_template_or_flag_at_fault, review

### R-RWJSJ: Templates may supply required flags

If an earlier attempt might have succeeded, tell the agent to check `farhelm agent sessions` before trying again. A new
sandbox or container cannot use the key that an ordinary host would keep (R-V8Z4G, R-KEW1Q).

An explicit `--yolo` or `--no-yolo` replaces the templates' answer and speaks for every command line of the resulting
launch, a template's included. A custom agent declaration still refuses `--no-yolo`. A `--command` or nonblank
`--resume-command` given without either flag drops a template's "not YOLO" (R-GGHZ4). The launch is then refused naming
both flags, unless a custom agent declaration supplies the answer (R-3R2PJ).

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_template_supplies_the_launch_folder_title_and_host,
test:crates/farhelm-helm/src/agent_requests.rs::a_host_flag_cannot_bypass_a_recipe_template,
test:crates/farhelm-helm/src/agent_requests.rs::an_explicit_host_wins_over_a_templates_host,
test:crates/farhelm-helm/src/agent_launch.rs::stacked_command_templates_need_an_answer_for_every_command_line

### R-4FDET: Spawn keeps its own host

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_spawn_creates_on_its_own_host, review

### R-D5BQ2: Inherited spawns take no launch flags

enforced_by: test:crates/farhelm/src/main.rs::spawn_requires_inherit_agent_or_a_launch_flag, review

### R-N1E3P: No per-launch trust flag

enforced_by: test:crates/farhelm/src/main.rs::launch_and_template_commands_reject_per_launch_trust, review

### R-P4V7C: Repeated or contradictory flags

enforced_by: test:crates/farhelm/src/main.rs::contradicting_or_repeated_launch_flags_are_refused

### R-BA5NJ: Removed selectors and unknown agent types

enforced_by: test:crates/farhelm/src/main.rs::removed_profile_selectors_are_refused_by_name,
test:crates/farhelm/src/main.rs::agent_restart_refuses_the_removed_mode_flag_by_name,
test:crates/farhelm/src/main.rs::an_unknown_launch_choice_lists_the_choices,
test:crates/farhelm-proto/src/launch.rs::refusals_of_retired_agents_leave_the_flag_to_the_command_line,
test:crates/farhelm-helm/src/agent_launch.rs::a_retired_agent_flag_is_refused_with_the_option_to_use_instead,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::grok_generations_survive_adoption_without_permitting_old_launches,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::retired_cursor_sessions_survive_adoption_without_permitting_new_launches

### R-CYK8Y: A model can choose the agent type

The model ID may come from a template or `--model`. Antigravity (Farhelm) offers Antigravity (TUI)'s catalog without
owning it, so `--model gemini-4-neon` alone still picks Antigravity (TUI) (R-GXK7M). Likewise a model owned by Codex
alone selects terminal Codex. Use `--agent codex-direct` to choose Codex (Farhelm) explicitly (R-JQ5EK). Claude
(Farhelm) borrows terminal Claude's models. A Claude model alone still selects terminal Claude (R-01MKA).

enforced_by: test:crates/farhelm-proto/src/launcher.rs::a_direct_variant_shares_its_drivers_models_without_owning_them,
review

### R-4R0NA: Custom agents in `--agent`

enforced_by: test:crates/farhelm-helm/src/agent_launch.rs::custom_agent_choices_follow_template_and_command_rules,
review

### R-HQ0R3: A named conversation start

The start is with an agent that can resume a named conversation; R-C7SQB says the selector is never a captured identity.
Claude (Farhelm) can resume only its own captured conversation through Restart. Clone starts a new conversation.

For Codex (Farhelm), the ID must already be captured on the destination host in this folder (R-93YG7). Apply the same
goal check to both verbs, including when a template supplied the launch (R-D5TWK, R-PQBQ7).

enforced_by: test:crates/farhelm-proto/src/launch.rs::claude_direct_has_its_own_launch_word, review

### R-1T5YZ: Custom agents resume the same way

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::a_custom_named_start_uses_the_catalog_and_restarts_after_removal

### R-MENHR: Managed checkouts from the CLI

The checkout uses the launcher's checkout root, post-clone command, repository spellings, naming and refusals:
`--gh acme/web --title "Fix parser"` creates `web-fix-parser`, and without a title it chooses the next free `web-N`.

enforced_by: test:crates/farhelm/src/main.rs::managed_checkout_flags_are_scoped_to_create_and_template_writes, review

### R-PM10G: Base names

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::template_base_checkout_names_are_previewed_before_approval_and_replayed

### R-2G3Q7: Exact names

A taken or over-long title-derived name is refused without a suffix.

enforced_by:
test:crates/farhelm-helm/src/agent_launch.rs::template_name_kinds_survive_resolution_but_request_titles_are_fixed,
review

### R-WYPWZ: Only previews search

Keyed recovery precedes any new name preview.

enforced_by: review

### R-MA7AJ: No fresh checkouts for spawn or for clone from an ordinary host

enforced_by: test:crates/farhelm-helm/src/agent_launch.rs::spawn_accepts_a_folder_override_without_relaxing_placement,
test:crates/farhelm-helm/src/agent_launch.rs::refusals_name_the_template_or_flag_at_fault, review

### R-9XRNS: A keyed retry is matched as sent

Retrying `farhelm agent create` or `farhelm spawn` with the same key, host, template names, flags and spawn placement,
or `farhelm agent clone` with the same key, source, host and `--cwd`/`--title` overrides (an override given counts as
different from one left out), returns the first attempt's session, or the refusal its host recorded. That holds even if
a template it names or the clone's source was edited in between, for as long as the request still names something the
helm can resolve: a clone retried after its source's launch, folder or title changed replays the first copy.

The agent YOLO rule still checks what the retry resolves to now and can refuse it (R-ND66R, R-WS66A). A keyed
`farhelm spawn --inherit-agent` retry is compared by its inherited launch instead (R-3VCPS).

An ordinary retry must pass today's Claude (Farhelm) launch checks (R-QWGG7) before the host looks up the key. The helm
can therefore refuse even when the original session exists. This leaves the host's record intact. Once eligible, repeat
the same request with the same key. A settled managed checkout still returns under R-ND66R.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::agent_request_digests_follow_the_request_as_sent,
test:crates/farhelm-helm/src/agent_requests.rs::claude_retry_preserves_identity_across_revocation,
test:crates/farhelm-helm/src/agent_requests.rs::a_keyed_create_sends_its_request_digest_across_a_template_edit,
test:crates/farhelm-helm/src/agent_requests.rs::a_keyed_clone_sends_its_request_digest_across_a_source_change

### R-WAKXR: A retry that no longer resolves

A template can stop resolving because it was deleted, edited into something the CLI refuses or left unchanged when its
agent type was retired.

enforced_by: review

### R-H61H7: Key reuse

A template that flips between a folder and a managed checkout meets an incompatible reservation and is refused as key
reuse.

enforced_by: test:crates/farhelm/tests/e2e/create_idempotency.rs::a_key_reused_for_a_different_request_is_refused,
review

### R-ND66R: Managed-checkout retries reconcile first

Reconciling includes the first attempt's interrupted start.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::managed_checkout_recovery_cannot_borrow_another_hosts_approval, review

### R-WS66A: Other keyed creates are judged afresh

The approval card and the agent YOLO rule judge a keyed retry by what its request resolves to now. So a retry whose
templates changed into a launch the host's YOLO rule refuses is refused even where a replay would have been harmless,
and a retry whose first attempt was interrupted before its session started is refused, rather than started with what the
first attempt resolved to, when its launch, folder or title differs.

enforced_by: review

### R-3VCPS: Inherited spawn retries

enforced_by: review

### R-1ZFG0: Keyed creates name their host

Why: the key's record lives only on the host the first attempt reached, and a host taken from a template could change
between an attempt and its retry.

enforced_by: review

### R-NZY6Z: A host name that changes machine

Accepted gap: hosts may be renamed or reassigned between an attempt and its retry; the retry is then a new create on the
machine the name now reaches, with every check a fresh create gets.

enforced_by: review

### R-NSDWM: When Replace copies the launch

When the agent describes a launch, an omitted permission is the new agent's default, which can differ from the old
session's in either direction, and an omitted wrapper prefix is dropped. `--title` isn't a launch flag. A first message
that the copied launch can't take is refused before the card (R-83CE3, R-26DT9). A request to copy a session whose
stored launch can't be reused (from before launch kinds, Cursor or old Grok) is refused before any card, pointing at the
launch flags; a retired containerized session is refused either way. So is a copied Grok Build launch with `--cwd` in
its saved Custom flags if the copy would grant trust (R-QTED7). A copied wrapper prefix counts as the agent's own
(R-H87KX). A folder that no longer resolves to the old session's recorded directory is refused before the card
(R-FEC0R). A session with no recorded directory uses what its folder resolves to now.

Check every template's folder, even when a later template sets one. Refuse an empty path. A literal match ignoring
trailing slashes needs no extra lookup. Otherwise the target host must resolve the path to the session's verified
canonical folder, expanding `~` and following symlinks (R-A9P49, R-FEC0R). All folder checks share one host read
deadline. If the host can't resolve a folder, keep its reason in the refusal. The desktop app's Replace with… and
Restart with… forms still compare paths literally (R-JCMPE).

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_requires_launch_flags_for_an_uncopyable_source,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_refuses_unsupported_prompts_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_checks_templates_against_the_source,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_accepts_template_aliases,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_checks_every_template_folder,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_preserves_template_folder_errors,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_folder_checks_share_one_deadline,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_template_transport_failures_are_read_only,
test:crates/farhelm-helm/src/agent_requests.rs::replace_permissions_match_the_card_and_stored_launch,
test:crates/farhelm-helm/src/agent_requests.rs::agent_replace_checks_the_saved_directory_before_approval, review

### R-P3M2C: Clone copies the stored launch

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::clone_sends_the_source_launch_verbatim,
test:crates/farhelm-helm/src/agent_requests.rs::clone_of_a_legacy_source_is_refused_with_a_remedy,
test:crates/farhelm-helm/src/agent_requests.rs::agent_clone_normalizes_trust_for_the_target_before_dispatch,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::grok_generations_survive_adoption_without_permitting_old_launches,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::retired_cursor_sessions_survive_adoption_without_permitting_new_launches

### R-FE9CH: Clone does not translate between hosts

Accepted: clone copies the launch without cross-host translation, so a command written for one machine may name a binary
that is absent, a different build, or one that takes different flags on another.

enforced_by: review

### R-CJ1T5: Prompt flags

`--prompt TEXT` and `--prompt-file PATH` are mutually exclusive, and `--prompt-file -` reads the text from stdin. Only
the text goes into the request. A file error may show the name with undecodable bytes replaced.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::create_initial_prompt_reads_literal_file_and_stdin_text,
test:crates/farhelm/src/main.rs::prompt_files_are_read_after_the_command_line_parses,
test:crates/farhelm/tests/agent_cli.rs::prompt_refuses_invalid_literal_and_file_contents_before_dialing,
test:crates/farhelm-proto/src/launcher.rs::initial_prompt_templates_roundtrip_and_preserve_application_rules, review

### R-HTJXG: The prompt's limits

The CLI reads at most one launch budget of UTF-8 text, counted in the bytes read. For `--prompt-file` (including `-` for
stdin), it then converts `\r\n` and bare `\r` line endings to `\n` before checking control characters, so files saved
with Windows line endings work. Inline `--prompt` values and wire validation keep refusing `\r` as a control character.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::initial_prompt_flags_refuse_controls_conflicts_and_oversized_files,
test:crates/farhelm/tests/agent_cli.rs::create_initial_prompt_reads_literal_file_and_stdin_text,
test:crates/farhelm/src/main.rs::prompt_files_are_read_after_the_command_line_parses

### R-EA1D2: A prompt is sent once

It is sent at creation, including for a managed checkout, and stays separate from the stored launch: as literal
command-line data, or for a directly integrated agent as the session's first protocol turn (R-JE2Q9). The desktop
recovery copy never enters another launch.

enforced_by:
test:crates/farhelm-helm/src/agent_launch.rs::initial_prompt_resolution_is_transient_and_explicit_flags_win, review

### R-83CE3: Where prompt flags are refused

enforced_by: review

### R-26DT9: Which agents take an initial prompt

Claude (Farhelm) takes the literal message over the protocol after launch checks. The command never contains it.

Muse refuses a named conversation together with a prompt. Codex (Farhelm) takes its initial prompt over the protocol,
including on a named start subject to the capture and goal checks (R-93YG7, R-D5TWK).

enforced_by: test:crates/farhelm-proto/src/launch.rs::initial_prompt_arguments_preserve_literal_text_for_each_harness,
review

### R-2Q33Z: The card shows the whole prompt

Every prompt-bearing card (a launch, a replacement or a template with a prompt) renders the full message escaped in a
scrollable multiline block. The heading of a launch or replacement that sends a first message says that it does, on the
card and in the waiting list. A template's heading doesn't, since saving it sends nothing. A message further down the
card is announced by the line above the answers (`CONTRACT/agent-cli-approvals.md`, R-ZGZWJ).

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::initial_prompt_create_cards_show_and_dispatch_the_same_message,
test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::a_launch_says_in_its_heading_that_it_sends_a_first_message,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::a_waiting_launch_shows_that_it_sends_a_first_message_in_a_narrow_pane,
test:crates/gui/farhelm-gui/src/components/tests/scroll_box.rs::an_approvals_complete_initial_prompt_is_keyboard_scrollable

### R-1K3Z6: An older UI cannot approve an unseen prompt

The prompt-bearing create card and the Replace card have distinct kinds an older UI cannot decode, and template cards
carry the prompt in their fields, which an older decoder likewise refuses.

enforced_by: test:crates/farhelm-proto/src/approvals.rs::initial_prompt_cards_fail_an_older_action_decoder

### R-452P4: Prompts and keyed retries

The interrupted create refuses a changed resolved prompt before relaunching.

enforced_by: review

### R-XNJQT: Template writes are approved

Why: a template can carry a command line that every host the helm manages may later run.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_template_write_card_shows_the_whole_template

### R-62JFN: Template create's fields

`farhelm agent template create <name>` sets the fields given by `--cwd` or `--gh`/`--github`, `--title`,
`--title-kind base|fixed`, `--host` and the launch flags other than `--template`. `--host` names a host by the display
name `farhelm agent hosts` prints and is resolved to that host's install when the template is written.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::a_template_create_sends_its_fields_and_refuses_template,
test:crates/farhelm/src/main.rs::a_template_write_refuses_template_however_it_is_given, review

### R-43G42: Template create records the launch kind

The agent launch kind is written when any agent-launch choice is given, including an agent type alone, and the command
kind for any command field, so the stored template means what the flags meant. A template setting only host, destination
and session name leaves the kind absent and so does not switch launch kind. Templates already stored without a kind are
not migrated and keep applying as stored.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::template_create_infers_kind_without_reinterpreting_command_agents

### R-FVC4K: Template edit

`farhelm agent template edit <name>` takes the same flags as create, plus the shortcut clears (R-2AB7P) and the field
clears (R-WVMVV). Setting and clearing the same field is refused. The save checks (R-V8RAK) trim even a model ID kept
from the stored template. On edit, `--title` alone keeps the saved name kind, and `--title-kind` alone changes only the
kind of an existing session name.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::template_name_kind_edits_preserve_omission_and_validate_the_merged_name,
test:crates/farhelm-helm/src/agent_requests.rs::template_writes_create_merge_and_delete,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_clear_only_the_requested_choices,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_refuse_setting_and_clearing_the_same_field,
test:crates/farhelm/src/main.rs::template_clears_are_edit_only_and_conflict_with_setting_the_field

### R-WVMVV: Fields an agent can remove

The flags are `--clear-model`, `--clear-effort`, `--clear-permissions` (custom permission flags go with it) and
`--clear-prompt`. To remove other fields, the agent instructions point to the Templates editor (R-7TM3J).
`farhelm agent template delete <name>` removes the whole template.

These settings can stop fitting when the agent type changes. The templates listing withholds both the command and resume
command (R-W5QJT). Replacing the template from that listing would silently drop both.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::the_templates_listing_withholds_command_text,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_clear_only_the_requested_choices,
test:crates/farhelm/src/agent_instructions.rs::the_manual_directs_unsupported_template_edits_to_the_user,
test:crates/farhelm/src/main.rs::template_clears_are_edit_only_and_conflict_with_setting_the_field, review

### R-D3VJ6: Check the whole template before asking for approval

The checks judge the template the write would store, so an edit that changes only the agent type or a shortcut is
refused while a stored setting does not fit. Nothing is dropped on the agent's behalf (R-8RFZD). A change of launch kind
(R-4BFBR) or a retired agent type is refused first, on its own. The store's shape check (R-MDN9D) runs only once the
save checks pass, since it stops at its first problem.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_creates_report_all_bad_values_before_approval,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_check_retained_fields_before_approval, review

### R-4BFBR: No switching launch kind by edit

Without a saved kind, command choices take precedence over an agent type, which can declare the command’s agent.
Otherwise an agent type alone or any agent-only setting implies an agent launch. Host, destination and session name
alone leave either kind open. An edit may remove stray agent settings from an old command template. Give the same advice
in the refusal and agent instructions. Never suggest recreating a template holding command text the listing omits
(R-WVMVV).

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::clearing_agent_choices_cannot_switch_a_templates_launch_kind,
test:crates/farhelm-helm/src/agent_requests.rs::kindless_template_edits_respect_the_saved_agent_type,
test:crates/farhelm-helm/src/agent_requests.rs::a_refused_model_edit_preserves_hidden_template_commands,
test:crates/farhelm/src/agent_instructions.rs::the_manual_directs_unsupported_template_edits_to_the_user, review

### R-HC4R4: A command line needs a YOLO assertion

A create or an edit needs the answer whenever it gives a nonblank resume command, even one an edit leaves unchanged.
`--no-resume-command` and a blank value need none. The answer speaks for both command lines, so it is `--yolo` when
either one bypasses safety checks, and an edit's answer replaces the stored one.

The answer covers the resume command too (R-TFMRJ), so a resume command must not inherit an answer nobody gave about it,
from the stored template or from one it is stacked on.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_template_edits_resume_command_needs_its_own_yolo_answer,
test:crates/farhelm-helm/src/agent_requests.rs::a_template_creates_resume_command_needs_its_own_yolo_answer,
test:crates/farhelm/src/agent_instructions.rs::the_manual_asks_for_a_yolo_answer_with_a_templates_resume_command,
test:crates/farhelm-helm/src/agent_requests.rs::template_writes_create_merge_and_delete, review

### R-VEA30: Checkout templates

enforced_by: test:crates/farhelm/src/main.rs::managed_checkout_flags_are_scoped_to_create_and_template_writes, review

### R-2AB7P: Quick-launch and number keys

`--key` takes `1`–`9` or `0`. Edit accepts `--no-quick-launch` and `--no-key`, including as its only change. Assigning
⚡ or a key moves it from another template, which the card names.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::shortcut_edits_obey_the_template_and_binding_rules,
test:crates/farhelm/tests/agent_cli.rs::template_shortcut_only_edits_send_their_flags,
test:crates/farhelm-helm/src/agent_requests.rs::a_shortcut_card_shows_moves_and_refuses_stale_bindings

### R-FQ8HD: What ⚡ needs

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::shortcut_edits_obey_the_template_and_binding_rules

### R-EAS4J: A write lands only on what the card showed

Agent template create, edit and delete go through the same store path as the GUI's ordinary saves and deletes. If the
template changed or appeared while the card waited, the agent's write or delete is refused with nothing written.
Ordinary GUI saves and deletes stay last-write-wins. A GUI rename also refuses to overwrite another existing template
(R-TSDZ2).

Why: an approval covers exactly what the card showed.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::an_approved_template_write_lands_only_on_what_its_card_showed

### R-M2T0G: Binding changes are all or nothing

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_shortcut_card_shows_moves_and_refuses_stale_bindings

### R-XXCZZ: Deleting a template clears its bindings

This includes an agent's delete.

enforced_by: review

### R-D3JF5: Custom templates and ⚡

enforced_by: review

### R-M0M1Z: Asking to add a host

The command is `farhelm agent host add <destination> [--alias <name>] [--tailscale]`; `--tailscale` asks for the
**Tailscale host** option. A Tailscale request whose destination is not one Tailscale mode accepts (the hosts-connection
part) is refused at once.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::host_add_tailscale_is_checked_before_the_card_and_answered_by_the_user,
test:crates/farhelm/tests/agent_cli.rs::host_add_sends_the_tailscale_request_and_reports_the_users_choice

### R-P4Z9C: The host-add card

The card's action opens the ordinary add host dialog, prefilled with destination and alias, with **Tailscale host**
checked when the agent asked for it, and labelled with the asking host and session. The card lists **Tailscale host:
Yes** when the agent asked for it and nothing about Tailscale otherwise.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::the_cards_action_opens_the_dialog_prefilled_and_answers_nothing,
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::a_tailscale_request_prechecks_the_box_and_add_answers_the_users_choice

### R-G4PW5: The request never opens the dialog itself

Beyond R-P4Z9C (only the card's action opens the dialog): opening it is not approval, an existing draft or another modal
is kept, and listing refreshes preserve the user's edits in the dialog. While another dialog is open, or a host is being
probed, set up or removed, the card's action is refused with a reason on the card rather than queued, keeping the open
dialog, its draft and the request. While the request's own dialog is open, the card's action does nothing and says
nothing. When the open dialog is another waiting request's, the reason says to finish that one, since closing it denies
it (R-DJJX6). Each such line clears by itself once its cause ends, and does not come back if a later dialog opens or
another host change starts.

Why: the user did not start it (the keyboard-focus part).

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::another_dialog_or_the_pause_keeps_the_dialog_from_opening,
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::the_cards_action_opens_the_dialog_prefilled_and_answers_nothing,
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::an_answer_or_a_host_change_in_flight_keeps_the_dialog_from_opening,
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::each_refused_open_says_why_in_its_own_words,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::review_host_does_nothing_while_the_requests_own_dialog_is_open,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::review_host_says_to_finish_another_request_first,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::review_host_forgets_a_finished_host_change,
test:crates/gui/farhelm-gui/src/approvals/region_tests.rs::review_host_speaks_again_once_the_requests_own_dialog_closed,
review

### R-DJJX6: What Add approves

The dialog states the destination, the alias, and whether it is a Tailscale host, following the fields and the checkbox
as the user changes them. Add answers Allow with the destination and Tailscale choice then in the dialog; Cancel, the
header close and Escape answer Deny through the ordinary approval route.

enforced_by: test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::what_add_approves_is_shown_escaped,
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::add_answers_allow_with_the_edited_destination_then_probes,
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::cancel_and_escape_answer_deny_until_the_allow_was_accepted

### R-B5TAA: An Allow with an unacceptable Tailscale destination

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::host_add_tailscale_is_checked_before_the_card_and_answered_by_the_user

### R-BMVF5: Only an accepted Allow adds the host

The add uses the edited destination, alias and Tailscale choice, the same duplicate and alias refusals, and the same SSH
second-factor help.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::a_refused_unconfirmed_or_late_allow_probes_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::host_add_validates_edits_and_has_one_receipted_winner

### R-5VGK6: The add is reported when the user answers

The command says when the user approved the host as a Tailscale host, which may differ from what the agent asked. There
is no later completion report: the reply attests to the approved choice, not to discovery or installation.

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::host_add_cli_reports_accepted_edited_destination_and_declined

### R-V2D3B: Accepted is not installed

Adding may still fail, need setup, or be cancelled at the setup question. The agent checks `farhelm agent hosts` and the
host's state before relying on it.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::hosts_asks_as_its_own_session_and_prints_the_marked_table,
test:crates/farhelm/tests/agent_cli.rs::hosts_json_has_the_exact_discovery_envelope, review

### R-K4QZE: An agent's add always asks before setup

This holds also after a refused setup submission is reopened.

Why: the user's confirmation-skipping settings spare confirmation clicks on actions the user started in the UI; they
avoid accidental clicks and do not grant permissions, and an agent's request is inherently different.

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::an_agents_add_always_asks_the_setup_confirmation,
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::a_refused_setup_reopens_still_asking

### R-GAN9M: Cancel after acceptance

enforced_by:
test:crates/gui/farhelm-gui/src/approvals/host_add_tests.rs::cancel_and_escape_answer_deny_until_the_allow_was_accepted

### R-RFQ34: What host edit may change

The command is `farhelm agent host edit <host> [--alias <name>|--no-alias] [--icon <icon>] [--color <color>]`.

Why: changing permissions would let an agent grant itself more, and retargeting keeps a host's settings and permissions
and would move that trust to a machine the agent chose.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::host_edit_always_asks_and_writes_only_the_cards_fields

### R-ZXC3S: Host remove

The command is `farhelm agent host remove <host>`.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_host_remove_forgets_the_host_as_the_gui_does

### R-P0GA9: Host verbs always need the user's own Allow

All three are acting verbs. The requesting host's "Run farhelm commands from this host without asking" setting never
covers them, and their cards offer only Allow and Deny.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::host_cards_refuse_always_allow_and_a_denial_changes_nothing,
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_keeps_template_and_host_changes_carded

### R-PQVVZ: The edit card

An edit whose fields already have the requested values is refused as having nothing to change, so no edit ever succeeds
without an explicit Allow.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::host_edit_always_asks_and_writes_only_the_cards_fields,
review

### R-H5QRN: The remove card

enforced_by: test:crates/gui/farhelm-gui/src/approvals/model_tests.rs::host_cards_offer_allow_or_deny_only_and_say_why

### R-H806G: Hosts an agent may not remove

Removing this machine is refused as the GUI refuses it.

Why: removing the asking session's own host would cut the connection the request is waiting on, the same reason a
session cannot delete itself.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::host_remove_refuses_this_machine_and_the_asking_host_without_a_card

### R-1CX33: Approved host changes take the GUI's routes

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_host_remove_forgets_the_host_as_the_gui_does,
review

### R-4H358: A host that changed while the card waited

Beyond R-PQVVZ (the card shows each changed field): the refusal changes nothing. A change the GUI makes to a field an
edit's card leaves alone is kept, and a remove still goes ahead after a rename.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_host_remove_racing_a_gui_retarget_is_refused,
test:crates/farhelm-helm/src/agent_requests.rs::a_host_edit_whose_shown_field_changed_while_waiting_is_refused,
test:crates/farhelm-helm/src/agent_requests.rs::an_icon_edit_racing_a_gui_color_change_keeps_the_color
