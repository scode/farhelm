+++
kind = "harness"
scope = "Bash and Zsh sessions: shell choice in the launcher, no agent options, best-effort Running/Idle from sampled screen text, no Waiting or conversation tracking"
+++

# Bash and Zsh sessions

What a shell session is in Farhelm: a launch of Bash or Zsh with no agent behind it. Restart, Replace and the
interrupted card for shells are in the sessions-restart part (R-1B2H0, R-C5FE4).

## Summary

- R-8TXJ4: A shell launch has no agent, model, effort, permission mode, initial prompt or conversation, and Bash or Zsh
  cannot be the declared agent of a Command launch; the wrapper prefix still applies.
- R-BJAP4: Templates may pick either shell as their launch type with `agent: bash` or `agent: zsh`.
- R-T1YQK: Bash and Zsh sessions get best-effort activity from the generic reader: Running when bottom-of-screen samples
  change (a passive resize redraw aside, until keyboard or paste input arrives, R-R1Z4Y), Idle after unchanged samples,
  prompt or not (known gaps in detail).
- R-SGY7M: Shell sessions have no agent Waiting state and no conversation tracking.

## Rules

### R-8TXJ4: A shell has no agent options

enforced_by: test:crates/farhelm-helm/src/launches.rs::shell_launches_compile_to_plain_programs_with_no_permission_mode,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::exact_bash_word_picks_and_launches_without_agent_options,
test:crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::exact_zsh_word_picks_and_launches_without_agent_options,
review

### R-BJAP4: Shell templates

enforced_by: test:crates/farhelm-proto/src/launcher.rs::a_shell_template_is_eligible_and_only_applies_on_the_agent_tab

### R-T1YQK: Best-effort shell activity

The generic reader (R-H041Z) samples a bounded amount of text from the bottom of the visible screen. It reports Running
when samples change, except where the change is taken for a passive resize redraw before real keyboard or paste input
arrives (mouse and focus events do not end that window, R-R1Z4Y), and Idle after consecutive unchanged samples, whether
or not a prompt is visible.

Known gaps: redraws outside the sampled bottom area can go unnoticed, and the time to Idle can grow as more live
sessions share the same host's sampling budget.

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::the_first_sample_is_not_evidence_and_any_change_resets_the_streak,
test:crates/farhelm-supervisor/src/service/ticker.rs::samples_accumulate_for_a_busy_terminal_and_stay_quiet_for_a_still_one,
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
test:crates/farhelm-supervisor/src/service/ticker.rs::a_resized_terminal_at_rest_stays_idle_and_undated, review

### R-SGY7M: No Waiting, no conversation

enforced_by: review
