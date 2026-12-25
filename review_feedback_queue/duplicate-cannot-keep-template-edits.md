# Edits to a template cannot be kept as a second template

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens a template, changes the model and rewrites the prompt, and then decides this should be a second template.
They press Duplicate, whose help says "Create an unsaved copy of this template". A question asks "Save these changes
before leaving?".

Save writes the changes over the original and then copies that, so both templates are the new version. Discard copies
the old version and the edits are gone. Changing the name and saving does not help, since that renames the original. The
only way is to note the edits, discard, duplicate, and enter them again. The question does not say which version the
copy will hold.

## Details

Confidence: confirmed from source.

`duplicate` (`crates/gui/farhelm-gui/src/templates/editor.rs:362-382`) copies the saved template, "never its unsaved
edits". The dialog asks the same question, with the same help, for every way of leaving
(`crates/gui/farhelm-gui/src/templates/dialog.rs:590-690`). A changed name makes Save a rename, whose last step deletes
the old name. The test `duplicate_opens_an_unsaved_copy_of_the_saved_template` in `templates/editor_tests.rs` pins the
discard case.

Fix: let Duplicate carry the edits into the new unsaved copy and leave the original alone. That loses nothing and needs
no question. If the question stays, it needs an answer that does this.

Bucket: `other`. The question gives the user a chance to stop, and the edits can be entered again.

Coverage: `R-F39RC` specifies an unsaved copy and its name, and `R-W310D` the answers of the question. Neither says that
edits are left out, or accepts it.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
