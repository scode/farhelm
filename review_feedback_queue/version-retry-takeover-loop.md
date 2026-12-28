# A version-only retry can send the user back to Take Over indefinitely while hiding the failed SSH command

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A version-only retry can send the user back to Take Over indefinitely while hiding the failed SSH command

## Details

### Source from `host-status/l6`

Change under review: f6995163e3ae864d40f9cdf8c1bad102a835fed6

Location: `crates/farhelm-helm/src/manager.rs:6532`

Confirmed for the matching wrapper case already described at manager.rs:9405-9414, with another helm managing the host.
A probe receives an ownership refusal even at matching protocol (farhelm-supervisor/src/service/connection.rs:2365-2371,
farhelm-helm/src/client.rs:1870-1882). manager.rs:6532-6565 publishes OwnedElsewhere via 5383-5408 instead of restoring
the status-2 command at 6632. Take Over arms the next dial at 3836-3851, but that dial fails before hello and the retry
deliberately excludes approval at 6442-6448. This repeats while the wrapper refuses the flag. No takeover actually
occurs on the probe. Check the matching-protocol refusal branch against R-6E396 and restore the original command failure
there too, keeping the skew path distinct. Synthesis confirms the visible action at
crates/gui/farhelm-gui/src/hosts/remedies.rs:71-86 and menu.rs:408-421 and the explicit nudge at manager.rs:1376-1396.
This differs from host-connection/l2 because the installation and owner remain unchanged.

Suggested bucket: other, diagnostic or test accuracy in a narrow case. Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
