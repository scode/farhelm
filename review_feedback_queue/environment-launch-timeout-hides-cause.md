# A new sandbox or container that does not connect in time fails without the connection's error

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches into a new sandbox or container. Farhelm starts it but cannot connect within 30 seconds. The message
reads "Not launched. waiting for the provisioned supervisor: host stderr "timed out"". It does not say what went wrong
or that trying again may help. The machine is then deleted as promised, and with it the entry in Hosts that would have
shown the last connection error. If the cause persists, every attempt ends the same way without a clue.

## Details

`attach_supervisor` (`crates/farhelm-helm/src/provisioning/service.rs:4067`) polls the host's status until
`ATTACH_TIMEOUT` (30 seconds, line 67) and then returns `attach_failed("timed out")` (line 4155). The status it reads
holds the last dial error, which is dropped. `finish_session_launch`
(`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1322-1350`) then removes the environment and publishes the
text.

Fix: on an environment launch, include the last connection error in Farhelm's own sentence, for example "Farhelm could
not connect to the new sandbox within 30 seconds: <last error>. Launch again." The run's error can also reach the agent
that asked for the environment, so check what may be passed on to it.

Confidence: confirmed from source for the text and the dropped error. Which faults reach this step was not established;
for a sandbox an earlier step already waits for SSH. Suggested bucket: `other`. It would be `high` if a common lasting
cause were shown.

Partly covered: `helm-errors-quoted-as-host-stderr.md` and the plan `host-updates-land-safely` remove the quoted "host
stderr". That plan decides that adding the last connection error "isn't asked for", and it does not discuss that a
launch deletes the only other place that shows it. R-0GZCQ asks for a concrete, actionable error.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
