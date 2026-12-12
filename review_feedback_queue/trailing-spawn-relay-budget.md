# Relay rule understates the checks and byte budget for spawn

Reviewed commit: b6913e8adcae70703f332af438f55d705cdc6c78

## TLDR

The stated limit for starting a child session omits the space its parent reference consumes.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `retire/r8`, log line 27, reviewed `b6913e8adcae70703f332af438f55d705cdc6c78`.

Location — `crates/SHARED/agent-relay.md:96-101,484-500`

TLDR: A spawn can be refused by the supervisor even if the launch flags fit the stated 64 KiB limit, because the parent
reference shares the same allowance.

Details: R-MT5QX describes bounds on flags, host and template names plus inheritance checks.

R-N51DP calls the aggregate “the flags’ JSON”. But crates/farhelm-supervisor/src/service/handlers.rs:3893-3916 rejects a
host on spawn, validates the separate conversation, and sums encoded edits and raw parent length before checking the cap
at 4123-28. The public --parent is distinct from launch flags in crates/farhelm/src/agent/CONTRACT.md:72 and the wire
carries it separately in crates/farhelm-proto/src/lib.rs:2730-31. Clarify the two summaries and detail about the
aggregate and the pre-relay checks.

Bucket other, confidence confirmed from source. Caveats: no runtime regression, the earlier rule was also incomplete,
and the 64 KiB flags bound remains necessary.

possible_cover: none. proposed_drop: no. Basis: changed contract must describe the actual boundary,
.agents/spec-compliance-review.md, Checks beyond the verdicts. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61
preserves this as a pre-existing discrepancy in the edited contract. handlers.rs:3893-3916,4130-4137 also checks the
intent key separately. The host cap remains separate and R-MT5QX is correct that launch eligibility belongs to the helm.
R-N51DP:499-500 says “for an agent create, the flags' JSON” whereas spawn placement is separate from flags per
CONTRACT/agent-cli-launch.md:298 and proto lib.rs:2725-2745. The later protocol bump to 100 at lib.rs:275,6601-6602
affects direct agents, leaving this limit unchanged. No issue established in the Cursor refusal itself.
