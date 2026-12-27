# Stopped-host downgrade rule omits the two mandatory checks and failure policy from its summary

Reviewed commit: 33df30317d3a2a8049fdba28b86fecfd8eb453c5

## TLDR

Following the summary alone could allow a user to confirm an update with an outdated version check or leave them waiting
until confirmation to learn that it will be refused.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/f2` at `CONTRACT/hosts-provisioning.md:60–62,271–277`.

The summary states the outcome and missing/unreadable exceptions. A confirmation-only probe that refuses newer versions
meets that outcome but violates the detail requiring planning and confirmation. Include both checks and failure on
connection error or timeout in the summary, keeping the exception for a finished program giving no readable version.
Compare the stopped-host test at both boundaries. Source only.

Suggested bucket: other, specification gap.

Confidence: confirmed.

Possible cover: none.

Proposed drop: none.
