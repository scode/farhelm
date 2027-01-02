+++
kind = "area"
scope = "How Farhelm integrates any harness: first-class policy (Claude Code, Codex), supported harness versions, heuristic screen readers and their stance, opt-in hooks setup, launch-attached hooks invisible, instructions pointer, blocked-agent instruction"
+++

# Agent integration

This part is how Farhelm integrates with agent harnesses in general: how it reads an agent's activity from its screen,
which harnesses get first-class treatment, the opt-in hook setup for agents whose hooks live in their own configuration,
what a launch-attached hook may and may not show inside the session, and the two things Farhelm tells an agent at start
(the instructions pointer and the blocked-agent instruction). Each harness's own facts are in its harness part; how
conversations are captured and resumed is the sessions-restart part.

## Summary

**Reading agent status**

- R-HSP22: Running/waiting/idle detection for raw TUIs is heuristic best-effort screen observation, waiting vs idle
  especially (accepted).
- R-H041Z: The generic reader reports running on changing text (a passive resize redraw aside, until keyboard or paste
  input arrives, R-R1Z4Y) and idle after consecutive unchanged samples, and never reports waiting.
- R-9PXZ6: Claude Code, Codex, Muse and Grok Build 2.x have dedicated readers of busy, at-rest and verified-dialog
  screens; Antigravity (TUI) recognizes only workspace trust (details in detail).
- R-FN3KM: OMP and old Grok use generic activity only; their and Antigravity (TUI)'s approval prompts show running/idle,
  never waiting, by settled decision.
- R-GK71Z: A status reader never creates lifecycle state.
- R-4MQ7F: Status never gates or delays the user's own typing. It affects Stop (including Stop and suspend), Restart,
  Suspend, Delete and Replace prompts (R-94YRK, R-9BG71, R-4ANQM, R-0AT2H, R-CR7XB), agent-requested prompt delivery
  (R-6Z7RJ), terminal dictation delivery (R-D30DP), whether an uploaded file's path is typed (R-FSQB0) and idle
  auto-suspend of billed environments (R-AM9XZ).
- R-6Z7RJ: For agent-requested prompt delivery, the supervisor refuses a target reading waiting or unknown; this never
  gates the user's own typing.
- R-4ANQM: Status and confirmed background work decide whether Restart and Restart with ask before stopping a live
  agent. A wrong reading costs at most a skipped or extra confirmation.
- R-ESV8A: A recognized dialog defers the missing-conversation warning's clock until an Enter outside it, without
  delaying input delivery.

**Which harnesses get what**

- R-X67KB: Claude Code and Codex are first-class harnesses: a clear, definite gap in how Farhelm reads their activity is
  a defect and gets fixed.
- R-RW2D3: Activity tracking, session tracking and similar integration features for other harnesses are intentionally
  partial; their gaps are not worth raising in review unless they cause lost work, launch or run failures, effects on
  other sessions, other hosts or the helm, or a security consequence.
- R-WACKN: The conversation-tracking limits apply to every harness; a resume they accept is not excluded lost work
  (Goose and Pi cases in detail).
- R-J5SR4: An agent harness version is supported until a newer release has been out for two weeks. Grok Build 1.x is
  excluded. No code or complexity supports older harness versions. Running sessions and saved identities keep their
  Farhelm compatibility guarantees (R-A2BX8, R-SMPC8).

**Vendor configuration and hook setup**

- R-VPWKV: Farhelm-supplied integration must not make vendor configuration a condition of launching an agent, except
  that choosing an OpenCode model requires OPENCODE_CONFIG_CONTENT to be unset after any wrapper, and a terminal Codex
  launch carrying non-empty Farhelm profile overrides (effort, workspace trust, Guarded, hooks, or custom API endpoint)
  requires, for a structured launch, Codex to answer when asked for its home and that home to be writable, and for a
  command launch declared as Codex (hooks or custom API endpoint), a usable, writable login-shell Codex home (valid
  UTF-8 `$CODEX_HOME`, or when unset or empty a valid UTF-8 absolute `HOME`). Leaving Model blank, or a plain Codex
  launch without those overrides, imposes no such condition.
- R-KPPX6: Grok and Antigravity (TUI) hook setup is a helm-wide per-agent opt-in, off by default; when on, the
  supervisor installs or updates hooks before each start.
- R-VH2PB: Outside Farhelm, installed hooks only answer the agent. Turning setup off leaves them and names the removal
  path. Uninstall leaves them too. Newly installed or refreshed commands succeed quietly if the program is missing or
  not executable (older commands in detail). Grok gets no output and Antigravity gets an empty JSON object and newline.
  Both agents launch without hooks.
- R-XCQ5R: Explicitly selecting Grok or Antigravity (TUI) offers Set up and launch, Launch without, Don't ask again,
  once settings confirm setup off and the offer on. In Replace with, the first two read Set up and replace and Replace
  without, and their help says that the old session is deleted and gives the background-job warning (R-A4QZ1). Picking
  another agent's model from the full Model list counts. Recheck an unanswered offer, including a pending setup check,
  when its tab returns with the same agent or permission Undo restores that choice. Wait until its tab is visible. Undo
  never repeats a cancelled or answered offer.
- R-P8CTX: A launch pressed while Farhelm still reads whether to offer setup waits for that read: if there is nothing to
  ask it goes out with the destination set at the press (including by the same key) and any stop or replace permission
  shown then, or the launcher says why it cannot; it gives way to the offer if there is one. Closing the launcher or a
  later refused press drops it, and an edit cancels it, which the launcher says, unless that edit is itself a press of
  Launch (detail).
- R-MDAXG: Set up and launch (Set up and replace in Replace with) saves the setting before launching; Launch without
  (Replace without) writes no setting and keeps the offer for the next launcher.
- R-5BEXS: Both launch answers carry the displayed destination and stop/replace permission; an unavailable draft or
  changed destination needs a fresh press (other causes in detail), and the launcher says why (one exception in detail),
  or that setup was saved if the answer saved it. While Save as template is open or a picked template waits for the
  model list (R-4VP47), keep the answer that turns setup on and Don't ask again unavailable. Explain why and require a
  fresh press. While either saves, keep the launcher open, block edits and other launches, and pause Undo. Show a
  failure in the same question before releasing the form. Cancel works as soon as the attempt settles.
- R-3D40R: Don't ask again saves the agent's shared dismissal and leaves the draft open.
- R-0WHNW: The launcher's setup offer and the Settings switch share one explanation. It first says why Restart needs
  conversation tracking, without saying that declining or turning setup off always prevents resuming. It then describes
  the lasting change to the agent's configuration on each host and what the hooks do outside Farhelm. The offer, the
  session hint and these Settings controls call the feature conversation tracking.
- R-SF10P: A live Grok or Antigravity (TUI) session whose launch did not request setup shows a nonmodal, focus-free hint
  above the terminal while Restart awaits a conversation.
- R-DWXAQ: The hint opens Settings at the setup switch, saves the shared dismissal with Don't show again, or hides once
  with ×; Settings can restore both.
- R-RNA6K: An accepted conversation ends the hint when Restart can resume it.
- R-3S0KP: A failed hook install has its own notification and Restart explanation; a host policy disabling setup gives a
  Restart reason with no notification.

**What a launch-attached hook may show**

- R-EM332: Anything Farhelm attaches to a launch is invisible inside the session whether it works or fails: no terminal
  output, no non-zero exit, no agent-visible error (exceptions in detail, including the Claude Code endpoint warning in
  R-8SJ0X). Claude (Farhelm) uses bounded startup notices for Farhelm's optional integration warnings and refuses to
  proceed on a failed required check.
- R-Z9T8Q: A hook that cannot do its job gives up silently within a bounded time (the bound covers payload read and
  report) and leaves diagnostics only in Farhelm's state directory.
- R-T520N: Accepted exception to hook invisibility: a line the vendor prints because of a flag Farhelm passes (Codex's
  hook-trust warning), which must be documented.

**The instructions pointer**

- R-ANJE2: A hook prints one line pointing the agent to `farhelm agent`, plus the blocked instruction when enabled
  (exceptions R-035YF, R-B7TTN). Antigravity (Farhelm) gets them in its system prompt. Claude (Farhelm) uses one ordered
  append to the Claude Code preset at start and resume, without a terminal hook or prompt snapshot, and keeps it on
  clear. Codex (Farhelm) gets them appended to verified effective developer instructions at each open, clear or resume,
  omitted when uncertain. Grok Build 2.x gets them in one `--rules` argument at start and resume, unless Farhelm finds a
  rules option of the user's own or `{farhelm_args}` after Grok's bare `--`. A resumed conversation uses its saved text.
  Nothing reaches the user's terminal. Apart from Farhelm's private launch file (R-SSCZG) and hook reports, nothing
  reaches disk except in terminal Codex's profile (R-T7RS3), the direct Codex thread's history (compaction and child
  limits in detail) or Grok's own record of a conversation, which keeps the text it started with, also when resumed
  outside Farhelm.
- R-035YF: The instructions pointer is on by default. `FARHELM_AGENT_INSTRUCTIONS=off` in the supervisor's environment
  withholds it without affecting identity capture or erasing Codex (Farhelm) history (R-ANJE2). This removes the entire
  Claude (Farhelm) append on the next Restart. A Grok Build 2.x conversation keeps whatever it started with (R-ZWYMS).
- R-V10HW: A launch without a hook, direct protocol delivery or Farhelm's own instructions argument (Grok Build 2.x)
  receives no new instructions pointer. A resumed Grok conversation can still have its saved one (R-ANJE2).
- R-ZJ8DX: The full agent instructions are printed only when `farhelm agent instructions` runs; a session that never
  mentions farhelm pays only the pointer line (and blocked instruction).
- R-B7TTN: Farhelm's Grok and Antigravity (TUI) hooks currently omit `--announce` and carry no instructions pointer.

**The blocked-agent instruction**

- R-0QJFB: **Blocked agents** has **Ask agents to notify when blocked**, naming the offered agents that receive the
  instruction, and an optional **What counts as blocked** field with Farhelm's wording shown read-only while empty and
  Reset to default.
- R-B8NGY: Settings saved before the ask-when-blocked switch existed keep asking exactly when they did: while ntfy
  alerts and their blocked switch were both on.
- R-WZ1M0: While Ask agents to notify when blocked is on, sessions started or restarted afterwards get the blocked-agent
  instruction wherever the pointer is delivered, after it (both Claude and both Codex launches, Muse, Goose, Grok Build
  2.x, Pi, OMP, Antigravity (Farhelm), subject to R-ANJE2 and, for a resumed Grok conversation, R-ZWYMS).
- R-MS2CB: The blocked-agent instruction asks an agent about to stop unfinished because it is blocked to run
  `farhelm agent notify` first instead of stopping silently, unless the user explicitly asks it not to notify (or to
  ignore Farhelm notifications); it is not a request to try harder.
- R-ZVSZZ: "What counts as blocked" uses Farhelm's wording or the user's own; the stored choice is "Farhelm's" or
  "mine", so never-chosen configurations follow Farhelm's wording changes.
- R-2353K: `FARHELM_AGENT_INSTRUCTIONS=off` withholds the blocked-agent instruction together with the pointer.
- R-ZWYMS: The blocked-agent setting applies at start and Restart. Running sessions keep their launch instructions.
  Farhelm never saves the setting with the session. Codex (Farhelm) can retain the message until compaction (R-ANJE2). A
  Grok Build 2.x conversation keeps the instructions it started with, or none, even after Restart. Only conversations
  created later follow the change.
- R-3Y98W: A GitHub checkout create that Farhelm finishes after an interruption, from what it recorded, starts without
  the blocked-agent instruction.

## Rules

### R-HSP22: Status is a heuristic

The bar is best-effort observation of the agent's screen, through one screen reader per agent type.

Accepted gap: telling running, waiting and idle apart from a raw TUI's screen is inherently heuristic, so status may be
wrong, especially at the boundary between waiting and idle.

enforced_by: review

### R-H041Z: The generic reader

Every raw-TUI agent without a dedicated reader uses it, counting changes alone. Text that differs in the first two
samples after the terminal's size changed is taken for the redraw and starts no work unless real keyboard or paste input
arrives first (mouse and focus events do not end that window, R-R1Z4Y). A directly integrated agent has no screen to
read and reports its activity over its protocol (part `direct-agents`).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::kinds_without_a_dedicated_reader_use_change_counting_alone,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::generic_reading_needs_a_comparison_and_a_full_quiet_streak,
test:crates/farhelm-supervisor/src/service/status.rs::the_quiet_sample_threshold_decides_running_from_idle_at_both_edges,
test:crates/farhelm-supervisor/src/service/ticker.rs::input_ends_the_resize_window_even_before_the_size_changes,
test:crates/farhelm-supervisor/src/service/ticker.rs::input_before_the_first_sample_clears_the_attach_resize,
test:crates/farhelm-supervisor/src/service/ticker.rs::input_clears_only_the_pending_resize,
test:crates/farhelm-supervisor/src/service/ticker.rs::an_attach_resize_before_the_first_sample_protects_the_second,
test:crates/farhelm-supervisor/src/service/ticker.rs::input_clears_a_resize_back_to_the_last_sampled_size,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_drag_back_between_samples_protects_only_actual_redraws,
test:crates/farhelm-supervisor/src/service/ticker.rs::readoption_leaves_old_resize_requests_and_input_behind,
test:crates/farhelm-supervisor/src/service/ticker.rs::readoption_counts_output_at_the_confirmed_resize_target,
test:crates/farhelm-supervisor/src/service/ticker.rs::reattaching_during_replay_keeps_only_the_remaining_redraw_sample,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::reattaching_after_readoption_counts_the_first_commands_output,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_return_resize_completes_at_its_own_journal_position,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_coalesced_resize_completes_without_a_record,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::only_the_agent_attachment_changes_the_resize_window,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::reports_and_empty_input_leave_the_resize_window_alone,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::keys_and_text_reach_the_program,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_bracketed_paste_is_wrapped_once,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::empty_paste_parts_add_nothing,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_resize_s_redraw_neither_dates_nor_starts_work_but_the_third_sample_does

### R-9PXZ6: Dedicated readers

The dedicated readers of Claude Code, Codex, Muse and Grok Build 2.x recognize what those agents draw (their busy
indicators, their input prompt at rest, and verified question and approval dialogs) and answer from that, so an idle
agent's own redraws read idle. A screen they recognize as carrying no state (a menu the user opened) leaves the previous
status in place, and a screen they do not recognize at all falls back to the generic reader (R-H041Z), except that one
taken for a resize's redraw leaves the previous status in place too (R-R1Z4Y). Antigravity (TUI) recognizes the
workspace trust question and uses generic activity for other screens.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::claude_working_line_is_recognized_by_shape,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::codex_composer_is_recognized_by_layout_not_content,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_reader_recognizes_only_a_current_trust_question,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_dialogs_take_precedence_over_work,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_cards_wait_through_every_title,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::unrecognized_claude_and_codex_screens_fall_back_to_change_counting,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::antigravity_reads_only_the_current_trust_menu,
test:crates/farhelm-supervisor/src/service/ticker.rs::an_unrecognized_frame_during_a_resize_leaves_an_idle_agent_idle,
review

### R-FN3KM: No dedicated reader for OMP and old Grok

This is a settled scope decision, not a reader waiting to be written. Grok Build 2.x has a reader (R-R817Q).

Accepted gap: the approval prompts of OMP, old Grok and Antigravity (TUI) never read as waiting. Antigravity (Farhelm)
asks for approval over its protocol, which reads as waiting exactly (R-E7RV8).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::kinds_without_a_dedicated_reader_use_change_counting_alone,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_screen_rules_apply_only_to_grok_build_launches,
review

### R-GK71Z: Readers never create lifecycle state

A reader only classifies running, waiting or idle.

enforced_by: review

### R-4MQ7F: Where status affects behavior

For Stop (including Stop and suspend), Restart and Suspend, count confirmed background work even while a directly
integrated agent is waiting. Suspend also considers whether Farhelm can account for all child activity (R-AM9XZ,
R-0QQ0X).

The user's own terminal input resets the idle clock independently of the detected status. A wrong status can affect
whether Stop (including Stop and suspend), Restart, Suspend, Delete or Replace asks, whether the supervisor delivers an
agent-requested prompt, whether an uploaded file's path is typed or only shown, and whether an environment freezes after
the idle timeout. When a voice upload finishes, a terminal agent reading waiting or ended gets neither paste nor Enter,
and one reading unknown gets no automatic Enter (R-D30DP). When an ordinary upload finishes while a terminal agent reads
waiting, the path is shown and nothing is typed (R-FSQB0). Running, idle and unknown don't withhold it. A question that
Farhelm doesn't recognize, or that its agent never reports as waiting (R-FN3KM), still gets the path. None of those
decisions is on the path of the user's own typing.

For dictation and for an uploaded file's path the desktop app uses the status the session row carries, ignoring the
blocked mark (R-3N5WK). After a supervisor restart the helm keeps the last known status, if it has one, while the
supervisor doesn't know the status yet (R-PR742). A cached idle status therefore allows automatic Enter. If the
supervisor refuses an agent's host for good, cannot read a later launch's host, cannot read the launch folder and does
not find the session's agent running, finds another agent's later launch or a conflict at the recorded launch (cases in
R-6EKEX), or finds a later launch of the session's own directly integrated agent awaiting its first state (R-N0Z5E), the
helm drops the last known status instead.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::an_upload_shows_its_path_instead_of_typing_it_to_a_waiting_agent,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_types_nothing_for_an_ended_agent, review

### R-6Z7RJ: Agent-requested prompt delivery reads status

The owning supervisor refuses a target reading waiting or unknown.

Why: rather than risk answering a dialog.

Accepted gap: a mistaken reading may refuse that request, or let it reach a dialog the reader did not recognize.

Agent prompt is turned off (R-JWP00, in the agent-cli-core part): the helm refuses every request before contacting a
supervisor, so no such delivery currently reaches one.

enforced_by: review

### R-4ANQM: Status decides whether Restart asks

R-ZHVGQ is the Restart rule this feeds. A question can coexist with confirmed work. Uncertainty about background work
alone does not trigger a Restart question.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/restart.rs::only_a_working_agent_asks_and_a_skipped_question_consents_only_for_it,
review

### R-ESV8A: A recognized dialog defers the missing-conversation clock

The clock is the one of R-C7QWK: it waits for an Enter outside the recognized dialog. Delivering input is never delayed.

enforced_by: review

### R-X67KB: First-class harnesses

An example of a clear, definite gap is a screen either agent draws in ordinary use that its reader classifies wrongly.

enforced_by: review

### R-RW2D3: Partial integration for other harnesses

Activity tracking, session tracking and similar integration features for every harness other than Claude Code and Codex
(Goose, Pi, OMP, Grok, and any added later) are intentionally partial; gaps there are expected and are not worth raising
in code review. This may change as those integrations mature.

Exceptions: the allowance stops at those features. It does not cover lost user work (resuming the wrong conversation
included), a session that fails to launch or run, an effect on other sessions, other hosts or the helm, or a security
consequence.

enforced_by: review

### R-WACKN: Tracking limits apply to every harness

The limits are those of the sessions-restart part, and they apply first-class or not. Among them, beyond R-F0MC1 (a
Goose sub-agent or nested Goose run can replace the Resume target): the session's Resume target may be replaced by a
child Pi that loads Farhelm's reporter, or withdrawn by such a Pi.

enforced_by: review

### R-J5SR4: The harness support window

Why: things move fast in this space.

enforced_by: review

### R-VPWKV: Agents launch without Farhelm's configuration changes

The terminal Codex condition comes from its per-session profile (R-T7RS3), written into the home Codex reports when
asked for a structured launch, or the login shell's `$CODEX_HOME` (`$HOME/.codex` when unset or empty) for a command
launch declared as Codex.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_failure_preserves_the_launch,
test:crates/farhelm/tests/e2e/structured_launches.rs::opencode_leaves_existing_configuration_to_an_omitted_model, review

### R-KPPX6: Opt-in hook setup for Grok and Antigravity

Both agents (Antigravity's TUI, not Antigravity (Farhelm), which reports its conversation over its protocol and needs no
setup) can capture conversations through hooks in their own configuration. Each has its opt-in on its page under
Settings → Agents. When it is on, the supervisor installs or updates Farhelm's hook files before each start of that
agent on any host or in any Farhelm environment.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_arms_the_launch_before_spawn,
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_respects_consent_and_host_opt_out,
review

### R-VH2PB: Installed hooks outlive the setting

The hook change persists on the machine, and the hooks run in sessions outside Farhelm too, where they only answer the
agent. Turning setup off leaves the files in place, and the setting names the path to remove. Uninstalling Farhelm
leaves them too (R-S2GM6, R-D9RM5). A new or refreshed command checks the program it names. When it is missing or not
executable, the command succeeds without diagnostics. Grok gets no output. Antigravity gets `{}` and a newline
(R-F9NYV). Older commands can fail after uninstall until an opted-in start under an updated supervisor successfully
refreshes those files (R-KPPX6).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs::persistent_hook_commands_survive_uninstall, review

### R-XCQ5R: The launcher's setup offer

Picking another agent's model from the full Model list counts as an explicit selection. Returning to a tab that restores
the same agent rechecks its unanswered offer. Undo after an agent choice, search pick or template does the same,
immediately if the restored tab is already visible.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::choosing_an_antigravity_model_offers_hook_setup,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::cloning_keeps_the_launch_answers_for_hook_setup,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_from_hook_setup_waits_for_the_applied_template,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::an_unanswered_hook_offer_survives_tab_round_trips,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::undo_after_a_chip_switch_rechecks_setup_without_restoring_launch,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_recent_setup_reveals_only_the_matching_parked_offer,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_delayed_tab_return_respects_input_since_the_template_pick,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::undo_to_command_rechecks_unanswered_setup,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::undo_restores_the_offer_parked_on_agent,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::undo_respects_later_command_choices,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::undo_after_setup_save_does_not_repeat_the_offer,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::undo_after_search_rechecks_an_open_antigravity_offer,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::undo_after_a_template_rechecks_only_displaced_offers,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::undo_never_turns_a_prefill_or_settled_offer_into_a_pick

### R-P8CTX: A launch pressed while the setup setting is read

The launch carries the destination the draft has at the press, including one that the same key just chose, and any
permission to stop or replace the source shown at the press, as an answer does (R-5BEXS); in Replace with, that press is
also the confirmation of the source's delete (R-2PHC8). If the destination or the list of custom agents has changed when
the read ends, or the draft can no longer launch, nothing starts and the launcher says why beside Launch (R-Q8HQG); a
fresh press is needed. A failed read counts as nothing to ask. A later press replaces the earlier one, and a later press
that is refused drops it too, so at most one session starts, and a press made before a refusal starts none. A draft that
cannot launch is refused at the press and waits for nothing. A press that Launch would ignore anyway, as while the
host's YOLO setting is being saved, is not remembered. An edit cancels the launch and a plain line says so. When the
edit is itself a press of Launch, that press's own result takes the line's place, unless the press launches nothing
because its choice dropped a waiting template (R-YPHS5): then the line stays and says both. A key or click that edits
nothing does not cancel it but counts as moving on (R-8E0C9), counted from the press for the launch and for the offer
alike. Closing the launcher cancels it without a message.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::enter_on_an_agent_button_launches_once_the_setup_setting_is_read,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_launch_that_waited_for_the_setup_setting_says_why_it_cannot_go_out,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::an_edit_while_the_setup_setting_is_read_cancels_the_launch,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_refused_press_drops_a_launch_waiting_for_the_setup_setting,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::a_refused_recent_setup_drops_a_launch_waiting_for_the_setup_setting,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_pressed_while_the_setup_setting_is_read_replaces_once,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_replace_that_waited_for_the_setup_setting_keeps_the_warning_it_showed,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_press_while_the_setup_setting_is_read_gives_way_to_the_offer,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::input_that_edits_nothing_still_launches_without_taking_focus,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::closing_the_launcher_drops_a_launch_waiting_for_the_setup_setting,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_press_during_a_yolo_save_is_not_remembered,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::enter_that_drops_a_template_and_a_launch_says_both_on_one_line,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_template_applied_while_the_setup_setting_is_read_cancels_the_launch,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::enter_that_drops_a_template_is_not_remembered

### R-MDAXG: Set up and launch, Launch without

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::hook_setup_success_continues_the_launch_once,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::hook_setup_launch_waits_for_consent_and_keeps_the_one_off_answer

### R-5BEXS: The launch answers act on what was displayed

Both answers carry the destination and any permission to stop or replace the source, as displayed with the answer. A
fresh press is needed if the draft was unavailable to launch in that frame or is now, if that frame had not yet shown
the last applied template (R-TZDNA), if the launcher has not yet shown that a waiting template was dropped, if the
destination or the list of custom agents changed, or if the host's YOLO setting is still being saved. After "Launch
without" ("Replace without" in Replace with) the launcher then shows the reason beside Launch: the one Launch itself
would show, or what changed or is still being saved. The one exception: while the line about a dropped template has not
been shown yet, that answer does nothing and the question stays. An answer pressed before the question's current words
are on screen is not taken at all (R-45WFZ), and the question stays then too. After a successful save in such a case it
says that conversation tracking setup was saved and asks for a fresh press; if a dropped template, the list of custom
agents or the YOLO setting was the cause, it says that too. An available sleeping host can still wake and prepare its
folder or checkout.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::hook_setup_success_can_resume_the_shown_host,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hook_setup_answer_keeps_the_replace_warning_it_showed,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::hook_setup_does_not_launch_into_a_folder_that_arrived_during_the_save,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::launch_without_says_what_launch_would,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::launch_without_says_that_the_setup_changed,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_changed_list_of_custom_agents_stops_a_setup_answer,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_setup_answer_waits_for_a_yolo_save_and_says_so,
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_stopped_hook_setup_answer_names_the_replace_button,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::launch_without_waits_until_a_dropped_template_was_shown,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::template_shortcuts_do_nothing_during_either_setup_save,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::either_setup_save_waits_for_the_template_panel_or_a_picked_template,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::either_hook_setup_save_holds_the_launcher_from_the_press,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::either_hook_setup_save_can_retry_only_after_showing_its_error

### R-3D40R: Don't ask again

The dismissal is helm-wide.

enforced_by: review

### R-0WHNW: The offer explains the lasting change

The offer and Settings share one explanation. It opens with what Restart needs: without conversation tracking, Restart
isn't available because Farhelm doesn't know which conversation to resume (R-S249S). It then describes the lasting
change on each host and what the hooks do outside Farhelm (R-VH2PB). It does not say that declining or turning setup off
always prevents resuming: hooks already on disk can still report (R-7ST9B, R-HR0F4), and Restart with can open a named
conversation (R-0B625, R-C7SQB).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::hook_setup_launch_waits_for_consent_and_keeps_the_one_off_answer,
test:crates/gui/farhelm-gui/src/settings/tests.rs::conversation_tracking_consent_explains_restart_and_the_lasting_change,
review

### R-SF10P: The hint for a session without setup

The hint is announced to assistive technology without taking focus.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/hook_band.rs::hook_setup_hint_follows_the_reported_run_without_a_settings_read,
review

### R-DWXAQ: The hint's actions

The Settings page can restore both the launcher's offer (R-XCQ5R) and the hint.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::the_hint_switches_are_the_shared_dismissals_inverted,
test:crates/gui/farhelm-gui/src/session_pane/hook_band.rs::hook_hint_dismissals_start_over_after_a_ui_reset, review

### R-RNA6K: The hint ends with a captured conversation

enforced_by: review

### R-3S0KP: A failed install and a host policy

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/restart.rs::restart_hover_explains_grok_hook_setup_from_the_launch,
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_respects_consent_and_host_opt_out,
review

### R-EM332: Launch-attached integration is invisible

This covers an agent launch, and a command launch that declares an agent type. Invisible means no output on the agent's
terminal, no non-zero exit, and no error the agent's own UI can show, both when it works and when it fails.

Exceptions: a line the vendor prints because of a flag Farhelm passes (R-T520N); a custom Codex command that cannot
accept `--no-daemon` (R-TYPC1); Codex before 0.156.0 refusing that flag (R-0VWHZ); and Farhelm's own instructions
pointer for the agent (R-ANJE2).

An agent launch saved before Farhelm put its arguments ahead of a bare `--` in Custom flags (R-DHX8N), or a copy of its
stored command, is another exception: the agent gets those arguments as plain text, which its UI can show (R-Q6EV7).
Grok Build 2.x is not part of it, because Farhelm leaves its instructions out there (R-ANJE2).

An OpenCode launch may also fail visibly if a user-supplied command, wrapper or flag is incompatible with
`--standalone`, or if an OpenCode version outside R-J5SR4’s support window rejects it. Farhelm does not retry without
the flag.

The OpenCode model guard is also an exception. It exits with a terminal diagnostic if OPENCODE_CONFIG_CONTENT is already
set or it cannot run OpenCode.

Claude (Farhelm) uses the Agent tab's startup notices (R-8SQ2T) for warnings Farhelm issues about optional integrations.
A failed required check stops startup.

If login shell startup clears the private handoff for a selected terminal Claude Code endpoint, Farhelm prints a warning
in the session terminal and continues the launch (R-8SJ0X).

Codex's per-session profile (R-T7RS3) can also fail a launch visibly: an unwritable Codex home (or, for an unprobed
launch such as a command launch declared as Codex, a non-UTF-8 `$CODEX_HOME` or an unset/empty `$CODEX_HOME` with `HOME`
unset, empty, relative, or not valid UTF-8), a duplicate `-p`/`--profile` on a command launch carrying `{farhelm_args}`
or among a structured launch's stored Custom permission words (new launches are refused those words, R-QTED7), a Codex
outside R-J5SR4's support window rejecting `--profile`, `--enable hooks` or `--approve-for-me`, or, for a structured
launch, Codex not answering when asked for its home. A home the profile does not reach does not fail the launch: Codex
0.177.1 ignores a profile name it finds no file for, so the session runs without the profile's settings (R-V0VJX).

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_hook_with_no_supervisor_is_silent_and_leaves_its_report,
test:crates/farhelm/tests/e2e/hook_identity.rs::a_hook_outside_a_farhelm_session_does_nothing_silently,
test:crates/farhelm/tests/e2e/structured_launches.rs::opencode_leaves_existing_configuration_to_an_omitted_model,
test:crates/farhelm/tests/e2e/structured_launches.rs::missing_opencode_only_exits_once_the_model_guard_runs,
test:crates/farhelm/tests/e2e/host_creates.rs::claude_endpoint_survives_shell_startup_and_refreshes_on_restart,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::stderr_is_shown_while_starting_and_excerpted_on_failure,
test:crates/farhelm-supervisor/src/direct_agent/claude/setup.rs::incompatible_or_unexpected_replies_stop_setup,
test:crates/farhelm-supervisor/src/service/core.rs::a_stored_codex_custom_profile_still_gets_farhelms_profile, review

### R-Z9T8Q: A failing hook gives up silently

Diagnostics never go to the user's session. The bound is on the part the agent waits for, reading the vendor's payload
and reporting the result; writing the diagnostic happens afterwards, is best-effort, and is not itself bounded.

Why: reading the payload and reporting is the whole of what can hold the agent up.

enforced_by: test:crates/farhelm/src/hook.rs::a_blocking_payload_reader_gives_up_at_the_budget,
test:crates/farhelm/tests/e2e/hook_identity.rs::a_hook_whose_stdin_is_never_closed_still_finishes_in_budget

### R-T520N: A vendor line caused by Farhelm's flag

Beyond R-V4SDY (Codex's hook-trust warning on injected launches): any such vendor-printed line is an accepted exception
only when it is documented.

enforced_by: review

### R-ANJE2: The instructions pointer line

This is Farhelm's own exception to R-EM332, deliberate rather than tolerated. On a launch that gets the hook, the hook
prints exactly one line for the agent to read: that `$farhelm <request>` in the user's message means "use the
`farhelm agent` CLI", and that `farhelm agent instructions` explains the rest. While agents are asked to notify when
blocked, the blocked-agent instruction follows it (R-WZ1M0). Directly integrated agents get the same text over their
protocol. For Antigravity (Farhelm) the supervisor appends it to the system prompt.

Terminal Claude gets the start hook. For Claude (Farhelm), use the Claude Code system preset with `snapshot: false` at
start and resume. Otherwise Claude can reuse a previous launch's instructions even after the user turns them off. Append
the pointer followed by any blocked-agent instruction and other extra instructions as a single block. `/clear` keeps
that block for the new conversation without adding another copy.

For Codex (Farhelm), read the effective `developer_instructions` with `config/read` for the session directory before
each `thread/start` (including `/clear`) or `thread/resume`. The `developerInstructions` parameter replaces that value,
so preserve the whole text and append the pointer and any extra launch instructions in order. An explicit null means
there is nothing to preserve. Omit the parameter when instructions are off or the effective value is uncertain,
including when starting the thread could enable a disabled project layer (R-ZED3J). Never change `baseInstructions` or
the project’s instruction files. A failed read can also prevent verifying the provider or permissions and so fail the
start (R-072SE).

Codex writes the developer message into the thread's history on disk. Restart changes what Codex puts back at the next
compaction. It neither rewrites the resumed conversation before then nor erases earlier history. A child with its own
developer instructions need not inherit the parent's.

Grok Build 2.x discards what a hook prints, so it gets the pointer and any blocked-agent instruction as one `--rules`
value, whether or not its hooks are set up. Grok appends that text to its system prompt and saves it with the
conversation. It uses the saved text at every later resume, inside Farhelm or not, and ignores a different one. It never
removes it. Pass the value on resume too, because a conversation the user starts there with `/new` takes it from the
running process. Grok keeps only the last `--rules` it is given, so leave Farhelm's out when the launch's own words
already carry one. Farhelm finds it as it finds a backend option (R-SJG9F), and also in a launch saved with Custom flags
from before R-QTED7 reserved it. One that a script or a variable adds stays unseen, and there the last of the two wins.
The user's rules files still apply beside it.

A hook report holds the command lines of the processes above the hook, and so any instructions passed as an argument. It
lies in Farhelm's private state directory (R-FEZ5T) until Farhelm has handled it, which can take more than one try.

After a bare `--` Grok reads words as its prompt. A Custom launch saved before R-DHX8N put `{farhelm_args}` ahead of
that delimiter, a copy of its stored command, or a user's own command can have the placeholder there. Leave Farhelm's
text out of such a launch on start and resume, and run its command as it was saved.

Exceptions: `FARHELM_AGENT_INSTRUCTIONS=off` removes the line (R-035YF), and Farhelm's Grok and Antigravity (TUI) hooks
carry no pointer (R-B7TTN). Terminal Codex's start hook, with the blocked-agent instruction, sits in its per-session
profile file (R-T7RS3) until the profile is unlinked.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::an_announcing_hook_prints_exactly_the_pointer_line,
test:crates/farhelm/src/hook.rs::announce_writes_one_line_and_nothing_else,
test:crates/farhelm/src/hook.rs::an_announcing_hook_prints_extra_instructions_after_the_pointer,
test:crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs::fresh Claude Code preset on ${start},
test:crates/farhelm-supervisor/src/direct_agent/codex/policy.rs::append_only_to_an_established_effective_value,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests/codex.rs::format_eleven_codex_adopts_an_unfinished_opening,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_gets_one_rules_value_on_start_and_restart_unless_instructions_are_off,
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting,
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::a_declared_grok_command_gets_a_private_backend_unless_it_picks_one,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::instructions_stay_out_of_a_declared_grok_commands_prompt,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/instructions_delivery.rs::drift_grok, review

### R-035YF: The pointer is on by default

For Claude (Farhelm), turning instructions off leaves the Claude Code preset in place without Farhelm's append.

For Codex (Farhelm), turning it off on Restart leaves Codex's own developer instructions in force. Earlier messages
remain subject to R-ANJE2.

Why: an agent that has never heard of the CLI will not go looking for it.

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::farhelm_agent_instructions_off_suppresses_announce_through_the_real_cli,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::agent_instructions_announces_only_when_on,
test:crates/farhelm-supervisor/src/direct_agent/claude/setup.rs::resume_uses_only_the_current_append

### R-V10HW: No hook, no pointer

Direct delivery includes both the system prompt and Codex (Farhelm)'s developer instructions (R-ANJE2). Grok Build 2.x's
instructions argument doesn't depend on its hooks. Turning those off, or never setting them up, keeps the pointer.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting,
review

### R-ZJ8DX: Full instructions only on request

enforced_by: test:crates/farhelm/tests/agent_cli.rs::instructions_print_every_verb_without_a_session, review

### R-B7TTN: Persistent hooks carry no pointer

Grok and Antigravity (TUI) hooks omit `--announce`; Antigravity always writes `{}`. Grok Build 2.x gets the pointer in
its arguments instead (R-ANJE2).

enforced_by: test:crates/farhelm/src/hook.rs::antigravity_hook_response_ignores_announce, review

### R-0QJFB: The Blocked agents settings

The switch decides whether the agents Farhelm starts are asked to run `farhelm agent notify` instead of stopping
silently (R-WZ1M0). It names only the agents the launcher offers that can receive the instruction. While the **What
counts as blocked** field is empty, Farhelm's own wording is shown read-only under it; **Reset to default** appears once
the user has typed their own. It works with or without ntfy. A blocked session shows as waiting in the session list
either way. Antigravity (Farhelm) and Claude (Farhelm) get the instruction in their system prompts. Codex (Farhelm) gets
it when Farhelm can append to the effective developer instructions (R-ANJE2).

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_blocked_criteria_field_shows_the_default_and_resets_to_it,
test:crates/gui/farhelm-gui/src/settings/ntfy.rs::the_blocked_switch_names_the_agents_that_get_the_instruction,
test:crates/gui/farhelm-gui/src/settings/tests.rs::asking_agents_when_blocked_turns_on_without_ntfy

### R-B8NGY: The switch's upgrade default

enforced_by: test:crates/farhelm-proto/src/ntfy.rs::asking_agents_when_blocked_upgrades_from_the_ntfy_switches,
test:crates/gui/farhelm-gui/src/settings/tests.rs::asking_agents_when_blocked_upgrades_and_saves_independently_of_ntfy

### R-WZ1M0: Who gets the blocked-agent instruction

Beyond R-0QJFB (the switch, under Settings → Notifications → Blocked agents, with or without ntfy): the instruction is
delivered after the pointer wherever the pointer is delivered. Codex (Farhelm) gets both together or neither, with the
same limits at resume, compaction and child creation (R-ANJE2). The switch uses each offered agent's instruction
capability to build the list.

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::extra_instructions_reach_the_injected_claude_start_hook_and_print_after_the_pointer,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::extra_instructions_ride_the_start_expansion_once_where_instructions_are_delivered,
test:crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs::fresh Claude Code preset on ${start},
test:crates/farhelm-supervisor/src/direct_agent/claude/setup.rs::resume_uses_only_the_current_append

### R-MS2CB: What the instruction says

It applies when the agent is going to stop without finishing what the user asked because it is blocked, and explicitly
yields to an explicit request from the user in conversation not to notify or to ignore Farhelm notifications (living in
the fixed framing so it applies equally with custom criteria, R-ZVSZZ).

enforced_by: test:crates/farhelm-proto/src/ntfy.rs::the_blocked_instruction_is_the_framing_and_the_chosen_criteria

### R-ZVSZZ: What counts as blocked

The user's own wording is what they wrote in Settings.

enforced_by: test:crates/farhelm-proto/src/ntfy.rs::the_blocked_instruction_is_the_framing_and_the_chosen_criteria,
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_blocked_switch_shows_and_saves_the_stored_choice

### R-2353K: The instructions switch withholds it too

enforced_by: review

### R-ZWYMS: Only later starts get the instruction

Turning the setting on does not affect existing sessions, whether they are waiting or not. Running sessions keep what
they started with until their next Restart, including across `/clear`. For Codex (Farhelm), changing the setting at
Restart changes what future compactions include, without replacing an earlier instruction in the resumed history.

For Grok Build 2.x a Restart resumes the conversation with the text Grok saved when it began (R-ANJE2). Turning the
setting on or off, or rewording it, does not reach that conversation, and one that began without the instruction never
gets it. A `/new` after the Restart follows the current setting. Settings says so beside the switch.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/ntfy.rs::the_blocked_switch_names_the_agents_that_get_the_instruction, review

### R-3Y98W: A finished interrupted checkout create goes without it

The instruction is not stored, so a create finished from what Farhelm recorded before the interruption cannot carry it.

enforced_by: review
