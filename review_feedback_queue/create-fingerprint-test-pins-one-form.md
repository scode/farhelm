# The test that freezes stored create-request encodings does not pin the first-message form

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm remembers each create request in a stored text form, so that repeating a request after a lost reply finds the
original session. Those forms must never change between versions. The plain form and the form for a named conversation
are checked against fixed texts. The form for a request with a first message is not. An accidental change to it could
pass the tests, and a request retried across that upgrade would be refused as a different request.

## Details

Bucket: `other`. Test gap; no wrong encoding was found in the shipped code.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-7/f3`. Source and contract analysis only, unless the text says
otherwise.

`the_persisted_fingerprint_encoding_is_pinned` (crates/farhelm-supervisor/src/service/core.rs) compares literals for
`session_launch_v1` and `named_session_launch_v1`. It is the cited enforcement for R-W1XCE (all encodings frozen,
crates/farhelm-supervisor/src/store/CONTRACT.md). The prompt form, `prompt_session_launch_v1`, is written by
`bind_prompt_fingerprint` in the same file, and no test holds a literal of it. For the agent forms,
`agent_request_parts` in crates/farhelm-supervisor/src/store.rs holds a separate copy of tag and element order, and the
initial-prompt retry test passes the encoder's output through it, so a one-sided change fails there; a change made in
both places does not. By R-J3J0B a stored value that no longer equals the retried one is refused as key reuse. Verify:
reorder two elements of the prompt form in a scratch copy, in both places, and see whether any test fails. Fix: add a
literal for `prompt_session_launch_v1`, over an ordinary and a named start.

Confidence: confirmed by source for the cited tests. The absence of another literal pin comes from a search, not from a
mutation run.
