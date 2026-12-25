# Deleting a custom agent does not warn that templates using it will stop launching

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user tidies Settings and deletes a custom agent they think is unused. The question says only "Existing sessions keep
their saved resume command." Days later a saved template refuses to launch because it names that agent. The question
gave the impression that nothing else depended on it, and does not say that adding the agent again under the same ID
repairs the template.

## Details

The question's only consequence line is `crates/gui/farhelm-gui/src/settings/custom_agents.rs:560-567`. The helm removes
only the registration, and its comment says that templates "can continue showing its stable ID"
(`crates/farhelm-helm/src/custom_agents.rs:159-161`). A launch then refuses the missing registration
(`crates/gui/farhelm-gui/src/launcher/request.rs:424-430`). Credentials are treated more carefully: their page names the
recipes and hosts that use them.

A fix counts or names the templates that use the agent in the question, and says that registering the same ID again
restores them.

Confidence: confirmed for the wording and the launch refusal. The steps between applying such a template and launching
were not traced.

Suggested bucket: `other`. The later refusal is clear and repairable.

Possible cover: none. `R-RJFDG` covers only how the session list names a deleted agent.

This came from the whole-product user-experience review. It was read in source, not run.
