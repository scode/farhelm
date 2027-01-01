# Agent approval cards: internals

Rules for changing the approval region and its cards. The region's stacking above dialogs is the layer manager's rule;
what each kind of card shows is the product part's.

## Summary

**Cards**

- R-4VRJV: Any change to the waiting list's IDs, to the expanded request (including the Stop target's displayed status,
  tab count or freshness, a Replace card's warning about unsent text, a custom agent's displayed name or the requesting
  host's displayed name) or to where its answer bar is drawn (scrolling of the region aside) restarts the 700 ms answer
  pause, and a newer pause replaces an older one.
- R-CA3FM: The From line keeps requester host, title and shortened ID separate. The host is a host sentence when a
  session-owned environment asks (R-FAE6X). The ID is cut only between whole escape spellings, hover and accessible text
  keep it complete, and target IDs on the expanded card stay full.
- R-XCBG6: Launch, restart and replace permission chips take their drawing and warning from the session list's shield
  and never classify command strings again; stored workspace trust and permission flags stay separate facts.
- R-XKQCM: Beyond R-G4PW5, no dialog waits for the dialog slot yet, so a refused open is not queued.

**The region**

- R-P1Y6J: The region is the layer manager's approval slot, installed once per window, drawn above every dialog and
  popover except a raised one, and drawing nothing while no request waits and no late notice shows.
- R-FRGHE: The region places itself from the open session's terminal area (below its tabs and top lines) or, with no
  session open, the main pane's top, choosing the anchor from state, never from last drawn bounds.
- R-AX2C9: The region is at most 660 px wide with 12 px margins, and its height is capped at 75% of the pane's height
  and at the space remaining below its top (whole-window fallback: R-83KZX).
- R-P3E9Z: Inside the cap, the card's header, From line, overflow line, tab summary on Stop cards and answer bar stay
  fixed while text boxes shrink to two lines before the body scrolls. Waiting headers scroll in their own list and the
  late notice sits fixed above the card.
- R-83KZX: When the measured fixed parts cannot fit below the anchor the region takes the whole window, and below that
  it scrolls as a whole rather than clip answers. The minimum height always includes the line above the answers that
  reports hidden content, even when that line is blank.

**The tunnel warning**

- R-CJBKS: The tunnel warning stays open as a fallible centered prompt while its consent save runs, and the preferences
  operation key keeps its claim until the save finishes even if its subject retires early; a retired source or early
  close suppresses the follow-up open.

## Rules

### R-4VRJV: The answer pause follows every change

Beyond R-6DGH0 (the 700 ms pause on every change), an older pause never arms the buttons after a more recent switch. A
change in the Stop information, in a Replace card's warning about unsent text, in a custom agent's displayed name or in
the requesting host's displayed name restarts the pause even when the buttons stay put. The bar's place is compared as
drawn, whatever moved it, less the region's own scroll offset, so neither the user's scrolling nor a scroll Farhelm
makes to show a card's button that gets focus back starts a pause. A change in how far the region can scroll counts as a
move too, since it can change that offset without anything scrolling the region. The Add host dialog shares the pause
(R-3YG60), so it pauses too.

enforced_by: test:region_tests.rs::a_requesting_host_rename_pauses_answers_without_moving_the_bar,
test:answers_tests.rs::the_answer_bar_pauses_after_every_change_and_only_the_newest_pause_arms_it,
test:answers_tests.rs::only_a_move_of_the_expanded_requests_bar_pauses_the_answers,
test:region_tests.rs::stop_facts_pause_every_answer_without_moving_the_bar,
test:region_tests.rs::replace_draft_warning_pauses_every_answer_without_moving_the_bar,
test:region_tests.rs::a_custom_agent_rename_pauses_answers_without_moving_the_bar,
test:region_tests.rs::the_answers_pause_after_the_list_changes,
test:region_tests.rs::the_answers_pause_when_the_card_moves, test:region_tests.rs::a_second_move_starts_the_pause_again,
test:region_tests.rs::scrolling_the_region_by_part_of_a_pixel_starts_no_pause,
test:region_tests.rs::a_taller_window_pauses_the_answers_of_a_scrolled_region,
test:region_tests.rs::a_moving_card_pauses_the_add_host_dialog_too

### R-CA3FM: From line parts and ID shortening

For a session-owned environment the host is one host sentence holding its label and its exact name or alias (R-FAE6X),
with each host value isolated on its own (R-N9C6S, R-V21EK).

Beyond R-3PVQA (what the From line shows), the parts keep accessible labels of their own, and shortening is host text's
abbreviated identity spelling (`HostText::identity_abbreviated`), while hover and accessible text use the strict
identity spelling.

enforced_by: test:model_tests.rs::the_from_line_keeps_its_parts_apart_and_the_full_reference_raw

### R-XCBG6: Permission chips reuse the session list's shield

Beyond R-KFTC9 (permission flags stay a separate fact), the chips take drawing and warning from `crate::permission` and
only name which of its meanings applies.

enforced_by: test:model_tests.rs::launch_chips_follow_the_session_lists_shield_for_every_mode,
test:model_tests.rs::replace_shows_the_deletion_and_the_whole_new_launch,
test:model_tests.rs::launch_and_restart_cards_explain_stored_workspace_trust

### R-XKQCM: A refused open is not queued

Beyond R-G4PW5 (while another dialog is open or host work is in flight, the card's action is refused with a reason,
keeping the dialog, its draft and the request): no dialog waits for the dialog slot yet, so the open is refused rather
than queued.

enforced_by: test:host_add_tests.rs::another_dialog_or_the_pause_keeps_the_dialog_from_opening,
test:host_add_tests.rs::an_answer_or_a_host_change_in_flight_keeps_the_dialog_from_opening,
test:host_add_tests.rs::each_refused_open_says_why_in_its_own_words

### R-P1Y6J: The region is the layer manager's approval slot

Beyond R-WSGMQ (cards remain answerable over open dialogs), the slot is `layers::install_approval_region`, and the
raised exception is the layer manager's z-order ladder.

enforced_by: test:region_tests.rs::a_card_is_answerable_over_an_open_dialog,
test:region_tests.rs::the_region_draws_only_while_a_request_waits, review

### R-FRGHE: The region's anchor is chosen from state

Beyond R-PMH0P (the card sits at the top of the main area, below an open session's tabs), "a session is open" means a
session is selected and still listed.

enforced_by: test:region_tests.rs::with_a_session_open_the_region_starts_below_its_tabs, review

### R-AX2C9: The region's size caps

Beyond R-J2DEK (about three quarters of the pane), the exact numbers.

enforced_by: test:region_tests.rs::the_region_is_centered_below_the_terminal_area_and_capped

### R-P3E9Z: What gives way inside the cap

Beyond R-ZGZWJ, the From line stays fixed along with the overflow line, any Stop tab summary and the answer bar. The
boxes give way before the body scrolls.

enforced_by: test:region_tests.rs::long_boxes_give_way_before_the_body_scrolls_and_then_the_answers_stay,
test:region_tests.rs::a_long_queue_scrolls_in_its_own_list_below_the_card_and_the_notice

### R-83KZX: The whole-window fallback

Beyond R-AVDHZ, the minimum is the card's fixed parts at its actual width with their spacing, plus the late notice and
the waiting list, measured as drawn (wrapping decides them), with one more frame when a measurement changes. The line
above the answers that says how much more there is counts toward this minimum on every card, blank or not, so that its
coming and going can't move the region. On Stop cards the same footer measurement includes the tab summary, so its
wrapped height counts toward the minimum too.

enforced_by: test:region_tests.rs::a_short_pane_gives_the_region_the_window_and_a_tiny_one_scrolls_it,
test:region_tests.rs::a_short_window_gives_the_region_the_whole_window_without_waiting,
test:region_tests.rs::the_line_above_the_answers_never_moves_the_region_back_and_forth

### R-CJBKS: An accepted warning keeps its claim until consent is saved

The tunnel warning is a fallible centered prompt (R-GYPW2, R-VMEW7, R-X70QV): Allow keeps the warning open with frozen
answers until the consent save settles, showing any save failure inside the dialog with retry and closing on success, or
closing early if its subject retires or the UI resets (R-PT006). While that consent save is in flight (including after
an early close when its subject retired), the preferences operation key holds the claim so an approval card's Tunnel and
open asks no second warning while any preferences save is out. When the save succeeds, the follow-up open runs only if
the warning did not close early and its source is still current (a card's request still waits, or the session's tunnel
state still exists, which its views and any open or close for it still in flight keep alive, R-G4KWT).

enforced_by: test:tunnel_tests.rs::a_press_after_a_warning_closed_mid_save_asks_nothing,
test:tunnel_tests.rs::a_press_while_the_consent_is_being_saved_says_another_action_is_waiting,
test:tunnel_tests.rs::a_cancelled_warning_or_a_refused_consent_answers_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_refused_consent_save_shows_in_the_warning_and_allow_tries_again,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_warning_closed_with_its_session_mid_save_opens_nothing,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_warning_closed_from_outside_mid_save_opens_nothing
