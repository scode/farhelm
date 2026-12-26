# The template editor understates model ID restrictions for a custom agent, then refuses ordinary ones

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user makes a template for their own registered agent and adds Model. The hint says to leave it blank "or enter a model
ID without spaces". They type `gpt-5.1` and the field is refused: "use 1 to 256 lowercase letters, digits, hyphens, or
underscores".

The hint stays on the screen beside the refusal and contradicts it.

## Details

Confidence: confirmed from source.

`model` (`crates/gui/farhelm-gui/src/templates/editor/rows.rs:592-600`) draws one hint for every agent. The Effort row
has a separate hint for custom agents that states what is allowed (`rows.rs:329-331`). The refusal comes from
`crates/gui/farhelm-gui/src/templates/fields.rs` and `crates/farhelm-proto/src/custom_agents.rs:104-114`.

To verify: pick a custom agent, add Model, and type a period.

Fix: give Model the kind of hint Effort has. If the allowed characters are ever widened, the present hint becomes true
instead.

Bucket: `other`. The refusal is prompt and says what is allowed.

Coverage: none found for the hint. Whether the limit itself is right is a separate question.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
