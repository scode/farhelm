+++
kind = "harness"
scope = "Codex: flags, per-session profile, report pinning and ancestor correction, /clear confirmation, no shared background server, trust switch, direct-agent permissions, steering, next-turn settings, captured roots and goal consent"
+++

# Codex

Codex's launch behavior, credentials, workspace trust and the Codex-specific rules of conversation tracking. Farhelm
supplies Codex only API endpoint credentials, never a subscription login (R-RCF9H in the global part). Codex's Guarded
flags are listed with every harness's in R-ANTM3 (the launch-agent-options part). R-83YSA, R-ZED3J and R-C8CGS cover the
Muse and Pi trust switches too. Unless a rule names Codex (Farhelm) or covers both, Codex here means the terminal agent.
Only the terminal agent uses the profile, home probe, screen recognition and hook reports below.

## Summary

**Launch**

- R-RA9ED: Both terminal Codex and Codex (Farhelm) run without Codex's shared background server, even with hooks off, so
  their commands keep the session's environment and process ownership (exceptions in detail).
- R-07Q6M: A Codex command launch gets `--no-daemon` through `{farhelm_args}` even with hooks off.
- R-SDCTZ: Custom Codex commands that put `{farhelm_args}` after `exec`, pass `--remote`, or run `codex agents` or
  `codex queue` fail; Farhelm neither detects them nor parses commands to make the flag fit.
- R-TYPC1: A custom Codex command that cannot accept `--no-daemon` where it placed `{farhelm_args}` fails visibly
  (accepted).
- R-0VWHZ: Farhelm passes `--no-daemon` without probing Codex's version (legacy sessions aside, R-RA9ED); Codex before
  0.156.0 refuses it and fails to start.
- R-AFG7P: Codex trust markers `{codex:trusted-cwd}` and `{codex:untrusted-cwd}` are filled wherever one is a whole
  argument of a command launch's start or resume command.

**Per-session profile**

- R-T7RS3: Farhelm carries a Codex launch's own settings in a temporary Farhelm-named per-session profile,
  `$CODEX_HOME/<name>.config.toml`, written `0600`, atomically and without following a symlink, and omitted when it
  would be empty; it never edits the user's `config.toml` or writes a bearer token, and is unlinked best-effort on a
  failed launch's unwind, Restart and Delete, with no startup sweep (precedence exceptions, older launches with a bare
  `--` in Custom flags, and homes Farhelm cannot reach such as a container wrapper's or a command launch that moves
  `CODEX_HOME`, in detail). For a structured launch, the home is the one Codex reports when asked, and an unanswered
  probe fails visibly; a command launch is not probed and uses the login shell's `$CODEX_HOME` (`$HOME/.codex` when
  unset or empty), so a command, `PATH` wrapper, or runner that changes `CODEX_HOME` runs silently without the profile
  (detail).

**Credentials**

- R-V0VJX: Codex API endpoint supplies Farhelm's provider (ID `farhelm`) whenever Farhelm starts or resumes a Codex
  session, including Restart and opening a saved conversation by ID (precedence, unreached-profile and older-launch
  exceptions in detail).
- R-QRTWV: The Codex endpoint's optional bearer is kept in the private state file with Claude's credentials and goes
  into the environment of new sessions and terminal tabs except Codex (Farhelm) processes (R-JQ5EK).
- R-0CBN3: A Codex command the user types into a tab uses the shell's ordinary Codex configuration, not Farhelm's
  endpoint provider.
- R-XM628: On upgrade, a stamp from an earlier Farhelm endpoint authorizes one cleanup of Farhelm's entries in
  ~/.codex/config.toml; afterwards delivery leaves that file alone; R-AHMF8 allows this cleanup.
- R-0ZXXC: A tokenless Codex endpoint sends no Authorization header on a clean host or one whose only previous bearer
  was Farhelm's (not promised otherwise).

**Workspace trust**

- R-83YSA: The Codex, Muse and Pi Settings pages each offer their own off-by-default trust switch for hosts that follow
  Settings. Codex (Farhelm) links to the same switch as terminal Codex.
- R-ZED3J: Granting trust to Muse or Pi leaves the agent's saved configuration unchanged. For terminal Codex, Farhelm
  writes only its temporary profile. Codex (Farhelm) shares the switch and uses a launch override for trust. With the
  switch off, Codex itself can save trust for a new project before the first message (detail).
- R-C8CGS: The Codex, Muse and Pi trust help explains that the repository's hooks, settings and commands may run as if
  the user had approved them. Both Codex pages warn that Codex (Farhelm) can save trust even with the switch off.

**Hooks on injected launches**

- R-V4SDY: On injected Codex launches only, Codex prints a hook-trust warning above its composer, and any untrusted user
  hook in that configuration home also runs (accepted only until hook installation is an explicit, user-accepted step,
  R-TNYV2).
- R-40RP3: On an injected Codex launch, a trusted project's `.codex/` hooks run without Codex's per-hook review
  (accepted only until hook installation is an explicit, user-accepted step, R-TNYV2).
- R-MV6RX: Codex reports its conversation at the first prompt, not at process start, so a Codex session's identity
  arrives only after the user types.

**Conversation tracking**

- R-RA2K6: A reporting credential alone does not establish which Codex conversation is in the foreground.
- R-33R2M: Codex uses the positional corridor: the reporter spells the installed hook invocation, and the first process
  above it past narrow shell trampolines, under the agent terminal, is the emitter.
- R-X97H8: Once a Codex process is pinned, a later selection from a descendant leaves its conversation in place; with no
  pin, a shell or nested Codex can report first and become the pinned process (known gap).
- R-5BT5N: A proven-dead Codex pin releases for a fresh emitter only if absent from the new report's chain; unavailable
  process evidence never releases it.
- R-BT2N4: A recorded ancestor's verified Codex report corrects the pin and resume target and posts one notification per
  launch saying what Restart could have resumed; unverified reports change nothing.
- R-WB6GW: Codex runtime metadata must match the report; once bound, a different persistent thread cannot replace the
  file's identity; Resume uses the persistent thread ID. Conversations Codex records as started through MCP or from an
  unknown source are not followed (accepted gap).
- R-DJSKB: The Codex pin survives a supervisor restart, clears on every relaunch, and is not restored by an aborted
  relaunch.
- R-F4K1G: An unrelated rejected Codex report leaves the foreground identity untouched.
- R-PBPAY: A legitimate reported Codex `/clear` switches identity at once: the old conversation stops being offered and
  only the new one's exact file can make it resumable.
- R-EFH4B: A source-less Codex `Stop` from the pinned process only confirms an ownership-proven unready locator of the
  same runtime (exceptions in detail).
- R-CFPB4: Codex compaction preserves the conversation; a verified new conversation replaces it.
- R-WVNE3: Codex selection and confirmation reports both survive a supervisor outage and are applied in that order.
- R-GJ39Y: Codex sessions launched before the `Stop` subscription must be relaunched before conversations begun with
  `/clear` can become resumable (known gap).
- R-MDMWV: Custom Codex homes work through the exact reported path; Farhelm does not scan, infer another home or choose
  a newer file.
- R-E5EFM: Unverifiable historical bare Codex IDs remain stored but are not offered as resume targets, and are never
  guessed into a locator.
- R-BBB1K: Missing or changed Codex transcript evidence refuses Resume rather than launching fresh or selecting a
  different historical conversation.

**Codex (Farhelm)**

- R-93YG7: Codex (Farhelm) resumes only a root conversation still captured by a Codex (Farhelm) session on this host in
  this folder. Verify the saved thread before stopping or resuming. Refuse another known live owner.
- R-D5TWK: Before resuming Codex (Farhelm), check for a goal. If active or unknown, warn that Codex may start work and
  spend money before the first message. Require explicit consent for this host, thread, goal state and launch. Recheck
  before stopping and resuming. Bulk Restart/Replace skips these rows. Inspection runs a command. For a user, run the
  launch that captured the thread. For an agent request, authorize the command first and inspect with that exact launch
  (R-PQBQ7).
- R-FWH6F: Codex (Farhelm) switches conversations on `/clear` only after checking the new root and durably withdrawing
  the old one from Restart. Warn about work that continues in the background.
- R-JQ5EK: Codex (Farhelm) is a separate experimental structured agent using the destination's Codex installation and
  sign-in over stdio. Refuse Custom permission flags, Command declarations and any Farhelm Codex API endpoint, even one
  without a token. Never send it the endpoint token.
- R-04E0J: On each Codex (Farhelm) app-server connection, opt into explicit gateway authentication and complete the
  gateway check before authenticated requests. Farhelm never signs the user in.
- R-072SE: Codex (Farhelm) defaults to Guarded with automatic review and workspace write. Human review is unavailable.
  Only an authorized YOLO launch or an explicit live choice can request Full access. Apply a live choice to the
  selecting viewer's next new turn on acceptance. Verify the folder, provider and full effective policy before sending
  input and on root settings updates. On uncertainty or mismatch fail visibly and withhold prompts and grants. During a
  run also request interruption of any active turn and warn about containment. Latch YOLO on a switch to unrestricted
  access (R-X3YRS).
- R-H7VBZ: In Codex (Farhelm), outside manual compaction (R-KYVNC), Enter steers the running turn. Queue or Ctrl+Enter
  waits for a new turn. Never redirect a steer to another turn. Show the host-accepted model and effort immediately on
  the strip. Keep only confirmed choices across Restart. Native media requires a completed upload in this session and
  confirmed model support.
- R-ADNGT: Codex (Farhelm) can ask for a specific edit or access for one turn. Refuse command approvals and unsupported
  requests. Treat every supported Codex form as possible consent and require review before Submit.
- R-D2MYX: Show linked Codex subagents without their chat history. A child's permission request needs attention but
  leaves the main conversation usable. Count running children and commands that outlive their turn separately from
  waits.

## Rules

### R-93YG7: Only captured Codex (Farhelm) roots can resume

Plain Restart needs this session's current capture. A named start, including Restart with, can also use another
session's current capture. In either case require a root saved by Farhelm for this direct agent on the destination host
in the same working directory, resolving symlinks there. An ID copied from a file, a child thread or a terminal session
establishes no such capture. Apply this check before running Codex, including for inspection.

Ask a separate Codex app server for the saved thread's metadata without opening the conversation or reading its turns.
The running server can still see a conversation Codex hasn't saved. Before stopping the current run and before resuming,
require a matching persistent root, folder and provider. If verification fails, report it (R-H13YT). Never start fresh
or revert to the thread from before a clear. Resume by ID with `thread/resume`, excluding turns (R-TK73X).

Refuse a competing open or another session that may still be running this thread, including terminal Codex with a
verified persistent thread ID. This checks what Farhelm knows on this supervisor. It cannot exclude an outside writer or
a terminal session that hasn't reported the thread.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::named_resume_requires_a_current_direct_capture_in_the_same_folder,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::unknown_goal_consent_still_requires_a_verified_captured_thread,
review

### R-D5TWK: Resuming can start work without a message

For Restart, Restart with and every named start, the owning helm gets the goal state from the destination supervisor
before stopping or resuming. Inspection runs a command. For an agent request, authorize that command first (R-PQBQ7) and
inspect with exactly that launch. For a user request inspect with the launch that captured the thread. Never run a
proposed wrapper to decide whether to ask permission to run it. Check `thread/goal/get` without resuming. Only a
definite answer that no goal is active dispenses with the question. A timeout, error or unrecognized goal state leaves
the goal unknown. This never waives verification of the thread itself (R-93YG7). A missing inspection reply authorizes
nothing.

Show the host and conversation ID, say whether the goal is active or Farhelm couldn't tell, and warn that Codex may
start work on its own and spend money before the user sends a message. Start on Cancel (R-4PAGG). An agent request needs
the user's own Allow on its card (R-PQBQ7). Neither permission to stop work nor permission to run a command answers this
question. Bulk Restart/Replace cannot answer it either (R-4B1FS).

Bind the answer to the destination installation, thread, goal state (including the particular goal when active) and
launch, including both the stored and proposed launch on Restart with. Refuse a mismatch, even if the earlier check
found no active goal. Recheck on the supervisor before stopping and before resuming. The check cannot prevent a change
outside Farhelm after the last reading. When checking the approved launch use its own wrapper and settings.

enforced_by: test:crates/farhelm-supervisor/src/direct_agent/codex/probe.rs::a_goal_timeout_never_means_no_goal,
test:crates/farhelm-supervisor/src/direct_agent/codex/probe.rs::goal_consent_binds_the_objective,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_resume_decision_covers_one_thread_and_both_launches,
review

### R-FWH6F: When a Codex (Farhelm) clear takes effect

Prepare a fresh root in the running agent. Check the returned identity and effective settings (R-072SE) before
switching. A refusal or cancellation before the switch keeps the old conversation. Only after the previous capture is
durably withdrawn (R-S249S) may the viewer see a new conversation or release messages held for it. A reboot must never
bring the old capture back. The new root still needs confirmation for Restart.

Background work can outlive the conversation. Keep counting it for Restart and suspension, warn in the new conversation
(R-QHC43), and leave it running on Escape.

enforced_by: review

### R-JQ5EK: Codex (Farhelm) launches

The agent ID is `codex-direct`. It shares the terminal Codex model catalog. Run
`codex --no-daemon app-server --listen stdio://` in the session's agent host, with any wrapper and workspace trust
arguments (R-ZED3J). The app server owns the connection to the provider. Farhelm neither imports sign-in credentials nor
forwards them from another machine (R-RCF9H).

Check for a configured Codex API endpoint both at helm admission and on the supervisor at start and Restart. A Claude
endpoint or a GitHub token alone does not prevent the launch. This restriction covers recipes, agent requests, clones
and changes made after a launch was saved.

enforced_by: test:crates/farhelm-proto/src/session_launch.rs::codex_direct_has_a_separate_launch_identity,
test:crates/farhelm-helm/src/sessions_tests.rs::codex_direct_refuses_a_host_endpoint_before_dispatch,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::codex_direct_refuses_a_recipe_endpoint_before_registration,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::codex_direct_refuses_a_managed_endpoint_before_stopping,
review

### R-04E0J: Check the gateway on each connection

Set `capabilities.explicitGatewayOauth` to true on `initialize`. Require a successful `account/gatewayOAuth/read` before
any authenticated request, including `model/list`. Never call a login method. Use only the documented app-server
interface (R-K9N6P).

The reply must identify the provider and establish either that the gateway succeeded or that this provider does not
require it. A missing or ambiguous answer, or one received after the request timed out, cannot authorize work.
Reattaching to the same running app server continues the exchange already in progress.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::only_the_outstanding_gateway_reply_can_unlock_setup,
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::ambiguous_gateway_responses_fail_without_echoing_private_data,
test:crates/farhelm-supervisor/src/direct_agent/codex/policy.rs::gateway_requires_a_consistent_answer_without_repeating_errors,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests/codex.rs::codex_refuses_a_failed_gateway_or_an_unguarded_opening,
review

### R-072SE: Codex (Farhelm) permissions

Use the stable API with `experimentalApi` off. Guarded means `on-request` with `auto_review` and `workspace-write`.
Codex can review a request itself. Never switch reviewers silently. Human review requires complete information about the
requested permissions and available decisions, which Farhelm cannot establish. YOLO requests `never` and
`danger-full-access`.

Check the root conversation on start, resume and `/clear`, and again on `thread/settings/updated` (R-3CZP5). Require the
session directory, the provider that passed R-04E0J and the requested approval and sandbox settings. Guarded allows the
workspace and Codex's standard temporary directories, with no additional writable roots or network access. A named
profile, external sandbox or incomplete projection that leaves the actual permissions unknown cannot establish Guarded.

Offer live overrides only on a verified root with compatible provider, workspace, project trust and managed settings.
Apply the Guarded profile checks even on a YOLO launch. Read-only uses `never` and `readOnly` without network. Workspace
write uses `on-request`, `auto_review` and `workspaceWrite` without network or extra roots. Preserve each temporary
directory exclusion from opening independently, excluding both on return from a YOLO launch. Full access uses `never`
and `dangerFullAccess`.

Stage only while idle with no queued messages, outstanding requests or autonomous work. Use only the selecting viewer's
next explicit new prompt. Expire the choice visibly if other work intervenes or that viewer goes away. Never change a
steer or a waiting message. Send the override with any model and effort choices on `turn/start`. On acceptance show the
setting as accepted for subsequent work from all senders. Codex need not send a settings update. Acceptance alone cannot
verify enforcement. Keep the session warning separate (R-X3YRS). Explain refusal or uncertainty without retry. On
successful `/clear` discard live choices and verify the launch policy before sending work.

If the check fails during a run, tell the user that interrupting the turn cannot ensure containment and point to Stop or
Replace. Offer Restart only for a confirmed conversation. A failed protocol session can leave the process and work it
started running.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::only_a_new_accepted_turn_can_change_permissions,
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::workspace_exclusions_survive_a_full_access_turn,
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::managed_profiles_withhold_both_restricted_choices_on_yolo,
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::permission_reports_straddle_acceptance_and_refusal,
test:crates/farhelm-supervisor/src/direct_agent/codex/policy.rs::guarded_checks_the_entire_sandbox_at_open_and_on_updates,
test:crates/farhelm-supervisor/src/direct_agent/codex/policy.rs::effective_settings_must_still_match_the_launch,
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::widening_interrupts_only_the_running_root_and_latches_the_warning,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::widening_permissions_loses_the_session_and_interrupts_the_active_turn,
review

### R-H7VBZ: Steering and the next Codex (Farhelm) turn

During manual compaction keep editing available but refuse desktop sends, steering and Queue before submission. Explain
the wait and retain drafts, files and recordings. Hide Queue and steering hints until resolution. Otherwise Enter on a
message starts a turn when idle. During a turn it addresses the turn shown. Show both shortcuts beside the editor and
make them available to screen readers even when the settings or queued count fill the prompt strip. Offer Queue only
while a turn runs. Keep the command menu and permission answers' uses of Enter (R-QHC43, R-N40W8).

Send steers in order, waiting for the preceding submission's answer. Use the host's one queue (R-ATSYP). Queued messages
start the next turn together. A steer joins the same turn, whose elapsed time continues. Give it back if its turn ends
before dispatch, is stopping or can't take it. After dispatch it can't be retracted. A confirmed refusal gives it back
even then. Show the message in the turn once Codex adds it to the conversation. Until then it waits at the end
(R-P2FZ3). A stop naming that message interrupts only the turn it joined. A turn Codex starts on its own also has a
clock and can be stopped. It consumes no queued message. If it ends while Codex is still identifying the turn you
started, keep the clock and controls on your turn without showing a separate turn for that intervening work. At 1,024
messages in a turn, including those waiting to join it, refuse further steers and suggest Queue instead.

Offer the models Codex lists for this provider and the efforts available for the selected model. A change with `/model`
or `/effort` waits for the next message that starts a turn. Neither steering nor taking back a queued message uses it. A
rejected start or a successful `/clear` discards the unconfirmed selection. A later choice survives an earlier start's
rejection. A model switch by Codex for one turn affects only that turn. Show the host-accepted choice directly in the
prompt strip (R-QHC43). While another turn runs, put muted `Next turn` beside each changed value, once for the pair if
the changed values are uncertain. Show `Checking` once sent and `Unconfirmed` if verification fails or another turn
overtakes the check. A pending choice from an older host shows `Pending`. Otherwise an idle Model or Effort pick and
confirmed settings need no qualifier. A staged permission shows `Next turn` even when idle (R-072SE).

Only an accepted start and matching conversation settings establish a new pair for plain Restart. If Codex hasn't
reported the settings by acceptance, check the conversation with a metadata-only `thread/read`. Retry once at turn
completion only if a read issued before completion disagrees with the request and still shows the old verified pair. The
check can hold a waiting new turn for at most two seconds after both the previous turn has ended and the message is
waiting. It never delays a steer. On a mismatch warn once and show what Codex reports.

If verification fails or another turn starts before the check settles, the whole pair is unconfirmed, even for an effort
change alone. Keep the attempt only for display. Explain once that the switch may have worked and choosing again retries
it. Never assume media support from that attempt. For an effort-only retry send the known unchanged model explicitly.
Otherwise require a model pick first. Neither a mismatch nor missing confirmation replaces the last saved pair.

Check that each attachment is a completed upload to this session before giving its path to Codex. Send images as native
input only to a model known to support them. Other files can be named by path. Without confirmed audio support refuse a
WAV with its whole message, even if the model changed while the message waited. Keep a recording that finishes uploading
after the intended turn ends for manual submission (R-P8XKC).

enforced_by: test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::only_its_own_item_reads_an_accepted_steer,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::queue_is_a_busy_turn_action,
test:crates/gui/farhelm-gui/src/direct_agent/tests/strip.rs::the_strip_follows_the_hosts_selection,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_saved_steer_can_come_back_beside_a_newer_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_recording_cannot_steer_a_turn_that_has_ended,
test:crates/farhelm-supervisor/src/direct_agent/codex/input.rs::unsupported_recording_never_sends_the_preamble_alone,
test:crates/farhelm-supervisor/src/direct_agent/codex/settings.rs::either_order_needs_both_reports,
test:crates/farhelm-supervisor/src/direct_agent/codex/settings.rs::steer_uses_this_turns_model_even_with_a_choice_waiting,
review

### R-ADNGT: What Codex (Farhelm) can ask the user to decide

Only a live request for an identified turn in the main conversation or a linked child (R-D2MYX) can take an answer. Keep
pending requests across reattachment independently of the transcript. Never reconstruct one from history or apply an old
answer to a new request, even for the same action. Say when Farhelm refuses a request.

For a file change show the complete matching patch in the ask bar (R-N40W8). Decline if it is missing, cut short or
accompanied by a request to grant access to a directory. Changing the patch invalidates the pending decision. For access
to the network or files, grant only the parts explicitly selected for this turn, with all their restrictions intact. An
unsupported condition or a refusal grants nothing.

Refuse command approvals, including writes to a running command's input and requests for network access tied to a
command. Codex can omit additional permissions and available decisions on the stable connection. Respect any limits it
does supply on how to refuse. Decline MCP requests for input. Farhelm doesn't run tools, attest to the client or refresh
external credentials for Codex.

For a structured question from the main conversation (`item/tool/requestUserInput`), require a supported request with an
explicit blocking flag. Refuse secret, ambiguous or unsupported forms whole. Never enable experimental APIs to get
questions. A connector can use the same request to ask for consent, so every such form requires explicit review
(R-YC4WY). Send one answer per question, either the chosen label or the user's text where allowed (`isOther` permits a
write-in instead of a listed option). Offer neither Decline nor Cancel question. Never answer on a timer, when the user
minimizes the form or when Codex reports that the request is resolved.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/codex/requests/tests.rs::an_edit_is_bound_to_the_exact_patch,
test:crates/farhelm-supervisor/src/direct_agent/codex/requests/tests.rs::a_restricted_grant_survives_adoption,
test:crates/farhelm-supervisor/src/direct_agent/codex/requests/tests.rs::no_command_callback_can_expand_access,
test:crates/farhelm-supervisor/src/direct_agent/codex/requests/tests.rs::unsupported_callbacks_get_their_own_negative_results,
test:crates/farhelm-supervisor/src/direct_agent/codex/requests/tests.rs::explicit_submit_maps_choices_and_custom_answers,
test:crates/farhelm-supervisor/src/direct_agent/codex/requests/tests.rs::secret_ambiguous_and_oversized_forms_are_refused_whole,
review

### R-D2MYX: Linked work in Codex (Farhelm)

Require evidence that Codex spawned a child from the main conversation or an already linked child before showing its
activity or accepting a request from it. An early status alone doesn't establish that link. Show the live rows above the
activity line (R-P2FZ3). Never import the child's conversation history.

A linked child's permission request puts the session in Waiting without holding up messages to the main agent (R-ATSYP).
Waiting takes precedence even when another child is running. Count running children and commands that continue past the
end of their turn, including work beyond the displayed rows. A child waiting for an answer doesn't by itself count as
running. After missing output distinguish incomplete information from confirmed work. The former still prevents billed
idle suspension (R-AM9XZ). Only confirmed work adds a Restart confirmation while Waiting (R-ZHVGQ).

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/codex/children.rs::early_activity_requires_ancestry_and_keeps_the_first_clock,
test:crates/farhelm-supervisor/src/direct_agent/codex/children.rs::only_linked_children_compete_for_pins,
test:crates/farhelm-supervisor/src/direct_agent/codex/children.rs::a_command_outlives_its_turn_and_the_root_switch,
test:crates/farhelm-supervisor/src/direct_agent/codex/requests/tests.rs::a_child_does_not_hold_the_root, review

### R-RA9ED: No shared background server

A Codex session's commands must inherit that Farhelm session's environment and stay under its process ownership.

Exceptions: legacy sessions keep their old injection, which does not carry `--no-daemon`, so a legacy session can still
use the shared server when hooks are off or its hook injection is skipped. An already-running Codex process keeps its
old command until its next start, restart or resume (R-FMHBT). An agent launch saved before Farhelm put its arguments
ahead of a bare `--` in Custom flags (R-DHX8N) keeps its saved order, as do copies of the stored command, so Codex reads
`--no-daemon` there as plain text and the session can still use the shared server. A newly composed launch doesn't have
this gap.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_no_daemon_preserves_the_hook_decision, review

### R-07Q6M: `--no-daemon` in command launches

This applies to a command launch whose declared agent type is Codex.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_no_daemon_preserves_the_hook_decision, review

### R-SDCTZ: Commands that cannot take `--no-daemon`

Codex refuses the flag in those positions. These are documented limitations, not shape checks added to Farhelm.

enforced_by: review

### R-TYPC1: A misplaced `{farhelm_args}` fails visibly

enforced_by: review

### R-0VWHZ: No version probing for `--no-daemon`

Older harnesses follow the support window (R-J5SR4) rather than getting compatibility code.

enforced_by: review

### R-AFG7P: Codex trust markers in command launches

This is the one exception to a command launch running as written, and it fills the markers exactly as a composed Codex
agent launch whose stored command carries them does (R-B4ZCE). A composed launch gets its selected workspace trust
through its per-session profile as well (R-T7RS3), where a marker it still carries outranks the profile with the same
value; a command launch gets no profile trust.

enforced_by: review

### R-T7RS3: Codex's per-session profile

The profile's name is plain and Farhelm's own (`farhelm-<session>-<generation>`), so Codex accepts it as a `--profile`
name and a Restart's new file never shares a path with the one it replaces. The profile holds the settings Farhelm adds
to a launch that Codex has no undeprecated command-line flag for: the hooks, the reasoning effort and workspace trust
the launch's stored selection names, and the custom endpoint a recipe or ordinary SSH host selects (the provider names
the environment variable holding the token, never the token). When that selection is Guarded, it also holds Guarded's
approval and sandbox settings, which `--approve-for-me` gives only the conversation the launch opens, so the
conversations after it get them too (R-ANTM3). A launch stored by an earlier Farhelm may also carry effort or trust as
`-c` arguments, or the Guarded flags from before `--approve-for-me`; Codex ranks those above the profile, and they hold
the same values as the selection (R-AFG7P), except that old Guarded flags without the reviewer flag leave the profile's
automatic reviewer in effect from the launch's next Restart or Replace (R-ANTM3).

For a structured launch, the home is the one Codex itself resolves, asked right before Codex starts: the launch runs its
own program, behind its own wrapper prefix if it has one, as `app-server --listen stdio://`, sends one `initialize`
request and reads `codexHome` from the reply (launch module, R-JNRYZ). So a wrapper prefix such as `env CODEX_HOME=…`,
or a `codex` wrapper earlier on the session's `PATH`, gets the profile in the home it chose. A wrapper or `codex` script
that changes its behavior or `CODEX_HOME` between the probe and the launch right after it can leave the profile in a
home that launch does not read; the maintainer accepted that race (`spec-lore/HISTORY.md`). The probe starts no model
and needs no login to answer, though Codex may start network requests of its own while it runs (0.177.4 runs
`git ls-remote` against GitHub for its plugin list, as a session start does too); it runs a separate app server, so a
running background one is unaffected; it costs about a second, runs any wrapper a second time, and lets Codex create its
own state files in that home, as the session then does anyway. When Codex cannot be asked on a structured launch (no
answer within its time limit, a wrapper that does not pass the subcommand through, a missing program), the launch fails
before Codex starts, writes no profile, and the session's error names the reason and what to check (R-EM332; the
maintainer's call, `spec-lore/HISTORY.md`). For a structured launch, the login shell's `$CODEX_HOME` would be right only
when the command does not move the home, which Farhelm cannot tell, and a profile written there otherwise would start a
session, Guarded or not, silently without its settings. A command launch's text is never read (R-V7NRR) and it carries
no effort, trust, or Guarded overrides (only hooks and any optional custom endpoint), so it is not probed; like a legacy
development-build profile without a probe, its profile goes into the login shell's `$CODEX_HOME` (resolved against the
working directory when relative), or `$HOME/.codex` when `$CODEX_HOME` is unset or empty, creating an absent home `0700`
(R-R2YMX). A command launch that changes `$CODEX_HOME` after the login shell — inline (`CODEX_HOME=…`), through a
`codex` wrapper on `PATH`, or through another program or runner — therefore runs silently without the profile (accepted;
`spec-lore/HISTORY.md`). A resolved home that is unusable (for an unprobed profile, not UTF-8 or unset with no absolute
UTF-8 `HOME`) or cannot be written fails the launch (R-EM332, R-R2YMX). The shim writes the probed path on the host, so
a wrapper that runs Codex where that path names another directory (a container or sandbox with its own `~/.codex`) fails
the launch when the host cannot write that path, and otherwise runs without the profile's settings, as with a home the
probe does not see (accepted, and for a Guarded session's later conversations confirmed by the maintainer;
`spec-lore/HISTORY.md`). Farhelm does not probe Codex's version for `--profile`; an older Codex that refuses it fails to
start (R-EM332). Codex 0.172.0 is the verified minimum for the flags and the profile file (the home probe's `codexHome`
answer was verified on 0.177.4): it reads `<name>.config.toml` for `--profile <name>` (a malformed file fails the
launch, a missing one is ignored) and accepts `--enable`, `--profile`, `--approve-for-me` and
`--dangerously-bypass-hook-trust`.

Codex 0.177.1 lets a trusted project's `<project>/.codex/config.toml` override settings the profile carries, including
the reasoning effort, the hooks, the custom endpoint and, for conversations after the first, Guarded's settings.

An agent launch saved before Farhelm put its arguments ahead of a bare `--` in Custom flags (R-DHX8N), and copies of its
stored command, run without the profile's settings, because Codex reads `--profile` there as plain text. Only `-c`
options saved ahead of that `--` still apply.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_profile_carries_each_override_only_when_present,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_guarded_profile_carries_exactly_its_three_settings,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_hooked_profile_composes_every_section_into_one_document,
test:crates/farhelm-supervisor/src/launch.rs::publishing_a_profile_writes_only_its_own_regular_file,
test:crates/farhelm-supervisor/src/launch.rs::the_shim_writes_the_profile_before_exec_and_refuses_an_unusable_home,
test:crates/farhelm-supervisor/src/launch.rs::the_shim_writes_the_profile_where_the_probe_says_or_refuses_the_launch,
test:crates/farhelm-supervisor/src/launch.rs::a_home_probe_follows_a_wrapper_that_moves_the_home,
test:crates/farhelm-supervisor/src/service/core.rs::codex_profiles_carry_a_home_probe_of_the_launchs_own_program,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::profile_records_survive_the_sweep_and_go_with_their_file,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_codex_launch_carries_its_overrides_in_a_per_session_profile,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_codex_launch_with_nothing_to_override_names_and_writes_no_profile,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_wrapper_prefix_that_moves_codex_home_gets_the_profile_there,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_codex_that_cannot_be_asked_fails_to_start_and_says_why,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_codex_custom_command_is_not_probed_and_uses_the_login_shells_home,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_guarded_codex_launch_carries_approve_for_me_and_its_settings_in_the_profile,
review

### R-V0VJX: Farhelm's Codex provider

This applies when a recipe or ordinary SSH host selects Codex API endpoint.

Farhelm supplies the provider through its per-session Codex `--profile` (R-T7RS3), so a trusted project's
`<project>/.codex/config.toml` can take precedence over it, and a launch runs without it when Codex reads a home the
profile did not go to (R-T7RS3: a structured launch's wrapper that runs Codex with its own home in a container or
sandbox, or a command launch — which is not probed — that uses a home other than the login shell's `$CODEX_HOME` or
`$HOME/.codex`, such as inline `CODEX_HOME=`, a `PATH` wrapper that changes `CODEX_HOME`, or another program).

An agent launch saved before Farhelm put its arguments ahead of a bare `--` in Custom flags (R-DHX8N) also runs without
the provider, as do copies of the stored command, because Codex reads `--profile` there as plain text.

enforced_by:
test:crates/farhelm/tests/e2e/host_creates.rs::codex_recipe_endpoint_follows_start_and_resume_without_serializing_the_bearer,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_recipe_endpoint_is_independent_of_hooks

### R-QRTWV: The Codex endpoint's bearer

enforced_by: test:crates/farhelm-common/src/recipe_credentials.rs::codex_endpoint_and_token_are_one_snapshot,
test:crates/farhelm/tests/e2e/host_creates.rs::codex_recipe_endpoint_follows_start_and_resume_without_serializing_the_bearer,
review

### R-0CBN3: A typed `codex` is the user's

enforced_by: review

### R-XM628: One cleanup of Farhelm's old Codex settings

The stamp authorizes clearing `model_provider` when it selects `farhelm`, and `experimental_bearer_token` from that
provider table. The table itself and unrelated settings are preserved.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_none_cleans_legacy_endpoint_once_without_touching_auth,
test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::codex_cleanup_keeps_provider_tables_and_unrelated_settings,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_absent_stamp_preserves_later_user_settings

### R-0ZXXC: A tokenless endpoint

Accepted gap: a host that had some other bearer configured is not covered.

enforced_by: review

### R-83YSA: Codex, Muse and Pi trust switches

Keep the shared switch under **Agents → Codex**. The link from **Codex (Farhelm)** focuses that switch once available
without changing it. The two pages share one saved choice.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::trust_agents_are_listed_at_their_own_numbers,
test:crates/gui/farhelm-gui/src/settings/tests.rs::codex_direct_links_to_the_one_folder_trust_switch, review

### R-ZED3J: Trust per launch

Terminal Codex keeps its own `$CODEX_HOME/config.toml` unchanged (R-T7RS3). For Codex (Farhelm), Farhelm passes the
trusted directory with `-c` on a trusted launch. Otherwise it omits the override. It never edits the user's
configuration. When starting a thread with a working directory and write access, the app server can save trust for a
project that has no recorded choice. Later sessions can then load the project's settings. Leave explicit saved choices
alone. A session's own sandbox or container always gets the override (R-WCNA4).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_profile_carries_each_override_only_when_present,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::codex_direct_trust_uses_only_the_launch_directory,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_codex_launch_carries_its_overrides_in_a_per_session_profile,
review

### R-C8CGS: The trust switches' help

On both Codex pages, explain what can happen with the switch off. For a project without a saved trust choice, Codex
(Farhelm) with write access can save trust automatically before the first message. Later Codex sessions can then load
the project's settings (R-ZED3J). The switch's help also distinguishes the temporary profile for terminal Codex from the
launch option for Codex (Farhelm).

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::codex_direct_links_to_the_one_folder_trust_switch,
review

### R-V4SDY: The costs of injected Codex hooks

Beyond R-T520N (a documented vendor line is the accepted exception to hook invisibility): both costs are accepted
deliberately and scoped to the launches that carry the injected flags, not to Codex launches in general. On those, Codex
prints a hook-trust warning line above its composer, and with trust bypassed any hook the user has in that same
configuration home but has not trusted runs too. This is accepted only until hook installation becomes an explicit step
surfaced to the user, where the user is told what is being installed and accepts specific hooks; after that, launches no
longer pass the per-launch bypass (R-TNYV2).

enforced_by: review

### R-40RP3: Trusted project hooks on injected launches

Codex loads a project's hooks only once the folder is trusted (by Farhelm's Codex trust setting or the user's own answer
to Codex's trust prompt). This is accepted only until hook installation becomes an explicit step surfaced to the user,
where the user is told what is being installed and accepts specific hooks; after that, launches no longer pass the
per-launch bypass (R-TNYV2).

Why: trusting a workspace already hands its Codex configuration, MCP servers included, the ability to run commands, and
skipping injection there would drop conversation identity, and so resume, for trusted checkouts.

enforced_by: review

### R-MV6RX: Codex identity arrives at the first prompt

Beyond R-K9YVJ (Codex, Muse and Antigravity report at the first prompt): Codex fires `SessionStart` at the first prompt
rather than at process start, where Claude's report arrives at startup.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_never_prompted_codex_restart_says_when_restart_becomes_available,
review

### R-RA2K6: The credential is not foreground proof

Codex admission needs process and record proofs as well (R-33R2M, R-X97H8, R-BT2N4).

enforced_by:
test:crates/farhelm/tests/e2e/codex_identity.rs::nested_native_codex_reports_cannot_replace_the_foreground_conversation

### R-33R2M: The Codex corridor

The hook records its own process ancestry, which the supervisor anchors at the session's agent terminal's root process.
The reporter must spell the installed invocation (`<farhelm> internal hook …`). An interactive shell or a script that
invokes the hook reports for its own process. Renamed Codex executables work. Resident launchers, scripts, shells and
package managers above the emitter are launch ancestry and work with this rule.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::a_renamed_codex_image_can_emit_the_hook,
test:crates/farhelm-supervisor/src/procs.rs::a_package_wrapper_above_codex_is_launch_ancestry,
test:crates/farhelm/tests/e2e/codex_identity.rs::resident_codex_launcher_captures_and_resumes_its_child

### R-X97H8: The Codex pin

A child that runs a valid hook before Codex reports can become the first pinned process. Once the parent has a pin, a
descendant cannot take over its conversation.

Known gap: with no pin, a shell or a nested Codex can report first.

enforced_by:
test:crates/farhelm/tests/e2e/codex_identity.rs::a_shell_child_can_report_first_until_its_codex_parent_reports,
test:crates/farhelm/tests/e2e/codex_identity.rs::nested_native_codex_reports_cannot_replace_the_foreground_conversation

### R-5BT5N: Releasing a dead Codex pin

A pin whose process is gone, reused or non-running releases for a fresh emitter only if the pin is absent from the new
report's chain, after ancestor correction is considered. Descendants cannot inherit authority after its exit: a
descendant whose report still contains the pinned process stays refused even after that process exits.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_blocks_rivals_and_releases_only_outside_a_dead_chain

### R-BT2N4: Ancestor correction

The notification explains what a Restart before the correction could have resumed. An ancestor's source-less `Stop` can
make this correction too. An unverified record or ancestor changes nothing, and a not-yet-resumable ancestor `Stop` is
acknowledged without effect.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_ancestor_correction_is_verified_and_notified_once,
test:crates/farhelm/tests/e2e/codex_identity.rs::child_first_codex_capture_corrects_and_resumes_the_parent

### R-WB6GW: Codex runtime and thread identity

Farhelm verifies the exact reported transcript's root-session metadata. The durable locator keeps the runtime session
identity separate from the persistent thread identity, and Resume substitutes the persistent thread ID.

Accepted gap: Farhelm follows a conversation only when Codex stamps it as started by its terminal UI, by `codex exec` or
through an app server (R-B30XK). A conversation started by a program that drives Codex as an MCP tool, or one Codex
records with an unknown source, is never adopted, whether the user resumes it in a new session or from inside Codex:
Restart then resumes the conversation Farhelm last knew, or is not offered. Neither source is known to be unsafe. They
stay refused because what Codex writes for them has not been examined.

Why: process ancestry alone cannot distinguish threads sharing a process.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::codex_rejects_internal_metadata_even_when_its_runtime_id_matches,
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_verified_codex_locator_resumes_its_persistent_thread_not_its_runtime_session

### R-DJSKB: The pin's lifetime

enforced_by: review

### R-F4K1G: Unrelated rejected reports

enforced_by: review

### R-PBPAY: `/clear` switches identity

The switch happens even when the new transcript is not yet persisted.

enforced_by: review

### R-EFH4B: What a Codex `Stop` may do

Beyond R-BT2N4: a source-less `Stop` from the pinned process can confirm only an ownership-proven, unready locator with
no established thread, for the same runtime and a compatible exact path, once the file exists; it may fill an absent
path. Its ready or already withdrawn bindings return before vendor I/O, and it cannot select another conversation or
recheck an already resumable binding.

Exception: a recorded ancestor's `Stop` instead verifies its own record as a selection and corrects only when resumable.

A `Stop` acknowledged without effect writes no pin.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_pending_clear_promotes_only_its_exact_unchanged_transcript,
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_blocks_rivals_and_releases_only_outside_a_dead_chain,
test:crates/farhelm/tests/e2e/codex_identity.rs::nested_native_codex_reports_cannot_replace_the_foreground_conversation,
review

### R-CFPB4: Compaction

enforced_by: review

### R-WVNE3: Reports across a supervisor outage

Selection is the `SessionStart` report and confirmation the `Stop` report; both are applied when the supervisor returns.

enforced_by: review

### R-GJ39Y: Sessions from before the `Stop` subscription

enforced_by: review

### R-MDMWV: Custom Codex homes

No directory scan or home inference takes part, so a configured custom home works without becoming a second source of
truth.

enforced_by: review

### R-E5EFM: Historical bare Codex IDs

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_legacy_bare_codex_thread_never_offers_resume,
test:crates/farhelm-supervisor/src/service/core.rs::a_historical_codex_row_without_provenance_offers_no_resume_after_reload

### R-BBB1K: Missing or changed evidence refuses Resume

enforced_by: review
