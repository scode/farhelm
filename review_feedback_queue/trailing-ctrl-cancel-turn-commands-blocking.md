# Ctrl+C can cancel a turn and its commands while a blocking question still shows

Reviewed commit: 2a9778d32b78bebcb9df27b5bd4a0fb1240381ae

## TLDR

With a blocking question put away, Ctrl+C in the empty editor should leave work alone. If the agent withdraws that
question before the screen updates, the press can stop its turn and end running commands.

## Details

Review lifecycle-3/l8 at 2a9778d32b78bebcb9df27b5bd4a0fb1240381ae (incomplete displayed-frame fix, retained live guard.
Original view.rs:1572-1580,4498-4503,10202-10208 omitted form state).

R-DBDAA at crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:220-224,246-248 and R-ATSYP require frame-based keys and
no stop with a blocking form. Trace a single minimized blocking question with no queued messages.
crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:786-788 marks it blocking. acp.rs:5716-5717,4743-4755
handles agent withdrawal without ending the turn. GUI direct_agent/transcript.rs:1599-1608 removes it immediately.
view.rs:11106-11107,5253-5256 checks only live questions via view/question_dock.rs:339-346. The displayed snapshot at
view.rs:1839-1855,5140-5158,12630-12634 represents dock visibility but not blocking. With the form put away even a
redraw reuses the shown mark at prompt.rs:1515-1540. Before presentation, stop_shown at view.rs:5306-5330 names the
still-open turn, accepted by acp.rs:3722-3749. Capture blocking in Stoppable and suppress Ctrl+C if either displayed or
current state blocks it. tests/questions.rs:823-858 exercises only a continuing wait.

Suggested bucket: highest. Revised after checking CONTRACT/harness-antigravity.md:235-241 R-7SXR6. When the question is
withdrawn leaving only running commands, cancellation ends those processes. Confidence: confirmed by source and contract
for that supported sequence. Frequency and actual agent timing unobserved. No claim that any specific command was lost.

Possible coverage: R-7SXR6 describes the effect of intentional cancellation, not converting a blocked press into one.

### Related report from lifecycle-4/l8

Pressing Ctrl+C with a blocking question minimized can unexpectedly interrupt the agent if it withdrew the question just
before the key arrived.

Review lifecycle-4/l8 at 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202 added the live question guard. Pre-existing for
minimized forms in the parent of reviewed b2f2c196c82cd9383719f259a579525e9f4e45fa, which rewrites the snapshot but
records only open form visibility. 4202cc9c28b46500c00eb1f7758f80980186f53e limits the guard to blocking forms.

Under crates/gui/farhelm-gui/src/direct_agent, tests/questions.rs:823-862 establishes focus in the empty editor with the
form minimized. On a turn with no queued prompts, crates/farhelm-supervisor/src/direct_agent/acp.rs:4734-4755 can
withdraw the question without ending that turn. GUI view/question_dock.rs:421-457 drops the dock. Both frames have
form=false and the same turn in view.rs:1840-1856,5140-5158,12630-12633. ../prompt.rs:1534-1545 reuses the presented
action even if GPUI redraws before dispatch. view.rs:5253-5257 checks blocking only against live state, so Ctrl+C now
goes to stop_shown at :5306-5338. R-DBDAA in direct_agent/INTERNALS.md:220-225,246-249 requires the presented frame and
no stop under a blocking form. Include blocking status in the snapshot and veto when either frame blocks. Check a raw
Ctrl+C between withdrawal and presentation, then after presentation.

Suggested bucket: highest, unintended cancellation can terminate running work (acp.rs:3737-3746 and
CONTRACT/harness-antigravity.md:68-70). The Antigravity rule explicitly includes Ctrl+C at
CONTRACT/harness-antigravity.md:237-240. ACP forms are blocking (acp/elicitation.rs:788) and
acp/tests/questions.rs:1513-1525 shows withdrawal mid-turn. GUI components/text_input.rs:2493-2509 takes a fresh Ctrl+C
without selection and view.rs:11106-11108 calls interrupt. Confidence: confirmed by source only for that ordering.
Timing was not observed and the extent of interrupted work depends on the agent.

Possible coverage: Discovery 2 confirms exact overlap with lifecycle-3/l8. Consolidate as one issue. Their reviewed
2a9778d32b78bebcb9df27b5bd4a0fb1240381ae and this group's b2f2c196 both retained the older live guard.
