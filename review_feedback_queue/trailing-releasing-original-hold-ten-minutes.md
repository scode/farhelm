# Releasing the original hold after ten minutes can still send while the Mac closes the microphone

Reviewed commit: ea7a5a8b70dd8f163d843dd73ece56d7b7120936

## TLDR

A recording that has already filled its ten minutes can still go to the agent when the user lets go, instead of waiting
for a new Send.

## Details

Review voice-2/l4 at ea7a5a8b70dd8f163d843dd73ece56d7b7120936

Static source. crates/farhelm-desktop/src/voice.rs:848-850,890,766-767 breaks on full then closes synchronously before
:333-338,162-165 reports capped. During that interval or queued delivery,
crates/gui/farhelm-gui/src/actions.rs:1103-1108 and voice/controller.rs:608-628,921-953 still convert the original
release to Intent::Send. At :1313-1335 that bypasses keep and attaches. R-6VHWT specifically rules out a later release.
R-MC1DX permits an earlier Send filling its last buffer and a deliberate Send during closure. Preserve that distinction
by ordering cap and hold-release on shared recorder state and separating explicit Send from release.
session_pane/tests.rs:6952-6995 settles the report before releasing, missing this ordering. Synthesis dispatch check: on
the default Option hold the native duplicate filter sees the release as changed flags
(vendor/gpui_platform_macos/src/window.rs:3301-3324,3334-3345). GPUI can draw before dispatch but has no full flag until
Finished (vendor/gpui/src/window.rs:7254-7257). During synchronous close the same listening status still satisfies
controller.rs:287-291 and actions.rs:881-883, and the logical tap bypasses the interceptor at :701-705.
session_pane/tests.rs:3418-3437 exercises this release path. The cap test at :6974-6986 instead calls controller methods
directly. Once Finished has run, the ordinary hold's release is harmless. Retirement clears the press and the capture
(session.rs:267-275,582).

Suggested bucket: high. Unasked submission of a long prompt to the selected agent. No loss of user work established.
Confidence: confirmed from source, timing frequency unknown.

Possible coverage: R-MC1DX known gap about automatic close duration does not authorize release after the limit.
