# Choosing a model for Pi, OMP or Goose switches it to OpenRouter without the launcher saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Pi, OMP and Goose can each be set up with a model provider of the user's choice. If the user picks or types a model in
Farhelm's launcher, Farhelm also tells the agent to use OpenRouter for that session, whatever provider they configured.
The launcher does not say this anywhere. A user without an OpenRouter account can expect the agent to fail for a reason
they cannot connect to choosing a model. A user who has an OpenRouter key set for something else has their prompts sent
to, and billed by, a service they did not choose for this session.

## Details

Bucket: `high`. It applies to every model choice for three agents, and it changes which company receives the
conversation and the bill. An argument for `other` is that these agents work with a blank Model and that the docs state
the rule.

`crates/farhelm-helm/src/launches.rs:593-603` adds `--provider openrouter --model <id>` for Goose, Pi and OMP. The
comment there explains that the explicit provider makes the intent unambiguous to the agent. In the app, the Model
field's help is about filtering and entering IDs, and the row's help is "Use this model for the session"
(`crates/gui/farhelm-gui/src/launcher/view/model_field.rs`, about 341 and 437). A search for "openrouter" in the app's
source finds nothing that the user sees. The repository's own tests against the real agents need `OPENROUTER_API_KEY`
for this (`crates/farhelm/tests/e2e/real_agent_capture/drift/model_selection.rs:13-21`).

Verify: build a Pi launch with a model and read the arguments; search the launcher's words for the provider's name.

Fix: while one of these agents is chosen, show a line under Model such as "Models here run through OpenRouter. Leave
Model blank to use the provider set up in Pi." Naming the provider in the list's heading would also help.

Possible cover: R-4DPD7 specifies that model choices for these agents are explicit OpenRouter choices. It does not say
that the launcher may leave this out. The pages `pi.md`, `omp.md` and `goose.md` under
`website/src/content/docs/docs/agents/` state it at lines 15-17.

Confidence: confirmed from source that the provider is forced and that the app does not say so. How each agent fails
without an OpenRouter key was not observed.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
