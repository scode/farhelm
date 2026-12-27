# Four-form end-to-end test checks Waiting only once and uses fields already in sorted key order

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

The integration test can pass if later forms no longer mark the session Waiting or if the integration alphabetizes the
agent's fields.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-3/f1` at `crates/farhelm/tests/e2e/direct_agents.rs:2285`.

crates/farhelm/tests/e2e/direct_agents.rs:2284-2289 promises original order and Waiting for each form. At :2199-2206 the
property keys drink and note are already alphabetical. :2299-2309 verifies status and titles only before the first
submission. :2338-2359 takes subsequent requests straight from the stream, with no check for Waiting again. Use keys in
reverse lexical order and check status and field order for each pending request before responding. Synchronize status
checks to the current request so an old Waiting observation cannot suffice.

Suggested bucket: other, coverage only.

Confidence: confirmed from source.

Possible cover: crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs:161-170 exercises nonalphabetical
order at driver level and crates/farhelm-fixtures/tests/fake_acp.rs:205-213 checks raw fixture output separately.
Neither verifies the full path.

Proposed drop: none
