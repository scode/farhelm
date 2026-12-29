# Cancelling Quit after the tunnel warning expires restores Discard and a fresh Enter permanently deletes kept audio

Reviewed commit: bb561490364455e250e9e4638272cbcdebe9d0de

## TLDR

When an approval expires behind the Quit question, cancelling Quit can leave the next Enter on Discard for a kept
recording.

## Details

Review agent-6/l1 at bb561490364455e250e9e4638272cbcdebe9d0de (range-end interaction with the return policy introduced
in b721e68bcc91dd667bd4f5771624acc1a4d66727, narrowed to this later policy branch).

Confirmed deletion path by static inspection. All paths relative to crates/gui/farhelm-gui/src. With an unfinished
direct-agent message and a kept recording, keyboard focus can be on voice-discard (session_pane/tests.rs:8832-8844).
Click Tunnel and open from a card. The click leaves focus in place, so layers.rs:1521-23 captures Discard off-card.
approvals/tunnel.rs:126-144,170-175 and terminal/tunnels.rs:1030-1063 open a raised card warning tied to the request.
Quit with a draft (desktop/quit.rs:91-114,220-270) opens a surviving question over it (layers.rs:1582-1592). Expiry
transfers opener and from_card but no warning provenance at layers.rs:1765-1786. Cancel Quit with no inline prompt
underneath. The surviving layer has above_region false (1563), so both 1955 and 1960 miss, taking prompt.rs:366 Opener.
focus.rs:2760-2800 then restores Discard unchecked. A fresh Enter calls voice/overlay.rs:657-667 and
voice/recordings.rs:648-660 removes audio from memory and disk. R-9B0KF requires the retired parent’s return, R-DK175
and R-EN4P4 require skipping Discard. Preserve the inherited warning return independently of z-order. Extend the
ordinary warning cancellation check at session_pane/tests.rs:7745-7778 with Quit and parent expiry. Synthesis against
#7181 and agent-7 l2/l3: the warning is already presented. Expiry behind Quit transfers its opener but loses the
warning-specific check. Discard is continuously destructive, so even waiting for the uncovered frame does not help.
Rechecking a changed mark alone would not fix this.

Suggested bucket: highest, permanent recording loss. Confidence: confirmed from source only.

Possible coverage: none

### Related report from settings-5/l6

A kept voice recording can be lost to a second Enter after cancelling Quit when a tunnel warning expired beneath it.

Review settings-5/l6 at 071c404dffc1761feb61c8402aeb8f42e9a8e8e7 introduced the exit reparenting. Interaction with later
bb561490364455e250e9e4638272cbcdebe9d0de, which uses above_region to identify the warning.

Static evidence under crates/gui/farhelm-gui/src/. With another session's unfinished message, focus Discard on kept
audio. A mouse press on Tunnel and open leaves that control as opener under R-EN4P4. approvals/tunnel.rs:126–145,168–175
ties the warning to the request. desktop/quit.rs:228–270 opens the independent exit question. On request expiry
layers.rs:1767–1787 copies the opener and from_card, not the raised warning return policy. With only the page and no
inline question, layers.rs:2940–55 returns false. Cancelling Quit skips both safety branches at 1954–63 because the
surviving question isn't raised itself. focus.rs:2774–2800 therefore restores Discard, bypassing the redirect required
by R-9B0KF and R-EN4P4. session_pane/tests.rs:7745–77 shows the direct warning return protects saved audio and Enter on
Discard removes it. terminal/tunnels.rs:1060–63 marks only the original warning raised. voice/overlay.rs:657–667 wires
Discard to voice/recordings.rs:648–661, which removes the recording and queues disk deletion. On Mac, Tab with keyboard
navigation enabled or Option-Tab can reach this enabled button (focus.rs:2223–29, components/button.rs:1562–78).
desktop/quit.rs:156–60 starts on Cancel. A fresh second Enter runs the focused button (components/button.rs:1592–95,
components/mod.rs:578–600), unlike a held repeat. This confirms the loss route. Carry the warning's return policy
independently of drawing order. Extend that test with Quit and expiry, checking the saved bytes after Enter.
layers_tests.rs:5779–5808 (range-end line correction) checks survival and focus when Delete is nearer, but only covers a
question underneath, where the first branch still works.

Suggested bucket: highest, loss of kept audio via unintended focus. Confidence: confirmed by source for return and
Enter, no execution.

Possible coverage: Same defect as agent-6 l1. Merge the two reports under bb561490364455e250e9e4638272cbcdebe9d0de for
the missed extension of safe return, retaining #7147 as the source of the surviving layer and copied opener. Independent
traces agree.

### Additional evidence from messages-1/c4

Refuted as a duplicate of l2. desktop/quit.rs:149-164,238-270 sets initial Cancel focus and ordinary return.
focus.rs:2740-2783 can restore the opener, with the destructive fallback specific to card warnings.
voice/overlay.rs:630-666 binds Discard to a recording ID and ignores follow-on clicks, but a fresh activation can
permanently discard that recording. This is a separate route from a file status press, whose only effect is to retire
feedback. No recommendation to drop agent-6 l1 or lower its priority. R-NS0X3 does not cover voice.
