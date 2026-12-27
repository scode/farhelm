# The GUI’s direct dependency on the patched test bridge is absent from its module manifest

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

A change to the vendored bridge contract can skip review of the desktop startup code that uses it. No runtime failure
established.

## Details

The reviewer traced this behavior to an earlier change, 90ee3215ad61dcd3bde6f1d224500cb89ecc5c71. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 90ee3215ad61dcd3bde6f1d224500cb89ecc5c71. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `dependencies-1/l2` at `crates/gui/farhelm-gui/CONTRACT.md:3`.

Commit `90ee3215ad61dcd3bde6f1d224500cb89ecc5c71` (initial GUI manifest already lacks the edge, verified in history).
Reviewed 4807269dc35b24926d0978906709890a7981b099 rewires this dependency. Record only.

crates/gui/farhelm-gui/Cargo.toml:42-43 consumes the patched GPUI and optional bridge, called at
crates/gui/farhelm-gui/src/bootstrap.rs:466-472. vendor/CONTRACT.md:2,9-12 owns both. Only the ancestor
crates/gui/CONTRACT.md:3 lists vendor for this chain. scripts/spec-for:2246-2261,2357-2369 reads the owner's direct
dependencies, without inheriting the ancestor's list. Route the GUI Cargo.toml alone and inspect the absent vendor edge.
Add vendor to the GUI module's depends. The combined review happens to include vendor via crates/farhelm.

Suggested bucket: other, routing only, vendor currently has no exported rules.

Confidence: confirmed by source.

Possible cover: ancestor declaration does not route through to this module.

Proposed drop: none.
