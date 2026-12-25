# A user who wants to watch the agent's steps must open them again and again

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You follow an agent you don't fully trust in a repository that matters. You open its work to see the commands as they
come. It asks for permission, you allow it, and the next commands collect below in a closed row, `3 commands`. You open
that. The agent writes a sentence and goes on in another closed row. With frequent approvals you click once per approval
and never get a running view of what it does.

## Details

A reply, an answered request, a prompt or a notice ends a stretch of work (R-F20D9). The user's choice passes only to an
item that directly follows a member of the group (`SlotFolds::join`,
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:564-571`), and a stretch without a choice starts closed (about
`transcript.rs:2028`). The activity line shows only the current step. Opening work also stops the view from following
new output (R-Q76YA), so the user has to go back to the end as well.

Fix: let a new stretch in the same turn take the choice made for the one before it, or let the user keep work open for a
session.

Suggested bucket: `other`. Everything stays reachable at a click each time. Confidence: confirmed from source; no
setting was found in the app, the product spec or the Antigravity guide.

Possible cover: R-P2FZ3 says a stretch of work starts closed "so the prompt and the answer stay close together". That is
a reason for the default and does not address a user who wants it otherwise.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
