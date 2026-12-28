# An agent's clone puts a second agent in the same managed checkout, unlike Clone in the app

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has a session in a checkout that Farhelm made for it. They know Clone in the app, which makes a new checkout
named "…-clone". They tell an agent to clone the session, one of the manual's own examples. The card says "Start a copy
of a session" and shows the folder and title, both the source's own. The user allows it and expects a separate checkout.
Now two agents change one working tree and branch, and two rows have the same title. The user finds out when one agent's
edits turn up in the other's work.

## Details

`clone_for_agent` (`crates/farhelm-helm/src/agent_requests.rs:4215-4340`) takes `request.cwd.unwrap_or(source.cwd)` and
`request.title.unwrap_or(source.title)`, and sends no repository. The app's `open_clone`
(`crates/gui/farhelm-gui/src/launcher/entry.rs:187-252`) puts a managed-checkout source "onto a new managed checkout of
its repository, named `<title>-clone`". The card's heading is in `crates/gui/farhelm-gui/src/approvals/model.rs:241`.
The manual (`crates/farhelm/src/agent_instructions.rs`) says that the copy uses "the same folder path and title as the
source" by default. It does not say that this puts two agents in one managed checkout or that the app does something
else.

Fix: at least say on the card and in the manual that the copy works in the same checkout folder as the source. Better,
make a new checkout for such a source as the app does, or offer an option for it, and change R-MA7AJ.

Suggested bucket: `high`, because cloning is an advertised request, and two agents in one working tree can tangle
uncommitted work. A triager who counts that as losing work would make it `highest`. It stays below that here because the
card shows the folder, and the harm depends on what the agents then do.

Confidence: confirmed from source.

Possible cover: R-MA7AJ (`CONTRACT/agent-cli-launch.md`): "For an ordinary source, `agent clone` uses an existing folder
on the destination host, defaulting to the source path (R-06X43)". It has no reason and does not accept the difference
from R-KEN4X and R-4M5QD, which give the app's clone a new checkout.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
