# Ordinary sandbox setup can install after the actor reports another owner during download

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

Setup can overwrite an installation even after Hosts has learned that another helm manages it.

## Details

The reviewer traced this behavior to an earlier change, ca28b604b876770b1ab757783416f83ad1709313. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, ca28b604b876770b1ab757783416f83ad1709313. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l21` at `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1934`.

Commit `ca28b604b876770b1ab757783416f83ad1709313` (pre-existing hold release), retained in d827e57d08. Applies to
ordinary reruns under c1841be2cac7a3fd690c360adf8c07b2428a1b4c.

Source only. Additional verification: manager.rs:6352-6388 returns OwnedElsewhere for a matching installed host identity
with a different owner. provisioning/plan.rs:796-810 includes upload and installation on the remote Add path. An
ordinary existing sandbox with a failed Add can be rerun when no owner refusal is known.
crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1171-1206 checks before the hold. At :1934-1944 the hold ends
before staging the payload. The actor can then receive an ownership refusal (manager.rs:2031-2040,5243-5264).
service.rs:4064-4084,4195-4217 executes installation without checking the new refusal. Recheck ownership after preparing
payloads before installation and fail the run with takeover advice. Trace an answering supervisor during staging against
R-QPEP8.

Suggested bucket: high, unwanted installation on a host managed elsewhere.

Confidence: confirmed control flow conditional on another owner answering during the wait.

Possible cover: Keep separate. Both rely on R-QPEP8 and manager.rs:5243-5264. The Update fix before service.rs:3672
registration would not protect ordinary sandbox Add, which stages after releasing the hold and calls execute_actions
directly at tensorlake_add.rs:1943. updates-1/l17 is Update on the separate installed-version path. R-QPEP8's
silent-host exception does not apply once ownership is known.

Proposed drop: none
