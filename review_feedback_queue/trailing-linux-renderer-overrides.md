# Linux ignores existing ZED_DEVICE_ID and ZED_FONTS_* overrides

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

Users who selected a GPU or adjusted text contrast through the previous renderer’s environment variables silently get
defaults after upgrading.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `wgpu-1/l3` at `vendor/gpui_renderer_wgpu/src/wgpu_context.rs:327`.

wgpu_context.rs:160-167,327-339,547,609-635 reads only GPUI_DEVICE_ID before ordering adapters.
wgpu_renderer.rs:2881-2901 similarly renames gamma and both contrast settings. No translation in crates or scripts.
Compare these reads against the parent vendor/gpui-pre-wgpu code. Prefer the new names and fall back to legacy names
when unset, or explicitly communicate retirement if intentional.

Suggested bucket: other, undocumented upstream overrides with direct replacements

Confidence: confirmed by source only

Possible cover: none

Proposed drop: none
