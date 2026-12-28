# Credentials Discard still drops choices when mouse-down precedes presentation and release follows it

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A press begun on empty space as a refused save brings Discard back can still discard the unsaved choices.

## Details

### Source from `hosts/l9`

Change under review: b8e9427fa98da60e0ca14fd85472e0e6890f0183 (incomplete fix, pre-existing click semantics)

Location: `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:383`

The new frame key at credentials.rs:365-369 separates the drawn buttons, but 383 only checks presentation at release.
vendor/gpui/src/elements/div.rs:3119-3145,3262-3299 keeps the down on the drawn button through redraw and dispatches
click on release. crates/gui/farhelm-gui/src/components/mod.rs:493-497 forwards it. Once presented, prompt.rs:1265-1275
returns the selection from shown() regardless of press start. Nothing changed the draft, so credentials.rs:428-435
reloads it. Compare hosts/INTERNALS.md:230-235. The test in hosts/settings/tests.rs:2162-2195 finishes the early click
before presentation and misses the split gesture. Check shown_before_press(cx) as in settings/configured.rs:181-186 and
cover presentation between down and up. Synthesis extension: the identical split-press issue affects Discard after a
refused tunnel or checkout save at hosts/settings/tunnels.rs:199-229 and hosts/settings.rs:1596-1616.
prompt.rs:1291-1305 reuses the same snapshot through the mouse-down refresh when the offer and draft match. Those
siblings predate #6418.

Suggested bucket: other, loses unsaved form choices but no saved settings change

Confidence: confirmed (source only)

Possible cover: R-5NHH8 covers early input generally but the explicit footer guard R-2JC9M and R-G9KB0 apply here

Proposed drop: none
