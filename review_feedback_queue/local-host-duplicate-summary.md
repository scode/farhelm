# Add’s duplicate-check summary misses the unaliased local host before SSH

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the Add summary could let a name collision reach SSH before telling the user it cannot be registered.

## Details

### Source from `ssh/f2`

Change under review: 5454151dd6e86056cf973fcc3cb708b994539b86

Location: `crates/farhelm-helm/src/provisioning/CONTRACT.md:303`

crates/farhelm-helm/src/provisioning/CONTRACT.md:303-304 R-NDRWS lists other aliases but omits the local derived name
required at all three checks at :685-690. With the local host unaliased, an unnamed Add of “this machine” matches
neither an SSH destination nor an explicit alias. See store.rs:3011-3023,26014-26031 and manager/CONTRACT.md:67-69
R-4V6T5. Include that case in the summary. Current storage code handles it.

Suggested bucket: other, spec only. Confidence: confirmed by text.

Possible cover: none

Proposed drop: none
