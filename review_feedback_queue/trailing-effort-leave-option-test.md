# Effort validation tests would pass if Leave as is became optional

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A future change could let a review page instruct the reviewer to choose an option that the page never offers, without
failing the new checks.

## Details

Review report tooling-1/l6 on 42cb7467d497583d849a96b7aedc1a45c9248644

Source review confirms this test gap. scripts/plans-landing/landing.py:1355-1359 requires leave-as-is plus at least one
change. Lines 1606-1617 render only supplied choices and instruct the reader to pick Leave as is. In
scripts/plans-landing/test-landing.py:967-973 every case missing that option also fails the type check, minimum count or
allowed-key check, all sharing the same diagnostic. The valid examples at 931-937,951-965,1393-1396 supply the option.
Removing just the mandatory-key clause would preserve every result. Include a negative case with two valid explained
change actions and no Leave as is so only that clause can refuse it.

Suggested bucket: other, maintainer regression coverage. Current production validation is correct.

Confidence: confirmed by source comparison. No execution.

Possible cover: none

Proposed drop: none
