# Launcher::reset_choices lacks the busy guard for in-flight YOLO/hook writes on pre-redraw clicks

Reviewed commit: 8f4bf2df948a5223433ee0028d111e0508786750

## TLDR

While a launcher YOLO "don't ask again" setting save (or Restart hook setup save) is in flight, the "Reset choices"
button is disabled visually on the next frame, but its click handler does not check whether that save is in flight; a
click dispatched before the redraw still wipes the draft choices and retires the pending launch question.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Launcher::reset_choices lacks the busy guard for in-flight YOLO/hook writes on pre-redraw clicks

Reviewer record `launcher-and-templates/f2` (finding, log line 10); location:
`crates/gui/farhelm-gui/src/launcher/view.rs:1709-1726`.

Reviewed commit: 8f4bf2df948a5223433ee0028d111e0508786750 Suggested bucket: other (narrow pre-redraw race that wipes
local launcher draft choices and retires an open YOLO/hook question rather than corrupting saved state) Confidence:
confirmed proposed_drop: none possible_cover: none TLDR: While a launcher YOLO "don't ask again" setting save (or
Restart hook setup save) is in flight, the "Reset choices" button is disabled visually on the next frame, but its click
handler does not check whether that save is in flight; a click dispatched before the redraw still wipes the draft
choices and retires the pending launch question. Details: In `crates/gui/farhelm-gui/src/launcher/view.rs:2630` and
`:3212-3214`, `launcher-reset` is marked `.busy(holding)` where
`holding = self.yolo_in_flight(cx) || self.hook_write_in_flight(cx)`
(`// Busy while the YOLO question's host write is out, as the old button was disabled while busy`). `Button::busy(true)`
only stops attaching `on_click` on the next render (`crates/gui/farhelm-gui/src/components/button.rs:1126-1127`), so
handlers for buttons disabled on state transitions must guard themselves (as `on_dismiss` at `view.rs:236`, `press_at`
at `view.rs:1534`, `cancel` at `view.rs:1750`, and `open_save_panel` at `view/save.rs:39` for `yolo_in_flight` do).
Commit 8f4bf2df948a5223433ee0028d111e0508786750 widened `yolo_in_flight(cx)` to hold the launcher across
`yolo_writes_in_flight > 0` and kept `launcher-reset` busy under `holding`, yet `Launcher::reset_choices`
(`view.rs:1709-1726`) never checks `self.yolo_in_flight(cx) || self.hook_write_in_flight(cx)` (pre-existing gap exposed
on the widened hold; `open_save_panel` in untouched `view/save.rs:39` similarly checks `yolo_in_flight` but omits
`hook_write_in_flight`). If a click hits `launcher-reset` after `owner.write_started(cx)` (`yolo_question.rs:739`) and
before the redraw, `reset_choices` resets agent/model/effort/search and calls `self.changed(cx)`, dropping
`self.yolo = None` (preventing the confirmed launch from starting after the host write succeeds, and if it fails,
hitting `f1`). How to verify: In `crates/gui/farhelm-gui/src/launcher/yolo_tests.rs`, start the permanent YOLO host
write and dispatch a click on `launcher-reset` before redrawing; `reset_choices` resets the draft and clears
`self.yolo`. Fix: Add `if self.yolo_in_flight(cx) || self.hook_write_in_flight(cx) { return; }` at the top of
`Launcher::reset_choices` (`view.rs:1709`), matching `cancel` (`view.rs:1750`) and `press_at` (`view.rs:1534`) (and add
`|| self.hook_write_in_flight(cx)` to `open_save_panel` at `view/save.rs:39`).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `launcher-and-templates/f2` (finding), group `launcher-and-templates`, findings log line 10
