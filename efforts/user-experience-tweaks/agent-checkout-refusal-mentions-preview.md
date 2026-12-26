# An agent whose new checkout's folder was taken is told to "obtain a new preview", which no command offers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Two agents ask for a new checkout of the same repository. Both cards show the same free folder. The user allows both.
One session starts. The other request fails, and its agent is told to obtain a new preview. No farhelm command has a
preview, and the agent never knew that one was made. Simply running the command again would pick the next free folder,
but nothing says so, and the user then has to approve a third card.

## Details

`create_checkout_for_agent` (`crates/farhelm-helm/src/agent_requests.rs:2403`) takes the preview, waits for the
approval, and then creates exactly that folder (2541-2600). A preview reserves nothing. The supervisor refuses when the
folder is no longer the free one, and `classify_unallocated_checkout_conflict`
(`crates/farhelm-supervisor/src/service/core.rs:1805-1821`) puts "the checkout preview is no longer current; obtain a
new preview before resubmitting" in front. A folder taken at the last moment gets similar words (`core.rs:12172-12180`).
With a retry key the helm adds "retry with a new idempotency key" (`agent_requests.rs:2226-2238`), which can be
followed. Without one there is no usable advice.

Creating in another folder than the one approved would be wrong, so the refusal itself is right. Fix the words for
agents: "the folder NAME was taken while this request waited; nothing was started; run the command again to get the next
free name". Better still, let a second preview skip names that a waiting card already shows for that host, so that both
cards can succeed.

Suggested bucket: `other`, because it needs two overlapping requests, nothing is lost, and a retry works.

Confidence: confirmed from source.

Possible cover: R-WYPWZ (`CONTRACT/agent-cli-launch.md`) and R-3AJV4 (`CONTRACT/checkouts.md`) specify reporting the
conflict and not resubmitting. Neither covers the advice. The plan `launch-answers-tell-the-truth` is about the app's
launcher.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
