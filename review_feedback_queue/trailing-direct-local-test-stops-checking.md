# The direct-local test stops checking for SSH before rediscovery and the live update

Reviewed commit: de5b4884fd265709f9fcda393bdd731ef7c521a6

## TLDR

On a runner with working SSH to localhost, an accidental SSH call during a local update can go unnoticed.

## Details

Review hosts-5/f1 at de5b4884fd265709f9fcda393bdd731ef7c521a6 (retains a pre-existing test gap in the moved case)

crates/farhelm/tests/provisioning_real.rs:1386-1394 promises direct execution without SSH. The route assertion at 972
and the sole inspection of the recording launcher at 1023-1033 cover only the initial installation. Rediscovery starts
at 1041 and Update of the running supervisor at 1112-1139. The launcher still records backend spawns (lines 186-199 and
crates/farhelm-helm/src/provisioning/backend.rs:1432,2031,2174) but no later check reads them. Trace a successful extra
SSH probe after the initial check: session and file assertions do not depend on the recorded program list. Check the
full list after both runs or make the local recording launcher reject SSH at spawn time. This concerns test coverage,
not an observed SSH call.

Suggested bucket: other, maintainer tests only. Confidence: confirmed from source.

Possible coverage: none.
