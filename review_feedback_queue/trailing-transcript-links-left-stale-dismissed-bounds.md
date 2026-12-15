# TranscriptLinks::left checks stale drawn bounds of a dismissed disclosure without checking whether its layer is open, mistaking another overlay for a self-covering display

Reviewed commit: 11ed71391c3a55063b0ee46bf44215c350f2ca22

## TLDR

After you dismiss a link's hover card with Escape in a directly integrated agent's transcript and move the pointer onto
the area where that closed card used to be (for example, onto the second line of a wrapped link), if another Farhelm
surface such as a dialog or approval card later covers the pointer, Farhelm mistakes that surface for the closed hover
card covering the pointer itself. The link stays hovered underneath and is wrongly locked into a self-covering hold.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### TranscriptLinks::left checks stale drawn bounds of a dismissed disclosure without checking whether its layer is open, mistaking another overlay for a self-covering display

Reviewer record `transcript-links-and-overlays/f2` (finding, log line 8); location:
`crates/gui/farhelm-gui/src/direct_agent/links.rs:746`.

Reviewed commit: 11ed71391c3a55063b0ee46bf44215c350f2ca22, b685eed1639cccaadd569dadcdb5e1db3a8fca93 (at
eb65f30ac97ace103892d916d4adaabb1ef9858b) Suggested bucket: other Confidence: confirmed proposed_drop: none
possible_cover: none

TLDR: After you dismiss a link's hover card with Escape in a directly integrated agent's transcript and move the pointer
onto the area where that closed card used to be (for example, onto the second line of a wrapped link), if another
Farhelm surface such as a dialog or approval card later covers the pointer, Farhelm mistakes that surface for the closed
hover card covering the pointer itself. The link stays hovered underneath and is wrongly locked into a self-covering
hold.

Details: In `crates/gui/farhelm-gui/src/direct_agent/links.rs:464-488`, when a link's disclosure layer is closed with no
press (Escape), `place_disclosure` sets `shown.dismissed = true` and keeps `self.disclosure = Some(shown)` for as long
as the pointer remains on the same link occurrence `(row, link, target)`. Closing the layer never clears `shown.drawn`,
so `shown.drawn.get()` retains the closed panel's last `DrawnPanel` bounds.

In `TranscriptLinks::left` (`crates/gui/farhelm-gui/src/direct_agent/links.rs:743-762`), the check for whether the
link's own display covered the resting pointer is:

```rust
let covered = self.pointer == Some(pointer)
    && self
        .disclosure
        .as_ref()
        .and_then(|shown| shown.drawn.get())
        .is_some_and(|panel| panel.bounds.contains(&pointer));
```

It does not verify that `!shown.dismissed` or that `shown.layer` is still open (`layers::is_open(layer, window, cx)`).

Route in shipped code:

1. Hover a wrapped multi-line link (or a link near the top/bottom where popover clamping overlaps the link's row offset
   12 px right). Its disclosure opens at `panel.bounds`, covering part of the link (e.g., line 2 of a wrapped URL or
   file path).
2. Dismiss the disclosure with Escape (`shown.dismissed = true`, layer closed, `self.disclosure` retained with stale
   `shown.drawn`).
3. Move the pointer onto line 2 (or 15 px right on a clamped row) within the same link occurrence: `self.hover` stays on
   the same occurrence so `self.disclosure` is kept, and `self.pointer` is now inside the stale `panel.bounds`.
4. Another blocking overlay opens over the resting pointer (e.g., a keyboard-opened dialog like Cmd+K / Cmd+N, an
   approval card, or the inert scrim), firing `on_hover(false)` -> `links.left(window, cx)`.
5. Because `self.pointer == Some(pointer)` and the stale `panel.bounds` contain `pointer`, `covered` evaluates to
   `true`. `left()` returns early without calling `hover_to(None)`, keeping `self.hover` active behind the overlay and
   setting `self.refused = Some(...)` (and `self.held_back_file = true` for a ready file link, turning future clicks
   after the overlay closes into a spurious "enlarge the window" refusal).

Note: `AttachedTerminal::display_covers_pointer` (`crates/gui/farhelm-gui/src/terminal/attached.rs:3072-3080`) has the
same missing `is_open`/`dismissed` guard, though its reachability is narrower because `dismissed_at` is per-cell rather
than per-link.

Caveat: Fails closed (never opens a link or transfers a file without disclosure), so this is a correctness/state-machine
defect rather than a security bypass.

How to verify: Hover a wrapped link in `direct_agent/tests.rs`, dismiss its disclosure with `layers::dismiss_top`, move
the pointer onto the second line of the same link inside the old disclosure's bounds, then open an approval card or
dialog over that point; observe `view.links.held_back()` becomes `true` and `self.hover` is not cleared.

Fix: In `TranscriptLinks::left` (`crates/gui/farhelm-gui/src/direct_agent/links.rs:746-751`), filter
`self.disclosure.as_ref()` by `!shown.dismissed && shown.layer.is_some_and(|layer| layers::is_open(layer, window, cx))`
(and apply the equivalent `shown.dismissed_at.is_none() && shown.layer.is_some_and(...)` check in
`AttachedTerminal::display_covers_pointer`).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `transcript-links-and-overlays/f2` (finding), group `transcript-links-and-overlays`, findings log line 8
