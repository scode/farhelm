# A template that sets an agent and a model clears the chosen effort without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has chosen an effort in New and applies a template that names another agent and a model. The new agent does not
offer that effort, so it goes back to Default. Picking the agent by hand would show "Cleared effort because this agent
doesn't support it." The template shows nothing, and the session runs at the default effort. The message that the
permission mode was switched to the agent's default is lost the same way. A template that names only the agent does show
the message.

## Details

`replay` in `crates/gui/farhelm-gui/src/templates/apply.rs` runs the agent choice first and stores its message
(`:537-541`). The model edit that follows stores its own notice over it (`:594`), which is usually none, and a template
that sets the default model clears the message outright (`:601`). Only an effort typed for a custom agent is protected
(`cleared_custom_effort`). By hand the user reads the first message before making the second choice; a template does
both in one step.

A switch to a more dangerous permission still raises the red banner, so that part is not silent.

Fix: join the messages of one template's steps and drop only what a later step made untrue. Verify with a unit test in
`apply_tests.rs`: a draft with an effort the new agent lacks, and a template with that agent and one of its models.

Confidence: confirmed from source, not run. Suggested bucket: other, because the effort control does show Default.
Possible cover: R-DSP39 and R-8RFZD specify that incompatible choices are cleared as they are by hand; neither says this
may go unsaid. The case where a whole batch launches without showing the form is a separate item
(`stacked-template-drops-choice-unsaid.md`).

Source: the whole-product user-experience review of the commit above; source analysis only.
