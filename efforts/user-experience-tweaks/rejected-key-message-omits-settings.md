# A rejected Tensorlake key is reported without saying where to replace it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user's Tensorlake key expires. Launching a session says 'Not launched. Tensorlake rejected the API key (HTTP 401)'.
Setup adds 'run setup again to continue', and Delete sandbox adds 'remove it again to retry'. Repeating cannot work.
Nothing says that the key is saved in Settings, Tensorlake, and has to be replaced there. When no key is saved at all,
the messages do name that page.

## Details

The error's text is at `crates/farhelm-helm/src/tensorlake/api.rs:236-237`. A comment there says that callers add their
own guidance about a rejected key. The only caller that does is the Test button's route
(`crates/farhelm-helm/src/tensorlake/mod.rs:546`). Setup adds its rerun advice
(`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1238`), and deletion adds its own through `api_failure`
(`crates/farhelm-helm/src/tensorlake/hosts.rs:786-793`).

To verify, search for the uses of the `Auth` error. A fix puts 'Replace the key in Settings, Tensorlake, then try again'
into the error itself and leaves out the plain advice to retry.

Confidence: confirmed from source.

Suggested bucket: `other`. The cause is named, and a user may work out where the key is.

Possible cover: None found. The plan `replaced-key-keeps-sandboxes` makes setup leave out its rerun advice where an
error names its own next step, but this error names none.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
