# An approval card says the agent supplied a wrapper that the user set up

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user always starts Claude through a wrapper command that they chose themselves. The agent in that session starts a
child with the same setup, or clones the session. A card appears with the line "agent-supplied wrapper" and the words
"The agent supplied this wrapper. Farhelm can't inspect what it runs, so you need to allow it explicitly." The agent
supplied nothing. The user may deny the request as suspicious, or wonder who changed their setup. There is no Always
allow on such a card, so it comes back for every child.

## Details

Bucket: `other`. A false statement on a security question, with nothing lost.

The helm marks the wrapper as the agent's whenever the inherited launch has one
(`crates/farhelm-helm/src/agent_requests.rs:2784-2788`) and whenever a clone's source has one (`4272-4274`). The card's
label and note are fixed (`crates/gui/farhelm-gui/src/approvals/model.rs:487-493` and `1202-1209`). The card appears on
a host that asks before YOLO launches. The agents' manual speaks only of "a wrapper you supply"
(`crates/farhelm/src/agent_instructions.rs:178-180`), so the agent cannot explain the card either.

Asking is reasonable, because Farhelm cannot tell who chose the copied wrapper. A fix sends whether the wrapper came
from the agent's own flags or from a copied session, and words the second case truthfully, such as "This wrapper is
copied from session X".

Confidence: confirmed from source.

Coverage: `R-H87KX` counts an inherited prefix as the agent's own choice and says that the card labels it so. It gives
no reason for the label, so a fix has to change that sentence.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
