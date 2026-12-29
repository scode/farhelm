# The permanent-delete refusal assertion can pass on text behind the question

Reviewed commit: 9e386243f899c7ac9079aad750418193a9baa634

## TLDR

A regression that hides the helm's reason in the confirmation can pass the new retry test.

## Details

Review launch-4/l4 at 9e386243f899c7ac9079aad750418193a9baa634

crates/gui/farhelm-gui/src/templates/leave_tests.rs:948-959 searches painted(cx) across the whole window.
dialog_tests.rs:218-237 deliberately sizes the window to include the editor status and collects all nodes.
dialog.rs:599-601 sends the reason to the question, while :616 and editor.rs:1107-1109 independently set the same words
on the editor rendered by dialog.rs:1596-1609. A generic or missing reason in the still-retryable question would leave
the matching words in the background. Check the template-delete-error node specifically as the test already does for
template-delete-target, or assert on the reason inside prompt-refusal (prompt.rs:1037-1041). R-GYPW2 requires the reason
inside the question.

Suggested bucket: other, test precision. Confidence: confirmed by source inspection only.

Possible coverage: none
