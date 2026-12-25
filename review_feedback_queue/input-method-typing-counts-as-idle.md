# Typing only through an input method counts as being away, so the update reminder waits

Reviewed commit: 3f43f94222623e3d1026027cdf622e72550ca6da

## TLDR

When an update is ready to install, Farhelm shows a short reminder every 15 minutes while the user is active. Someone on
a Mac who writes Japanese, Chinese or Korean through an input method counts as inactive for as long as the input method
takes every key. The reminder then waits until their next click or ordinary key press.

## Details

Bucket: `other`. A reminder comes late; the update itself and the red "Update ready" pill are not affected.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: not covered.

- `input-method-typing-not-counted-as-moving-on.md` has the same cause, but concerns launches and other late results
  that take the keyboard. PR 2 of its plan, `plans/queue/keyboards-type-their-letters.md`, raises the "moved on" count
  in `note_ime_press` and doesn't set the time of the last activity.
- No TODO.md, BUGS.md or `TRIAGE_OUTCOMES.md` entry covers it.

Location: `crates/gui/farhelm-gui/src/focus.rs:455` (`note_ime_press`)

On macOS a key that the input method takes reaches Farhelm as `ImeConsumedKey` and not as a key press
(`vendor/gpui_platform_macos/src/window.rs`, `handle_key_event`). The root's listener (`focus.rs:1116`) hands it to
`note_ime_press`, which updates the records about held keys and focus. It doesn't call `note_input` (`:2295`), the only
place that sets the window's last activity and wakes a waiting reminder. Ordinary key presses (`note_press`) and clicks
do call it.

The reminder reads that time in `wake_periodic_reminder`
(`crates/gui/farhelm-gui/src/update_readout/view/reminder.rs:184`). With no input in the last five minutes it waits for
the next activity, which an input-method key doesn't count as either.

Keys that the input method hands back, such as Enter pressed to send a message, do count. So the user has to go five
minutes without one, and without a click, before the reminder is due.

What the rules say: R-EJ3YB (`CONTRACT/app-updates.md`) has the reminder play every 15 minutes "when there has been a
click or keystroke in the last five minutes". It names no exception for input methods.

Verify: in `update_readout/view/tests.rs`, follow `reminder_starts_on_arrival_and_repeats_with_recent_input`, but send
`gpui::ImeConsumedKeyEvent` with `simulate_event` in place of the Tab key. The reminder should play at the interval. By
reading, it waits.

Fix: have `note_ime_press` record the activity and wake the waiter, as `note_input` does. Calling `note_input(true, ..)`
would also mark the keyboard as the latest input, which shows the focus ring after a click. That seems to be what
R-QA2VK asks for, but it is a visible change, so decide it on purpose or record the time alone. Best done after PR 2 of
the plan, which changes the same function and sends the same event on Linux.

Confidence: confirmed from source. Not confirmed: how often a user goes five minutes without a key that counts.

On Linux under Wayland, composition text and commits longer than one byte also arrive without a key press
(`vendor/gpui_platform_linux/src/linux/wayland/client.rs:2358`), so they have the same gap. The Linux app has no updates
(R-8QWNH), so the reminder should not matter there.

Possible cover: none found.
