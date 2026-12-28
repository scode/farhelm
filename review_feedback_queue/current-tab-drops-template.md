# Clicking the current tab can discard a waiting template when a checkout name advances before redraw

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Clicking the current tab can discard a waiting template when a checkout name advances before redraw

## Details

### Source from `launcher/l7`

Change under review: f49354cd2a7529209fb156c3a3f43a6b6968bc5c

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:1198`

Source inspection only. Paths under crates/gui/farhelm-gui/src/. For Clone with a numbered checkout
(launcher/draft.rs:1478–1505), a preview can be outstanding before a catalog Retry (launcher/view.rs:1980–1984). Pick a
template during Retry. The preview callback advances the name on conflict immediately
(launcher/view/checkout.rs:707–715). Before the next render rebaselines at launcher/view.rs:2868–2873, a same-tab click
still calls choose (components/tab_strip.rs:141–144,306–308), switch_tab (launcher/view.rs:3260–3264,
launcher/view/hook_question.rs:160–165) and changed. The entire draft now differs from the pick at 1198, so the queue
drops despite no user change, contrary to R-4VP47. Compare before and after the actual edit or update the baseline at
the automatic mutation. The folder-default test settles before the no-op press and misses this interval.

Suggested bucket: other, narrow click timing and the user is told of the drop

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
