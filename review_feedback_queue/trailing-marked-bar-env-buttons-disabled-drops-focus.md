# Marked bar environment buttons use disabled() instead of busy() during activity checks, dropping keyboard focus

Reviewed commit: 44fdbc34f00afc380017278c3aad0570bdcd7d81

## TLDR

When a keyboard user activates Suspend or Stop and suspend from the marked bar, the button immediately becomes disabled
while Farhelm checks host activity, dropping keyboard focus off the button before the check finishes. As a result, a
quiet completion never moves focus to "N marked" as intended, and cancelling a resulting confirmation cannot return
focus to the button.

## Details

Bucket: `other`. From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Marked bar environment buttons use disabled() instead of busy() during activity checks, dropping keyboard focus and defeating after_activity focus transfer

Reviewer record `bulk-env-gui/f1` (finding, log line 5); location:
`crates/gui/farhelm-gui/src/session_list/marking.rs:593`.

Reviewed commit: 44fdbc34f00afc380017278c3aad0570bdcd7d81 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: When a keyboard user activates Suspend or Stop and suspend from the marked bar, the button immediately becomes
disabled while Farhelm checks host activity, dropping keyboard focus off the button before the check finishes. As a
result, a quiet completion never moves focus to "N marked" as intended, and cancelling a resulting confirmation cannot
return focus to the button.

Details:

- In `crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:451-458`, pressing Suspend or Stop and suspend calls
  `environment::set_reading(&row.key, true, cx)` and `cx.notify()`.
- On the redraw while the activity read is in flight, `DrawnEnvAction::unavailable()` (`bulk_environment.rs:212-224`)
  returns `Some(CHECKING)` when all eligible hosts are reading.
- In `crates/gui/farhelm-gui/src/session_list/marking.rs:583-599`, `EnvControl::draw` renders the bar button with
  `.disabled(disabled)` instead of `.busy(disabled)`.
- In `crates/gui/farhelm-gui/src/components/button.rs:1447-1462`, `Button::disabled(true)` skips `focus::track`, so GPUI
  immediately drops focus from `EnvControl.focus` on the very first frame after the press (before
  `GET /api/sessions?host=<id>` completes). In contrast, `Button::busy(true)` (`button.rs:464-480`, used by
  Restart/Replace at `marking.rs:956`) keeps the control focusable and ignores activation.
- When `after_activity` runs on the quiet `!asks` path (`bulk_environment.rs:538-542`),
  `self.marking.environment_focused(action.verb, window)` (`marking.rs:702-706`) checks
  `control.focus.is_focused(window)`, which is already `false` if a frame rendered during the read. Focus therefore
  fails to transfer to `N marked` (`count_focus`) and, if a modal opens instead, `prompt::ask_rewordable` captures
  whatever fallback took focus after the button lost it rather than the button itself (R-0Q647).
- Verification: Focus `session-marked-suspend` by keyboard, press Enter/Space while the fake helm holds
  `GET /api/sessions?host=2`, render a frame (`show_next_frame`), observe `focused_id` leaves `session-marked-suspend`,
  then reply with an idle listing and observe focus does not land on `session-marked-count`.
- Fix: Render `Surface::Bar` with `.busy(disabled)` (or
  `.busy(unavailable == Some(CHECKING)).disabled(unavailable.is_some() && unavailable != Some(CHECKING))`) so the button
  remains focusable during its own activity read while still ignoring presses.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `bulk-env-gui/f1` (finding), group `bulk-env-gui`, findings log line 5
