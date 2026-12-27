# Offline uninstall advice for a running Linux service omits the option to remove the host from the list

Reviewed commit: 946db4945486882d22965a23e5686c6c3003368f

## TLDR

Users who cannot reconnect are told how to stop the supervisor, but not that they can stop using the host without
touching its sessions.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-2/l7` at `crates/farhelm-helm/src/provisioning/service.rs:2796`.

Commit `946db4945486882d22965a23e5686c6c3003368f` (rewrote an already incomplete refusal)

CONTRACT/hosts-provisioning.md:518-524 R-RZVT2 requires pointing to Remove, separate from offering a button for broken
states. crates/farhelm-helm/src/provisioning/service.rs:2566-2568,2795-2801 returns a plain refusal with no such text.
provisioning/http.rs:367 and crates/gui/farhelm-gui/src/hosts/refusal.rs:95-96 give neither an extra explanation nor a
button for it. Add the existing provisioning/uninstall_refusal.rs:9-10 sentence to the advice and check it beside the
stopping warning in provisioning.rs. Source only.

Suggested bucket: other, missing alternative in uncommon recovery advice.

Confidence: confirmed.

Possible cover: R-RZVT2, existing omission, changed text.

Proposed drop: none.
