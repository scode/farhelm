# A selected /clear can run before the ready cue is shown

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

A selected clear can run before the Ready cue appears. Whether the displayed warning already authorizes this is
disputed.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

The independent check (DR14) agreed on other for readiness alone. The user saw the discard warning for this exact
action. A change of target or command would be a different case.

Reviewer `ready/r7`, log line 39, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1409-1419,1795-1821,1901-1925`

TLDR A /clear pressed as startup finishes can run before the ready cue appears. At the pinned tip that command discards
waiting prompts.

Details: crates/gui/farhelm-gui/src/direct_agent/view.rs:1008-1023,1409-1419,1901-1925 processes phase before
presentation and admits the built-in using current readiness.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 view.rs:1465-1499,2012-2049 does the same and drains remaining prompts
before sending. Ready can already have flushed one (:1416-1438). Timing alone does not establish unintended loss: for an
unchanged built-in the user did choose /clear, the menu warns of discard, CONTRACT/direct-agents.md:230-239 R-QHC43
requires it even if opening is refused, and INTERNALS.md R-51AQN:318-325 requires actual readiness. No confirmation
changes, so prompt/CONTRACT.md R-CYFE7:38-39 is not implicated. R-DT3YT:154-158 and R-2TZ5M:175-180 generally require
shown preconditions.

possible_cover strong: CONTRACT/helm-connection.md:83-90,314-325 R-5NHH8 “An action taken in the sub-second window
before the screen updates ... may be carried out as delivered”, detail “Accepted: confirmed by the maintainer on
2026-10-10.” R-XRNS6 permits acting before a background update is shown, reserving destructive confirmations and
retiring launches. Neither is this direct command. The detail gives no rationale specific to this switch, so
proposed_drop false per brief. Confirmed source timing only, no runtime observation, independent violation uncertain.

Bucket other for readiness alone, revising highest because no changed destructive command or result beyond the shown
warning follows from readiness alone. A changed row/ID rather than just changed readiness belongs with slash l4, queue
q10 and clear l14 and could be highest when a different command takes work. Guard stale admission if required, check the
unchanged /clear separately from changed picks between update and presentation. The explicit withdrawn-pick guard at tip
:1476-1492 does not freeze readiness.
