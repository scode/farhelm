# A stray space in the container image or user field breaks the recipe later

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user pastes an image name with a trailing space into a container recipe and saves. The save succeeds. Minutes later a
launch fails with an error from Podman or about the user, and the space cannot be seen in the form. The same slip in the
Tensorlake image field does no harm, because Farhelm removes the space there.

## Details

Bucket: `other`. The user recovers by retyping the field, once they see what is wrong.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`recipe_base` (`crates/gui/farhelm-gui/src/settings/recipes/draft.rs:216-234`) trims the Tensorlake image and snapshot
and sends the container reference and user as typed. Its comment says that the helm judges those whole. The helm's
judgement, `check_recipe` (`crates/farhelm-proto/src/recipes.rs:950-959`), refuses only an empty value or a NUL
character. A field that holds only spaces is therefore accepted too.

Fix: trim both fields in the draft as their neighbors are, or have `check_recipe` refuse surrounding blanks with a
sentence that names the field.

Confidence: likely. That the spaces are saved and passed on is confirmed from source, also on the main branch checked
while recording. That Podman refuses such a reference and getent such a name was not run.

Possible cover: none. A code comment says the literal spelling is kept, but no rule accepts the consequence.
