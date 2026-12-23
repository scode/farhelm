# Enter on a highlighted /clear clears a reconnected conversation not on screen yet

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

Just after a reconnect, before the new conversation reaches the screen, pressing Enter with Farhelm's /clear highlighted
clears the reconnected conversation and discards its waiting prompts, which can include prompts the user has never been
shown. A click on the same row in the same moment is refused.

## Details

Bucket: `highest`. The reviewer was unsure of the bucket and proposed a drop on `R-5NHH8`. The independent drop check
disagreed (`DR1`): it confirmed the route in source, and found that #5999's commit message and the 2026-12-23
`HISTORY.md` entry record the maintainer choosing the strict check for clicks over `R-5NHH8`, because clearing a
conversation cannot be undone. If the maintainer accepts it for keys, the bucket is `other`.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `slash-menu/f2` (findings log line 5); location:
`crates/gui/farhelm-gui/src/direct_agent/slash.rs:1592`. Source and contract analysis only.

Commit: 26b6509f861acf77bfc5e57bc4fc7fa28f8cbc31 (closed this for clicks and left the keyboard path as it was).

Details: Slash::press requires shown_over(connection) (slash.rs, fn press and fn shown_over). Enter goes through
hold_unseen_default to Slash::in_view (slash.rs:1592), which compares draft, highlighted row and rows in view of the
shown and drawn frames but never Frame::connection. An arrow pick returns from hold_unseen_default before in_view, and a
typed /clear with the menu closed has no shown-frame check. run_slash then sends NewConversation with the current
self.attachment.

Reachability, from source: (1) stream_changed (view.rs, about 3112) drops live but touches neither the editor nor the
menu; composer() draws the editor whenever the surface is neither inert nor closed, so editor, draft, menu and highlight
stay while the stream reconnects. (2) The session pane makes the surface inert only while the session's row is stale
(session_pane.rs:630, unavailable.rs:119). If the host went stale, the editor goes, the menu closes and this route is
shut. It is open when only the agent stream drops or restarts, including a decode or protocol fault restart. (3)
Applying the snapshot sets connection += 1 and, if caught up, went_live sets live = true in the same update; neither
closes the menu. On the next Enter closed() is None, handle and attachment are Some, is_live() is true, inert and
retired are false, and ready() reads the new snapshot's phase, Ready for an ordinary idle or running agent. (4) in_view
passes because the rows and highlight did not move. The existing tests
a_click_on_a_row_drawn_before_a_reattach_runs_nothing and a_click_on_a_row_drawn_before_a_fault_restart_runs_nothing are
built on the same state: menu open over the same draft and view live in the update that applied the snapshot.
a_reconnect_never_replays_a_startup_interrupt asserts the editor is focused after a drop and reattach, but only after
the test focuses it again (h.choose()), so continuous focus is inferred from (1), not from that test. While the stream
is still down Enter is refused as not connected, so the window is only from the snapshot going live to the next shown
frame.

What is lost: on a ready run the host discards every prompt waiting in its queue at once, other agents' and viewers'
included, even if a running turn or a pending question stops the new conversation from opening (R-QHC43, R-BWGME); no
discarded prompt is restored. When it opens, the transcript is replaced. Editor chips and uploaded files stay. The
/clear row itself warns about the discard, so what the user did not consent to is prompts queued, or a conversation
changed, while disconnected and not shown yet.

R-51AQN on keys: 'Enter or Tab on an automatic highlight (...) requires that row to be wholly visible in the list's
viewport, both in the frame last shown for the draft, which must also have drawn it highlighted, (...) and in the one
drawn for the key'. It promises nothing about the attachment for Enter. On clicks only: 'the frame last shown must have
been drawn over the transcript of the attachment the click would act on. Otherwise the press cancels the click'. So the
code meets R-51AQN's letter; the gap is against the general R-G9KB0 (an action uses the target of the frame shown) and
is an asymmetry in the rule.

Tests: both reconnect tests added by #5999 are click-only and cannot catch this.

Verify by source: follow submit with presented.connection = N and self.connection = N+1. Fix: refuse a key that would
run /clear while the latest shown frame is from an older connection, say so in R-51AQN, and add a keyboard twin of
a_click_over_a_reconnect_in_an_unshown_frame_runs_nothing. Conclusion is from source, not observed in execution.

Suggested bucket: highest, because it can discard queued prompts the user has not seen and the route is established in
shipped code; uncertain, because the window is about one frame and the general early-input rule may accept it (then
other). Confidence: confirmed for the route except uninterrupted editor focus, which is inferred; whether it is a defect
depends on R-5NHH8.

possible_cover: R-5NHH8 in CONTRACT/helm-connection.md. Also R-XRNS6: 'A key or click may act before a frame shows an
arriving background update, but destructive confirmations, launches that retire a session, and Restart with act only on
the action and consent already shown.' /clear has no confirmation, so it falls under the permissive half unless read as
destructive.

proposed_drop: possible, on R-5NHH8: 'An action taken in the sub-second window before the screen updates, or in a dialog
hidden behind another, may be carried out as delivered (accepted).' Its detail section reads 'Accepted: confirmed by the
maintainer on 2026-10-10.' Against dropping: per #5999's message the maintainer chose the strict check for the same
outcome by click because 'clearing a conversation can't be undone'.
