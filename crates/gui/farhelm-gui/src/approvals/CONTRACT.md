+++
summary = "Agent approval cards: the card model and shell, the answers (including own-host grants), the region above dialogs, the tunnel warning, and an agent's host add answered through the Add host dialog."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/direct_agent","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/templates","crates/gui/farhelm-gui/src/terminal","crates/gui/farhelm-input-mapping"]
wire_depends = ["crates/farhelm-helm/src/agent_requests","crates/farhelm-helm/src/approvals","crates/farhelm-helm/src/ui_channel"]
implements = ["agent-cli-approvals","agent-cli-environments","destructive-consent","open-url-and-tunnels","keyboard-focus","desktop-chrome-and-ui","agent-cli-launch","security","helm-connection","session-identity","agent-cli-core"]
implements_rules = ["R-KFY26","R-D5TWK","R-NDD3T","R-AW509","R-A2A3P","R-ZXCRA","R-3N5WK","R-RSKP3","R-ZKTPS","R-6PA0Z","R-9V9W1","R-G5AX6","R-3YMM2","R-WP6AH","R-9H18Q","R-FEC0R","R-NGR7Y"]

[[owns]]
path = "crates/gui/farhelm-gui/src/approvals.rs"
tag = "permanent"
reason = "module file beside its directory"
+++

# Agent approval cards: contract

What the rest of the GUI may rely on from the approval cards, and what it must do in return. The product promises (which
requests wait, what a card shows, how answers work) are the root parts this module implements; these rules are the
GUI-side boundaries, mostly with the Add host dialog, which answers an agent's host add.

## Summary

- R-B9RH8: On the expanded card, target and clone-source IDs show in full with Copy. Every copy uses the raw reference,
  and escaped or shortened display text is never copied or used as an action target; answers name the card's approval
  ID.
- R-PEB3G: An agent's host add is answered only through the ordinary Add host dialog, with the request's state in the
  approvals module; nothing else keeps a pending registry or installer for it.
- R-3YG60: The Add host dialog's answers and the card's share the request's one operation key (first press wins) and the
  same 700 ms answer pause.
- R-V116B: The Add host dialog opened for a request closes when the request stops waiting with no answer of its own out,
  and when its Allow comes back late.
- R-EK3W9: Only the helm's bodiless receipt for Allow continues the same dialog's ordinary probe, with the edited
  fields; any other success starts nothing.
- R-PF3M9: An agent-origin flag travels through the setup submission and a refused setup's reopen, so in the
  provisionable branch the setup confirmation is skipped only for a user-originated add whose preference is on.
- R-AHDMD: A lost reply can stop an approved host add before its probe reaches the helm; nothing correlates, persists or
  replays across that gap (accepted gap).

## Rules

### R-B9RH8: Raw references, never display text

On the expanded card, target and clone-source IDs stay in full in single-line identity facts with Copy. A waiting header
may name an untitled target by its shortened ID (R-8H1WV). It offers no Copy, and choosing it only opens the card. Every
copy uses the raw reference, including characters shown as escapes. Escaped or shortened display text is never copied or
used as an action target; answering the card uses its random approval ID.

enforced_by: test:card_tests.rs::copy_id_copies_the_raw_full_reference,
test:model_tests.rs::session_references_stay_raw_copyable_identities,
test:model_tests.rs::a_card_answers_under_its_approval_id_with_the_old_help

### R-PEB3G: Agent host add goes through Add host

The dialog's entry point is `hosts::add::open_for_agent`; the request's state is `approvals::host_add`.

enforced_by: review

### R-3YG60: One operation key and one pause for card and dialog

enforced_by: test:host_add_tests.rs::add_waits_out_the_answer_pause, review

### R-V116B: When the host-add dialog closes

enforced_by: test:host_add_tests.rs::the_dialog_closes_when_its_request_stops_waiting_unanswered,
test:host_add_tests.rs::the_dialog_closes_once_the_cards_answer_ends_its_request, review

### R-EK3W9: Only the bodiless receipt continues the probe

Beyond R-BMVF5 (only an accepted Allow starts the add; a late or refused answer starts nothing), the continuation is the
same dialog's probe, and only the bodiless receipt counts as acceptance.

enforced_by: test:host_add_tests.rs::add_answers_allow_with_the_edited_destination_then_probes,
test:host_add_tests.rs::a_refused_unconfirmed_or_late_allow_probes_nothing

### R-PF3M9: Agent origin survives setup submission and reopen

Beyond R-K4QZE (an agent host add always shows the setup confirmation when installation is needed), the origin flag is
what keeps that true through the setup submission and a refused setup's reopen.

enforced_by: test:host_add_tests.rs::an_agents_add_always_asks_the_setup_confirmation,
test:host_add_tests.rs::a_refused_setup_reopens_still_asking

### R-AHDMD: No replay across a lost reply

The receipt attests to approval, not to discovery or installation, so a lost reply can leave an approved add never
started. Once a probe or setup request itself accepts work, its ordinary server-owned lifetime applies.

enforced_by: review
