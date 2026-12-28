# A refused Stop refers to a display with an ended agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

If the agent starts again after the user saw it had ended, Stop refuses. The message says “a display with an ended
agent”. A reader could take “display” to mean their monitor.

## Details

Bucket: `other`. The refusal protects the running agent.

In `crates/farhelm-supervisor/src/service/handlers.rs` the refusal under `guard.refuse_if_agent_running` reaches the
session after “Stop: ”. Explain that the agent started again after the session showed it had ended. Keep the advice to
check the session before trying again. Older hosts keep the old wording until updated.

Confidence: confirmed from source. Found in the whole-product user-experience review.
