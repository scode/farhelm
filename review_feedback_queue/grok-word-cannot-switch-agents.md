# With another agent chosen, typing 'grok' in the launcher does not offer the Grok agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has Codex chosen and wants Grok instead. Typing "claude" or "codex" in the launcher's command box switches
agents. Typing "grok" answers "No model matches. Enter a custom model ID in the Model field instead.", which suggests
giving Codex a Grok model. Oddly, "gro" and "grok build" do find the agent.

## Details

`grok` is both an agent's first word and a model family word, the only built-in overlap in `CATALOG_FAMILIES`
(crates/farhelm-proto/src/launcher.rs:66). When an agent is chosen, `search` turns such a word into a model query
(crates/gui/farhelm-gui/src/launcher/search.rs:634-638). No agent row is built, and an agent with no Grok models yields
no rows and the custom-model advice (crates/gui/farhelm-gui/src/launcher/search.rs:968-972). A registered custom agent
whose ID equals a family word is affected in the same way.

The code comment (crates/gui/farhelm-gui/src/launcher/search.rs:609-611) gives the reason for the model search: a
missing model must not switch agents or become a session name. An offered, labelled agent row would not do either by
itself.

To verify, call `search` with Codex chosen and `grok`. `exact_family_words_preselect_current_models_without_reordering`
in search_tests.rs pins the empty result.

A fix would offer the agent row when the chosen agent has no model of that family, or have the message name
`harness:grok`. R-5N5HH would need the matching sentence.

Confidence: confirmed from source. Bucket: `other`; the agent's button and `harness:grok` work. R-5N5HH says "With an
agent selected, the word searches for models on that agent" and gives no reason or acceptance. The queued
`shell-chosen-search-cannot-switch-to-grok.md` and `trailing-retired-grok-launcher-search-hides-grok-build.md` are in
the same lines but concern a chosen shell or retired agent, and their fixes do not reach this case. This finding came
from the whole-product user-experience review and was read from source, not run.
