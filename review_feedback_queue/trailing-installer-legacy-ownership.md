# The edited ownership rule still describes a legacy migration that the installer always refuses

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The installer spec tells maintainers that quitting Farhelm allows an old installation to be migrated. It actually
requires removal first.

## Details

Review report update-1/l7 on fea369176d0e85578eaca01438142ef4e992293f

This sentence predates the commit and survives the rewrite of R-79F3Y at packaging/installer/INTERNALS.md:25-32.
scripts/install.sh:1278-1284 recognizes both legacy shapes but
crates/farhelm-supervisor/src/installation/install.rs:400,649-656 refuses both before the rebuild at 411-423, even with
the app quit. Compare SHARED/updater-installer.md R-F6CA5 and scripts/test-install-sh.sh:1464-1481. Describe recognition
for the floor refusal and refer to R-DPG2Z instead of saying the move is done with Farhelm quit. No change to the floor.

Suggested bucket: other because a contradiction in an edited rule, inherited from the base. Confidence: confirmed by
source.

Possible cover: R-F6CA5 establishes the refusal

Proposed drop: none
