# Reconnect now can invite a retry when disabled and claim a retry is underway during a wait

Reviewed commit: 98b09e054d643b7c4c088bd789b15bf72454dfe6

## TLDR

Keeping the pointer or keyboard focus on Reconnect now across a state change can leave the user reading the opposite
advice from what the button actually does.

## Details

Review hosts-14/l3 at 98b09e054d643b7c4c088bd789b15bf72454dfe6

Static inspection. crates/gui/farhelm-gui/src/terminal/chrome.rs:401-420 changes the help on a stable control when the
delay expires. components/button.rs:1222-1233 keeps focus and suppresses presses. layers/tooltip.rs:627-629 keeps a
waiting or visible tooltip unchanged. A hover begun during the 250 ms grace period can first display “Try reconnecting
right away” after the control has already gone busy. The reverse transition also leaves stale help. The test at
terminal/chrome.rs:619-633 explicitly moves away first. Check a continuous hover through the deadline and into the next
wait. Give this control state-independent accurate guidance or refresh its active help on transitions with a
corresponding rule change. Synthesis evidence: crates/gui/farhelm-gui/src/layers/tooltip.rs:82 sets a 300 ms delay,
:891-924 captures the initial help by value, :645-665 updates only the hovered copy, and :758,785-800 retain the
existing owner. terminal/chrome.rs:653-658 checks focus and accessibility at the busy transition but :690-693
deliberately leaves the control before testing help. R-AXZPT includes keyboard focus.

Suggested bucket: other, misleading help, no effect on retry execution. Confidence: confirmed from source.

Possible coverage: crates/gui/farhelm-gui/src/layers/CONTRACT.md R-KYSGE prescribes retaining a tooltip, without
explaining acceptance of contradictory guidance. CONTRACT/session-view.md R-48MNQ promises an explanation.
