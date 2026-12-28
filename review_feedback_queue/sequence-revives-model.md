# A template sequence can bring back a typed model that an intermediate agent should clear

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A template sequence can bring back a typed model that an intermediate agent should clear

## Details

### Source from `launcher/l5`

Change under review: 5bcc2d181ceada540a9257b67b9ded8338041bc2

Location: `crates/gui/farhelm-gui/src/templates/apply.rs:275`

Source inspection only. Paths under crates/gui/farhelm-gui/src/. New with no agent and a noncatalog ID left waiting for
an agent, then a single launcher sequence selecting Bash and then Codex with neither naming a model. Compare individual
picks per R-BFTM7, R-VBXRE, R-DSP39. The first would clear pending text (launcher/view/model_field.rs:204–212,334–339).
Batch replay selects each agent (templates/apply.rs:226–236,554–570) but reports only explicit model fields at 275–277.
launcher/view.rs:1365–1378 synchronizes only the final Codex draft and retries the old ID as a custom model. Track
pending-model replacement during each replay step after validation. Compare with launcher/typed_model_tests.rs:565–596
which covers individual choices only.

Suggested bucket: other, wrong model in a particular combined sequence

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
