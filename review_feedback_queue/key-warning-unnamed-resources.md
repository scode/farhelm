# The key-save summary allows a warning that names none of the affected entries

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A generic warning could leave the user unable to tell which billed resources a replacement key might not reach.

## Details

### Source from `key-storage/f3`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `CONTRACT/tensorlake-hosts.md:155-157`

R-QAZZH requires asking but only CONTRACT/tensorlake-hosts.md:653-655 requires naming the entries. With one inaccessible
sandbox and one inaccessible snapshot a yes/no question that names neither satisfies the summary but violates the detail
and spec-lore/HISTORY.md:81-85. Require naming every unconfirmed entry in the summary.
crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:647-674 passes the checked list today.

Suggested bucket: other, spec coverage only. Confidence: confirmed by source.

Possible cover: key-ui/l3 concerns changes to that list after the check, sandbox-keys/f2 concerns no-op checks

Proposed drop: none
