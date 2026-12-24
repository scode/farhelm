# The test that freezes stored create-request encodings pins only the ordinary form

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm remembers each create request in a stored text form, so that repeating a request after a lost reply finds the
original session. Those forms must never change between versions. Only the plainest form is checked against a fixed
text. An accidental change to the form for a named conversation or a first message would pass the tests, and a request
retried across that upgrade would be refused as a different request.

## Details

Bucket: `other`. Test gap; no wrong encoding was found in the shipped code.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-7/f3`. Source and contract analysis only, unless the text says
otherwise.

`the_persisted_fingerprint_encoding_is_pinned` (crates/farhelm-supervisor/src/service/core.rs:29605-29652) compares
literals only for `session_launch_v1`. It is the cited enforcement for R-W1XCE (all encodings frozen,
crates/farhelm-supervisor/src/store/CONTRACT.md) and R-SG24V (`named_session_launch_v1`,
crates/farhelm-supervisor/src/service/core/INTERNALS.md). The named and prompt forms are written at core.rs:1912 and
1894; a search of crates/ finds their tags otherwise only in the tag check at 9718, and no literal in any test.
`named_create_retry_retains_transient_argv_and_fingerprint` builds its stored value with the same encoder it checks, so
it stays green if the element order or a field name of `NamedConversationStart` changes. For the agent forms,
`agent_request_parts` in crates/farhelm-supervisor/src/store.rs:7334-7358 holds a separate copy of tag and element
order, and the initial-prompt retry test passes the encoder's output through it, so a one-sided change fails there; a
change made in both places does not. By R-J3J0B a stored value that no longer equals the retried one is refused as key
reuse. Verify: reorder two elements at 1912 in a scratch copy and see whether any test fails. Fix: add one literal per
persisted form.

Confidence: confirmed by source for the cited tests. The absence of another literal pin comes from a search, not from a
mutation run.
