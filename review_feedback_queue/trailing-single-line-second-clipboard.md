# A one-line paste can insert a second clipboard value without checking its line ending

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

If another application changes the Mac clipboard during a paste, the field can insert the later text with an unwanted
trailing space, including in a masked password.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `gpui-1/l13` at `crates/gui/farhelm-gui/src/components/text_input.rs:1432`.

Confirmed two independent reads. crates/gui/farhelm-gui/src/components/text_input.rs:1657-1662 installs gpui-component
1.1.0 src/input/input.rs:1033-1041's capture hook. For ordinary text without a final newline the handler at :1428-1434
returns false. gpui-base 1.1.0 src/input/base/state.rs:3736-3743 reads again and :3795-3811 turns a newly present
terminator into a space. vendor/gpui/src/app.rs:2111-2113, vendor/gpui_platform_macos/src/platform.rs:1251-1254 and
pasteboard.rs:60-98 consult the shared pasteboard each time. Use the captured item for all synchronous text pastes,
applying internal line joining and the existing treatment of breaks alone, and check one read per paste. No runtime
observation.

Suggested bucket: other, requires a narrow timing coincidence.

Confidence: confirmed by source given an intervening clipboard change.

Possible cover: R-5W6NH at CONTRACT/terminal-links.md:189-190 only exempts external Wayland text. R-4YZ96 exempts macOS
paste latency, not incorrect text.

Proposed drop: none
