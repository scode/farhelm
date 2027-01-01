# Unsent dictation advice stops tracking questions and permission requests during prompt history browsing

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

While browsing old prompts, the user hears how to return to the draft but the notice never mentions a new blocking
question or permission request.

## Details

Review report dictation-1/l8 on c8d4e492d4382482fb7cb54892a739fcc8837c59

CONTRACT/voice-dictation.md:587-592 requires both the return instruction instead of Enter and naming a waiting blocker.
Under crates/gui/farhelm-gui/src/direct_agent, view.rs:8458-8485 attaches to the set-aside draft, and
view/question_dock.rs:645-655 counts history as editor work so a blocking question stays minimized. view.rs:1431-1434
returns the same Down advice before checking either wait. The first history step clears the note at 7147. Compare
tests.rs:13826-13852 with tests/questions.rs:2213 onward. Trace a question arriving before the upload completes during
that walk, then being withdrawn. Include the waiting reason in the history advice and update it on resolution without
offering Enter.

Suggested bucket: other, incomplete guidance in a combined state. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
