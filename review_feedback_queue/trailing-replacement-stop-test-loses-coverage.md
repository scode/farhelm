# The replacement Stop test loses coverage of continuing to a healthy sibling after a close fails

Reviewed commit: 2c9f01ac89f8016e58154b4cb81546271c4780c2

## TLDR

The tests could miss a regression where one tab that cannot close leaves other tabs running after Stop.

## Details

Review terminal-3/l5 at 2c9f01ac89f8016e58154b4cb81546271c4780c2

Static test review. The removed restart test required a refusal notice and the healthy sibling to be gone in the same
Stop. crates/farhelm/tests/e2e/host_tabs.rs:1178-1208 now requires both closes to succeed, and 1964-2030 checks a single
failed cleanup. Neither would detect an early break after the first failure in
crates/farhelm-supervisor/src/service/core.rs:16386-96. The loop itself still continues as required by R-R9KTJ. Retain
the successful frozen case and cover an actual refusal first in close order, checking the notice and later sibling
cleanup together.

Suggested bucket: other, lost regression coverage only. Confidence: confirmed from source for these tests.

Possible coverage: none
