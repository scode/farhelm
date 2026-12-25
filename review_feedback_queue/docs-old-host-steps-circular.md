# The website's steps for a very old remote host lead back to where they started

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user reinstalls Farhelm after a long break and follows 'Upgrading from older releases'. The last step says to remove
any remote host older than v0.39.0 from Hosts and add it again. Remove does not touch the machine, so the old Farhelm
goes on running there. Add host finds it, adds the host without setting anything up, and Update refuses it as too old.
The user is back where they were and has lost the host's settings, which Remove erased.

## Details

The page is `website/src/content/docs/docs/using/update-and-uninstall.md:63-66`. Adding a host with an answering
supervisor on another protocol registers it as found, without looking at its age
(`crates/farhelm-helm/src/provisioning/service.rs`, about 1336 to 1357; the test
`probe_registers_a_skewed_supervisor_for_update`). The age check is only in Update.

The full steps are in Update's refusal (`upgrade_floor_refusal`,
`crates/farhelm-helm/src/provisioning/service.rs:610-647`): stop the service on the host, remove the installation there,
and only then remove the host and add it again. The page leaves out the first two.

Verify: compare the page with that function. Fix: put the full steps with the exact stop commands on the page.

Suggested bucket: `other`, because few hosts are that old, and Update's refusal does name the missing steps.

Confidence: Confirmed from source.

Possible cover: R-KFY6N specifies the full remedy, which the page contradicts. R-RZVT2 says that Remove leaves the
machine alone. No note in `website/docs-notes.d` mentions it.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
