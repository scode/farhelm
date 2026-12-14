# Tunnel hint presentation gate clears permanently even when the presented frame was clipped or covered

Reviewed commit: 97a1280764112c130fce8b95cf708f0f4a1c4c90

## TLDR

If a remote localhost tunnel preview first appears while covered by another Farhelm surface (such as an approval card)
or clipped outside a small window, Farhelm marks it as already shown; when that cover disappears or the window grows, a
click can be accepted before the uncovered preview is ever presented on screen.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tunnel hint presentation clears permanently even when the presented frame was clipped or covered

Reviewer record `link-tunnel/f3` (finding, log line 3); location:
`crates/gui/farhelm-gui/src/terminal/disclosure.rs:197`.

Reviewed commit: 97a1280764112c130fce8b95cf708f0f4a1c4c90 Suggested bucket: highest Confidence: confirmed Proposed drop:
none Possible cover: none

TLDR: If a remote localhost tunnel preview first appears while covered by another Farhelm surface (such as an approval
card) or clipped outside a small window, Farhelm treats it as already shown to the user. If that cover later disappears
or the window is enlarged, a click can be accepted on the newly drawn frame before the user has ever seen the uncovered
preview on screen.

Details:

- In `crates/gui/farhelm-gui/src/terminal/disclosure.rs:196-212` (`witnessed`), `prompt::when_shown` is scheduled once
  on the panel's very first paint (`if tunnel_hint && previous.is_none()`), and its callback unconditionally clears
  `panel.awaiting_presentation = false` without checking whether the frame being presented actually fit inside the
  content area (`fits(bounds, area)`) or was uncovered (`layers::pointer_covers(hitbox, window) == Some(false)`).
- On subsequent repaints of the same `DisclosureView` (which retains the same `Drawn` across frames while the hover
  stays on the same link — see `AttachedTerminal::place_disclosure` at
  `crates/gui/farhelm-gui/src/terminal/attached.rs:2961-2968` and `TranscriptLinks::place_disclosure` at
  `crates/gui/farhelm-gui/src/direct_agent/links.rs:372-380`), `witnessed` copies `previous.awaiting_presentation`
  (`false`) and never schedules `when_shown` again.
- Concrete trigger route (source-verified):
  1. On macOS, hover a remote session's loopback link while an approval card (which sits in the approval region above
     popovers per `R-B0G0D`, `R-YNWCW`, and does not block `layers::focus_layer_open` per `R-0FVHQ`) covers the tunnel
     preview panel, or while the window is too small so `fits(bounds, area)` is false.
  2. Frame 1 paints the panel (`previous` is `None`), schedules `prompt::when_shown`, and presents with the panel
     covered or clipped — the user cannot see the tunnel hint.
  3. `when_shown` fires and sets `panel.awaiting_presentation = false` on the shared `Drawn` cell.
  4. The approval card later disappears (e.g., answered/withdrawn/timed out) or the window grows so the panel fits. The
     disclosure layer remains open with the same `Drawn`.
  5. Before Frame 2 is presented on screen, a dirty draw (triggered by pressing `Cmd` or another input event) repaints
     the now-uncovered, fitting panel with `awaiting_presentation: false`.
  6. A click at mouse down before Frame 2's presentation checks `disclosure::visibility` (`disclosure.rs:133-143`):
     `fits` is now true, `pointer_covers` is `Some(false)`, and `!panel.awaiting_presentation` is true — admitting the
     click (opening a tunnel or local browser) before any presented frame ever showed the readable tunnel hint
     (`R-47Y29`, `R-SZ05K`, `R-7RPY1`).
- Bucket note: Recorded in `highest` because the tunnel preview is a security disclosure safeguard (`R-NM54E`,
  `R-47Y29`, `R-7RPY1`) and the route is established in shipped code (matching the exact pre-presentation dirty-draw
  threat model of commit `97a1280764`).
- How to verify: In `attached/tests.rs` or `direct_agent/tests.rs`, hover a remote loopback link while an approval card
  covers the disclosure panel (or with a small window clipping it), call `test_support::show_next_frame(cx)` (so the
  covered/clipped frame presents), dismiss/remove the approval card (or resize larger) and redraw without calling
  `show_next_frame`, then assert `visibility` returns `Err(Hidden::NotVisible)` (currently it returns `Ok(())`).
- Fix: Only clear `awaiting_presentation` after a frame in which the panel was actually fully visible (both
  `fits(bounds, area)` and `layers::pointer_covers(hitbox, window) == Some(false)`), and re-arm `awaiting_presentation`
  whenever a frame paints clipped or covered until a subsequent visible frame is presented.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `link-tunnel/f3` (finding), group `link-tunnel`, findings log line 3
