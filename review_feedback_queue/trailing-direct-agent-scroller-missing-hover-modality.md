# Direct-agent transcript scroller omits InputModalityIndependent hover mode, so any key press drops hover, breaks Escape dismissal, disables wheel/output hover tracking, and lowers raised refusals

Reviewed commit: 11ed71391c3a55063b0ee46bf44215c350f2ca22

## TLDR

In a directly integrated agent's transcript, pressing any key (including Escape, typing a prompt, or keyboard-answering
an approval card) makes Farhelm think the mouse left the transcript. That breaks three behaviors: pressing Escape to
dismiss a link hover loses the dismissal so the hover pops right back up on a 1 px nudge within the same link; typing a
prompt disables hover tracking when new output arrives or you scroll with the mouse wheel until you move the pointer;
and pressing a key while a refused link's explanation is raised above an approval card drops the explanation back behind
the card.

## Details

Bucket: `high`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Direct-agent transcript scroller omits InputModalityIndependent hover mode, so any key press drops hover, breaks Escape dismissal, disables wheel/output hover tracking, and lowers raised refusals

Reviewer record `transcript-links-and-overlays/f1` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:4601`.

Reviewed commit: 11ed71391c3a55063b0ee46bf44215c350f2ca22, b685eed1639cccaadd569dadcdb5e1db3a8fca93 (at
eb65f30ac97ace103892d916d4adaabb1ef9858b) Suggested bucket: high Confidence: confirmed proposed_drop: none
possible_cover: none

TLDR: In a directly integrated agent's transcript, pressing any key (including Escape, typing a prompt, or
keyboard-answering an approval card) makes Farhelm think the mouse left the transcript. That breaks three behaviors:
pressing Escape to dismiss a link hover loses the dismissal so the hover pops right back up on a 1 px nudge within the
same link; typing a prompt disables hover tracking when new output arrives or you scroll with the mouse wheel until you
move the pointer; and pressing a key while a refused link's explanation is raised above an approval card drops the
explanation back behind the card.

Details: At `crates/gui/farhelm-gui/src/direct_agent/view.rs:4583-4607`, the transcript `scroller` attaches
`.on_hover(...)` without `.hover_listener_mode(HoverListenerMode::InputModalityIndependent)` (unlike `AttachedTerminal`
at `crates/gui/farhelm-gui/src/terminal/attached.rs:2276`).

In GPUI (`vendor/gpui-pre/src/elements/div.rs:1793-1811`, `3247-3258` and `vendor/gpui-pre/src/window.rs:789-798`,
`6090-6098`), the default `HoverListenerMode::InputModalityAware` reports `is_hovered == false` whenever
`window.last_input_was_keyboard()` is true. Every `PlatformInput::KeyDown(_)` sets
`last_input_modality = InputModality::Keyboard` and triggers `window.refresh()`, which causes `scroller`'s `on_hover`
listener to fire `hovered = false` -> `view.links.left(window, cx)`
(`crates/gui/farhelm-gui/src/direct_agent/links.rs:743-762`) even though the pointer has not moved. Furthermore,
`PlatformInput::ScrollWheel` does not reset `last_input_modality` (`vendor/gpui-pre/src/window.rs:6090-6095`), so
`self.over` remains `false` across wheel scrolling and streamed output until a `MouseMove` or `MouseDown` arrives.

Concrete failures against R-NFHM0 (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) and R-FV5SS
(`crates/gui/farhelm-gui/src/layers/CONTRACT.md`):

1. **Escape dismissal is lost on the same link copy**: Pressing Escape dispatches `KeyDown`, dismissing the disclosure
   layer and setting keyboard modality. On the next paint, `on_hover(false)` calls `links.left()`, which calls
   `hover_to(None)` and clears `self.hover`; `place_disclosure` then drops `self.disclosure` (discarding
   `dismissed: true`). Moving the mouse 1 px within the same link copy restores mouse modality and immediately reopens
   the dismissed display. The test
   `moving_straight_to_another_copy_of_an_address_shows_its_own_display_after_the_first_was_dismissed`
   (`crates/gui/farhelm-gui/src/direct_agent/tests.rs:6897-6947`) missed this because it called `layers::dismiss_top`
   directly instead of simulating an Escape keydown.
2. **Resting-pointer hover tracking stops after typing**: After typing a prompt (or any keystroke) with the pointer
   resting over the transcript, `links.left()` sets `self.over = false`. Subsequent streamed output and wheel scrolls do
   not restore mouse modality, so `TranscriptLinks::repainted` (`crates/gui/farhelm-gui/src/direct_agent/links.rs:778`)
   returns immediately (`if !self.over`), failing to hover links that scroll under the resting pointer or drop stale
   state.
3. **Raised refusal explanation drops behind approval cards on any key press**: While a refused click's explanation is
   raised above an approval card (R-FV5SS) and the card stays keyboard-answerable (R-Y1J1E), pressing any key (e.g.,
   Tab/Enter or a shortcut) triggers `links.left()` -> `hover_to(None)` -> `end_hold()`, clearing `self.refused` and
   `self.raise_refusal` and lowering the explanation behind the card while the pointer has not moved.

Caveat: This is a UX/parity defect rather than a security bypass—dropping `self.hover` and `self.disclosure` on
`KeyDown` causes any immediate click without a visible disclosure to fail closed (`Hidden::NotVisible` or silent no-op).

How to verify: In `direct_agent/tests.rs`, simulate an actual Escape keystroke (`simulate_keystrokes("escape")`) instead
of calling `layers::dismiss_top` in
`moving_straight_to_another_copy_of_an_address_shows_its_own_display_after_the_first_was_dismissed`, then nudge the
pointer 8 px within the first copy and observe the display reopening; or press a key before wheel-scrolling a link under
a resting pointer and observe `repainted` ignoring it.

Fix: Add `.hover_listener_mode(HoverListenerMode::InputModalityIndependent)` to `scroller` in
`crates/gui/farhelm-gui/src/direct_agent/view.rs` (matching `AttachedTerminal` at
`crates/gui/farhelm-gui/src/terminal/attached.rs:2276`), and test Escape dismissal with a real key event.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `transcript-links-and-overlays/f1` (finding), group `transcript-links-and-overlays`, findings log line 4
