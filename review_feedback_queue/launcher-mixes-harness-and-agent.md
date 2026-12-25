# The launcher calls one choice both "harness" and "agent"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a first launch the New dialog has an Agent tab and a row of agent buttons. The Model field beside them reads "Harness
default" with the note "Choose a harness", and typing an effort word in the search box answers "Choose a harness first".
Pressing Launch says "Choose an agent or shell before launching". Nothing visible is labelled harness and nothing
explains that the two words mean the same thing.

## Details

"Harness" is shown at `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:52` ("Harness default"), `:229` ("Choose
a harness for this model family") and `:333` ("Choose a harness"), and at
`crates/gui/farhelm-gui/src/launcher/search.rs:291` (the results group "Harnesses"), `:342` (a result row "Harness:
Claude"), `:962` ("Choose a harness first") and `:968` ("No harness matches"). Screen readers also hear the agent
buttons as "Harness" (`crates/gui/farhelm-gui/src/launcher/view/choices.rs:388`).

"Agent" is used for the same thing at `crates/gui/farhelm-gui/src/launcher/model.rs:25` ("Choose an agent before
entering a custom model ID."), `crates/gui/farhelm-gui/src/launcher/request.rs:413`,
`crates/gui/farhelm-gui/src/launcher/view/search.rs:82`, and in the model list's "Show models from all agents". A custom
agent's own fields say "Agent default" (`crates/gui/farhelm-gui/src/launcher/view.rs:860-861`). One mistake in the Model
field is therefore described with either word, depending on what was typed.

To verify, search the launcher's string literals for "harness". A fix says agent in every displayed string, for example
"Agent default" and "Choose an agent", and keeps `harness:` as an accepted search label, perhaps with `agent:` as an
alias. Tests that quote the old words need the same change.

Possible cover: R-PZ31S says that such a query "asks for a harness first" and R-T7A0N lists the `harness:` label. Both
use the spec's own vocabulary, and neither says that the mixed words on screen are accepted.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
