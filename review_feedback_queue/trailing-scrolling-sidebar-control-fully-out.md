# Scrolling a sidebar control fully out of view can put its old help over an open popover for a frame

Reviewed commit: 807c0d332c8d1c78faed166e357319e522cbbf59

## TLDR

Unverified after investigation. Help may briefly obscure an open menu as a sidebar row scrolls away.

## Details

Review focus-1/l2 at 807c0d332c8d1c78faed166e357319e522cbbf59

Under crates/gui/farhelm-gui/src, hosts.rs:844–854 keeps rows in a scrolling column and :1206 supplies beside help.
layers.rs:3263–3300 queues the current card with open surfaces. layers/tooltip.rs:406–415 records the current clip, and
:673–681,1043–1053 defer hover settlement. layers/beside.rs:123–128 returns ordinary placement for an empty intersection
before :185 checks the panels. Prepaint at :615–623,665–678 applies that placement without another panel check. A scroll
that clips a hovered control with another row's menu still visible can therefore skip the new protection. Synthesis
narrows the missing premise. vendor/gpui/src/window.rs:2416–2418,4446–4451 draws and presents in the same callback, so
deferred cleanup cannot be relied on to suppress that scene. layers/tooltip.rs:393–398 returns tracked bounds without
testing the clip. Still unverified is whether a real scroll retains both that tooltip and an intersecting menu in this
scene. Verify via frame-level inspection of a scrolling Hosts list with an open panel. Withhold fully clipped sidebar
help or check the fallback against panels too.

Suggested bucket: other, transient visual overlap. Confidence: likely, simultaneous panel and clipped-help geometry
unverified. Source only.

Possible coverage: R-WN3S5, R-3Q60E require clearance.
