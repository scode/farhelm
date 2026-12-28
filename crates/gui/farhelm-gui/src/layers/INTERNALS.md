# Layers and notices: internals

Rules for changing the layer manager itself: who decides a new kind of layer, how nested help is decided, and the beside
placement of hover help, whose geometry `crates/gui/farhelm-gui/src/layers/beside.rs` also documents (the edges its
callers register are in the contract); and the host rail's notices panel (`crates/gui/farhelm-gui/src/rail_notices.rs`).

## Summary

**The layer manager**

- R-PCNBW: A second pass-through popover, or a second popover placed by its owner's rule, is the layer manager owner's
  decision.
- R-7H79X: Nested help is decided from every hovered control once each event is handled.
- R-V54WN: A control draws its help's bounds tracker only while that help waits or shows.

**Attention cues**

- R-459WV: A cue reads its anchor's clipped bounds after page prepaint; a fully clipped target gets no cue.
- R-33CN3: On the frame a target leaves the tree, GPUI can still paint its cue at the last bounds (known gap).

**Beside placement of hover help**

- R-6P6X7: Beside placement uses a surface containing the center of the control's visible bounds, from this frame's
  bounds.
- R-CXNA1: Rail help that would cover an open panel is hidden for that frame.
- R-41CAN: A beside card sits 6 px outside the surface, centered on its control, clamped 4 px inside.
- R-N5WFK: Sidebar and rail help go right only; menus, selects and the notification, downloads and tunnels panels try
  right, then left.
- R-73T0V: If both sides fail, ordinary placement: 6 px above, else 28 px below, else the roomier side.
- R-2Q12Z: Top-band controls, footer buttons and question answers try 28 px below before 6 px above.
- R-3Q60E: An open popover keeps its space; help that would cover it takes its fallback place or hides for that frame.
- R-2VKQY: List help shares the sidebar's notch and ring and uses the right side.
- R-G7PMY: Divider and terminal scrollbar help side is fixed; a scroll box takes the roomier side, right on ties.
- R-7X9NK: Tall-control help that cannot fit beside falls back at the same reference height.
- R-9Q0CN: Beside help draws a notch facing the control.
- R-T4VDT: Help follows its target while the pointer stays on it.

**The rail's notices panel**

- R-QNKN8: The bell action reads the current pending batch through the authenticated GET before acknowledging its
  popover; the click's focus mark and panel identity guard the handoff.

## Rules

### R-PCNBW: New layer kinds are the owner's call

A second pass-through popover (R-G5V54) is the layer manager's owner's decision, as is a second popover placed by its
owner's own rule (the drag-copy notice is one such, placed three terminal rows from the pointer).

enforced_by: review

### R-7H79X: Deciding nested help

GPUI reports hovers in an order that depends on why they changed (last drawn first on a pointer move, in drawing order
when a frame moves controls under a still pointer), and a pointer moving back onto the outer control tells only the
inner one. So the layer manager decides from every hovered control once each event has been handled, never from
whichever hover arrived last.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::a_mark_drawn_under_a_still_pointer_shows_its_help_over_its_rows,
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::moving_between_a_mark_and_its_row_shows_the_help_under_the_pointer

### R-V54WN: The bounds tracker

Ordinary help is placed against its control from the bounds a tracker the control's help adds records as each frame is
prepared. The control draws that tracker only while its help waits or shows, so an idle frame pays nothing for it; the
frame that first draws the card re-renders the control (showing help notifies the layer stack, which the root view
observes), so its bounds are recorded before the card is placed.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::only_the_control_whose_help_waits_or_shows_draws_a_bounds_tracker

### R-459WV: Cues borrow their target's clip

enforced_by: test:crates/gui/farhelm-gui/src/layers/cue.rs::an_inactive_cue_waits_and_a_clipped_target_does_not_flash

### R-33CN3: A cue's last frame

On the frame a target leaves the tree, GPUI can still paint at its last bounds before releasing the anchor and its cue,
as with the other anchored overlays.

Known gap: one frame of a cue (or anchored overlay) painted at a removed target's last bounds.

enforced_by: review

### R-6P6X7: The beside surface

Beside placement finds a surface containing the center of the control's visible bounds. It reads panel and control
bounds after they are recorded in the current frame, so help follows a moved row or a resized menu.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::beside_help_sits_past_the_sidebar_with_its_cues_and_follows_its_control

### R-CXNA1: Rail help never covers an open panel

If rail help would cover an open panel, the panel keeps its space and the tooltip is hidden for that frame.

enforced_by: review

### R-41CAN: Where a beside card sits

The card sits 6 pixels outside the surface, centered on its control and clamped 4 pixels inside the content area
vertically. Its measured width determines whether it fits beside the surface while keeping the 4-pixel window margin.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::beside_help_clears_the_sidebar_and_centers_on_its_control_inside_the_window,
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::beside_help_falls_back_one_pixel_short_of_fitting

### R-N5WFK: Which sides are eligible

For sidebar and rail controls, only the right side is eligible. Menus, select choices and the notification, downloads
and tunnels panels try the right and then the left. A beside candidate must clear the other open panels.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::menu_help_uses_the_right_then_left_edge_before_falling_back,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::sidebar_help_leaves_an_open_row_menu_clear

### R-73T0V: The fallback

If both sides fail, use ordinary placement against the control: centered above with 6 pixels of clearance, else below
with 28, else on the roomier side clamped within the content area. If that fallback covers an open higher panel, the
menu help is hidden for that frame. Help in a transcript web link's menu also gives way to that menu (R-3Q60E).

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::the_fallback_is_the_old_ordinary_placement_against_the_control

### R-2Q12Z: Below first for some controls

Top-band controls, dialog and status card footer buttons and question answers try the 28-pixel below placement before
the 6-pixel above placement. Both directions still honor the content-area margin and use the same roomier-side fallback
if neither fits. Pointer and focus help use the same preference.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/hover_help.rs::dialog_footer_help_appears_below_with_pointer_and_keyboard,
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::below_first_help_respects_the_footer_and_window_edges

### R-3Q60E: Open popovers keep their space

An open popover keeps its space. If the preferred card would cover it, help beside a surface tries its fallback
(R-73T0V), and below-first help tries above; the card is hidden for that frame if the popover still needs the space. The
fallback of help for a control inside a popover gives way only to the popovers above that one, except in a transcript
web link's menu. There it gives way to its own menu too, since a cover over the menu would refuse every command
(R-NFHM0). Rail help that would cover an open popover is hidden at once (R-CXNA1). An answer inside an anchored question
can use space in that question's panel.

enforced_by: test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::tall_help_gives_an_open_menu_its_space,
test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::sidebar_help_leaves_an_open_row_menu_clear,
test:crates/gui/farhelm-gui/src/direct_agent/tests/web_menu.rs::command_help_never_covers_the_menu, review

### R-2VKQY: List help

List help shares the sidebar's notch and ring. It uses the right side and falls back to ordinary placement when the edge
or room beside it is missing. Open menus can displace the card to the fallback or hide it.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/option_row.rs::selected_option_help_uses_the_list_edge_and_inverse_ring

### R-G7PMY: Tall controls' side

The side is fixed for the divider and the terminal scrollbar. A scroll box chooses the side with more room, favoring the
right when equal. These cards keep the notch and omit the tall outline.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::tall_help_follows_pointer_height_and_uses_the_roomier_box_side

### R-7X9NK: Tall controls' fallback

If the side cannot fit the measured card or an open menu uses that space, ordinary placement uses the same height as its
reference. A card that still covers the menu is hidden for that frame.

enforced_by: test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::tall_help_gives_an_open_menu_its_space

### R-9Q0CN: The notch

Beside help draws a notch on the card edge facing the control: half of a 10 by 10 square turned 45 degrees, level with
the chosen height and at least 12 pixels or half the card's height from the card's top and bottom.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::the_notch_stays_level_with_its_control_on_the_cards_straight_edge

### R-T4VDT: Help follows its target

Help follows its target while the pointer stays on it, through a scroll too; it does not close on scroll.

enforced_by:
test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::beside_help_sits_past_the_sidebar_with_its_cues_and_follows_its_control

### R-QNKN8: An announcement notice reads the batch before closing the panel

The panel's announcement action reads the current pending batch through the authenticated `GET /api/announcements`
before it closes the popover and opens the batch (`NoticesButton::open_announcements` in
`crates/gui/farhelm-gui/src/rail_notices.rs`). The reply opens the batch only if the user has not moved on since the
click (its focus mark) and the panel that asked is still the one open.

Why: the notice and queue can arrive in separate messages.

enforced_by:
test:crates/gui/farhelm-gui/src/rail_notices/tests.rs::network_announcements_open_from_the_bell_and_record_only_the_displayed_batch,
review
