# Plan: Test schema 107 migration on the combined upgraded Claude-login host record

Slug: `schema-107-combined-host-test`

## Goal

Add a dedicated unit test in `crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs` covering the schema 107
database upgrade on the combined host delivery record most upgraded Claude-login hosts hold — both that Farhelm already
cleaned up its old Claude settings (`"claude": "Cleared"`) and that it last delivered a Claude subscription login
(`"claude_environment": {"Subscription": ...}`) — verifying both the migrated raw JSON and real decoding through
`CredentialDelivery::read_record` while honoring `R-FZTH7`, and remove the corresponding `TODO.md` entry.

Acceptance criteria:

- A dedicated `#[farhelm_testtrace::test]` unit test in
  `crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs` (beside
  `schema_107_upgrade_clears_subscription_delivery_on_next_connect`) plants a schema 106 host delivery record containing
  `"claude": "Cleared"`, `"claude_environment": {"Subscription": ...}`, `"codex_auth": null` (and realistic sibling
  fields: `"home"`, `"claude_onboarding_seeded": true`, `"codex"`, `"codex_environment"`, `"github"`), reopens
  `HelmStore` so schema 107 runs, and verifies:
  - In raw migrated JSON (`hosts.tensorlake_credential_delivery`), `"claude"` remains `"Cleared"` (not rewritten to
    `"Absent"`, so legacy `~/.claude/settings.json` cleanup will not re-run), `"claude_environment"` becomes `null`,
    `"codex_auth"` is dropped, and every other field is preserved unchanged.
  - Through the delivery component's production reader (`CredentialDelivery::read_record`), the migrated record decodes
    cleanly with `claude == Some(EndpointStamp::Cleared)`, `claude_environment == None`, and all preserved sibling
    stamps intact.
- `R-FZTH7` is preserved: no delivery-record reader or visibility widening is added to `HelmStore` or
  `credential_delivery.rs`.
- Existing schema 107 tests (`schema_107_drops_subscription_logins_and_preserves_everything_else` and
  `schema_107_upgrade_clears_subscription_delivery_on_next_connect`) remain intact and passing.
- `TODO.md` no longer contains the `Test schema 107 migration on the combined upgraded Claude-login host record.` entry.

## Decisions already made

Settled with the maintainer during planning; do not silently reverse:

- **Placement and decoding check:** Place a dedicated unit test in
  `crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs` beside
  `schema_107_upgrade_clears_subscription_delivery_on_next_connect`, checking both raw migrated JSON and real decoding
  through `CredentialDelivery::read_record` with zero visibility widening and full `R-FZTH7` compliance.
- **Review gate:** A single fresh-context Opus 5.5 agent at high effort with the general review charter below (plus
  `.agents/test-authoring.md` verbatim, since this plan adds a Rust test).
- **Execution mode:** Explicit no-workhorse mode.
- **Release note:** `No release note needed.`

## Checkout and resume protocol

This goal runs inside a checkout of GitHub repository `scode/farhelm` — specifically the nearest Git worktree or jj
workspace containing the executing session's working directory (never an enclosing checkout). Before touching anything
else, confirm that at least one remote of that checkout points to `scode/farhelm`; if not, stop immediately without
creating or writing any log. Every project path in this file is relative to the root of the checkout the executing
session runs in.

Immediately after confirming the checkout, resolve the plan's working log path via
`cargo xtask records path plan/schema-107-combined-host-test` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists, read it
in full and cross-check it against GitHub PRs and local jj state (`plans/.agents/executing.md`, "Executing one plan",
step 7) before resuming; if it does not exist, this is a fresh start.

## Execution mode

Explicit no-workhorse mode: do not delegate any unit of your own decomposition to a weaker model or lower effort than
your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point (if
`scode-galaxy-brain` is active when the run starts, treat this explicit no-workhorse choice as the instruction to stop
it). Same-model sub-agents at your own model and effort are allowed at your judgment.

The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold read of a Blocked
question or report, and the spec-compliance review), plus the per-PR review gate demanded below and any scope
reassessment review, are exempt from any no-delegation restriction. Launch any sub-agent whose demanded model is not
available natively through `$scode-harness-shellout`.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog: locate
`scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md` with symlinks resolved (`realpath`). Put its status
file at `farhelm-plan-schema-107-combined-host-test-watchdog.json` in the parent directory of the executing checkout
(never inside the `plan/schema-107-combined-host-test` record directory). Pass `--path` for the executing checkout root,
`$HOME`, `/tmp`, the directory holding the status file, your session scratch directory, and any worktree/build directory
later created on another filesystem, at a 60-second interval with default alert thresholds.

Follow `scode-build-goal`, "Resource watchdog", for harness-specific setup, throwaway pre-flight verification,
`watchdog check --status <file>` before workload launches and at natural boundaries, acting on alerts/monitoring
failures, recording handles in `log.md`, reconciling fresh existing heartbeats on resume, and stopping owned monitors on
close.

## Implementation outline and requirement sources

### Requirement sources

- **Original request (`TODO.md` verbatim):**
  > **Test schema 107 migration on the combined upgraded Claude-login host record.** Follow-up from
  > `remove-oauth-credential-shipping` (#5218, #5221): add a unit test to the schema 107 upgrade tests covering the
  > combined host delivery record most upgraded Claude-login hosts hold — both that Farhelm already cleaned up its old
  > Claude settings and that it last delivered a subscription login.
- **Maintainer planning decisions:** Recorded under "Decisions already made" above.
- **Binding repository constraints:**
  - `crates/farhelm-helm/src/credentials/CONTRACT.md`, `R-FZTH7`: only the delivery component reads and writes
    `hosts.tensorlake_credential_delivery`. Do not add a delivery-record reader to `HelmStore` or widen `Record` /
    `read_record` visibility outside `credential_delivery`.
  - `.agents/test-authoring.md` and `docs/test-sleep-check.md`: apply during authoring, supply
    `.agents/test-authoring.md` verbatim to the PR reviewer, and run `python -B scripts/check-test-sleeps.py` with its
    isolated interpreter.
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", and "Tests and validation"
    (`test:` PR with no user-facing effect needs no changelog fragment).
  - `plans/.agents/executing.md`, "Executing one plan": never edit `plans/`, and run the execution-time spec-compliance
    review (step 11).

### Outline

Single PR (`plan/schema-107-combined-host-test/01-schema-107-combined-host-test`, type `test:`):

1. **Add the unit test in `crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs`:**
   - Place a dedicated `#[farhelm_testtrace::test]` test right beside
     `schema_107_upgrade_clears_subscription_delivery_on_next_connect`, reusing the existing `Fixture` /
     `HelmStore::open` setup pattern in that file (no new test harness or visibility widening).
   - Plant a schema 106 host delivery record representing an upgraded host whose old `~/.claude/settings.json` keys were
     already cleaned up (`"claude": "Cleared"`) while its launch credentials still held a Claude subscription login
     (`"claude_environment": {"Subscription": {"name": "claude-work", "revision": 2, "incarnation": "fixture-claude"}}`),
     alongside `"home"`, `"claude_onboarding_seeded": true`, `"codex": "Cleared"`, `"codex_environment"` (e.g., an
     `Endpoint` stamp), `"codex_auth": null`, and `"github"` (`"Absent"` or a `Token` stamp), and set
     `PRAGMA user_version = 106`.
   - Reopen `HelmStore` so schema 107 runs, verify `PRAGMA user_version == crate::store::SCHEMA_VERSION`, and check:
     - Raw `hosts.tensorlake_credential_delivery` JSON: `"claude"` is still `"Cleared"`, `"claude_environment"` is
       `null`, `"codex_auth"` is absent, and all sibling fields match the planted values.
     - Production decoding through `CredentialDelivery::read_record`: returns the migrated `Record` with
       `claude == Some(EndpointStamp::Cleared)`, `claude_environment == None`, and the preserved sibling fields intact
       (do not run a full `connect()` pass; next-connect clearing is already covered by
       `schema_107_upgrade_clears_subscription_delivery_on_next_connect`, and rewind idempotency is already covered by
       `schema_107_drops_subscription_logins_and_preserves_everything_else`).
   - Follow `.agents/test-authoring.md` and `AGENTS.md` / global docstring rules: explain _why_ the test matters and
     _what_ it specifies, citing `R-VRQS8` / `R-Q15H7` rather than restating contracts.
2. **Update `TODO.md`:**
   - Remove the `Test schema 107 migration on the combined upgraded Claude-login host record.` entry.
3. **Validation:**
   - Run the new test and existing schema 107 tests (`schema_107_upgrade_clears_subscription_delivery_on_next_connect`,
     `schema_107_drops_subscription_logins_and_preserves_everything_else`) through `python3 scripts/record-test-run.py`.
   - Run `cargo clippy -p farhelm-helm --all-targets -- -D warnings`, `python -B scripts/check-test-sleeps.py` with the
     isolated interpreter prepared per `docs/test-sleep-check.md`, and `dprint check` on `TODO.md`.

## Scope reassessment

Before implementing a substantial departure from the outline (for example, changing migration SQL in `store.rs`,
widening visibility on `credential_delivery.rs`, or adding a new helper module), run a fresh-context review at your own
model and effort using this exact charter, supplying the original request, settled decisions, outline, current diff, and
proposed departure:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

## PR discipline and stack rules

Build a linear stack on `main@origin` (or on this plan's own open `plan/schema-107-combined-host-test/*` PRs when
resuming, never on another plan's PRs) using the `jjstack` skill, set up per `plans/.agents/executing.md`, "Executing
one plan". Name bookmarks `plan/schema-107-combined-host-test/<nn>-<short-name>` (here
`plan/schema-107-combined-host-test/01-schema-107-combined-host-test`). Keep PRs as drafts; never mark a PR ready and
never merge. Restructure existing PR commits rather than stacking fixup commits on top. Never edit anything under
`plans/`. Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation".

## Review gate

Before finishing any PR in this stack, delegate an independent review of its diff to a **single fresh-context Opus 5.5
agent at high effort** (explicit demand for model `Opus 5.5` and effort `high`, launched natively or through
`$scode-harness-shellout`; do not substitute a weaker model or lower effort). Supply the repo root (the checkout the
executing session runs in), the commit range or bookmark to review, the private findings file path in your scratch
directory, `.agents/test-authoring.md` verbatim (because this PR adds a Rust test), and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings before moving on.

## Decision logging, unattended fallback, and done criterion

Log every consequential fork in the plan's working log (`plan/schema-107-combined-host-test`'s `log.md`) with a
scannable `DECISION` label and the alternatives considered.

Unattended fallback: never ask the maintainer anything in conversation — no harness question tool, no approval prompt,
no "want me to also...?" or menu of optional next steps (`plans/AGENTS.md`, "Unattended means no questions"). Resolve
routine implementation forks within the agreed scope and log them as `DECISION`. If the schema 107 migration actually
fails the combined-record assertion (meaning production code in `store.rs` has a real bug rather than missing test
coverage) or if a spec rule change that needs the maintainer surfaces, push consistent work and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Put things the maintainer should know and optional
follow-ups in the closing report, never as questions.

Done criterion: every PR in the stack exists as a draft on GitHub, has passed its Opus 5.5 high review gate and the
execution-time spec-compliance review (`plans/.agents/executing.md`, step 11), and satisfies the latest `## Decisions`
entry, if any. Delivering the report is the executor's closing step, not part of this goal.

## Spec compliance

Planning spec-compliance review commands:
`python3 -B scripts/spec-for crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs`,
`--part environments-credentials`, `--part durability-and-upgrades`.

### Must honor

- `R-FZTH7` (`crates/farhelm-helm/src/credentials/CONTRACT.md`): Keep all reading and writing of
  `hosts.tensorlake_credential_delivery` inside the delivery component; do not add a delivery-record reader to
  `HelmStore` or widen visibility outside `credential_delivery`.
- `R-VRQS8` (`CONTRACT/environments-credentials.md`): Verify schema 107 resets `claude_environment` `Subscription`
  stamps to `null` and drops `codex_auth` without disturbing existing `enforced_by` tests.
- `R-Q15H7` (`crates/farhelm-helm/src/credentials/CONTRACT.md`): Verify `"claude": "Cleared"` stays `"Cleared"` across
  schema 107 so already-cleaned hosts do not re-trigger legacy Claude settings cleanup.
- `R-3TB7V` (`CONTRACT/harness-claude.md`): Keep legacy `~/.claude/settings.json` cleanup strictly one-time per stamped
  host.
- `R-RCF9H` (`CONTRACT/global.md`): Do not introduce or reintroduce vendor OAuth or consumer subscription credential
  storage or shipping.
- `R-Q6YPE` (`crates/farhelm-helm/src/credentials/INTERNALS.md`): Keep the delivery record's absolute `home` and
  non-subscription per-slot stamps intact across schema 107.
- `R-FBY6W` (`crates/farhelm-helm/src/credentials/INTERNALS.md`): Keep delivery records nonsecret metadata only.
- `R-WKWRY` (`crates/INTERNALS.md`): Keep `cargo clippy --all-targets -- -D warnings` green.

### Must change

None.

### Planning concern answers

- `R-3BX7G` (supervisor wire): no — test-only change; no wire message, framing, hello, grid stream, or stored launch
  change.
- `R-6D400` (terminal host wire): no — test-only change; no terminal-host protocol, tag, or snapshot change.
- `R-RDJKN` (release site and web): no — test-only change; no web endpoint, updater, or feedback change.
- `R-ZM4W8` (persisted state): no — test-only change exercising existing schema 107 migration on a synthetic fixture
  without changing any schema, migration, format, layout, or default.
- `R-QMPWJ` (running sessions): no — test-only change; no session environment, hook path, or resume path change.
- `R-C5698` (installer and updater layout): no — test-only change; no installer, updater, uninstall, or Mac bundle
  change.
- Path-independent checklist (component compatibility, restart survival, installer/release site, taught CLI/terminal
  view, outbound connections/credentials/trust/destructive actions, per-harness branches outside code rules): all no.

### Execution-time review

This plan requires the execution-time spec-compliance review (`plans/.agents/executing.md`, "Executing one plan", step
11, and step 8 if any spec file is touched). Any rule change not listed above, if it needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), is a block (step 10).

## Release note

No release note needed.
