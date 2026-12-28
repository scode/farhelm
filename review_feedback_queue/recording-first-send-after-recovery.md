# First Send of a kept recording can falsely report disconnection after a direct agent recovers behind a shell

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

With a shell still selected after an integrated agent returns, sending a recording from a deleted session can switch
tabs and tell the user to reconnect even though the agent is live. The recording stays available for a second try.

## Details

### Source from `recovery/l16`

Change under review: 9ae7b6bd3e649070c589c71fe3ae22c6359b3c8b (new recovery route into existing first-draw dependency)

Location: `crates/gui/farhelm-gui/src/voice/controller.rs:796`

Under crates/gui/farhelm-gui/src, let a session with a listed shell move from recovery to an active direct agent with
that shell still chosen. terminal/set.rs:1743–1754,1972–2008 replaces only main. direct_agent/view.rs:2524,2554 opens
the stream with no composer. Only rendering it constructs one (:9087–9121,9893), and terminal/set.rs:3362–3368 renders
the shell. voice/notice.rs:379–383,208–231 and voice/controller.rs:125–139 offer Send to this session. Even after replay
is live, :787–820 chooses main then delivers synchronously before first draw. :225–228,245–254 and
direct_agent/view.rs:5779–5787 reject a missing composer as Disconnected, with voice/overlay.rs:126–132 advising
reconnect. Check the first click versus a second after draw. Initialize the editor before admission or deliver after
draw while rechecking the same recipient, recording and selected surface. Route verified: supervisor
service/status.rs:625–634,677–680 maps a missing direct host to recovery, service/core/host_tabs.rs:25,448–450 supports
tabs alongside direct agents across Restart. A Restart from elsewhere while a shell stays selected creates the direct
surface. direct_agent/view.rs:3172–3199 pumps without drawing and :2738–2740 permits live status.
CONTRACT/voice-dictation.md:248–252 describes this notice. Compare session_pane/tests.rs:3957–3967, which expects the
first press from a shell to upload but uses a previously shown terminal destination. The refusal guard in l15 prevents
hidden delivery as designed, yet the newly selected destination has still not drawn.

Suggested bucket: other, rare spurious refusal, recording retained. Confidence: confirmed by source for a live open run
behind the shell. No runtime observation.

Possible cover: none

Proposed drop: none
