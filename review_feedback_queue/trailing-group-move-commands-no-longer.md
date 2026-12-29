# Group move commands no longer tell screen readers the relative placement shown in the menu

Reviewed commit: 9d582a121b24bcd1395685317fce59ef52bca8ed

## TLDR

On a session group, a screen reader repeats the direction of the move and loses the explanation of where the group will
land.

## Details

Review focus-1/l4 at 9d582a121b24bcd1395685317fce59ef52bca8ed

Under crates/gui/farhelm-gui/src, session_list/pins.rs:328–338 passes None for a group. At :240–256 the visible line
says “Place before the group above” or “Place after the group below”, while help only says “Move the group up” or “Move
the group down”. Lines 360–364 unconditionally mark the help as fuller. components/menu_item.rs:500–506 consequently
discards the precise line. This reverses R-95RYK (components/CONTRACT.md), which requires the fuller description. The
action does use that neighbor at pins.rs:353,376. Give group help the full placement wording, and assert the spoken
description for both actions in a middle group's menu.

Suggested bucket: other, small loss of accessible information. Confidence: confirmed by source, no execution.

Possible coverage: none
