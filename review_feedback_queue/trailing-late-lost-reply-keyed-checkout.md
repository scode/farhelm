# A late lost reply to a keyed checkout launch omits the check-before-retrying advice

Reviewed commit: 18aa6cde20a484aca4c5b8ca105ce93ccb94cb6c

## TLDR

When a managed checkout retry can resume a launch and its answer is lost, Notifications says the result is uncertain but
omits the instruction to check the session list before launching again.

## Details

Review navigation-5/l3 at 18aa6cde20a484aca4c5b8ca105ce93ccb94cb6c

The supported HTTP create route (crates/farhelm-helm/src/lib.rs:613-614, sessions.rs:1868-72) passes a keyed checkout to
sessions.rs:2076-90. Both reconciliation calls at 2853-63 and 2917-27 can resume work.
crates/farhelm-helm/src/client.rs:3726-55 propagates the transport error without CreateUnanswered. Only direct dispatch
at sessions.rs:2341 applies that wrapper. Consequently sessions.rs:1929-37 skips the advice while 5227-34 and 5271-94
still produce an unconfirmed notice. crates/gui/farhelm-gui/src/rail_notices.rs:684-721 displays only the supplied
reason. Trace a sent unanswered reconciliation after the deadline and compare to direct dispatch. Synthesis correction:
keep the timely HTTP mapping intact under crates/SHARED/agent-relay.md R-9972H. Instead supply the check-before-retrying
guidance in the late Create notice when the outcome is unconfirmed and the direct-create advice is absent.
sessions_tests.rs:9083-9117 checks a managed checkout but explicitly expects CreateSession first, bypassing
reconciliation. The timely classification predates this change. The new late notice is in scope.

Suggested bucket: other, missing guidance on keyed HTTP creates. The GUI itself sends no retry keys (R-B403W,
sessions.rs:4540-43). This is a route-level discrepancy only, with no established desktop trigger. Confidence: confirmed
by source.

Possible coverage: R-RY0KN requires the advice, R-58387 describes reconciliation.
