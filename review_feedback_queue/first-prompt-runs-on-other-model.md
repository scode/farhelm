# A mistyped model sends the first prompt to a different model

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user enters a model name with a typing mistake in the launcher, writes a first prompt and launches. The chat begins
with 'the agent does not offer model gemini-4-noen; it keeps its own', followed at once by the prompt and the agent's
work, which pushes the line away. The work runs on another model. The line does not say which one, and the session's own
details go on showing the model from the launch.

## Details

Bucket: `other`. The warning is there and the strip under the editor shows the model in use, but both are easy to miss
before the work has been done.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`launch_selectors` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:2300-2352`) adds the warning and leaves the
selector out. `opened` then puts the launch prompt behind the remaining startup steps (`acp.rs:2275-2288`), and it is
sent with no pause. A model or effort the agent refuses goes on in the same way (`acp.rs:3820-3828`). The driver knows
the current value and could name it.

Verify with a driver test that launches with an unknown model and a prompt.

Fix: name the model in use in the warning. Consider holding the first prompt when a model the user chose explicitly is
not available, so that they can correct it first.

Confidence: confirmed from source. Possible cover: `R-ZE9PQ` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`)
says a model the agent does not offer is a warning and not a failure. It gives no reason for sending the prompt anyway.
