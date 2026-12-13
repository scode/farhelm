+++
kind = "area"
scope = "Experimental directly integrated agents (Antigravity (ACP) first): experimental marking (prominent in the launcher, quiet in open sessions), the terminal-styled direct-agent surface and its ask bar, startup and ready cue, prompt queue and copy, escaping, host-side durability, the bounded journal and its gap notice, the transcript after exit, shell tabs beside it"
+++

# Directly integrated agents

An experimental way to run an agent: instead of showing the agent's own terminal program, Farhelm speaks the agent's
protocol and draws the session itself, as a terminal-styled transcript with a local prompt editor. Antigravity (ACP) is
the first such agent; its launch choices are in the harness-antigravity part. Raw terminal mode stays the primary way to
run every agent, unchanged (R-B9WN9). Launching one is in the launch-agent-options, session-creation and
agent-cli-launch parts; its alerts are in notifications-alerts.

## Summary

**Experimental, and marked as such**

- R-X7A0R: Directly integrated agents are experimental and marked so: prominently in the launcher (an amber Experimental
  badge wherever the harness appears and an amber warning callout below the agent chips when selected), quietly in open
  sessions (the Agent tab's exp chip, a dim first-line notice, and · exp on the status line), and on their own Settings
  → Agents page; the agent CLI listing gains no field (R-WF3TF).
- R-GB343: A directly integrated session's main surface is the direct-agent surface, not a terminal; its shell tabs are
  ordinary terminals in the session's directory.

**The surface**

- R-P2FZ3: The surface is local and terminal-styled: flat monospace rows in the terminal palette, a 2-cell status
  gutter, collapsible tool and thought rows, and a sticky turn header with the plan's progress (`plan n/m`); a fold the
  user changes stays as they left it.
- R-0STE1: The direct-agent surface shows whether the agent is connecting, starting, ready for prompts, or failed to
  start, with a distinct visual transition once startup finishes (and a pre-first-turn ready cue that clears once the
  first turn begins) (a `/clear`, a failed one, a lost connection, and an accepted gap after a reconnect: detail).
- R-N40W8: A pending permission request is pinned in an ask bar above the prompt editor, showing the exact command, path
  or diff untruncated and the agent's options; a key or click acts only on the request and option the bar shows on the
  current connection, and an ambiguous or stale choice does nothing; keys and clicks wait out a 400 ms guard that starts
  again on a new connection or a new or changed request, action, details or answers, but not on an unchanged redraw;
  single keys answer only while the editor is empty (neither text nor completed attachments) and `Alt+1/2/3` answer with
  a draft; answering by keyboard requires a fresh keypress, Alt with a digit included, and holding a key never selects
  an answer.
- R-ATSYP: Prompts typed while the agent is starting or working queue locally and are sent in order once it is ready or
  the turn ends, except that an agent that takes a prompt mid-turn (its harness part says which) gets each one typed
  while it works at once, in order, ending its open turn there (exception in detail). Prompts and attachments waiting in
  the app belong to one run. They survive an ordinary reconnect to that run. If another run replaces it, Farhelm warns
  and never sends them to the replacement. With the editor empty, `Esc` retracts the last displayed waiting prompt only
  if it is still last, and a stale retraction does nothing; when no local queue is shown or pending, `Esc` cancels the
  running turn and can still interrupt a turn before it appears. Holding `Esc` or Ctrl+C takes back, clears or cancels
  at most once per press (copying and typing keep their repeats). The built-in `/clear` discards waiting prompts as
  described in R-QHC43.
- R-Z6HX9: The agent's replies render as styled monospace markdown with clickable web links and file paths (none that
  contains or touches a visible escape, R-TVR0D), a web link opening on click (or through a tunnel on Cmd-click for a
  remote loopback link in the Mac app, per R-EAST9), subject to hover disclosure (R-99F5K), whatever the terminals' web
  link choice, and copying copies what the surface shows.
- R-TVR0D: Every piece of host or agent text in the surface, controls and transcript alike, is escaped (R-07RYQ).
- R-Q52B9: A directly integrated agent's transcript and prompt editor draw at the terminal text size and step with it,
  and its surface counts as an open terminal for the text size shortcut.
- R-QHC43: Typing / at the start of a single-line prompt opens a non-focusing command menu above the editor (and above
  any pending ask bar) with built-in commands (/clear, /model, /effort) and any commands the agent advertises, navigable
  by Up/Down, Tab, Enter and Esc (Esc closes the menu without clearing the draft or cancelling a turn); the status line
  shows the active model and effort alongside the mode when advertised (command behavior in detail). Farhelm's `/clear`
  discards waiting prompts without confirmation, which its menu row warns about, in the app when sent and on the host
  when processed, each side reporting how many prompts and attachment references it discarded, even if a fresh
  conversation is refused or fails. It starts a fresh conversation only when idle and ready (limits and recovery in
  detail).

**Durability and the transcript**

- R-RRTQ6: The agent runs on the session's host in a process of Farhelm's own, so a turn continues through supervisor
  restarts and while the desktop app is closed or disconnected.
- R-VVYHG: The host keeps a bounded transcript in memory only; output lost past its bound shows as an output-gap notice.
- R-0HQSX: After the agent exits, is stopped, or fails to open or keep its protocol session, its transcript stays
  viewable in the session and a calm status line replaces the prompt editor.

## Rules

### R-X7A0R: Experimental marking

The launcher is where a user chooses the agent, so its marking is prominent. "Wherever the harness appears" covers the
agent's chip, its search results in the wide and narrow layouts (the agent type, its catalog and past-launch models, and
templates that choose it), the model list's rows that name it, recent setups that ran it, and the held agent of Restart
with: the places where the user chooses it. Text that names the agent once it is chosen (the initial prompt's
placeholder and note, the model field's hint, More options, the YOLO question, the main action's name) carries no badge,
since the badge on the chip (or on the held agent) and the callout are on screen beside it. Since the badge is a
warning, each badged place also says "Experimental" in its accessible name (R-R6TZG). In Restart with the held agent
stands where the agent chips stand, so the callout sits below it. The callout says the integration is early, not yet
expected to give a good experience and may change or break between releases, and points to an agent in terminal mode for
everyday work; it is a note rather than an alert, since it says nothing new after it appears, and takes no Tab stop
(R-E3V4R). Its words name no agent, since what is experimental comes from the agent type alone (R-48XTJ).

In an open session the marking stays quiet: it costs no steady-state height in the session view (R-HD5JQ) and keeps its
top row's fit (R-57121). The empty-fleet Welcome pane leaves experimental agents out (R-TSY1J). The agent CLI says so
only through the agent's display name (`Antigravity (ACP)`); its listing gains no field (R-WF3TF).

enforced_by: test:crates/farhelm-proto/src/launch.rs::antigravity_acp_borrows_antigravity_models_and_is_experimental,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_direct_agents_main_surface_is_its_transcript_and_its_tabs_stay_terminals,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::an_experimental_agent_is_badged_and_warned_right_under_the_agent_choices,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::an_experimental_agents_result_is_badged_wide_and_narrow,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::an_experimental_agents_models_are_badged_wide_and_narrow,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::an_experimental_agents_recent_setup_is_badged_wide_and_narrow,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::an_experimental_recent_setups_folder_has_its_own_line_when_narrow,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_held_harness_is_badged_and_warned,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::experimental_rows_are_flagged_named_and_explained,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::an_experimental_template_is_badged_in_the_start_column_and_results,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::an_experimental_agents_model_list_rows_are_badged,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_clone_and_replace_with_warn_right_under_the_agent_choice,
review

### R-GB343: The main surface and its shell tabs

The session's agent decides which surface it has; a viewer never chooses. Shell tabs open in the session's working
directory and behave as in any other session.

enforced_by: test:crates/farhelm-proto/src/lib.rs::only_directly_integrated_kinds_stream_as_direct_agents,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_shell_tab_runs_beside_a_direct_agent_and_survives_its_restart, review

### R-P2FZ3: A local, terminal-styled surface

Rendering, scrolling, selection, copying, folding and prompt editing happen in the desktop app, so none of them waits on
the host. A fold the user changes stays as they left it.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_drawer_the_user_folded_stays_folded_when_its_call_finishes,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_prompt_caret_and_text_start_two_cells_after_the_mark, review

### R-0STE1: Startup and the ready cue

An agent takes a while to start: a managed checkout may be cloned or updated first, and the agent itself has to set up
its protocol session. The turn header says where that stands. It reads `connecting…` until the desktop app has the
session's transcript, `◐ starting…` in amber while the agent sets up, `● ready` in green once it takes prompts, and a
red line when its setup failed, and the prompt editor's `›` stays dim until the agent is ready. The move from starting
to ready is the visible transition: the header turns green, the `›` lights up, and an `Agent ready` row appears below
the transcript, which goes once the first prompt or turn begins; when a launch prompt's turn already runs at that move,
the header shows that turn instead and no row appears. An earlier conversation the agent replays into the transcript as
it starts is no turn of this run, so the cue still appears after it. After a Restart the new run starts again from
`◐ starting…` and gets its own ready cue. When `/clear` opens a fresh conversation, the cue shows again until that
conversation's first prompt or turn. Accepted gap: reconnecting to a run whose turns have all aged out of the transcript
the session keeps shows the cue again too, since what the desktop app then holds shows no turn.

A `/clear` that opens a fresh conversation (R-BWGME) but fails the run during setup (R-3CZP5) reads as failed in the
same words, which say that the setup failed rather than naming startup. A failed agent keeps its transcript and takes no
prompts (R-0HQSX). An agent whose protocol stream ends while its process still runs reads as having lost its connection,
in red, and is not a failed start. Once the agent exits, the header reads `ended` whatever its startup did.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_header_and_gutter_show_the_agent_starting_then_ready,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_ready_cue_shows_before_the_first_turn_and_clears_when_it_begins,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_restart_starts_again_without_the_earlier_runs_startup_notices,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_ready_cue_shows_after_a_loads_replay,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_finished_turn_whose_start_was_cut_away_ends_the_ready_cue,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_trim_past_the_runs_turns_does_not_bring_the_ready_cue_back,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_launch_turn_before_ready_holds_the_queue_until_it_ends,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_failed_setup_replaces_the_editor_and_drops_the_waiting_prompts,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::the_phase_follows_the_stream_and_a_restart_starts_a_fresh_run,
review

### R-N40W8: The ask bar

The ask bar shows the exact command, path or diff the agent asks about, untruncated, and the choice acts on the option
the bar showed, never on a position the agent may since have reordered.

Keys and clicks apply only to the displayed request and option on the same connection. An ambiguous or stale choice does
nothing. The 400 ms guard applies to both keys and clicks. It starts again when the request is presented on a new
connection or a new request, changed action, changed details or changed or reordered answers appear. An unchanged redraw
leaves the guard alone.

For permission shortcuts and option navigation, an empty editor has neither text nor completed attachments. Alt plus a
digit can still answer with either in the draft.

Answering by keyboard requires a fresh keypress, including for Alt plus a digit. Holding a key never selects an answer.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_ask_bar_shows_escaped_choices_and_answers_with_the_option_it_showed,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::ask_keys_wait_out_the_guard_and_a_draft_takes_only_alt_digits,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_empty_editors_single_keys_and_arrows_answer_with_the_drawn_option,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_ask_bar_shows_the_whole_call_it_asks_about,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_before_its_calls_start_names_the_call_the_start_joins,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_after_its_call_ended_names_a_call_of_its_own,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_ask_bar_shows_the_requests_own_details_never_a_drawers,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_about_a_running_call_shows_its_whole_action,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_pending_request_keeps_the_action_it_was_asked_with,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_small_edit_to_a_large_file_is_asked_about_and_a_large_one_is_not,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_retitling_its_call_still_shows_the_calls_own_title,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::enter_queues_an_attachment_only_draft_rather_than_answering,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_attachment_makes_the_plain_answer_keys_type_and_alt_digits_answer,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_held_key_never_answers_across_a_click_and_a_fresh_press_does,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_input_method_commit_types_rather_than_answering,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_reconnect_that_reorders_a_requests_answers_restarts_the_guard_and_keys_follow,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_changed_request_restarts_the_guard_and_an_unchanged_redraw_does_not,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::ambiguous_requests_and_answers_send_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_waiting_request_keeps_its_whole_action_past_the_item_bound,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_waiting_request_keeps_its_whole_action_past_the_byte_bound,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_request_resolved_and_asked_again_in_one_delivery_is_a_new_request,
review

### R-ATSYP: The local prompt queue

While the agent starts, every prompt waits in the desktop app, whatever its harness part says about mid-turn prompts,
and the waiting prompts go in order once it is ready, or, to an agent that takes prompts only between turns, once the
turn a launch prompt started there ends. Prompts and attachments waiting in the app belong to one run. They survive an
ordinary reconnect to that run. If another run replaces it, Farhelm warns and never sends them to the replacement. With
the editor empty, Escape retracts the last displayed waiting prompt only if it is still last. A stale retraction does
nothing. When no local queue is shown or pending, Escape cancels the running turn, and can interrupt a turn even before
it appears. Holding `Esc` or Ctrl+C in the editor acts once: each prompt taken back, draft cleared or turn cancelled
needs a press of its own, while copying and typing keep their repeats. Which agents take a prompt mid-turn, and when
such a prompt still waits, is their harness part's to say (Antigravity (ACP): R-7SXR6). A prompt sent at once has left
the editor's queue, so `Esc` cannot take it back. Each built-in `/clear` discards only prompts still waiting when each
side handles it (R-QHC43). It never recalls one already taken for delivery. Later prompts follow whichever conversation
it leaves. If a send predating the command appears neither sent nor held on reattach, the app names it as uncertain
without putting it back in the editor.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_prompt_typed_during_a_turn_waits_and_goes_when_the_turn_ends,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_prompt_during_a_turn_goes_at_once_to_an_agent_that_takes_one,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_drops_the_last_queued_prompt_before_it_cancels_the_turn,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_aimed_at_a_queued_prompt_that_went_meanwhile_does_not_interrupt,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_takes_back_only_the_newest_prompt_on_screen,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::clear_discards_waiting_prompts_before_the_turn_can_finish,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::clear_keeps_the_send_gate_until_the_snapshot_settles_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::clear_leaves_a_missing_send_out_of_an_empty_editor,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_discards_only_prompts_waiting_at_each_request,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::ctrl_c_clears_a_draft_and_then_cancels_the_turn,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::prompts_typed_while_the_agent_starts_wait_and_go_in_order_once_it_is_ready,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_launch_turn_before_ready_holds_the_queue_until_it_ends,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_replacement_run_drops_the_waiting_queue_with_a_note_even_without_a_separator,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_reattach_to_the_same_run_keeps_and_sends_the_queue,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_snapshot_names_its_run_through_reattaches_and_a_new_one_after_restart,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_prompt_queued_while_starting_goes_once_ready_while_another_session_is_open,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_held_escape_takes_back_one_prompt_per_press,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_held_ctrl_c_clears_the_draft_and_interrupts_only_on_fresh_presses,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::held_keys_still_copy_a_selection_and_close_the_menu, review

### R-Z6HX9: Markdown and copy

Headings, emphasis and code blocks are styled within the monospace grid, and web links and file paths are clickable. A
folded row copies its visible summary, an open one its content; the gutter is never copied.

Links are found by the terminal's own rules for printed web addresses and paths (`CONTRACT/terminal-links.md`,
`CONTRACT/file-links.md`). A web address opens on this machine on a plain click with no confirmation, subject to hover
disclosure (R-99F5K), whatever Settings' web link choice, which is about PTY terminals (R-VSRPH): there is no program
here to pass a click to. In the Mac app, a Cmd-click on a remote session's loopback address opens it through a localhost
tunnel instead, as in a terminal (R-EAST9), asking R-Z0J91's first-tunnel consent. A file path is checked on the
session's host and disclosed, clicked, refused, saved and copied exactly as a printed path in a terminal is. Only text
drawn as the agent wrote it links: an address or path that contains or touches a visible escape (R-TVR0D) stays plain
text.

A copy of what the surface shows holds the escaped text it drew (R-07RYQ).

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::markdown_spans_are_drawn_without_markers_and_still_escaped,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_drag_across_rows_copies_what_they_show,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_printed_web_address_opens_on_click,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_hovered_path_shows_the_file_display_once_the_host_vouches_for_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_click_on_a_checked_path_saves_the_disclosed_file,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_link_inside_escaped_text_stays_escaped_and_plain,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cmd_click_asks_the_warning_then_opens_the_tunnel_through_the_helm,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_cmd_press_dragged_off_the_rows_and_back_opens_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/transcript.rs::a_replys_markdown_loses_its_markers_and_keeps_its_text,
review

### R-TVR0D: Escaping

This covers permission prompts and their options, tool headers, slash commands, plan entries, notices and accessible
names, and the transcript's prose and diffs.

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::prompts_prose_and_diffs_are_drawn_escaped,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::markdown_spans_are_drawn_without_markers_and_still_escaped,
review

### R-Q52B9: The surface follows the terminal text size

The transcript and the prompt editor are terminal-styled, so they follow the shared terminal text size (R-0VDWM) and
change with every terminal (R-1G35Z). A directly integrated agent's session counts as having a terminal open for the
text size shortcut (R-WQ1JJ) even with no shell tab.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::the_text_size_shortcut_steps_a_direct_agent_session_with_no_shell_tab,
review

### R-QHC43: The slash-command menu

If the app cannot send Farhelm's `/clear`, the draft and queues stay as they were. When the app sends it, it discards
the prompts still queued there. When the host processes it on a ready agent, it discards the prompts still waiting
there. The menu warns about discarded prompts. Each side reports how many prompts and attachment references it
discarded. Counts survive an immediate conversation switch within the same run of the supervisor. Uploaded files stay on
the host and chips still in the editor stay there. A prompt already taken for delivery cannot be recalled. If a
reconnect leaves a prompt sent before the command unaccounted for, the app names it as uncertain and leaves it out of
the editor.

A turn, a pending question, an unanswered setting change or a clear already in progress prevents starting another
conversation. The discard still stands. The command neither cancels work nor answers a question. Otherwise it asks the
running agent for a fresh conversation. Only once the agent names a valid new conversation does Farhelm clear the
transcript and update the conversation Restart resumes when the agent supports continuing. A failed opening leaves the
discard in effect. Later prompts follow the conversation the command leaves, subject to the ordinary delivery and
failure rules and any later `/clear`.

The two discards can happen separately. A disconnect or refusal before the host processes the command can leave its
queue in place. Recovery from a checkpoint taken before the host saved the discard can bring those prompts back. Farhelm
never retries the command on a guess.

`/model` and `/effort` change the session's advertised configuration options, and an unrecognized `/command` submitted
with `Enter` is forwarded as a normal prompt. A `/model` or `/effort` choice lasts for the agent's run and carries over
across `/clear` while the new conversation still offers that choice; if it does not, Farhelm warns and leaves the
agent's own setting in place. Restart starts again from the launch's model and effort on the same terms (warning and
leaving the agent's own setting if the restarted conversation does not offer it), and Restart with opens on those launch
settings.

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::typing_a_slash_lists_the_built_in_commands_first_and_filters_as_you_type,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_arrows_move_the_menus_highlight_and_enter_or_a_click_runs_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::clear_asks_for_a_new_conversation_and_keeps_the_attachments,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_clear_menu_warns_about_discard_before_the_cut,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::clear_counts_and_an_uncertain_send_stay_visible_beside_an_upload_failure,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::clear_discards_waiting_prompts_before_the_turn_can_finish,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_refused_clear_keeps_the_queue_and_the_upload_warning,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_hidden_agent_clear_never_runs_the_builtin,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_withdrawn_agent_clear_never_runs_the_builtin,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_busy_clear_discards_without_ending_the_turn,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_discard_refreshes_the_queue_and_keeps_the_question,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_fresh_transcript_keeps_only_the_openings_discard_counts,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_replacement_warns_about_an_unrecorded_discard,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::model_and_effort_drill_down_in_place_and_set_the_advertised_option,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_value_command_the_agent_does_not_offer_is_refused_with_a_note,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_unknown_slash_command_and_an_agent_command_go_out_as_prompts,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::escape_closes_the_menu_and_keeps_the_draft_and_the_turn,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_menu_opens_above_the_editor_and_any_waiting_request,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_status_line_shows_the_model_and_effort_beside_the_mode,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_restart_starts_again_from_the_launchs_model_and_effort, review

### R-RRTQ6: Host-side durability

Updating or restarting the supervisor does not interrupt a live turn; the supervisor takes the agent's output from the
host process again once it is back.

enforced_by: test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_supervisor_restart,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_viewer_disconnect, review

### R-VVYHG: The bounded transcript and its gaps

The transcript does not survive the host machine rebooting or the host process ending.

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::every_output_variant_round_trips,
test:crates/farhelm/tests/e2e/direct_agents.rs::an_output_gap_while_no_supervisor_reads_is_recovered, review

### R-0HQSX: The transcript after exit

How the status line words each of the three cases is the desktop app's (R-F20D9), and what happens to prompts still
waiting is R-A70GF's.

enforced_by: test:crates/farhelm/tests/e2e/direct_agents.rs::stop_leaves_the_final_transcript_viewable,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_agent_that_exited_leaves_its_transcript_and_a_calm_ended_line,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_failed_setup_replaces_the_editor_and_drops_the_waiting_prompts,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_lost_connection_drops_a_prompt_on_its_way_instead_of_handing_it_back,
review
