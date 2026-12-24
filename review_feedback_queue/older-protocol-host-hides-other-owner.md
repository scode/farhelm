# A host that another Farhelm manages is updated automatically when it runs an older protocol

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm refuses to update a host that another Farhelm owns, but it only learns of the owner when both sides speak the
same protocol. With an older-protocol host it learns nothing and treats the host as its own to update, by default
without asking. The Farhelm that owns the host is then locked out until it is updated too.

## Details

Bucket: `high`. Without a click, one Farhelm can replace the software on a host another one owns and lock that owner out
until it is updated. No loss of data, credentials or running sessions was shown, and `R-QEC6R` says ownership is not a
security boundary, so not `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-2/l14`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-DMXPN`, `R-0AYHN`, `R-X43PM` and `R-QEC6R` are nearby; none says another Farhelm's host
may be updated.

Location: `crates/farhelm-helm/src/provisioning/service.rs:3745`

- (1) No owner on skew: the supervisor reads the peer's hello and, on a protocol difference, sends its plain hello
  (`helm_owner_refusal` None) and refuses before `admit_helm`
  (`crates/farhelm-supervisor/src/service/connection.rs:165-320`). `VersionSkew` has no owner or host identity field
  (`crates/farhelm-proto/src/io.rs:490-575`).
- (2) Every check then passes: `require_update_trusted` allows `VersionSkew` (`service.rs:3745`; its comment at 3707
  explains only the missing identity, not ownership); `known_owner_refusal` allows it (3690); the `SkewedSupervisor`
  arms of `plan_update_owned` (2042-2082) and revalidate (3462-3515) check build, schema and floor only.
- (3) No click is needed: `connection_needs_update` (`crates/farhelm-helm/src/provisioning/automatic.rs:169-190`) makes
  an older-protocol release build eligible, and the preference is on unless set to false (`automatic.rs`, scan).

Routes: A) Farhelm A has a host listed; B takes it over, so A shows it as owned elsewhere and waits. That state is only
in memory. A's app is updated to a release with a newer protocol and restarts; the first attempt now settles as version
skew (`crates/farhelm-helm/src/manager.rs:5152-5185`) and automatic update runs on B's host. B) A adds a host that B
owns and that runs an older protocol: `probe_owned` registers a `SkewedSupervisor` without the Take over question
(`service.rs:1350`), and automatic update follows. The same arm has no `from_agent` check, so an agent's add request
gets there too, although R-D625E says agents cannot take over.

Result: B's supervisor is replaced, restarted and its database migrated; A's run then fails at attach with the owner
refusal, which appears only now that the protocols match; B faces a supervisor newer than itself until B is updated.
Running sessions are expected to survive the supervisor restart, and no data loss was established. Protocol changes
after ownership shipped are ordinary (ownership 30948bf9a, 2026-11-19; several protocol bumps since, now 114).

Why wrong: R-QPEP8 says a host owned by another helm refuses Setup, Update and uninstall until it is taken over. Its
named test covers only a matching protocol.

Verify: by reading; or a test whose peer answers the probe with an older-protocol hello from an owned supervisor and
checks that Update is refused.

Fix: report the owner in a hello field that survives a protocol difference and carry it in `VersionSkew`; supervisors
already released will not send it, so also have automatic update skip a skewed host this Farhelm has no record of
owning, and persist a known other owner on the host row.

Confidence: high on the missing check, medium on route A's timing, since nothing was run.

Possible cover: R-DMXPN (Add registers a skewed host with the update action), R-0AYHN (limits on what a skewed hello
gains), R-X43PM (skewed hosts without an install identity still register), R-QEC6R (ownership is not a security
boundary). None says another Farhelm's host may be updated.
