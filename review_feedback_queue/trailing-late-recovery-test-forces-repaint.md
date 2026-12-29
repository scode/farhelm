# The late recovery test forces a repaint before checking that the recording appeared by itself

Reviewed commit: a3217e3828f14932821b46f9893a0089f8592caa

## TLDR

The tests can miss a regression where recovered speech or a save warning stays invisible until something else redraws
the window.

## Details

Review voice-2/f1 at a3217e3828f14932821b46f9893a0089f8592caa (extends the test and adds it to R-37E83 enforcement,
helper predates this change)

Static analysis under crates/gui/farhelm-gui/src/. session_pane/tests.rs:8131-8155 claims automatic appearance but
assert_kept at :3793-3801 calls test_support.rs:936-940 label, then :829-832 frame, then :338-340 redraw explicitly
refreshes the window. Removing voice/recordings.rs:920 notification would still allow the test to read the correct
status on that forced refresh. Similarly the failed-append test at session_pane/tests.rs:7995-8030 first inspects the
warning through test_support.rs:1135-1146 which refreshes. The tests do check the words and live properties. To check
spontaneous appearance enable the driver before the transition, settle, and inspect the already drawn nodes before
calling any helper that refreshes. Isolate other sources of redraw.

Suggested bucket: other. Test gap only. No production failure claimed. Confidence: confirmed from source.

Possible coverage: none
