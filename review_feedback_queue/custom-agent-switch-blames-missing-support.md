# Switching to a custom agent says it doesn't support a model, and switching between two says nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has a model chosen for Claude and clicks a custom agent they registered. The launcher says "Cleared model because
this agent doesn't support it", although a Model field for that agent is on screen right below. They may conclude that
their own agent cannot be given a model.

When they move from one custom agent to another, the typed model, effort and conversation ID are emptied and nothing is
said at all.

## Details

Bucket: `other`. The values are short and the audience is small, but the first message is untrue.

`reconcile_harness_selection` (`crates/farhelm-proto/src/launcher.rs:162` onward, the `uses_custom_catalog` branch) sets
model and effort to none whenever the agent type changes to a custom one. `reconciliation_notice`
(`crates/gui/farhelm-gui/src/launcher/draft.rs:1646-1698`) knows only that they are gone, and words that as "because
this agent doesn't support it" or "them". `custom_agent_fields` (`launcher/view/choices.rs`, about 256) draws both
fields for the agent.

Between two registrations, `choose_custom_agent` (`draft.rs:806-832`) first calls `choose_harness` with the same agent
type, so nothing is reconciled and there is no notice. Its own branch for a different registration then clears the
model, the effort and the conversation and adds no notice.

Verify: choose a registered agent from a Claude draft with a model, and read the edit's notice; then choose a second
registered agent with a model typed.

Fix: when the destination takes a model or effort, say "Cleared model and effort because they were set for" and the
previous agent's name, in both cases.

Possible cover: none. R-KQFHG covers only the wrapper prefix on such a switch. `agent-switch-erases-typed-options` in
this batch covers the other values an agent switch drops; the two touch the same function and could be fixed together.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
