# Remove keeps saying it is checking after a failed or negative Forget check

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

Users cannot tell a failed check from a machine that answered successfully. Both leave instructions to repeat Remove.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/l5` at `crates/gui/farhelm-gui/src/hosts/forget.rs:98`.

crates/farhelm-helm/src/hosts.rs:1971-1973 says checking now. crates/gui/farhelm-gui/src/hosts/forget.rs:91-105 discards
None and only debug logs errors, including the explicit timeout from
crates/farhelm-helm/src/environment/forget_host.rs:46-56. No completion replaces that text even for a still-waiting
user. R-0GZCQ requires concrete errors and R-A7P8K permits retry but does not exempt errors. See
hosts/forget/tests.rs:257-278 which expects unchanged refusal on 500. Replace pending line for current attempt with
failure or finished result, distinguishing reachable machine from no remaining references. Assert those outcomes in
dialog and skip mode.

Suggested bucket: other, misleading retry loop and missing diagnostics

Confidence: confirmed (source inspection only).

Possible cover: none

Proposed drop: none Scope clarification after checking GUI store CONTRACT R-8X47Y ('the caller decides what, if
anything, to show'): the store itself need not record a failure. The independently visible defect is leaving the
affirmative checking message and retry advice in place after a completed negative or failed check. R-A7P8K specifically
advises retry at the time bound, not when the recorded machine answered.
