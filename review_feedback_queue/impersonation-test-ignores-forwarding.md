# The impersonation test never checks that the refused request was not forwarded

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent must not be able to ask Farhelm to act while claiming to be another agent's session. The test for that checks
only the error the agent gets back. If a change made the request reach the app first and refused it afterwards, the
other session could be acted on in its name and the test would still pass.

## Details

Bucket: `other`. A test gap on an authorization boundary. The product refuses before forwarding today, and test defects
are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/agent_relay.rs:679`.

`a_peer_may_not_ask_as_another_session` (`agent_relay.rs`, about lines 668-719) documents 'the mismatch is refused
Unauthorized before anything is forwarded' and explains that the helm cannot detect a wrong `session_id`. Its
ScriptedHandler::answering is built inline and the Arc is not kept, so handler.asked is never inspected; only the
outcome's kind and message are asserted. The sibling `a_deleted_session_cannot_ask_on_a_connection_it_already_opened`
keeps its handler and asserts asked.is_empty(), with a comment explaining why a refusal after relaying is a different
defect. The product is correct today: `handle_restricted_control` (`crates/farhelm-supervisor/src/service/handlers.rs`,
the 'Ok(true) if `session_id` == auth.session_id' arm) relays only on a match.

Fix: keep the handler and assert it was never asked, ideally with a mutating verb too.

Reviewer's suggested bucket: other (test gap on an authorization boundary; no shipped defect).

Confidence: confirmed from source.

Possible cover: none known.
