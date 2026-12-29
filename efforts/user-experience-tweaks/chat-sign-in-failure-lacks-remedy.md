# A chat agent that is not signed in or not installed fails without saying what to do

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user adds a host, picks Antigravity (Farhelm) and launches, but has never signed in to the agent there. The pane
says 'Setup failed' and shows the agent's own short error. With the terminal version they would see the agent's sign-in
screen. Here there is no terminal, and Farhelm does not tell them to open a shell tab on that host, run `agy` and sign
in, or that Replace is what to press afterwards. An agent that is not installed ends the same way, with an internal
'exec_failed' line and 'The agent exited', though no agent ever ran.

## Details

Bucket: `high`. It is an ordinary first-run state that stops the user with no way forward on screen. The agent is marked
experimental, which may lower it.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

The driver turns an error answer into 'the agent refused to start its protocol: …' or 'the agent could not open a
session: …' (`crates/farhelm-supervisor/src/direct_agent/acp.rs:3628-3646`). It shows the error's message and any
readable details. The code, which is how the protocol marks a request that needs sign-in, only goes to the debug log
(`response_error` in `acp.rs`). The sign-in methods an agent can advertise when it starts are not read. The app's
closing line names no remedy on purpose, since it cannot know the cause
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:500-505`).

A missing program is reported by the launch helper as `exec_failed argv0=… errno=…`
(`crates/farhelm-supervisor/src/launch.rs:1686`) inside 'the agent ended before its session opened'. Only the website
says that `agy` has to be installed and signed in on the host.

After a failed first start no conversation exists, so Restart is unavailable and Replace is the way on;
`restart-help-cites-missing-conversation-id.md` is the misleading help beside it.

Verify with a driver test whose `session/new` answers with the protocol's authentication error. Check once what the
installed `agy acp` really answers when signed out.

Fix: recognize the sign-in error and a missing program, and say for example 'Antigravity is not signed in on this host.
Open a terminal tab here, run agy, sign in, then use Replace' (or Restart where the session has a conversation). Until
then, end both errors with general advice to check that the agent is installed and signed in on this host.

Confidence: likely. Farhelm's side is confirmed. The unverified premise is that a signed-out agent answers with an error
at the start. Possible cover: none found. `R-0GZCQ` (`CONTRACT/global.md`) asks for a concrete, actionable error, and
the agent being experimental (`R-X7A0R`) does not accept this.
