# Refusals for a busy host call it "host 3", a number the app never shows

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user removes a host while Farhelm is updating it and reads "host 2 is busy with another operation". Or they confirm
an uninstall after an automatic update has started and read "host 3 already has a provisioning operation in flight".
Their hosts are called build-box and gpu-1. The number looks like a place in the list and may point them at the wrong
host, and the second message does not say what is running or what to do.

## Details

The first text is in `provision_lock_or_busy` (`crates/farhelm-helm/src/hosts.rs:1704-1716`), which prints the database
id. The second is `ProvisioningRequestError::Busy` (`crates/farhelm-helm/src/provisioning/http.rs:30`). It reaches the
user when a confirmed uninstall cannot claim the host (`crates/farhelm-helm/src/provisioning/service.rs:2755-2769`). The
app shows both unchanged, and `crates/gui/farhelm-gui/src/hosts/remove/tests.rs` pins "host 2 is busy".

Its neighbour "the provisioning plan is unknown or has already been used; probe again"
(`crates/farhelm-helm/src/provisioning/http.rs:28`) has a similar problem: the app has no action called probe.

Another refusal for the same situation already does it well: "this host is busy with another operation; once it
finishes, choose Update again". Fix: use that form in both places, and say in the second that Farhelm is setting up,
updating or uninstalling the host.

Bucket: `other`. The dialog's title names the host, so the number confuses more than it blocks.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: none found.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
