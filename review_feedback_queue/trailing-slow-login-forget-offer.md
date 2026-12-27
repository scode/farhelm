# An over-limit login can offer Forget on an answering host with no recorded machine

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

Likely, based on source inspection. Farhelm can tell the user a host did not answer even when its command completed,
then offer to abandon its containers.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/l3` at `crates/farhelm-helm/src/environment/podman_probe.rs:1228`.

CONTRACT/environments-containers.md R-S6JK2 excludes answering hosts without a recorded identity. In
crates/farhelm-helm/src/provisioning/backend.rs:2492-2504,2539-2565 even a normal child exit can be accompanied by a
drain failure. environment/podman_probe.rs:937-952,1223-1250 folds this into NoAnswer, explicitly tested at :2675-2717.
environment/forget_host.rs:154-160 permits both offer and confirmation for NoAnswer without a claim.
crates/gui/farhelm-gui/src/hosts/forget.rs:291-294 says the host did not answer. Preserve completed SSH status
separately from diagnostic capture, and treat a completed remote command as an answer even if diagnostics overflow.
Distinguish interrupted capture from known exit in the test.

Suggested bucket: other, misleading eligibility and diagnosis. Dropping records still requires explicit confirmation
covering those records.

Confidence: likely, requires an unclaimed place and a successful remote exit with over-limit diagnostics. Existing test
models local capture, not SSH (source inspection only).

Possible cover: none

Proposed drop: none Additional validation: crates/farhelm-helm/src/provisioning/backend.rs:2762-2777 explicitly discards
an already collected exit status on a drain error, including a pipe remaining open after exit. This narrows the concern
to the completed-exit case, independent of commands killed before an answer.
