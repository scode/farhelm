# Saving a template under a name a sandbox template uses never says that the name is taken

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user tells an agent to save the current setup as a template called "dev". A template of that name already exists and
starts a sandbox. The agent is told to manage recipe templates in the app. Nobody asked for one. The agent's template
list does not show the existing template, so nothing explains the refusal, and the working step, another name, is never
mentioned.

## Details

`write_template_for_agent` calls `find_template` before its own refusal "a template named … already exists"
(`crates/farhelm-helm/src/agent_requests.rs:3511-3524`). `find_template` (about 4057-4081) returns
`recipe_template_refusal` for any stored template that targets a recipe, also when the request is a create.
`template_listing` leaves the same templates out.

Fix: on a create, answer that the name is taken by a template that starts a sandbox or container, and to choose another
name.

Suggested bucket: `other`, because another name works once the cause is understood.

Confidence: confirmed from source.

Possible cover: R-CPHK4 (`CONTRACT/agent-cli-environments.md`) refuses template verbs that name a recipe template. It
does not accept a misleading reason for a new ordinary one.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
