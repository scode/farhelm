# End-to-end form test accepts extra content on decline and cancel

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

The integration test can pass if the agent gets unwanted answers with a decline or cancellation.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-3/l8` at `crates/farhelm/tests/e2e/direct_agents.rs:2330`.

Confirmed by tracing crates/farhelm/tests/e2e/direct_agents.rs:2286-2295,2328-2351. The promised absence of contents is
checked with contains on the action prefix. crates/farhelm-fixtures/src/fake_acp.rs:735-737 appends any content after
that prefix. The independent outcome enum cannot check the actual JSON. Assert exact result objects from fake.received()
as the stop test does, or compare complete reply text chunks.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no production failure observed.

Possible cover: crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs:381 checks driver replies separately.

Proposed drop: none
