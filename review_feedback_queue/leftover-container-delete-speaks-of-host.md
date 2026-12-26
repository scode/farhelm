# Deleting a leftover container answers as if a host were being removed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In Settings, Containers the user deletes a container left behind by an interrupted launch. The Linux machine is slow.
After 20 seconds a red line says "removing the host did not finish within 20 seconds; the removal carries on, and the
hosts list will show the result". They press Delete again and read "host 14 is busy with another operation, such as a
setup, update or uninstall". The only hosts on that page are their Linux machines, so they may think Farhelm is removing
one of those. The number appears nowhere else in the app.

## Details

Bucket: `other`. It needs a slow host and misleads without doing harm.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

`delete_request` (`crates/gui/farhelm-gui/src/settings/containers.rs:719-737`) sends a leftover that has its own host
entry to `DELETE /api/hosts/{id}`. That route's reply at the bound is written for hosts
(`crates/farhelm-helm/src/hosts.rs:1583`), and a second attempt meets the refusal in `provision_lock_or_busy`
(`hosts.rs:1704-1717`), which prints the internal host id. The section shows both as sent (`containers.rs`, `delete`,
the error arm). A leftover without a host entry goes to `DELETE /api/container-orphans` and gets words about a
container.

Fix: word both replies by the kind of host, for example 'Deleting the container did not finish within 20 seconds; it
carries on', and use the host's display name instead of its number.

Confidence: confirmed from source, and still so on the main branch checked while recording.

Possible cover: R-0Z07M specifies the route and its bound, not these words. The queued
`slow-machine-deletion-reported-as-refused.md` concerns the Hosts panel's lead-in 'Couldn't remove this host' for the
same reply; its planned fix closes that question and does not change this page or the helm's words. That the message
stayed after a Refresh is fixed (the triage outcome `leftover-cleanup-message-never-clears.md`).
