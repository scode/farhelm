# The user approves an agent's removal of a host that Farhelm will not remove

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has run a container session on a machine, and later asks an agent to remove that machine from Farhelm. The card
says "Farhelm will remove this host from your list. Its supervisor and sessions keep running". The user presses Allow
and the card goes, but the host stays in the list. Farhelm never removes a host that still holds its containers or
recipe images, and it knew that before asking. Only the agent gets the reason, and the agent cannot fix it, because
deleting those containers and cleaning up recipes is left to the user.

## Details

Bucket: `other`. Nothing is lost. The state lasts until the user cleans up, so every retry fails too.

`remove_host_for_agent` (`crates/farhelm-helm/src/agent_requests.rs:3871-3926`) refuses this machine, the asking agent's
own host and hosts whose removal deletes a machine before the card. It does not look for containers or recipes on the
host. That refusal comes from inside the delete (`crates/farhelm-helm/src/store.rs:9941`,
`crates/farhelm-helm/src/store/podman.rs:350-385`). The card's promise is at
`crates/gui/farhelm-gui/src/approvals/model.rs:1210-1215`. In the app's own Remove the same refusal stays in the dialog,
where the user can read it.

A fix runs the same check before the card and tells the agent that the user has to delete the containers or clean up the
recipe in Farhelm first.

Confidence: confirmed from source.

Coverage: `R-1CX33` says that an agent's removal keeps the app's refusals and not when they come. `R-H806G` lists two
hosts refused without a card and does not include this one. Related: `doomed-agent-requests-still-ask`.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
