# A failed download during an update says that 'add host needs farhelm's release assets'

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Update on a train, or an automatic update runs behind a proxy. The host's row says 'add host needs
farhelm's v1.2.3 release assets from ..., and this machine could not reach it'. They were not adding a host. In a list
of hosts 'this machine' can be read as the remote one, while the connection that failed is the user's own. The sentence
also says 'could not reach' when the download broke off halfway.

## Details

`unreachable()` (`crates/farhelm-helm/src/provisioning/release_payloads.rs:576-585`) has one sentence for every failed
connection and every transfer that breaks off. Setup and Update both use it through `prepare_payloads`, and so does the
preparation of sandbox snapshots. Tests in the same file pin the words (about 2258).

Verify: read the callers. Fix: neutral words such as 'Farhelm on this computer could not download its v1.2.3 program for
the host from ...', and a separate sentence for a download that broke off.

Suggested bucket: `other`, because the address and the underlying error are there, so most users can work it out.

Confidence: Confirmed from source.

Possible cover: No rule or record was found that covers it. `release-download-shows-no-progress.md` is about the wait
and not the failure.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
