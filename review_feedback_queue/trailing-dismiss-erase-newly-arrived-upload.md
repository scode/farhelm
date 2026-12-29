# Dismiss can erase a newly arrived upload path before the user sees it, including on Enter or Space

Reviewed commit: 4de9fa8c362b60658202c60940bd042a11ce9ec7

## TLDR

When a second upload finishes just as the user dismisses an older message, the only displayed location of the second
file can disappear before it reaches the screen.

## Details

Review hosts-9/l1 at 4de9fa8c362b60658202c60940bd042a11ce9ec7

Extended after tracing keyboard dispatch. With Dismiss focused, another untyped result appends and notifies at
crates/gui/farhelm-gui/src/terminal/attachments.rs:1698-1705,1728-1735. vendor/gpui/src/window.rs:7254-7260 redraws
dirty content before dispatching the key, without waiting for presentation. The same Dismiss id now captures the later
cutoff at attachments.rs:452-467. components/button.rs:1592-1593 and components/mod.rs:590-600 run that closure on Enter
or Space. The pointer-only branch follows removal. A held mouse click across redraw also uses the latest listener
(vendor/gpui/src/elements/div.rs:3130-3155,3280-3307). The test terminal/attachments/tests.rs:2412-2444 explicitly
dispatches before redraw, missing both orderings. Compare prompt/CONTRACT.md R-TS3VJ. Retain the last presented message
cutoff per queue, constrain pointer clicks to the pressed set and test a dirty redraw before keyboard activation.

Suggested bucket: other. Original file intact, path or failure report missed. Confidence: confirmed by source for
keyboard dispatch, likely for a held pointer on a stationary button. No execution.

Possible coverage: CONTRACT/helm-connection.md R-G9KB0, R-5NHH8, R-XRNS6 allow some early background updates.
CONTRACT/attachments.md R-FSQB0 and R-EDBS2 require keeping untyped paths until dismissed and no silent disappearance.
The new line is never presented in the keyboard case. The held click need not be early.

### Related report from hosts-17/l4

A new failure or uploaded path can disappear with messages the user was already dismissing, before they can read it.

Review hosts-17/l4 at 4de9fa8c362b60658202c60940bd042a11ce9ec7 (pre-existing in the handler changed by
b49d322d90ec4eb0f3448ddf73d09c7f51d778c1).

Source only. Synthesis confirms the same issue as hosts-9 l1. Both terminal/attached.rs:2863 and
direct_agent/view.rs:13097 use the same Strip renderer. #7101 arms the guard at terminal/attachments.rs:473 only after
retain already ran. terminal/disclosure.rs:398-399 checks only subsequent presses, so the original defect survives and
the change adds no separate cause. Revision confirms #6806 is in the overall review range and adds the stable ID and
message delivery evidence. crates/gui/farhelm-gui/src/terminal/attachments.rs:1692-1706,1728-1736 appends a newly
numbered landed path and notifies the view. crates/gui/farhelm-gui/src/components/button.rs:1242 uses the same ID across
redraws. crates/gui/farhelm-gui/src/terminal/attachments.rs:455-470 binds the last message number on every render to the
same button ID. When a full strip stays at its height cap (:540-560), an additional message can redraw the same button
under a held press. vendor/gpui/src/elements/div.rs:3130-3156,3272-3308 keeps mouse-down in element state but invokes
the current listener on release. crates/gui/farhelm-gui/src/components/mod.rs:564-568 forwards that event. The new
listener clears through the newer number. The sequence guard only protects subsequent presses.
terminal/attachments/tests.rs:2412-2445 dispatches both halves before redraw, missing this case. Check a full strip
receiving another path between down and release with a redraw. Bind the highest visible message number on mouse-down or
reject clicks whose target changed before release.

Suggested bucket: other, uncommon loss of diagnostic or displayed path, underlying file remains. Confidence: confirmed
by source for redraw with pointer still on the button.

Possible coverage: CONTRACT/helm-connection.md R-G9KB0, R-5NHH8 concerns early input before a screen update, not an
already-held click spanning a presented redraw. Earlier implementation #6806.

### Additional evidence from lifecycle-3/c3

Duplicate of Hosts-9 l1, outside #6721. Direct chat passes the live owner into strip_in_flow at view.rs:13097-13101.
terminal/attachments.rs:452-467 captures last.number per render, with no press-time check. git blame attributes the
cutoff and removal to 4de9fa8c3 (#6806), while b49d322d9 added subsequent click handling. Only message lines are removed
here. No highest consequence established for this surface.
