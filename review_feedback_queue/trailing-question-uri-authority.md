# URI fields accept invalid authorities such as a nonnumeric port

Reviewed commit: a3453aaa12b4232df2213def6e007611ddef64a4

## TLDR

The app lets a user submit an invalid address and marks the question answered even though the agent can reject the
value.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-1/l2` at `crates/farhelm-proto/src/direct_agent/question.rs:915-931`.

The shared field check at crates/farhelm-proto/src/direct_agent/question.rs:639,802,915-931 checks a character set,
percent escapes and fragment count. It never parses authority, so letters after the port delimiter pass despite the RFC
3986 digits-only port grammar. The desktop uses check_answers at
crates/gui/farhelm-gui/src/direct_agent/question.rs:448. R-FW5K0 requires checking the declared format. Use
component-aware URI syntax validation for answers and defaults and include malformed authorities in
question/tests.rs::text_formats_accept_their_notation. Keep non-HTTP schemes. R-7KWMV governs changing the shared check.

Suggested bucket: other, incorrect input validation confined to URI fields

Confidence: confirmed by source inspection

Possible cover: none

Proposed drop: none
