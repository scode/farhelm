# The agent manual calls a clone a copy and never says that the conversation is left behind

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user says "clone this session", wanting to branch off the current work. The agent's manual says that clone copies the
session. The agent does it and reports a copy. The user opens it and finds an agent with no memory of the task and, for
a sandbox, none of the changed files. They approved a card, and perhaps pay for a sandbox, for something they did not
want.

## Details

The help says "Copy an explicitly named session onto any host" (`crates/farhelm/src/main.rs`, `AgentCmd::Clone`). The
manual (`crates/farhelm/src/agent_instructions.rs`) now says that an ordinary clone uses the source's folder path and
that a sandbox or container copy starts in the new home or its own checkout. It still says "copies it into a new one"
for a sandbox or container and never says that the conversation or the files there stay behind.

The code copies the launch, the title, and the folder or repository (`clone_for_agent` and
`clone_environment_for_agent`, `crates/farhelm-helm/src/agent_requests.rs:4215` and `4720`). The comment on the second
says "never a copy of its disk".

Fix: one sentence in the manual and the help. A clone starts a fresh conversation with the same setup, and files in a
sandbox or container are not copied.

Suggested bucket: `other`, because the source session is untouched.

Confidence: confirmed from source for the texts. What an agent then says is inferred.

Possible cover: R-PQX7A (`CONTRACT/agent-cli-environments.md`) says "never a copy of the source's disk". It does not say
that agents need not be told. `agent-clone-shares-managed-checkout.md` is about the shared folder.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
