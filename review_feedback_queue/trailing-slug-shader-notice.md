# Desktop Open-Source Notices omit the Slug shader attribution added with GPUI’s path renderer

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

Users looking up the desktop app’s third-party notices cannot find the credit or license notice for the new path
shader’s Slug adaptation.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `drawing-2/l4` at `vendor/gpui/src/path_winding.rs:5`.

vendor/gpui/src/path_winding.rs:3–10 describes the GPU algorithm. vendor/gpui_renderer_wgpu/src/shaders.wgsl:1210–1214
explicitly identifies its adaptation, author and MIT license. wgpu_renderer.rs:26–48 includes the shader source, so a
short comment is embedded there. It does not supply the full notice through crates/farhelm-desktop/src/lib.rs:130–146,
which enumerates what the menu and --licenses show. Search those inputs and THIRD_PARTY_NOTICES.md:200–209 for Lengyel
or Slug. No attribution appears there. Include the upstream notice alongside the other ported-code notices and check
licenses_text for the attribution. This is a source-level notice inventory gap under INTERNALS.md R-973H7, not a legal
conclusion. Additional verification: CONTRACT/desktop-chrome-and-ui.md:327–345 (R-NHE74 and R-6SWP4) requires the window
and command to give the bundled notices. crates/farhelm/notices/dependencies.txt:4672–4677 credits only Zed under Apache
for this renderer. The test at crates/farhelm-desktop/src/lib.rs:2180 checks other notices and does not check for
Lengyel. The Linux renderer is selected by vendor/gpui_platform_linux/Cargo.toml:49,129–133. A shipped call is the
terminal underline at crates/gui/farhelm-gui/src/terminal.rs:1613–1635 through vendor/gpui/src/window.rs:5816–5823.

Suggested bucket: other, notices only.

Confidence: confirmed by source inspection for notice output.

Possible cover: Confirmed identical to wgpu-1/l2 after comparing both logs. Merge once with that record, retaining the
R-NHE74 and R-6SWP4 output checks.

Proposed drop: none.

### wgpu-1/l2 — Linux shader adaptation lacks Slug notice in distributed credits

`vendor/gpui_renderer_wgpu/src/shaders.wgsl:1210`

Commit `4807269dc35b24926d0978906709890a7981b099`

The desktop app's notices omit the source of part of its Linux renderer.

Lines 1210-12 explicitly identify MIT code adapted from Eric Lengyel's Slug. wgpu_renderer.rs:25-49 embeds the shader,
including the brief comment but no permission text. THIRD_PARTY_NOTICES.md:200-209 credits only Apache GPUI here and
crates/farhelm/notices/dependencies.txt:4675 groups the renderer with Apache crates. Neither file has Lengyel's
attribution. Check both against INTERNALS.md R-973H7 and include the Slug copyright and MIT notice in shipped notices as
for other embedded material.

Synthesis: The desktop notice output at crates/farhelm-desktop/src/lib.rs:130-146 lacks the credit. This concerns the
project's notice inventory only.

Suggested bucket: other, project notice requirement without runtime impact

Confidence: confirmed by source only

Possible cover: drawing-2/l4 is the same omission. Merge once.

Proposed drop: none
