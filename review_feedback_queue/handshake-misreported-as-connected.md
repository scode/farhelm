# Credentials and Tunnels can report a first connection even when setup failed before Connected

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If the connection drops just after the first handshake, both settings pages say the host connected even though it never
became usable.

## Details

### Source from `hosts/l4`

Change under review: 40bd429260ed3d589074feb52c7ecc9bfab56156

Location: `crates/gui/farhelm-gui/src/hosts/settings.rs:170`

crates/farhelm-helm/src/manager.rs:6730-6743 records the first ID before the browser forwarding acknowledgement at
6012-6045. A lost reply returns a failed attempt, published at 5479 onward. crates/farhelm-helm/src/hosts.rs:293-304,362
exposes the stored ID independently. In crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:497-498,912-923 and
tunnels.rs:67,385-391 the ID alone selects FIRST_CONTACT. The tests simulate the ID push without checking connection
success. Say Farhelm learned the host ID while settings were open, and cover a first ID pushed with Unreachable.

Suggested bucket: other, misleading status only. The save remains frozen.

Confidence: confirmed (source only)

Possible cover: none

Proposed drop: none
