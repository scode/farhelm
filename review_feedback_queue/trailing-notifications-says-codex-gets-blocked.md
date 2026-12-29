# Notifications says Codex (Farhelm) gets the blocked-agent instruction even when Farhelm omits it

Reviewed commit: ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f

## TLDR

Users relying on a notification can leave a session unattended without knowing the agent was never asked to report a
wait.

## Details

Review codex-13/l5 at ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f

Adding CodexDirect to BUILT_INS (crates/farhelm-proto/src/launch.rs:144-149) includes it via lib.rs:2396-2405 in the
unconditional “Farhelm tells” statement (ntfy.rs:410-420,1260). Compare
crates/farhelm-supervisor/src/direct_agent/codex/policy.rs:128-145,333-339 and open.rs:73-74. A disabled project layer
with no explicit untrusted choice suppresses the entire instruction. R-ANJE2 and R-WZ1M0 require conditional delivery.
Keep the agent listed but qualify the help about when the instruction can be added and when Restart takes effect.

Suggested bucket: other, misleading Settings guidance. The omission itself is intentional. Confidence: confirmed by
source only.

Possible coverage: none
