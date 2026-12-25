# The agents' template list silently leaves out templates that start a sandbox or container

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user saves a launch template that starts a sandbox or container and tells an agent to start a session with it. The
agent lists the templates, as its manual says to, and does not find it. Nothing says that anything was left out, so the
agent reports that there is no such template, or picks a similar one. The user can see the template in the app, and
launching it by its exact name would have worked.

## Details

`template_listing` (`crates/farhelm-helm/src/agent_requests.rs:4135-4160`) drops every template with a launch target
(line 4142), and the reply carries no count or flag. The table prints the rows it gets, or only its header when all
templates are of this kind (`crates/farhelm/src/render.rs`, the `Templates` arm). The truncation notice covers sessions
only.

Several texts send the caller to this list as if it were complete: the command's help ("List the launch templates the
helm holds"), the manual ("`--template NAME` applies a launch template by its exact name (templates lists them)",
`crates/farhelm/src/agent_instructions.rs:207`) and the refusal of an unknown name ("farhelm agent templates lists
them", `crates/farhelm-helm/src/agent_launch.rs:220`). The manual says elsewhere that a recipe template can be launched,
but not that the list omits it.

Recipes have the same gap: `create --recipe NAME` is offered, and no command shows the names.

Fix: list these templates by name, marked as creating a new sandbox or container. The smaller fix reports how many were
left out, on stderr and in the JSON, and says so in the help, the manual and the refusal. The first needs a change to
R-CPHK4.

Suggested bucket: `other`, because the user can give the exact name, but a wrong "it does not exist" is likely when they
do not.

Confidence: confirmed from source for the omission and the texts. How an agent words its answer is an expectation.

Possible cover: R-CPHK4 (`CONTRACT/agent-cli-environments.md`) says that agents cannot list recipe templates, and
R-EZRYD repeats it. Neither gives a reason or accepts that the omission goes unmentioned.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
