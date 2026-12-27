# Setup can accept a Linux host on which every new session will be refused

Reviewed commit: d448a7cae412f4741d850f048d588a223e6693bd

## TLDR

Likely, based on source inspection. Setup or Update can finish successfully even though the account cannot start a
session.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-2/l1` at `crates/farhelm-helm/src/provisioning/backend.rs:1260`.

Source confirms the checks differ. crates/farhelm-helm/src/provisioning/backend.rs:1260-1269,3380-3414,4526-4539
considers a successful environment read with normal configuration usable. An account able to run the supervisor service
and read the environment but unable to run transient scopes fails the functional check in
crates/farhelm-supervisor/src/scope.rs:868-889,1528-1540. R-5TGQN and R-8QR2Y require a usable manager. Verify by
comparing those predicates. Check scope capability when assessing Linux readiness or explicitly distinguish the narrower
provisioning promise and tell users about the unmet requirement.

Suggested bucket: high, a host can be set up yet unable to run any session

Confidence: likely, requires a service-capable host with unavailable transient scope support or missing systemd-run. No
execution.

Possible cover: none

Proposed drop: none

Synthesis: Pin the clearest mismatch to scope.rs:1519-1525. Failing to resolve systemd-run alone returns Absent before
trying any systemctl query. Provisioning checks only systemctl and optionally busctl. This also explains why following
the advice to restore systemctl --user status may not help. R-8QR2Y defines supervisor capability, while R-5TGQN
supplies the setup obligation. Prior provisioning already used the narrower test, but fallback session launch was
removed by d448a7ca.
