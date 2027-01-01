# A pending microphone choice can erase a later microphone failure before dismissal

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the mic fails before recording any audio while an earlier input choice is saving, the failure can disappear
immediately, taking away its instructions and picker.

## Details

Review report dictation-1/l9 on b91b32f63b213dca56d4b8fb7ad05183be06f259

Under crates/gui/farhelm-gui/src, voice/overlay.rs:351-362,519-528 offers the picker during Opening. Selecting closes it
and starts the asynchronous save at 1091-1096,1135-1143. The original mic can fail before the reply. With no samples
voice/controller.rs:1313-1318,1357-1364 now installs a persistent error. The older success calls switch, which
unconditionally takes whatever message exists at 868-870 with no capture left, even though the user made no choice after
that error. The old clearing code predates the new persistence contract. Compare session_pane/tests.rs:3622-3642, which
covers this order only with earlier samples and thus a kept recording. Verify the zero-sample branch and preserve any
error newer than the choice by carrying the shown error identity through save completion, including Settings.

Suggested bucket: other, occasional missing recovery guidance. Confidence: confirmed from source.

Possible cover: R-GP73S permits the picker to close before the reply and R-MX3GK delays applying the choice. Neither
says to clear a later failure under R-EF4P7.

Proposed drop: none
