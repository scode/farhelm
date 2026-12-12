# A capped popover lacks outside dismissal while hidden

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Clicking elsewhere while the command menu has too little space leaves it open with the old selection when the pane
grows.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l60`, log line 139, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/layers.rs:2884-2889`

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377 at pinned tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
Clicking elsewhere while there is too little room to show the command list leaves the list open. It returns with the old
selection when space becomes available, without another edit.

Details: At the reviewed commit and tip, crates/gui/farhelm-gui/src/direct_agent/slash.rs:596-618 uses a capped floating
popover. crates/gui/farhelm-gui/src/layers.rs:2586-2598 puts the outside-press close on its content wrapper. With less
than the requested height, :2884-2889 skips layout of that wrapper and :2942-2944 skips paint.
vendor/gpui-pre/src/elements/div.rs:264-276,2677-2682,2877-2881 installs the capture listener only during paint.
vendor/gpui-pre/src/window.rs:1156-1160,5914-5926,6440-6449 clears listeners per frame and dispatches only to registered
ones. The floating menu has no focus-exit watcher (layers.rs:935-944,1398-1400). A press outside the anchor on an
otherwise idle part of the pane has no other path to dismiss it.

At tip direct_agent/view.rs:3667-3693 still tracks the anchor and direct_agent/slash.rs:643-650 keeps the highlight
until the layer closes. See reviewed direct_agent/tests.rs:4174-4224 (tip :5122-5173) for the resize and request path
without a press.

R-JARBF layers/CONTRACT.md:314-322 keeps it open on loss of room alone.

R-RWZ0K :330-334 says “Escape, an outside press and its anchor going close it as any popover” and R-X9JFN :352-357
expressly includes this menu. Preserve the outside-press capture in the hidden case without a surface hitbox.

Check a press outside the anchor in a short pane prevents reappearance after resizing, while no press keeps the existing
behavior.

Bucket: other.

Confidence: confirmed by source only. Caveats: Escape, history and loss of the anchor still dismiss. No unintended
command execution or loss established.

possible_cover: l32 is about painting over a request, l9 about a scrolled list. Neither concerns a missing outside
listener. proposed_drop: false. Basis: cited source and R-RWZ0K.

Reachability qualification: confirmed for the new layer API and slash view in isolation. Shipped window reachability
still being checked. The test pane omits session_pane.rs:985-995's nonshrinking header (session_pane/header.rs:578-581)
and bootstrap.rs:58,186 enforces a 560 px minimum window height. Do not infer production loss or even that shrinking the
window by itself suffices. No change to bucket or proposed_drop.

Final scope: the defect is confirmed in the changed public layer behavior, independent of whether particular desktop
metrics reach it (lib.rs:101, layers.rs:595,717,935-944,1201-1224, layers_tests.rs:1510-1550). The shipped slash caller
requires the anchor to start less than 48 logical pixels from the content top (slash.rs:94, layers.rs:2733,2746-2748).
Reviewed view.rs:3178-3187,3258 and tip view.rs:3667-3693,3761-3780 keep the anchor after the turn header. The ordinary
non-title-band session header occupies at least 30 px (session_pane/header.rs:147-148,548-552,573-581). A sufficiently
tall request can take up the transcript's remaining height (agent title at
crates/farhelm-supervisor/src/direct_agent/acp.rs:1969-1979,2005-2008, direct_agent/transcript.rs:1349-1353 and
view.rs:2814-2828,2906-2928,3762-3769). With no additional bands and a single turn header under 18 px, that can put the
anchor below the minimum room threshold. Terminal text goes down to 9 points, but height depends on measured font
metrics (terminal.rs:113-123,180-188,222-224, view.rs:2695-2705,3758-3759). The production scenario is conditional on
those dimensions. No measured platform-specific height claimed.

Check the layer API by extending the existing short-anchor case to cover pressing empty space elsewhere before restoring
room. Keep other, possible_cover as above, proposed_drop false.
