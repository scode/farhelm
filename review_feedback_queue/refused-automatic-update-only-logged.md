# When Farhelm refuses to update a host by itself, only its log says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm updates remote hosts by itself by default. When it decides before starting that a host cannot be updated, for
example because the installed version is too old or a check failed, it writes the reason to its log and stops trying.
The host keeps its ordinary update reminder. The user waits for an update that is not coming. For a host that must be
updated, its sessions stay out of reach meanwhile. The same silence can follow a sign-in question that the user answered
for this very update.

## Details

`refused()` in `crates/farhelm-helm/src/provisioning/automatic.rs:401-419` only calls `tracing::warn!` and records
`Attempted(incarnation)`. The scan (219 to 308) then skips the host until its connection changes or Farhelm restarts. No
run exists, so `HostWarning::follow` in `crates/gui/farhelm-gui/src/hosts/status.rs` has nothing to warn about and the
attention row is the same as for a host that was never tried.

Pressing Update by hand repeats the check and shows the reason, but nothing suggests that the user has to.

Verify: read `refused()` and follow what reaches the pushed host view. Fix: push the last refusal with the host and show
it on the row or its hover, for example 'Farhelm couldn't update this host by itself: <reason>'.

Suggested bucket: `high`, because it happens under the default setting, and for a host that needs the update every
session there stays unreachable while the user waits.

Confidence: Confirmed from source. How often such refusals happen is not established.

Possible cover: R-ZXJSR says 'A planning refusal starts no run: the helm logs the reason' and that 'a manual Update from
the host menu can show the refusal'. R-6WP69 says there is no separate automatic failure surface. Both specify this
without a reason, and R-0GZCQ asks that failed operations surface.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
