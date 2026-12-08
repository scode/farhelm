# Components, host text and time: internals

Rules for changing the component layer, host text and the ticker themselves, including the GPUI Kit traps the component
layer absorbs so feature code never meets them.

## Summary

- R-SAH7V: The direction isolate is required on Linux and macOS alike; a test on each platform's text system pins it.
- R-QBDF0: The escape table escapes every direction control and paragraph separator.
- R-99X1Y: The escape table lists Unicode's whole format category; the terminal-link disclosure uses it too.
- R-F2Q8S: GPUI Kit is not forked to satisfy a lint.
- R-SEXFD: Nothing mechanical confines the rest of GPUI Kit to the component layer inside the app crate; review does.
- R-0VW7F: A parent's `on_mouse_down` checks `default_prevented`, since it also sees child Kit button presses.
- R-F0DP6: Ancestors of a Kit single-line Input that need Up and Down use `capture_action`.
- R-ZABJ5: A disabled Kit Button still prevents default on press.
- R-S1C4C: Kit follows the platform's motion setting; on macOS activation refreshes it before pending cues activate.
- R-SF45Q: The ticker takes "active" through a test override, which agent builds pin on.
- R-KB6F9: Every clipboard write the app makes is counted, through `write_clipboard` or by noting it, so a pending file
  copy can tell a newer copy happened.

## Rules

### R-SAH7V: The isolate is required

GPUI applies the bidirectional algorithm to a whole text element across its styled runs, on Linux and on macOS alike, so
a host sentence's isolates (R-V21EK) are required, not decoration. A test on each platform's own text system pins that
the isolates keep the order, draw as nothing and leave the line break before a host value.

enforced_by:
test:crates/gui/farhelm-gui/src/host_text.rs::on_macos_core_text_keeps_a_sentence_flowing_and_its_host_parts_isolated,
test:crates/gui/farhelm-gui/src/host_text.rs::a_right_to_left_host_part_reorders_only_within_its_isolate

### R-QBDF0: No host value closes its isolate

The isolate holds because the escape table (`crates/farhelm-proto/src/text.rs`) escapes every direction control and
paragraph separator a host could write, so no host value can close its isolate early or end the paragraph.

enforced_by:
test:crates/gui/farhelm-gui/src/host_text.rs::every_spoofing_string_is_shown_escaped_and_kept_raw_for_editing

### R-99X1Y: The whole format category

enforced_by: review

### R-F2Q8S: Kit is not forked for a lint

enforced_by: review

### R-SEXFD: Kit confinement inside the app crate is by review

Known gap: inside the app crate, clippy paths cannot confine the rest of Kit (beyond the banned overlays, R-BB5SS) to
the component layer's module, so that confinement is checked by review. Outside the app crate the layering script
refuses Kit.

enforced_by: review

### R-0VW7F: Parents see presses on child Kit buttons

A parent's `on_mouse_down` sees presses on child Kit buttons, because Kit calls `prevent_default`, not stop-propagation,
so the parent checks `default_prevented`.

enforced_by: review

### R-F0DP6: Kit's Input keeps Up and Down

Kit's single-line Input binds Up and Down and does not propagate them, so ancestors that need them use `capture_action`.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::up_and_down_reach_the_fields_owner_and_leave_the_field_alone

### R-ZABJ5: Disabled Kit buttons still prevent default

A disabled Kit Button still prevents default on press.

enforced_by: review

### R-S1C4C: Kit's reading of the motion setting

GPUI Kit reads the Linux desktop portal's reduced-motion setting at startup and follows its change signal. On macOS the
main window refreshes Kit's reading on activation, before activating pending attention cues.

enforced_by: review

### R-SF45Q: The ticker's active override

The ticker takes its notion of "active" through a test override (`ticker::set_active_override`), which agent builds
(headless end-to-end runs) pin on, because headless Mutter reports every window inactive (the farhelm-gui cookbook's
R-ARD2Y).

enforced_by: test:crates/gui/farhelm-gui/src/ticker_tests.rs::the_active_override_makes_an_inactive_window_tick

### R-KB6F9: Every app clipboard write is counted

A file contents copy reads for seconds and must not land over anything copied inside Farhelm meanwhile (R-1JGRX). It
learns of a newer copy only from the app's count of its own clipboard writes, so every clipboard write the app makes
goes through `components::write_clipboard`, which counts and writes. A write the app does not make itself, but causes,
is counted by `components::note_clipboard_write` instead: GPUI Kit's text fields write the clipboard for their own Copy
and Cut, so the text input notes those from a capture listener, and only when Kit will write. A write that skips both
silently lets a pending copy land over it.

Known gap: nothing mechanical refuses a direct `write_to_clipboard`; review does.

enforced_by:
test:crates/gui/farhelm-gui/src/components/tests/copy_button.rs::a_copy_button_click_counts_as_a_clipboard_write,
test:crates/gui/farhelm-gui/src/components/tests/text_input.rs::a_fields_copy_and_cut_count_as_clipboard_writes_only_when_they_write,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_later_clipboard_write_in_the_app_cancels_a_pending_copy,
review
