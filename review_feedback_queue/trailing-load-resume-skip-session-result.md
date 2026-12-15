# session/resume and session/load still use parse() instead of session_result(), bypassing opening sessionId validation when another field is malformed

Reviewed commit: b26a3c63594873863aa7ade6337d2cdc939dfb38

## TLDR

When resuming or loading a direct-agent conversation, a malformed sibling field in the agent's opening reply (such as a
bad modes or configOptions field) causes Farhelm to ignore the conversation ID the agent returned—silently falling back
to the launch's requested ID instead of adopting the returned ID or failing the start if the returned ID is empty,
contains control characters, or exceeds 128 bytes.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### session/resume and session/load still use parse() instead of session_result(), bypassing opening sessionId validation when another field is malformed

Reviewer record `direct-agent-runtime-hardening/f1` (finding, log line 1); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:2655`.

Reviewed commit: b26a3c63594873863aa7ade6337d2cdc939dfb38 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When resuming or loading a direct-agent conversation, a malformed sibling field in the
agent's opening reply (such as a bad modes or configOptions field) causes Farhelm to ignore the conversation ID the
agent returned—silently falling back to the launch's requested ID instead of adopting the returned ID or failing the
start if the returned ID is empty, contains control characters, or exceeds 128 bytes. Details: Commit
b26a3c63594873863aa7ade6337d2cdc939dfb38 added `session_result(value: Value)` in
`crates/farhelm-supervisor/src/direct_agent/acp.rs:4063-4073` to preserve `sessionId` when another field of
`SessionResult` fails deserialization, and wired it into `Call::NewSession` (`acp.rs:2629`) and `Call::NewConversation`
(`acp.rs:2641`), but left `Call::LoadSession` (`acp.rs:2655`) and `Call::ResumeSession` (`acp.rs:2678`) calling
`parse(result)`.

When `session/resume` or `session/load` succeeds with a malformed field (e.g., `"modes": { "availableModes": [null] }`
or non-array `configOptions`), `parse(result)` falls back to `SessionResult::default()` (`session_id: None`). In
`opened()` (`acp.rs:1613-1620`), `result.session_id == None` falls back to
`self.state.session_id.clone().or_else(|| plan.conversation.clone())`. As a result:

1. If the agent answered `session/resume` or `session/load` with an empty, control-character, or >128-byte `sessionId`
   alongside a malformed sibling field, `opened()` does not fail the start as required by `R-A6JEC`
   (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: "An agent that answers the opening (`session/new`,
   `session/resume` or `session/load`) with a longer ID, an empty one or one holding a control character ... fails the
   start"); it silently falls back to `plan.conversation`.
2. If the agent answered with a valid canonicalized/new `sessionId` alongside a malformed sibling field, Farhelm ignores
   it and sends subsequent requests to `plan.conversation`.

Note also a related weakness in `session_result()` itself: if `configOptions` is malformed while `modes` is valid,
`parse(value)` wipes both `modes` and `configOptions` (salvaging only `sessionId`). For a Guarded launch this fails
closed (refusing to start because `modes` became `None`), while for a non-Guarded launch it loses `modes` (including
mode picker and unrestricted-mode YOLO-latch metadata). Deserializing `SessionResult`'s three fields independently
(`sessionId`, `modes`, `configOptions`) and using `session_result(result)` in `Call::LoadSession` and
`Call::ResumeSession` fixes both.

How to verify: In `acp/tests.rs`, answer `session/resume` or `session/load` with
`{ "sessionId": "bad\u{1}", "modes": { "availableModes": [null] } }` on a non-Guarded named start and observe the driver
transitions to `Phase::Ready` with `plan.conversation` instead of failing per `R-A6JEC`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-runtime-hardening/f1` (finding), group `direct-agent-runtime-hardening`, findings log line 1
