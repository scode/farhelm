# An agent can save a template whose choices its agent type does not offer, and every use is then refused

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user asks an agent to switch a saved template from Claude to Codex. The old model, permission and first message stay
in the template. The user allows the card and the command confirms the change. Every later use is refused, for example
because the model is not offered by Codex. The same happens to a new template that names an agent type together with a
permission that type does not offer. The user finds out later, perhaps weeks later, when they need the template.

## Details

`merge_template_fields` (`crates/farhelm-helm/src/agent_requests.rs:3996-4055`) replaces the agent type and keeps every
other stored field except the custom agent's ID. `write_template_for_agent` then checks only the form, with
`check_template_shape` (`agent_requests.rs:3558`, `crates/farhelm-proto/src/launcher.rs:680-757`), which does not
compare the choices with the agent type. `apply_template` makes that comparison on use: model (`launcher.rs:1155-1168`),
effort (1207-1236) and permissions (1240-1249). An agent type that takes no first message refuses the prompt too. The
template commands cannot remove a prompt, so an agent cannot repair that case.

The app's editor behaves the other way: incompatible fields stay visible and block saving (R-BKGDB).

Fix: before the card, refuse a write whose own agent type does not offer a permission, effort, model or prompt it holds,
and name the leftover fields. A template that leaves out the agent type is a real partial template and must stay
allowed. Give the prompt a way to be cleared.

Suggested bucket: `other`, because the later refusal names the template and the field, and it can be repaired by an edit
or in the app.

Confidence: confirmed from source.

Possible cover: R-FVC4K (an edit sets only the given fields) and R-WVMVV (an edit cannot unset a field) lead to this
result without mentioning a broken template. The plan `template-editor-refuses-bad-values` is about the app's editor.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.

The approval card lists Codex beside the Claude model without a warning. If the template is the one marked for quick
launch, that shortcut no longer starts anything. The refusal should name the options to add, such as
`--model default --effort default`. Dropping the choices that the new agent does not offer, and saying so in the reply,
would also do.

R-MDN9D leaves the fit of fields to application and does not accept saving a template that can never apply. R-4BFBR
refuses mixed launch kinds because "a template mixing the two could never apply". `template-keeps-other-agents-model.md`
is the same mismatch in the Templates dialog, with code of its own.
