# Restart goes along silently when the agent says it opened a different conversation

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the agent, asked to continue one conversation, answers that it opened another, the session goes on in the other one
under the old transcript with nothing said. Later Restarts resume that one too. The user believes the old context is
there when it is not, and Farhelm no longer holds the original conversation's ID.

## Details

Bucket: `other`. No shipped agent is shown to answer with another ID, and the protocol defines no such field. If one
did, prompts would go to a conversation the user did not ask for and the recorded one would be overwritten, which could
be `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-acp-3/f2`, `sup-direct-acp-1/f4`, `sup-direct-acp-4/f4`. Source and
contract analysis only, unless the text says otherwise.

Coverage check when recorded: Possible cover for triage: FILTER.md's unestablished-route filter, since no agent is shown
to do this. Not applied, because the missing check goes against R-3VMY2 and R-A6JEC. The queue's
trailing-load-resume-skip-session-result.md is about the same answers but a different defect: an ID lost when another
field is malformed. R-H4XZZ makes the returned ID the captured identity without saying a Restart may move silently.

Location: `crates/farhelm-supervisor/src/direct_agent/acp.rs:2124`.

opened() takes result.session_id whenever the answer has one (acp.rs:2124-2131) and checks only that it is sendable
(empty, control characters, length). It never compares it with plan.conversation, the one asked for. acp.rs:2181 makes
it the run's conversation, so every prompt names it (acp.rs:3339). The supervisor then commits it as the captured
conversation (service/core/direct_agents.rs:3051 commit_direct_conversation, which compares only with the committed
value to skip an equal one, and record_direct_conversation). /clear does compare the IDs, in the other direction
(acp.rs:3133). CONTRACT/sessions-restart.md: R-3VMY2 says Restart resumes exactly the captured conversation; R-75ND8
says Restart always means the conversation is preserved; R-3XDE5 says a Restart that silently loses the conversation is
a bug apart from listed accepted cases, and none of those is this one. R-A6JEC covers only unusable IDs in these
answers.

Tests: the resume and load tests at acp/tests.rs 502-720 answer with {} and those at 6954 use an overlong ID, so a
changed usable ID is unchecked.

Verify by reading those lines.

Fix: on a resume or load answer that names another ID, either fail the start as a conversation that could not be
continued, or go on with a warning that names both IDs.

Checks done: opened, session_result, view and the capture path; the rules above; CONTRACT/harness-antigravity.md and
antigravity.rs, which say nothing on it. Missing premise: that agy acp ever names a different ID in such an answer. As
the reviewer recalls ACP v1, those two answers define no sessionId field, so an agent would have to add one; the
reviewer did not check the published schema. What would settle it: a captured agy acp resume and load answer, or the
vendor's statement.

Suggested bucket: other, because no shipped agent is shown to do it. If one is, it is at least high (the conversation is
silently lost to Restart). Confidence: likely; the code path is confirmed from source, the premise above is not.

possible_cover: R-4JAN2 and R-H4XZZ make the ID the agent reports over its protocol the captured identity, which
supports recording B; neither says a Restart may move to B without telling the user.

Two other reviewers found the same and add:

- R-A6JEC (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) says that when a named conversation cannot be
  continued, 'Neither launch then opens a new conversation in its place'. Its list of refused opening IDs does not
  mention a different one, so it neither accepts nor handles this. A named start has the same gap as Restart.
- `efforts/direct-agent-experience.md:2351-2353` confirms that neither reopen answer defines a replacement ID, says
  Farhelm 'accepts a returned one, which could redirect later prompts and capture', and recommends 'Reject incompatible
  negotiation and conflicting reopen IDs to avoid misdirecting prompts'. That is an audit note, not a rule.
- The resume and load answers in `acp/tests.rs` that name an ID use the requested one (c-42 at 1867 and 10441) or an
  unusable one (8343). The scripted agent returns none on resume or load
  (`crates/farhelm-fixtures/src/fake_acp.rs:396-430`).
- The opt-in drift case is stricter than the product: `Wire::opened` in
  `crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs` accepts such an answer only if its ID is absent or
  equal. No retained result of that case was found.
- The simplest fix is to end the start as `cannot_continue` does, leaving the capture alone, and to add the case to the
  test for unusable openings.
