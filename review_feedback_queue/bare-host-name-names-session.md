# The launcher invites the user to type a host, but a host's name only offers to name the session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The launcher's command box reads "New session: type an agent, host, folder, model or name…". A user who types the name
of one of their hosts gets one highlighted row, "Set session name: buildbox". Enter names the session and empties the
box, as every accepted choice does. The host has not changed, so pressing Enter again starts the agent on the wrong
machine. Agents, models and folders typed the same way do work.

## Details

Host rows are built only for the `host:` label (crates/gui/farhelm-gui/src/launcher/search.rs:670-688), and templates
only for `tl:`. Text that matches nothing else becomes the session name
(crates/gui/farhelm-gui/src/launcher/search.rs:868-869). A host's name is not part of what recent setups match either.

The placeholder (crates/gui/farhelm-gui/src/launcher/view.rs:864-868), the box's accessible name
(crates/gui/farhelm-gui/src/launcher/view/search.rs:82) and its hover help
(crates/gui/farhelm-gui/src/launcher/view/search.rs:785) all list a host among the things to type. The user guide says
the same (website/src/content/docs/docs/using/start-a-session.mdx:115). An example chip does show `host:<name>`, but it
goes away when typing starts.

To verify, call `search` with a host named `buildbox` and that query: the only row is the name.

A fix would offer hosts whose name matches unlabelled text ahead of the name row, or at least a "host:buildbox"
suggestion. If bare names are to stay out of search, the placeholder, accessible name, help and guide have to stop
promising them.

Confidence: confirmed from source. Bucket: `high`; following the visible instruction on a common path sets the wrong
thing and can start a session on the wrong machine. The row does state what it does, and the form shows the host.
R-1BKS4 (`host:` filters hosts), R-CZ78B and R-EYQVX specify the matching; none accepts the promise being untrue. This
finding came from the whole-product user-experience review and was read from source, not run.
