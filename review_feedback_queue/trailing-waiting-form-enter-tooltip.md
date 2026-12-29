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

## Further evidence through 6551db14

A user who puts away a blocking Codex form gets shortcut advice that cannot work. Both keys leave an ordinary draft
unsent until the form is answered.

Review codex-5/l12 at 88d4fd3346988017f7e2ef337539e8392c5fb834

crates/farhelm-supervisor/src/direct_agent/codex/requests/forms.rs:70,145 projects blocking forms. Under
crates/gui/farhelm-gui/src/direct_agent/, view/question_dock.rs:344-356 distinguishes a waiting question from an open
form. With the form minimized and a turn running, view.rs:11068-11096 still builds the editor and chooses its tooltip
solely by busy_steer(). ../components/text_input.rs:2369-77 wires that help to the field. In contrast view.rs:11444-54
hides Queue, and 4880-86 refuses either submission. R-P8XKC (CONTRACT.md:534-538) only offers Queue without a blocking
or open form. Use the same availability check for the editor help and say to answer the waiting question first. Preserve
the shortcuts for optional minimized forms.

Suggested bucket: other, misleading help with no unintended send. Confidence: confirmed by static source.

Possible coverage: The blocking Codex form producer was added later in #6998. The tooltip is from #6995.
