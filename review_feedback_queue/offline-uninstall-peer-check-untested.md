# Uninstall's Tailscale machine check on a disconnected retry has no test, though the rule cites one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an uninstall failed partway and the user continues it while the host is disconnected, Farhelm must still check it
reached the same Tailscale machine as the plan it showed. The code does this today, but no test would notice if that
check were lost, and the spec says a test covers it.

## Details

Bucket: `other`. Test strength only; the shipped code behaves as intended today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-5/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning.rs:8248`

R-HMDVC (`crates/farhelm-helm/src/provisioning/CONTRACT.md:1059`) says confirmation checks access against the proposal
'even when continuing after the supervisor has stopped' and lists
`tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift` as `enforced_by`. All six cases of that test
(`provisioning.rs:8252-8259`) use `uninstall_fixture_with_peer`, whose host stays connected (8298-8299 asserts the live
client), so `uninstall_plan` takes the Some(client) arm (`crates/farhelm-helm/src/provisioning/service.rs:2465-2524`).
The None arm pins separately at `service.rs:2558` and signs in at 2560; a disconnected host has no supervisor identity
to compare, so this pin is the only machine check there. A repository-wide search finds the scripted resolver used only
by this test, and the two unconnected-retry tests (8633, 9295) use hosts without the Tailscale mode. Removing the call
at `service.rs:2558`, or passing None instead of expected, leaves every existing test green. Source conclusion, not
executed.

Fix: add a case with the connection down, unit file absent and unit inactive, once with the same peer (runs reload,
stop, remove under the confirmed pin) and once with a changed peer (refused, no host action).

Confidence: confirmed from source.
