# The user is asked to approve agent requests that Farhelm can already tell will be refused

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to start a session on a laptop that is asleep. The user gets an ordinary card, reads the folder, the
command and the permissions, and presses Allow. The card goes away and nothing starts, because the host is not
connected. Farhelm knew that before it asked. Three other requests behave the same way: a new session with a relative
folder, a rename based on a title that has since changed, and a host alias that another host already has. In each case
only the agent hears the reason. Useless cards teach people to press Allow without reading.

## Details

Bucket: `other`. A wasted interruption and some confusion. An offline host is common, so `high` can be argued.

All in `crates/farhelm-helm/src/agent_requests.rs` unless another file is named:

An ordinary create goes from resolving the host to `approve_launch` (`2312`), which notes only the target's connection
number (`2863`). The connection is first required in `dispatch_agent_create` (`3254`). A clone already checks it before
its card (`4268`).

A relative folder is refused by the target after the Allow (`crates/farhelm-supervisor/src/service/core.rs:4392`),
although the text alone is enough to tell.

A rename (`563-615`) reads the cached title for the card but does not compare it with the title the agent expected. The
supervisor compares them at the write (`core.rs:15392-15402`).

For a host alias, the comment on `edit_host_for_agent` (`3763-3766`) says that a collision "is not checked here: the
card is shown, and the alias write after the Allow refuses it".

A fix makes each of these checks before the card and keeps the later ones, because things can change while the card
waits. Other requests already refuse early, and a comment in this file gives the reason: "so the user is never asked to
approve what cannot happen".

Confidence: confirmed from source.

Coverage: `R-K5YDV`, `R-99JCN` and `R-B9YFG` say who refuses and not when. `R-1CX33` applies the app's own refusals to
host changes. The same pattern is recorded separately in `impossible-agent-restart-still-asks`,
`missing-launch-folder-still-asks`, `agent-adds-host-already-listed` and `agent-removes-host-holding-containers`. The
silence after the Allow is `approved-agent-action-fails-silently`.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
