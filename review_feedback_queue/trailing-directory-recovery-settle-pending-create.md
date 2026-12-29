# Directory recovery can settle a pending create despite its new blanket prohibition

Reviewed commit: cc4ae54be523ddc1042e005014d751985e7ee75b

## TLDR

The new recovery rule promises that no pending create will be marked accepted during repair, but repair can do exactly
that to preserve proof of a failed launch. Following the rule literally risks losing that proof.

## Details

Review launch-10/l10 at cc4ae54be523ddc1042e005014d751985e7ee75b

Static trace under crates/farhelm-supervisor/src/service. A keyed first launch can leave only a sentinel and no live
scope or address after a crash. While the launch folder is inaccessible, core.rs:7773–7811 cannot establish acceptance,
and core/host_handover.rs:846–853 marks the row for retry. When the folder returns, core.rs:8910–8924 calls the same
reconciliation with DirectoryRetry. For a durable Error at :8068–8073 or a sentinel newly committed as Error at
:8428–8441 it calls launch_artifacts.rs:329–356. Before removing the sentinel this calls ../store.rs:5969–5987, which
expressly updates pending reservations to created. Only other cleanup is startup-gated at core.rs:8466. Check the
no-scope generation-zero case against the unconditional “It settles no reservation” in R-S1W5K. Narrow the prohibition
to the general startup settlement pass and preserve the specific sentinel exception. The earlier concern about deleting
host evidence is refuted by launch_artifacts.rs:611–623.

Suggested bucket: other, inconsistent maintenance contract, no observed incorrect acceptance. Confidence: confirmed by
source.

Possible coverage: Additional contract and reachability evidence after tracing the existing fixture.
service/capture/INTERNALS.md:32–33 (R-50SVQ) requires preserving accepted-create evidence before cleanup.
service/core.rs:41557–41595 supplies the sentinel-only pending case and :8179–8209 derives its Error transition. Compare
those conditions with an unavailable launch folder during both startup passes. R-7NVTN concerns startup cleanup. The
blanket wording is in R-S1W5K itself.
