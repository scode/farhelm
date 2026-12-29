# The window banner announces the previous failure when starting another dictation despite the bar’s suppression rule

Reviewed commit: 844c96d48f68b3fbd3010e43f2bd1cb069cf0996

## TLDR

Starting to dictate again can announce an older microphone failure alongside the new readiness message.

## Details

Review voice-1/l3 at 844c96d48f68b3fbd3010e43f2bd1cb069cf0996

In crates/gui/farhelm-gui/src/voice/recordings.rs:299-304,703 the old reason loses its announcement flag only for the
bar. As soon as the pill replaces it, voice/notice.rs:366-408 creates a window notice that includes that reason
(:118-135). main_view.rs:827-830,887-888 marks all its words live. Check the live nodes while the second recording is
open in voice_new_dictation_leaves_a_kept_recording_alone, not just the restored bar. CONTRACT/voice-dictation.md
R-EF4P7 says the reason is not announced again until another stop or restart. CONTRACT/keyboard-focus.md R-AMCX3
requires banner announcements. Reconcile scope explicitly or announce the new notice while leaving the old reason
readable separately. Synthesis confirms voice/notice.rs:175-191 gives the live sentence directly to Banner.
session_pane/tests.rs:7938-7947 requires a notice while the second recording runs, then tests suppression only after
Cancel. Keep the banner and distinguish its new information from the old reason. This is a conflict in announcement
scope even if a particular screen reader coalesces the two live updates.

Suggested bucket: other, confusing spoken status. Confidence: confirmed in source for live region contents, scope of the
exception for banners needs clarification. No speech observed.

Possible coverage: R-AMCX3 requires banner announcements, R-EF4P7 may have been intended to apply solely to the bar.

Possible overlap with CONTRACT/voice-dictation.md — R-EF4P7: When to speak. The bar suppresses the previous failure. The
scope of that suppression for the separate window announcement is unclear.
