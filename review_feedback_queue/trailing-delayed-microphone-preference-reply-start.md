# A delayed microphone preference reply can start recording again after Cancel

Reviewed commit: e03dbe8571260e28887528caa27e4c544ac8dd8d

## TLDR

Choose a microphone on an interrupted recording, then Continue and cancel before that choice finishes saving. Farhelm
can turn the microphone back on hands-free after cancellation.

## Details

Review voice-2/l6 at e03dbe8571260e28887528caa27e4c544ac8dd8d

Static trace under crates/gui/farhelm-gui/src/. voice/overlay.rs:669-688,888-893,932-940 closes the picker and holds the
ID until the reply. Continue stays enabled (overlay.rs:619-626, voice/controller.rs:873-875,
terminal/attached.rs:1992-2005). Continue uses the saved mic and can be cancelled even while opening.
controller.rs:645-655 and voice/recordings.rs:594-605 now restore the same ID and microphone failure reason. A late
successful save passes controller.rs:742-748,761-815 and opens a new capture even in an inactive window. Before this
change cancellation removed that ID. R-2P4J5 requires cancellation to stop capture, R-22S1P rules out revival. R-GP73S
allows the picker to close. Preserve the setting change but invalidate pending continuation authority on a newer start
or cancellation, e.g. bind it to the particular stop generation. session_pane/tests.rs:3384-3410 confirms before
cancelling and :7564-7590 changes IDs, neither covers this ordering. Connection and presentation check: ordinary menu
close explicitly allows this overlap (R-GP73S). The cancellation may follow a fully presented Continue and the resulting
bar may itself already be presented when the reply arrives. The reply does not dispatch through a button or check
presentation. operations.rs:1358-1366 directly invokes the callback on settlement. A UI connection reset prevents it via
session.rs:267-275,574-586 and operations.rs:1965-1971. An unrelated session still open at reply fails
controller.rs:775. Neither is required for the same-session route.

Suggested bucket: high. Unexpected hands-free capture after deliberate cancellation. No transmission or loss
established. Confidence: confirmed by source, requires a slow successful reply and available saved microphone.

Possible coverage: R-GP73S allows overlap, not restart after cancellation.

### Related report from voice-1/l4

Choose a replacement microphone for a failed recording, then Continue and Cancel while the save waits. The earlier reply
can start recording again after Cancel.

Review voice-1/l4 at e03dbe8571260e28887528caa27e4c544ac8dd8d (corrected attribution after checking history, same-ID
restoration makes the stale guard from 9f83f75772f902baad87aae0b503fe9065e4d19a pass)

Static route in crates/gui/farhelm-gui/src/voice/overlay.rs:619-626,670-692,888-893,932-940. The menu closes, the
preference save waits, and Continue remains enabled because a pending preference is not a draining recording.
controller.rs:753-814 continues the same ID immediately. Cancel at :645-659 restores that ID and its original microphone
error via recordings.rs:588-599. A successful reply now passes controller.rs:742-747,775 and reopens hands-free. R-3J7J9
calls Cancel a new stop. R-GP73S permits the picker to close before the reply but does not make the previous choice
apply to a later stop. Bind continuation permission to the stop as well as the ID, or disable Continue while this
request waits. Check the existing delayed-save test with Continue and Cancel before acknowledgement. Synthesis confirms
session_pane/tests.rs:3384-3411 waits for acknowledgement before cancellation, while :7564-7590 removes the original ID.
Neither protects a new stop of the same ID. recordings.rs:588-605 restores the reason and makes it news again but the
callback sees no stop generation. The fix can retain the specified menu dismissal and preference serialization.

Suggested bucket: high, reopening the microphone after explicit cancellation is serious. No automatic delivery
established. Confidence: confirmed from source, no runtime observation.

Possible coverage: R-PPJJJ, R-3J7J9, R-GP73S.
