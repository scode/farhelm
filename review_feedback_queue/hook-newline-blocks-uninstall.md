# A hook symlink resolving to a path with a newline now prevents remote uninstall

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Farhelm can refuse to uninstall a host because of a hook file it only needs to list.

## Details

### Source from `uninstall/f3`

Change under review: 94cefe745f8470ce946f536d68330fd5f44e3285

Location: `crates/farhelm-helm/src/provisioning/service.rs:2806-2829`

A standard Grok hook symlink with an existing target whose name contains a newline joins the full inspection.
crates/farhelm-helm/src/provisioning/backend.rs:3775-3782,4098-4110 resolves it and exits the whole script. Splitting
hooks off at service.rs:2832 comes too late, contrary to the intention at 2806-2808. Use a separate hook inspection that
tolerates unusual names without relaxing checks for removal targets and ensure any kept-path containment checks use
lossless fields.

Suggested bucket: other, unusual filesystem layout. Confidence: confirmed by source.

Possible cover: R-D9RM5

Proposed drop: none
