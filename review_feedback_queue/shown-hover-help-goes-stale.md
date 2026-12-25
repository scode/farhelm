# Hover help on screen does not change when its control does

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user fills in New session for a sandbox and rests the pointer on the main button while the list of recipes is still
loading. The help says "Loading recipes…". The list arrives and the button becomes usable, but the help still says it is
loading, so they go on waiting until they happen to move the pointer. In the same way, help resting on a session's
status dot goes on naming the old status after the agent has changed state.

## Details

`help_drawn` (`crates/gui/farhelm-gui/src/layers/tooltip.rs:582`) refreshes the copy kept for a later showing. Its
comment says that a tooltip already waiting or showing keeps the words it began with. `settle_hover` (line 659) acts
only when the pointer reaches a different control. The launch button's help is the current reason it is unavailable
(`crates/gui/farhelm-gui/src/launcher/view.rs:3298`), which can be the loading words in
`crates/gui/farhelm-gui/src/launcher/request.rs:157`. The status dot's help is built from the live status (`dot_help`,
`crates/gui/farhelm-gui/src/session_list/seen.rs:114`). Host progress is unaffected, since its card is a live view.

Fix: when the control whose help is showing is drawn with different plain help, replace the shown words. Leave lazily
built cards as they are.

Suggested bucket: `other`. The control itself is right and moving the pointer cures it. Confidence: confirmed from
source; not observed running.

Possible cover: R-KYSGE (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`) says a re-render does not change a tooltip
already waiting or showing. Its reasoning concerns lazily built cards, and it does not say that stale words are
accepted.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
