# Dictation is discarded without a word when the agent exits or the open session goes away

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user is recording a prompt and the agent exits, or an agent or another client deletes that session. The recording
pill disappears and the audio is discarded with no message. After a deletion the window may also open a different
session by itself. A disconnect or a host suspension does post a notice.

## Details

Bucket: `highest`. Minutes of dictated speech cannot be recreated in a moment, so losing them is losing user-owned work,
as for the same loss filed elsewhere in this review. Uncertain: R-2P4J5's summary says losing the target discards the
recording, so triage may see the missing message as the only defect, which would be `high`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-4/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-2P4J5 (`CONTRACT/voice-dictation.md`), summary: 'Losing the target, UI reset,
displacement and quit discard it'. Its detail section does not list losing the target (it lists switching sessions or
tabs, closing the target tab, UI-session reset, displacement and Quit), gives no reason for that loss and says nothing
about telling the user. The two texts should be brought into line. R-0GZCQ requires failed operations to surface an
error, and its exceptions do not include this.

Location: `crates/gui/farhelm-gui/src/voice/controller.rs:521`.

A terminal that sees the program's exit calls `leave_voice_target`
(`crates/gui/farhelm-gui/src/terminal/attached.rs:1144-1151`), and a direct agent whose conversation closes calls
`cancel_voice` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:3033-3034`). Both reach discard(`lost_target` = true)
(`controller.rs:521-560`), which posts a notice only if the host is suspended, the row is stale, or
`Surface::watch_recovery` returns Some (`controller.rs:131-145`). That needs a surface that is NOT live; on an exit the
attachment is still up, so nothing is posted.

Deletion route (established from the listing change onward): farhelm agent delete (R-3SVK0,
`CONTRACT/sessions-delete.md`; R-YJHT6 needs --stop-if-running for a running one) or another client removes the session.
Once the listing proves it gone, the session list selects another session or clears the selection
(`crates/gui/farhelm-gui/src/session_list.rs`, settle; `selection.rs:162-182`). `SessionPane::sync` then sees a
different key and calls `controller::cancel` (`session_pane.rs:545`). That is discard(false), and `Destination::stale`
is false for a row that no longer exists (`is_some_and` in `controller.rs`), so nothing is posted. Whether the program's
exit reaches the terminal first was not traced; if it does, the exit route applies and is silent too.

Card route (code path established, order of events not): `SessionPane::sync` drops the terminals when the open session
gets its recovery card, for an interrupted session or a missing terminal on a host that is still reachable
(`session_pane/card.rs`, reason()), or when it becomes retired. It calls `controller::cancel` just before
(`session_pane.rs:580`). cancel is discard(false), which posts nothing unless the host is suspended or the row stale,
and this card requires the row not to be stale. If the stream's drop arrives first and its deferred check runs while the
terminal is still shown, the disconnect notice is posted; if the row arrives first, nothing is. Which order is usual was
not established.

The silence also covers a capture already in Send whose last buffer has not arrived.

Verified by reading the source; not run. No test found by name covers an exit, an outside deletion or a card during a
recording.

Fix: treat all three as a lost target with a reason, and post a VoiceInputFailed notice. Keep deliberate tab and session
switches, and the user's own Delete in this window, silent; the cancel at `session_pane.rs:545` cannot tell those from
an automatic selection change today. Tests for a terminal exit, a direct-agent close, a session removed by a push, and
the card.

A recording can also be lost after its hand-off to the upload queue. That is different code, so a fix there does not
cover this one, which is lost before it, in the controller.

Confidence: confirmed by source for the exit route and for the deletion route from the listing change onward; likely for
the card route, whose event order is unverified.

A disconnect or a host suspension does post a notice, which the same path could reuse.

Possible cover: R-2P4J5 (`CONTRACT/voice-dictation.md`), summary: 'Losing the target, UI reset, displacement and quit
discard it'. Its detail section does not list losing the target (it lists switching sessions or tabs, closing the target
tab, UI-session reset, displacement and Quit), gives no reason for that loss and says nothing about telling the user.
The two texts should be brought into line. R-0GZCQ requires failed operations to surface an error, and its exceptions do
not include this.
