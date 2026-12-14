---
kind: fixed
---

A click on a link in a terminal or an Antigravity (ACP) reply is now refused, with an explanation, when the box showing
where the link goes is partly hidden under the quick-launch indicator, the launch status at the bottom of the window or
a tooltip. Before, the click went through even though you could not see the whole destination, including a tunnel to a
port on a remote host.

Context for curation: the same refusal already applied when a dialog or menu covered the destination box. Move the
pointer off the link and back once the covering box is gone to open it. "Quick-launch indicator" is the name the
v0.31.0 notes gave the amber sequence pill; the launch status is what the docs call "a small status at the bottom of the
window" (start-a-session). The v0.31.0 notes already promised this refusal for tooltips and the quick-launch indicator
in terminals. Until this change the spec recorded the tooltip, quick-launch indicator and launch status as a known gap
in the current app; when that gap first shipped is a guess the curator should check.
