# Lease-loss test claims to cover one surviving SSH child but supplies only one tunnel

Reviewed commit: 45da46ec34a362cc554d05d95200ab63dc531072

## TLDR

A regression that keeps a pair ready after only its Linux connection dies would pass the advertised test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `brick-1/f5` at `releasing/mac-vm-test/test_guest_workflow.py:396`.

In releasing/mac-vm-test/test_guest_workflow.py:396-409 the fixture passes [tunnel] and only mac, then fails its only
check. inference.py:53-68 must monitor each role. Checking just the first child would still pass this test.
test_partial_setup_revokes_both_roles at 411-425 stops before the monitor starts. Exercise two children with one staying
healthy and fail the second, then reverse roles. Verify the shared lease is lost while still inside the context.

Suggested bucket: other, test coverage.

Confidence: confirmed from source. The current loop does check both.

Possible cover: none

Proposed drop: none
