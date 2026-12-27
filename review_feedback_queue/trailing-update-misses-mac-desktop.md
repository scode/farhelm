# An answering supervisor lets Update miss a desktop app installed on the Mac during download

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

Farhelm can remotely install and restart a service on a Mac that now has the desktop app, despite the rule against doing
so.

## Details

The reviewer traced this behavior to an earlier change, 8ad55978f5136a85f132bd3c9b49d261bc24e762. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 8ad55978f5136a85f132bd3c9b49d261bc24e762. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l14` at `crates/farhelm-helm/src/provisioning/service.rs:3545–3555,3654–3688`.

Commit `8ad55978f5136a85f132bd3c9b49d261bc24e762` (pre-existing through d827e57d083be67685dee2e1e64ab8af48edb51c).

Source only. An existing remote supervisor can keep answering with the expected identity and older build while the app
is installed but not started after planning (service.rs:2165). Revalidation after download inspects the app paths
(backend.rs:4591,4617) only for Absent. Both compatible and skewed replies proceed to Execute, unlike Add discovery that
uses a running supervisor as-is. Repeat the Mac reach check before any Update installation. Verify against
provisioning.rs:7017–7080 which uses only absent replies. This extends the revalidation issue in l6 to the separate
app-ownership check.

Suggested bucket: high, conflicting installation and restart on an unsupported Mac.

Confidence: confirmed by source.

Possible cover: R-CAMDZ and R-4G4QQ mandate a recheck on absence but do not waive R-5SQ6A or R-H1T6N on a live answer.
Discovery is not an Update installation.

Proposed drop: none.
