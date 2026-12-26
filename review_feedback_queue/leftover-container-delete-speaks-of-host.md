# A second Delete of a leftover container says a numbered host is busy

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In Settings → Containers the user deletes a container left behind by an interrupted launch. After 20 seconds the
deletion is still running. They press Delete again and read "host 14 is busy with another operation, such as a setup,
update or uninstall". The only hosts on that page are their Linux machines, so they may think Farhelm is removing one of
those. The number appears nowhere else in the app.

## Details

Bucket: `other`. It needs a slow host and misleads without doing harm.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`delete_request` in `crates/gui/farhelm-gui/src/settings/containers.rs` sends a leftover that has its own host entry to
`DELETE /api/hosts/{id}`. The first reply now says the environment is being deleted. A second attempt meets the refusal
in `provision_lock_or_busy` in `crates/farhelm-helm/src/hosts.rs`, which prints the internal host ID. The section shows
that refusal as sent (`containers.rs`, `delete`, the error arm). A leftover without a host entry goes to
`DELETE /api/container-orphans` and gets words about a container.

The busy refusal should use the container's display name instead of its internal host number.

Confidence: confirmed from source, and still so on the main branch checked while recording.

R-0Z07M specifies the route and its bound. It does not specify the busy refusal's wording.
