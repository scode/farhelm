# After a lost answer, creates, templates and hosts are told to check "the session's current state"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent creates a session, edits a template or removes a host, and Farhelm quits or the connection drops before the
answer arrives. The command says that the outcome is unknown and to "check the session's current state before retrying".
For a create, the caller was never told a session to look at. For a template or a host, no session is involved. The one
session the caller knows is its own, which looks unchanged, so it may conclude that nothing happened and do it again.

## Details

The sentence is one constant, `AGENT_MUTATION_UNKNOWN_REMEDY` (`crates/farhelm-proto/src/lib.rs:3240`). Every hop that
can lose an answer adds it for every verb that changes something: `crates/farhelm/src/agent_client.rs:661`,
`crates/farhelm-supervisor/src/service/agent_relay.rs:511` and `536`, `crates/farhelm-helm/src/client.rs:1515` and
`1584`, and `crates/farhelm-helm/src/agent_requests.rs:1124`. `AgentVerb::is_mutating` (`lib.rs:2810-2850`) includes the
creates and the template and host verbs.

The constant's own comment knows the difference: a lost create "has only the listing to look at", and a key makes the
retry safe. The agent manual gives that advice too. The error gives neither.

Fix: choose the remedy from the verb. Creates and clones: look in `farhelm agent sessions` for the new session, or
repeat the command with the same `--idempotency-key` if one was given. New sandboxes and containers:
`farhelm agent sessions`, since they take no key. Templates and hosts: their own listings. The session verbs keep
today's text. R-66SF7 would need the same widening.

Suggested bucket: `other`, because the warning against a blind retry is right and only the place to look is wrong. A
duplicate session is visible and can be deleted.

Confidence: confirmed from source.

Possible cover: R-66SF7 (`crates/SHARED/agent-relay.md`) asks for "a remedy that says to look at the session before
retrying". It gives a reason for the warning, not for naming a session where there is none.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
