+++
summary = "Local-machine plumbing the helm and the supervisor share without linking each other: the state directory, private-file atomicity, SQLite opens and journal policy, the credential and token files, the supervisor socket's name and dial, terminal-host names; depends on no other Farhelm crate."
implements = ["durability-and-upgrades","security","environments-credentials","hosts-provisioning"]
implements_rules = ["R-QRTWV","R-TJCEE","R-06JRG","R-3J7J9","R-M10FN","R-4NRBB","R-8QVF2"]
+++

# farhelm-common: contract

What the helm and the supervisor rely on from the crate they share. Both programs keep state on the machine they run on,
and the helm also dials, provisions and uninstalls the supervisor on its own machine and on remote hosts, so some of the
supervisor's local plumbing is needed on the helm's side too. The two may not link each other outside tests (R-8F135 in
`crates/INTERNALS.md`), so that plumbing lives here.

The GUI's voice module uses the private-file helpers too, for the recordings it keeps (R-37E83).

The behavior of each piece is in its module docs. The SQLite journal and sync rules are in this module's `INTERNALS.md`;
the other rules about this code stay with the module whose policy it is, and hold wherever the code is used: the state
directory's mode is R-55NEN in the supervisor's `CONTRACT.md`, private files follow R-2CQ24 in `CONTRACT/security.md`,
and the credential and token files are in `crates/SHARED/agent-credentials.md`.

## Summary

- R-MVW53: The crate depends on no other Farhelm crate, so linking it never links the helm or the supervisor.

## Rules

### R-MVW53: It stands alone

Test-support crates may still be dev-dependencies.

Why: the crate exists so the helm can use supervisor-side plumbing without linking the supervisor. An edge from it to
either crate would bring that link back through the shared crate.

enforced_by: check:scripts/check-crate-layering.py,
test:scripts/test-check-crate-layering.py::test_the_shared_crate_reaching_another_member_fails
