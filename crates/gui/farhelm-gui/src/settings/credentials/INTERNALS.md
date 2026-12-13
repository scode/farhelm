# Settings credentials: internals

Rules for changing the credential editor's save, delete and live catalog refresh lifecycle.

## Summary

- R-PEX44: A credential editor stays until the helm answers its accepted Save or Delete; Back and Cancel are unavailable
  meanwhile.
- R-0SXH8: Closing Settings waits for a credential Delete still out; a Delete that outlives the dialog finishes without
  its view, and a late reply changes no retired view state.
- R-FJKDA: Each credential catalog read refreshes an open editor's use metadata (the recipes and SSH hosts using it)
  without replacing its unsaved secret.

## Rules

### R-PEX44: A credential editor waits for its answer

A credential editor waits for the helm's answer to its accepted save or Delete
(`crates/gui/farhelm-gui/src/settings/credentials.rs`). Back and Cancel are unavailable until the helm answers.

Why: So the reply always reaches the editor that sent it.

enforced_by: test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::back_and_cancel_wait_for_a_save_or_delete

### R-0SXH8: A credential Delete outlives the dialog

A close of the Settings dialog waits for a credential Delete that is still out. A Delete that outlives the dialog (its
window closing) finishes without its view, and its late reply touches no state of the closed view.

enforced_by: test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_close_waits_for_a_credential_delete

### R-FJKDA: A catalog read refreshes an open editor without its secret

Beyond R-CQFT2: Each catalog read's answer refreshes an open credential editor's use metadata (which recipes and which
ordinary SSH hosts use it) without touching its unsaved secret draft. The helm pushes neither credentials nor recipes
over the UI channel, and a host push does not carry the catalog's use lists, so a change made elsewhere (a recipe or a
host choosing the credential) while the section stays shown arrives with the next read.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::an_open_editor_follows_a_fresh_read_and_keeps_its_secret
