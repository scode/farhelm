# A Hide press begun on “saved” can dismiss the first failed-save warning unseen

Reviewed commit: 69d973e4c4fef6c0102acbc9839807f9ece39635

## TLDR

Someone hiding a saved-recording notice can unknowingly silence the warning that quitting loses their speech.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review voice/l1 at `crates/gui/farhelm-gui/src/voice/recordings.rs:664`.

Synthesis adds the real banner caller and distinguishes early input from an overlapping failure. Under
crates/gui/farhelm-gui/src, main_view.rs:955-957 returns voice/notice.rs:185-194,217-224 directly. The id is stable and
Hide carries only recording ID. A press can begin on an already displayed saved notice. If the writer reports failure
before release, voice/recordings.rs:1042-1044,924-925,961-965 clears dismissed once. voice/notice.rs:322,335-352
refreshes via notices.rs:1032-1052 in place. A release still dispatched to the old frame sets dismissed at
voice/recordings.rs:664-665 regardless of saved state. voice/notice.rs:426-428 then omits the updated notice for an
existing offscreen session. Later failures cannot restore it. Compare session_pane/tests.rs:4738-4771, which fully
dismisses before causing failure and settles before hiding again. Check activation against the displayed saved state and
use distinct button identities across that transition.

Reviewer priority — high. Losing the sole offscreen warning materially affects recovery. Actual loss depends on quitting
on the strength of stale information, not a destructive confirmation. Confidence: confirmed by source only.

Possible overlap — CONTRACT/voice-dictation.md:323-331 requires the warning to return.
CONTRACT/helm-connection.md:331-338,358-386 allows some early input but does not address dismissal begun on an
established frame before an independent failure. CONTRACT/keyboard-focus.md:982-988 concerns competing input methods,
not a writer report.
