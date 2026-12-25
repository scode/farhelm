# Deleting a recipe does not say that launch templates use it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user deletes a recipe that no host uses. The question says nothing about launch templates. Later they launch from a
template, perhaps the one on their quick-launch shortcut, and it is refused because the recipe is unavailable. Nothing
says that the recipe was deleted. Since a recipe cannot be renamed, making a better one and deleting the old one is an
ordinary thing to do.

## Details

The question is built in `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:226-243`. It adds only
`users::warning`, which reads the hosts. A launch template stores the recipe's name. The later refusal is in
`crates/gui/farhelm-gui/src/launcher/request.rs:922-924`.

To verify, save a template that names a recipe and read the words that Delete builds for it. A fix names the templates
that use the recipe in the Delete question, as it already does for hosts.

Confidence: confirmed from source.

Suggested bucket: `other`. The user can point the template at another recipe. They were only not warned.

Possible cover: None found. R-RHA5A says only that a missing recipe makes the template's placement inapplicable.
`template-editor-saves-missing-recipe.md` is about saving a template, not about deleting a recipe.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
