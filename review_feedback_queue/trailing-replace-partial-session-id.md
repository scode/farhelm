# Partial Replace can still print a session ID inside a required damaged-record path

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A failed replacement can show a session ID in a file name even though the new rule says the message shows none.

## Details

Review report restart-1/l2 on 41764734d5526c08dfbc529aa11cd800114c9bd0

crates/farhelm-supervisor/src/launch.rs:1322-1325 embeds the bare session ID in the tab record name.
service/core.rs:1870-1876 and service/session_hosts.rs:491-499 include that path on DeleteNeedsForce as required by
service/sweep/CONTRACT.md:278 (R-M9NRD). crates/farhelm-helm/src/sessions.rs:6732-6743 keeps the cause as context, so
the displayed chain contains that ID. Compare R-WBB7X and R-5ET5A with this actual cause instead of the synthetic
confirmation-required reason. Clarify that the no-ID rule excludes IDs embedded in required diagnostic paths, preserving
the path.

Suggested bucket: other, conflicting diagnostic requirements. Confidence: confirmed from source.

Possible cover: R-M9NRD requires the path but the new rules give no exception.

Proposed drop: none
