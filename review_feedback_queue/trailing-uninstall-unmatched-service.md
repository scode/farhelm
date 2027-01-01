# Uninstall tells users to stop and remove a service it has not matched to their host connection

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When the loaded service comes from an unexpected location, Farhelm advises removing it directly. It may be a different
service with sessions Farhelm never checked.

## Details

Review report cleanup-1/l6 on 9b66d496eda4284ad913e2fe2eb0a98ec3bb8788

Trace crates/farhelm-helm/src/provisioning/backend.rs:4334–4336 and service.rs:2897–2908,3155–3164,3194–3211. The
session check covers the connected supervisor. A different service file yields the new instruction before comparing its
data folder to the connected one. The following branch explicitly recognizes two supervisors can coexist, including
after Update of a manually started host. The advice can direct the user to the wrong service. Keep the location
comparison and Remove alternative, require verifying the intended service and its sessions before advising manual
removal. Adjust crates/farhelm-helm/src/provisioning.rs:13186–13193 and check the combined foreign file and different
state folder case by inspection.

Synthesis clarification after checking service stop semantics. The branch returns an error before proposing a plan. No
stop or deletion runs. Following the instruction can interrupt management of the other service. Under
provisioning/CONTRACT.md:983–991 an ordinary provisioned service stop preserves session processes. The destructive
reload then stop sequence in provisioning/INTERNALS.md:286–300 belongs to an executed uninstall. The separate
disconnected, missing-file remedy (service.rs:3110–3130) warns explicitly that stopping may end sessions. Evidence of a
reachable foreign service that ends user work on the advised manual stop would raise this to highest.

Suggested bucket: other, incorrect remediation for an unusual layout. Farhelm itself refuses. Loss of work would require
an unverified manual action and a service whose stop ends work. Confidence: confirmed from source for the unconditional
advice.

Possible cover: R-ESM6M and R-Y1A56 require refusal. R-8PRTJ limits guarantees for hand edits, but an unexpected
location does not establish one.

Proposed drop: none
