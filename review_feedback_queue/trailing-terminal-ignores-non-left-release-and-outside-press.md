# AttachedTerminal ignores non-left mouse releases and outside mouse presses

Reviewed commit: 6adae0acc89ec6236ed8d7560abcb662d636fae0

## TLDR

The fix that stops separate clicks or macOS Control-click button translation from pairing an earlier link press with a
later release was applied only to direct-agent transcripts, not ordinary terminals; in a terminal, a non-left release or
an outside press leaves the earlier link press armed while suppressing its hover preview.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Bucket uncertainty: borderline between `highest` and `high` if the outside-press-without-motion precondition in Route B
is judged unlikely without an overlay appearing at the press spot (stranding `link_press`/`select` and suppressing
disclosures after `MouseUp(Right)` would still be at least `high`). Kept in `highest` under the unattended
trailing-review rule because the route is established in source and matches the security rationale of `6adae0acc8`.

### AttachedTerminal ignores non-left mouse releases and outside mouse presses, leaving a terminal link press stranded

Reviewer record `link-tunnel/f2` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/terminal/attached.rs:2134`.

Reviewed commit: 6adae0acc89ec6236ed8d7560abcb662d636fae0 Suggested bucket: highest Confidence: confirmed Proposed drop:
none Possible cover: none

TLDR: The fix that keeps separate clicks or macOS Control-click button translation from pairing an earlier link press
with a later release was applied only to the direct-agent transcript, not to ordinary terminals. In a terminal, a
non-left release (such as releasing while holding Control on macOS) or a second press outside the terminal grid leaves
the earlier link press active while suppressing its hover preview, allowing a later left release within click jitter to
open a tunnel or spoofed hyperlink without a visible preview.

Details:

- Commit `6adae0acc8` fixed `DirectAgentView` by adding window-level capture listeners in
  `TranscriptLinks::press_follower` (`crates/gui/farhelm-gui/src/direct_agent/links.rs:725-736`) that call
  `cancel_gesture` on ANY `MouseDownEvent` and on any `MouseUpEvent` where `event.button != MouseButton::Left`.
- `AttachedTerminal` (`crates/gui/farhelm-gui/src/terminal/attached.rs:2123-2152`) has neither guard:
  1. Its window-level `MouseUpEvent` handler (`attached.rs:2134-2152`) checks `if event.button == MouseButton::Left` and
     silently ignores non-left releases (`MouseButton::Right`, etc.) without clearing `self.link_press` or
     `self.select`.
  2. It has no window-level `MouseDownEvent` capture listener to cancel `self.link_press` / `self.select` when a second
     press lands outside `terminal-grid` (for example on an overlay, approval card, notice, dialog, or another control).
- Concrete trigger routes (source-verified):
  - Route A (macOS Control-left button translation + overlay/outside press): Hover a remote loopback link or spoofed OSC
    8 hyperlink in a terminal so its disclosure is shown and presented. Press Left on the link (`attached.rs:3857-3914`
    stores `self.link_press = Some(LinkPress { visibility: Ok(()), destination: Remote(..), ... })`). Hold Control and
    release: macOS GPUI translates the release to `MouseUpEvent(Right)`, which `attached.rs:2140` ignores.
    `self.link_press` and `self.select` remain armed, and `place_disclosure` (`attached.rs:2940`,
    `let pressing = self.link_press.is_some() || ...`) suppresses reopening the disclosure panel. If a subsequent press
    lands outside `terminal-grid` (e.g., on an overlay/popover/approval card at those coordinates, or another control
    without intervening motion past `CLICK_JITTER`), `AttachedTerminal::press` never runs to clear `self.link_press`. A
    subsequent `MouseUpEvent(Left)` (with `Cmd` held for a tunnel, or plain for an OSC 8 link) within `CLICK_JITTER`
    hits the window-level `MouseUpEvent` handler at `attached.rs:2134` and invokes `link_released` with the stale
    `press.visibility == Ok(())`, opening the tunnel or spoofed link with no preview on screen.
  - Route B (exact analog of `another_press_anywhere_ends_the_transcript_click_and_drag` in
    `direct_agent/tests.rs:4674`): Press Left on a disclosed link at `on`, press another mouse button outside
    `terminal-grid` (no intervening move past `CLICK_JITTER`), then release Left with Cmd at `on`. `link_released` still
    fires on the stale `self.link_press`. (Note: a `MouseDown(Right)` landing directly on `terminal-grid` itself DOES
    clear `self.link_press` via `AttachedTerminal::press` at `attached.rs:3878-3899`, so the specific pure-same-spot
    `Left down -> Right up -> Right down -> Left up` sequence on bare `terminal-grid` is cleared by `Right down`, unlike
    `DirectAgentView` before `6adae0acc8`; however, `Right up` still strands `link_press` and `select` while suppressing
    the disclosure, and any press outside `terminal-grid` leaves `link_press` armed.)
- Bucket note: Recorded in `highest` because an established route (stranding `link_press` via non-left release or an
  outside press, followed by a left release with Cmd or on a spoofed OSC 8 link) bypasses the disclosure safeguard
  (`R-7RPY1`, `R-47Y29`, `R-SZ05K`), matching the security rationale of `6adae0acc8`. If the
  outside-press-without-motion precondition in Route B is considered unlikely without an overlay appearing at `on`, the
  impact of the stranded gesture + suppressed disclosure after `MouseUp(Right)` would still be at least `high`.
- How to verify: Port `another_press_anywhere_ends_the_transcript_click_and_drag` and a `MouseUp(Right)` stranding test
  to `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`.
- Fix: Mirror `TranscriptLinks::press_follower` in `AttachedTerminal`'s `room` canvas (`attached.rs:2123-2152`):
  register capture-phase `MouseDownEvent` and non-Left `MouseUpEvent` window listeners that cancel `self.link_press` and
  unfinished `self.select` (notifying when cleared so a suppressed disclosure can reopen), while leaving
  `self.press_visibility` intact for the incoming press.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `link-tunnel/f2` (finding), group `link-tunnel`, findings log line 2
