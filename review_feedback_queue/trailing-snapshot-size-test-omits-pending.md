# The snapshot size test omits both pending IDs it claims to budget

Reviewed commit: e7a81f736a0924fe5b63effa16f9b2b310940eee

## TLDR

The snapshot test can pass without testing the space needed for a newer model and effort alongside an unconfirmed
attempt. No runtime failure established.

## Details

Review codex-15/l5 at e7a81f736a0924fe5b63effa16f9b2b310940eee

In crates/farhelm-supervisor/src/direct_agent/transcript.rs:3685-3691 every option has pending: None and category Other.
Lines 3804-3814 set selection_phase and unverified, but the phase contains neither pending ID. Compare
codex/settings.rs:866-889,903-917 and R-MG4R6. The size assertions at transcript.rs:3831-3851 cannot detect a regression
specific to encoding both pending IDs with an attempt. The separate test at 1998-2029 uses synthetic fit predicates
rather than an encoded snapshot. Give the first two options Model and Effort categories and maximum-length pending IDs,
check that premise before fitting, and retain the existing bound and non-displacement assertions. R-ZE9PQ permits losing
the selection if the options themselves must be cut.

Suggested bucket: other, a test coverage gap only. Confidence: confirmed by source.

Possible coverage: none
