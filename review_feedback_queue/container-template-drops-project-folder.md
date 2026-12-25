# Combining a project template with a container template silently starts without the project

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps one template for a project, with its folder and agent, and one that runs in a new container. They combine
the two in a template sequence. With the container template first, the pair is refused, because a new container starts
in its own home folder. With the project first, it is accepted: the session starts without showing a form, and the agent
works in the container's home folder without the project. Nothing says that the folder was left out. A sandbox may ask
before it starts, but its question names the recipe and not the folder.

## Details

`apply_template` sets the folder to `~` whenever a template chooses a new environment and the destination is not a
repository, even if an earlier template in the same batch set the folder
(`crates/farhelm-proto/src/launcher.rs:1342-1344`). The check below it (`:1348-1357`) refuses only a folder that arrives
later. The window's own replay does the same (`place_on`, `crates/gui/farhelm-gui/src/launcher/draft.rs:1534`) and
returns no message. Containers never ask before they start (module docs of
`crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs`). With New open, a typed folder also becomes `~`, but
there the changed field is visible. `farhelm agent create` with the same templates behaves the same way, although its
approval card shows the folder.

Fix: refuse the pair in both orders when a template in the batch set the folder, or open New with a message that the
folder does not exist in a new container and that a GitHub repository can be used instead. Verify both orders of a
two-template sequence. The test `recipe_template_placement_is_exclusive_and_never_reuses_an_old_folder` pins the reset
for a folder that was already in the launcher, which can stay.

Confidence: confirmed from source, not run. Suggested bucket: other; it needs this particular pair, and nothing is lost,
but the agent works in the wrong place. Possible cover: R-43XN2 makes a recipe together with another folder
inapplicable, which argues for refusing both orders. R-GGHZ4 lets a later template win where both set the same field,
and does not say that dropping the folder is accepted. `template-editor-saves-folder-with-new-environment.md` is about
one template that holds both.

Source: the whole-product user-experience review of the commit above; source analysis only.
