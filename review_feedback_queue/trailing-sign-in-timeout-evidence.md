# Startup and uninstall sign-in tests lose fixture evidence on timeout

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When the expected startup error never appears, the test cannot tell maintainers whether the shell ran its startup file
or launched the requested program.

## Details

Review report cleanup-1/l9 on 72ba2154cd7d0c75978b3de6c1378376bea5ce7b (changed assertions, pre-existing wait
limitation)

crates/farhelm/tests/e2e/session_lifecycle.rs:5189–5211 checks startup-ran and agent-ran only after waiting for Error.
The scoped counterpart at 5080–5126 likewise has no timeout report of the remaining spec and waypoint. Follow
harness.rs:1652–1669,1725–1752. Both timeout arms panic with listing evidence only, skipping fixture checks. Add a
timeout diagnostic callback to the shared wait that reports the files while the fixture is owned. Keep the asynchronous
classification boundary. The final assertions do discriminate the diagnoses when reached.

Same checklist omission in the new sign-in test in ffe35a6840fe7a5050b80636453f9ed59d7535cc.
crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs:243–258,2155–2170 waits for the actual setup lease but
times out with a fixed expectation only. Include the current host state and run status on timeout so a failure before
the sign-in question is distinguishable from a missing question. The lease check before answering at 261–269 is sound.

Extended to the common completion wait after inspecting provisioning.rs:1664–1677. The same fixed timeout hides whether
the host stayed held or setup was waiting for another sign-in. Use try_wait_finished and report the held state, pending
question count and run status before dropping the fixture, including automatic_sign_in.rs:2235–2248
(9b66d496eda4284ad913e2fe2eb0a98ec3bb8788).

Suggested bucket: other, test diagnostics only. Confidence: confirmed by source.

Possible cover: supplied test checklist requires reporting the premise on timeout.

Proposed drop: none
