# Editor tooltip still promises Enter sends a prompt while a question blocks sending

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Hovering over a draft while a question waits tells the user Enter sends it, but Enter refuses it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l33` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:8901`.

In crates/gui/farhelm-gui/src/direct_agent/view.rs:8879-8902 a minimized question leaves the ordinary prompt field
visible with unconditional “Enter sends” help. components/text_input.rs:1449-1457 and components/mod.rs:430-460 under
the same GUI src directory register the tooltip even with describe false. The new refusal at view.rs:4164-4168 changes
that promise, as direct_agent/CONTRACT.md:434-440 and tests/questions.rs:555-573 establish. Compare the tooltip with
view/prompt_strip.rs:669-675, which already removes the misleading hint. Adapt help for a waiting question, retaining
the line-break instruction. tests/questions.rs:933-947 inspects labels without showing hover help.

Suggested bucket: other, incorrect guidance with draft retained.

Confidence: confirmed by source, no runtime observation.

Possible cover: none

Proposed drop: none
