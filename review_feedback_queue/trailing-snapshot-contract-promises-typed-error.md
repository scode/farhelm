# Snapshot contract still promises a typed error for inputs the revised reader rules say restore successfully

Reviewed commit: f92f31f154a1688b6a0a475e9555432defbd95cb

## TLDR

The rules give conflicting answers about whether an unusual saved screen should reopen or show as unavailable.

## Details

Review hosts-3/f1 at f92f31f154a1688b6a0a475e9555432defbd95cb

crates/farhelm-terminal-emulator/INTERNALS.md:71-80 (R-2YXHK) explicitly calls a fixup within the version limits but
impossible from live output a corrupt or forged blob that restores instead of returning a typed error.
crates/farhelm-terminal-emulator/CONTRACT.md R-4QTDA still says a corrupt or forged blob costs a typed error and its
detail at 222-227 gives no qualification. Compare the version 1 reading rules in src/snapshot/v1/mod.rs:81-97. Scope the
error promise to violations the version checks and preserve the separate no-panic and resource limits for all inputs. No
runtime failure inferred.

Suggested bucket: other, inconsistent maintenance guidance. Confidence: confirmed by the two texts.

Possible coverage: R-765KA allows narrow exceptions to general product statements, but this is the module contract and
its own internal rule explicitly contradicts it.
