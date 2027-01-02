+++
summary = "The pane beside the list: header, details bar, interrupted/retired/unavailable cards, hook band and the workspace trust hint band, around the session's terminal set."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/approvals","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/direct_agent","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/terminal","crates/gui/farhelm-gui/src/voice"]
wire_depends = ["crates/farhelm-helm/src/environment","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/ui_channel"]
implements = ["session-view","launch-agent-options","agent-integration","sessions-restart","terminal-tabs","keyboard-focus","desktop-chrome-and-ui","destructive-consent","sessions-delete","durability-and-upgrades","notifications-alerts","session-status-row","direct-agents","harness-cursor","harness-grok","sessions-lifecycle","helm-connection","hosts-ui","environments-sandbox-sessions","environments-containers","tensorlake-hosts","attachments","settings-and-preferences","open-url-and-tunnels"]
implements_rules = ["R-8E43S","R-H4WEE","R-07RYQ","R-SD8RV","R-NEN0F","R-JWFRY","R-9AFPY","R-K0SBY","R-1DB87","R-ETMN8","R-0762X","R-S5F31","R-G2CDR","R-6VHWT","R-2P4J5","R-3J7J9","R-D30DP","R-27FD6","R-PPJJJ","R-Y6G4A","R-VW7J4","R-X9EF2","R-E517W","R-EF4P7","R-B37QE","R-MQ0PF","R-1G35Z","R-WQ1JJ","R-SA04J","R-XEDC6","R-P62NG","R-1ZYR9","R-9XT34","R-6PA0Z"]

[[owns]]
path = "crates/gui/farhelm-gui/src/session_pane.rs"
tag = "permanent"
reason = "module file beside its directory"
+++

# Session pane: contract

The pane beside the session list: what users and the helm can observe from the interrupted card's two actions, when a
Restart takes the recovery card away, the attention signal the pane sends, and when the trust hint band shows. The
pane's other promises are the root product parts it implements.

The header, menus, cards and Delete shortcut share session action availability with the list (R-08Z5Q).

## Summary

**The interrupted card**

- R-A8JR4: Restart on the interrupted card grants no permission to stop work. One click suffices unless a Codex
  (Farhelm) goal is active or its state is unknown, or Claude (Farhelm) needs enabling again. Use the header's goal
  check and work and spending warning for Codex, or its account question for Claude. Focus Cancel even with Skip on. An
  agent beyond Farhelm's reach in an old private tmux server can survive Restart (accepted gap).
- R-CA47T: Replace on the interrupted card keeps its destructive confirmation inline and reuses the row's Replace; on
  success it opens the new session if the source is still the open one, and a refusal stays on the card, or shows under
  the top row while a shell tab is shown. An open Replace confirmation keeps its trigger visibly pressed and closes if
  the agent changes.
- R-BQP53: An acknowledged Restart that published a terminal can dismiss the recovery card before the listing catches
  up, only for the agent it restarted.

**Attention signals**

- R-0Y33Y: Report interaction only in the active window while the open row reads as waiting. Count key-downs inside the
  pane, including fresh presses taken by dictation or the guard after a menu closes itself (R-REG31), and pointer
  presses and wheel steps over the pane's own last-drawn hitbox. Ignore swallowed repeats.
- R-11XY6: Interaction signals are throttled per session to one per two seconds on a trailing edge, so a withdrawal is
  delayed but not swallowed (it is dropped only once the session no longer reads as waiting).

**The trust hint band**

- R-WKF9D: The Claude trust hint shows only on the agent tab, with the setting successfully read as disabled and neither
  dismissal in effect.

## Rules

### R-A8JR4: The interrupted card's Restart

Beyond R-2DFP2, the user must choose Restart (R-W0R12). The card never asks to stop a working agent or gives permission
to do so (R-ZHVGQ). This holds even if the user agrees to resume a goal.

When Claude (Farhelm) is disabled, use the same account question as the header (R-XAMK5). Keep stop consent off.

For Codex (Farhelm), use the header's goal check. An active goal or an unknown goal state requires a separate answer
even with **Skip session confirmations** on (R-HXPNJ). Name the host and conversation, distinguish active from unknown
and warn that Codex can start work and spend money before the user sends a message. Focus Cancel (R-4PAGG). If the user
cancels or has moved on before the question can open, send no Restart. A new press checks again.

An inactive goal needs no question. Send the inspection with Restart in that case too, so a goal that became active in
the meantime can stop the restart. An unreadable reply or a mismatch with the host, installation or stored launch the
user saw leaves no binding to confirm. Show the refusal and send no Restart.

Accepted gap: on a host where an earlier release failed to end the private tmux server older releases ran their
terminals in (it logged the failure, started anyway and marked those sessions interrupted), or where that server
outlived a host recovered from below the upgrade floor (R-KFY6N), an agent can still run in that server while its
session shows this card, and nothing ends that server except the user or a reboot. The card's Restart first reaps what
carries the session's agent markers or runs in its recorded scope (R-KSHJ6); an agent there beyond those keeps running
beside the new one, since the supervisor does not track it.

enforced_by: test:card_tests.rs::the_cards_restart_is_one_click_and_its_wait_and_refusal_show_in_the_card,
test:header_tests.rs::claude_restart_from_the_card_preserves_the_stop_guard,
test:card_tests.rs::an_interrupted_goal_waits_for_consent_and_never_gets_stop_permission,
test:card_tests.rs::only_a_verified_inactive_goal_resumes_immediately, review

### R-CA47T: The interrupted card's Replace

Beyond R-2DFP2: Replace on the card starts as a normal trigger. It reuses the existing create-then-delete endpoint
through the row's Replace (`crates/gui/farhelm-gui/src/session_list/replace.rs`). On success it opens the new session if
the source is still the open one, so the fresh conversation becomes visible immediately. A refusal remains on the card
with the endpoint's actionable wording. While a shell tab is shown the card is not drawn (R-S4T8H), and the refusal
shows under the top row instead. An open Replace confirmation keeps its trigger visibly pressed. If the row shows a
different agent, close the question unanswered even if the same card still applies.

enforced_by: test:card_tests.rs::the_cards_replace_asks_inline_and_sends_the_guard_it_froze,
test:card_tests.rs::a_replacement_retires_the_cards_old_question,
test:card_tests.rs::a_replace_from_the_card_holds_until_its_reply_and_opens_the_replacement,
test:card_tests.rs::the_cards_replace_shows_its_wait_and_refusal_in_the_card,
test:card_tests.rs::a_refusal_shows_under_the_top_row_while_a_tab_is_shown_beside_the_card, review

### R-BQP53: Restart can dismiss the recovery card early

An acknowledged Restart that published a terminal can dismiss the open session's recovery card (Interrupted or
`terminal_missing`) before the listing catches up. Neither the reply nor the early dismissal applies to another agent
that takes over the session.

enforced_by: test:card_tests.rs::a_restart_leaves_the_card_on_its_reply_until_the_list_catches_up,
test:card_tests.rs::a_restart_reply_still_missing_its_terminal_keeps_the_card,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_takes_the_recovery_card_down_on_its_reply

### R-0Y33Y: Where the interaction signal comes from

Beyond R-46MDH: The listeners are in `crates/gui/farhelm-gui/src/session_pane.rs` ("Interaction is attention"): a
key-down captured on the pane's root, so only keys whose focus is inside it count; and pointer presses and wheel steps
seen window-wide in the capture phase (the terminal's wheel handler stops propagation) but counted only when a hitbox
the pane draws over itself, last, is hovered (for a scroll, would handle it), which keeps out events elsewhere and under
a dialog.

The pane's key listener never sees a key the dictation shortcut consumes or a lone modifier press. Count those presses
through the same throttle when dictation handles them, including Escape to cancel. Ignore swallowed repeats. Check the
pane's key context at the press. Cancelling a recording from the sidebar says nothing about attention inside the pane.

The interceptor also reports a fresh Enter or Escape the guard takes after a menu closes itself (R-B6QNX). The press
counts once for attention (R-8XZ82) even though the program never sees it. Neither a held repeat nor a second Escape
swallowed after the user dismissed a menu gives new evidence.

enforced_by: test:interaction_tests.rs::acting_inside_a_waiting_open_session_tells_the_helm,
test:interaction_tests.rs::auto_close_reports_only_fresh_presses_in_a_waiting_pane,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::panning_a_reply_table_counts_as_attending_to_the_session,
test:tests.rs::voice_keys_report_attention_only_inside_the_waiting_pane,
test:interaction_tests.rs::no_interaction_signal_outside_a_waiting_session_or_an_active_window, review

### R-11XY6: Interaction signals are throttled on a trailing edge

A throttled interaction schedules one send for its session at the end of the gap instead of being dropped. That send
checks only that the session still reads as waiting, since the interaction it stands for already passed the window and
open-session checks. The delay stays well inside the shortest grace period the Settings card offers.

enforced_by: test:interaction_tests.rs::the_interaction_signal_is_throttled_but_not_lost,
test:interaction_tests.rs::a_held_back_signal_is_dropped_once_the_session_stops_waiting

### R-WKF9D: When the Claude trust hint shows

Beyond R-45MFK (the band shows while Claude's trust question is visible, the setting is off and the hint is not
dismissed) and R-FPC4P (a failed settings read never counts as off): the question counts as visible only while the
session's agent tab is the one showing, the setting counts as off only once a read succeeded and said so, and both
dismissals count, the shared Don't show again and this occurrence's ×.

enforced_by: test:trust_band_tests.rs::every_condition_withdraws_the_band_on_its_own
