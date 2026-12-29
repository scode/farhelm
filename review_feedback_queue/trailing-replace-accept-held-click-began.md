# Replace with can accept a held click that began before the conversation-loss warning appeared

Reviewed commit: cc0c7be1e456b9564ca90913edab434e8af98834

## TLDR

If Restart becomes available while the mouse is down, releasing Replace can delete the session and its new resume link
without a fresh press.

## Details

Review chat-5/l1 at cc0c7be1e456b9564ca90913edab434e8af98834

Static analysis. In crates/gui/farhelm-gui/src/launcher/view.rs:2016–2024,3627–3639 the new warning changes
source_action but neither wake_action nor launch_action. At 4382–4398 only those latter two require shown_before_press.
The release handler accepts the newly presented source via shown(), which prompt.rs:1491–1502 distinguishes explicitly
from presentation before mouse down. The late offer scenario in launcher/replace_with_tests.rs:489–530 exercises Enter
only. With a held click remaining on Launch across a presented change both guards are NothingAlive
(session_list/replace.rs:156–161), so nothing stops deletion. Include the warning bit and guard in the offer checked at
press, keeping availability independent for typed models. Check against R-2PHC8 and R-DT3YT. Synthesis strengthens the
press premise. vendor/gpui/src/elements/div.rs:2349–2362,3130–3155,3279–3308 retains the down across paints by element
ID and calls the current listeners on a hovered release. launcher/view.rs:4369 keeps launcher-launch. Even waiting
beyond a second after presentation before releasing over that button works by source. Unlike inline questions
(prompt.rs:939–945,1735–1745), shown_consent at launcher/view.rs:2120–2124 checks revision, wake and availability only.
Distinguish a later change after release during a wait (submit:2380 checks draft only, still_applies:2455 is specific to
inspection). The fix for a wait alone would leave the held press exposed. Checked the accepted gap specifically.
CONTRACT/destructive-consent.md:113–125 and CONTRACT/sessions-lifecycle.md:676–681 permit a newer failed run under
unchanged words. The late Resume offer adds visible words. prompt.rs:1528–1547 reuses the old marks for unchanged launch
and wake data, while the new source need only have a mark at release.

Suggested bucket: highest, destructive confirmation can lose the session and its resume link beyond the warning at
press. External conversation deletion is not established. Confidence: likely, depends on release remaining over the
button after redraw, as supported by replace_with_tests.rs:75–88. No runtime observation.

Possible coverage: composer-6 delayed loss consent may share warning data but concerns a different interval. R-G9KB0 and
R-2PHC8 govern the primary launch.
