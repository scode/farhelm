# Setup rerun discards a successful first lookup when a second lookup cannot find the sandbox

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If a sandbox disappears between two checks during setup, Farhelm can tell the user to change a working key and ask to
forget the sandbox instead of cleaning up its snapshots.

## Details

Independent check. FILTER.md:138-157 requires an upgrade. A replacement key reaching the same project also suffices.
Tensorlake/key_check.rs:134-149 records only the previously saved key for unknown entries.
Provisioning/tensorlake_add.rs:1474-1482 discards the successful replacement-key lookup, and tensorlake/reach.rs:185-199
judges the subsequent absence against the old fingerprint. The timing condition alone is insufficient.

### Source from `key-storage/l10`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1479-1482`

Relative to crates/farhelm-helm/src/. Start with a host upgraded with an ID and no known key (store.rs:6375-6380),
without a successful status check. Setup holds the actor (provisioning/tensorlake_add.rs:1233-1255). A successful lookup
by ID at 1474-1482 is reduced to a boolean. The ordinary path at 1572-1576,1993-2018 reloads the binding.
tensorlake/hosts.rs:677-680,757-766 stores a fingerprint only if the second lookup succeeds. If the same key now sees
404, tensorlake/reach.rs:185-199 treats it as unconfirmed. Delete similarly stops at tensorlake/hosts.rs:1035-1042
before the snapshot sweep. R-A9HEB in tensorlake/CONTRACT.md:178-181,331-337 requires remembering the first answer. On a
matching saved ID record that answer before proceeding, as tensorlake/hosts.rs:874-895 does. Keep pending name-only
creates separate. Confirmed entry path for an unfinished upgraded installation with an ID and no prepared facts. If
earlier status was unanswered, crates/gui/farhelm-gui/src/hosts/offers.rs:594-605 offers rerun,
provisioning/service.rs:4017-4026 permits Unreachable and provisioning/tensorlake_add.rs:890-923 uses the saved binding.
A second lookup failure leaves the actor held at 1287-1314 and tensorlake/hosts.rs:263-277 supplies the wrong remedy.

Suggested bucket: other, depends on a narrow timing window with a previously unknown key. Confidence: confirmed from
source, no live observation.

Possible cover: sandbox-keys/l8 has the same obligation on Suspend and Resume but a separate caller. Consider fixing
together.

Proposed drop: none
