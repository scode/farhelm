# Changing a template's agent keeps the old agent's model without a warning

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user changes a template from Codex to Claude. The editor flags an approval mode that Claude does not have, so they fix
that and save. It says nothing about the model, which is still a Codex one.

The next time they use the template it is refused, because the new agent does not offer that model. In the launcher the
same change clears the model, and typing it there gets an explanation at once.

## Details

Confidence: confirmed from source.

`Field::refusal` (`crates/gui/farhelm-gui/src/templates/fields.rs:222-331`) accepts any model text for an agent that is
not a shell. It is given the model catalog and does not consult it for this. `apply_template`
(`crates/farhelm-proto/src/launcher.rs:1138-1165`) refuses a model that the catalog lists only for other agents, with
"is not offered by".

Fix: on the Model row, warn in the case that is certain to be refused, which is a model the catalog lists only for other
agents. A model the catalog does not know must stay allowed.

Bucket: `other`. The later refusal names the model, and the editor can repair the template.

Coverage: `template-editor-saves-model-grok-build-refuses.md` and its plan cover an agent that offers no model choice at
all. The plan keeps the rest: "Any model text still saves for an agent type that offers a model choice", so this case
remains. `R-72V1B` ("Model text is unrestricted") and `R-MDN9D` specify the behavior and do not say why a certain
refusal should go unmentioned. `agent-template-saved-with-unoffered-choices.md` is the same mismatch made through the
command line, in different code.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
