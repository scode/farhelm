# Fix product and module specification inaccuracies

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `spec-text-accuracy`
- Dependencies: none.

## The goal

Execute the 14 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/spec-text-accuracy/01-uninstall-stop-kills-hosts`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-uninstall-stop-kills-hosts-summary-says-never.md`
   (`review_feedback_queue/trailing-uninstall-stop-kills-hosts-summary-says-never.md`)
2. PR 02 (`plan/spec-text-accuracy/02-restart-always-resumes-text`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-restart-always-resumes-text-stale.md`
   (`review_feedback_queue/trailing-restart-always-resumes-text-stale.md`)
3. PR 03 (`plan/spec-text-accuracy/03-spec-impl-codex-clear`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-spec-impl-codex-clear-test-claim-stale.md`
   (`review_feedback_queue/trailing-spec-impl-codex-clear-test-claim-stale.md`)
4. PR 04 (`plan/spec-text-accuracy/04-startup-sweep-approval-list`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-startup-sweep-approval-list-incomplete.md`
   (`review_feedback_queue/trailing-startup-sweep-approval-list-incomplete.md`)
5. PR 05 (`plan/spec-text-accuracy/05-no-subscription-rule-unreconciled`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-no-subscription-rule-unreconciled.md`
   (`review_feedback_queue/trailing-no-subscription-rule-unreconciled.md`)
6. PR 06 (`plan/spec-text-accuracy/06-additive-protocol-rule-false`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-additive-protocol-rule-false-for-launch-types.md`
   (`review_feedback_queue/trailing-additive-protocol-rule-false-for-launch-types.md`)
7. PR 07 (`plan/spec-text-accuracy/07-spec-text-product-parts`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-spec-text-product-parts.md` (`review_feedback_queue/trailing-spec-text-product-parts.md`)
8. PR 08 (`plan/spec-text-accuracy/08-spec-text-supervisor-modules`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-spec-text-supervisor-modules.md` (`review_feedback_queue/trailing-spec-text-supervisor-modules.md`)
9. PR 09 (`plan/spec-text-accuracy/09-spec-text-helm-modules`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-spec-text-helm-modules.md` (`review_feedback_queue/trailing-spec-text-helm-modules.md`)
10. PR 10 (`plan/spec-text-accuracy/10-spec-text-gui-modules`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-spec-text-gui-modules.md` (`review_feedback_queue/trailing-spec-text-gui-modules.md`)
11. PR 11 (`plan/spec-text-accuracy/11-spec-text-protocol-and`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-spec-text-protocol-and-cli.md` (`review_feedback_queue/trailing-spec-text-protocol-and-cli.md`)
12. PR 12 (`plan/spec-text-accuracy/12-direct-agent-spec-summary`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-direct-agent-spec-summary-mismatches.md`
    (`review_feedback_queue/trailing-direct-agent-spec-summary-mismatches.md`)
13. PR 13 (`plan/spec-text-accuracy/13-spawn-relay-budget`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-spawn-relay-budget.md` (`review_feedback_queue/trailing-spawn-relay-budget.md`)
14. PR 14 (`plan/spec-text-accuracy/14-interrupt-wait-contract`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-interrupt-wait-contract.md` (`review_feedback_queue/trailing-interrupt-wait-contract.md`)

### Acceptance criteria and execution complexity gate

Each PR must satisfy the verbatim **Completion criteria** recorded in its `TRIAGE_OUTCOMES.md` entry (quoted below under
`## Decisions already made`), the maintainer's 2026-12-13 planning answers below, and all applicable spec rules in
`## Spec compliance`.

**Execution complexity gate:** On every code-changing outcome, if implementing the fix reveals significant complexity
that this plan did not anticipate, stop before building complex unapproved machinery, push consistent earlier PRs, and
use `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10) to explain the cause so the maintainer
can decide whether to simplify, drop, or accept the complexity. This is a judgment gate on actual complexity, not a
line-count threshold.

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Complexity gate:** Actual-complexity gate only (block via `queue block` on unexpected significant complexity; no
  line-count gate).
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 21 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **How should the global startup-sweep and inter-process lock approval list be scoped?** Settled choice: Scope the
  global list to additions approved since the policy took effect, leaving older module-owned sweeps/locks documented in
  their own module specs Context: Farhelm's global rule forbids adding new startup leftover sweeps or cross-process
  locks without explicit maintainer approval, and lists the approved exceptions. Several older sweeps and locks exist in
  module specs from before that policy was written (managed checkouts, checkout trash, attachments, launch files, and
  the installer).

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-uninstall-stop-kills-hosts-summary-says-never.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). crates/farhelm-helm/src/provisioning/CONTRACT.md:347 (R-VN3V4 summary)
  states "The unit uses `KillMode=process`, so restarting or stopping the supervisor never kills terminal hosts, agent
  hosts and their sessions." Its own detail (lines 838-839) notes "or Farhelm is uninstalled from the host, which ends
  them on purpose," and R-69HF6 (CONTRACT.md:380-381) plus R-VFTYR (INTERNALS.md:60, 291-295) document that Linux
  uninstall removes the unit file and runs daemon-reload before stopping, causing systemd to forget `KillMode=process`
  and kill everything in the cgroup. Implementation matches detail (units.rs:633 renders `KillMode=process`; plan.rs:930
  relies on the reload). Only the summary wording is overstated.
- Decision: Accepted Q1 per-item recommendation (`fix spec`: It is a one-line spec fix that keeps the summary accurate
  and prevents a future contributor from assuming any systemd stop of the supervisor unit preserves sessions even after
  a unit-file reload.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Reword R-VN3V4's summary line in crates/farhelm-helm/src/provisioning/CONTRACT.md to qualify
  "never" with the Linux uninstall exception (pointing to R-69HF6 / R-VFTYR, where removing the unit file and reloading
  systemd before stopping intentionally ends terminal and agent hosts). Run `python3 -B scripts/spec-for check`. Remove
  the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-restart-always-resumes-text-stale.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6). crates/farhelm/src/agent/CONTRACT.md:119 (R-K9R36 summary) states
  "`farhelm agent restart` always resumes and forwards the caller's consent unchanged to the owning supervisor..."
  without noting the missing-Claude-transcript fresh-start exception (CONTRACT/sessions-restart.md R-KFY26) or Grok
  Build 2.x's lookup-failure exception (R-X7AK4). In code, crates/farhelm/src/main.rs:883-890 (`refuse_restart_mode`)
  still returns "farhelm agent restart no longer takes --mode: every restart resumes the session's own conversation, so
  drop --mode..." and lines 348-352 doc comment says "Removed: every restart resumes the session's own conversation."
  Behavior is unaffected; only the spec summary and the removed-flag error message are slightly stale.
- Decision: Accepted Q5 per-item recommendation (`fix spec+code`: Very small wording alignment across one spec sentence
  and one error string; worth fixing if keeping spec and CLI wording strictly consistent, though low impact if
  discarded.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate. Planning
  priority (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining
  work see these fixes first.
- Completion criteria: Qualify R-K9R36 in crates/farhelm/src/agent/CONTRACT.md with a pointer to R-KFY26 (and R-X7AK4 if
  appropriate), and reword the retired `--mode` refusal in crates/farhelm/src/main.rs (`refuse_restart_mode` and the
  hidden `mode` arg doc comment) so it explains that Restart has one mode rather than promising every restart resumes.
  Update any CLI test matching that refusal string and run `python3 -B scripts/spec-for check`. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-spec-impl-codex-clear-test-claim-stale.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). The deleted standalone test
  `real_codex_stop_names_the_persisted_transcript_after_clear` (removed in 197fcf86) no longer exists anywhere in the
  repo. Both R-X0ZC7 (crates/farhelm-supervisor/src/service/core/INTERNALS.md:421-428) and R-EFH4B
  (CONTRACT/harness-codex.md:291-305) still list
  `test:crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs::drift_codex` in `enforced_by`
  alongside `a_pending_clear_promotes_only_its_exact_unchanged_transcript`. In conversation_rotation.rs:136-141, Codex
  `/clear` uses `BeforePrompt::Unspecified` and only checks that a resumable capture of a different conversation appears
  after the next prompt — it does not verify inside the Stop callback that the transcript file already exists on disk or
  that the old header remained intact.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: The code intentionally delegated the pending-before-file
  check to deterministic fixtures when the drift category was introduced; narrowing the two spec enforcement notes
  aligns the spec with that choice cheaply.) on the 2026-12-12 triage page (submission 1). Planning priority
  (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining work see
  these fixes first.
- Completion criteria: Either (a) remove
  `test:crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs::drift_codex` from the `enforced_by`
  lists of R-X0ZC7 (crates/farhelm-supervisor/src/service/core/INTERNALS.md) and R-EFH4B (CONTRACT/harness-codex.md) (or
  add a Coverage note explaining that `drift_codex` only exercises post-prompt rotation while the pending-before-file
  path is covered by deterministic fixtures), and run `python3 -B scripts/spec-for check`; or (b) add a real-agent
  callback-time transcript check in the drift suite if live vendor pinning is wanted. Remove the feedback file and its
  index entry.
- Execution: pending.

#### PR 04: `trailing-startup-sweep-approval-list-incomplete.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6): all 3 bundled reviewer records (s01/f1, m10/f1, m12/f4) still hold.
  INTERNALS.md:438-452 (R-7NVTN) forbids adding start-up leftover sweeps or inter-process locking without maintainer
  approval and enumerates "Approved so far" as five start-up sweeps (R-AVBFC, R-TTSY5, R-1172X, R-RNNTW, and R-45HRB
  added since the reviewed commit) and one ownership marker (R-5CNBG). Module specs and code still require unlisted
  start-up sweeps and inter-process locks: attachment reconciliation (crates/farhelm-supervisor/src/attachments.rs:442
  `reconcile_at_startup`), repo-cache sweep and permanent flocks (checkouts/INTERNALS.md R-47P4S, R-PVFKG, R-Y79FZ,
  R-VSHMY/R-WJ7CX), spare-claim cleanup and leftover build artifacts (R-X4J3N, R-RAZEW, checkouts/CONTRACT.md R-M3R89),
  trash startup recovery (checkouts/trash/INTERNALS.md R-NB8H4), launch-directory cleanup of vanished sessions' launch
  specs (R-CKFZJ), superseded agent terminal-host ending on reload (host_launch/INTERNALS.md R-SC37A — which also
  conflicts with host_handover/INTERNALS.md:319 R-AVBFC saying "this one start-up cleanup for terminal hosts"), and
  inter-process flocks/locks (R-YHVRD/R-BDJA5, R-B7QRR, R-AGGYF, state-dir locks R-KRH2Q/R-TTSY5). Note: whether each
  pre-existing sweep/lock predates the 2026-10-20 policy decision was not checked in full git history.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Reconciling the list (or stating that it covers additions
  since the policy was adopted plus naming the superseded-host cleanup) stops automated spec reviewers from flagging
  existing required behavior as unapproved.) on the 2026-12-12 triage page (submission 1). Planning priority
  (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining work see
  these fixes first.
- Completion criteria: Update R-7NVTN in INTERNALS.md to clarify the status of pre-existing startup sweeps and
  inter-process locks (either enumerating the existing checkouts, trash, attachment, launch-spec, superseded-host, and
  installation locks/sweeps with their basis, or explicitly stating that the list records approvals since the 2026-10-20
  rule and pointing to pre-existing mechanisms), link R-CH45P and R-7NVTN if helpful, and reconcile R-AVBFC's "this one
  start-up cleanup for terminal hosts" wording in crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md
  with R-SC37A. Run `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-no-subscription-rule-unreconciled.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6): both bundled sub-items (2 of 2) still hold, even after commit 70e518e46
  (#5230) clarified R-RCF9H's "agent vendor OAuth" phrasing. (1) p04/f4: CONTRACT/global.md:423-437 (R-RCF9H) states
  Farhelm "does not accept, store, or deliver agent vendor OAuth tokens, refresh tokens, or consumer subscription login
  files onto any host... on the user's behalf, for any harness" and requires maintainer approval for any such support;
  CONTRACT/environments-credentials.md:425-431 (R-DADGY) and crates/farhelm-helm/src/provisioning/CONTRACT.md:1146-1149
  (R-GWV9V) preserve a custom base image's existing authentication in the prepared snapshot and pass it to created hosts
  without reconciling with R-RCF9H. (2) c14/c5: crates/farhelm-proto/src/credentials.rs:86-96 (`check_secret`) validates
  `EndpointToken` with `check_token` (any 1-4096 visible-ASCII string), so a user can paste an OAuth token into an API
  endpoint token field and Farhelm will store and deliver it, with no explicit statement in R-RCF9H on whether arbitrary
  user-supplied endpoint tokens are out of scope. R-RCF9H explicitly requires a human-in-the-loop decision.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Both points are naturally outside Farhelm shipping
  subscription logins "on the user's behalf" (the user supplied the base image or pasted into an endpoint field), and
  stating that explicitly in the spec prevents future reviewers from misapplying the policy or inventing fragile token
  heuristics.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at the head
  of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Record the maintainer's decision in CONTRACT/global.md (R-RCF9H),
  CONTRACT/environments-credentials.md (R-DADGY), and crates/farhelm-helm/src/provisioning/CONTRACT.md (R-GWV9V):
  explicitly state whether (a) authentication baked into a user-supplied custom base image is the base author's content
  outside R-RCF9H (or instead must be stripped), and (b) user-pasted arbitrary tokens in the API endpoint token field
  are outside R-RCF9H's "on the user's behalf" rule with no heuristic token-format blocking. Run
  `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-additive-protocol-rule-false-for-launch-types.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). crates/farhelm-proto/CONTRACT.md:100-106 and 301-331 (R-GHG95, R-62WE3)
  state without exception that a new optional field with a decode default whose omission a receiver can ignore
  harmlessly is additive within a shipped protocol version because an older same-version build ignores unknown fields.
  In code, `SessionLaunch`, `CommandLaunch`, `LaunchRequest` (crates/farhelm-proto/src/session_launch.rs:86, 133, 158)
  and `NamedConversationStart`, `LaunchSelection`, `ContainerConfigWire` (crates/farhelm-proto/src/launch.rs:22, 1027,
  1097) all carry `#[serde(deny_unknown_fields)]`. crates/farhelm-proto/src/lib.rs:1338-1340 explicitly notes: "The one
  strict member is `launch` ([`SessionLaunch`] refuses unknown fields), so a new launch field is never additive: it
  needs a protocol bump." Because `ControlMsg::SessionList` carries `Vec<SessionInfo>` (each holding `launch`), an
  unbumped new launch field would cause an older same-version helm to fail decoding the entire session list and drop the
  host connection on every reconnect.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: A small spec correction prevents a developer or agent
  following the new additive-field rule from shipping an unbumped launch field that would break mixed same-version host
  connections.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at the
  head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update R-GHG95 (summary and detail) and R-62WE3 in crates/farhelm-proto/CONTRACT.md to state
  explicitly that the additive-field rule applies only to tolerantly decoded types, and that strictly decoded types (the
  launch structures under SessionLaunch/LaunchRequest, which refuse unknown fields) are never additive and always
  require a protocol version bump. Optionally add a unit test pinning which types reachable from ControlMsg/SessionInfo
  are strict vs. tolerant. Run `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-spec-text-product-parts.md`

- Outcome: `fix spec`.
- Assessment: Verified all 20 of 20 sub-items on current `main` (`04a8d5a6`): 20 confirmed still present, 0 already
  fixed, 0 covered by spec/plan/bug/filter. 1. `CONTRACT/hosts-provisioning.md` (`R-R4XDT`): summary/heading say
  automatic updates "run ... one host at a time", whereas old `P0602.1` and
  `crates/farhelm-helm/src/provisioning/automatic.rs::scan` + `service.rs::start_automatic_update` (lines 2060-2118)
  serialize only planning/admission (`automatic_update_admission` dropped before `launch_claimed_run`) and overlap up to
  `MAX_CONCURRENT_RUNS = 4` (line 74). 2. `CONTRACT/environments-sandbox-sessions.md` (`R-H5QV0`): summary/detail say
  only the automatic-creation setting skips the sandbox question and Clone uses the same path, omitting agent
  new-environment launches (`create --recipe`, recipe templates, sandbox clone) whose approval card replaces the
  size/pricing dialog (`CONTRACT/agent-cli-environments.md` `R-4DZPF`, `R-GHTWC`, `R-VC2HW`). 3. `CONTRACT/security.md`
  (`R-NBT3T`): summary says Settings allow HTTP "for a private ntfy server" (detail empty), but
  `crates/farhelm-helm/src/ntfy.rs::Config::saved` (lines 59-71) and `crates/gui/farhelm-gui/src/settings/ntfy.rs:308`
  accept `http://` for any host with no warning. 4. `CONTRACT/desktop-chrome-and-ui.md` (`R-5Q8F9`): summary/detail
  promise a cancellable loading state blocking edits after a quick-switcher template pick, directly contradicting
  `crates/gui/farhelm-gui/src/templates/INTERNALS.md` (`R-NBMCM`), `templates/dispatch.rs::pick_from_switcher` (lines
  307-340), and `launcher/view.rs::apply_batch` (`waiting_batches`, lines 1099-1111) which open New on plain prefill
  immediately. 5. `CONTRACT/environments-sandbox-sessions.md` (`R-V1F7P`, plus weaker ambiguity on `R-4S0RT`): `R-V1F7P`
  requires a reason on a row with a missing answer during bulk Delete, yet
  `crates/gui/farhelm-gui/src/session_list/bulk.rs:116-121` deliberately settles a 504 row quietly and holds back later
  rows for that environment with `AFTER_CARRIES_ON` (and `R-V1F7P`'s own `enforced_by` cites
  `bulk_tests.rs::a_504_settles_its_row_quietly_and_stops_its_environments_queue`); `session_list/attention.rs:80-84`
  similarly notes `R-4S0RT` is to be revised because sidebar attention rows offer Details rather than inline Retry. 6.
  `crates/INTERNALS.md` (`R-K4WGF`): claims `farhelm_helm::build_is_newer` "always" decides which build is newer, but
  `crates/farhelm-supervisor/src/installation/install.rs::newer_than` (lines 1475-1480, no dev-build rule) and
  `crates/farhelm-proto/src/version.rs::below_upgrade_floor` (`R-DV5XJ`, lines 21-32) compare versions in crates that
  cannot depend on `farhelm-helm`. 7. `CONTRACT/agent-cli-launch.md` (`R-NZY6Z`, `R-FE9CH`): both carry `(accepted)`
  only in their summary lines while their detail sections omit any acceptance statement (dropping `P0499.25`'s "known,
  accepted gap" for `R-NZY6Z`; adding `(accepted)` on `R-FE9CH`). 8. `CONTRACT/agent-cli-approvals.md` (`R-RS4TZ`):
  detail's acting-verb list omits `farhelm agent host add|edit|remove` (`R-P0GA9`,
  `crates/farhelm-proto/src/lib.rs::AgentVerb::is_mutating` lines 2650-2687) and `create --recipe` (`R-4DZPF`), and its
  exception list omits keyed managed-checkout create replay (`R-EQS6E`/`R-CZKAR`/`R-HNG9K`,
  `crates/farhelm-helm/src/agent_requests.rs:2434-2520`) which sibling `R-6QGPK` includes. 9.
  `CONTRACT/durability-and-upgrades.md` (`R-QQQV3`, helm half of `R-CVE73`): describes a newer helm connected to an
  older supervisor predating notification resolution (added at protocol 43), but `PROTOCOL_VERSION` is 101
  (`crates/farhelm-proto/src/lib.rs:275`) and `crates/farhelm-proto/src/io.rs:528-568` (`R-AF6SM`) refuses every
  protocol mismatch as `VersionSkew`. 10. `CONTRACT/checkouts-trash.md` (`R-W0T59`): summary says "no check compares
  device numbers otherwise", while its detail scopes that to checks against a recorded identity and
  `crates/farhelm-supervisor/src/checkout_trash.rs` (`:184`, `:196`, `:377`, `:1039`) relies on `st_dev` mount-boundary
  guards required by `R-RXSFZ`/`R-SSM0S`. 11. `CONTRACT/attachments.md` (`R-EH4TX`): summary lists only cancel and
  disconnect (Quit included), omitting the disk-stage timeout named in its own detail (line 237). 12.
  `CONTRACT/checkouts.md` (`R-QQNRA`): summary unqualifiedly promises reboot/remount support on btrfs/NFS/overlayfs for
  managed checkouts, omitting that rows without a recorded birth time (`R-FE45V`, `R-WW17C`,
  `crates/farhelm-supervisor/src/working_copies.rs::same_directory` lines 606-613 and `device_change_unconfirmed` line
  765) are refused if `st_dev` changes. 13. `CONTRACT/environments-recipes.md` (`R-M56KF`): summary/detail state "Build,
  Rebuild and Retry" are Tensorlake-only and "A container base offers none of them", contradicting `R-7Y32C` and
  `crates/gui/farhelm-gui/src/settings/recipes/places.rs:246-270` (per-place Rebuild enabled for container-image bases
  on usable container hosts; only Tensorlake snapshot actions are absent). 14. `CONTRACT/hosts-connection.md`
  (`R-8E43S`): summary widens old `P0029.6` ("never installs") to "never installs or updates", contradicting
  `CONTRACT/hosts-ui.md` `R-TSR6T` (installed desktop app's local row always offers Update). 15.
  `CONTRACT/hosts-connection.md` (`R-X43PM`): summary drops the "owned by another helm" condition, claiming every Add
  without an install identity is refused, contradicting `crates/farhelm-helm/src/provisioning.rs:5623`,
  `crates/farhelm-helm/src/provisioning/CONTRACT.md` `R-DMXPN`, and `R-FG2Z5`. 16. `CONTRACT/templates-quick-launch.md`
  (`R-ESBSE`): summary omits the moved-on exception ("unless the user pressed a key or clicked first (`R-8E0C9`)") that
  its detail (line 241) and `launcher/view.rs::apply_batch`/`apply_now` apply. 17.
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-JF74J`): detail (line 502) still cites "(the terminal area, or the
  main area with no session open)", contradicting settled `CONTRACT/templates-quick-launch.md` `R-CST41` and
  `crates/gui/farhelm-gui/src/templates/armed.rs:448-460` (centered on main area, 9 px lower on Mac). 18.
  `CONTRACT/session-creation.md` (`R-Q8HQG`, `R-EZ7S8`): `R-Q8HQG` promises a bordered alert beside Launch for every
  refused launch including quick launch and `R-EZ7S8` limits the plain line to unreadable templates/recent setups,
  contradicting `templates/CONTRACT.md` `R-XENXN`, `templates/dispatch.rs:151,317,425`, and
  `launcher/view/search.rs:835-848` (template refusals draw as a plain warning line below the command field). 19.
  `CONTRACT/sessions-restart.md` (`R-75ND8`): summary/detail still omit the accepted Codex MCP/unknown-source gap
  (`R-WB6GW` in `CONTRACT/harness-codex.md`) even though `R-3XDE5` and `R-Q6EV7` list it (and commit `65877eaec` / #5306
  recently edited `R-75ND8` for `R-X7AK4` without adding `R-WB6GW`). 20. `CONTRACT/sessions-delete.md` (`R-0H21T`):
  detail (lines 142-144) still says Delete "leaves the folder where it is" after a failed/unreconcilable archive move,
  contradicting its own summary, `R-74JV4`, and `crates/farhelm-supervisor/src/service/teardown.rs:833-856`.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Every sub-item is confirmed and most are clear
  contradictions introduced when splitting the specifications or when later behavior decisions were never folded back
  into the text. Fixing them in the specs aligns the rules with shipped behavior and settled decisions without touching
  working code—while letting you opt into a code change on any of the handful of behavioral items (such as the
  quick-switcher loading state, timed-out bulk deletion row, or plain-HTTP alert warning) if you prefer the older spec
  wording instead.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at the
  head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update all 20 verified specification inaccuracies in one or more cohesive spec-only PRs (unless
  the maintainer opts for code changes on any of the behavioral items) and run `python3 -B scripts/spec-for check`: 1.
  `CONTRACT/hosts-provisioning.md` (`R-R4XDT`): restore "plan and start" in summary/heading and state that runs overlap
  up to the fleet-wide run limit (or serialize runs if maintainer chooses code change). 2.
  `CONTRACT/environments-sandbox-sessions.md` (`R-H5QV0`): qualify summary/detail to launcher paths and cross-reference
  `R-VC2HW` for agent new-environment approval cards. 3. `CONTRACT/security.md` (`R-NBT3T`): clarify that Settings
  accept any `http://` ntfy URL (intended for private servers) and state the public-network exposure in detail (or add
  warning/restriction if maintainer chooses code change). 4. `CONTRACT/desktop-chrome-and-ui.md` (`R-5Q8F9`): reconcile
  with `templates/INTERNALS.md` `R-NBMCM` by recording the brief no-loading-state behavior as an accepted gap or
  dropping the loading-state promise (or implement the loading state if maintainer chooses code change). 5.
  `CONTRACT/environments-sandbox-sessions.md` (`R-V1F7P`, `R-4S0RT`): revise `R-V1F7P` to match the 2026-11-16
  bulk-Delete 504 behavior (settle row quietly, hold remaining environment rows with carries-on line) and clarify
  `R-4S0RT` that the sidebar links to Hosts for Retry (or change code if maintainer prefers). 6. `crates/INTERNALS.md`
  (`R-K4WGF`): scope back to the desktop updater and host list, referencing `R-DV5XJ` and the installer's version
  comparison as separate rules. 7. `CONTRACT/agent-cli-launch.md` (`R-NZY6Z`, `R-FE9CH`): add explicit "Accepted gap:"
  text in `R-NZY6Z` detail (restoring `P0499.25` wording) and align `R-FE9CH` summary/detail acceptance wording. 8.
  `CONTRACT/agent-cli-approvals.md` (`R-RS4TZ`): add `farhelm agent host add|edit|remove` (`R-P0GA9`) and
  `create --recipe` (`R-4DZPF`) to the verb list and add keyed managed-checkout replay (`R-EQS6E`/`R-CZKAR`/`R-HNG9K`)
  to the exception list. 9. `CONTRACT/durability-and-upgrades.md` (`R-QQQV3`, `R-CVE73`): retire stale `R-QQQV3` (and
  narrow `R-CVE73` to any case still reachable) since `R-AF6SM` refuses protocol-skewed supervisors. 10.
  `CONTRACT/checkouts-trash.md` (`R-W0T59`): narrow summary to checks against a recorded directory identity, noting
  mount-boundary checks belong to `R-RXSFZ`. 11. `CONTRACT/attachments.md` (`R-EH4TX`): add disk-stage timeout to
  summary to match detail. 12. `CONTRACT/checkouts.md` (`R-QQNRA`): qualify summary to checkouts recorded with a
  creation time (`R-W0T59`), noting legacy/creation-time-less refusal (`R-FE45V`, `R-WW17C`). 13.
  `CONTRACT/environments-recipes.md` (`R-M56KF`): scope "Build, Rebuild and Retry" wording to Tensorlake snapshot
  actions and cross-reference `R-7Y32C` for per-place container Rebuild. 14. `CONTRACT/hosts-connection.md` (`R-8E43S`):
  narrow summary back to "never installs" and point to `R-TSR6T` for local desktop-app Update. 15.
  `CONTRACT/hosts-connection.md` (`R-X43PM`): add the "owned by another helm" condition to summary/detail. 16.
  `CONTRACT/templates-quick-launch.md` (`R-ESBSE`): note the moved-on exception (`R-8E0C9`) in the summary. 17.
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-JF74J`): update parenthetical anchor wording to match `R-CST41`
  (main area in every connected state). 18. `CONTRACT/session-creation.md` (`R-Q8HQG`, `R-EZ7S8`): narrow `R-Q8HQG` to
  draft/helm/wake refusals and widen `R-EZ7S8` to template-refused quick launches citing `R-XENXN`. 19.
  `CONTRACT/sessions-restart.md` (`R-75ND8`): add `R-WB6GW` to the summary and detail lists of accepted tracking gaps.
  20. `CONTRACT/sessions-delete.md` (`R-0H21T`): update detail so it matches summary and `R-74JV4` (folder may already
  be at its journaled archive destination after a failed move). Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-spec-text-supervisor-modules.md`

- Outcome: `fix spec`.
- Assessment: Verified all 14 sub-items on current main (04a8d5a6): 13/14 fully confirmed, 1/14 partially addressed
  (14/14 still have remaining spec-text defects). 1. R-A9FF3 (m09/f4, crates/farhelm-supervisor/INTERNALS.md:8-33):
  PARTLY FIXED. Commits 15f6ee58e (#5226) and 2a803019f (#5245) already added `<state_dir>/agent-credentials`,
  `<state_dir>/github-token` (each 0600), and `<state_dir>/agents/` (0700) to R-A9FF3's summary and detail. Remaining
  omissions still hold: the lead-in still reads as a complete list while omitting `supervisor.lock` (core.rs:1500),
  `running-version` (app_bundle.rs:134), `desktop-supervisor.json` (managed_supervisor.rs:52,194), `attachments/`
  (attachments.rs:133), `integrations/` (pi_extension.rs:97), `spare-builds/` (spare_builder.rs:359), `container-launch`
  (container.rs:148), `checkout-preparation/` (launch.rs:2067), and legacy `snapshots/` cleanup (core.rs:4363);
  `<state_dir>/launch/` still omits `.held`/`.launched` marks and host/tab/agent launch records. 2. R-HGZ4T (m12/f6,
  crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:126-127,407-413): CONFIRMED. Summary still claims
  `accepted only from the helm's full-authority connection`; detail says only that the helm sends it over its
  full-authority connection and session-authenticated peers are refused, matching code (connection.rs:164-165,
  handlers.rs:3154-3155 accept any full-authority local peer). 3. R-CMP9H (c07/f1,
  crates/farhelm-supervisor/src/service/core/CONTRACT.md:82-83,289-295): CONFIRMED. Summary still claims
  `only the OMP launch-provenance columns clear`, omitting `codex_report_pin` (cleared in store.rs:5006
  `begin_relaunch_named` and shared across all pinned kinds per service/core/INTERNALS.md R-9KS5Z and R-7YANS;
  store.rs:4997 comment still calls it `The Codex pin`). 4. R-FMHBT (m09/f2,
  crates/farhelm-supervisor/src/agent_kind/CONTRACT.md:92-93,177-181): CONFIRMED. Summary still says unqualified
  `an existing Codex session gains --no-daemon`, dropping the legacy-session exclusion stated in its detail (:179),
  agent_kind/INTERNALS.md R-89EZQ (:188-189), and agent_kind/mod.rs:1734-1746. 5. R-SSCZG (m09/f5,
  crates/farhelm-supervisor/src/launch/INTERNALS.md:20-21,84-91): CONFIRMED. Still claims only one exception
  (agent-requested create's initial prompt) where the launch spec holds data absent from the session row, omitting named
  start / named Restart with transient argv (`create_start_argv`, core.rs:1949,9580). 6. R-QGEBR + R-T7MEZ + R-3CPK9
  (m10/l1, crates/farhelm-supervisor/src/hosts/CONTRACT.md:144-148,472-497): CONFIRMED. All three Discovery rules remain
  unscoped and contradict sibling rules R-MF7C8 (:164) and R-YMW5B (:172) and hosts/stop.rs:663-677
  (`remove_left_socket`), which unlinks gone sockets without the state lock or re-running the goneness/inode check. 7.
  R-F8MHP (m10/l2, crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md:20-21,86-91): CONFIRMED. Summary still
  says `Recursive deletion lives only in the trash module` (detail :88 has no `only`), contradicting repo_cache.rs:368
  (`std::fs::remove_dir_all`). 8. R-JT6BN (m10/f5, crates/farhelm-supervisor/src/checkouts/CONTRACT.md:106-107,258-268):
  CONFIRMED. Detail omits `ENAMETOOLONG`, which working_copies.rs:1934-1951 (`rename_refused_without_moving`) rolls back
  as an outright refusal. 9. R-0FP2B (m11/f1, crates/farhelm-supervisor/src/service/CONTRACT.md:105-106,204-206):
  CONFIRMED (and staler). Still reads `The supervisor database (version 36) holds the owner record`, while
  `SUPERVISOR_SCHEMA_VERSION` in crates/farhelm-proto/src/lib.rs:290 is now 41. 10. R-NCAFY vs R-2BBXB (m12/f2,
  crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md:231-238 vs CONTRACT.md:230-234): CONFIRMED.
  R-NCAFY (and host_tabs.rs:88-89) still give `about twenty seconds` worst case while R-2BBXB gives `40 seconds` and
  host_reclaim.rs:177-181 documents up to 40 s for the fence (up to 48 s with connect refusal). 11. R-JNRMR (m12/f3,
  crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:273-283): CONFIRMED. Parenthetical still names only
  `(today serve's reload)` as the exclusive scan, omitting the startup reclaim (`host_reclaim.rs:791`, R-ZBTJ4). 12.
  R-1P2ZG (m12/f5, crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:105,329-339): CONFIRMED. Known-gap list omits
  unrecorded startup placeholders served by an unexpected host (specified in R-DMQQK :276-288 and listed in
  session_hosts.rs:104-105). 13. R-6EKEX (m12/f7,
  crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:66-68,131-143): CONFIRMED. Reload unavailability
  causes omit a running child whose process cannot be read to pin (`Unavailability::ChildUnpinned`,
  hosts/terminal.rs:560,1792; host_handover.rs:842-845; already named in R-WQRM7 and R-1P2ZG). 14. R-E9Y4G / R-5TQY9
  (m12/f8, crates/farhelm-supervisor/src/service/status/CONTRACT.md:100-102,399-413): CONFIRMED. R-E9Y4G states
  unqualified monotonic allocation for work-start keys, whereas new sessions deliberately use
  `created_at.saturating_mul(1_000)` and only raise the allocator floor afterwards (core.rs:11893,11936-11940).
  Unverified: whether helm-side tie-breakers mask the same-second case; backward clock steps are unaffected.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Every remaining issue is a confirmed spec wording error,
  contradiction, or overstated summary where the intended behavior is already settled by the code and sibling rules.
  Fixing them is straightforward, purely textual work that keeps the module specifications trustworthy for future
  reviews and prevents false alarms during spec-compliance checks.) on the 2026-12-12 triage page (submission 1).
  Planning priority (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for
  remaining work see these fixes first.
- Completion criteria: Update the supervisor module specification files for all 14 items without changing runtime
  behavior, then run `python3 -B scripts/spec-for check`: 1. `crates/farhelm-supervisor/INTERNALS.md` (R-A9FF3): either
  enumerate the remaining state-directory entries (`supervisor.lock`, `running-version`, `desktop-supervisor.json`,
  `attachments/`, `integrations/`, `spare-builds/`, `container-launch`, `checkout-preparation/`, and the remaining
  `<state_dir>/launch/` records/marks) or qualify the summary and lead-in as non-exhaustive pointers to owning modules
  (keeping the already-added `agents/`, `agent-credentials`, and `github-token` mode constraints). 2.
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (R-HGZ4T): align summary with detail and code (accepted on a
  full-authority connection, refused on a session-authenticated connection). 3.
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md` (R-CMP9H): state that resuming restarts clear the
  launch-provenance columns including the shared report pin (`codex_report_pin`) alongside OMP's reporter asset and
  launch program. 4. `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` (R-FMHBT): restore the qualifier in the
  summary that `--no-daemon` applies to agent sessions and declared-Codex command sessions, excluding legacy sessions
  (referencing R-89EZQ). 5. `crates/farhelm-supervisor/src/launch/INTERNALS.md` (R-SSCZG): add named starts and named
  Restart with (transient argv carrying the selected conversation) as a second exception beside an agent-requested
  create's initial prompt. 6. `crates/farhelm-supervisor/src/hosts/CONTRACT.md` (R-T7MEZ, R-QGEBR, R-3CPK9): scope the
  Discovery removal rules to a running supervisor (discovery and startup reclaim) and cross-reference
  `stop-terminal-hosts` (R-MF7C8, R-YMW5B) as the unlocked exception. 7.
  `crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md` (R-F8MHP): drop the summary's false "only" (or scope to
  checkouts and archives, noting the repository-cache sweep in R-PVFKG). 8.
  `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` (R-JT6BN): add destination path too long (`ENAMETOOLONG`) to the
  outright rename-refusal list. 9. `crates/farhelm-supervisor/src/service/CONTRACT.md` (R-0FP2B): drop the stale
  parenthetical `(version 36)` or reword historically ("Schema 36 added the owner record..."). 10.
  `crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md` (R-NCAFY): reconcile the worst-case settle
  cost with R-2BBXB / `ORPHAN_RECLAIM_BUDGET` (~20 s normally, up to ~40 s when process-table reads stall, ~48 s with
  connect refusal). 11. `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (R-JNRMR): include the
  startup reclaim (R-ZBTJ4) alongside `serve`'s reload in the exclusive-scan parenthetical. 12.
  `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md` (R-1P2ZG): include unrecorded startup placeholders whose
  socket is served by an unexpected host (or cross-reference R-DMQQK). 13.
  `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md` (R-6EKEX): add a host whose running child
  cannot be read to pin (`Unavailability::ChildUnpinned`) to the reload unavailability causes. 14.
  `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (R-E9Y4G, R-5TQY9): narrow R-E9Y4G to work-start bursts and
  clarify in R-5TQY9 that a new session's initial key is a whole-second creation timestamp that raises the allocator
  floor rather than reserving monotonically. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-spec-text-helm-modules.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6): all 6 bundled sub-items plus the 1 commissioner lead still hold on main,
  with partial overlap from unlanded plan `plans/queue/host-credentials-and-cleanup.md`: (1) m05/f3:
  crates/farhelm-helm/src/store/CONTRACT.md:38-39, 79-86 (R-7D4YH) omits `own_sessions_without_asking` from its
  FULL-sync list even though store.rs:8890 writes it at FULL and `trust_revocations_commit_with_full_sync` tests it (and
  secondary note: `remember_environment_seal` also uses FULL); PR 07 of `host-credentials-and-cleanup.md` edits R-7D4YH
  for SSH credential saves but still omits `own_sessions_without_asking`. (2) m05/f4:
  crates/farhelm-helm/src/credentials/CONTRACT.md:114-115, 405-411 (R-FZTH7) says only delivery and identity adoption
  touch `hosts.tensorlake_credential_delivery`, omitting schema 107's `REMOVE_SUBSCRIPTION_LOGINS` SQL JSON edits
  (store.rs:485-518), and store/INTERNALS.md does not document that JSON coupling; PARTIALLY COVERED by unlanded
  `host-credentials-and-cleanup.md` PR 01, which adds a schema-upgrade exception to R-FZTH7 but does not update
  store/INTERNALS.md. (3) m04/f1: crates/farhelm-helm/INTERNALS.md:70-74 (R-ZAP99) says 202 Accepted is reserved for
  R-JC44E's list, omitting `POST /api/hosts/{id}/podman-probe` (`refresh_podman_probe`, hosts.rs:1851). (4) m05/l1:
  crates/farhelm-helm/src/manager/INTERNALS.md:60-61, 287-296 (R-DG7E9) lists only 3 triggers for a fresh retry ladder,
  omitting host edits (contradicting manager/CONTRACT.md R-H7FQC), provisioning attach, and Retry on a retired actor
  (R-2K0SM). (5) m05/l2: crates/farhelm-helm/src/manager/INTERNALS.md:25-26, 177-183 (R-0VR9F) and
  manager/CONTRACT.md:10 (`[[owns]]` ensure.rs) say ensure-hosts runs through the REST add path, whereas
  `ensure::ingest` runs its own batch transaction `HelmStore::ensure_ssh_hosts` (store.rs:8308) with different
  duplicate/rollback semantics. (6) m05/f2: crates/farhelm-helm/src/store/INTERNALS.md:7-8, 28-29, 92-98 (R-SQ5AE) names
  only Tensorlake rows and `SandboxDeleted`, whereas `remove_host_row` (store.rs:9232-9269) takes
  `Option<&environment::Destroyed>` and guards both Tensorlake and Podman rows. (7) Commissioner lead:
  crates/farhelm-helm/src/provisioning/CONTRACT.md:1089-1090 (R-KKKEH) cites `test:macos.rs::...` without the crate path
  (overlaps PR 04 of `host-credentials-and-cleanup.md`, which updates R-KKKEH's test reference).
- Decision: Accepted Q5 per-item recommendation (`fix spec`: All six items are confirmed, straightforward spec-text
  fixes in one crate that prevent future refactors from breaking durability, migration JSON paths, retry behavior, or
  Podman deletion guards.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan
  at the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Fix the remaining helm module spec inaccuracies in one spec-only pass (coordinating with
  `plans/queue/host-credentials-and-cleanup.md` PRs 01, 04, and 07 if still unlanded): (1) add
  `own_sessions_without_asking` (and optionally note `remember_environment_seal`) to R-7D4YH in
  crates/farhelm-helm/src/store/CONTRACT.md; (2) add the schema-migration exception to R-FZTH7 (if not already updated
  by PR 01) and document schema 107's JSON-path dependency in crates/farhelm-helm/src/store/INTERNALS.md; (3) include
  the Podman probe refresh in R-ZAP99 (crates/farhelm-helm/INTERNALS.md); (4) add host edits (R-H7FQC), provisioning
  attach, and retired-actor Retry (R-2K0SM) to R-DG7E9 (crates/farhelm-helm/src/manager/INTERNALS.md); (5) correct
  R-0VR9F and manager/CONTRACT.md's `[[owns]]` reason for ensure.rs to describe the `ensure_ssh_hosts` startup batch
  transaction; (6) generalize R-SQ5AE and the preamble in store/INTERNALS.md to cover both Tensorlake and Podman rows
  with `environment::Destroyed`; (7) qualify R-KKKEH's `enforced_by` test paths with the crate prefix in
  provisioning/CONTRACT.md. Run `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 10: `trailing-spec-text-gui-modules.md`

- Outcome: `fix spec`.
- Assessment: Confirmed: all 8/8 sub-items still hold on main (04a8d5a6), and none are fixed or covered by any unlanded
  plan in plans/queue/INDEX.md, BUGS.md, or FILTER.md. (1) R-VKBN0
  (crates/gui/farhelm-gui/src/launcher/CONTRACT.md:57-58,137-142) still claims the initial prompt is bound to a create
  key and fresh-checkout retry identity and re-read after async key minting; contradicts CONTRACT/helm-connection.md
  R-8BYNK, store/CONTRACT.md R-B403W, launcher/INTERNALS.md R-QH0VN ("The GUI sends no request keys (R-8BYNK)"), and
  launcher/request.rs:670-728 (CreateSessionBody has no key/retry field). (2) R-12H9H
  (crates/gui/farhelm-gui/src/session_list/CONTRACT.md:173-180) still claims only four surfaces ask effectively_waiting
  ("and nothing else does"), whereas session_list/selection.rs:340-342 (switch attention signal, R-B7W3Y) and
  session_pane.rs:245-253 (interaction attention) also call SessionRow::effectively_waiting. (3) R-S3PJN
  (crates/gui/farhelm-gui/src/components/CONTRACT.md:491-493) and crates/gui/clippy.toml:94,98 still list the channel
  watchdog and heartbeat as GUI-crate timer-ban exemptions, though they run in crates/farhelm-helm-client on tokio
  outside crates/gui/. (4) R-9KBGZ (crates/gui/farhelm-gui/src/components/CONTRACT.md:62,184) and host_text.rs:314 still
  say "only printable ASCII other than `<`, `(` and `)`" (which includes space 0x20), contradicting CONTRACT/security.md
  R-ZTSHZ ("also show spaces visibly") and host_text.rs:317-318 (ch.is_ascii_graphic(), escaping space as <U+0020>,
  pinned by an_identity_spells_everything_but_plain_ascii). (5) R-GV0F6
  (crates/gui/farhelm-gui/src/session_list/CONTRACT.md:106-107) summary says unconditionally "the trash mounts no timer
  or channel of its own", contradicting R-63DS4 (:110-111) and trash.rs:373 (ticker::after 3 s recheck while removing).
  (6) R-RY5HT (crates/gui/farhelm-gui/src/store/CONTRACT.md:360-361) and operations.rs:10-11 list only 6 operation-key
  kinds, omitting 10 Key variants in operations.rs:370-400 (SessionGroup, NewSessionGroup, Tunnels, Approval, Feedback,
  Trash, Credential, CustomAgent, Tab, Recipe) that deliberately avoid blocking session/host lifecycle keys. (7) R-BH250
  (crates/gui/farhelm-gui/src/templates/INTERNALS.md:134,586-591) still describes the old app's template reread on
  launcher open and Templates dialog close ("using the existing revision bump and focus return"), whereas the desktop
  app reads pushed templates directly from the store (launcher/view.rs:33-38, R-8WRYM). (8) R-AH1B8
  (crates/gui/farhelm-gui/src/templates/CONTRACT.md:60-61,165-170) still describes an old-app "Delete with no usable
  reply reports that deletion may have happened" stopgap that does not exist in templates/editor.rs:878-923 or
  operations.rs:47-49,1059-1061 and contradicts store/CONTRACT.md R-B403W.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Future work and automated spec-compliance reviews read
  these module rules as authoritative. Several of these 8 items directly contradict other active rules in the same
  module (such as claiming duplicate-launch keys or a legacy delete-recovery message exist when other rules say they do
  not), so fixing them prevents recurring false findings and bad assumptions at low effort.) on the 2026-12-12 triage
  page (submission 1). Planning priority (maintainer): queue this plan at the head of the queue as much as possible so
  spec reviewers for remaining work see these fixes first.
- Completion criteria: Update all 8 desktop GUI module spec rules (and the matching stale comments/lint message): (1)
  R-VKBN0 in crates/gui/farhelm-gui/src/launcher/CONTRACT.md to drop create-key, retry-identity, and async key-minting
  wording while keeping the single body builder requirement; (2) R-12H9H in
  crates/gui/farhelm-gui/src/session_list/CONTRACT.md to drop the false exclusivity claim or include the switch and
  interaction attention checks (R-B7W3Y); (3) R-S3PJN in crates/gui/farhelm-gui/src/components/CONTRACT.md (and
  crates/gui/clippy.toml:94,98) to remove the nonexistent GUI-crate watchdog/heartbeat exemption; (4) R-9KBGZ in
  crates/gui/farhelm-gui/src/components/CONTRACT.md (and host_text.rs:314 docstring) to say visible/graphic ASCII
  excluding space, matching R-ZTSHZ; (5) R-GV0F6 summary in crates/gui/farhelm-gui/src/session_list/CONTRACT.md to scope
  the no-timer statement to trash notices rather than contradicting R-63DS4's 3 s recheck; (6) R-RY5HT in
  crates/gui/farhelm-gui/src/store/CONTRACT.md (and operations.rs:10-11 doc) to reflect the broader key kinds including
  separate keys for tunnels, tabs, and trash; (7) R-BH250 in crates/gui/farhelm-gui/src/templates/INTERNALS.md to
  describe reading pushed templates from the store (or retire it with a history note); (8) R-AH1B8 in
  crates/gui/farhelm-gui/src/templates/CONTRACT.md to retire or rewrite to match GPUI behavior and R-B403W. Run
  `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 11: `trailing-spec-text-protocol-and-cli.md`

- Outcome: `fix spec`.
- Assessment: Confirmed: all 6/6 sub-items still hold on main (04a8d5a6), and none are fixed or covered by any unlanded
  plan in plans/queue/INDEX.md, BUGS.md, or FILTER.md. (1) R-FTXSA (crates/farhelm/src/agent/CONTRACT.md:76) still
  states "`farhelm spawn --inherit-agent` needs the helm, because every spawn waits for the user", contradicting
  CONTRACT/agent-cli-approvals.md R-RS4TZ, R-M77NW, R-050NV and CONTRACT/agent-cli-core.md R-PHYNF ("asks the user first
  unless a permission waives the card"). (2) R-DT3KE (packaging/CONTRACT.md:19-20,28-31) still claims
  FARHELM_RELEASE_BUILD "does one thing" / "does exactly one thing" (default payload downloads), omitting
  farhelm_helm::RELEASE_BUILD (crates/farhelm-helm/src/lib.rs:187), hidden `farhelm internal build-info` exact stdout
  contract (crates/farhelm/src/main.rs:1544,1964,2246), and the pre-signing gate in
  .github/workflows/sign-sums.yml:274-309 ("Prove the published farhelm is release-shaped"), which is undocumented in
  both crates/farhelm/CONTRACT.md and releasing/CONTRACT.md. (3) R-PSX9S (crates/farhelm-proto/CONTRACT.md:156-157 vs
  detail :492-498) omits from its summary line the distinct obligation in detail that a non-displacing attach refused
  for another holder returns ErrorKind::TakenOver rather than a message-matched Conflict. (4) R-MV2BV
  (crates/farhelm-proto/CONTRACT.md:633-635) still says "The types live in `farhelm_proto::tensorlake::recipes`",
  whereas crates/farhelm-proto/src/tensorlake/recipes.rs is a 4-line compatibility re-export
  (`pub use crate::recipes::*;`) and the actual definitions live in crates/farhelm-proto/src/recipes.rs (which the
  manifest claims). (5) R-EC7RJ (crates/farhelm-proto/src/launch/CONTRACT.md:112) still counts "the five reserved
  supervisor placeholders", while RESERVED_PLACEHOLDERS in crates/farhelm-proto/src/session_launch.rs:55-62 holds six
  (including ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER). (6) R-GC02T (crates/farhelm-proto/CONTRACT.md:88-89,259-265) still
  describes the handshake hello as having only two capped free-text fields (build version and host identity), whereas
  read_hello in crates/farhelm-proto/src/io.rs:516-553 also length-caps auth.session_id, auth.token (128 bytes),
  helm.expected_host_identity, helm.take_over, and helm_owner_refusal.owner_revision (256 bytes each), with role
  uncapped because it is not retained.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: These are concise spec-only corrections that close real
  documentation gaps—especially documenting the byte-exact build-info check that gates release signing and removing a
  false claim that every agent spawn waits for human approval.) on the 2026-12-12 triage page (submission 1). Planning
  priority (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining
  work see these fixes first.
- Completion criteria: Update all 6 protocol, CLI, packaging, and releasing spec points: (1) R-FTXSA in
  crates/farhelm/src/agent/CONTRACT.md to say inherited spawn needs the helm because the owning helm decides every spawn
  (approval or waiver, R-RS4TZ); (2) R-DT3KE in packaging/CONTRACT.md to note the release-build mark is also reported by
  `farhelm internal build-info` for release validation, and add rules in crates/farhelm/CONTRACT.md and
  releasing/CONTRACT.md covering `farhelm internal build-info`'s exact output contract and sign-sums.yml's pre-signing
  release-shape check; (3) R-PSX9S in crates/farhelm-proto/CONTRACT.md to surface the ErrorKind::TakenOver obligation
  for refused non-displacing attaches in the summary (or split into its own rule); (4) R-MV2BV in
  crates/farhelm-proto/CONTRACT.md to point to `farhelm_proto::recipes` (noting `tensorlake::recipes` as a compatibility
  re-export); (5) R-EC7RJ in crates/farhelm-proto/src/launch/CONTRACT.md to drop the hardcoded count "five" in favor of
  the shared reserved placeholder list; (6) R-GC02T in crates/farhelm-proto/CONTRACT.md to cover all retained text
  fields of the hello and their caps rather than counting two. Run `python3 -B scripts/spec-for check`. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 12: `trailing-direct-agent-spec-summary-mismatches.md`

- Outcome: `fix spec`.
- Assessment: Partly correct on main (04a8d5a6): of the 10 tracked rule items (excluding R-Z6HX9 already noted fixed in
  the file's TLDR, and noting g15/f8's three manifest omissions in launch/CONTRACT.md, host_launch/CONTRACT.md, and
  host_handover/CONTRACT.md are tracked separately in trailing-module-manifests-under-declare.md), 1 is already fixed on
  main, 2 are covered by unlanded plans in plans/queue/INDEX.md, and 7 still hold and remain uncovered. Already fixed on
  main (1/10): - R-89Q4W (g20/l1, crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:12-15): commit c1beab44c (#5284)
  changed "none of ours relayed without its turn's start" to "no prompt relayed without its turn's start" (further
  refined in 9b2ddc5f8 / #5287 to "no prompt relayed to the ready agent without its turn's start"), now matching detail
  (:94-96). Covered by unlanded plans (2/10): - R-HQJ57 (g15/f8,
  crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md:77-78 vs :353-355):
  plans/queue/agent-run-cleanup.md PR 02 ("Must change", lines 849-875) explicitly rewrites both the summary line and
  detail of R-HQJ57 to separate terminal-host convergence from agent_host recovery (R-1PMHJ). - R-3K9DF (slash/l13,
  crates/gui/farhelm-gui/src/components/CONTRACT.md:60-61 vs :167-170): plans/queue/slash-command-selection.md PR 02
  (lines 492-503) and plans/queue/prompt-history-drafts.md PR 01 (lines 341-350) both explicitly rewrite R-3K9DF's
  summary line to include the direct-agent prompt editor exception. Still hold and uncovered (7/10): - R-M3TA9 (g10/f1,
  crates/farhelm-supervisor/src/hosts/CONTRACT.md:160-161 vs :538-543): summary omits that on a refused directory, the
  other directory's hosts are still stopped and the refusal fails the run. - R-B2T5W (g10/f1,
  crates/farhelm-supervisor/src/hosts/CONTRACT.md:162-163 vs :553-563): summary omits that stop uses its own client with
  a fixed version-1 codec rather than the terminal client's codec. - R-77XBE (g11/f1,
  crates/farhelm-proto/src/direct_agent/CONTRACT.md:40-41 vs :139-142): summary omits the detail's non-empty lower bound
  ("A permission request offers at least one option", enforced in crates/farhelm-proto/src/direct_agent.rs:611-613). -
  R-E956A (g15/f8, crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md:46-48 vs :242-243): summary
  states Restart reads history after stopping, omitting detail's direct-agent reversal (copies transcript before
  stopping and waits for nothing, R-KTME5). - R-3CZP5 (clear/f3,
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:199-200 vs :478,496-497): summary says "An unrestricted mode
  latches YOLO for the run", whereas detail and acp.rs:1203-1211 require a switch (repeating the already-recorded mode
  latches nothing); agent-launch-and-mode.md does not edit R-3CZP5's text. - R-QHC43 vs R-BWGME (slash/l14,
  CONTRACT/direct-agents.md:250-251 and website/src/content/docs/docs/using/work-in-a-session.mdx:299-302 vs
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:532-533 and acp.rs:921-943,1089-1109,1405-1434,2857-2875):
  R-QHC43 and the user docs promise unqualifiedly that `/model` and `/effort` choices survive `/clear` and Restart uses
  the launch settings, whereas R-BWGME and acp.rs warn and leave the agent's own setting if the new/restarted
  conversation does not offer that choice. - R-A6JEC (ready/r10,
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:193-196 vs :405-407): summary omits the detail's
  preservation/ordering obligation that a `session/load` replay replaces the carried transcript only after the current
  run's checkout-preparation notices, which stay (R-20EX4).
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Farhelm's spec-routing workflow directs contributors and
  reviewers to rely on summary lines first, so detail-only obligations and summary reversals (especially the fixed-codec
  host-stop rule, the YOLO switch distinction, and the checkout-notice ordering rule) are easy traps for future edits,
  and the model/effort fallback wording affects the user-facing docs page directly. Fixing all 7 remaining items is
  small and low risk.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at
  the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update the 7 remaining uncovered spec mismatches (dropping the already-fixed R-89Q4W and leaving
  R-HQJ57 and R-3K9DF to their queued plans agent-run-cleanup.md, slash-command-selection.md, and
  prompt-history-drafts.md): (1) R-M3TA9 summary in crates/farhelm-supervisor/src/hosts/CONTRACT.md to note that a
  refused directory fails the run while still stopping the other directory's hosts; (2) R-B2T5W summary in
  crates/farhelm-supervisor/src/hosts/CONTRACT.md to note the separate client with a fixed version-1 codec; (3) R-77XBE
  summary in crates/farhelm-proto/src/direct_agent/CONTRACT.md to state that permission requests carry at least one
  option; (4) R-E956A summary in crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md to note the
  direct-agent exception (copying transcript before stop, waiting for nothing); (5) R-3CZP5 summary in
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md to state "A switch to an unrestricted mode latches YOLO"
  (repeating an already-recorded mode does not); (6) CONTRACT/direct-agents.md R-QHC43 and
  website/src/content/docs/docs/using/work-in-a-session.mdx to qualify `/model` and `/effort` survival on `/clear` (and
  launch settings on Restart) with the warning-and-fallback behavior when the new conversation does not offer that
  choice (aligning with R-BWGME); (7) R-A6JEC summary in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md to note
  that checkout-preparation notices stay ahead of a load's replay. Run `python3 -B scripts/spec-for check`. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 13: `trailing-spawn-relay-budget.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). In crates/SHARED/agent-relay.md, R-MT5QX (summary lines 96-99, detail lines
  484-489) says the supervisor relay checks only bounds on a create's launch flags (64 KiB), host name, template names,
  and spawn inheritance, and R-N51DP (summary lines 100-101, detail lines 499-500) says the 64 KiB create-field
  allowance covers "the flags' JSON" for an agent create. In crates/farhelm-supervisor/src/service/handlers.rs:3881-3917
  and 4123-4137 (validate_agent_verb / validate_create_fields), AgentVerb::Create actually: (1) rejects host.is_some()
  when spawn.is_some() (lines 3893-3897); (2) validates conversation via validate_named_conversation (lines 3899-3901);
  (3) sums serde_json::to_string(edits).len() + spawn.parent.len() and enforces CREATE_FIELD_CAP (64 KiB) on that
  combined total (lines 3905-3916, 4123-4129); and (4) bounds intent_key separately against INTENT_KEY_CAP and non-empty
  (lines 4130-4137). SpawnPlacement::parent is separate from edits on the wire
  (crates/farhelm-proto/src/lib.rs:2773-2774) and distinct from launch flags in crates/farhelm/src/agent/CONTRACT.md:72
  (R-25XFK). No runtime bug; this is a pure spec-accuracy discrepancy in crates/SHARED/agent-relay.md.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: It is a tiny, zero-risk spec-only edit that keeps the
  internal relay contract accurate so future reviews do not trip over the same mismatch.) on the 2026-12-12 triage page
  (submission 1). Planning priority (maintainer): queue this plan at the head of the queue as much as possible so spec
  reviewers for remaining work see these fixes first.
- Completion criteria: Update R-MT5QX and R-N51DP (both summary and detail sections) in crates/SHARED/agent-relay.md so
  they accurately state all pre-relay checks on AgentVerb::Create (refusing --host on spawn, validating --conversation,
  bounding intent_key separately, and checking spawn inheritance) and clarify that the 64 KiB create-field cap sums the
  launch flags' JSON plus any spawn --parent length. Run `python3 -B scripts/spec-for check`. Remove the feedback file
  and its index entry.
- Execution: pending.

#### PR 14: `trailing-interrupt-wait-contract.md`

- Outcome: `fix spec`.
- Assessment: Confirmed in specs and code on main (04a8d5a6). CONTRACT/direct-agents.md R-ATSYP (lines 36-40,163-164)
  defers "when such a prompt still waits" for mid-turn agents to CONTRACT/harness-antigravity.md R-7SXR6. R-7SXR6 (lines
  67-68,227-231) states only the pending-permission wait ("While a permission request is pending, a prompt waits as for
  any agent") and omits that a prompt also waits after the user cancels/interrupts the open turn—even though R-7SXR6's
  own `enforced_by` list (line 235) cites `prompts_wait_while_a_permission_is_pending_or_a_cancel_was_sent`. Meanwhile,
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md R-S4ME6 (lines 225-228,675-677) explicitly requires "Nothing
  goes after a cancel was sent on the turn either: the turn must end as cancelled when the agent says so, not as
  finished under a newer prompt; held prompts go when it has",
  crates/farhelm-supervisor/src/direct_agent/acp.rs:1620-1628 enforces `!turn.cancel_sent`, and
  website/src/content/docs/docs/using/work-in-a-session.mdx:241-243 already documents this wait to users. Not
  covered_plan: plans/queue/queued-prompt-delivery.md PR 01 updates R-ATSYP for stale Escape retractions, not R-7SXR6
  for post-cancel waits. Spec-only omission -> needs_decision (clearly_settled applies only to fix code with no spec
  change).
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Adding one sentence to the Antigravity product rule is a
  tiny spec-only clarification that removes an internal contradiction between the product spec and the test it already
  cites.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at the head of
  the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update R-7SXR6 in CONTRACT/harness-antigravity.md (detail section, and summary plural 'exceptions
  in detail' if appropriate) to state that after a cancel/interrupt is sent on the open turn, a follow-up prompt also
  waits until that cancelled turn finishes, matching R-S4ME6 and the already-cited test
  `prompts_wait_while_a_permission_is_pending_or_a_cancel_was_sent`. Run `python3 -B scripts/spec-for check`. Remove the
  feedback file and its index entry.
- Execution: pending.

## Implementation outline and requirement sources

Keep the three requirement sources below distinct during execution and review:

1. **Maintainer requests and settled decisions:** The verbatim `TRIAGE_OUTCOMES.md` entries and 2026-12-13 planning
   decisions in `## Decisions already made`, plus the approved rule texts in `## Spec compliance`. Only the maintainer
   (or a `## Decisions` entry added later) may relax or reverse these.
2. **Binding repository constraints:** `AGENTS.md` (especially "The live install is off-limits", "Sharing the machine
   with other agents", "Code rules", "Conventional Commits", "Changelog fragments", and "Tests and validation"),
   `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md`,
   `review_feedback_queue/.agents/execute-outcomes.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
   `.agents/test-evidence.md`, `.agents/test-authoring.md` (whenever changing tests or fixtures), and every applicable
   module spec in `## Spec compliance`.
3. **Planner-proposed implementation outline (below):** Repository-grounded guidance from the fresh-context planning
   scope review, identifying existing mechanisms to reuse, traps to avoid, and stack ordering. The executor may replace
   or simplify planner-proposed mechanics when a smaller coherent design still satisfies all maintainer decisions and
   binding constraints (logging consequential choices as `DECISION`).

### Planner-proposed outline and reuse guidance

The drafted 14-PR plan introduces no new runtime subsystem and properly follows the repo's one-PR-per-triage-outcome
rule, but has several concrete simplifications and plan-hygiene fixes: drop PR 06's optional unit test (reusing existing
farhelm-proto tolerance/strictness tests) and state R-GHG95 structurally rather than listing only
SessionLaunch/LaunchRequest (missing SpawnPlacement/TemplateShortcutEdit/TemplateFields); commit PR 03 to spec-only
option (a); avoid duplicating child-module lists in R-A9FF3 and active rules in R-BH250/R-AH1B8 (retire via spec-lore/);
fold ErrorKind::TakenOver into R-PSX9S's summary instead of splitting; add missed sibling rule R-AZYTS (and main.rs:343
doc) to PR 02 so rewording refuse_restart_mode does not violate R-AZYTS; add explicit reconciliation guidance in PR 09
for R-FZTH7/R-KKKEH/R-7D4YH overlapping in-flight host-credentials-and-cleanup.md; and fix draft.md's spec-for routing
command to drop ~25 unedited implementation files and include 4 missed edited paths. One genuine unresolved close call
remains for the maintainer on approval-gated R-7NVTN (post-2026-10-20 scoping vs. full enumeration).

Repository-grounded 14-PR stack (one draft PR per triaged outcome per review_feedback_queue/.agents/execute-outcomes.md;
each PR also moves its entry from TRIAGE_OUTCOMES.md to TRIAGE_OUTCOMES_ARCHIVE.md and removes its
review_feedback_queue/ file and index entry, and runs `python3 -B scripts/spec-for check` + `dprint check`):

- PR 01 (`trailing-uninstall-stop-kills-hosts-summary-says-never.md`): Edit
  `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-VN3V4` summary) to qualify "never" with Linux uninstall
  (`R-69HF6`/`R-VFTYR`).
- PR 02 (`trailing-restart-always-resumes-text-stale.md`): Edit `crates/farhelm/src/agent/CONTRACT.md` (`R-K9R36` AND
  sibling `R-AZYTS`, which currently requires the refusal to say "every restart resumes") and
  `crates/farhelm/src/main.rs` (`AgentCmd::Restart` doc at `:343`, hidden `mode` arg doc at `:348-352`,
  `refuse_restart_mode` at `:883-890`). Reuse existing
  `crates/farhelm/src/main.rs::agent_restart_refuses_the_removed_mode_flag_by_name` (`:3766`, already asserts only
  `no longer takes --mode` and `drop --mode`).
- PR 03 (`trailing-spec-impl-codex-clear-test-claim-stale.md`): Option (a) only — edit `enforced_by` (or add a
  `Coverage:` note) on `R-X0ZC7` (`crates/farhelm-supervisor/src/service/core/INTERNALS.md`) and `R-EFH4B`
  (`CONTRACT/harness-codex.md`) to drop the false claim on `conversation_rotation.rs::drift_codex`, relying on existing
  deterministic fixture `a_pending_clear_promotes_only_its_exact_unchanged_transcript`. Do not add a new real-agent
  drift test.
- PR 04 (`trailing-startup-sweep-approval-list-incomplete.md`): Edit `INTERNALS.md` (`R-7NVTN`, per maintainer's choice
  on post-2026-10-20 scoping vs. full enumeration) and
  `crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md` (`R-AVBFC`, reconciling "this one start-up
  cleanup" with `R-SC37A`).
- PR 05 (`trailing-no-subscription-rule-unreconciled.md`): Edit `CONTRACT/global.md` (`R-RCF9H`),
  `CONTRACT/environments-credentials.md` (`R-DADGY`), and `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-GWV9V`)
  to state that user-supplied custom base image auth and user-pasted endpoint tokens are outside Farhelm's "on the
  user's behalf" rule.
- PR 06 (`trailing-additive-protocol-rule-false-for-launch-types.md`): Spec-only edit to
  `crates/farhelm-proto/CONTRACT.md` (`R-GHG95`, `R-62WE3`) stating structurally that the additive rule applies only to
  tolerantly decoded types (no `#[serde(deny_unknown_fields)]`), naming both `SessionLaunch`/`LaunchRequest` and strict
  `AgentVerb` payloads (`SpawnPlacement`, `TemplateShortcutEdit`, `TemplateFields`). Drop the optional unit test; reuse
  existing tests in `crates/farhelm-proto/src/lib.rs`
  (`session_list_with_unknown_field_inside_session_decodes_through_parse_control`,
  `todays_messages_decode_under_a_later_same_version_decoder`) and
  `launch.rs::structured_selection_rejects_unknown_fields`.
- PR 07 (`trailing-spec-text-product-parts.md`): Spec-only edits across the 20 verified rules in
  `CONTRACT/{hosts-provisioning,environments-sandbox-sessions,security,desktop-chrome-and-ui,agent-cli-launch,agent-cli-approvals,durability-and-upgrades,checkouts-trash,attachments,checkouts,environments-recipes,hosts-connection,templates-quick-launch,session-creation,sessions-restart,sessions-delete}.md`,
  `crates/INTERNALS.md` (`R-K4WGF`), and `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-JF74J`); record
  `retired: R-QQQV3` in `spec-lore/HISTORY.md` when retiring `R-QQQV3`.
- PR 08 (`trailing-spec-text-supervisor-modules.md`): Spec-only edits across all 14 supervisor module rules in
  `crates/farhelm-supervisor/INTERNALS.md` (`R-A9FF3` — prefer non-exhaustive pointers keeping the 0700/0600 mode
  constraints), `src/agent_kind/CONTRACT.md` (`R-FMHBT`), `src/launch/INTERNALS.md` (`R-SSCZG`), `src/hosts/CONTRACT.md`
  (`R-T7MEZ`, `R-QGEBR`, `R-3CPK9`), `src/checkouts/CONTRACT.md` (`R-JT6BN`), `src/checkouts/trash/INTERNALS.md`
  (`R-F8MHP`), `src/service/CONTRACT.md` (`R-0FP2B`), `src/service/core/CONTRACT.md` (`R-CMP9H`),
  `src/service/core/host_handover/{CONTRACT,INTERNALS}.md` (`R-6EKEX`, `R-NCAFY`),
  `src/service/core/host_launch/CONTRACT.md` (`R-JNRMR`), `src/service/sweep/CONTRACT.md` (`R-HGZ4T`, `R-1P2ZG`), and
  `src/service/status/CONTRACT.md` (`R-E9Y4G`, `R-5TQY9`).
- PR 09 (`trailing-spec-text-helm-modules.md`): Spec-only edits across `crates/farhelm-helm/INTERNALS.md` (`R-ZAP99`),
  `src/store/CONTRACT.md` (`R-7D4YH`), `src/store/INTERNALS.md` (schema 107 JSON-path coupling + `R-SQ5AE`),
  `src/credentials/CONTRACT.md` (`R-FZTH7`), `src/manager/INTERNALS.md` (`R-DG7E9`, `R-0VR9F`),
  `src/manager/CONTRACT.md` (`[[owns]]` reason for `ensure.rs`), and `src/provisioning/CONTRACT.md` (`R-KKKEH`).
  Reconcile `R-FZTH7`, `R-KKKEH`, and `R-7D4YH` against current `main` in case in-flight
  `host-credentials-and-cleanup.md` (PRs 01, 04, 07) lands first.
- PR 10 (`trailing-spec-text-gui-modules.md`): Edit
  `crates/gui/farhelm-gui/src/{launcher,session_list,components,store,templates}/CONTRACT.md`, `templates/INTERNALS.md`,
  `crates/gui/clippy.toml` (`:94,98`), `crates/gui/farhelm-gui/src/host_text.rs` (`:314` docstring), and
  `crates/gui/farhelm-gui/src/operations.rs` (`:10-11` doc). Retire obsolete old-app rules `R-BH250` and `R-AH1B8` via
  `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md` rather than duplicating `R-8WRYM` and `R-B403W`.
- PR 11 (`trailing-spec-text-protocol-and-cli.md`): Spec-only edits to `crates/farhelm/src/agent/CONTRACT.md`
  (`R-FTXSA`), `packaging/CONTRACT.md` (`R-DT3KE`), `crates/farhelm/CONTRACT.md` (new `farhelm internal build-info` rule
  citing existing `crates/farhelm/tests/build_info_cli.rs::build_info_reports_an_unmarked_test_build` and
  `crates/farhelm/src/main.rs::build_info_renders_a_marked_build_exactly`), `releasing/CONTRACT.md` (new pre-signing
  release-shape rule citing `.github/workflows/sign-sums.yml::Prove the published farhelm is release-shaped`),
  `crates/farhelm-proto/CONTRACT.md` (`R-PSX9S` summary clause instead of splitting, `R-MV2BV`, `R-GC02T`), and
  `crates/farhelm-proto/src/launch/CONTRACT.md` (`R-EC7RJ`).
- PR 12 (`trailing-direct-agent-spec-summary-mismatches.md`): Edit the 7 uncovered items in
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md` (`R-M3TA9`, `R-B2T5W`),
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-77XBE`),
  `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` (`R-E956A`),
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-3CZP5`, `R-A6JEC`), `CONTRACT/direct-agents.md`
  (`R-QHC43`), and `website/src/content/docs/docs/using/work-in-a-session.mdx` (`:299-302`, following
  `website/EDITORIAL_RULES.md`, no preview server in unattended run). Leave `R-89Q4W` (fixed), `R-HQJ57`, and `R-3K9DF`
  to their queued plans.
- PR 13 (`trailing-spawn-relay-budget.md`): Spec-only edits to `crates/SHARED/agent-relay.md` (`R-MT5QX`, `R-N51DP`)
  matching `crates/farhelm-supervisor/src/service/handlers.rs::validate_agent_verb` (`:3881-3917`) and
  `validate_create_fields` (`:4123-4137`).
- PR 14 (`trailing-interrupt-wait-contract.md`): Spec-only edit to `CONTRACT/harness-antigravity.md` (`R-7SXR6`) adding
  post-cancel prompt wait to match `R-S4ME6` and already-cited
  `prompts_wait_while_a_permission_is_pending_or_a_cancel_was_sent`.
- Planning routing fix: Trim ~25 unedited source/script paths from `draft.md`'s `scripts/spec-for` command and add the 4
  missing edited paths (`INTERNALS.md`, `crates/farhelm-helm/src/manager/CONTRACT.md`,
  `crates/gui/farhelm-gui/src/host_text.rs`, `crates/gui/farhelm-gui/src/operations.rs`).

## Scope reassessment

Before implementing any substantial departure from the planner-proposed outline — for example a new parser, registry,
recovery protocol, compatibility layer, a new mechanism duplicating an existing one, or an unplanned generalization —
run a fresh-context review at your own model and effort with this exact charter:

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

Supply the maintainer's request and settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Reuse an existing review checkpoint where it can answer this question rather than adding extra
swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task, and if discovered mid-unit they must leave that part unimplemented and report the dependency honestly.

## Checkout check

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never walk past it to an enclosing checkout) has a remote pointing to
`scode/farhelm` on GitHub (SSH or HTTPS, with or without `.git`). If it does not, stop before the resume protocol, write
nothing (not even a log), and report the wrong checkout. Every project file path in this goal file is relative to the
root of the checkout you are running in.

## Resume protocol

Right after the checkout check (and after claiming the plan and reading the freshly fetched plan file from `main@origin`
with any `## Decisions`), obtain this plan's record directory with `cargo xtask records path plan/spec-text-accuracy`
(`plans/.agents/outside-files.md`, "Files outside the repository"). Its `log.md` is this plan's working log — never
create a log file beside the checkout. Invoke the `agent-resumeable` skill on that `log.md` path. If `log.md` already
exists or open `plan/spec-text-accuracy/*` PRs exist on GitHub, read the entire log, all open
`plan/spec-text-accuracy/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against GitHub (GitHub is
authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`, "Executing one
plan", step 7 before doing new work. If neither exists, this is a fresh start.

## Execution mode

**No-workhorse mode** (explicit maintainer choice on 2026-12-13). Do not send any unit of your own decomposition to a
weaker model or lower effort than your own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point; if `scode-galaxy-brain` is already active when this run starts, this
explicit choice is the maintainer's instruction to stop it.

Same-model, same-effort sub-agents are allowed whenever they are likely to finish the work sooner without costing
quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and merging results back if
needed; you still own the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, the cold reads of Blocked questions and reports, and the mandatory
spec-compliance reviews — are exempt from any delegation restriction and run as fresh-context, read-only native
sub-agents at your own model. The per-PR review gate below runs at its demanded model and effort, and scope reassessment
runs at your own model and effort. When a demanded model is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan". Build a single linear stack based
  on `main@origin` (or on this plan's own open `plan/spec-text-accuracy/*` PRs when resuming, after a careful rebase
  onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/spec-text-accuracy/<nn>-<short-name>` (for example `plan/spec-text-accuracy/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/spec-text-accuracy/*` bookmark, run `scripts/plans-queue.py --repo scode/farhelm status`
  and confirm this plan's line still carries your claim ID, then push records
  (`cargo xtask records push plan/spec-text-accuracy executor -m 'push <bookmark>'`), then push the bookmark, and log
  the pushed commit ID in `plan/spec-text-accuracy`'s `log.md` (`plans/.agents/executing.md`, step 9).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` when touching tests or fixtures).
  Note that `## Release note` below is for release curation, not a substitute for per-PR changelog fragments
  (`plans/.agents/executing.md`, step 8).
- Record each PR's jj change ID and bookmark in its graduated `TRIAGE_OUTCOMES_ARCHIVE.md` entry before creating the PR,
  then backfill the draft PR URL into the same commit and re-push via `jjstack amend`.

## Review gate

Before finishing any PR in the stack, run an independent review as an explicit demand: a **single fresh-context Opus 5.5
agent at high effort** (no skill, no swarm) with this complete general charter: review the PR's changes for general
correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design
(whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to a named file in the executor's scratch directory, most severe first, with
the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Launch the reviewer natively if Opus 5.5 at high effort is available as a native sub-agent, otherwise through
`scode-harness-shellout` (never hardcode a CLI command here; follow that skill's harness files). Give the reviewer the
full charter above, the repo root resolved at run time, the commit range or bookmark to review, the relevant acceptance
criteria (and `.agents/test-authoring.md` verbatim when the PR changes tests or fixtures), and a private findings file
path in your scratch directory. Address what it finds before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved via `realpath` at run time; requires `deno`)
per `scode-build-goal`, "Resource watchdog" and `plans/.agents/outside-files.md`, "Files outside the repository".

- **Status file:** `farhelm-plan-spec-text-accuracy-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/spec-text-accuracy` record directory.
- **Watched paths (`--path`):** the executing checkout root, your home directory, the system temp directory (`/tmp`),
  the directory holding the status file, your session scratch directory, and any worktree or build directory later
  created on another filesystem (restart the sampler with it added). Sampling interval: 60 seconds; default alert
  thresholds.
- **Verification and operation:** Verify the mechanism first on throwaway status files in your scratch directory
  (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`), then stop the throwaway runs. Arm observer
  first, then sampler (Claude Code Monitor tools at 30-minute timeout, Codex `skillette-codex-wake-on-exit`, or plain
  background fallback if neither mechanism is available or verification fails). Run `watchdog check --status <file>`
  before every new workload launch and at natural boundaries. On `ALERT`, `WORSE`, `STALE`, or `ERROR`, pause new
  launches immediately and reclaim owned worktrees/caches or restart a dead/hung sampler before resuming. Record monitor
  handles, watched paths, and delivery mode in `log.md`, reconcile any fresh earlier sampler on resume, and stop owned
  monitors when done.

## Decision logging

Log major design and implementation decisions in `plan/spec-text-accuracy`'s `log.md` as they happen with a scannable
`DECISION` label and the alternatives considered, especially choices that could reasonably have gone another way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation: no direct questions, no harness question
tool prompts, no offers of extra work, and no turns left waiting for confirmation (`plans/AGENTS.md`, "Unattended means
no questions").

- **Routine implementation forks** within the agreed scope, settled decisions, and module specs are yours to decide:
  pick the simplest option that fits, log it as `DECISION`, and keep going. Remove unnecessary planner-invented
  machinery when the requested behavior and repository constraints still hold.
- **Decisions only the maintainer can make** — a material scope expansion, a weakened guarantee, an omitted required
  behavior, an unlisted product-rule or approval-gated rule change, a rebase conflict needing a design choice, or an
  unexpectedly complex fix that trips the execution complexity gate — must **block** per `plans/.agents/executing.md`,
  "Executing one plan", step 10: push consistent work, write a clear maintainer-facing question (cold-read by a
  sub-agent for completeness and public-repo hygiene), push records, run `queue block`, and close. Never log a required
  authorization as a `DECISION`.
- **Notes and possible follow-ups** are never questions or blocks: record them as statements in the closing report
  (`plans/.agents/executing.md`, step 11).

## Done criterion

This goal is done when the linear stack of open draft `plan/spec-text-accuracy/*` PRs (open, not ready, not merged)
covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/agent-cli-approvals.md CONTRACT/agent-cli-core.md CONTRACT/agent-cli-environments.md CONTRACT/agent-cli-launch.md CONTRACT/attachments.md CONTRACT/checkouts-trash.md CONTRACT/checkouts.md CONTRACT/desktop-chrome-and-ui.md CONTRACT/direct-agents.md CONTRACT/durability-and-upgrades.md CONTRACT/environments-credentials.md CONTRACT/environments-recipes.md CONTRACT/environments-sandbox-sessions.md CONTRACT/global.md CONTRACT/harness-antigravity.md CONTRACT/harness-codex.md CONTRACT/helm-connection.md CONTRACT/hosts-connection.md CONTRACT/hosts-provisioning.md CONTRACT/hosts-ui.md CONTRACT/security.md CONTRACT/session-creation.md CONTRACT/sessions-delete.md CONTRACT/sessions-restart.md CONTRACT/templates-quick-launch.md crates/INTERNALS.md crates/SHARED/agent-relay.md crates/farhelm-helm/INTERNALS.md crates/farhelm-helm/src/agent_requests.rs crates/farhelm-helm/src/credentials/CONTRACT.md crates/farhelm-helm/src/lib.rs crates/farhelm-helm/src/manager/INTERNALS.md crates/farhelm-helm/src/ntfy.rs crates/farhelm-helm/src/provisioning.rs crates/farhelm-helm/src/provisioning/CONTRACT.md crates/farhelm-helm/src/provisioning/automatic.rs crates/farhelm-helm/src/store/CONTRACT.md crates/farhelm-helm/src/store/INTERNALS.md crates/farhelm-proto/CONTRACT.md crates/farhelm-proto/src/credentials.rs crates/farhelm-proto/src/direct_agent.rs crates/farhelm-proto/src/direct_agent/CONTRACT.md crates/farhelm-proto/src/io.rs crates/farhelm-proto/src/launch.rs crates/farhelm-proto/src/launch/CONTRACT.md crates/farhelm-proto/src/lib.rs crates/farhelm-proto/src/recipes.rs crates/farhelm-proto/src/session_launch.rs crates/farhelm-proto/src/tensorlake/recipes.rs crates/farhelm-proto/src/version.rs crates/farhelm-supervisor/INTERNALS.md crates/farhelm-supervisor/src/agent_kind/CONTRACT.md crates/farhelm-supervisor/src/attachments.rs crates/farhelm-supervisor/src/checkout_trash.rs crates/farhelm-supervisor/src/checkouts/CONTRACT.md crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md crates/farhelm-supervisor/src/direct_agent/CONTRACT.md crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/hosts/CONTRACT.md crates/farhelm-supervisor/src/installation/install.rs crates/farhelm-supervisor/src/launch/INTERNALS.md crates/farhelm-supervisor/src/service/CONTRACT.md crates/farhelm-supervisor/src/service/core/CONTRACT.md crates/farhelm-supervisor/src/service/core/INTERNALS.md crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md crates/farhelm-supervisor/src/service/handlers.rs crates/farhelm-supervisor/src/service/status/CONTRACT.md crates/farhelm-supervisor/src/service/sweep/CONTRACT.md crates/farhelm-supervisor/src/service/teardown.rs crates/farhelm-supervisor/src/working_copies.rs crates/farhelm/CONTRACT.md crates/farhelm/src/agent/CONTRACT.md crates/farhelm/src/main.rs crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs crates/gui/clippy.toml crates/gui/farhelm-gui/src/components/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md crates/gui/farhelm-gui/src/launcher/CONTRACT.md crates/gui/farhelm-gui/src/layers/CONTRACT.md crates/gui/farhelm-gui/src/session_list/CONTRACT.md crates/gui/farhelm-gui/src/session_list/bulk.rs crates/gui/farhelm-gui/src/settings/ntfy.rs crates/gui/farhelm-gui/src/settings/recipes/places.rs crates/gui/farhelm-gui/src/store/CONTRACT.md crates/gui/farhelm-gui/src/templates/CONTRACT.md crates/gui/farhelm-gui/src/templates/INTERNALS.md crates/gui/farhelm-gui/src/templates/armed.rs packaging/CONTRACT.md releasing/CONTRACT.md scripts/spec-for website/src/content/docs/docs/using/work-in-a-session.mdx
```

### Must honor

- R-STXSN (INTERNALS.md): surface product-vs-module conflicts instead of silently resolving them.
- R-SMCM7 (INTERNALS.md): treat confirmed and unconfirmed rules alike as authoritative.
- R-F64VS (INTERNALS.md): raise conflicts with maintainer-confirmed decisions before changing them.
- R-4DGJ9 (INTERNALS.md): reconcile detailed contracts and history when a confirmed decision changes.
- R-JF35D (INTERNALS.md): keep CLI command, subcommand, and flag mentions synchronized across specs.
- R-CH45P (INTERNALS.md): keep leftover-file non-leak policy consistent with R-7NVTN.
- R-AXJCJ (CONTRACT/global.md): keep the local-machine no-install rule consistent with R-8E43S.
- R-BA5NJ (CONTRACT/agent-cli-launch.md): keep retired `agent restart --mode` refused naming its replacement (dropping
  `--mode`).
- R-CRBR1 (CONTRACT/agent-cli-core.md): keep `farhelm agent restart` taking an explicit target and `--stop-if-running`.
- R-B9YFG (CONTRACT/agent-cli-core.md): keep `farhelm agent restart` running only the target's stored launch.
- R-PHYNF (CONTRACT/agent-cli-core.md): keep spawn needing the owning helm for approval or waiver.
- R-M77NW (CONTRACT/agent-cli-approvals.md): keep fleet-wide command authority waiving ordinary cards while direct-Allow
  actions still ask.
- R-050NV (CONTRACT/agent-cli-approvals.md): keep same-host session management permission waiving same-host session
  cards.
- R-6QGPK (CONTRACT/agent-cli-approvals.md): keep R-RS4TZ exceptions aligned with cross-host approval rules.
- R-EQS6E (CONTRACT/agent-cli-approvals.md): keep managed-checkout keyed retry as the one retried-create approval
  exception.
- R-CZKAR (CONTRACT/agent-cli-approvals.md): keep approved managed-checkout create keyed retry completing without
  another card.
- R-HNG9K (CONTRACT/agent-cli-approvals.md): keep completed managed-checkout create returning its recorded result
  without a card.
- R-M5KBT (CONTRACT/agent-cli-approvals.md): keep agent host add, edit, and remove requiring direct Allow.
- R-P0GA9 (CONTRACT/agent-cli-launch.md): keep agent host add, edit, and remove always needing the user's own Allow.
- R-4DZPF (CONTRACT/agent-cli-environments.md): keep agent new-environment launches behind their own Allow/Deny card.
- R-VC2HW (CONTRACT/agent-cli-environments.md): keep the new-environment card's Allow acting as the creation
  confirmation.
- R-7Y32C (CONTRACT/environments-recipes.md): keep per-place Rebuild offered on the recipe list for compatible places.
- R-S3PE0 (CONTRACT/environments-recipes.md): keep container host Rebuild disabled with hover reason only when
  unavailable or unsupported.
- R-VBYPY (CONTRACT/environments-recipes.md): keep Tensorlake snapshot build actions scoped to Tensorlake-runnable
  bases.
- R-88WM4 (CONTRACT/environments-recipes.md): keep the recipe base-to-provider support matrix intact.
- R-ADKGZ (CONTRACT/environments-containers.md): keep container sessions inheriting sandbox-session Delete and
  visibility rules.
- R-HH78C (CONTRACT/environments-containers.md): keep failed container Delete visibility consistent with R-4S0RT.
- R-19PR4 (CONTRACT/environments-containers.md): keep container Delete 20-second bound consistent with R-V1F7P.
- R-TR2ZQ (CONTRACT/hosts-provisioning.md): keep the hosts panel never installing a unit on the helm's own machine.
- R-69HF6 (crates/farhelm-helm/src/provisioning/CONTRACT.md): keep Linux uninstall ending terminal and agent hosts in
  order.
- R-VFTYR (crates/farhelm-helm/src/provisioning/INTERNALS.md): keep Linux uninstall's daemon-reload before stop ending
  the supervisor's cgroup.
- R-DMXPN (crates/farhelm-helm/src/provisioning/CONTRACT.md): keep protocol-skewed hosts without an install identity
  registerable on Add.
- R-EKE6Y (crates/farhelm-helm/src/environment/CONTRACT.md): keep `POST /api/hosts/{id}/podman-probe` as the background
  Podman check refresh route.
- R-H7FQC (crates/farhelm-helm/src/manager/CONTRACT.md): keep connection-field edits reconnecting with a fresh active
  retry window.
- R-2K0SM (crates/farhelm-helm/src/manager/CONTRACT.md): keep retrying a retired host respawning its actor with a fresh
  active window.
- R-408VG (crates/farhelm-helm/src/manager/CONTRACT.md): keep ensure-hosts adding only missing hosts and preserving
  existing rows.
- R-7W95T (crates/farhelm-helm/src/manager/CONTRACT.md): keep ensure-hosts validation all-or-nothing.
- R-7YYNM (crates/farhelm-helm/src/notices/CONTRACT.md): keep ntfy server URLs accepting http(s) within bounds.
- R-STXSN: Product parts govern observable behavior over module specs; surface conflicts rather than resolving silently.
- R-SMCM7: Treat rules confirmed in spec-lore/ history as maintainer-confirmed decisions.
- R-F64VS: Obtain maintainer approval before changing any maintainer-confirmed decision (R-7NVTN, R-RCF9H, R-QQNRA,
  R-75ND8).
- R-4DGJ9: Reconcile detailed contracts and record dated entries in spec-lore/HISTORY.md when maintainer-confirmed
  decisions change.
- R-JF35D: Keep CLI command and flag names unchanged and synchronized across product parts and module specs in PR 02.
- R-CH45P: Preserve the definition of non-leak leftover files when reconciling R-7NVTN.
- R-NVVVC: Keep cleanup-on-quit as the default fix for leftovers.
- R-765KA: Keep general product statements scoped to ordinary operation.
- R-569FE: Preserve the boundary between user-deliberate setups and Farhelm-managed behavior in PR 05.
- R-BN9KY: Preserve directional trust and redaction invariants.
- R-D81RN: Preserve single embedded helm architecture (which makes R-CVE73 unreachable).
- R-5519D: Preserve that supervisor restarts never interrupt sessions (uninstall is not a restart).
- R-HECB1: Preserve no cross-protocol compatibility between helm and supervisor.
- R-JS9B1: Preserve that only the refusing greeting crosses protocol versions.
- R-5V0X2: Add no cross-protocol message shims or decoding.
- R-3XDE5: Keep Restart offered only when it can resume (with R-KFY26, R-X7AK4, and R-WB6GW noted).
- R-KFY26: Preserve the missing-Claude-transcript fresh-start exception referenced by PR 02 and R-75ND8.
- R-8NVQA: Keep Restart as the single relaunch mechanism (matching PR 02's retired --mode refusal wording).
- R-NWSAY: Preserve that historical captures are never rewritten to look proven and Resume is never silently turned into
  a fresh start.
- R-Q6EV7: Keep R-WB6GW listed consistently as an accepted gap across R-75ND8, R-3XDE5, and R-Q6EV7.
- R-X7AK4: Preserve Grok Build 2.x's lookup-failure exception referenced by PR 02.
- R-WB6GW: Preserve Codex's MCP/unknown-source accepted gap when adding it to R-75ND8.
- R-74JV4: Keep R-0H21T detail aligned with R-74JV4's journaled-archive-destination wording.
- R-RXSFZ: Keep trash mount-boundary (st_dev) protection intact when narrowing R-W0T59's summary.
- R-FE45V: Keep pre-creation-time checkouts on inode-and-device comparison as referenced by R-QQNRA.
- R-WW17C: Keep creation-time-less checkouts unconfirmed as referenced by R-QQNRA.
- R-A2BX8: Keep the cross-version session-held CLI surface intact when rewording refuse_restart_mode in PR 02.
- R-ZD671: Keep --mode refused rather than changing accepted CLI spellings in PR 02.
- R-V6CP2: Do not retire any accepted old CLI spelling in PR 02.
- R-20EX4: Keep checkout-preparation notices preserved ahead of session/load replay in R-A6JEC.
- R-BWGME: Keep /clear model/effort warning-and-fallback behavior authoritative as PR 12 #6 aligns R-QHC43 and docs.
- R-S4ME6: Keep post-cancel prompt wait authoritative as PR 14 aligns R-7SXR6.
- R-SC37A: Keep reload's ending of superseded agent terminal hosts accurately reflected in R-7NVTN and R-AVBFC.
- R-TTSY5: Keep startup retry of deleted-session Restart cleanup reflected in R-7NVTN and R-AVBFC.
- R-45HRB: Keep agent-host startup reclaim reflected in R-7NVTN.
- R-1172X: Keep installer leftover sweep reflected in R-7NVTN.
- R-RNNTW: Keep hold-mark startup sweep reflected in R-7NVTN.
- R-5CNBG: Keep desktop-supervisor.json ownership marker reflected in R-7NVTN.
- R-MF7C8: Keep stop-terminal-hosts unserved-socket cleanup intact as the exception to R-T7MEZ/R-QGEBR/R-3CPK9.
- R-YMW5B: Keep stop-terminal-hosts lockless behavior intact as the exception to R-QGEBR.
- R-DMQQK: Keep unrecorded startup placeholder refusal consistent with R-1P2ZG.
- R-2BBXB: Keep wedged first-stage settle cost consistent with R-NCAFY.
- R-ZBTJ4: Keep startup reclaim's exclusive host_scan hold consistent with R-JNRMR.
- R-89EZQ: Keep Codex legacy-session exclusion consistent with R-FMHBT.
- R-9KS5Z: Keep shared codex_report_pin clearing consistent with R-CMP9H.
- R-KTME5: Keep direct-agent pre-stop transcript copy consistent with R-E956A.
- R-PVFKG: Keep repository-cache sweep removal consistent with R-F8MHP.
- R-SSM0S: Keep confined no-xdev trash cleanup consistent with R-W0T59.
- R-FXRS8: Keep state-directory claim lifetime consistent with R-7NVTN.
- R-7GQP7: Keep unmodified Claude consumer subscription authentication unchanged by PR 05.
- R-ZTSHZ (CONTRACT/security.md): compared identities show spaces visibly.
- R-NBMCM (crates/gui/farhelm-gui/src/templates/INTERNALS.md): switcher template picks open New on plain prefill and
  apply once the catalog answers.
- R-CST41 (CONTRACT/templates-quick-launch.md): sequence pill sits centered on the main area (9 px lower on Mac with a
  session open, or at the bottom over the launcher).
- R-SG8P5 (crates/gui/farhelm-gui/src/templates/INTERNALS.md): sequence pill anchors to the main pane in every connected
  state.
- R-8BYNK (CONTRACT/helm-connection.md): GUI keeps no launch request keys or retry rules.
- R-B403W (crates/gui/farhelm-gui/src/store/CONTRACT.md): GUI has no lost-reply reconciliation, retry keys, or
  outcome-unknown command stopgaps.
- R-QH0VN (crates/gui/farhelm-gui/src/launcher/INTERNALS.md): launcher create identity drops on definitely-unaccepted
  marker with no GUI request keys.
- R-B7W3Y (crates/gui/farhelm-gui/src/session_list/CONTRACT.md): switch attention signal uses effectively_waiting on
  user-initiated active-window switches.
- R-0Y33Y (crates/gui/farhelm-gui/src/session_pane/CONTRACT.md): interaction attention signal uses effectively_waiting
  on active-window pane input.
- R-63DS4 (crates/gui/farhelm-gui/src/session_list/CONTRACT.md): hosts reporting removing keep the 3 s recheck until
  completion.
- R-8WRYM (crates/gui/farhelm-gui/src/templates/INTERNALS.md): templates and bindings read from the helm-pushed store.
- R-WRGZB (crates/gui/INTERNALS.md): GUI clippy bans live in crates/gui/clippy.toml with reasons.
- R-6ZC3N (crates/gui/INTERNALS.md): clippy ban exceptions stay only on their declared owners.
- R-7S9W2 (crates/gui/INTERNALS.md): every GUI clippy ban stays proven by crates/gui/lint-demo
  (scripts/check-gui-lints.py).
- R-ZZXEG (crates/farhelm/src/agent/CONTRACT.md): retired farhelm agent restart --mode stays hidden, refused, and naming
  the drop --mode remedy.
- R-HC5E9 (crates/farhelm/CONTRACT.md): internal commands stay under the help-hidden farhelm internal namespace.
- R-ATSYP (CONTRACT/direct-agents.md): mid-turn prompt delivery delegates wait exceptions to the harness part (R-7SXR6).
- R-TSR6T (CONTRACT/hosts-ui.md): installed desktop app's local host row keeps offering Update.
- R-XENXN (crates/gui/farhelm-gui/src/templates/CONTRACT.md): template-refused quick launches keep showing one plain
  warning line below the command field.
- R-P529B (crates/gui/farhelm-gui/src/session_list/CONTRACT.md): desktop environment-session Delete 504 drops pending
  state and follows pushes.
- R-EQYJ5 (crates/gui/farhelm-gui/src/session_list/CONTRACT.md): environment attention rows offer Details to open Hosts.
- R-JPHQX (CONTRACT/hosts-ui.md): attention problem rows keep offering Details.
- R-KRH2Q (CONTRACT/install-local.md): macOS uninstall keeps reading state-directory and per-version locks.
- R-AGGYF (crates/farhelm/src/uninstall/CONTRACT.md): Linux uninstall keeps taking the install-directory lock.
- R-J8PDG (crates/farhelm/INTERNALS.md): drift tests never write Farhelm hooks into real user vendor config.
- R-TX2BM (crates/farhelm/INTERNALS.md): persistent-hook drift tests run setup into a private mirror.
- R-7241Y (crates/farhelm/INTERNALS.md): persistent-hook drift guard test stays intact.
- R-STXSN (INTERNALS.md): product parts govern observable behavior; surface conflicts rather than silently editing.
- R-SMCM7 (INTERNALS.md): maintainer-confirmed rules stay authoritative alongside unconfirmed rules.
- R-4DGJ9 (INTERNALS.md): reconcile detailed contracts whenever a maintainer-confirmed decision changes.
- R-JF35D (INTERNALS.md): keep user-typed CLI commands and flags synchronized with every spec mention.
- R-Y07XH (INTERNALS.md): preserve accepted alternative outcomes without adding machinery.
- R-CH45P (INTERNALS.md): do not turn bounded or next-start leftovers into new start-up sweeps.
- R-NVVVC (INTERNALS.md): keep cleanup on quit as the default fix for leftovers.
- R-765KA (CONTRACT/global.md): keep general product statements concise for ordinary operation.
- R-T9XA9 (CONTRACT/global.md): leave published release notes and screenshots untouched.
- R-VY0JW (CONTRACT/global.md): leave the README introduction and docs Overview as a concise hook.
- R-569FE (CONTRACT/global.md): keep user-deliberate setups outside accidental-mistake defenses without relaxing
  remote-host boundaries.
- R-BN9KY (CONTRACT/global.md): preserve directional trust and secret redaction.
- R-0GZCQ (CONTRACT/global.md): keep concrete, actionable refusal errors (including PR 02's retired --mode refusal).
- R-AF6SM (crates/farhelm-proto/CONTRACT.md): hello refuses protocol incompatibility before any transfer begins.
- R-KMQPJ (crates/farhelm-proto/CONTRACT.md): incompatible protocol is refused with a clear connect error.
- R-P57RP (crates/farhelm-proto/CONTRACT.md): hello's helm object keeps its SHA-256 owner ID and display tag.
- R-BHMV9 (crates/farhelm-proto/CONTRACT.md): incompatible wire changes and load-bearing fields require a protocol bump.
- R-5ED51 (crates/farhelm-proto/CONTRACT.md): new tagged agent verbs/replies require exact-version handshake refusal.
- R-DV5XJ (crates/farhelm-proto/CONTRACT.md): upgrade-floor comparison uses SemVer precedence without build metadata.
- R-T1DS6 (crates/farhelm-proto/CONTRACT.md): decode refuses removed claude.token/codex.token and login credential
  kinds.
- R-KRECB (crates/farhelm-proto/src/gui_api/CONTRACT.md): host credential shapes carry catalog names only, never values.
- R-Q543M (crates/farhelm-proto/src/launch/CONTRACT.md): helm resolves every create to SessionLaunch and supervisor
  validates/stores it whole.
- R-JQWJZ (crates/farhelm-proto/src/launch/CONTRACT.md): only helm composes commands for structured agent selections.
- R-CDEEH (crates/farhelm-proto/src/launch/CONTRACT.md): structured launch snapshot stays declarative provenance.
- R-1JE66 (crates/farhelm-proto/src/launch/CONTRACT.md): supervisor keeps structured launch snapshot so older peers
  refuse unknown enum values.
- R-0HJQN (crates/farhelm-proto/src/launch/CONTRACT.md): LaunchSelection.workspace_trust stays decodable with and
  without the field.
- R-NQHRB (crates/farhelm-proto/src/launch/CONTRACT.md): LaunchSelection.wrapper_prefix stays raw words omitted when
  absent.
- R-KXF2K (crates/farhelm-proto/src/launch/CONTRACT.md): absent permission flags stay absent on serialization so digests
  stay unchanged.
- R-MG4R6 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): direct-agent stream stays protocol-neutral with unchanged
  RESTART_SEPARATOR.
- R-119V8 (crates/farhelm-proto/src/direct_agent/CONTRACT.md): new_conversation carries no fields and names no protocol
  mechanism.
- R-6A50T (crates/farhelm-proto/src/direct_agent/CONTRACT.md): catch-up snapshot stays flat and bounded with live-only
  phase changes.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-7NVTN` in `INTERNALS.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-7NVTN: In the user-facing product, no start-up sweep for leftovers, crash and force-quit leftovers
  > included, and no inter-process locking or ownership markers, without the maintainer's approval for the specific case
  > (approved cases in detail). It does not apply to maintainer tooling. Detail: Do not add a sweep that reclaims
  > leftovers at a future start-up, and do not add inter-process locking (lock files, advisory locks, ownership markers
  > or anything else that coordinates between processes) or similar machinery to tell a live owner's resources from
  > abandoned ones; either needs the maintainer's approval for the specific case first. Leftovers from crashes and
  > force-quits, which cleanup on quit cannot reach, stay uncovered by default, and a sweep for them is such an
  > addition. Approved so far, as start-up sweeps: the terminal-host startup reclaim (R-AVBFC), the startup retry of
  > failed Restart cleanup after a session's deletion (R-TTSY5), the installer's clearing of a killed run's staging and
  > trash folders at its next run (R-1172X), the startup sweep's removal of an unknown or superseded launch's hold marks
  > (R-RNNTW), and the agent-host startup reclaim (R-45HRB), which mirrors the terminal-host one; as an ownership marker
  > between processes: the desktop app's supervisor record (R-5CNBG).

- **Approved / planned new text:**

  > Summary: - R-7NVTN: In the user-facing product, do not add a start-up sweep for leftovers (crash and force-quit
  > leftovers included) or inter-process locking or ownership markers without the maintainer's approval for the specific
  > case (pre-existing mechanisms and post-policy approvals in detail). It does not apply to maintainer tooling. Detail:
  > Do not add a sweep that reclaims leftovers at a future start-up, and do not add inter-process locking (lock files,
  > advisory locks, ownership markers or anything else that coordinates between processes) or similar machinery to tell
  > a live owner's resources from abandoned ones; either needs the maintainer's approval for the specific case first.
  > Leftovers from crashes and force-quits, which cleanup on quit cannot reach, stay uncovered by default, and a sweep
  > for them is such an addition. Pre-existing start-up cleanups and inter-process locks already specified by module
  > contracts before this policy was adopted (2026-10-20) — attachment reconciliation, repository-cache sweeps and
  > flocks, spare-claim and leftover build-artifact cleanup, archived-checkout trash startup recovery, vanished-session
  > launch-spec cleanup, and the supervisor state-directory and installation locks — remain in place and are not
  > violations (see also R-CH45P). Approved since the policy, as start-up sweeps: the terminal-host startup reclaim
  > (R-AVBFC), ending a superseded agent terminal host on reload once a later launch is confirmed (R-SC37A), the startup
  > retry of failed Restart cleanup after a session's deletion (R-TTSY5), the installer's clearing of a killed run's
  > staging and trash folders at its next run (R-1172X), the startup sweep's removal of an unknown or superseded
  > launch's hold marks (R-RNNTW), and the agent-host startup reclaim (R-45HRB), which mirrors the terminal-host one; as
  > an ownership marker between processes: the desktop app's supervisor record (R-5CNBG).

#### 2. `R-RCF9H` in `CONTRACT/global.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-RCF9H: Farhelm does not store or ship agent vendor OAuth or consumer subscription credentials onto
  > hosts on the user's behalf, for terms-of-service reasons; introducing or reintroducing any such support requires an
  > explicit decision made with a human in the loop (the maintainer's explicit approval). Detail: Farhelm does not
  > accept, store, or deliver agent vendor OAuth tokens, refresh tokens, or consumer subscription login files onto any
  > host (ordinary SSH hosts, Tensorlake sandboxes, or containers) on the user's behalf, for any harness. Introducing or
  > reintroducing any support for shipping agent vendor OAuth or consumer subscription credentials onto hosts requires
  > an explicit decision made with a human in the loop (the maintainer's explicit approval); an agent must never add
  > such support or authorize it as a logged decision (AGENTS.md, "Unattended runs").

- **Approved / planned new text:**

  > Summary: - R-RCF9H: Farhelm does not store or ship agent vendor OAuth or consumer subscription credentials onto
  > hosts on the user's behalf, for terms-of-service reasons (user-supplied custom base images and arbitrary endpoint
  > tokens in detail); introducing or reintroducing any such support requires an explicit decision made with a human in
  > the loop (the maintainer's explicit approval). Detail: Farhelm does not accept, store, or deliver agent vendor OAuth
  > tokens, refresh tokens, or consumer subscription login files onto any host (ordinary SSH hosts, Tensorlake
  > sandboxes, or containers) on the user's behalf, for any harness. Introducing or reintroducing any support for
  > shipping agent vendor OAuth or consumer subscription credentials onto hosts requires an explicit decision made with
  > a human in the loop (the maintainer's explicit approval); an agent must never add such support or authorize it as a
  > logged decision (AGENTS.md, "Unattended runs"). Two cases sit outside Farhelm shipping credentials on the user's
  > behalf: authentication already present in a user-supplied custom base image belongs to the base author and is
  > neither inspected nor stripped (R-DADGY), and API endpoint token fields accept arbitrary opaque tokens the user
  > pastes without heuristic token-format inspection or blocking.

#### 3. `R-DADGY` in `CONTRACT/environments-credentials.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-DADGY: A custom base's existing authentication is preserved and may be inherited by hosts for agents
  > whose recipe choice is None; the base author is responsible (accepted). Detail: A custom base's existing
  > authentication is preserved in the prepared snapshot and may be inherited by hosts created from it, for agents whose
  > recipe choice is None. This is accepted because the base's author is responsible for that content; prepared
  > snapshots are not promised to be free of inherited credentials.

- **Approved / planned new text:**

  > Summary: - R-DADGY: A custom base's existing authentication is the base author's content outside R-RCF9H: Farhelm
  > preserves it without inspecting or stripping it, and hosts for agents set to None may inherit it (accepted). Detail:
  > A custom base's existing authentication is preserved in the prepared snapshot and may be inherited by hosts created
  > from it, for agents whose recipe choice is None. Because that authentication comes from a user-supplied base image
  > rather than Farhelm storing or shipping credentials on the user's behalf, it sits outside R-RCF9H: Farhelm neither
  > inspects nor strips it, the base's author is responsible for that content, and prepared snapshots are not promised
  > to be free of inherited credentials.

#### 4. `R-R4XDT` in `CONTRACT/hosts-provisioning.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-R4XDT: The helm may run background automatic updates one host at a time with bounded waits, as long as
  > the other hosts keep their interactive service. Detail: ### R-R4XDT: Automatic updates one host at a time

- **Approved / planned new text:**

  > Summary: - R-R4XDT: The helm may plan and start background automatic updates one host at a time with bounded waits,
  > while accepted update runs may overlap up to the fleet-wide concurrency limit, as long as the other hosts keep their
  > interactive service. Detail: ### R-R4XDT: Automatic updates plan and start one host at a time Planning and admission
  > serialize one host at a time with bounded waits; once admitted, update runs may overlap up to the helm's fleet-wide
  > limit of four concurrent provisioning runs while other hosts keep their interactive service.

#### 5. `R-H5QV0` in `CONTRACT/environments-sandbox-sessions.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-H5QV0: Only "Create Tensorlake sandboxes without asking" skips the sandbox question; templates, quick
  > launches and Clone use the same path. Detail: Recipe templates, their quick launches and Clone use the same launch
  > and confirmation path.

- **Approved / planned new text:**

  > Summary: - R-H5QV0: On user launcher paths, only "Create Tensorlake sandboxes without asking" skips the sandbox
  > question (templates, quick launches and GUI Clone use the same path); agent new-environment launches use their
  > approval card instead (R-VC2HW). Detail: For user-initiated launches — the launcher, recipe templates, their quick
  > launches and GUI Clone — only "Create Tensorlake sandboxes without asking" skips the sandbox creation question.
  > Agent-requested new-environment launches (`create --recipe`, recipe templates, and agent Clone of a sandbox session)
  > instead use the new-environment Allow/Deny approval card as the creation confirmation (R-4DZPF, R-VC2HW).

#### 6. `R-V1F7P` in `CONTRACT/environments-sandbox-sessions.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-V1F7P: A refusal or missing answer partway through a bulk Delete leaves that row with its reason and
  > never becomes a whole-sandbox Delete without the warned confirmation. Detail: ### R-V1F7P: A bulk Delete never
  > escalates by itself

- **Approved / planned new text:**

  > Summary: - R-V1F7P: Partway through a bulk Delete, a refusal leaves that row with its reason, while a 20-second
  > bound reply settles that row quietly and holds back later rows for that environment with a carries-on notice;
  > neither ever becomes a whole-sandbox Delete without the warned confirmation. Detail: A refusal leaves the refused
  > row with its reason. When a per-session Delete reaches the 20-second reply bound without an answer, that row settles
  > quietly as carrying on and any remaining marked rows for that same environment are held back with a notice that the
  > earlier Delete carries on. Neither outcome ever escalates to a whole-sandbox Delete without the warned confirmation.

#### 7. `R-4S0RT` in `CONTRACT/environments-sandbox-sessions.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-4S0RT: During deletion Hosts and the sidebar show the sandbox and its sessions as being deleted; a
  > failure shows the reason and waits for Retry. Detail: While deletion runs, Hosts and the sidebar attention area show
  > the sandbox as being deleted, and its sessions show as being deleted with their actions unavailable. If deletion
  > fails, Hosts and the sidebar show the reason and wait for **Retry**.

- **Approved / planned new text:**

  > Summary: - R-4S0RT: During deletion Hosts and the sidebar show the sandbox and its sessions as being deleted; on
  > failure Hosts shows the reason with Retry, and the sidebar attention area shows the reason and opens Hosts
  > (**Details**) for retry. Detail: While deletion runs, Hosts and the sidebar attention area show the sandbox as being
  > deleted, and its sessions show as being deleted with their actions unavailable. If deletion fails, Hosts shows the
  > reason and waits for **Retry**, while the sidebar attention area shows the reason and offers **Details** to open
  > Hosts for retry.

#### 8. `R-RS4TZ` in `CONTRACT/agent-cli-approvals.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Detail: The acting verbs are `farhelm spawn` in every form, `farhelm agent create`, `clone`, `rename`, `stop`,
  > `restart`, `delete`, `prompt` and `open-url`, and the template writes. Each goes through the helm and waits for the
  > user's approval.
  >
  > Exceptions:
  >
  > - a host whose "Run farhelm commands from this host without asking" setting is on is not asked about for commands
  >   (R-M77NW);
  > - "Manage sessions on this host without asking" waives same-host session actions (R-050NV);
  > - with the matching link permission on, a link opens without a card (R-CQK03); link and command permissions stay
  >   separate (R-1CB8C);
  > - `prompt` is refused without asking while it is turned off (R-JWP00).

- **Approved / planned new text:**

  > Detail: The acting verbs are `farhelm spawn` in every form, `farhelm agent create` (including `--recipe`
  > new-environment launches, R-4DZPF), `clone`, `rename`, `stop`, `restart`, `delete`, `prompt` and `open-url`, the
  > template writes, and `farhelm agent host add`, `edit` and `remove` (R-P0GA9, R-M5KBT). Each goes through the helm
  > and waits for the user's approval.
  >
  > Exceptions:
  >
  > - a host whose "Run farhelm commands from this host without asking" setting is on is not asked about for commands
  >   (R-M77NW);
  > - "Manage sessions on this host without asking" waives same-host session actions (R-050NV);
  > - an approved managed-checkout create's keyed retry completes or returns its recorded result without asking again
  >   while its session exists (R-EQS6E, R-CZKAR, R-HNG9K);
  > - with the matching link permission on, a link opens without a card (R-CQK03); link and command permissions stay
  >   separate (R-1CB8C);
  > - `prompt` is refused without asking while it is turned off (R-JWP00).

#### 9. `R-M56KF` in `CONTRACT/environments-recipes.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-M56KF: The recipe list shows a running or interrupted build and pending cleanup for every recipe;
  > Build, Rebuild and Retry are available only for the bases Tensorlake can run (managed Ubuntu and the Tensorlake
  > image and snapshot bases), and a container base's row says why it offers none. Detail: Adds to R-ZK4YA (a build uses
  > a billing builder sandbox from the recipe's base and size). The list shows a running or interrupted build and
  > pending cleanup for every recipe. Managed Ubuntu, Tensorlake image and snapshot bases offer Build, Rebuild and
  > Retry. A container base offers none of them: its row warns that the base cannot run on Tensorlake, and the helm
  > refuses a build for it before any Tensorlake work.

- **Approved / planned new text:**

  > Summary: - R-M56KF: The recipe list shows a running or interrupted build and pending cleanup for every recipe;
  > Tensorlake snapshot actions (Build snapshot, Rebuild snapshot and Retry) are available only for bases Tensorlake can
  > run, and a container base's row says why it offers none (per-place container image Rebuild stays governed by
  > R-7Y32C). Detail: Adds to R-ZK4YA (a build uses a billing builder sandbox from the recipe's base and size). The list
  > shows a running or interrupted build and pending cleanup for every recipe. Managed Ubuntu, Tensorlake image and
  > snapshot bases offer Tensorlake's Build snapshot, Rebuild snapshot and Retry. A container base offers none of those
  > Tensorlake snapshot actions: its row warns that the base cannot run on Tensorlake, and the helm refuses a Tensorlake
  > snapshot build for it before any Tensorlake work. Per-place container image Rebuild on compatible container hosts
  > stays governed by R-7Y32C and R-S3PE0.

#### 10. `R-8E43S` in `CONTRACT/hosts-connection.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-8E43S: The panel never installs or updates a supervisor on the helm's own machine; with none answering,
  > the local row tells the user to quit Farhelm and open it again. Detail: The desktop app starts that machine's
  > supervisor itself whenever it opens and none answers, so the panel never builds a second installation beside the
  > app's. Until a supervisor exists, the local host appears with that instruction, not as a phantom unreachable host.
  > The local row's unreachable state tells "no supervisor is running on this machine" apart from a generic transport
  > failure, and any detail the helm gives is shown as evidence, never as the instruction.

- **Approved / planned new text:**

  > Summary: - R-8E43S: The panel never installs a supervisor on the helm's own machine (and remote host Update never
  > installs one there when none answers; the installed desktop app's local row keeps its app Update action under
  > R-TSR6T); with no supervisor answering, the local row tells the user to quit Farhelm and open it again. Detail: The
  > desktop app starts that machine's supervisor itself whenever it opens and none answers, so the panel never builds a
  > second installation beside the app's. Until a supervisor exists, the local host appears with that instruction, not
  > as a phantom unreachable host. The local row's unreachable state tells "no supervisor is running on this machine"
  > apart from a generic transport failure, and any detail the helm gives is shown as evidence, never as the
  > instruction. Remote host Update never installs a supervisor on the local machine; the installed desktop app's local
  > row still offers Update for the desktop app itself (R-TSR6T).

#### 11. `R-X43PM` in `CONTRACT/hosts-connection.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-X43PM: Adding a host whose supervisor reports no install identity is refused, for users and agents
  > alike, explaining why takeover is unavailable. Detail: ### R-X43PM: No install identity, no takeover

- **Approved / planned new text:**

  > Summary: - R-X43PM: Adding a host owned by another helm whose supervisor reports no install identity is refused, for
  > users and agents alike, explaining why takeover is unavailable. Detail: When Add discovers a supervisor owned by
  > another helm that reports no install identity, the add is refused for users and agents alike, explaining why
  > takeover is unavailable. Unowned or protocol-skewed hosts without a reported install identity still register under
  > R-DMXPN and R-FG2Z5.

#### 12. `R-NZY6Z` in `CONTRACT/agent-cli-launch.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail: Hosts may be renamed or reassigned. The retry is then a new create on that machine, with every check a fresh
  > create gets.

- **Approved / planned new text:**

  > Detail: Accepted gap: hosts may be renamed or reassigned between an attempt and its retry; the retry is then a new
  > create on the machine the name now reaches, with every check a fresh create gets.

#### 13. `R-FE9CH` in `CONTRACT/agent-cli-launch.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail: A command written for one machine may name a binary that is absent, a different build, or one that takes
  > different flags on another.

- **Approved / planned new text:**

  > Detail: Accepted: clone copies the launch without cross-host translation, so a command written for one machine may
  > name a binary that is absent, a different build, or one that takes different flags on another.

#### 14. `R-VN3V4` in `crates/farhelm-helm/src/provisioning/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-VN3V4: The unit uses `KillMode=process`, so restarting or stopping the supervisor never kills terminal
  > hosts, agent hosts and their sessions.

- **Approved / planned new text:**

  > Summary: - R-VN3V4: The unit uses `KillMode=process`, so restarting or stopping the supervisor preserves terminal
  > hosts, agent hosts and their sessions, except during Linux uninstall where removing the unit file and reloading
  > systemd before stopping intentionally ends them (R-69HF6, R-VFTYR).

#### 15. `R-GWV9V` in `crates/farhelm-helm/src/provisioning/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-GWV9V: Authentication inherited from a custom base stays in the prepared snapshot; prepared snapshots
  > are not claimed free of inherited credentials. Detail: Beyond R-DADGY: the base author is responsible for that
  > authentication.

- **Approved / planned new text:**

  > Summary: - R-GWV9V: Authentication inherited from a custom base is outside R-RCF9H and stays in the prepared
  > snapshot; prepared snapshots are not claimed free of inherited credentials. Detail: Beyond R-DADGY and R-RCF9H: the
  > base author is responsible for that authentication, and snapshot preparation neither inspects nor strips it.

#### 16. `R-KKKEH` in `crates/farhelm-helm/src/provisioning/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > enforced_by: test:macos.rs::mount_guard_preserves_spaces_and_skips_ambiguous_lines,
  > test:macos.rs::mount_guard_ignores_a_failed_mount_read,
  > test:/crates/farhelm-helm/src/provisioning.rs::mac_uninstall_final_removal_skips_unrelated_ambiguous_mounts

- **Approved / planned new text:**

  > enforced_by:
  > test:crates/farhelm-helm/src/provisioning/macos.rs::mount_guard_preserves_spaces_and_skips_ambiguous_lines,
  > test:crates/farhelm-helm/src/provisioning/macos.rs::mount_guard_ignores_a_failed_mount_read,
  > test:crates/farhelm-helm/src/provisioning.rs::mac_uninstall_final_removal_skips_unrelated_ambiguous_mounts

#### 17. `R-FZTH7` in `crates/farhelm-helm/src/credentials/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-FZTH7: Each host's nonsecret delivery record (`hosts.tensorlake_credential_delivery`) is read and
  > written only by the delivery component, except that identity adoption removes its state-file stamps. Detail: The
  > record is the nullable `hosts.tensorlake_credential_delivery` JSON column; it holds nothing secret (R-FBY6W).
  > Ordinary SSH hosts keep their record in the same column. Identity adoption removes the record's state-file stamps in
  > the adoption's own transaction (R-KYHFQ), because they describe files written to the install being replaced.

- **Approved / planned new text:**

  > Summary: - R-FZTH7: Each host's nonsecret delivery record (`hosts.tensorlake_credential_delivery`) is read and
  > written only by the delivery component, except that identity adoption removes its state-file stamps and store schema
  > migrations may rewrite its JSON during upgrade (e.g. schema 107). Detail: The record is the nullable
  > `hosts.tensorlake_credential_delivery` JSON column; it holds nothing secret (R-FBY6W). Ordinary SSH hosts keep their
  > record in the same column. Identity adoption removes the record's state-file stamps in the adoption's own
  > transaction (R-KYHFQ), because they describe files written to the install being replaced. Store schema migrations
  > are the other exception: schema 107's subscription-login removal rewrites the column's JSON paths during upgrade.

#### 18. `R-ZAP99` in `crates/farhelm-helm/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail: The accepted form is reserved for the commands R-JC44E names.

- **Approved / planned new text:**

  > Detail: The accepted form is reserved for the commands R-JC44E names, including background Podman probe refreshes
  > (`POST /api/hosts/{id}/podman-probe`, R-EKE6Y).

#### 19. `R-JC44E` in `crates/farhelm-helm/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > Summary: - R-JC44E: Commands that can normally outlast the host-wait bound use the accepted form (provisioning, host
  > update, recipe builds, environment session creates); every other command bounds its host wait. Detail: The accepted
  > form is for a command whose normal duration can exceed the host-wait bound: provisioning, host update, recipe
  > builds, and sandbox and container (environment) session creates, which take minutes.

- **Approved / planned new text:**

  > Summary: - R-JC44E: Commands that run as background jobs or can normally outlast the host-wait bound use the
  > accepted form (provisioning, host update, recipe builds, environment session creates, background Podman probe
  > refreshes); every other command bounds its host wait. Detail: The accepted form is for commands that admit
  > background work or whose normal duration can exceed the host-wait bound: provisioning, host update, recipe builds,
  > sandbox and container (environment) session creates, and background Podman probe refreshes
  > (`POST /api/hosts/{id}/podman-probe`, R-EKE6Y).

#### 20. `R-DG7E9` in `crates/farhelm-helm/src/manager/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-DG7E9: A re-probe is a single attempt that keeps the host's current state; a fresh active window comes
  > only at startup, after losing a live connection, or on resolving a freeze. Detail: The two regimes are distinct
  > rather than one repeating ladder. A fresh active window is granted only where something changed.

- **Approved / planned new text:**

  > Summary: - R-DG7E9: A re-probe is a single attempt that keeps the host's current state; a fresh active window comes
  > only where something changed: startup, losing a live connection, resolving a freeze, host edits (R-H7FQC),
  > provisioning attach, or retrying a retired actor (R-2K0SM). Detail: The two regimes are distinct rather than one
  > repeating ladder. A fresh active window is granted only where something changed: startup, losing a live connection,
  > resolving a freeze, editing a host's connection fields (R-H7FQC), provisioning's attach after starting or restarting
  > a supervisor, and retrying a retired actor (R-2K0SM).

#### 21. `R-0VR9F` in `crates/farhelm-helm/src/manager/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-0VR9F: The ensure-hosts JSON5 file is applied once at startup through the REST add path; outside tests
  > only the desktop app's agent builds set it. Detail: The file (`HelmArgs::ensure_hosts`) lists hosts guaranteed to be
  > registered. Outside tests, only the desktop app's agent builds set it, from `FARHELM_DESKTOP_AGENT_ENSURE_HOSTS`. It
  > is applied through the same registration path as a REST add, before serving begins, and is never consulted again.

- **Approved / planned new text:**

  > Summary: - R-0VR9F: The ensure-hosts JSON5 file is applied once at startup in one batch transaction
  > (`HelmStore::ensure_ssh_hosts`), before serving begins; outside tests only the desktop app's agent builds set it.
  > Detail: The file (`HelmArgs::ensure_hosts`) lists hosts guaranteed to be registered. Outside tests, only the desktop
  > app's agent builds set it, from `FARHELM_DESKTOP_AGENT_ENSURE_HOSTS`. `ensure::ingest` validates the file
  > all-or-nothing (R-7W95T) and inserts missing rows in one startup batch transaction (`HelmStore::ensure_ssh_hosts`,
  > R-408VG) before serving begins, and is never consulted again.

#### 22. `R-MT5QX` in `crates/SHARED/agent-relay.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-MT5QX: The supervisor relay checks only bounds on a create's launch flags (64 KiB), host name (R-N51DP)
  > and template names (at most 64, each at most 128 bytes without control characters). Before relaying a spawn it also
  > refuses inheritance from a legacy session or an inherited launch supplied without `--inherit-agent`. The helm
  > decides whether it can launch. Detail: The flags' JSON must fit the 64 KiB create cap. The supervisor checks
  > inheritance separately. With `--inherit-agent`, it refuses a spawn from a legacy session (R-EY4Z6). Without
  > `--inherit-agent`, it refuses a spawn if the CLI filled in `SpawnPlacement::inherited_launch`.

- **Approved / planned new text:**

  > Summary: - R-MT5QX: Before relaying `AgentVerb::Create`, the supervisor relay checks bounds on launch flags plus any
  > spawn `--parent` (64 KiB combined, R-N51DP), host name (1024 bytes), template names (at most 64, each at most 128
  > bytes without control characters), `intent_key` (non-empty and bounded separately), `--conversation` validity, no
  > `--host` on spawn, and spawn inheritance rules. The helm decides whether it can launch. Detail: Before relaying
  > `AgentVerb::Create`, the doorway validates: no `--host` when spawning; `--conversation` syntax; template names (at
  > most 64, each at most 128 bytes without control characters); host name separately (1024 bytes, R-N51DP);
  > `intent_key` separately (non-empty and within the intent-key cap); and launch flags' JSON plus any spawn `--parent`
  > length within the 64 KiB create cap. The supervisor checks inheritance separately: with `--inherit-agent`, it
  > refuses a spawn from a legacy session (R-EY4Z6); without `--inherit-agent`, it refuses a spawn if the CLI filled in
  > `SpawnPlacement::inherited_launch`.

#### 23. `R-N51DP` in `crates/SHARED/agent-relay.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-N51DP: The relay bounds an agent request's host name separately (1024 bytes), never against the
  > create-field allowance, which covers only what a create carries (for an agent create, the flags of R-MT5QX). Detail:
  > What that aggregate covers is exactly what a create carries, summed (for an agent create, the flags' JSON, which
  > R-MT5QX holds to the same cap).

- **Approved / planned new text:**

  > Summary: - R-N51DP: The relay bounds an agent request's host name separately (1024 bytes), never against the
  > create-field allowance, which covers only what a create carries (for an agent create, the launch flags' JSON plus
  > any spawn `--parent`, R-MT5QX). Detail: What that aggregate covers is exactly what a create carries, summed (for an
  > agent create, the launch flags' JSON plus any spawn `--parent` length, which R-MT5QX holds to the same 64 KiB cap;
  > `intent_key` is bounded separately).

#### 24. `R-QQQV3` in `CONTRACT/durability-and-upgrades.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-QQQV3: A newer helm connected to an older supervisor receives no notification resolutions; the rest of
  >   notification behavior works without a protocol change (known gap).
  >
  > ### R-QQQV3: An older supervisor sends no resolutions

- **Approved / planned new text:**

  > Remove this promise (retire R-QQQV3 and record `retired: R-QQQV3` in spec-lore/HISTORY.md).

#### 25. `R-CVE73` in `CONTRACT/durability-and-upgrades.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-CVE73: An older helm or UI shows resolved notifications as ordinary unresolved ones (known gap).
  >
  > ### R-CVE73: Older helms and UIs show resolved notifications as unresolved
  >
  > An older helm or UI is one that predates notification resolution.

- **Approved / planned new text:**

  > Remove this promise (retire R-CVE73 and record `retired: R-CVE73` in spec-lore/HISTORY.md).

#### 26. `R-QQNRA` in `CONTRACT/checkouts.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-QQNRA: Ordinary reboots and remounts on supported filesystems such as btrfs, NFS and overlayfs remain supported
  >   for managed checkouts.
  >
  > R-W0T59 is the identity rule that makes this hold.

- **Approved / planned new text:**

  > - R-QQNRA: Ordinary reboots and remounts on supported filesystems such as btrfs, NFS and overlayfs remain supported
  >   for managed checkouts recorded with a creation time (legacy and creation-time-less checkouts are refused if the
  >   device number changes: R-FE45V, R-WW17C).
  >
  > R-W0T59 is the identity rule that makes this hold for checkouts recorded with a creation time. Checkouts recorded
  > before creation times were stored keep inode-and-device comparison (R-FE45V), and checkouts on filesystems that
  > report no creation time stay unconfirmed (R-WW17C), so a device-number change across a reboot or remount refuses
  > those checkouts rather than guessing.

#### 27. `R-Q8HQG` in `CONTRACT/session-creation.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-Q8HQG: In the session launcher, every refused launch shows a bordered warning alert beside the action, starting
  >   "Not launched." (or "Restart error." in Restart mode).
  >
  > This covers New, Clone, Replace with and quick launch. The alert has a warning icon, sits beside Launch (or
  > Restart), puts its prefix before the refusal's own words, and is announced to assistive technology.

- **Approved / planned new text:**

  > - R-Q8HQG: In the session launcher, every refused draft, helm or wake-preparation launch shows a bordered warning
  >   alert beside the action, starting "Not launched." (or "Restart error." in Restart mode); template-refused quick
  >   launches follow R-EZ7S8.
  >
  > This covers New, Clone, Replace with and quick-launch refusals from draft validation, the helm or wake preparation;
  > a quick launch refused while applying a template shows on the plain warning line instead (R-EZ7S8, R-XENXN). The
  > alert has a warning icon, sits beside Launch (or Restart), puts its prefix before the refusal's own words, and is
  > announced to assistive technology.

#### 28. `R-EZ7S8` in `CONTRACT/session-creation.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-EZ7S8: A quick launch that could not be prepared and opened New says why on one plain warning-colored line, as
  >   do errors that are not a refused launch.
  >
  > A quick launch could not be prepared when its templates or the host's recent setups could not be read. The line sits
  > below the command field. An error that is not a refused launch, such as "Save as template" refusing a wrapper, also
  > keeps the plain line.

- **Approved / planned new text:**

  > - R-EZ7S8: A quick launch that could not be prepared or was refused while applying a template and opened New says
  >   why on one plain warning-colored line, as do errors that are not a refused launch.
  >
  > This covers a quick launch whose templates or recent setups could not be read, and a quick launch refused while
  > applying a template (such as an invalid, retired or unavailable template target; R-XENXN). The line sits below the
  > command field. An error that is not a refused launch, such as "Save as template" refusing a wrapper, also keeps the
  > plain line.

#### 29. `R-75ND8` in `CONTRACT/sessions-restart.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-75ND8: Restart relaunches the agent in the same working directory and resumes the session's own conversation; it
  >   always preserves the conversation, except R-KFY26's missing Claude transcript and R-X7AK4 (accepted tracking gaps:
  >   R-BPTZ2, R-J0AV3, R-GC9N8; evidence loss: R-XH7Z4).
  >
  > R-3VMY2 says exactly which conversation that is. Restart always means the conversation is preserved. A Claude
  > session whose reported transcript does not exist has nothing to resume and starts fresh (R-KFY26). Grok Build 2.x
  > itself can open a new conversation after a visible failure (R-X7AK4). The accepted tracking gaps under which Restart
  > may resume an earlier conversation or none are R-BPTZ2, R-J0AV3 and R-GC9N8; R-XH7Z4 only lets capture evidence go
  > once the session cannot resume, bounded by R-0ASFV.

- **Approved / planned new text:**

  > - R-75ND8: Restart relaunches the agent in the same working directory and resumes the session's own conversation; it
  >   always preserves the conversation, except R-KFY26's missing Claude transcript and R-X7AK4 (accepted tracking gaps:
  >   R-BPTZ2, R-J0AV3, R-GC9N8, R-WB6GW; evidence loss: R-XH7Z4).
  >
  > R-3VMY2 says exactly which conversation that is. Restart always means the conversation is preserved. A Claude
  > session whose reported transcript does not exist has nothing to resume and starts fresh (R-KFY26). Grok Build 2.x
  > itself can open a new conversation after a visible failure (R-X7AK4). The accepted tracking gaps under which Restart
  > may resume an earlier conversation or none are R-BPTZ2, R-J0AV3, R-GC9N8 and R-WB6GW; R-XH7Z4 only lets capture
  > evidence go once the session cannot resume, bounded by R-0ASFV.

#### 30. `R-EFH4B` in `CONTRACT/harness-codex.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > enforced_by:
  > test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_pending_clear_promotes_only_its_exact_unchanged_transcript,
  > test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_blocks_rivals_and_releases_only_outside_a_dead_chain,
  > test:crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs::drift_codex, review

- **Approved / planned new text:**

  > enforced_by:
  > test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_pending_clear_promotes_only_its_exact_unchanged_transcript,
  > test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_blocks_rivals_and_releases_only_outside_a_dead_chain,
  > review

#### 31. `R-W0T59` in `CONTRACT/checkouts-trash.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-W0T59: Farhelm identifies directories it created by inode plus creation time, using the device number only where
  >   no creation time was recorded (R-WW17C, R-FE45V); no check compares device numbers otherwise.

- **Approved / planned new text:**

  > - R-W0T59: Farhelm identifies directories it created by inode plus creation time, using the device number only where
  >   no creation time was recorded (R-WW17C, R-FE45V); no directory-identity check compares device numbers otherwise
  >   (mount-boundary checks are R-RXSFZ).

#### 32. `R-0H21T` in `CONTRACT/sessions-delete.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > When the checkout cannot be archived safely, for any reason (its folder or root not matching what was recorded, the
  > move failing, or the outcome of an earlier move attempt being impossible to establish), Delete still removes the
  > session, releases the checkout from Farhelm's management, and leaves the folder where it is. R-74JV4 says how the
  > user learns of it.

- **Approved / planned new text:**

  > When the checkout cannot be archived safely, for any reason (its folder or root not matching what was recorded, the
  > move failing, or the outcome of an earlier move attempt being impossible to establish), Delete still removes the
  > session, releases the checkout from Farhelm's management, and leaves the folder behind (after a failed move,
  > possibly at its journaled archive destination). R-74JV4 says how the user learns of it.

#### 33. `R-X0ZC7` in `crates/farhelm-supervisor/src/service/core/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > enforced_by:
  > test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_pending_clear_promotes_only_its_exact_unchanged_transcript,
  > test:crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs::drift_codex, review

- **Approved / planned new text:**

  > enforced_by:
  > test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_pending_clear_promotes_only_its_exact_unchanged_transcript,
  > review

#### 34. `R-AVBFC` in `crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-AVBFC: The startup reclaim is the one approved start-up sweep for terminal hosts: it shuts down readable live
  >   hosts whose tag names no known session or tab, and removes sockets of hosts that are gone (limits in R-0S6R5,
  >   R-SZKEH, R-XA5BZ and R-JWCYN).
  >
  > The maintainer approved this one start-up cleanup for terminal hosts ("Approve startup reclaim") as an exception to
  > R-7NVTN. The program of a host it shuts down gets the terminal's hangup. Agent hosts have their own approved
  > reclaim, which mirrors this one (R-45HRB).

- **Approved / planned new text:**

  > - R-AVBFC: The startup reclaim is the approved start-up sweep for orphaned terminal hosts (beside reload's
  >   superseded-host ending R-SC37A and deleted-session Restart retry R-TTSY5): it shuts down readable live hosts whose
  >   tag names no known session or tab, and removes sockets of hosts that are gone (limits in R-0S6R5, R-SZKEH, R-XA5BZ
  >   and R-JWCYN).
  >
  > The maintainer approved this start-up reclaim of orphaned terminal hosts ("Approve startup reclaim") under R-7NVTN
  > (distinct from reload's ending of superseded agent terminal hosts, R-SC37A, and the startup retry of deleted-session
  > Restart cleanups, R-TTSY5). The program of a host it shuts down gets the terminal's hangup. Agent hosts have their
  > own approved reclaim, which mirrors this one (R-45HRB).

#### 35. `R-K4WGF` in `crates/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-K4WGF: Which build is newer is always decided by the helm's SemVer precedence, `farhelm_helm::build_is_newer`.
  >
  > It is the same comparison the host list uses for a host's build, so there is one rule for which build is newer. The
  > function lives in `crates/farhelm-helm/src/hosts.rs` and is re-exported from the helm crate's root; the desktop
  > updater uses it.

- **Approved / planned new text:**

  > - R-K4WGF: In the host list and desktop updater, which build is newer is decided by `farhelm_helm::build_is_newer`
  >   (upgrade-floor checks use R-DV5XJ and the installer keeps its own comparison).
  >
  > The desktop updater and the host list share `farhelm_helm::build_is_newer` (in `crates/farhelm-helm/src/hosts.rs`,
  > re-exported from the helm crate's root). Crates that cannot depend on `farhelm-helm` keep their own comparisons:
  > upgrade-floor checks use `farhelm_proto::version::below_upgrade_floor` (R-DV5XJ), and `farhelm internal install`
  > uses its own SemVer check in `crates/farhelm-supervisor/src/installation/install.rs`.

#### 36. `R-A9FF3` in `crates/farhelm-supervisor/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-A9FF3: The state directory's entries are listed in detail, with `<state_dir>/hosts/` and `<state_dir>/agents/`
  >   at mode 0700 and each `<state_dir>/launch/` spec, `agent-credentials` and `github-token` at 0600; each entry's
  >   owner documents its contents.

- **Approved / planned new text:**

  > - R-A9FF3: The state directory's entries are inventoried in detail (each owned by its module), with
  >   `<state_dir>/hosts/` and `<state_dir>/agents/` at mode 0700 and each `<state_dir>/launch/` spec,
  >   `agent-credentials` and `github-token` at 0600.
  >
  > (Detail enumerates `supervisor.lock`, `running-version`, `desktop-supervisor.json`, `attachments/`, `integrations/`,
  > `spare-builds/`, `container-launch`, `checkout-preparation/`, legacy `snapshots/`, and `<state_dir>/launch/`'s
  > `.held`/`.launched` marks and host/tab/agent launch records beside the existing entries.)

#### 37. `R-HGZ4T` in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-HGZ4T: A user's Delete of an environment session is `ControlMsg::DeleteSessionOrSeal` (protocol 76), accepted
  >   only from the helm's full-authority connection.

- **Approved / planned new text:**

  > - R-HGZ4T: A user's Delete of an environment session is `ControlMsg::DeleteSessionOrSeal` (protocol 76), accepted on
  >   a full-authority connection and refused on session-authenticated connections.

#### 38. `R-CMP9H` in `crates/farhelm-supervisor/src/service/core/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-CMP9H: Ordinary restarts that resume keep the captured identity, its source and its ownership version; only the
  >   OMP launch-provenance columns clear (a fresh Claude start clears the capture too, R-XV9Y4).
  >
  > Why: the OMP provenance columns describe the launch, not the conversation.

- **Approved / planned new text:**

  > - R-CMP9H: Ordinary restarts that resume keep the captured identity, its source and its ownership version;
  >   launch-provenance columns clear — the shared report pin (`codex_report_pin`) and OMP's reporter asset and launch
  >   program (a fresh Claude start clears the capture too, R-XV9Y4).
  >
  > Why: the report pin and OMP provenance columns describe the launch process, not the conversation.

#### 39. `R-FMHBT` in `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-FMHBT: Every spawn re-expands the stored `{farhelm_args}`, so an existing Codex session gains `--no-daemon` at
  >   its next start, restart or resume; a running process keeps its old command.

- **Approved / planned new text:**

  > - R-FMHBT: Every spawn re-expands the stored `{farhelm_args}`, so an existing Codex agent session or declared-Codex
  >   command session (excluding legacy sessions, R-89EZQ) gains `--no-daemon` at its next start, restart or resume; a
  >   running process keeps its old command.

#### 40. `R-SSCZG` in `crates/farhelm-supervisor/src/launch/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-SSCZG: A launch spec holds nothing the session's row does not already hold, except an agent-requested create's
  >   initial prompt, of which the row keeps only a digest.
  >
  > A launch spec carries the agent's command line and the session credential. Apart from one thing, it holds nothing
  > the session's own database row does not already hold, in the same private state directory, for the session's whole
  > lifetime (the plaintext invocation, and the credential kept so a restart can inject the same one). The exception is
  > an agent-requested create's initial prompt: the create appends it to the command line, while the row keeps only its
  > digest.

- **Approved / planned new text:**

  > - R-SSCZG: A launch spec holds nothing the session's row does not already hold, except an agent-requested create's
  >   initial prompt (of which the row keeps only a digest) and a named start's or named Restart with's transient argv.
  >
  > A launch spec carries the agent's command line and the session credential. Apart from two things, it holds nothing
  > the session's own database row does not already hold, in the same private state directory, for the session's whole
  > lifetime (the plaintext invocation, and the credential kept so a restart can inject the same one): an
  > agent-requested create's initial prompt (appended to the command line while the row keeps only its digest) and a
  > named start's or named Restart with's transient argv carrying the selected conversation.

#### 41. `R-T7MEZ` in `crates/farhelm-supervisor/src/hosts/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-T7MEZ: Only gone sockets' files may be removed, and removal re-judges goneness and the file's identity at the
  >   moment of removal; anything unsettled keeps the file.

- **Approved / planned new text:**

  > - R-T7MEZ: In a running supervisor (discovery and startup reclaim), only gone sockets' files may be removed,
  >   re-judging goneness and file identity at removal and keeping anything unsettled (`stop-terminal-hosts` uses
  >   R-MF7C8 instead).

#### 42. `R-QGEBR` in `crates/farhelm-supervisor/src/hosts/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-QGEBR: Socket-file removal runs only in the supervisor holding the state directory's lock, never concurrently
  >   with its own spawns there.

- **Approved / planned new text:**

  > - R-QGEBR: Discovery socket-file removal runs only in the supervisor holding the state directory's lock, never
  >   concurrently with its own spawns there (`stop-terminal-hosts` runs without a lock per R-YMW5B).

#### 43. `R-3CPK9` in `crates/farhelm-supervisor/src/hosts/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-3CPK9: When to remove gone sockets is the startup reclaim's policy, not discovery's.

- **Approved / planned new text:**

  > - R-3CPK9: Inside a running supervisor, when to remove gone sockets is the startup reclaim's policy, not discovery's
  >   (`stop-terminal-hosts` removes unserved sockets on its own path, R-MF7C8).

#### 44. `R-F8MHP` in `crates/farhelm-supervisor/src/checkouts/trash/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-F8MHP: Recursive deletion lives only in the trash module, so the checkout registry keeps its rule of never
  >   removing recursively.

- **Approved / planned new text:**

  > - R-F8MHP: Recursive deletion of managed checkouts and archives lives in the trash module, so the checkout registry
  >   keeps its rule of never removing recursively (unselected repository-cache generations are removed by the cache
  >   sweep, R-PVFKG).

#### 45. `R-JT6BN` in `crates/farhelm-supervisor/src/checkouts/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Beyond R-74JV4: an outright refusal is no support for a no-replace rename (as on NFS, CIFS and some FUSE mounts), or
  > a cross-device, permission or read-only refusal; it moves nothing.

- **Approved / planned new text:**

  > Beyond R-74JV4: an outright refusal is no support for a no-replace rename (as on NFS, CIFS and some FUSE mounts), a
  > destination path too long (`ENAMETOOLONG`), or a cross-device, permission or read-only refusal; it moves nothing.

#### 46. `R-0FP2B` in `crates/farhelm-supervisor/src/service/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-0FP2B: The supervisor database (version 36) holds the owner record, left empty on upgrade; provisioning probes
  >   never populate it.

- **Approved / planned new text:**

  > - R-0FP2B: The supervisor database (since schema 36) holds the owner record, left empty on upgrade; provisioning
  >   probes never populate it.

#### 47. `R-NCAFY` in `crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > at worst, for a first stage that never finishes, about twenty seconds (its five-second wait, the verified signal's
  > graces, a forked second stage's five-second wait).

- **Approved / planned new text:**

  > at worst, for a first stage that never finishes, about twenty seconds normally (its five-second wait, the verified
  > signal's graces, a forked second stage's five-second wait), up to about forty seconds when process-table reads stall
  > (R-2BBXB) and up to about forty-eight seconds including the connect refusal window.

#### 48. `R-JNRMR` in `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > It is held exclusively by the removal of an ended host's socket file (by a create or by Delete), and by any scan of
  > the socket directory inside a running supervisor (today `serve`'s reload).

- **Approved / planned new text:**

  > It is held exclusively by the removal of an ended host's socket file (by a create or by Delete), and by any scan of
  > the socket directory inside a running supervisor (today `serve`'s reload and the startup reclaim, R-ZBTJ4).

#### 49. `R-1P2ZG` in `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Known gap: these keep a session undeletable until a person deals with them: a record that cannot be read or decoded;
  > a record whose socket serves another terminal's host; a recorded host whose process is not known, whose command line
  > the verified signal rejects (it does not end with `--socket` and that socket's path), or that survives SIGKILL; and
  > a recorded host whose child runs but cannot be read to pin it.

- **Approved / planned new text:**

  > Known gap: these keep a session undeletable until a person deals with them: a record that cannot be read or decoded;
  > a record whose socket serves another terminal's host; an unrecorded startup placeholder whose socket is served by an
  > unexpected host (R-DMQQK); a recorded host whose process is not known, whose command line the verified signal
  > rejects (it does not end with `--socket` and that socket's path), or that survives SIGKILL; and a recorded host
  > whose child runs but cannot be read to pin it.

#### 50. `R-6EKEX` in `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > at reload the causes are no answer, another protocol version, busy, a tag this build cannot read, a tag naming
  > another launch, a socket directory that cannot be scanned, or a launch record that cannot be read.

- **Approved / planned new text:**

  > at reload the causes are no answer, another protocol version, busy, a tag this build cannot read, a tag naming
  > another launch, a running child whose process cannot be read to pin, a socket directory that cannot be scanned, or a
  > launch record that cannot be read.

#### 51. `R-5TQY9` in `crates/farhelm-supervisor/src/service/status/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-5TQY9: A new session's work-start key starts at its creation time in milliseconds.
  >
  > ### R-5TQY9: A new session's work-start key

- **Approved / planned new text:**

  > - R-5TQY9: A new session's work-start key starts at its whole-second creation time in milliseconds and raises the
  >   allocator floor rather than reserving monotonically.
  >
  > ### R-5TQY9: A new session's work-start key
  >
  > A new session starts with `created_at * 1000` (saturating) and raises the supervisor's work-start allocator floor to
  > at least that value, rather than allocating a monotonic burst key.

#### 52. `R-E9Y4G` in `crates/farhelm-supervisor/src/service/status/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-E9Y4G: Work-start keys are epoch milliseconds allocated monotonically per supervisor, seeded from the greatest
  >   loaded key; each start reserves `max(now_ms, previous + 1)`, saturating.
  >
  > The key is milliseconds since the epoch, but allocation is supervisor-local monotonic state rather than a bare clock
  > read: startup seeds it to the greatest effective key across every loaded row, ended rows included, and a start
  > reserves `max(now_ms, previous + 1)` with saturation.

- **Approved / planned new text:**

  > - R-E9Y4G: Observed work-start burst keys are epoch milliseconds allocated monotonically per supervisor, seeded from
  >   the greatest loaded key and creation keys (R-5TQY9); each observed burst reserves `max(now_ms, previous + 1)`,
  >   saturating.
  >
  > The key is milliseconds since the epoch, and observed work-start bursts allocate from supervisor-local monotonic
  > state rather than a bare clock read: startup seeds it to the greatest effective key across every loaded row (ended
  > rows included), new sessions raise the floor with their creation key (R-5TQY9), and each observed burst reserves
  > `max(now_ms, previous + 1)` with saturation.

#### 53. `R-7D4YH` in `crates/farhelm-helm/src/store/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > The writes are host removal, the host command permission, the YOLO setter, both browser-link permission setters, and
  > preference patches that set or clear tunnel consent.

- **Approved / planned new text:**

  > The writes are host removal, the host command permission, the own-host session permission
  > (`own_sessions_without_asking`), the YOLO setter, both browser-link permission setters, preference patches that set
  > or clear tunnel consent, and recording an environment seal (`remember_environment_seal`).

#### 54. `new-rule-schema-107-json-paths` in `crates/farhelm-helm/src/store/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > no current rule

- **Approved / planned new text:**

  > Schema 107's subscription-login cleanup (`REMOVE_SUBSCRIPTION_LOGINS`) directly rewrites JSON paths in
  > `hosts.tensorlake_credential_delivery` (`claude_environment`, `codex_environment`, `claude`, `codex`, `codex_auth`)
  > and `tensorlake_recipes.spec_json` (`claude_login_credential`, `codex_login_credential`) under `json_valid` guards;
  > changing those stored JSON keys or shapes must keep schema-107 migration and replay valid.

#### 55. `R-SQ5AE` in `crates/farhelm-helm/src/store/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-SQ5AE: The store forgets a Tensorlake host row only when handed a `SandboxDeleted` proof for that row, and
  >   refuses to retarget such a row.
  >
  > `remove_host_row` refuses a Tensorlake row without the proof. Teardown constructs the proof, as does registration
  > rollback before a create request. A retarget of such a row is refused at the store as well (`DestinationManaged`);
  > no proof permits one, since a sandbox's destination cannot be corrected.

- **Approved / planned new text:**

  > - R-SQ5AE: The store forgets a session-owned environment host row (Tensorlake or Podman) only when handed an
  >   `environment::Destroyed` proof for that row, and refuses to retarget such a row.
  >
  > `remove_host_row` refuses a Tensorlake or Podman environment row without an `environment::Destroyed` proof for that
  > host. Teardown constructs the proof, as does registration rollback before a create request. A retarget of such a row
  > is refused at the store as well (`DestinationManaged`); no proof permits one, since a session-owned environment's
  > destination cannot be corrected.

#### 56. `R-DT3KE` in `packaging/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-DT3KE: `FARHELM_RELEASE_BUILD` (set, non-empty) marks a release build and does one thing: helms default to
  >   downloading host payloads from their own release.
  >
  > A release build is marked by `FARHELM_RELEASE_BUILD`, set and not empty while the crates compile. The mark does
  > exactly one thing: `crates/farhelm-helm/build.rs` turns it into `cfg(farhelm_release_build)`, which makes a helm
  > (the desktop app's embedded one included) default to downloading its host payloads from its own version's release
  > instead of having none (the provisioning rules say what follows from that). The release workflow exports it for
  > every build job.

- **Approved / planned new text:**

  > - R-DT3KE: `FARHELM_RELEASE_BUILD` (set, non-empty) marks a release build: helms default to downloading host
  >   payloads from their own release, and `farhelm internal build-info` reports `release-build=yes` for release
  >   validation.
  >
  > A release build is marked by `FARHELM_RELEASE_BUILD`, set and not empty while the crates compile.
  > `crates/farhelm-helm/build.rs` turns it into `cfg(farhelm_release_build)` (exposed as
  > `farhelm_helm::RELEASE_BUILD`), which both makes a helm (the desktop app's embedded one included) default to
  > downloading its host payloads from its own version's release instead of having none, and makes
  > `farhelm internal build-info` report `release-build=yes` for `sign-sums.yml`'s pre-signing check. The release
  > workflow exports it for every build job.

#### 57. `new-rule-release-build-info-gate` in `releasing/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > no current rule

- **Approved / planned new text:**

  > Before signing `SHA256SUMS`, release validation (`.github/workflows/sign-sums.yml`) executes the published Linux
  > x86_64 `farhelm` artifact and requires `--version` to match `farhelm <version>` and `farhelm internal build-info` to
  > print the exact bytes `version=<version>\nrelease-build=yes\n`.

#### 58. `R-M3TA9` in `crates/farhelm-supervisor/src/hosts/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-M3TA9: Hosts are found only as sockets directly in `<dir>/hosts` and `<dir>/agents`, each through one no-follow
  >   handle; a symlinked, non-directory or unopenable one is refused and nothing in it is contacted.

- **Approved / planned new text:**

  > - R-M3TA9: Hosts are found only as sockets directly in `<dir>/hosts` and `<dir>/agents`, each through one no-follow
  >   handle; a symlinked, non-directory or unopenable one is refused (nothing in it is contacted), the other
  >   directory's hosts are still stopped, and the refusal fails the run.

#### 59. `R-B2T5W` in `crates/farhelm-supervisor/src/hosts/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-B2T5W: Each host is connected with take-over offering protocol version 1 and sent `Shutdown`, falling back to
  >   the verified signal when it does not answer, stays busy, welcomes another version, or does not end.

- **Approved / planned new text:**

  > - R-B2T5W: Each host is connected through a separate client with a fixed version-1 codec (not the terminal client's
  >   codec) with take-over offering protocol version 1 and sent `Shutdown`, falling back to the verified signal when it
  >   does not answer, stays busy, welcomes another version, or does not end.

#### 60. `R-E956A` in `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-E956A: After the stop and before the generation claim, Restart reads the old host's history once its runtime
  >   caught up and processed the exit, or after at most 5 s what it had processed, encoded on the blocking pool by the
  >   old runtime (no seed: R-817Q5, R-KTME5).

- **Approved / planned new text:**

  > - R-E956A: After the stop and before the generation claim, a terminal Restart reads the old host's history once its
  >   runtime caught up and processed the exit (or after at most 5 s what it had processed), encoded on the blocking
  >   pool by the old runtime (no seed: R-817Q5, R-KTME5); a directly integrated agent instead copies its runtime's
  >   transcript before stopping and waits for nothing.

#### 61. `R-3CZP5` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-3CZP5: An unrestricted mode latches YOLO for the run, which a conversation clear keeps; a Guarded launch that
  >   cannot be guarded fails before its first turn, or before a cleared conversation's first (detail).

- **Approved / planned new text:**

  > - R-3CZP5: A switch to an unrestricted mode latches YOLO for the run (repeating an already-recorded mode does not),
  >   which a conversation clear keeps; a Guarded launch that cannot be guarded fails before its first turn, or before a
  >   cleared conversation's first (detail).

#### 62. `R-A6JEC` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-A6JEC: Mode, model and effort apply before the first turn, and a conversation clear applies a Guarded launch's
  >   asking mode and the model and effort in use to the new conversation (R-BWGME); a named conversation continues by
  >   resume or load, else the named start or Restart fails and opens no new one; while the session's run advertises
  >   neither, it captures nothing new, an earlier capture is kept, and no Restart of that launch is offered (detail).

- **Approved / planned new text:**

  > - R-A6JEC: Mode, model and effort apply before the first turn, and a conversation clear applies a Guarded launch's
  >   asking mode and the model and effort in use to the new conversation (R-BWGME); a named conversation continues by
  >   resume or load (a load's replay replaces the carried transcript only after the current run's checkout-preparation
  >   notices, R-20EX4), else the named start or Restart fails and opens no new one; while the session's run advertises
  >   neither, it captures nothing new, an earlier capture is kept, and no Restart of that launch is offered (detail).

#### 63. `R-NBT3T` in `CONTRACT/security.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-NBT3T: Settings allow HTTP for a private ntfy server, which then receives titles, host names, blocked
  > alerts' agent-written reasons and any token without TLS (known gap). Detail: ### R-NBT3T: Plain-HTTP ntfy (no body
  > text)

- **Approved / planned new text:**

  > Summary: - R-NBT3T: Settings accept any plain-HTTP ntfy server URL without restricting it to private addresses or
  > warning, so any HTTP server configured there receives titles, host names, blocked alerts' agent-written reasons and
  > any token without TLS (known gap). Detail: ### R-NBT3T: Plain-HTTP ntfy
  >
  > Plain HTTP is allowed so users can point alerts at a private ntfy server, but Settings do not restrict HTTP URLs to
  > private addresses or warn when a public HTTP server is saved. Any server saved with `http://` receives session
  > titles, host names, blocked alerts' agent-written reasons and any saved access token without TLS.

#### 64. `R-5Q8F9` in `CONTRACT/desktop-chrome-and-ui.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-5Q8F9: Picking a template in the switcher opens New with its edits applied (query not used as the
  > name), behind a cancellable loading state until inputs are ready. Detail: ### R-5Q8F9: Picking a template
  >
  > New allows draft edits only once the template inputs are ready.

- **Approved / planned new text:**

  > Summary: - R-5Q8F9: Picking a template in the switcher opens New immediately on its default prefill and applies the
  > template once the launcher's catalog finishes loading, without using the switcher query as the session name (known
  > gap: no loading state blocks edits or Launch during that brief read). Detail: ### R-5Q8F9: Picking a template
  >
  > Picking a template in the quick switcher opens New on its ordinary prefill right away and applies the template's
  > edits as soon as the launcher's local catalog read finishes; the switcher query is not used as the session name.
  >
  > Accepted gap: there is no loading state holding edits back during that brief local read. Typing in that frame or two
  > can be overwritten when the template applies, and pressing Launch before it finishes starts the plain prefill and
  > drops the pending template.

#### 65. `R-QHC43` in `CONTRACT/direct-agents.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Detail: `/model` and `/effort` change the session's advertised configuration options, and an unrecognized `/command`
  > submitted with `Enter` is forwarded as a normal prompt. A `/model` or `/effort` choice lasts for the agent's run and
  > survives `/clear`; Restart starts again from the launch's model and effort, and Restart with opens on those launch
  > settings.

- **Approved / planned new text:**

  > Detail: `/model` and `/effort` change the session's advertised configuration options, and an unrecognized `/command`
  > submitted with `Enter` is forwarded as a normal prompt. A `/model` or `/effort` choice lasts for the agent's run and
  > carries over across `/clear` while the new conversation still offers that choice; if it does not, Farhelm warns and
  > leaves the agent's own setting in place. Restart starts again from the launch's model and effort on the same terms
  > (warning and leaving the agent's own setting if the restarted conversation does not offer it), and Restart with
  > opens on those launch settings.

#### 66. `R-7SXR6` in `CONTRACT/harness-antigravity.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-7SXR6: Antigravity (ACP) takes a prompt while a turn is open: the prompt ends the open turn as
  > finished, and commands the agent left running keep running into the new turn (exception in detail). Detail: While
  > only commands the agent left running hold its turn open, the session shows the turn as working and Running (accepted
  > gap). Cancelling the turn, with Escape or Ctrl+C, also ends those commands. While a permission request is pending, a
  > prompt waits as for any agent.

- **Approved / planned new text:**

  > Summary: - R-7SXR6: Antigravity (ACP) takes a prompt while a turn is open: the prompt ends the open turn as
  > finished, and commands the agent left running keep running into the new turn (exceptions in detail). Detail: While
  > only commands the agent left running hold its turn open, the session shows the turn as working and Running (accepted
  > gap). Cancelling the turn, with Escape or Ctrl+C, also ends those commands. While a permission request is pending,
  > or after a cancel has been sent on the open turn and before that turn finishes, a prompt waits as for any agent.

#### 67. `R-EH4TX` in `CONTRACT/attachments.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-EH4TX: Cancelling or disconnecting during final publication (Quit included) may leave a complete
  > attachment with no acknowledged path; stopping the wait does not roll back (known gap).

- **Approved / planned new text:**

  > Summary: - R-EH4TX: Cancelling, disconnecting (Quit included) or a disk-stage timeout during final publication may
  > leave a complete attachment with no acknowledged path; stopping the wait does not roll back (known gap).

#### 68. `R-ESBSE` in `CONTRACT/templates-quick-launch.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-ESBSE: Applying by shortcut to the open launcher leaves focus and search text alone while the focused
  > control survives; when the edits remove it, focus returns to the launcher's search.

- **Approved / planned new text:**

  > Summary: - R-ESBSE: Applying by shortcut to the open launcher leaves focus and search text alone while the focused
  > control survives; when the edits remove it, focus returns to the launcher's search unless the user moved on
  > (R-8E0C9).

#### 69. `R-VYHXV` in `crates/gui/farhelm-gui/src/templates/INTERNALS.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > Summary: - R-VYHXV: Applying a batch by shortcut leaves focus where it is; when the batch's edits remove the focused
  > control, focus goes to the launcher's search.

- **Approved / planned new text:**

  > Summary: - R-VYHXV: Applying a batch by shortcut leaves focus where it is; when the batch's edits remove the focused
  > control, focus goes to the launcher's search unless the user moved on (R-8E0C9).

#### 70. `R-K9R36` in `crates/farhelm/src/agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-K9R36: `farhelm agent restart` always resumes and forwards the caller's consent unchanged to the owning
  > supervisor, which rechecks resumability and working state; the CLI never infers consent.

- **Approved / planned new text:**

  > Summary: - R-K9R36: `farhelm agent restart` uses Restart's single resuming path (narrow fresh-start/lookup
  > exceptions in R-KFY26 and R-X7AK4) and forwards the caller's consent unchanged to the owning supervisor, which
  > rechecks resumability and working state; the CLI never infers consent.

#### 71. `R-AZYTS` in `crates/farhelm/src/agent/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > Summary: - R-AZYTS: `farhelm agent restart --mode` is parsed, hidden, only to be refused with a message saying every
  > restart resumes and to drop the flag.

- **Approved / planned new text:**

  > Summary: - R-AZYTS: `farhelm agent restart --mode` is parsed, hidden, only to be refused with a message saying
  > Restart has a single mode and to drop the flag.

#### 72. `R-FTXSA` in `crates/farhelm/src/agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-FTXSA: `farhelm spawn --inherit-agent` needs the helm, because every spawn waits for the user.

- **Approved / planned new text:**

  > Summary: - R-FTXSA: `farhelm spawn --inherit-agent` needs the helm, because the owning helm decides every spawn
  > (approval or waiver, R-RS4TZ).

#### 73. `NEW-BUILD-INFO` in `crates/farhelm/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > no current rule

- **Approved / planned new text:**

  > Summary: - R-<NEW>: `farhelm internal build-info` exits 0 and writes exactly two `key=value` lines with no spaces
  > (`version=<version>` matching `farhelm --version`, then `release-build=yes` or `release-build=no`), compared
  > byte-for-byte by the release signing workflow. Detail: `farhelm internal build-info` prints
  > `version=<CARGO_PKG_VERSION>\nrelease-build=yes|no\n` (reflecting `farhelm_helm::RELEASE_BUILD`, R-DT3KE) with exit
  > status 0 and nothing else. `.github/workflows/sign-sums.yml` compares those bytes exactly, so changing the format
  > requires updating that check in the same change. enforced_by:
  > test:crates/farhelm/src/main.rs::build_info_renders_a_marked_build_exactly, review

#### 74. `R-JF74J` in `crates/gui/farhelm-gui/src/layers/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail: So the feature anchors it to the element the product names for the current state (the terminal area, or the
  > main area with no session open), best one element drawn under the same key in both states, and otherwise shows the
  > pill again on the new anchor when a session opens or closes.

- **Approved / planned new text:**

  > Detail: So the feature anchors it to the element the product names for the current state (the main area in every
  > connected state, R-CST41 and R-SG8P5), best one element drawn under the same key in both states, and otherwise shows
  > the pill again on the new anchor when a session opens or closes.

#### 75. `R-VKBN0` in `crates/gui/farhelm-gui/src/launcher/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-VKBN0: The full raw initial prompt is bound to the create key and the fresh-checkout retry identity and
  > sent by one body builder for every kind of create. Detail: The prompt is re-read after asynchronous key minting, and
  > the one body builder serves ordinary, named, fresh-checkout and Replace-with creates.

- **Approved / planned new text:**

  > Summary: - R-VKBN0: The full raw initial prompt is sent by one body builder for every kind of create. Detail: The
  > one body builder serves ordinary, named, fresh-checkout and Replace-with creates (the GUI sends no create request
  > keys, R-8BYNK, R-QH0VN).

#### 76. `R-12H9H` in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-12H9H: A blocked session reads as waiting only through `SessionRow::effectively_waiting` on the status
  > surfaces (list in detail); lifecycle guards (Restart's working question R-ZHVGQ, Replace, Delete, Suspend) read the
  > raw supervisor status, so a blocked mark never counts there. Detail: Beyond R-3N5WK: The surfaces that ask
  > `effectively_waiting`, and nothing else does: [4 status bullets]

- **Approved / planned new text:**

  > Summary: - R-12H9H: A blocked session reads as waiting through `SessionRow::effectively_waiting` on the status
  > surfaces and attention-signal checks (list in detail); lifecycle guards (Restart's working question R-ZHVGQ,
  > Replace, Delete, Suspend) read the raw supervisor status, so a blocked mark never counts there. Detail: Beyond
  > R-3N5WK: The callers that ask `effectively_waiting` are the four status surfaces (row live mark, mute bell, local
  > status filter, status sounds) and the switch (R-B7W3Y) and interaction (R-0Y33Y) attention-signal checks; lifecycle
  > guards read the raw supervisor status.

#### 77. `R-S3PJN` in `crates/gui/farhelm-gui/src/components/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail: No row or view runs its own timer: GPUI's `BackgroundExecutor::timer`, `request_animation_frame` and
  > `on_next_frame` are banned in the GUI crates outside their owners (the ticker, the channel's watchdog and heartbeat,
  > and the prompt's old-answer guard `prompt::when_shown`, which asks for one frame per reword).

- **Approved / planned new text:**

  > Detail: No row or view runs its own timer: GPUI's `BackgroundExecutor::timer`, `request_animation_frame` and
  > `on_next_frame` are banned in the GUI crates outside their owners (the ticker, and the prompt's old-answer guard
  > `prompt::when_shown`, which asks for one frame per reword; the channel's watchdog and heartbeat run outside
  > `crates/gui/` in `crates/farhelm-helm-client`).

#### 78. `R-9KBGZ` in `crates/gui/farhelm-gui/src/components/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-9KBGZ: A compared identity shows only printable ASCII other than `<`, `(` and `)` as itself; its
  > compact form is named in full. Detail: Beyond R-ZTSHZ (compared identities never look alike): an identity the user
  > compares (an installation or session id) has a stricter presentation in the same notation: only printable ASCII
  > other than `<`, `(` and `)` shows as itself, so no two identities look alike.

- **Approved / planned new text:**

  > Summary: - R-9KBGZ: A compared identity shows only visible (graphic) ASCII other than `<`, `(` and `)` as itself
  > (spaces are escaped); its compact form is named in full. Detail: Beyond R-ZTSHZ (compared identities never look
  > alike): an identity the user compares (an installation or session id) has a stricter presentation in the same
  > notation: only visible (graphic) ASCII other than `<`, `(` and `)` shows as itself (spaces are escaped), so no two
  > identities look alike.

#### 79. `R-GV0F6` in `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-GV0F6: Trash notices arrive through the pushed `Notices` collection; the trash mounts no timer or
  > channel of its own; changes made through another helm are noticed on first connection, on reconnect, or when the
  > dialog opens. Detail: Trash notices arrive in the helm's pushed `Notices` collection like every other notice, so no
  > timer or channel of the trash's own is mounted.

- **Approved / planned new text:**

  > Summary: - R-GV0F6: Trash notices arrive through the pushed `Notices` collection with no idle polling timer or
  > channel of their own (active removal rechecks use R-63DS4's 3 s timer); changes made through another helm are
  > noticed on first connection, on reconnect, or when the dialog opens. Detail: Trash notices arrive in the helm's
  > pushed `Notices` collection like every other notice, so no channel or idle polling timer of the trash's own is
  > mounted (only a host actively reporting `removing` is rechecked every 3 s under R-63DS4).

#### 80. `R-RY5HT` in `crates/gui/farhelm-gui/src/store/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail: The key kinds: a session, a host, a template, the preferences, or a launch or a host being added, neither of
  > which has its ID yet. A host and a session that share an ID string stay independent.

- **Approved / planned new text:**

  > Detail: The key kinds cover sessions, session groups (and new-group creation), hosts, templates, preferences,
  > pending launches and host adds (numbered until they have an ID), a session's tunnels, individual terminal tabs,
  > approval requests, feedback submission, a host's trash, credentials, custom agents, and recipes. Keeping independent
  > work (tunnels, tabs, trash) on separate key kinds prevents it from blocking session or host lifecycle actions, and
  > keys of different kinds sharing an ID string stay independent.

#### 81. `R-BH250` in `crates/gui/farhelm-gui/src/templates/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-BH250: The launcher reads templates when it opens and again whenever the Templates dialog closes.
  > Detail: The launcher reads templates when it opens and again whenever the Templates dialog closes, using the
  > existing revision bump and focus return.

- **Approved / planned new text:**

  > remove this promise (record `retired: R-BH250` in `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md` noting
  > that GPUI reads pushed templates directly from the store per R-8WRYM without rereading on open or Templates close)

#### 82. `R-AH1B8` in `crates/gui/farhelm-gui/src/templates/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: - R-AH1B8: Accepted gap: a template Delete with no usable reply reports that deletion may have happened,
  > clears Undo and refreshes only the list; there is no lost-reply reconciliation. Detail: A Delete with no usable
  > reply reports that deletion may have happened, clears Undo, and refreshes only the template list; helm refusals
  > retain their existing error. This is a local stopgap, not lost-reply reconciliation.

- **Approved / planned new text:**

  > remove this promise (record `retired: R-AH1B8` in `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md` noting
  > that this old-app HTTP-timeout stopgap does not exist in GPUI, where channel breaks trigger the whole-window reset
  > under R-B403W / R-SWM7Z)

#### 83. `R-GHG95` in `crates/farhelm-proto/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: Within one protocol version, shipped or not, a new optional field with a decode default whose omission a
  > receiver can ignore harmlessly is additive; a new tagged variant or required field is not, and needs a bump once its
  > version has shipped (R-62WE3).

- **Approved / planned new text:**

  > Summary: Within one protocol version, shipped or not, a new optional field with a decode default whose omission a
  > receiver can ignore harmlessly is additive only on tolerantly decoded wire types; a new field on a strictly decoded
  > type (such as SessionLaunch, LaunchRequest, their nested launch types, or SpawnPlacement), a new tagged variant, or
  > a required field is not additive and needs a bump once its version has shipped (R-62WE3). (Detail reconciled to
  > explain that deny_unknown_fields types reject unknown fields on older same-version peers and are never additive.)

#### 84. `R-62WE3` in `crates/farhelm-proto/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: Once a protocol version has shipped, a new tagged variant, a required field or a non-additive edit (such as
  > making a field nullable) needs a version of its own; an additive field (R-GHG95) does not.

- **Approved / planned new text:**

  > Summary: Once a protocol version has shipped, a new tagged variant, a required field, a new field on a strictly
  > decoded type (R-GHG95), or a non-additive edit (such as making a field nullable) needs a version of its own; an
  > additive field on a tolerantly decoded type (R-GHG95) does not. (Detail reconciled to match.)

#### 85. `R-PSX9S` in `crates/farhelm-proto/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: Every terminal detach carries a DetachCode (taken_over, stalled, tab_closed, replaced, other) beside
  > free-text reason; the helm forwards the code in its detached notice.

- **Approved / planned new text:**

  > Summary: Every terminal detach carries a DetachCode (taken_over, stalled, tab_closed, replaced, other) beside
  > free-text reason (forwarded in the helm's detached notice), and a non-displacing attach refused for another holder
  > returns ErrorKind::TakenOver rather than a message-matched Conflict.

#### 86. `R-MV2BV` in `crates/farhelm-proto/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail: The types live in `farhelm_proto::tensorlake::recipes`.

- **Approved / planned new text:**

  > Detail: The types live in `farhelm_proto::recipes` (re-exported at `farhelm_proto::tensorlake::recipes` for
  > compatibility).

#### 87. `R-GC02T` in `crates/farhelm-proto/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: The hello's two free-text fields are capped at 256 bytes each at handshake decode; over-long is refused,
  > never truncated, and only length (never shape) is checked.
  >
  > Detail: The two free-text fields are the build version and the host identity.

- **Approved / planned new text:**

  > Summary: Every retained free-text field in the hello is length-capped at handshake decode (256 bytes for build
  > version, host identities, take-over and owner revisions; 1024 for auth.session_id; 128 for auth.token), refused
  > rather than truncated with only length (never shape) checked; helm IDs and display tags are checked by fixed length
  > and character class, and unretained role is uncapped.
  >
  > Detail: Enumerates all seven length-capped retained fields (`build_version`, `host_identity`, `auth.session_id`,
  > `auth.token`, `helm.expected_host_identity`, `helm.take_over`, `helm_owner_refusal.owner_revision`) with their exact
  > caps, plus fixed-format checks on `helm.identity.id` (64 ASCII hex chars) and helm display tags (4 lowercase ASCII
  > alphanumeric chars), and notes that `role` is uncapped because it is not retained.

#### 88. `R-EC7RJ` in `crates/farhelm-proto/src/launch/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: The compiler refuses the five reserved supervisor placeholders as whole custom words. Custom option words
  > go where YOLO flags go, before trust flags and the resume selector. For Antigravity (TUI) and Grok Build 2.x, a bare
  > `--` and any following words come after those options.

- **Approved / planned new text:**

  > Summary: The compiler refuses the reserved supervisor placeholders (`RESERVED_PLACEHOLDERS`) as whole custom words.
  > Custom option words go where YOLO flags go, before trust flags and the resume selector. For Antigravity (TUI) and
  > Grok Build 2.x, a bare `--` and any following words come after those options.

#### 89. `R-77XBE` in `crates/farhelm-proto/src/direct_agent/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: Decoding is hardened as the grid's is (R-29ZYE): length before parsing, objects only, unknown `t` refused,
  > every identifier, label and list bounded; identifiers refuse control characters.

- **Approved / planned new text:**

  > Summary: Decoding is hardened as the grid's is (R-29ZYE): length before parsing, objects only, unknown `t` refused,
  > every identifier, label and list bounded (and a permission request offers at least one option); identifiers refuse
  > control characters.

### Planning spec-compliance findings carried into execution

- PR 09 (trailing-spec-text-helm-modules.md): add R-JC44E in crates/farhelm-helm/CONTRACT.md alongside R-ZAP99 in
  crates/farhelm-helm/INTERNALS.md so both include background Podman probe refreshes (POST /api/hosts/{id}/podman-probe,
  R-EKE6Y); R-ZAP99 defers its list directly to R-JC44E.
- PR 09 (trailing-spec-text-helm-modules.md): explicitly include updating the [[owns]] reason for ensure.rs in
  crates/farhelm-helm/src/manager/CONTRACT.md:10 alongside R-0VR9F in manager/INTERNALS.md, and coordinate R-FZTH7 and
  R-KKKEH with unlanded host-credentials-and-cleanup.md PRs 01 and 04.
- PR 02 (trailing-restart-always-resumes-text-stale.md): when rewording refuse_restart_mode in
  crates/farhelm/src/main.rs, keep naming the replacement (dropping --mode) so R-BA5NJ in CONTRACT/agent-cli-launch.md
  continues to hold.
- PR 04, PR 05, PR 07: record spec-lore/HISTORY.md entries for each maintainer-approved product or approval-requirement
  rule edit (R-7NVTN, R-RCF9H, R-DADGY, R-R4XDT, R-H5QV0, R-V1F7P, R-4S0RT, R-RS4TZ, R-M56KF, R-8E43S, R-X43PM) and
  reconcile maintainer-confirmed decisions per R-4DGJ9.
- PR 01, PR 07, PR 09, PR 13: apply the 12 non-maintainer spec fixes in Shard 1 (R-VN3V4, R-GWV9V, R-KKKEH, R-FZTH7,
  R-ZAP99, R-JC44E, R-DG7E9, R-0VR9F, R-MT5QX, R-N51DP, and meaning-preserving detail alignments on R-NZY6Z and
  R-FE9CH).
- Apply all 30 Shard 2 module-spec rule edits/additions across PRs 03, 04, 07, 08, 09, 11, and 12 (R-X0ZC7, R-AVBFC,
  R-K4WGF, R-A9FF3, R-HGZ4T, R-CMP9H, R-FMHBT, R-SSCZG, R-T7MEZ, R-QGEBR, R-3CPK9, R-F8MHP, R-JT6BN, R-0FP2B, R-NCAFY,
  R-JNRMR, R-1P2ZG, R-6EKEX, R-5TQY9, R-E9Y4G, R-7D4YH, R-SQ5AE, R-DT3KE, R-M3TA9, R-B2T5W, R-E956A, R-3CZP5, R-A6JEC,
  plus the two new rules in crates/farhelm-helm/src/store/INTERNALS.md and releasing/CONTRACT.md).
- Apply the 3 meaning-preserving product-part summary/detail/metadata fixes in Shard 2: R-EFH4B (PR 03, stale
  enforced_by test citation), R-W0T59 (PR 07 #10, align summary to its own detail and R-RXSFZ), and R-0H21T (PR 07 #20,
  align detail to its own summary and R-74JV4).
- In PR 07 (#9), record `retired: R-QQQV3` (and `retired: R-CVE73` if retired) in spec-lore/HISTORY.md when removing
  those rules from CONTRACT/durability-and-upgrades.md.
- In PR 04 (R-7NVTN), PR 05 (R-RCF9H), and PR 07 (R-QQNRA, R-75ND8), add dated reconciliation entries in
  spec-lore/HISTORY.md (R-4DGJ9) once the maintainer approves the exact wording.
- In PR 09 (#1), coordinate the R-7D4YH edit in crates/farhelm-helm/src/store/CONTRACT.md with unlanded
  plans/queue/host-credentials-and-cleanup.md PR 07; keep PR 12 leaving R-HQJ57 to plans/queue/agent-run-cleanup.md
  PR 02.
- Run `python3 -B scripts/spec-for check` on every spec-editing PR and keep additions to summary-capped files concise so
  summary allowances remain satisfied.
- PR 02: add R-AZYTS (crates/farhelm/src/agent/CONTRACT.md) to the planned spec edits and update its summary so the
  retired --mode refusal says Restart has a single mode and to drop the flag (matching refuse_restart_mode's rewording).
- PR 07 (or PR 10): add R-VYHXV (crates/gui/farhelm-gui/src/templates/INTERNALS.md) and qualify its summary with the
  moved-on exception (R-8E0C9) already in its detail, matching R-ESBSE.
- PR 10: if retiring R-BH250 (crates/gui/farhelm-gui/src/templates/INTERNALS.md) and/or R-AH1B8
  (crates/gui/farhelm-gui/src/templates/CONTRACT.md), add retired: R-BH250 and/or retired: R-AH1B8 entries in
  spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md.
- PR 10: verify scripts/check-gui-lints.py passes after updating the timer-ban comment/reason in
  crates/gui/clippy.toml:94,98 for R-S3PJN.
- PR 11: add the missing rule in crates/farhelm/CONTRACT.md documenting farhelm internal build-info's exact two-line
  stdout contract, enforced by test:crates/farhelm/src/main.rs::build_info_renders_a_marked_build_exactly.
- Carry the planned shard-3 summary alignments (R-EH4TX, R-ESBSE) and module-rule updates (R-K9R36, R-FTXSA, R-JF74J,
  R-VKBN0, R-12H9H, R-S3PJN, R-9KBGZ, R-GV0F6, R-RY5HT, R-BH250, R-AH1B8) as explicit plan steps.
- In PR 11 (releasing/CONTRACT.md), add "crates/farhelm" to `depends` alongside the new pre-signing validation rule
  covering `farhelm internal build-info`, so future changes to `farhelm internal build-info` route
  releasing/CONTRACT.md.
- Add the four edited paths omitted from the draft's routing command list to the plan's file list and routing commands:
  `INTERNALS.md` (PR 04), `crates/farhelm-helm/src/manager/CONTRACT.md` (PR 09 item 5 `[[owns]]` reason edit),
  `crates/gui/farhelm-gui/src/host_text.rs` (PR 10 item 4), and `crates/gui/farhelm-gui/src/operations.rs` (PR 10 item
  6).
- Include explicit `spec-lore/` retirement and decision entries in the plan steps: `retired: R-QQQV3` in
  `spec-lore/HISTORY.md` (PR 07 item 9), `retired:` entries in
  `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md` if PR 10 items 7–8 retire `R-BH250` or `R-AH1B8`, and
  dated decision entries in `spec-lore/HISTORY.md` for `R-7NVTN` (PR 04) and `R-RCF9H` (PR 05).
- In PR 04 (`INTERNALS.md` `R-7NVTN`), keep the 2026-10-20 adoption date in `spec-lore/HISTORY.md` rather than in
  `R-7NVTN`'s live rule body so `spec-for check` does not emit a history-words warning.
- In PR 02 (`crates/farhelm/src/main.rs`), check whether `AgentCommand::Restart`'s clap `--help` line (`main.rs:343`,
  "Restart an explicitly named session, resuming its own conversation.") should also be aligned with `R-K9R36` and
  `refuse_restart_mode`.
- Apply the 7 Shard 4 module-spec accuracy fixes (`R-GHG95`, `R-62WE3`, `R-PSX9S`, `R-MV2BV`, `R-GC02T`, `R-EC7RJ`,
  `R-77XBE`) as explicit steps in PR 06, PR 11, and PR 12 (all covered by triage outcomes).

### Concern checklist answers

- **R-3BX7G (supervisor wire):** No — no wire message, frame, hello, grid stream, direct-agent stream, or stored launch
  changes; PR 06, PR 11, PR 12, and PR 13 only align spec text with existing wire behavior (and PR 06 optionally adds a
  unit test).
- **R-6D400 (terminal and agent host wire):** No — no terminal-host, agent-host, adoption/replay, snapshot, or
  checkpoint format changes; PR 04, PR 08, and PR 12 only correct spec wording.
- **R-RDJKN (release site and web):** No — nothing fetched from get.farhelm.io or farhelm.io and nothing accepted by the
  feedback endpoint changes; PR 12 only updates one docs page (work-in-a-session.mdx).
- **R-ZM4W8 (persisted state):** No — no database schema, migration, file format, state-directory layout, or default
  changes; PR 08 and PR 09 only correct spec wording describing existing persisted state.
- **R-QMPWJ (running sessions):** No — no path moves or deletes, and no runtime parser rejects previously accepted
  inputs; PR 02 keeps refusing the retired --mode flag and only rewords its error text.
- **R-C5698 (installer and updater layout):** No — no installer, updater, uninstall, or release-artifact code changes;
  PR 11 only documents existing FARHELM_RELEASE_BUILD, farhelm internal build-info, and sign-sums.yml release
  validation.
- **Path-independent 1: wire message, protocol version, persisted row/file format, field meaning/default, snapshot
  fixtures:** No — spec-text accuracy fixes only; no wire format, protocol version, persisted schema/default, or
  snapshot fixture changes.
- **Path-independent 2: restart durability or running-session update needs:** No — no helm, supervisor, or desktop-app
  restart durability or running-session update behavior changes.
- **Path-independent 3: installer/updater layout, Mac bundle, or release site:** No — PR 11 only documents existing
  release-build validation without changing any installer/updater layout, Mac bundle, or release-site asset.
- **Path-independent 4: CLI surface agents are taught or what an agent sees in its terminal:** Yes (narrow,
  non-behavioral error-string rewording only) — PR 02 rewords the refusal string for the already-retired
  `farhelm agent restart --mode` flag in `crates/farhelm/src/main.rs::refuse_restart_mode` (and hidden-arg docstring;
  consider also aligning `AgentCommand::Restart` help line 343) alongside `R-K9R36`. No commands, flags, or agent-parsed
  outputs change. Caught by path routing.
- **Path-independent 5: outbound connection, credential flow, trust decision, or destructive action:** No — no runtime
  outbound connection, credential flow, trust decision, or destructive action changes; PR 05 only clarifies R-RCF9H's
  boundary for user-supplied base images and user-pasted endpoint tokens.
- **Path-independent 6: per-harness or per-provider branch outside AGENTS.md Code rules:** No — no per-harness or
  per-provider runtime branches are added or modified anywhere in the plan.

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

No release note needed.

## Decisions

### 2026-12-13: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-13 (claim 4099dd).
>
> ### R-7NVTN: the wording you approved puts three mechanisms on the wrong side of its date. Keep it, or reword?
>
> Everything else in this plan is built, reviewed and pushed (14 draft PRs, #5368 to #5385). This one question about one
> rule holds up delivery.
>
> #### Background
>
> R-7NVTN is the root rule that says the product gets no new start-up sweep for crash leftovers and no new cross-process
> locking without your approval for the specific case. Its detail lists the mechanisms that are allowed anyway. A review
> finding said that list was incomplete. At planning you chose to scope it: mechanisms that existed before the policy
> are named as "pre-existing", and only additions since the policy are listed as approved. You then approved this
> wording word for word, and PR 04 (#5372) carries it unchanged. The summary line ends "(pre-existing mechanisms and
> post-policy approvals in detail)", and the detail says:
>
>> Pre-existing start-up cleanups and inter-process locks already specified by module contracts before this policy was
>> adopted (2026-10-20) — attachment reconciliation, repository-cache sweeps and flocks, spare-claim and leftover
>> build-artifact cleanup, archived-checkout trash startup recovery, vanished-session launch-spec cleanup, and the
>> supervisor state-directory and installation locks — remain in place and are not violations (see also R-CH45P).
>> Approved since the policy, as start-up sweeps: the terminal-host startup reclaim (R-AVBFC), [...] the installer's
>> clearing of a killed run's staging and trash folders at its next run (R-1172X), [...]
>
> #### What execution found
>
> The rule has one date, 2026-10-20, and three mechanisms sit on the wrong side of it:
>
> - The installer's cleanup of a killed run's staging and trash folders (R-1172X) is listed as approved since the
>   policy. You approved it on 2026-10-11, nine days before.
> - Spare-claim and leftover build-artifact cleanup landed on 2026-10-21, and archived-checkout trash startup recovery
>   on 2026-11-07. Both came after the policy, with no case approval recorded, but the rule calls them pre-existing.
>
> The "pre-existing" list is also not complete. Reviews found older module-owned start-up cleanups and locks it does not
> name, among them the helm's state-directory lock (R-KRH2Q, R-FXRS8), the snapshots-folder cleanup (R-151MA), the
> ending of the old tmux server (R-ABT0Q), another start-up cleanup (R-VCHS6) and the Claude trust lock (R-EW2HJ).
> Nothing contradicts them, but a reader takes the list as complete.
>
> PR 04 noted the date problem in the spec history entry it adds, but kept your approved text, because changing the
> wording of an approval-gated root rule is your call. The final spec review says the rule should not ship knowingly
> wrong without your decision. None of the options below changes which existing mechanisms are allowed.
>
> #### Options
>
> - **A. Keep the approved wording.** The rule ships as approved and the history entry records that the split is
>   inexact. A reader who trusts the rule over the history puts those three mechanisms on the wrong side of the policy
>   date, and the spec tool keeps flagging "(2026-10-20)" as a history word in a live rule.
> - **B. Reword without dates, keeping the limit.** In the detail, replace "Pre-existing start-up cleanups and
>   inter-process locks already specified by module contracts before this policy was adopted (2026-10-20) — [list] —
>   remain in place and are not violations (see also R-CH45P)." with "Start-up cleanups and inter-process locks that
>   module contracts already specify — such as [the same list] — remain in place and are not violations (see also
>   R-CH45P); adding a new one, or widening one, still needs approval for that case.", and replace "Approved since the
>   policy, as start-up sweeps:" with "Approved case by case, as start-up sweeps:". In the summary, replace
>   "(pre-existing mechanisms and post-policy approvals in detail)" with "(existing module-owned mechanisms and
>   case-by-case approvals in detail)". The approved list stays exactly as it is, and the history entry keeps the real
>   dates and the 2026-10-20 policy date. The cost: "already specify" no longer says when, so whether a mechanism was
>   there before the policy lives only in the history, and the two cleanups that came after the policy without a case
>   approval are covered by the module-owned list rather than called out.
> - **C. Move the three mechanisms across the date.** That is two moves: the installer's cleanup (R-1172X) into the
>   pre-existing list, and spare-claim, build-artifact and trash recovery into the approved list. The dates would then
>   be right, but choosing C means giving those case approvals now, after the fact.
>
> #### Recommendation
>
> B. It makes the rule true without changing what it allows, keeps new mechanisms behind your approval, makes the first
> list examples so the unnamed older ones are not read as violations, follows the planning review's suggestion to keep
> the policy date in the history rather than the rule, and clears the warning. Answer with A, B (or B in your own
> words), or something else.

The maintainer's answer:

The landing monitor answered this block on your behalf, under `plans/.agents/landing.md`, "Answering blocks". A later
change of mind is a follow-up, not a reason to stop the plan.

Decision: **A. Keep the approved wording.** Ship R-7NVTN in PR 04 exactly as the maintainer approved it at planning,
with the history entry PR 04 already adds recording that the date split is inexact (the installer's cleanup, R-1172X,
was approved nine days before the policy date; spare-claim and build-artifact cleanup and archived-checkout trash
recovery came after it). Do not reword the rule in this plan, and finish and deliver the stack.

Why A rather than the recommended B: R-7NVTN is a root rule that makes the maintainer's approval a condition for
specific cases, so changing its wording needs the maintainer's own explicit decision, which the monitor cannot give on
their behalf. A is the text the maintainer already approved word for word, so it needs no new approval. None of the
options changes which mechanisms are allowed, so shipping A changes no product behavior; it only leaves a known
inaccuracy in which side of the policy date three mechanisms sit on, which the history entry spells out. Options B and C
are recorded as a decision for the maintainer to revisit, in TODO.md's "Plan decisions to revisit".

For the report: say that R-7NVTN shipped with the approved wording at the landing monitor's direction, name the three
mechanisms on the wrong side of the date and the incomplete "pre-existing" list, and point to the revisit entry. The
spec tool's history-word warning about "(2026-10-20)" in the live rule is expected and is not a reason to block again.
