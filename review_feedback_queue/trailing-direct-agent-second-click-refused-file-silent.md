# A second stationary click on a covered or clipped file link in a direct-agent transcript clears the refusal and stays silent instead of refusing again

Reviewed commit: 11ed71391c3a55063b0ee46bf44215c350f2ca22

## TLDR

When you click a downloadable file path in a directly integrated agent's transcript while its hover card is clipped or
covered by another Farhelm surface (such as an approval card, sequence pill, or tooltip), Farhelm refuses the click and
explains why. If you click the same path a second time without moving the pointer, the explanation disappears and
nothing happens at all, while the hover card stays suppressed until you move off the link—contrary to the behavior for
web links and self-covering file cards, which refuse again.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### A second stationary click on a covered or clipped file link in a direct-agent transcript clears the refusal and stays silent instead of refusing again

Reviewer record `transcript-links-and-overlays/l1` (finding, log line 5); location:
`crates/gui/farhelm-gui/src/direct_agent/links.rs:1038`.

Reviewed commit: 11ed71391c3a55063b0ee46bf44215c350f2ca22 (at eb65f30ac97ace103892d916d4adaabb1ef9858b) Suggested
bucket: other Confidence: confirmed proposed_drop: none possible_cover: none

TLDR: When you click a downloadable file path in a directly integrated agent's transcript while its hover card is
clipped or covered by another Farhelm surface (such as an approval card, sequence pill, or tooltip), Farhelm refuses the
click and explains why. If you click the same path a second time without moving the pointer, the explanation disappears
and nothing happens at all, while the hover card stays suppressed until you move off the link—contrary to the behavior
for web links and self-covering file cards, which refuse again.

Details: R-NFHM0 (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:535-539`) states: "A refused click holds its
link back, web or file: no display opens for it and no new check starts until the pointer reaches another link or
leaves, or a redraw draws another link, or none, at its place ..., so a second click with the pointer still in place is
refused again rather than borrowing a display that reopened under it."

In `crates/gui/farhelm-gui/src/direct_agent/links.rs`:

1. On Click 1 of a downloadable file link whose disclosure is clipped or covered (not self-covering, so `left()` did not
   run and `self.held_back_file` is `false`), `released()` (`links.rs:1038-1061`) takes the `else` branch, calls
   `files.clicked(...)`, gets `Some(refusal)`, and calls `self.refuse(refusal, held, cx)` (`links.rs:1059`). `refuse()`
   sets `self.refused = Some(held)` and `self.raise_refusal = true`, leaving `self.held_back_file == false`.
2. On the next render, `follow_hover()` (`links.rs:426`) and `place_disclosure()` (`links.rs:455`) both filter on
   `self.refused.is_none()`, so the file check is cancelled and `self.disclosure` is closed and set to `None`.
3. On Click 2 without moving the pointer: `capture_press()` (`links.rs:853-857`) hides and clears `self.refusal`;
   `pressed()` (`links.rs:905-921`) records `file_held_back: false` (since `self.held_back_file` is `false`) and
   `disclosure: None` (since `self.disclosure` was closed by the hold); and `released()` (`links.rs:1039-1052`) hits
   `else { return; }` silently.
4. Thus Click 2 clears Click 1's refusal and produces no refusal, while `self.refused` remains set so no disclosure
   opens either.

Note: The same asymmetry also exists in `crates/gui/farhelm-gui/src/terminal/attached.rs:2640-2668` (where
`held_back_file` is only populated in `display_covers_pointer`, not when `files.clicked` returns a refusal, though
`attached.rs` did not claim in R-NFHM0 that a second click on a refused file link refuses again). No transfer happens on
Click 2, so this is a correctness/parity issue rather than a security bypass.

How to verify: In `direct_agent/tests.rs`, cover a ready file link's disclosure (e.g. with an approval card or
off-screen push), click once (assert refusal shown), draw a frame, and click a second time at the same point; observe
`h.refusal()` is `None` while `h.read(|v, _| v.links.held_back())` is still `true`.

Fix: In `TranscriptLinks::released` (`links.rs:1058-1060`), set `self.held_back_file = true` when a downloadable file
link click is refused (since `FileLinks::clicked` only returns `Some(refusal)` for a ready downloadable file, never an
over-limit file). That makes Click 2 under the same hold refuse with `Hidden::NotVisible.file_words(action)` just like a
self-covering file hold and a refused web link.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `transcript-links-and-overlays/l1` (finding), group `transcript-links-and-overlays`, findings log line 5
