# Endpoint port guidance omits the five-digit limit for valid numbers with leading zeros

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A user can enter a port within the requested range and still get an instruction to use that same range.

## Details

Review report credentials-1/f1 on ef751a69f31a1f18d260638098614873d7a9b6b1

crates/farhelm-proto/src/recipes.rs:882-890 rejects more than five digits before comparing the value. The new message
only mentions the numeric range. The changed endpoint_urls_and_credential_names_are_checked test in
crates/farhelm-proto/src/tensorlake/recipes_tests.rs:539-543 (precise test citation) explicitly expects this message for
a zero-padded six-digit spelling of 1. The shared validator reaches both recipe and host forms through
crates/farhelm-proto/src/credentials.rs:118. Keep the grammar and mention at most five digits in the refusal and test
(R-0GZCQ).

Suggested bucket: other, narrow diagnostic defect. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
