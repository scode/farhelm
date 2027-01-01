# A finished Resume can still be described as in progress in a bulk Suspend question

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

While confirming suspension of another host, a marked sandbox can finish resuming yet still tell the user it is resuming
and to check Hosts.

## Details

Review report sessions-1/l2 on 161fe26e198ff6dd4110e594efc5d4e4d32af89e

In crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:114-116 the transient reason from environment.rs:738-749
excludes the host. Follow a mixed question with another eligible host through AskedEnv::current at 872-876 after the
sandbox connects. checked preserves the exclusion at 301 and returns its old wording at 329-334 even though eligible now
succeeds. Only the three new literal reasons turn into a changed-state message. Keep the target excluded but expire
transient lifecycle wording too. Extend the narrowing test with Resuming to Connected. This is an incomplete correction
of existing behavior.

Suggested bucket: other, misleading advice only. Confidence: confirmed by source.

Possible cover: R-KS7NC and R-G7ACS require narrowing, not stale advice.

Proposed drop: none
