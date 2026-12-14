# Switching tabs leaves terminal link presses active across hidden tabs

Reviewed commit: d420db49f397b106bfc4b9c62f47a6472e9f6b0c

## TLDR

Switching away from a terminal tab by keyboard while a mouse press is held on a link does not cancel that press;
switching back and releasing over the same spot can still open a remote localhost tunnel or a spoofed OSC 8 hyperlink
with no preview on screen.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tab switches only cancel transcript link presses, leaving terminal link presses active across hidden tabs

Reviewer record `link-tunnel/f1` (finding, log line 1); location: `crates/gui/farhelm-gui/src/terminal/set.rs:1408`.

Reviewed commit: d420db49f397b106bfc4b9c62f47a6472e9f6b0c Suggested bucket: highest Confidence: confirmed Proposed drop:
none Possible cover: none

TLDR: Switching away from a terminal tab by keyboard while a mouse press is held on a link does not cancel that press.
Dragging, releasing, and starting another click on the other tab goes unseen by the hidden terminal, so switching back
and releasing over the same spot can still open a remote localhost tunnel or a spoofed hyperlink without its warning or
destination preview on screen.

Details:

- `crates/gui/farhelm-gui/src/terminal/set.rs:1408-1417` (`TerminalSet::show_tab`) only calls `tab_hidden` when hiding a
  `DirectAgentView` (`if self.chosen.is_none() && id.is_some() && let Some(view) = self.main.direct_agent()`). Switching
  away from a main `AttachedTerminal` (`MainSurface::Terminal`) or from any shell tab (`self.chosen.is_some()`) leaves
  that `AttachedTerminal`'s `link_press`, `select`, and `drag_notice.pressed` intact.
- In `crates/gui/farhelm-gui/src/terminal/attached.rs:2123-2152`, `AttachedTerminal` registers its window-level
  `MouseMoveEvent` and `MouseUpEvent` listeners inside `room`'s paint callback on every frame it is rendered. Once
  `TerminalSet::render` (`set.rs:2731`) stops rendering the hidden tab, the hidden `AttachedTerminal` misses every mouse
  move and release that happens while another tab is shown.
- Concrete trigger route (source-verified):
  1. In a remote session on macOS (with tunnel consent granted, or on any platform for a spoofed OSC 8 hyperlink), hover
     a loopback URL or OSC 8 hyperlink in a main terminal or shell tab so its disclosure panel is visible and presented.
  2. Press the primary mouse button on the link (`AttachedTerminal::press`, `attached.rs:3857-3914`), storing
     `self.link_press = Some(LinkPress { visibility: Ok(()), destination: Remote(..), ... })`.
  3. Switch to another tab with the keyboard tab-cycle shortcut (`TerminalSet::step` -> `choose` -> `set_choice` ->
     `show_tab`, `set.rs:1354-1417`). `show_tab` does not notify the hidden `AttachedTerminal`.
  4. On the newly shown tab, drag far past `CLICK_JITTER`, release the button, and start a fresh press (or move back
     within `CLICK_JITTER` of the original coordinates).
  5. Switch back to the original tab with the keyboard shortcut. Because `self.link_press.is_some()` is still true,
     `place_disclosure` (`attached.rs:2940`) treats `pressing` as true and keeps the disclosure panel closed.
  6. Release the primary mouse button (with Cmd held for a tunnel, or plain for an OSC 8 link) within `CLICK_JITTER` of
     the original press. `AttachedTerminal::link_released` (`attached.rs:2584-2673`) consumes the stale
     `self.link_press` from step 2, sees `press.visibility == Ok(())` and matching `destination`, and immediately opens
     the localhost tunnel or spoofed OSC 8 target with no disclosure visible on screen — violating R-7RPY1, R-Y6G4A,
     R-47Y29, and R-SZ05K. (Note: file links are saved from transfer because `attached.rs:2624` re-checks
     `disclosure::visibility` at release, which returns `Err(Hidden::NotVisible)` for the closed layer; web/OSC 8 links
     and tunnel opens rely solely on `press.visibility`.)
- Additionally, a late `MouseDown` dispatched to the hidden `AttachedTerminal`'s previous frame before the new tab
  paints is not refused (unlike `DirectAgentView::tab_hidden` withdrawing row probes).
- How to verify: Mirror `switching_to_a_shell_tab_cancels_a_transcript_link_press`
  (`crates/gui/farhelm-gui/src/terminal/set/tests.rs:4979`) for a main `AttachedTerminal` and a shell tab
  `AttachedTerminal` with a remote loopback link or OSC 8 hyperlink.
- Fix: Add a `tab_hidden` method on `AttachedTerminal` (clearing `link_press`, `select`, `drag_notice.pressed`, and
  cancelling stale hover/press admission for the old frame) and call it in `TerminalSet::show_tab` for whichever surface
  (`self.main` or the previously chosen shell tab in `self.tabs`) is being hidden whenever `self.chosen != id`.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `link-tunnel/f1` (finding), group `link-tunnel`, findings log line 1
