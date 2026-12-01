+++
summary = "The pane beside the list: header, details bar, interrupted/retired/unavailable cards, hook band and the workspace trust hint band, around the session's terminal set."
depends = ["crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/approvals","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/terminal"]
wire_depends = ["crates/farhelm-helm/src/ui_channel"]
implements = ["session-view","launch-agent-options","agent-integration","sessions-restart","terminal-tabs","keyboard-focus","desktop-chrome-and-ui","destructive-consent","sessions-delete","durability-and-upgrades","notifications-alerts"]

[[owns]]
path = "crates/gui/farhelm-gui/src/session_pane.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "four rules with short details; the summary share runs over 23% in a 5 KB file"
+++

# Session pane: contract

The pane beside the session list: what users and the helm can observe from the interrupted card's two actions, when a
Restart takes the recovery card away, the attention signal the pane sends, and when the trust hint band shows. The
pane's other promises are the root product parts it implements.

## Summary

**The interrupted card**

- R-A8JR4: Restart on the interrupted card runs only when the user chooses it, and a legacy terminal whose cleanup
  failed can leave a second agent beside a surviving one; whether it asks for confirmation first is undecided (open
  question).
- R-CA47T: Replace on the interrupted card keeps its destructive confirmation inline and reuses the row's Replace; on
  success it opens the new session if the source is still the open one, and a refusal stays on the card.
- R-BQP53: An acknowledged Restart that published a terminal can dismiss the recovery card before the listing catches
  up.

**Attention signals**

- R-0Y33Y: The `interaction` signal comes from the pane's passive listeners: key-downs inside the pane, and pointer
  presses and wheel steps only over the pane's own last-drawn hitbox; it is sent only while the window is active and the
  open row reads as waiting.
- R-11XY6: Interaction signals are throttled per session to one per two seconds on a trailing edge, so a withdrawal is
  delayed but not swallowed (it is dropped only once the session no longer reads as waiting).

**The trust hint band**

- R-WKF9D: The Claude trust hint shows only on the agent tab, with the setting successfully read as disabled and neither
  dismissal in effect.

## Rules

### R-A8JR4: The interrupted card's Restart

Beyond R-2DFP2: Restart on the interrupted card is the user's own choice; nothing restarts the agent unattended. If
cleanup of a legacy terminal failed, a second agent can start beside a surviving one; that is the accepted exception for
old terminals (R-7DM9B, R-XF4C5).

open-question: P0432.6 (R-W0R12): "an agent (especially one launched with permissive flags) only restarts or replaces
when the user chooses and confirms." I0431.2: "Restart on the interrupted card starts without confirmation." The code
today restarts on one click without a question
(card_tests.rs::the_cards_restart_is_one_click_and_its_wait_and_refusal_show_in_the_card). The ledger notes P0432.6 may
be loose wording; whether the card's Restart needs a confirmation is for the maintainer. The other side is R-W0R12. Old
precedence, not a resolution: under I0001.2 (now R-STXSN) the product spec governs observable behavior, which favours
P0432.6's side (Restart is confirmed), though the ledger reads P0432.6 as possibly loose wording.

enforced_by: test:card_tests.rs::the_cards_restart_is_one_click_and_its_wait_and_refusal_show_in_the_card, review

### R-CA47T: The interrupted card's Replace

Beyond R-2DFP2: Replace on the card starts as a normal trigger. It reuses the existing create-then-delete endpoint
through the row's Replace (`crates/gui/farhelm-gui/src/session_list/replace.rs`). On success it opens the new session if
the source is still the open one, so the fresh conversation becomes visible immediately. A refusal remains on the card
with the endpoint's actionable wording. An open Replace confirmation keeps its trigger visibly pressed.

enforced_by: test:card_tests.rs::the_cards_replace_asks_inline_and_sends_the_guard_it_froze,
test:card_tests.rs::a_replace_from_the_card_holds_until_its_reply_and_opens_the_replacement,
test:card_tests.rs::the_cards_replace_shows_its_wait_and_refusal_in_the_card, review

### R-BQP53: Restart can dismiss the recovery card early

An acknowledged Restart that published a terminal can dismiss the open session's recovery card (Interrupted or
`terminal_missing`) before the listing catches up.

enforced_by: test:card_tests.rs::a_restart_leaves_the_card_on_its_reply_until_the_list_catches_up,
test:card_tests.rs::a_restart_reply_still_missing_its_terminal_keeps_the_card

### R-0Y33Y: Where the interaction signal comes from

Beyond R-46MDH: The listeners are in `crates/gui/farhelm-gui/src/session_pane.rs` ("Interaction is attention"): a
key-down captured on the pane's root, so only keys whose focus is inside it count; and pointer presses and wheel steps
seen window-wide in the capture phase (the terminal's wheel handler stops propagation) but counted only when a hitbox
the pane draws over itself, last, is hovered (for a scroll, would handle it), which keeps out events elsewhere and under
a dialog.

enforced_by: test:interaction_tests.rs::acting_inside_a_waiting_open_session_tells_the_helm,
test:interaction_tests.rs::no_interaction_signal_outside_a_waiting_session_or_an_active_window, review

### R-11XY6: Interaction signals are throttled on a trailing edge

A throttled interaction schedules one send for its session at the end of the gap instead of being dropped. That send
checks only that the session still reads as waiting, since the interaction it stands for already passed the window and
open-session checks. The delay stays well inside the shortest grace period the Settings card offers.

enforced_by: test:interaction_tests.rs::the_interaction_signal_is_throttled_but_not_lost

### R-WKF9D: When the Claude trust hint shows

Beyond R-45MFK (the band shows while Claude's trust question is visible, the setting is off and the hint is not
dismissed) and R-FPC4P (a failed settings read never counts as off): the question counts as visible only while the
session's agent tab is the one showing, the setting counts as off only once a read succeeded and said so, and both
dismissals count, the shared Don't show again and this occurrence's ×.

enforced_by: test:trust_band_tests.rs::every_condition_withdraws_the_band_on_its_own
