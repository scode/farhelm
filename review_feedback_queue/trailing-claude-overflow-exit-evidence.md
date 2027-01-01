# Claude overflow test loses peer exit evidence when initial output falls short

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A failed test setup can look like a slow host, leaving maintainers without the reason the wait failed.

## Details

Review report adoption-1/l2 on 45982b47c545c6144d9736f4b10bd455d70e9cf1

Source inspection only. crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:14613-14627 discards dd diagnostics
and exits on failure. The wait at 16633-16649 discards child_exit from each Info and reports only byte counts on
timeout. The liveness and gap assertions at 14626-14627 are unreachable on that path. Compare with the supplied
checklist's timeout requirement. Keep the last Info in the shared wait, report child_exit and tail_start versus
checkpoint_offset and fail early on premature exit here.

Suggested bucket: other, test diagnostics only. Confidence: confirmed.

Possible cover: none

Proposed drop: none
