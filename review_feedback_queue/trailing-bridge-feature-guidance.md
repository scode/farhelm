# The vendored test bridge recommends two build options that no longer link GPUI

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

Following the developer build error can still leave the automation bridge unable to compile.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `core-1/f1` at `vendor/gpui-agent/gpui/gpui-agent/src/lib.rs:17`.

Synthesis confirms the same issue as patches-1/f1. Compare vendor/gpui-agent/gpui/gpui-agent/src/lib.rs:7–18 with
vendor/gpui-agent/gpui/gpui-agent/Cargo.toml:12–22. The change emptied gpui-pre-0-3-9, and zed was already empty. Either
alone passes the guards without enabling the dependency imported in src/compat.rs:6. Require and recommend only
gpui-0-3-0, updating the tree and corresponding gpui-agent patch. Root Cargo.toml:265 selects the working option.

Suggested bucket: other, developer diagnostic only.

Confidence: confirmed by source. No build run.

Possible cover: patches-1/f1, same commit, diagnostic, selectors and fix. Consolidate as one issue. The intentional
empty selectors do not require misleading instructions.

Proposed drop: none.

### patches-1/f1 — The bridge build error recommends two features that do not link GPUI

`vendor/gpui-agent/gpui/gpui-agent/src/lib.rs:17`

Commit `4807269dc35b24926d0978906709890a7981b099`

Following the automation library’s build instructions can leave the build broken.

Synthesis clarifies introduction and overlap. vendor/gpui-agent/gpui/gpui-agent/src/lib.rs:7–18 suggests three choices.
In the same crate Cargo.toml:14–23 only gpui-0-3-0 enables the optional dependency imported at src/lib.rs:23 and
src/compat.rs:6. zed was already empty. This port also emptied gpui-pre-0-3-9 while still recommending it. Compare
testapp/Cargo.toml:12–21 in the parent workspace, where only gpui-0-3-0 forwards a feature. Reject obsolete choices,
name only the working feature and mirror changes in vendor/patches/gpui/gpui-agent/gpui-agent-gpui-0.3.0.patch.

Suggested bucket: other, tooling diagnostic only. Root Cargo.toml:265 selects the working option.

Confidence: confirmed by source, no build.

Possible cover: core-1/f1 is the same failure, location, cause and fix. Consolidate into one finding.

Proposed drop: none
