# Host settings and Add host send you elsewhere for a token and lose the form

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You open a new host's settings to give it a GitHub token, or write a recipe from inside Add host, and find only None in
the list. The text says to add tokens in Settings → Credentials, but it is plain text and the dialog covers the rest of
the window. You have to close the dialog, answer the question about unsaved changes, add the token, find the place again
and retype what you had, such as an endpoint address or the whole recipe.

## Details

Host settings reads the credential catalog once, when its section is made
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:278`), and its `INTRO` (`:91`) only names Settings →
Credentials. The picker offers None and the names it has, with no line for an empty list
(`crates/gui/farhelm-gui/src/settings/named_credentials.rs:229`). Add host's Tensorlake form opens the recipe editor in
place (`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:343`), which also reads the catalog once
(`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:381`) and says "Add or replace tokens in Settings → Credentials"
(`crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:430-431`, `:448`). In Add host the other way out is
to save the recipe without the token, and then the billed sandbox lacks it.

The recipe editor inside Settings had the same one-time read. That case is fixed (the triage outcome
`recipe-editor-misses-new-credential.md`), but its fix (read again when the Recipes page is shown) does not reach these
two dialogs, because nothing there leads to Credentials and back.

Fix: put a button beside the pickers that opens Settings at Credentials over the dialog, keeps the draft, and reads the
catalog again when Settings closes. Add host already does this for a missing Tensorlake API key
(`hosts/add/tensorlake.rs:669-690`), and `crate::settings::Link` is the shared mechanism. `Catalog::read`
(`crates/gui/farhelm-gui/src/settings/named_credentials.rs:135`) keeps the chosen name.

Confidence: confirmed from source; whether a system-wide shortcut can open Settings over these dialogs was not ruled
out, but nothing on the screen offers one. Suggested bucket: `high`: it is the first-time setup path for a private
repository or an endpoint, and the product's own words lead into it. `other` is arguable, since only typed form input is
lost. Possible cover: R-CNNSD describes the picker and its pointer to Credentials and accepts nothing of this.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
