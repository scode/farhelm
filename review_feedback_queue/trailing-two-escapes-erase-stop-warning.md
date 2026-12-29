# Two Escapes can erase the stop warning for the still-running turn (same root as messages-6 l2 and lifecycle-4 l5)

Reviewed commit: 6a14eb78efda24869ad0080499f599da11513e97

## TLDR

A turn can keep running after Stop without showing the reminder that Restart or Stop can end it.

## Details

Review messages-9/l5 at 6a14eb78efda24869ad0080499f599da11513e97

#6771 allows a second Escape to skip an already requested send. In
crates/gui/farhelm-gui/src/direct_agent/view.rs:5060-5084,5107-5113,5144 each presented frame targets the right message,
but :5410-5416 replaces the sole prompt timestamp. With both sends in transit Escape names B then A. In
crates/farhelm-supervisor/src/direct_agent/acp.rs:3472-3485,3561-3565,5821-5838 a splitting agent starts B over A and
:3696-3706 cancels only B. Only A can inherit a timestamp at view.rs:3818-3831,4056-4059 and :4148 clears it when A
ends. B lacks the warning at :10436-10462 required by R-F20D9. Same mechanism with a pending Codex steer followed by a
Queue take-back (codex/input.rs:370-399,910-934,627-634). Keep first stop times per prompt and take the earliest
matching time per turn. Check both sequences with responses arriving after the second press and the turn still open ten
seconds later.

Suggested bucket: other, timing-dependent incorrect status. Confidence: confirmed from source only.

Possible coverage: messages-6 l2 and lifecycle-4 l5, consolidate as one issue with both paths.

### Related report from lifecycle-4/l5

If the user stops a steer and then takes back another message before the steer is acknowledged, a turn that ignores
cancellation can look like ordinary work indefinitely.

Review lifecycle-4/l5 at b2f2c196c82cd9383719f259a579525e9f4e45fa introduced the single stop clock.
88d4fd3346988017f7e2ef337539e8392c5fb834 added the steer-specific transfer that depends on it.

Synthesis confirms this survives #6771. Outbox::queued and echo now settle individual IDs (outbox.rs:389-407), but the
clock remains singular (view.rs:2642). R-HCKBW in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2749-2756
explicitly separates later steer acceptance from ordered intake. R-ATSYP in CONTRACT/direct-agents.md:855-861,876-877
(corrected ten-second citation) includes an accepted steer, and GUI direct_agent/CONTRACT.md:820-827 requires ignoring a
queue-only stop for the activity line. The reconnect test tests/action_notes.rs:560-597 checks one press and a later
ledger entry, not two live stops. In crates/gui/farhelm-gui/src/direct_agent/view.rs:4889-4915 Queue remains available.
Escape on a sending steer records its ID and time at 5060-5083,5406-5416. Queue another message and press Escape again
before either reply. This replaces the sole stopped_prompt with the Queue ID. In
crates/farhelm-supervisor/src/direct_agent/codex/input.rs:922-934 the first stop sets stop_on_accept. While the steer is
outstanding :370-399 queues the second message and :910-914 takes it back without clearing stop_on_accept. The queue
report drops the GUI timer via direct_agent/outbox.rs:389-395 and view.rs:4146-4153. Steer acceptance emits an echo and
interrupts the turn (input.rs:627-634), but view.rs:3818-3825 no longer matches it, so :4056-4059 never associates the
press with that turn. At :10436-10462 no clock remains for the ten-second warning required by R-ATSYP and R-F20D9. Track
times by prompt ID and preserve the earliest matching time per turn. Verify the event order above with a delayed steer
acknowledgement and a turn still running ten seconds later.

Suggested bucket: other, missing status and guidance in a narrow timing window. Confidence: confirmed by source only.
The second submission is explicitly allowed while the first awaits acknowledgement.

Possible coverage: Discovery 1 resolves the overlap. Consolidate with messages-9 l5 and messages-4 l3. Their ACP routes
and this Codex route share view.rs:5411 and the same fix. messages-9 also identifies messages-6 l2.

### Related report from messages-4/l3

If the user stops a launch prompt and then takes back a follow-up before the app shows the first turn starting,
Antigravity can keep working without the promised warning.

Review messages-4/l3 at c664df93f8ccc23f61b7992cc5199504a06aba34

Synthesis confirms the same cause as lifecycle-4 l5, with a different trigger. The single clock predates this patch
(b2f2c196c82cd9383719f259a579525e9f4e45fa). Before #6770 startup used cancel_on_start and a new submit disarmed the
deferred interrupt. #6770 introduces this immediate launch stop route. #6771 settles payloads individually
(outbox.rs:389-407) but leaves one clock (view.rs:2642) and makes the reverse-order case below reachable. This commit
starts tracking launch interrupts immediately by ID and allows a new submission before TurnStarted. Source only. In
crates/gui/farhelm-gui/src/direct_agent/tests.rs:4048,4188 the launch echo can be shown and stopped before the turn
start arrives, and another prompt can be sent then. Add Escape on that follow-up before the start.
view.rs:5060-5084,5401-5412 replaces the launch press time with the follow-up ID. In order the supervisor stops the
launch, queues the follow-up because cancel_sent blocks dispatch, then takes it back
(crates/farhelm-supervisor/src/direct_agent/acp.rs:3690-3706,3737-3745,3539-3564). At
view.rs:3818-3832,4056-4059,4146-4153 the launch start cannot match, and listing the second prompt retires its clock.
Nothing at :10436-10485 can show Stopping or the overdue warning if the original turn runs on
(CONTRACT/direct-agents.md:876). The same loss occurs with send A, Escape, send B, Escape before either echo. Follow-up
6a14eb78efda24869ad0080499f599da11513e97 also permits send A, send B, Escape B, Escape A where B supersedes A
(acp.rs:3484). Check these overlaps alongside tests/stopping.rs:674. Keep first press times by prompt ID until each
settles and transfer the matching time at turn start.

Suggested bucket: other, missing status for an unusual overlap. Confidence: confirmed by source.

Possible coverage: lifecycle-4 l5, same defect on Codex steering. Combine both routes in one issue.

### Related report from messages-6/l2

Stopping two rapid sends can leave the agent working with no indication it was asked to stop or advice when it fails to
stop.

Review messages-6/l2 at 6a14eb78efda24869ad0080499f599da11513e97 Attribution confirmed by git history of sending_newest.
#6770 still selected the last send, #6771 enabled passing over requested sends.

Static source trace. Antigravity accepts A then B and B supersedes A
(crates/farhelm-supervisor/src/direct_agent/acp.rs:3472-3485,3561-3575,5821-5838). With responses still in transit,
Escape targets B, then after redraw A (crates/gui/farhelm-gui/src/direct_agent/view.rs:5060-5084,5107-5113,5144). The
supervisor cancels only B (acp.rs:3696-3706). A replaces B's single clock (view.rs:5410-5412). Only A's echo/start can
match view.rs:3818-3831,4056-4059, and its finish clears the clock at 4148. B gets neither Stopping nor the ten-second
warning at 10436-10485 required by R-F20D9. Track first presses by ID until matching starts or settlement. tests.rs:2778
and 2996 cover waiting prompts or just one send.

Suggested bucket: other, uncommon misleading indicator. Confidence: confirmed by source. Synthesis: the reverse order
here became possible with #6771. The same single timer already lost the first of two stops with a launch echo before
TurnStarted under #6770. No retry or settings write occurs here.

Possible coverage: messages-4 l3 and lifecycle-4 l5 are the same defect including launch and steer routes. Combine
these. Agent-4 f1 concerns a separate xtask invocation mutating settings, not this GUI state.
