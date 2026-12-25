# Every new container session starts signed out of Claude Code or Codex, and nothing says so beforehand

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user is signed in to Claude Code with a subscription on their Linux machine. They launch New container there with a
first message and look away. The agent opens signed out and asks for a sign-in, because nothing from the machine's home
folder is carried into the container. After they sign in, the next new container asks again, since each launch makes its
own. Only a section about API endpoints in the sandbox guide mentions this.

## Details

The container guide (`website/src/content/docs/docs/agents/containerized-sessions.md`, lines 42-53 and 132-134) says
that nothing is mounted from the host and never draws the consequence for agent sign-ins. The statement and the ways
around it are in `website/src/content/docs/docs/using/tensorlake-sandboxes.md`, under "Agent API endpoints". A search of
the recipe settings and `crates/gui/farhelm-gui/src/environment_ui.rs` found no words about it.

Fix: one sentence in the recipe editor's Agents help beside None, such as "Sessions start signed out. Sign in inside the
container or sandbox, or use an API endpoint.", and the same in the container guide. The guide belongs to a docs session
(`website/AGENTS.md`).

Confidence: confirmed from source and the docs. Suggested bucket: `other`: it is by design and the user can sign in,
though every subscription user meets it on each new container.

Possible cover: R-4GJDX offers only None or an API endpoint for each agent, and R-EAJQB says that nothing is mounted.
Neither says that the user need not be told.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
