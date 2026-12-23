# History: vendor

Read before changing or removing a cited rule; nothing here is a current rule.

## Corrections at the spec split

- undated (R-GMSQZ): the old text said Farhelm carries two GPUI layers written for the shipping app; at the frozen
  revision `vendor/README.md` lists seven (`frame-source`, `no-kde-blur`, `wayland-drop-position`, `hitbox-occlusion`,
  `mixed-font-ellipsis`, `zoomed-open` and `reduce-motion-observer`) plus additions to two prototype layers, so the rule
  now points at that inventory instead of counting; source: I0187.3

## The frame-source layer's latency target

- undated (R-SKCWW): the `frame-source` layer was kept so that typing latency stays at or below the old app's, the app
  before the GPUI port; source: I0187.4
- 2026-12-23 (R-SKCWW): the rule kept the layer because the frame source GPUI 0.3.12 used on macOS 14 and later,
  `CAMetalDisplayLink`, showed a key press about three refreshes late. gpui 0.3.0 no longer uses that source: it paces a
  window with the view's `CADisplayLink`, and on a Mac with a 60 Hz display typing was no slower without the layer in
  any way the measurement could tell apart (`vendor/README.md`, "The dropped frame-source layer"). On a ProMotion
  display one person typing blind leaned slightly towards the layer but was not sure of a difference; latency was not
  measured there. The maintainer decided to drop it; source: the upgrade to gpui 0.3.0.

retired: R-SKCWW
