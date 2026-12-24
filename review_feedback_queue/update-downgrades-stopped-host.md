# Update of a host whose supervisor is stopped skips the downgrade, database and owner checks

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that Update never downgrades a host and refuses a host managed by another Farhelm. Those checks only
work while the host's Farhelm is running. If it is stopped, Update installs whatever version this Farhelm has. If the
host had a newer version with a newer database, the older one refuses that database, and the host stays unreachable
until a new enough version is installed again.

## Details

Bucket: `high`. One click can leave a host unreachable until a new enough version is installed there. Stored data is not
damaged, because an older supervisor refuses a newer database, so not `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-4/f3`, `helm-provisioning-2/l13`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: `R-XFK4F` and `R-KFY6N` are worded for what a supervisor reports and may be read as
leaving a stopped one out; `R-V0PFN` ('Update never downgrades') is not. None says the case is accepted.

Location: `crates/farhelm-helm/src/provisioning/service.rs:2091`

`plan_update_owned` handles `ProbeObservation::Absent` with just `original_target` (`service.rs:2091`), while the
answering arms apply `downgrade_refusal`, `schema_refusal`, `upgrade_floor_refusal` and `owner_refusal`. The Absent arm
at confirmation (`service.rs:3522`) re-inspects only Macs, then registers and executes. Absent covers an installed but
stopped Farhelm, not only an empty host: `farhelm internal stdio` exits 75 when the supervisor socket is missing or
refuses (`crates/farhelm/src/main.rs`, `stdio_proxy`), and the probe maps 75 to Absent
(`crates/farhelm-helm/src/provisioning/backend.rs:107`, 3133-3138). `execute_actions` and `execute_action` (`service.rs`
3850-4065) and the upload and install routines (`backend.rs` 1436-1755) compare content hashes, never versions. Nothing
on this path tells the user the checks were skipped.

Route: the host menu and Update all use one availability check (`crates/gui/farhelm-gui/src/hosts/update.rs`
`available`, `start_all`; `crates/gui/farhelm-gui/src/hosts/offers.rs:563-609`). It allows Unreachable, and
`runs_newer_version` (`offers.rs:269`) returns false there. Update sends the plan and its confirmation without showing
the plan. Preconditions: the host last ran a newer build (updated from another computer's newer Farhelm, or a
development build) and its supervisor service is stopped or failing. `CONTRACT/durability-and-upgrades.md:412-413`
describes the result: the older supervisor does not start on the upgraded database and 'that machine stays unreachable
until a build at least as new runs there again'. The refusal for a host owned by another Farhelm (R-QPEP8) is bypassed
the same way.

Not claimed: loss of stored data. Automatic updates are not a route, since they need a matching live connection state.

Tests: `update_refuses_a_host_running_a_newer_farhelm` and `update_refuses_a_host_whose_database_schema_is_newer` use
answering supervisors. Other Update tests use `FakeBackend::absent` as the ordinary success case, so none covers the
gap.

Fix: when no supervisor answers but a binary is installed, read its version (and the database schema if possible) during
inspection and apply the same refusals at planning and confirmation. If the gap is intended for repairing a dead
supervisor, say so in R-V0PFN and warn the user.

Confidence: confirmed from source.

Possible cover: R-V0PFN and R-XFK4F are worded for a host 'reporting' a newer build or schema, which may be read as
leaving this case out; neither text says the case is accepted.

Further points from a second reviewer, on whether a check could use stored facts:

- The database stores none: the hosts table has no build, schema or owner column (`crates/farhelm-helm/src/store.rs`),
  and `host_identity` is the installation's identity, not its owner.
- In memory, `HostState::Connected` holds `build_version` and `VersionSkew` holds `peer_build`, but a failed attempt
  replaces either with `Unreachable`, which keeps only a cause and the last error
  (`crates/farhelm-helm/src/manager.rs:471`, 5304-5318).
- The owner does better: `OwnedElsewhere` waits for a user action with no timer (`manager.rs:5211-5233`) and refuses
  setup and Update through `known_owner_refusal` and `require_update_trusted`. A Retry that finds the supervisor down
  replaces it with `Unreachable`, and an app restart loses it.
- So the check must ask the installed program at the recorded path for its version, or the helm must store the last
  reported build, schema and owner with the row. The reach inspection does neither today.
- Verify with a host last seen on a newer build whose supervisor is stopped: Update must refuse.
