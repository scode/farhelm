# A completed Claude checkout cannot replay its REST result after consent is disabled

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A client retrying after a lost reply can be told to enable Claude even when its session already exists and nothing needs
starting.

## Details

Review report launch-1/l5 on 181c18e1fa24a35425e53e3208daa1de0a754f12

Source inspection confirms the REST path. crates/farhelm-helm/src/sessions.rs:1918,2109-2136 forwards the keyed request.
Lines 3019-3025 require both current switches before lines 3036-3042 can return the settled session.
CONTRACT/checkouts.md:86-87,250-253,1119-1128 (R-M0BRM, R-QE606, R-RAZTM) and
crates/farhelm-helm/src/sessions/CONTRACT.md:517-525 (R-58387) allow preventing a start but require reconciling an
accepted result after configuration changes. Compare sessions_tests.rs:17604-17650 (recorded result before mutable
settings, different harness) and agent_requests.rs:2465-2485 (inspection before recovery). Inspect the existing result
without launching first, and keep the policy gate for all launch-capable retries. Check the recorded-key branch with
Claude and a subsequently disabled switch.

Revision after checking the read-only interface and decision history. crates/farhelm-helm/src/client.rs:3686-3709
exposes inspection. crates/farhelm-supervisor/src/service/core.rs:10627-10651 validates the original identity and
returns Created or Failed without recovery. The policy gate masks either outcome. The REST route at
sessions.rs:1959-1973 supports this directly.

Suggested bucket: other, failed result recovery on the keyed REST interface. The GUI sends no key and agent checkout
recovery has a separate inspection path. Confidence: confirmed by source, no execution.

Possible cover: spec-lore/HISTORY.md:114-119 says “A retry keeps the accepted checkout configuration but still needs
both switches.” That broader wording is in the context of launching or resuming. The live R-M0BRM and R-Q301Y
(CONTRACT/launch-agent-options.md:191-193) limit this exception to a start or a retry capable of starting. R-MGFDA
requires policy before launch including retries, but does not require it to read an already completed result.

Proposed drop: none
