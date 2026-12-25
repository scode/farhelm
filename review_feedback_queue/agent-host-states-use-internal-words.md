# The agents' host list names host states in words the app never shows

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user asks an agent why a host does not work. The agent reads "version-skew" and says so. The Hosts panel calls the
same state "Needs update", or "Too new" when the host is newer than the app, and those two call for opposite actions.
The command prints one word for both. A connected host on an old version is plain "connected" to the agent and "Old
version" in the app.

## Details

The list sends `HostState::phase` (`crates/farhelm-helm/src/manager.rs:698-715`) through `agent_host`
(`crates/farhelm-helm/src/agent_requests.rs:5221-5234`), and `crates/farhelm/src/render.rs:80` prints it unchanged. The
app's words come from `words` in `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:44-75`. Other pairs are
"owned-elsewhere" and "Managed by another Farhelm", "retired" and "Disconnected", "environment-changing" and
"Suspending…" or "Resuming…".

Comments at both ends promise one vocabulary, "which is what lets an agent quote a state word back to a user who is
looking at the panel" (`agent_requests.rs:5224`, `crates/farhelm-proto/src/lib.rs:3262-3266`). That is no longer true.
The manual tells agents to check "the host's state before relying on it" without explaining the words.

Fix: keep the stable word in the JSON, and print the app's words in the table, including which side of a version
mismatch is older. Or explain each word in the manual with the app's label and remedy.

Suggested bucket: `other`, because the state is correct, only hard to act on.

Confidence: confirmed from source for the words.

Possible cover: none found.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
