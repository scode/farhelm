# Shared sign-in summary omits how long automatic Update must yield after a failed Uninstall

Reviewed commit: a5af364d505e0fd78d1dd30161857047eabe57eb

## TLDR

The short rule allows resuming automatic updates as soon as the manual run finishes, even when that could put back a
partially removed installation.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/f4` at `crates/farhelm-helm/src/provisioning/INTERNALS.md:99–100,433–438`.

Source only. R-RTNHX says the automatic run yields and gives the explicit caller first use. Dropping the reservation at
completion and allowing a fresh scan meets that statement but violates the changed detail after a failed Uninstall.
State the normal wait and the R-39HEM exception in this summary as the product handoff summary already does. Compare
tests/automatic_sign_in.rs:1125–1178.

Suggested bucket: other, spec summary only.

Confidence: confirmed.

Possible cover: R-39HEM independently specifies the exclusion. The implementation already follows it.

Proposed drop: none.
