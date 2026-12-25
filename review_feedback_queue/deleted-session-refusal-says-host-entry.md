# Acting on a deleted session answers "no such session on this host entry"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent keeps the ID of a session it started. The user deletes that session, or removes its host. The next command on
it answers "no such session on this host entry". No host was named in the command and "host entry" is not a term the
product explains, so an agent may take it for its own host. Nothing says that the session is gone, or how to find the
current ones.

## Details

`no_such_session` (`crates/farhelm-helm/src/sessions.rs:774-781`) is used when the entry no longer exists
(`resolve_session_ref`, 752-772) and when the session does (`resolve_owner`, 848-873). `resolve_target`
(`crates/farhelm-helm/src/agent_requests.rs:1612-1645`) passes it on, although the refusals next to it point to
`farhelm agent sessions`. Routes used by the app return it too. The comment explains why the raw ID is left out, not why
the words are like this. Tests pin the text at `agent_requests.rs:9141` and `11021`.

Fix: "that session no longer exists: it was deleted, or its host was removed from Farhelm", and for agents add "run
farhelm agent sessions for the current IDs".

Suggested bucket: `other`, because the outcome is safe and only the words are unhelpful.

Confidence: confirmed from source for the agent path. How each surface of the app rewords it was not checked.

Possible cover: R-1QASV requires the agent and app sentences to be the same, not this wording. The queue item
`new-group-dead-end-when-session-gone.md` covers only the New group dialog.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
