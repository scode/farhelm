# Directly integrated agents: internals

Rules for changing the supervisor's direct-agent runtime: its three layers, how it adopts a host, when it checkpoints,
how viewers get a consistent view, which parts of a checkpoint are frozen, the lifecycle verbs' direct-agent side
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs`), and what an orderly supervisor stop and the startup
reclaim do with agent hosts.

## Summary

**Layers**

- R-CR9TC: Only `agent_kind::direct_driver` selects the protocol driver and any adapter. A checkpoint must match the
  launch's driver. The runtime owns I/O and wakes the driver for outstanding requests after journal replay. Keep setup
  and clear deadlines through adoption (limits and expiry by protocol in detail).

**Adoption and checkpoints**

- R-0PMVC: When Farhelm can't recover a chat, explain the cause for the action that failed. Distinguish a missing save
  here, one Farhelm can't read and one a newer version wrote. Explain when Farhelm can't verify ownership. Keep format
  and decoder details in supervisor logs without conversation contents. Before suggesting Delete, explain that it
  removes the session and its Farhelm history. Never assume the agent has another copy. Deleting the whole sandbox or
  container removes its files too.
- R-KMFRF: Adoption requires an `Info` tag naming this session's current agent at the row's generation or earlier
  (R-6F34G). Refuse checkpoint sequence 0 or an unpinnable running child (R-KQHJK), then read from the checkpoint offset
  with the checkpoint record first (failed-run identification and deferred-output re-reads in detail).
- R-QNCX4: Checkpoint on state change after 2 s or a quarter journal of output, immediately after user input, an
  addition to the undelivered list, a switch to a cleared conversation or a change in root confirmation, and in state
  order; encode/decode on the blocking pool.

**Viewers**

- R-05KGH: Take a viewer's snapshot, prompt record, undelivered list and receiver in one lock, only while connected and
  while no conversation switch, root confirmation change, prompt return or queue removal awaits publication. Replace the
  channel on re-adoption, transcript replay, checkpointed fresh conversation or a host refused for good or gone.
  Withhold viewer events and refuse attachment for retry until a checkpoint holds a live permission change, Compact
  admission or a user's cancellation of Compact before handoff (R-650Q4).

**The checkpoint body**

- R-FTVTY: Runtime and driver fields are frozen and refuse unknown fields; embedded direct-agent stream parts
  (transcript, metadata, plan) decode tolerantly.

**The lifecycle side**

- R-1PMHJ: Only the state-directory owner contacts or adopts an `agent_host` run (using the confirmed socket, a launch
  record under R-HQJ57 when the launch is unconfirmed or a later one is recorded, or the host a refused Restart or
  in-place Replace read under R-BQ832) without repeating input. Confirm a recorded socket only for a tag matching the
  launch and current agent. Permanent refusal cannot establish liveness for Stop, Restart, or ended-agent Delete
  (detail).
- R-BQ832: Restart (and Restart with) refuses unsafe runs. A Codex resume requires verified capture and a matching goal
  decision. An unnamed Restart refuses an unconfirmed Codex or Claude root or a mismatch with the conversation whose
  transcript it would carry, even for a clear no accepted checkpoint holds. It also refuses a mismatch with the last
  conversation seen before the host went, even across starts of the same agent that have yet to open one, except for a
  clear lost with that host. Only ACP can keep the matching pair when a clear finishes later. Refuse a Codex or Claude
  Restart whose capture changed (R-BPTZ2). Restart settles all other recorded agent launches of either kind (and current
  launch when no runtime). Refuse before stopping anything if another agent's host answers at the row's generation or
  later. Read only the current agent's history and work. Without consent, refuse and reconnect if that reading shows
  work. Include each settled terminal launch's scope in the sweep even if its host is gone. End any such host only after
  a confirmed sweep. Restart re-checks consent and state as the old runtime closes (including confirmed background work
  while Waiting), sweeps pinned trees, starts a fresh host carrying the prompt record and undelivered list, transcript
  (after an unconfirmed launch no runtime caught up with, from that agent's newest settled host), evidence of an
  interrupted preferred load (R-A6JEC), conversation and (on plain Restart) any persisted model/effort overrides, and
  ends the old host while keeping shell tabs (Restart with clears the overrides, refusal and unwind matrix in detail).
  An in-place Replace between directly integrated agents carries only the undelivered list with its warnings (detail,
  R-6T2HM). With consent to end an agent Farhelm can't judge, proceed without what can't be read (R-FWBYQ).
- R-BYFGV: Stop blocks new input except queue-only stops (R-HCKBW) atomically with its liveness and work check. Release
  the block on refusal or failure before the reap completes. Once reaped, keep it until the exit is observed. Stop
  sweeps the pinned child tree and keeps the runtime and host open for the final transcript. Delete preflights all
  recorded runs without displacing the active runtime, sweeps every verified child tree, and ends the runtime and
  verified hosts over kept connections, else by verified signal (an unanswering recorded host only on unconditional
  Delete; detail).
- R-K32D7: Ticker and Restart commit protocol-reported conversations and settled mid-session model/effort overrides
  under the capture claim. Withdraw the old capture durably before showing a fresh Codex or Claude root. Writes check
  the generation and never come from a restored core still catching up (detail) or an uncheckpointed clear. Each
  reported conversation is tried once per runtime, except after a store failure or withdrawal of a successful capture.
  Settings writes also check the confirming report's position, even for the same choices (detail). Restart refuses on a
  failed settings write. Hook reports are refused. Uncontinuable runs capture no new conversation and withdraw Restart
  of that launch (detail). For Claude withdraw before sending Clear and restore on definite refusal (R-S249S).

**Supervisor stop and start**

- R-4TAK1: Orderly stop closes runtimes after the hold wait (ones published mid-stop at once), leaves agent hosts
  running, and asks for a final checkpoint within its deadline only for unsaved input, permission changes or expiry, or
  changes to the undelivered list.
- R-45HRB: Startup reclaim ends only agent hosts tagged for unknown sessions; it also fences record-only launches and
  clears ended ones, leaving pending Restart cleanups to their retry (limits in detail).

## Rules

### R-CR9TC: Three layers

The runtime knows the host, the checkpoint, the transcript and the viewers, and no protocol. A `DirectAgentDriver` turns
protocol messages into stream events and the user's actions into protocol messages without doing I/O. For ACP,
Antigravity's adapter holds what the vendor needs beyond the protocol. Codex has its own app-server protocol and keeps
those decisions in its driver. Claude (Farhelm) speaks to the SDK adapter. Its checkpoint cannot identify a terminal
Claude session or select a driver on its own. Shared code never compares harnesses (the agent_kind module docs' map,
R-48XTJ).

The driver gives the runtime its earliest outstanding deadline in Unix milliseconds. Wake even on a silent stream. Check
again under the runtime lock before handing over input, including on a busy stream. Wait for journal replay and room for
a whole step first. A reply or exit may already be in the journal. Leave broken startup input to R-650Q4's grace period.
Codex initialization and Claude SDK loading allow 30 minutes because they can wait on checkout preparation. Codex allows
60 seconds for each subsequent setup request. Claude allows 60 seconds total for opening the Query and checking auto. An
expired mandatory setup request fails the exchange and asks for an immediate checkpoint. Expiry of a Codex clear
abandons the candidate. An ACP clear has no time limit. It waits for the agent's answer, lost output, a broken stdin or
a stop (R-BWGME). Only a candidate whose saved settings cannot be read is due, as soon as replay is done (R-AE47K). On
Claude keep watching for a reset after timeout (R-BWGME). All history reads after a gap share one deadline (R-2G0T3).
Adoption never renews a deadline.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::exactly_the_direct_agent_kinds_have_a_driver,
test:checkpoint/tests.rs::claude_adoption_requires_the_matching_launch_kind, test:claude/mod.rs::timeout_is_terminal,
test:claude/mod.rs::readiness_must_match_the_launch_kind, test:claude/mod.rs::adopt_during_setup_and_during_prompt,
test:runtime/tests.rs::an_unreadable_candidate_releases_a_prompt_only_after_replay,
test:acp/tests/clear.rs::a_healthy_clear_always_switches_after_the_last_reply,
test:runtime/tests.rs::an_unanswered_handshake_expires_after_replay_at_its_original_deadline, review

### R-0PMVC: Explaining a failed recovery

Opening the chat, opening a terminal beside it, Stop, Restart and Delete can all encounter the same failed recovery.
Name the action that failed and what Farhelm knows. Finding no save here says nothing about other copies. Distinguish
that from a save Farhelm can't read and one written by a newer version. A newer process identity can require an update
even before Farhelm can check the save. Say when the process belongs to another session and when Farhelm simply can't
verify ownership. Leave the process alone in both cases. Keep versions and safe decoder diagnostics in the supervisor
log. A parser error can quote the conversation, so report its category and position when available.

Keep the remedies specific to the action and evidence (R-BQ832). Before suggesting Delete, explain that it removes the
session and its Farhelm history. The agent may have no copy of its own. Where the app can offer separate consent for one
session, distinguish it from removing a whole sandbox or container from Hosts. The latter removes all its sessions,
their Farhelm history and all files in the environment. For an environment Delete the supervisor supplies the cause and
the helm adds the applicable advice.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::checkpoint_diagnostics_keep_positions_without_quoting_input,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_unreadable_checkpoint_leaves_the_host_alone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refusal_offers_delete_exactly_where_delete_ends_the_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recorded_error_allows_delete_only_for_the_verified_agent_with_an_unreadable_checkpoint,
review

### R-KMFRF: Adoption

Every agent host is started with an initial checkpoint, so a fresh start and a re-adoption take the same path, and a
host with no checkpoint is one this supervisor did not start. The host's tag must name this session's current agent
(R-6F34G) at the row's launch generation or an earlier one. After a Restart that failed definitively, the row keeps the
generation it claimed while its address names the previous host (R-BQ832), as terminal rows adopt such a host. Undoing
an in-place Replace takes the generation after that. When a Restart's undo could not be saved, the row has no address
and the running supervisor's runtime reads the previous host all the same (R-BQ832). After an in-place Replace whose
undo could not be saved, nothing reads the previous agent's host. The runtime does not rely on the host answering two
`Info`s around a `Read`.

Before the `Read`, the runtime pins the host's child: it reads the child's process between two `Info`s that both say the
child runs, and holds that identity as the root Stop, Restart and Delete sweep from
(`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, R-KQHJK). A host that says its child runs while the child
cannot be read is not adopted: the connection is given up and retried, the link unavailable meanwhile, as a terminal
host's adoption refuses one.

For a permanent checkpoint failure, keep the identity derived from that tag (R-JGQCF). A reconnect that retains an
earlier core can use the identity only if both agree. A transient loss, a refused tag or a missing checkpoint supplies
no identity. Identifying a launch says nothing about liveness (R-1PMHJ) and permits no input (R-HADPJ).

Agent output deferred for lack of room (`CONTRACT.md`, R-PS4ZX) is read again the same way, keeping the runtime's state:
a checkpoint is stored at the deferred offset or, for an unfinished Codex reply, at the start of that line. The journal
supplies the prefix on adoption so a checkpoint never needs raw configuration or history pages. Skip interleaved stderr
already accounted for in the checkpoint. A new connection asks `Info`, and a `Read` from the checkpoint offset starts
with that checkpoint's own record, which the runtime passes over by its sequence number, and repeats the exit and the
streams' closing it had ignored. Input the old connection left in flight is settled from that `Info`, as on an adoption.
Keeping the state is what keeps the viewers attached and the conversation reported through it; a re-adoption would
rebuild the same state from that checkpoint, so the new connection seeing any other tag or checkpoint falls back to one.
That new connection is a contact like any other: a runtime already closed when the checkpoint is stored makes none, and
the socket directory is checked first (R-9K9QQ), a refusal ending the connection as any refused reconnect does.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_whose_undo_cannot_be_saved_leaves_the_session_usable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_cannot_adopt_another_agent_at_its_own_generation,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_close_after_the_run_was_dropped_still_compares_the_run_it_showed,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_flooding_agent_is_read_again_once_it_reads_its_input,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_fresh_run_starts_its_protocol_and_serves_viewers,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::claude_adopts_the_second_turn_without_repeating_input,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_refused_reconnect_must_identify_the_same_run_as_the_retained_error,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::reading_deferred_output_again_checks_the_socket_folder_first,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_keeps_its_previous_host_adoptable_under_the_new_generation,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_whose_running_child_cannot_be_pinned_is_not_adopted

### R-QNCX4: Checkpoint cadence

A checkpoint is what a restarted supervisor resumes from, so its cadence bounds how much replay a restart costs, and its
order is what keeps a later state from being overwritten by an earlier one. Write-ahead delivery (R-650Q4) waits for the
host to accept the checkpoint that records a message before the message is sent. A conversation clear's switch to the
new conversation waits the same way before it is published (`CONTRACT.md`, R-BWGME), so the step that makes it
checkpoints at once too. Adding an undelivered prompt also asks for a checkpoint at once. Until the host accepts it, the
viewer cannot count on finding the entry again after a supervisor restart (R-ACCKR).

A change in root confirmation asks for a checkpoint at once. Publishing an unconfirmed root also waits for the previous
capture to be withdrawn (R-K32D7).

enforced_by: review

### R-05KGH: Consistent viewers

Withhold viewer events and refuse attachment for retry until a checkpoint holds a live permission change, Compact
admission or a user's cancellation of Compact before handoff (R-650Q4).

A re-adoption rebuilds the state from the host's checkpoint, which may differ from what a viewer was shown; ending the
old receivers is what makes every viewer attach again and get the rebuilt state. A `session/load` replay starting or
failing replaces the transcript in place, which live events cannot carry to a viewer holding the old one, so the channel
is replaced then too. A replay that finishes only drops the transcript it set aside, which no snapshot shows, so viewers
that attached during the replay keep their receivers.

A snapshot is taken only while the runtime is connected to its host. A core kept across a lost connection, or one being
caught up with its host (R-K32D7), is not being kept current, and the re-adoption that follows replaces it and ends its
viewers anyway; a viewer attached meanwhile would hold a snapshot that is already stale. A runtime that finds its host
unusable for good (a checkpoint it cannot read, a tag that is not its session's) will never read it again, so no
re-adoption ends those viewers: it drops the core and replaces the channel then. Its published status keeps the core's
last report, which holds the run's YOLO latch (`CONTRACT.md`, R-3CZP5), any recorded failure (Error), and any witnessed
exit for the launch's hold wait (R-PZH2F); the permanent refusal (retained even after the runtime is later closed) makes
every non-Error status read as authoritative Unknown (`CONTRACT.md`, R-N0Z5E). A host that is gone sends nothing more
either, so the runtime drops the core, replaces the channel and marks its link gone in one step, and an attach is
refused from then on; a Restart then has no transcript to carry from this runtime
(`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-KTME5). A host refused for good is retired in
the same one step. What a later read still needs is kept: the prompt record and undelivered list, the last accepted
model and effort, the agent's last error output, whether it can continue a conversation, the conversation it last named
and whether it left output unread. Keep the ID of an interrupted preferred load separately (R-A6JEC). A marked Replace
checks the last conversation and the unread output flag (`crates/farhelm-proto/CONTRACT.md`, R-M429Y). Only that check
needs the unread output flag. Once the host is gone, an unnamed Restart's refusal (R-BQ832) and the listing (R-09ZDC)
also use the last conversation.

A conversation clear (R-BWGME) empties the transcript in the step that switches to the new conversation, and replaces
the channel once the host has accepted a checkpoint holding that step, so the events the step adds (the new
conversation's metadata) reach only viewers attached after it. Until then nothing is published: the viewers keep the old
conversation and their receivers, the events of that step and later ones wait, and an attach is refused, to retry, since
a runtime rebuilt from an older checkpoint can still end the clear in the old conversation (`CONTRACT.md`, R-BWGME). A
removal from the queue at the user's request (a retraction) is held back the same way until a checkpoint holds it
(`CONTRACT.md`, R-650Q4): nothing is published and an attach is refused meanwhile, since the snapshot would already show
the queue without the removed prompts. Then the held events go out on the same channel, the queue update carrying the
change (`CONTRACT.md`, R-ZE9PQ), unless the clear also replaced the transcript. Otherwise viewers keep their receivers
until that step and on a refusal.

Hold events and refuse attachment during a change of root confirmation too (R-K32D7). On a Codex clear the old
attachments become stale at acceptance of the candidate. Wait for durable withdrawal of the old capture before
publishing the new root, even on adoption of the checkpoint containing the switch. A change in confirmation alone keeps
existing viewers on the same channel.

Returning a rejected prompt to its sender waits for a checkpoint like a retraction, even when it already left the queue.
Remember the sending attachment only while the prompt is open. Forget it on takeover. A viewer settling its outbox from
a snapshot gets the open turn number for each record entry that belongs to that turn, even when the transcript has lost
the row (R-ACCKR).

enforced_by: test:runtime/tests.rs::compact_requires_the_idle_target_and_a_saved_admission,
test:runtime/tests/codex.rs::a_candidate_and_its_first_prompt_survive_both_commit_boundaries,
test:runtime/tests.rs::one_prompt_has_one_fate_with_steering,
test:runtime/tests.rs::a_refusal_survives_a_full_or_closed_private_channel,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::interrupted_catchup_keeps_a_lost_clear_without_publishing_it,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_checkpoint_proves_a_clear_even_if_the_displaced_core_missed_the_ack,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_lost_clear_hides_the_old_id_but_still_blocks_bulk_replace,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_host_leaves_both_conversations_for_restart_with,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_host_names_an_unsaved_conversation_only_when_recordable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_lost_conversation_appears_only_once_the_host_is_gone,
test:runtime/tests.rs::a_lost_host_leaves_the_interrupted_load_for_restart,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_reader_woken_by_a_gone_host_never_finds_its_run,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_retired_run_keeps_its_last_error_output,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::retiring_a_run_publishes_its_final_status_with_the_link,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_readoption_ends_its_viewers,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_that_becomes_unusable_ends_its_viewers,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_dropped_core_still_says_its_agent_continues_no_conversation,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_that_goes_away_ends_its_viewers_and_drops_the_run,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::the_phase_reaches_viewers_through_snapshots_and_live_changes_alone,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_transcript_replay_ends_the_viewers_attached_before_it,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_retraction_reaches_viewers_once_a_checkpoint_holds_it,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_starts_an_empty_transcript_and_stays_idle,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_attach_waits_for_the_cleared_conversation_to_be_saved,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_that_does_not_happen_keeps_the_transcript_and_its_viewers,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_attach_waits_for_a_retraction_to_be_saved, review

### R-FTVTY: Frozen and tolerant parts

The stream's types follow the protocol version and can gain fields and variants; a checkpoint written by a newer
supervisor's runtime must still be read by this one where the frozen parts allow (R-AE47K).

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::restoring_reads_stream_parts_tolerantly_and_frozen_parts_strictly,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::unreadable_events_become_one_notice_and_the_rest_are_kept

### R-1PMHJ: Re-adoption and its evidence

The row's `terminal_kind` (`agent_host`, R-GYJQN) is what tells the reload to look for an agent host rather than a
terminal host, and the confirmed socket identifies the run. If the address is empty, reload and a keyed retry use the
session's recorded launch evidence under R-HQJ57: the record of the row's own launch generation, while that launch is
still awaiting confirmation. Before that, reload checks later launches left by an older database, newest first. It moves
the row to the first one still present only if verified as the current agent's and adopts the host from that same check
(R-HQJ57). The socket the record names passes the socket folder check (R-9K9QQ), and its host's tag must name the
session, current agent and that launch generation before the socket is confirmed in the row and a runtime adopts the
host. The adopted runtime resumes from the host's checkpoint (R-650Q4), so it retries only input the host never
accepted. A Restart or in-place Replace refused because it found the agent working adopts that host the same way
(R-BQ832). An in-place Replace refused because the requested conversation's goal changed also reconnects the idle chat
it read.

While the launch directory cannot be listed in full, reload asks a confirmed row's socket once, under the same folder,
tag and checkpoint checks, and starts a runtime only if the host reports its agent still running (R-6EKEX). Once the
directory can be listed, recovery finds hosts as a reload does (R-WQRM7). Never choose a stale run on uncertain
evidence, scan agent hosts for a session or repeat its prompt. A supervisor that does not own the state directory (a
handoff candidate) starts no runtime and contacts no host, since a connection would take the host over from the owner's.

The evidence maps the runtime's view onto the ordinary liveness answers: an exit the agent reported while the runtime is
not closed and has not refused its host for good is the agent dead with its host owned, a host nothing serves is
absence, a connected runtime with state is the agent live, and anything else (connecting, unreadable, permanently
refused, closed) is unattributed, which concludes nothing. A directly integrated agent with no runtime is unattributed
too, unless there is proof that no host is left (R-CF6Z6), so observing a launch that recovery has not resolved never
records its launch failure as an Error with no address, whose host no reload would adopt. Accepted gap: a launch still
awaiting confirmation stays unattributed even when the reload finds no launch record or finds the host gone, so it lists
as Unknown, without its launch failure, until something else settles it (a reboot, a keyed retry, Restart or Delete). A
reload also follows the launch record of an Error with no address and no such proof, only to learn whether a host is
left: it adopts nothing, signals nothing and changes no row. A retried create reads the same evidence through the launch
record (R-M9NRD).

The observer keeps a witnessed exit and its code across a reconnect. That exit still settles the launch's hold wait
(R-PZH2F) even after permanent refusal. After a permanent refusal, however, the exit says nothing about the host now
answering: `direct_evidence` returns `Unattributed`, the session lists authoritative Unknown unless Error applies
(R-N0Z5E, R-BDDCN), Stop and Restart still refuse (R-BQ832), and guarded Delete refuses with the permanent cause rather
than letting the exit satisfy its ended-agent guard (R-JGQCF).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::launch_directory_recovery_keeps_a_live_chat_and_finds_a_later_one,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_replace_reconnects_the_idle_chat_it_read,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unlisted_chat_at_the_saved_address_must_be_the_same_agent,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_chat_of_another_agent_blocks_restart_but_not_confirmed_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_cannot_adopt_another_agent_at_its_own_generation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_working_chat_requires_consent_before_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_direct_host_needs_only_one_probe_before_its_first_status,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_direct_agent_s_evidence_follows_its_runtime_and_concludes_nothing_unread,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_hold_wait_takes_a_witnessed_exit_whatever_became_of_the_runtime,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_host_s_guarded_delete_names_the_delete_that_works,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_agent_launch_record_round_trips_and_refuses_other_formats,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_supervisor_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_adopts_an_unconfirmed_launch_without_repeating_its_prompt,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_never_takes_another_launchs_host_for_an_unconfirmed_launch,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retried_create_adopts_an_unconfirmed_launch_once_its_socket_folder_passes,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retried_create_adopts_an_unconfirmed_launch_its_scope_already_settled,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_launch_whose_confirmation_fails_is_confirmed_at_the_next_start,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retried_create_adopts_its_launch_when_the_confirmation_cannot_be_written,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unresolved_launchs_failure_report_does_not_abandon_its_host,
test:crates/farhelm-supervisor/src/service/status.rs::a_direct_agent_without_a_runtime_is_absent_only_with_proof_of_no_host

### R-BQ832: Restart

Count confirmed background work as working even while the session reads Waiting (R-N0Z5E). Check for consent to stop
that work both when deciding and under the input lock at close. A wait alone or incomplete tracking alone doesn't
require that consent. A fresh host inherits neither outstanding decisions nor live worker state from its predecessor.
Those survive adoption of the same host (R-AE47K).

Apply R-KA324 to every Codex resume, including a named Restart with or a named in-place Replace. Check the current
durable capture, other possible owners and a fresh app server's metadata before stopping the agent. Require the decision
for the same thread, launches and goal state, including explicit consent on the owning helm for an active or unknown
goal. An unchecked thread cannot qualify even with consent. Repeat the checks before resuming. A failed check never
substitutes a fresh start.

A pending Codex clear, or a pending ACP clear that has not switched, alone leaves Restart available on the old
conversation. Keep a copy of prompts held for the result as undelivered if Restart closes the runtime while they still
wait. Once the run switches to the candidate the old ID cannot satisfy a new Restart (R-K32D7).

Plain Restart takes both selectors for `LaunchPlan` from the session's stored `direct_config_overrides` if present
(exact IDs, R-A6JEC), otherwise from the launch. The decision-time commit (R-K32D7) is the cutoff. A switch while
Restart settles earlier launches comes too late for this Restart, much as a later ACP clear does for the conversation
decision (R-BPTZ2). After a host reboot the same stored pair works without a runtime or a transcript to carry. Restart
with always uses the submitted launch and clears the pair when it opens the generation, even for an identical launch.
Only a definitive failure restores it (R-C0AHZ).

An unconfirmed Codex or Claude root refuses an unnamed Restart even if the caller still has the previous capture. The
root ID in a checkpoint is enough to address the live thread but cannot supply a missing capture. Otherwise the
conversation is the one a named Restart with gives (R-RG0ME), else the captured one, or the runtime's own resumable
conversation when its capture has not been committed yet. With none of these, Restart is refused (R-S249S). Refusals
come before anything stops: a switch between a directly integrated agent and a terminal agent, and a runtime that cannot
tell whether its agent runs. One still connecting or reconnecting, which includes catching up with the host's output
after its checkpoint (R-K32D7), is refused with "try again shortly", as Stop refuses it. A runtime whose host is gone
has no transcript of its own to carry. It carries the prompt record and undelivered list (`CONTRACT.md`, R-ACCKR) and
the ID of an interrupted preferred load (R-A6JEC). When reopened after a failed Delete or Restart without ever adopting
the host, it carries those of the closed runtime. Restart goes ahead from the captured or named conversation.

The ID advice below, including for earlier launches, applies only to agents that accept a named conversation. Claude
(Farhelm) omits both IDs and suggests a new session when retrying cannot help.

The exception is an unnamed Restart when the last conversation the runtime reported (R-05KGH) differs from the captured
one. Farhelm can't count on recording it any more, so Restart refuses and names both IDs in full for Restart with…. If
the capture would refuse the unsaved ID, the refusal says it cannot be recorded and names only the captured one. With
nothing captured, the refusal names the unsaved ID when the capture would record it. The refusal describes it as the
last conversation Farhelm saw. The supervisor forgets that unsaved ID when it restarts. After that, Restart goes ahead
from the captured one. A runtime still connecting, reconnecting or done retrying gives its own refusal instead.

Keep that observation across attempts to restart the same agent. Use it when an ambiguous failure leaves no runtime
(R-NKQG2). If the new run has yet to open a conversation or failed before opening one, use it while the runtime is
connected and once its host is gone. A connecting, reconnecting, closed or permanently refused runtime doesn't use it. A
run known to continue no conversation keeps its own refusal for that same launch and shows no unsaved ID in the listing
(R-A6JEC, R-09ZDC). An unnamed Restart with a different launch still checks the previous observation against the kept
capture. The ID a named Restart with asked for is no evidence that it opened (R-C7SQB). A report from the new run
supersedes the old observation even if it matches the capture. Losing a later clear with its host does not bring the
previous run's observation back. The previous observation can only explain or refuse an unnamed Restart (R-09ZDC) or
name the old conversation in an in-place Replace's notification. It never supplies a capture, chooses a conversation or
transcript, restores a launch (R-C0AHZ) or changes a marked Replace's checks (R-M429Y).

A runtime that had switched to a cleared conversation that no checkpoint the host accepted holds yet when its host went
carries no transcript and no conversation: nothing will save that switch, so the clear ended with the host
(`CONTRACT.md`, R-BWGME). A runtime held back because its host's socket directory is refused (R-9K9QQ) is refused too,
but waiting does not change that, so Restart and Stop check the directory again when asked and, while it is refused,
name it and what is wrong with it instead; one that cannot be checked at all is reported as such, with the error. A
Restart that names no conversation is refused when the runtime's conversation is not the one it would resume, since the
transcript it carries is the runtime's: one conversation would be resumed under another's transcript, and after a clear
(R-BWGME) the one resumed would be the one the user left. The refusal is decided when Restart reads the conversation and
the transcript together to choose what to carry (`DirectAgentHandle::restart_decision`). On ACP, a clear the agent
completes after that, while the earlier launches are settled with the runtime still open or as the old run closes and
stops, does not reopen that choice: the run is read again once closed, and its later transcript is carried only while it
is still the chosen conversation's, so Restart resumes the conversation it chose with that conversation's own
transcript, from the decision if not from the close (R-BPTZ2). The exception is a clear whose unsaved conversation went
with its host, as above: the close reads no conversation, and only the prompt record and list go on, with a warning for
each prompt settled at the close (`CONTRACT.md`, R-ACCKR). Such a clear can still end the Restart through the later
checks: a prompt it held that sets the agent working before the close is refused without consent (below), and a capture
of its conversation before the new generation is claimed makes the relaunch's comparison with the recorded conversation
refuse it, after the old agent was stopped (`CONTRACT/sessions-restart.md`, R-BPTZ2). While the run's host still
answers, for a conversation the capture would record (a clear that finished after the decision-time capture, or one
whose new conversation no checkpoint the host accepted holds yet, R-K32D7) the refusal says to try again shortly; for
one it refuses, which can never be resumed, it says so and names the captured conversation as the one to name. One that
has stopped retrying its host is refused with or without consent, sweeping nothing and leaving the host untouched
(R-HADPJ), and the refusal names only what the user can do about the cause. Delete ends a recorded host when its tag
reads as this session's or, on unconditional Delete, when the recorded host does not answer usefully
(`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, R-FYA95, R-JTD92), and still refuses foreign or unreadable
tags, so a refusal names Delete exactly then: for a checkpoint a newer Farhelm wrote, updating Farhelm on that machine
or deleting the session; for a tag of a newer version, updating Farhelm only; for another session's tag or one this
build does not trust (not Farhelm's, malformed, version 0), the cause and that Farhelm leaves that host running, with no
way out; for any other cause, deleting the session. Where the host belongs to this session but cannot identify the
failed run, and the row does not show that the agent ended, explain how to delete it from an Error row. Delete it on its
own in the app, which can ask for unconditional consent (R-JGQCF), or, for an environment session, delete its whole
sandbox or container from Hosts. Stop refuses it the same way.

Restart settles a copy of the record and list as at the end of a run (`CONTRACT.md`, R-ACCKR). Any prompt a clear still
holds counts as undelivered. The new run starts with an empty queue and continues the record's ID and acceptance count.
If Restart fails, the old run still has its original queue and record. When a failed start leaves no runtime or one that
never adopted the replacement, keep the previous prompt record and list as a fallback if no host supplies them. Never
send those prompts to the replacement. Delete and a Replace that creates another session discard both the record and the
list with the session.

An in-place Replace reads the newest host where Restart would. When the new agent too is directly integrated, carry only
the undelivered list with its warnings. Start a new record. Never send those prompts automatically. With consent to end
an agent Farhelm can't judge, proceed without what can't be read (R-FWBYQ).

Before the old agent is stopped, settle the session's terminal launches too (R-RZ3CE). Fence each start, accept only a
gone host or the recorded agent launch, and pin its running child over the verified connection. Sweep the launch's scope
even for a gone host. End the terminal host over that connection only after a confirmed sweep. An unconfirmed end
refuses Restart just as for a settled chat host that holds no transcript (below). No tab qualifies.

Every other chat host the session's launch records name (a failed earlier Restart's, R-SQ6T4, or after an ambiguous one
the previous run's) is settled as Delete settles it: its start fenced and, if it carries that launch's tag, its child
pinned over the connection its tag was read on, which is kept. The settle runs before the old runtime is closed, so the
runtime still takes input and its viewers stay attached meanwhile; it never connects to the host the runtime holds,
which a connection would take over (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-K6QFQ). Settling ends no agent
host: a host with any other tag, one that does not answer usefully, or one that says its child runs while the child
cannot be read refuses the Restart, saying to try again, with every host, record, runtime and viewer as it was. For
those failures the refusal names Delete only if that host carries this session's tag for another launch or a tab, which
Delete ends and the settle leaves alone.

Even a tag matching the session and generation can name another agent (R-6F34G). At the row's generation or later, such
a host answering during settlement refuses Restart with nothing stopped (R-RZ3CE). Say that another agent was started in
this session after the one shown, that nothing restarted and that the user can choose Replace in the app or Delete
(R-0PMVC). Say the agent may still run only if its host hasn't reported an exit. Suggest retrying only when waiting can
help. Earlier hosts of other agents are settled, swept and ended as usual. Never read their conversations, prompts,
transcripts or work status. The replacement already had consent to stop that agent and stopped it before recording the
next one.

A launch record that cannot be read refuses the Restart too, naming the record and the way out as R-M9NRD says, never
"try again". The running launch is the one whose recorded socket the replaced runtime reads, since its generation need
not be the row's, and it is the only launch left out. With no runtime, no launch is: the current launch's own record is
settled too (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-RZ3CE), since a launch never
confirmed that the reload or a retried create could not adopt (R-1PMHJ) may still be starting its agent, or run one in a
host nothing reads, which would resume the conversation beside the new one. Such a Restart checks the status of the
agent in the host it reads for the transcript. An agent whose status stays unknown is stopped unasked
(`CONTRACT/sessions-restart.md`, R-ZHVGQ). Its refusals never describe the process in the way as an earlier run's, since
it may be the current launch's.

When the row's launch was never confirmed (it has no address, `crates/farhelm-supervisor/src/store/CONTRACT.md`,
R-HSF8C, whatever outcome a later Stop recorded, or its session stands for a later launch the start could not read,
`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, R-6EKEX), there is no runtime, or neither it nor
the closed one it was reopened for ever caught up with its host, and another recorded host of the current agent is
settled, Restart reads the newest such host's checkpoint and the output after it over the kept connection, before
anything stops. It sends the host no input, stores no checkpoint, and drops the connection after reading. If the agent
is working without consent to stop it, Restart refuses before comparing conversations or stopping anything (R-2AHS7). It
reconnects that host, moving the row first for a later launch and confirming the address for either launch. A failed
move leaves it alone for the next attempt.

Accepted gap: with no live runtime to accept client input during conversation verification (including a Codex probe),
Restart relies on that one reading of the settled host. It does not check the host again before sweeping (R-BB0YW).

Carry the transcript, record, list and any interrupted preferred load from that reading, even if the agent exited during
replay. Settle open prompts in the copy, then add any unsaved prompts the closed runtime held that the host lacks, by
ID. Never restore entries the host already cleared or trimmed. Warnings for prompts settled during this read, including
at an exit found in the journal, follow the separator so a load can repeat them. A runtime that did catch up and then
lost its host carries no transcript: an older host's history would lack that run without saying so. Farhelm knows this
only while the supervisor runs: after a supervisor restart that leaves the session with no runtime, the older host is
read all the same, without the lost run's part. Output that waits for room (`CONTRACT.md`, R-PS4ZX) is not waited for:
what was read up to there is carried. A Restart that names no conversation is refused when that host is in another one
than it would resume. This includes a clear no accepted checkpoint holds, since the transcript already belongs to that
conversation. The refusal says that the previous launch was in a different, unsaved conversation and names both IDs in
full for Restart with…. If the capture would refuse that ID, it says that it cannot be recorded and names only the saved
one. A Restart that names one goes ahead (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`, R-RG0ME). If the
host stops being readable after the settle (no answer in time, a read error or a closed connection), Restart is refused,
saying to try again. The refusal speaks of the process holding the conversation, never a terminal host, and does not say
that it ended, which a lost connection does not show. It then adds that deleting the session is possible if retrying
keeps failing, what that removes, and that the agent's own copy, if any, stays unless a sandbox or container is deleted
with the session, without promising that Delete succeeds. It leaves that out when the session's Error has no identified
run and its agent is not shown ended, since a guarded Delete then refuses
(`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, R-1P2ZG). A host the settle cannot connect to, or that stops
answering before its child is read, is refused as above, in the same plain words for the cause but without this Delete
advice, since a guarded Delete refuses over such a host too (R-JTD92). An unreadable checkpoint is refused with its host
untouched (`CONTRACT.md`, R-HADPJ), and the refusal names Delete, and updating Farhelm when a newer one wrote it. A
clear whose unsaved conversation went with its host still carries no transcript.

The settle can take seconds, and a prompt sent meanwhile, or one a clear held until its new conversation opened
(R-BWGME), can set the agent working after the decision-time checks. So the old runtime closes in one hold of the lock
its input takes, and the refusals that depend on the run are made again from its state at that moment: an agent working
without consent to stop it (`CONTRACT/sessions-restart.md`, R-2AHS7;
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, R-BB0YW), and a runtime that cannot tell at that
moment whether its agent runs (connecting, catching up with its host's output included, reconnecting after its
connection was lost while its caught-up core is still installed, or done retrying its host; refused with or without
consent, as above), each in its decision-time words. A refusal there leaves the runtime running and its viewers
attached; only a fresh Restart, with the consent the refusal asks for, goes further. A closed runtime refuses input, so
nothing sent after the close is taken and then lost. Each viewer is taken off the session's attachments in that same
hold, so the closing stream's own reason cannot overtake the "session restarted" it is then told. Matching the carried
transcript to the conversation stays a decision-time check: the transcript carried is the run's as the close left it
(during a `session/load` replay, the one the replay set aside, `CONTRACT.md`, R-A6JEC) while that run is still in the
conversation decided on, and the one read at the decision otherwise. A run that was continuing a conversation and never
became ready hands its warnings on separately for display below the next separator, unless a clear opened another
conversation (R-TK73X). Take evidence of an interrupted preferred load from the same point as the transcript. Whichever
conversation Restart resumes, take the prompt record and list at the close, or from the older host with the closed
runtime's additions as above. A prompt accepted or taken back during the settle must count either way.

The settled launches' scopes are then swept with the old agent's, while their hosts still run. That sweep roots at the
agent's child as the replaced runtime pinned it, read once the earlier hosts are settled and the runtime is closed, and
at the settled hosts' children (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, R-KQHJK). When the process
table cannot be read for the runtime's pin, or the sweep cannot be confirmed, the Restart is refused and the previous
runtime reopened, since the old agent's tree could not be confirmed stopped (`CONTRACT/process-cleanup.md`, R-A2RY0,
R-TMNM3); the settled hosts and their records are left for the next Restart or Delete, which pins their children again.
Only once the sweep is confirmed is each settled host shut down over its kept connection, and its record, like a gone
launch's, removed, except the host read above when it held a transcript, warnings, any open or undelivered prompts, or
evidence of an interrupted preferred load. That host ends, and its record goes, only once the new host is published, so
a failed start leaves it for the next Restart. Its end not being confirmed then is logged and leaves both to the next
Restart or Delete (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, R-5S878). For the others, a
host whose end is not confirmed counts as ended once a fresh look finds it gone, as Delete counts it, and otherwise
refuses the Restart after the old agent's processes were stopped, its record kept, saying to try again. Delete ends a
launch's own host the same way, so an unconfirmed end of it names no Delete. The new launch generation is claimed before
the fresh host starts. A failed start unwinds in a terminal Restart's order. Its new host that may remain is ended
first, with its child pinned, and its launch record's start is fenced and its socket looked at again, so no second stage
binds after the sweep has looked. Once no new host can remain, the failed launch's unconsumed spec is removed, so the
observer does not read it as that generation's launch failure (a removal that fails is reported in the Restart's error).
The launch's processes are then swept, rooted at that child (R-KQHJK), also when a new host may remain, since its agent
may outlive that host. When the new host answered as this session's but ended before its child could be read, the sweep
also looks for the session's marked processes and the cleanup stays unconfirmed (R-TMNM3, R-KQHJK), so the replacement
is kept as launching. A new host already gone at the first look counts as no host left. Only a definitive failure, no
new host left and the sweep confirmed (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`, R-C0AHZ), restores the
previous run, whose host goes back with a fresh runtime under the claimed generation (after an in-place Replace, the one
after it, subject to R-6T2HM), so its transcript stays viewable and its writes land; that runtime, and a later
supervisor's, adopts the host although its tag names the earlier generation (R-KMFRF). When Restart carried the host of
a launch later than the row's, undo leaves the row launching with no address so a later supervisor's Restart still reads
that host (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, R-6EKEX). After an inconclusive
failure the session stays on the new generation as launching, read through the new host when that host could not be
ended, fenced or read (it is left running), and with no runtime when only the sweep could not be confirmed; the
Restart's error names what could not be confirmed. If the failure is definitive but the store refuses to restore the
previous run, the session stays on the claimed generation as launching, with the fresh runtime on the previous host all
the same if the session had one, and the Restart's error says the undo was not saved. After a Restart with, the row
keeps the replacement launch, so what the previous run says of its own does not count for it, in that runtime or any
later one reopened on that host: its model and effort choices are not saved
(`crates/farhelm-supervisor/src/store/CONTRACT.md`, R-ZRWZT), and its agent being unable to continue a conversation does
not withdraw Restart (R-A6JEC). A supervisor that starts later has no address to follow and starts no runtime
(`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, R-HQJ57): the session then cannot be opened or
stopped (it lists as unknown, or as exited if it was stopped before), and the next Restart settles and reads the
previous host as above. A failed Restart records no pending cleanup while the session exists; its launch record stays
for the next Restart or Delete (R-SQ6T4). The separator and the choice between resume and load are R-TK73X's.

A refusal before the old runtime closes leaves its viewers attached (R-J75PP). Drop all the settled connections before
adopting the working host (R-K6QFQ).

enforced_by: test:runtime/tests.rs::a_host_read_keeps_an_interrupted_load_even_after_exit,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::an_unreadable_chat_must_end_before_replacement,
test:runtime/tests.rs::a_replacement_keeps_only_undelivered_prompts,
test:runtime/tests.rs::a_replacement_warns_when_settling_drops_older_prompts,
test:crates/farhelm-supervisor/src/service/core/tests/replace_prompts.rs::a_replacement_chat_keeps_only_undelivered_prompts,
test:crates/farhelm-supervisor/src/service/core/tests/replace_prompts.rs::a_terminal_replacing_a_chat_drops_undelivered_prompts,
test:crates/farhelm-supervisor/src/service/core/tests/replace_prompts.rs::a_chat_replacement_without_a_host_keeps_undelivered_prompts,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_carries_only_its_own_agents_history,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::chat_restart_checks_all_terminal_hosts_before_retiring_any,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::chat_restart_retires_earlier_terminals_and_spares_tabs,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::chat_restart_keeps_a_terminal_record_until_the_host_ends,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_damaged_terminal_record_blocks_chat_restart_and_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_chat_of_another_agent_blocks_restart_but_not_confirmed_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_reopens_the_old_host_when_its_scope_wont_empty,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_leaves_an_unconfirmed_old_host_for_the_next_restart,
test:runtime/tests.rs::a_second_restart_resumes_after_an_interrupted_load,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_chat_without_work_restarts_unasked,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_working_chat_requires_consent_before_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_rechecks_background_work_at_close,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_after_undo_recovers_the_later_transcript_on_reload,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_after_the_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_the_surviving_host_never_saved,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_replacement_does_not_recover_the_previous_hosts_input,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_when_the_replacement_stops_answering,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::failed_continuations_keep_warnings_until_ready,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_failed_resume_keeps_its_warning_without_a_load,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::only_the_initial_setup_carries_warnings_after_failure,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_named_restarts_keep_the_last_observed_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_new_hosts_report_supersedes_the_previous_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_host_leaves_both_conversations_for_restart_with,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_host_names_an_unsaved_conversation_only_when_recordable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_capture_after_exit_makes_restart_safe,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_clear_read_from_an_earlier_launch_refuses_an_unnamed_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_lost_clear_hides_the_old_id_but_still_blocks_bulk_replace,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_clear_lost_with_its_host_resumes_the_saved_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_whose_undo_cannot_be_saved_leaves_the_session_usable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unsaved_undo_does_not_hold_the_old_agents_limits_against_the_new_launch,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unsaved_undo_is_reported_as_the_failed_start_it_follows,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unsaved_undo_leaves_the_replacement_launchs_model_alone,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_read_during_a_load_gives_the_history_set_aside,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restart_during_a_load_carries_the_history_set_aside,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_closed_adoption_cannot_release_a_held_prompt,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_conversation_survives_restarts_that_fail,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_carries_the_newest_old_hosts_last_words_and_waiting_prompts,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_old_host_in_another_conversation_refuses_only_an_unnamed_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unreadable_old_host_refuses_the_restart_and_delete_ends_it,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_old_host_that_hangs_up_refuses_the_restart_for_now,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::history_read_advice_tracks_the_guard_on_an_unidentified_error,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_that_cannot_check_an_old_process_offers_only_retry,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::only_an_unconfirmed_launch_nothing_followed_reads_an_older_host,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_whose_output_waits_for_room_is_read_up_to_there,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_that_hangs_or_hangs_up_is_not_read_now,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_broken_replay_does_not_quote_the_conversation_in_the_refusal,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_after_a_failed_delete_ended_the_host_keeps_what_the_user_last_did,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_sweeps_the_agent_of_a_new_host_it_cannot_end,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_losing_its_host_during_the_child_check_is_unconfirmed,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_restores_the_previous_run_when_its_host_was_already_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_leaves_a_host_hung_during_the_child_check_running,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_whose_new_host_died_sweeps_its_agent_and_restores_the_previous_run,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refused_over_another_runs_host_explains_how_to_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refuses_an_earlier_launch_record_this_build_cannot_read,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_whose_sweep_fails_keeps_the_replacement_and_says_why,
test:crates/farhelm/tests/e2e/direct_agents.rs::restart_resumes_with_session_resume_keeping_the_carried_transcript,
test:crates/farhelm/tests/e2e/direct_agents.rs::restart_falls_back_to_session_load_when_resume_is_not_advertised,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_shell_tab_runs_beside_a_direct_agent_and_survives_its_restart,
test:runtime/tests/codex.rs::restart_during_a_candidate_keeps_a_copy_of_the_waiting_prompt,
test:codex/probe.rs::metadata_must_prove_the_exact_root, test:codex/probe.rs::goal_consent_binds_the_objective,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_named_restart_with_resumes_the_named_conversation,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_stored_direct_agent_session_without_a_conversation_refuses_a_plain_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_refuses_a_host_the_runtime_stopped_retrying,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_refuses_a_runtime_that_cannot_tell_yet,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retrying_runtimes_refusal_follows_the_live_directory_check,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_never_carries_one_conversation_into_another,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restarts_carried_transcript_matches_what_it_resumes,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stop_names_the_ways_out_for_a_host_the_runtime_stopped_retrying,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_restart_keeps_its_previous_host_adoptable_under_the_new_generation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_reaps_the_unmarked_trees_of_the_current_and_earlier_runs,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refused_by_an_earlier_host_keeps_its_runtime_and_stops_nothing,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refuses_a_prompt_sent_while_it_settles_and_keeps_the_viewer,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refuses_when_a_clear_finishing_while_it_settles_sets_the_agent_working,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_keeps_a_prompt_a_clear_still_holds,
test:runtime/tests.rs::restart_during_setup_keeps_the_old_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_clear_racing_restart_changes_only_the_transcript_choice,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_exit_replayed_for_restart_keeps_each_prompt_once,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_second_restart_keeps_the_prompt_record_after_transcript_trim,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refuses_a_runtime_that_lost_its_host_while_it_settled_even_with_consent,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_closed_runtime_refuses_input,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refused_by_an_earlier_host_of_this_session_names_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_with_no_runtime_settles_the_rows_own_launch_first,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_with_no_runtime_refused_by_its_own_launchs_record_says_so,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_whose_earlier_launch_host_does_not_confirm_its_end_names_no_delete,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refused_by_one_earlier_host_leaves_those_checked_before_it_running,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refusal_offers_delete_exactly_where_delete_ends_the_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_definitive_failed_restart_removes_its_spec_and_records_the_previous_exit,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_kept_sessions_next_restart_settles_its_failed_generation

### R-BYFGV: Stop and Delete

Stop takes the same durable path as a terminal agent's: the stop intent, the sweep of the agent's scope and marked
processes with its grace, then the outcome (R-W1MDY). When Stop proceeds against a live agent, it blocks new input from
viewers and other agents under the same lock that checks liveness and work (R-JGQCF), except stops confined to the queue
(`CONTRACT.md`, R-HCKBW). Attachments stay open and the host keeps the transcript readable (R-0HQSX). If Stop refuses or
fails before the reap completes, including a failed intent write or an unconfirmed sweep, release the block. Once the
reap completes, keep input blocked until the runtime observes the exit. A later failed retry cannot release an earlier
Stop's committed reservation.

Accepted gap — if Stop blocks a permission answer and then fails before the agent exits, the permission buttons can stay
disabled until the chat reconnects.

Stop's sweep is also rooted at the agent host's child the runtime pinned when it adopted the host, re-checked against
the process table, whether the agent still runs or only that child outlived a dead host
(`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, R-KQHJK). Delete's sweep adds that child and the children
of the other verified agent hosts, pinned over their checked connections. A Stop or Delete that cannot read whether the
pinned child still runs refuses before signalling anything.

Delete checks every recorded run before teardown without displacing the active runtime. Preflight uses the active
runtime for the host it holds. Keep each other verified agent-host connection for shutdown so Delete cannot act on a
replacement at the same socket. A verified run still alive in a recorded host no runtime holds (an earlier or
half-started run, or one whose runtime was lost) does not refuse Delete's consent guard: it is rooted, swept and ended
with the session (`CONTRACT/destructive-consent.md`, R-9BG71). A record, or a host no runtime holds, that Delete cannot
verify (an unreadable record unless a confirmed force-delete skips it under R-M9NRD, a refused socket directory, a tag
that is not the session's or cannot be read, a host that does not answer usefully whose process is not known) refuses
before anything is torn down; one that does not answer usefully but whose process is known refuses a guarded Delete and
is ended by any other with the verified signal (R-JTD92); the runtime's own host is judged by the runtime's status
(`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, R-FYA95). After the sweep Delete closes the runtime, then
ends its host over a new connection and every other verified host over its checked connection; a verified host whose
shutdown there is not confirmed counts as ended only once a fresh look finds it gone. Ending a host asks a verified host
to shut down (which hangs up the agent's process group) and waits for its process or socket to end
(`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-SCC4F), falling back to the verified signal to the adopted process
(or, on unconditional Delete of an unresponsive recorded socket, its known process per R-JTD92, R-FYA95) when `Shutdown`
fails or the host lingers; a host whose tag names another session or cannot be read is never shut down or signalled, and
the session is kept for a retry. Delete reaches every launch record of the session whatever its generation, so a failed
Restart's host and scope go with it (R-SQ6T4). A Delete that fails after closing the runtime starts a fresh one,
deciding by the handle's own closed mark, not the status it publishes later.

enforced_by: test:crates/farhelm/tests/e2e/direct_agents.rs::stop_leaves_the_final_transcript_viewable,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::stop_reserves_input_without_closing_the_transcript,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_committed_stop_keeps_input_blocked_until_exit,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_stop_reservation_allows_only_queue_local_stops,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::stop_refuses_permission_changes_after_preflight,
test:crates/farhelm/tests/e2e/direct_agents.rs::delete_ends_the_agent_host_and_reaps_every_descendant,
test:crates/farhelm-supervisor/src/service/teardown.rs::deleting_ends_a_failed_direct_restarts_host_and_sweeps_its_scope,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_tab_and_a_frozen_tab_beside_damage_get_the_right_confirmation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_delete_reopens_a_runtime_it_closed_before_its_link_says_so,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_ended_agent_delete_ends_an_earlier_run_still_alive_in_its_agent_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_delete_ends_an_earlier_run_still_alive_with_or_without_tabs,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_delete_counts_an_earlier_host_that_died_after_its_check_as_ended,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stop_reaps_a_direct_agents_unmarked_tree_from_its_pinned_child,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_reaps_the_unmarked_trees_of_the_runtimes_and_recorded_hosts

### R-K32D7: Protocol capture and activity

Codex and Claude can name a root before saving anything resumable. A fresh root starts unconfirmed. Keep its ID in the
driver's checkpoint and out of the conversation report, including the last observation used after a host goes away.
Before publishing the new root, require both a host checkpoint holding the switch and a synchronous withdrawal of any
old capture in `supervisor.db` and its in-memory mirror. No Restart target is stored for an unconfirmed root. Neither an
earlier launch's ID nor a stale ticker report can stand in for it.

For Claude, the UUID sent to Open cannot confirm a fresh conversation. Require a matching root report for a user
submission. A cold resume keeps its saved target through setup and adoption, even if startup fails.

A Codex resume already has independent evidence from the cold read (R-KA324). Only the matching, validated resume reply
establishes its confirmed root. A clear on that same launch needs a new confirmation. Require an acknowledgement
covering the switch itself before withdrawing the capture. An earlier checkpoint can finish while a later opening waits.
Until withdrawal succeeds keep even checkpointed writes to the agent behind the switch (R-650Q4).

Stop reporting the old ID before taking the capture claim. A writer already holding it can finish first. A later one
must read the report again. Bind withdrawal to the session row's launch generation, even when the adopted host is older.
Hold no runtime lock across the claim or database wait. A failed withdrawal leaves the switch unpublished. Adoption of
an unconfirmed checkpoint repeats the withdrawal before connecting viewers, since the supervisor can die after the host
accepts the checkpoint and before the database write. A confirmation also waits for a checkpoint before the driver can
report a resumable conversation. Require acceptance of the first user turn or independent verification that Codex saved
the thread. Acceptance does not guarantee a flush to disk. A later Restart can fail visibly but must never fall back to
a new conversation or to the old capture (R-3XDE5).

The commit is generation-fenced and goes through the same capture claim and in-memory mirror an accepted hook report
does (R-H4XZZ). Restart also commits at decision time, so a Restart right after the agent opened its conversation does
not wait for the next tick; a commit of the same value already under way (the tick's) is waited for under the claim, so
Restart never decides on the capture from before it, which after a conversation clear (R-BWGME) would resume the
conversation the user cleared. The conversation is read again once the claim is held. A runtime adopting its host, at
start or again at a reconnect, keeps the core it restores from the stored checkpoint to itself, its link still
connecting, until that core has processed the host's output through the end the adoption's `Info` reported, and the
`Exited` record too when an `Info` it asked before its `Read` reported the child's exit
(`crates/agent-host/CONTRACT.md`, R-BEYC2): the stored checkpoint's conversation can be one a clear already left, so it
is never reported, committed or served until then. Meanwhile a reconnecting runtime keeps reporting what the core it
served before last held. When the host goes before the restored core has caught up, the last conversation it read is
kept only for a marked Replace's check (`crates/farhelm-proto/CONTRACT.md`, R-M429Y), to refuse an unnamed Restart and
name the conversation to the user (R-BQ832, R-05KGH), or to name it in an in-place Replace's notification. It is never
committed or resumed unasked on that evidence. What a published core last reported is still committed after its host
goes.

The exception to keeping a catching-up core private is one whose output has to wait for room while it catches up
(`CONTRACT.md`, R-PS4ZX): only a published runtime writes the messages it waits on, so it is published where it stopped.
Every message is recorded in an accepted checkpoint before it is sent (`CONTRACT.md`, R-650Q4), so a core of the same
build, with the same room, read no further with those messages unwritten, and what it reports is nothing the session had
already moved past. It takes no input while its output waits, and it begins the protocol only once it has caught up. A
runtime that just switched to a cleared conversation reports none either until the host has accepted a checkpoint
holding it (`CONTRACT.md`, R-BWGME), so a capture never records a switch a reconnect could take back; Restart meanwhile
reads the run as in a conversation not yet recorded (R-BQ832). Each reported value is tried once per runtime, so a
refused one warns once. Retry a failed store write. A successful write suppresses repeats only while the capture remains
committed. If Claude refuses Clear, record the restored ID again even on the same runtime. Keep reporting a confirmed
Claude root after driver failure so the next tick can still save it, unless a reset or lost output on a ready query
withdrew the capture (R-BWGME). A hook report for such a session is refused: the agent has no hook, and a report would
be a second, unchecked source of identity.

When an ACP agent advertised no way to continue a conversation, it reports none, so no conversation is committed and a
capture an earlier run made is kept as it is: the commit never erases one. Restart is withdrawn for such a run without
touching the capture (`CONTRACT.md`, R-A6JEC): every offer read from a live session entry, the listing's included,
derives Restart as unavailable from the runtime's flag, and the Restart decision refuses, on the same flag, every
Restart of the same launch, plain or with, named or not. A Restart with another launch resumes the conversation it
names, or the kept capture subject to the mismatch check in R-BQ832.

Independently of conversation capture, the ticker and Restart re-read the settled model and effort under the capture
claim (R-A6JEC). Restart does so before taking the session snapshot, even for Restart with, so a definitive abort can
restore a choice just made. The ticker skips this write while the lifecycle claim is held (R-BQ832). Only a published
core with the driver in `Phase::Ready` and no unsaved conversation opening can supply a new pair. A switch accepted
before a clear remains available through setup and failure, even if the last tick missed it. The pair a published core
could supply when its host went, or was refused for good, stays available too. A runtime reopened on the same host after
a failed Delete, or after a Restart that did not complete, also offers the closed runtime's pair until it adopts the
host. A new launch's runtime never gets it. After a Restart with whose undo could not be saved, the previous run's pair
is not written, before or after a runtime adopts the previous host, since the row keeps the replacement launch
(R-BQ832). If saving the pair fails, Restart returns the error before stopping the agent so the next attempt can retry.
If the runtime reports none, the stored value stays put. The pair stays out of the listing, so its changes alone send no
`SessionsChanged` (R-MQYER). An OS crash or power loss can lose the newest choice just as it can lose a conversation
(R-0DVA3, R-GC9N8).

Even a caught-up core can hold an older pair. The ticker can save a switch before the next checkpoint and the host can
then trim the reply. Replay retires the request (R-2G0T3), and even the next checkpoint can still hold the earlier pair.
Each pair keeps its acceptance position through checkpoint and adoption. That's the host output offset at the end of the
report that confirmed the switch or finished a fallback. For Codex use the confirming `thread/read` reply's position or
the root settings update's position, even when acceptance of the associated start came after the update (R-A6JEC). A
carried pair starts at zero on a new host. Refuse a position beyond the checkpoint's offset (R-HADPJ). A write can
replace a saved pair only at a strictly later position (R-ZRWZT).

Remember the last pair and position handled by this runtime, including a stale write the store ignored. Skip a report
that matches both. Retry on store errors. A later acceptance of the same choices counts again since the store may have
seen a switch the runtime missed.

enforced_by: test:claude/mod.rs::adoption_preserves_the_assigned_open,
test:claude/mod.rs::refused_clear_restores_a_cold_resume_after_adoption,
test:claude/mod.rs::adopt_during_setup_and_during_prompt,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unconfirmed_root_withdraws_only_its_own_generations_capture,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_withdrawal_serializes_with_conversation_reports,
test:runtime/tests/codex.rs::format_eleven_codex_adopts_an_unfinished_opening,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_host_leaves_both_conversations_for_restart_with,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_gone_host_names_an_unsaved_conversation_only_when_recordable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_lost_conversation_appears_only_once_the_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_capture_after_exit_makes_restart_safe,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unsaved_undo_leaves_the_replacement_launchs_model_alone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reopened_runtime_offers_the_closed_ones_choice_until_it_adopts_the_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_after_a_failed_delete_ended_the_host_keeps_what_the_user_last_did,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_retired_run_keeps_its_unsaved_model_choice,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_gap_and_another_adoption_keep_the_original_switch_position,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_saved_switch_cannot_be_ahead_of_its_checkpoint,
test:runtime/tests/codex.rs::a_candidate_and_its_first_prompt_survive_both_commit_boundaries,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_tick_without_settled_choices_keeps_the_saved_pair_silently,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_tick_skips_a_claimed_session_and_retries_a_failed_model_write,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_retries_a_switch_accepted_just_before_a_clear,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_commit_attempt_lost_to_the_store_is_tried_again,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restarts_capture_waits_for_a_commit_in_flight,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restored_core_catches_up_through_the_tail_and_any_reported_exit,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_permission_request_journaled_before_adoption_holds_from_the_first_connected_status,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_agent_that_exited_with_no_output_is_not_sent_the_handshake,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_starts_an_empty_transcript_and_stays_idle,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_agent_that_can_continue_nothing_withdraws_restart_and_keeps_the_capture,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_prompt_is_delivered_to_a_direct_agent_and_its_status_is_listed,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_direct_agent_starts_streams_and_takes_prompts_from_viewers_and_agents

### R-4TAK1: Orderly stop

Closing a runtime ends its connection only; the host keeps the agent running and its output in its journal for the next
supervisor (R-1PMHJ). Every message the runtime sends is in an accepted checkpoint before its bytes go out (R-650Q4).
The next runtime replays output after the stored checkpoint. It cannot recover a viewer's input or another agent's
prompt that no checkpoint holds. If the runtime has unsaved input (including a take-back), a permission change or expiry
awaiting a save, or an unsaved change to the undelivered list, ask the host to save one more checkpoint before letting
go, within the stop's deadline. During a reconnect do this only for prompts missing from the stored checkpoint, which
become undelivered, changes that the replay makes to the undelivered list, and the expiry of an undispatched permission
choice during adoption. A take-back the host had not stored is undone then, and the warning for other lost input can be
lost with the supervisor (R-650Q4). Finish any necessary reconnect and replay within that same deadline. Hand no further
input to the agent after the close. The next supervisor can assign any missing input positions before sending. If the
host cannot accept the checkpoint in time or a crash cuts the save short, the app can still return a prompt it holds
(R-A70GF). Another agent's unsaved prompt is lost.

Closing waits, up to the stop's deadline, for each runtime to let go of its host; one whose host has gone holds nothing
already. The stop sets `stopping` under the session map's lock before it closes anything, so a create or Restart that
publishes a runtime afterwards must close it at publication (`publishable_direct`), as `publishable` does for a terminal
host; otherwise that runtime would hold the host past the stop. A failed Restart or Delete that republishes a runtime
decides whether to start one under that same lock. The runtimes on the map close only after the stop's wait for new
windows to hold their version (R-PZH2F), beside the final close of terminal hosts, not while their checkpoints are
gathered; a runtime closed at publication is marked as closed for the stop, so that wait still waits for its window.

enforced_by: test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_supervisor_restart,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_orderly_stop_saves_the_last_prompt_from_either_sender,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_orderly_stop_saves_unsaved_prompts_across_a_lost_connection,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_orderly_stop_saves_through_output_within_its_deadline,
test:crates/farhelm-supervisor/src/service/core/direct_agents.rs::a_runtime_republished_as_the_stop_begins_is_not_started,
review

### R-45HRB: The agent-host startup reclaim

This is the maintainer-approved agent-host case of R-7NVTN, mirroring the terminal-host reclaim (R-AVBFC). Known is the
terminal reclaim's rule (R-S3JXN): a row or create reservation in any state, or a launch record by its file name, so a
database that went backwards costs no running agent (R-ZS4XF); a database that knows no session at all, pending Restart
cleanups that cannot be read, or a launch directory that cannot be listed whole, reclaims nothing. Launch records and
sockets of pending Restart scope cleanups are left to the startup retry (R-3QJK3). Launch records of record-only
sessions are settled like terminal records (R-QGMNC, R-BJ60B): the recorded first stage is fenced, a live or unreadable
host is left, and once nothing serves the socket its socket file and record are removed. The sockets the session map's
runtimes hold are never connected to, because a connection would take the host over from its runtime. A host that cannot
be read (no answer, busy, another protocol, a tag this build cannot read) is left alone (R-3PDFZ); a socket nothing
serves is removed. The checkpoint is not read: the tag alone says whose a host is, so a checkpoint this build cannot
read never makes a host look orphaned. The pass runs in a panic-isolated task bounded by the shared startup deadline
(R-S9BVK) and leaves unfinished work for the next start. It runs once per start at the reclaim's point (R-ZBTJ4), beside
the terminal reclaim, and is waited for, even when cut short, before the socket is bound. A missing agent socket
directory, or one in a shape the supervisor refuses or cannot inspect (R-9K9QQ), reclaims nothing too, record-only
launches included; one that then cannot be listed stops the scan after record-only launches are settled. An orphan is
asked to shut down over the connection that read its tag, which hangs up its child's process group; nothing is
signalled, and its socket is removed only once the shutdown was accepted.

enforced_by: test:crates/farhelm/tests/e2e/direct_agents.rs::orphaned_agent_hosts_are_reclaimed_and_recorded_ones_left,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_startup_reclaim_clears_a_record_only_agent_launch_once_its_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_startup_reclaim_leaves_a_pending_restart_cleanup_to_its_retry,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_agent_host_reclaim_ends_at_its_deadline_and_survives_a_panic,
review
