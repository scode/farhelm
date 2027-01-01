# Mac recovery instructions omit waiting for the supervisor to stop after bootout

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The Mac command can return while the old supervisor is still shutting down. Users following the next steps immediately
can start removing files and setting up again before the service is gone.

## Details

Review report hosts-2/l3 on 6ad4c0a7a6b150a2baaeb06da0880538345cff68

crates/farhelm-helm/src/provisioning/service.rs:819-827 gives a stop command followed immediately by removal and setup.
Compare macos.rs:367-395 and 405-418 in that directory. The documented launchd behavior is asynchronous even on success.
A job can still be present during its exit grace. Tell users to wait for the job to disappear, explain how to check, and
stop the procedure if shutdown cannot be confirmed. Include that instruction in the refusal and golden fixtures. Source
inspection only.

Suggested bucket: other, incomplete manual instructions with a possible retry. No loss beyond what the user deliberately
removes established. Confidence: confirmed omission, overlap depends on shutdown duration.

Possible cover: R-KFY6N requires stopping first. R-W7X1E documents the corresponding wait for automatic service
management.

Proposed drop: none
