# A silent long command can lose part of “exit unknown” in the narrow work drawer

Reviewed commit: b359d2984b8e09a5a88ee5123555a6b15c63d660

## TLDR

In a narrow pane a completed command with no output can show a shortened exit warning where one with output keeps the
whole warning.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-2/l15` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:6962`.

Commit `b359d2984b8e09a5a88ee5123555a6b15c63d660` adds the nesting inset to the existing width policy.

Under crates/gui/farhelm-gui/src/direct_agent/, transcript.rs:2657–2674 emits bare exit unknown for a silent command.
view.rs:6958–6973 reserves extra width only for text after a separator. Compare tests.rs:30572–30638 at 320 px and
100:05:22 with no body. Using the bundled 600/1000 monospaced advance, terminal.rs:118,
view.rs:6829–6831,6927–6929,7227–7231,7454–7456,8464–8485 leave about 320 − 16 padding − 4 × 8.4 (nesting, gutter and
clock gap) − 71 clock = 199.4 px. The 45% share floors to 89 px, below the 93.6 px for twelve characters at 13 px.
Before nesting it allowed 93 px.

Correction: vendor/gpui/src/text_system/line_wrapper.rs:253–266 floors the accumulated advance before comparison, so 93
px alone does not demonstrate truncation with a ten-hour clock. A three-digit hour clock does, and
components/mod.rs:146–154 never wraps hours. The regular font cmap and hmtx confirm 600 units for all the characters
involved. vendor/gpui/src/elements/text.rs:749–759,794–807 checks shaped width for leading truncation. R-F20D9 requires
the words intact. Reserve the whole status when the count is absent, and check the silent variant alongside the counted
case.

Suggested bucket: other, narrow layout and long duration.

Confidence: confirmed width shortfall by source for the bundled font with unhinted advances. Additional validation:
transcript.rs:3775–3778 allows a three-digit hour span. vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs:735–755
disables hinting. vendor/gpui/src/text_system.rs:406–432 scales the measured W and shapes character widths, and
elements/text.rs:825–832 calls the truncator. The 89 px allocation is short even after flooring the 93.6 px requirement.
No rendering observed. Other platforms may round differently.

Possible cover: none

Proposed drop: none
