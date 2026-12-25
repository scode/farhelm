# Removed credentials stay removed

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/removed-credentials-stay-removed` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/removed-credentials-stay-removed/` pull requests. If it does not
exist, this is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-removed-credentials-stay-removed-watchdog.json` in the parent directory of the executing
  checkout (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

When you remove a GitHub token, or stop using an API endpoint token, on a host, it should be gone from that host. Today
it can stay behind in rare cases: a step after the delivery failed, the reply got lost, the write was cut off halfway,
or Farhelm restarted right after a take-over. New sessions there can then still get a credential you removed, or a copy
of it sits in Farhelm's folder on the host. This plan closes those gaps, and after the update Farhelm checks each
sandbox and container once and removes what was already left behind.

Findings, by their `TRIAGE_OUTCOMES.md` headings: `retried-credential-removal-skips-directory-sync.md`,
`withdrawn-github-token-stays-after-failed-gh-setup.md`, `lost-delivery-reply-keeps-withdrawn-credential.md`,
`interrupted-delivery-leaves-token-copy.md` and `take-over-credential-cleanup-lost-on-restart.md`.

## Acceptance criteria

- On a sandbox or container: choose a GitHub token, let the token file arrive but the `gh` setup after it fail, then
  choose None. The next delivery removes the file. (`withdrawn-github-token-stays-after-failed-gh-setup`)
- On a sandbox or container: a delivery writes either credential file and its reply never reaches Farhelm. Going back to
  the earlier choice, None included, sends that choice again instead of treating it as already delivered.
  (`lost-delivery-reply-keeps-withdrawn-credential`)
- Removing a credential file also removes Farhelm's own temporary copies of that file, on sandboxes, containers and
  ordinary SSH hosts. If the copies cannot be removed, the removal counts as failed: the host warns and the next
  connection tries again. (`interrupted-delivery-leaves-token-copy`)
- After the update, the first ordinary connection to each sandbox or container writes or removes both credential files
  to match the current choices, once, and cleans up leftover copies of them. A file that cannot be written or removed
  then is tried again at a later connection. A leftover copy beside a file that was written is cleaned up as well as
  possible; a failure there is only logged. A suspended sandbox is not resumed for it. (addition adopted on the planning
  page)
- Quitting or crashing at any point after you confirm a take-over does not lose the cleanup. A host with credential
  settings gets both files rewritten or removed at its next connection. On this machine's own host both files are
  removed at its next connection, and tried again at each later one until both removals are confirmed.
  (`take-over-credential-cleanup-lost-on-restart`)
- On an ordinary SSH host, a removal that finds the file already gone still makes the removal durable before it reports
  success. (`retried-credential-removal-skips-directory-sync`)
- A credential that should be there stays there: a host whose token did not change keeps it. `~/.claude` and `~/.codex`,
  and `~/.gitconfig` on ordinary SSH hosts, are treated as before. On a sandbox or container with a chosen GitHub token,
  `gh`'s Git setup can run once more whenever Farhelm no longer knows that it completed, such as at the one-time check
  and after an interrupted delivery.

## Settled decisions

### Decided by the maintainer

- 2026-12-24, on the question "Should Farhelm close the rare gaps that leave a secret or permission in place, or destroy
  files and work?": "Close them all". The option said: "Each gets its smallest fix. Two credential gaps share one
  change, and so do the two checkout folder ones."
- The ledger's outcomes:
  - `withdrawn-github-token-stays-after-failed-gh-setup` (fix spec+code, R-GEKT5 and R-0FYHC): "Mark the token's state
    unknown before every send".
  - `lost-delivery-reply-keeps-withdrawn-credential` (fix spec+code, R-0FYHC): "The same change."
  - `interrupted-delivery-leaves-token-copy` (fix code): "Clean up copies on removal", after the change above.
  - `take-over-credential-cleanup-lost-on-restart` (fix spec+code, R-VFXDK and R-QXX9C): "Record that cleanup is due
    before taking over".
  - `retried-credential-removal-skips-directory-sync` (fix code, settled by R-4FXJF): "Removing a credential file syncs
    the directory also when the file is already absent, with a test. Size gate: over about 100 lines of diff, block and
    bring the item back."
- 2026-12-24, on the planning page, beyond the ledger: "Check once for leftover credentials. After the update, Farhelm
  checks each sandbox and container once and removes credentials that were already left behind. Without this, the fix
  only helps from then on." PR 4 carries it.

### Repository constraints

- One PR per outcome, `fix spec+code` never split (`review_feedback_queue/.agents/execute-outcomes.md`). So the two
  findings with "the same change" are two PRs: the GitHub slot first, then the launch-credentials slot.
- No new start-up sweep without approval for the case (R-7NVTN). The one-time check is not one: nothing scans at
  start-up. A schema upgrade forgets what was delivered, as schema 109 did for the launch file, and each host's ordinary
  connection does the work. The maintainer's adopted words approve this check in any case.
- Schema steps depend on the delivery record's JSON field names, and a malformed record is left alone (R-FZTH7).
- Setup must not overwrite an installed launch file that holds a Codex entry, because it knows only Claude's (R-WPGZ2).
- Messages and logs never contain credential content (R-4Z3DG, R-BN9KY).

### Planner's choices

- **Forgetting the launch slot clears only `claude_environment`, on both transports.** One unknown stamp already makes
  the shared file count as unknown. Keeping the Codex stamp keeps Setup's early return working, the same trick schema
  109 uses. This avoids a new durable marker. Fallback: if something turns out to read the Codex stamp alone as proof of
  delivery, keep clearing both over the supervisor connection and only Claude's over provisioning.
- **The `gh` step looks at the stamp from before the send.** It runs when that stamp was not a token. An interrupted
  delivery leaves that stamp unknown and the one-time check clears it, so `gh auth setup-git` can run once more where a
  token is chosen. It gets no token, but it replaces a github.com helper the user set in that `~/.gitconfig` since.
  Preventing the rerun would need a new marker, which is not worth it.
- **The one-time check is a schema step.** It needs no new state, runs once by construction, and retries through the
  ordinary unknown-stamp path.
- **Before a take-over, a managed host's stamps are forgotten durably.** Unknown stamps are the record that cleanup is
  due, so no new field is needed. If the take-over then does not happen, the cost is one repeated delivery.
- **This machine's own host gets a "cleanup due" mark.** It has no stamps, so the same step commits a mark in the local
  row's delivery record, which has no other use there. While it is set, each connection sends both removals. It is
  cleared when both are confirmed. No schema step is needed.
- **A failed write of that record stops the take-over attempt.** The approval stays and the next attempt uses it. Going
  on would bring the gap back.
- **PR order.** The directory sync comes first because it is independent and gated on size, then the ledger's order.

## Implementation outline

Everything extends the existing delivery path in `crates/farhelm-helm/src/provisioning/credential_delivery.rs` and the
supervisor's handler in `crates/farhelm-supervisor/src/service/credential_files.rs`. The only persistent changes are one
schema step and one optional field in the delivery record.

**Directory sync (PR 1).** In `credential_files.rs::apply`, the `NotFound` arm of the removal returns success without
syncing. Move the removal into a small function that takes `&dyn FaultSeam` (`crates/farhelm-common/src/files.rs`) and
calls its `fsync_dir` in both arms. The worker passes `RealFs`; the test needs the seam because a missing file looks the
same with or without the sync.

**Unknown before every send (PRs 2 and 3).** `forget_before_send` already commits "unknown" before a request, but
`DeliveryTransport::forgets_before_send` turns it off for provisioning transports (sandboxes and containers).

- PR 2 makes the GitHub slot forget on every transport. In `apply_github_token`, read whether the recorded stamp was
  `GithubStamp::Token` before the forget, and use that for the `setup_github_git` condition.
- PR 3 does the same for the launch slot, changes `Record::forget_slot` as chosen above, and deletes
  `forgets_before_send`, which then has no false case. Check that `apply_agent_environment` still returns early in Setup
  when only the Codex stamp is known, and that its `unknown` test covers a record with Claude's stamp cleared.

**Temporary copies and the one-time check (PR 4).**

- Sandboxes and containers: installs stage at `.github-token.farhelm-tmp-<uuid>` and
  `.agent-credentials.farhelm-tmp-<uuid>`. Installs already sweep exactly these names, in `install_source`; leave that
  alone. For removals, add one backend method that runs `orphan_cleanup_script` for the slot's prefix through
  `require_shell` and returns the failure. `sync_file` calls it in its removal arm before `remove_owned_file`.
  `cleanup_orphaned_temporaries` does not change.
- Ordinary SSH hosts: `write_durable_sync` stages at `.<name>.tmp-<uuid>`. Once a request passes the fence and the order
  check, `apply` starts its file operation, a write or a removal, by removing such files for its slot. `files.rs` has
  `is_staged_temp_name`; the module's tests have `staged_leftovers`. The directory sync at the end covers these removals
  too. A failed sweep fails the request, whose order counts as tried. A request answered Replaced or Behind removes
  nothing.
- One-time check: add the next schema version in `crates/farhelm-helm/src/store.rs`. For rows with
  `tensorlake_sandbox IS NOT NULL` (containers included) whose record is valid JSON, set `$.claude_environment` and
  `$.github` to unknown. Leave `$.codex_environment` alone, as schema 109 does, and say why in the comment. The version
  is 115 on the main this was planned on; take the next free one.
- NOTE: the check reaches a host at its next ordinary connection. It never wakes or starts one.

**Take over (PR 5).** The approval lives in memory in `manager.rs` (`ActorStatus.takeover`) and is spent by the hello.
Cleanup is remembered only in memory too (`Live.take_over_pending`).

- In `dial`, once an approval applies to this attempt and before the hello is sent, call the delivery service to record
  that cleanup is due. For a host with managed credentials that is `forget_delivered_files`, under the delivery lock.
  For the local host it is its own small write of the mark, since `forget_delivered_files` and `write_record` refuse the
  local row (`CredentialSource::of`). Both run inside the connection attempt's own 20-second budget (R-D77PC). On
  failure return `failure(row, error)` without consuming the approval, as the identity-claimant check just above does;
  if the budget ends first, the approval stays too. Check that no pass from an earlier connection can write its stamps
  back after this; the delivery lock is meant to ensure it.
- In `connected_resources`, replace `settle_take_over`: when the local host's mark is set, send the two removals as
  today (side by side, one shared deadline of one command timeout, failures only logged) and clear the mark once both
  are confirmed. Without a mark nothing is sent. Keep the exhaustive match on `credential_source`.
- The mark is read and cleared under the row's `entry_uuid`. `FORGET_STATE_FILE_STAMPS_SQL` keeps it, so an identity
  adoption does not lose it. A malformed record on the local row is replaced, never an error that blocks take-overs.
- Delete what this makes redundant: `took_over`, `take_over_pending`, `TAKE_OVER_PENDING` and the retry in the push
  path. This also covers a hello whose reply was lost and an approval that an edit cleared.

Out of scope: copies left earlier on ordinary SSH hosts (the adopted check names sandboxes and containers; the next
delivery or removal there clears them); hosts Farhelm no longer reaches (R-S8F1D); files on this machine's own host when
nobody took it over; a remote command that was already running when Farhelm gave up on it and finishes later;
environments of running processes; any protocol change.

## Pull requests

1. **`plan/removed-credentials-stay-removed/01-sync-retried-removal`** —
   `fix: make a retried credential removal survive a crash`. Finding:
   `retried-credential-removal-skips-directory-sync.md`. Syncs the directory when the file is already absent. Rules:
   none; R-4FXJF already promises it, so add the new test to its `enforced_by`. Test: a removal of an absent file runs
   the directory sync, and a failing sync fails the request. The size gate is on this PR's diff: over about 100 lines,
   block and bring the item back.
2. **`plan/removed-credentials-stay-removed/02-github-token-unknown-before-send`** —
   `fix: remove a GitHub token even after its setup failed`. Finding:
   `withdrawn-github-token-stays-after-failed-gh-setup.md`. The GitHub slot is unknown before every send, on every
   transport. Rules: R-GEKT5, R-2DMB9; the GitHub half of R-0FYHC's environment-host paragraph. Tests in
   `credential_delivery_tests.rs`: None, then a token whose `gh` setup fails, then None removes the file; replacing one
   token with another does not run the `gh` setup; update
   `a_failed_gh_setup_keeps_the_file_and_retries_only_the_unfinished_slot`.
3. **`plan/removed-credentials-stay-removed/03-launch-credentials-unknown-before-send`** —
   `fix: resend credentials when a delivery's reply was lost`. Finding:
   `lost-delivery-reply-keeps-withdrawn-credential.md`. The same for the launch credentials file, and
   `forgets_before_send` goes. Rules: the rest of R-0FYHC. Tests: a backend that writes the file and then loses the
   reply, for both slots, followed by the earlier choice (None, and a value A after A to B); Setup still leaves an
   installed launch file with a known Codex stamp alone.
4. **`plan/removed-credentials-stay-removed/04-remove-leftover-copies`** —
   `fix: remove leftover copies of credentials from hosts`. Finding: `interrupted-delivery-leaves-token-copy.md`, plus
   the one-time check. Rules: R-FZTH7, R-D550Q, R-42X20, R-GNY02, R-EAJ19, R-5XH5Y, R-4FXJF, and the one-time check in
   R-GEKT5 and R-2DMB9. Add `crates/farhelm-helm/src/provisioning` to the participants of
   `crates/SHARED/agent-credentials.md`, since `backend.rs` installs and removes these files on sandboxes and
   containers. Tests: a leftover copy is removed on removal, on both transports, and unrelated dotfiles and the other
   slot's copies stay; a failed sweep on a removal warns and retries; a request answered Replaced or Behind leaves a
   staged copy in place; the schema step refreshes a sandbox and a container once and leaves SSH rows and malformed
   records alone (model: `schema_109_refreshes_a_container_once_and_leaves_its_ssh_place_alone`); after the upgrade, a
   connection removes a stale token file whose old stamp said None. The changelog fragment says that the check happens
   at each sandbox's or container's next connection, and that `gh`'s Git setup runs once more where a GitHub token is
   chosen.
5. **`plan/removed-credentials-stay-removed/05-take-over-cleanup-survives-restart`** —
   `fix: finish credential cleanup after a take-over even if Farhelm restarts`. Finding:
   `take-over-credential-cleanup-lost-on-restart.md`. Rules: R-VFXDK, R-QXX9C, R-FZTH7, R-HR7TV, R-Q6YPE, R-XVWGW,
   R-D77PC, and the sentences in R-4FXJF that describe the old step. Update the comment on `CredentialFileWrites` in
   `credential_files.rs` to match. Tests: a take-over whose helm stops right after the hello is settled by a new
   `CredentialDelivery` on the same store, for a managed host and for the local host; no hello with a take-over is sent
   while the record cannot be written, and the approval remains; a local connection with no cleanup due sends nothing;
   the mark stays until both removals are confirmed; one failed removal does not stop the other or the connection.
   Rework or delete the tests of the removed in-memory step, and update the rules that name them.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-7NVTN (`INTERNALS.md`): no start-up sweep is added; the one-time check runs on ordinary connections.
- R-CH45P (`INTERNALS.md`): cited by R-7NVTN; cleanup stays with the operation that owns the leftover.
- R-KT45S (`INTERNALS.md`): one host's failure or answers affect only that host.
- R-64NN4 (`CONTRACT/environments-recipes.md`): successes are remembered per setting; deliveries are serialized.
- R-JGYNP (`CONTRACT/environments-credentials.md`): an unreadable selected credential keeps the last delivered launch
  file.
- R-JP9V3 (`CONTRACT/environments-recipes.md`): a failed delivery leaves the connection usable and is retried.
- R-3241S, R-865TB, R-CVCVV, R-GGTZ5, R-WTKZZ (`CONTRACT/environments-credentials.md`): missing `gh` is no warning; what
  the token file is for, when hosts get credentials, and that running processes keep theirs.
- R-VRQS8 (`CONTRACT/environments-credentials.md`): the earlier one-time refresh keeps working from every older schema.
- R-S8F1D (`crates/farhelm-helm/src/credentials/CONTRACT.md`): hosts no longer reached keep their files (accepted gap).
- R-HK5RP, R-6X9Q3, R-5QXB1 (`crates/farhelm-helm/src/credentials/CONTRACT.md`) and R-WPGZ2
  (`crates/SHARED/agent-credentials.md`): when delivery converges, warning order, what a withheld entry records, and
  what Setup may write.
- R-MPQRS (`crates/farhelm-helm/src/credentials/INTERNALS.md`): every stamp write holds the per-host delivery mutex.
- R-NKVFJ, R-CN0ND, R-AE7P0, R-210AQ (`crates/farhelm-helm/src/credentials/`): a failed lookup leaves file and stamps
  alone, None edits no Git configuration, and replacing one token with another does not rerun the `gh` setup.
- R-GNCXH, R-NQMYN, R-KYHFQ: removal and adoption forget delivery state as now.
- R-T95MM, R-Y54PP: Take over's own text and what an ownership refusal waits for do not change.
- R-QCJBG, R-231M2: the connected hook and the shared constructor of remote commands.
- R-R87KW, R-7J8AC: the schema step touches only the database and loses no user data.
- R-SJNQK, R-Q5FB2, R-A9FF3: who may send these requests, and which files exist.
- R-YRX91, R-26B5T, R-S6GA7: no message changes; only `Synced` confirms; file work stays off the reader.
- R-BN9KY, R-4Z3DG: host errors are bounded and escaped, and nothing logs credential content.
- R-ZVRRD (`crates/farhelm-helm/src/store/CONTRACT.md`): stamp writes stay at the ordinary sync level, so a power loss
  can still lose the last one.

### Must change

**R-GEKT5**, `crates/farhelm-helm/src/credentials/CONTRACT.md`, PR 2. Confirmed by the maintainer: ledger entry
`withdrawn-github-token-stays-after-failed-gh-setup.md`.

- Current summary: "On an environment host without a previous successful GitHub token stamp, delivery runs
  `gh auth setup-git --force --hostname github.com`; a missing gh skips it and completes the slot, and a failure leaves
  the slot unknown or at its previous stamp. Ordinary SSH hosts never run it."
- New summary: "On an environment host whose GitHub stamp is not a known token stamp when a token is delivered, delivery
  runs `gh auth setup-git --force --hostname github.com`; a missing gh skips it and completes the slot, and a failure
  leaves the slot unknown, so the next delivery sends or removes the token file again. Ordinary SSH hosts never run it."
- Current detail: "A missing gh completes the slot without a warning (R-3241S), and failure leaves the slot unknown or
  at its previous successful stamp."
- New detail: "A missing gh completes the slot without a warning (R-3241S). The slot is unknown from before the token
  file is sent (R-0FYHC) until this step succeeds, so after a failure the next delivery sends the token file again, or
  removes it if no token is chosen by then. Whether the step runs is decided from the stamp as it was before the send,
  so it can run once more on a host that had completed it whenever that stamp was forgotten: after an interrupted
  delivery, a take-over, an adoption or a schema step (R-FZTH7)."
- PR 2 leaves out the schema step; PR 4 adds it.

**R-2DMB9**, `CONTRACT/environments-credentials.md`, PRs 2 and 4. Follows from the settled decisions.

- Current summary starts: "On an environment recipe host with gh installed, the first GitHub-token delivery also
  configures gh's global Git credential helper for github.com without passing the token to that command;"
- New summary starts: "On an environment recipe host with gh installed, a GitHub-token delivery also configures gh's
  global Git credential helper for github.com, unless Farhelm's record shows a token already delivered there, without
  passing the token to that command;" The rest stays.
- Current detail starts: "The first GitHub-token delivery to an environment recipe host that has gh configures".
- New detail starts: "A GitHub-token delivery to an environment recipe host that has gh, and where Farhelm has no record
  of a delivered token, configures".
- Added to the detail: "So it can run once more on such a host whenever Farhelm no longer knows that it completed, for
  example after an interrupted delivery or a take-over, and at the one-time check of R-42X20."
- PR 2 leaves out the one-time check; PR 4 adds it.

**R-0FYHC**, `crates/farhelm-helm/src/credentials/INTERNALS.md`, PRs 2 and 3. Confirmed by the maintainer: ledger
entries `withdrawn-github-token-stays-after-failed-gh-setup.md` and `lost-delivery-reply-keeps-withdrawn-credential.md`.

- Current summary: "Commit each slot's stamp before starting the next (unknown slots retry); over the supervisor
  connection, mark a changed slot unknown before sending with a strictly increasing in-memory order, retrying `Behind`
  once and stopping on `Replaced` unless a newer lease is live (environment-host gap in detail)."
- New summary: "Commit each slot's stamp before starting the next (unknown slots retry); mark a changed slot unknown
  before every send, on every transport; over the supervisor connection, send with a strictly increasing in-memory
  order, retrying `Behind` once and stopping on `Replaced` unless a newer lease is live."
- Current detail: "Over the supervisor connection (an ordinary SSH host), a slot whose stamp differs from what the pass
  will send has its stamp, both launch stamps for the launch credentials file, set unknown and committed before the
  request goes out; the new stamp is written only after the request is answered."
- New detail: "A slot whose stamp differs from what the pass will send is set unknown and committed before the send, on
  every transport; the new stamp is written only after the send is confirmed. For the launch credentials file only
  Claude's stamp is cleared: that alone makes the shared file unknown, and the Codex stamp stays because Setup reads it
  to leave an installed file alone (R-WPGZ2)."
- Current last paragraph: "Environment hosts keep their earlier stamp until success, because two provisioning steps read
  it after the send: a GitHub stamp that is not a token reruns gh's git helper setup (R-GEKT5), and setup skips the
  launch credentials step for a host whose Codex launch stamp is known. Whether an abandoned provisioning command can
  still complete on the host is not handled."
- New last paragraph: "Whether gh's git helper setup runs is decided from the GitHub stamp as it was before the send
  (R-GEKT5). An abandoned provisioning command that is still running can finish on the host after a newer delivery; that
  is not handled."
- PR 2 states this for the GitHub slot and keeps the environment-host sentence for the launch slot; PR 3 finishes it.

**R-FZTH7**, `crates/farhelm-helm/src/credentials/CONTRACT.md`, PRs 4 and 5. Follows from the settled decisions (PR 4:
the adopted one-time check).

- Current summary ends: "Schema 111 invalidates tokenless Claude launch stamps on recipe and ordinary SSH hosts."
- New summary adds: "Schema 115 invalidates every environment host's Claude launch and GitHub stamps once, so
  credentials left behind earlier are removed."
- New bullet in the detail: "Schema 115 sets every known `$.claude_environment` and `$.github` stamp on an environment
  host to null, so its next connection writes or removes both files and removes leftover copies. Earlier releases could
  record a stamp that did not match the host. `$.codex_environment` stays, since it still guards early setup. Ordinary
  SSH hosts are not touched. gh's Git helper setup therefore runs once more where a token is selected (R-GEKT5). The
  `json_valid` guard skips malformed records." Use the version PR 4 really takes, here and in R-D550Q.
- PR 5 adds to the detail: "The local host has no delivery, so its record holds only the mark that cleanup after a
  take-over is due (R-VFXDK)."

**R-D550Q**, `crates/farhelm-helm/src/store/INTERNALS.md`, PR 4. Follows from the adopted one-time check.

- Current summary: "Schemas 107, 109 and 111 rewrite stored JSON under `json_valid` guards." and three more sentences.
- New summary: "Schemas 107, 109, 111 and 115 rewrite stored JSON under `json_valid` guards." The other sentences stay,
  and it ends: "Schema 115 invalidates every environment host's Claude launch and GitHub stamps."
- Added to the detail: "Schema 115 sets `$.claude_environment` and `$.github` to null in every valid delivery record of
  an environment host (R-FZTH7). Its paths name the schema-114 keys and current decoding must accept the nulls.
  Replaying it would clear stamps that current delivery wrote."
- `enforced_by` gains the new schema test.

**R-42X20**, `CONTRACT/environments-credentials.md`, PR 4. Follows from the settled decision.

- Current summary: "Removing a credential from Farhelm is best effort: clearing it in a connected ordinary SSH host's
  settings pushes the removal within 20 s, while recipe edits and disconnected hosts reconcile Farhelm-managed
  credential files at their next connection."
- New summary: the same, plus "Removal includes copies an interrupted delivery left; after the update that added this,
  each sandbox and container is checked once."
- Added to the detail: "Removing a credential file also removes Farhelm's own temporary copies of that file, and a
  removal that cannot do so has failed. After the update that added this, each sandbox and container is checked once, at
  its next connection: both files are written or removed to match the current choices, and leftover copies of them are
  cleaned up. A file that cannot be written or removed then is tried again at a later connection (R-JP9V3, R-JGYNP).
  Where a file is written rather than removed on a sandbox or container, cleaning up its leftover copies is best effort:
  a failure is only logged, and the next write or removal of that file tries again. The check does not resume or start
  anything."

**R-GNY02**, `CONTRACT/environments-credentials.md`, PR 4. Follows from the settled decision.

- Current summary: "GitHub None removes only Farhelm's own token file; host environment and manually configured Git
  authentication stay untouched."
- New summary: "GitHub None removes only Farhelm's own token file and Farhelm's temporary copies of it; host environment
  and manually configured Git authentication stay untouched."

**R-EAJ19**, `crates/SHARED/agent-credentials.md`, PR 4. Follows from the settled decision.

- Current summary ends "or unlinks only that file for None", and the detail says "or unlinks only that file for None:".
- New text in both places: "or, for None, unlinks only that file and Farhelm's staged copies of it".

**R-5XH5Y**, `crates/SHARED/agent-credentials.md`, PR 4. Follows from the settled decision.

- Current summary: "An empty credential snapshot unlinks the owned agent-credentials file."
- New summary: "An empty credential snapshot unlinks the owned agent-credentials file and Farhelm's staged copies of
  it."

**R-4FXJF**, `crates/farhelm-supervisor/src/service/CONTRACT.md`, PRs 1, 4 and 5. Follows from the settled decision.

- Current detail: "A removal fsyncs the directory, so a crash cannot bring back a credential the helm has recorded as
  withdrawn." This stays. PR 1 only adds its test.
- PR 4 adds: "Once a request passes the fence and the order check, its file operation starts by removing the slot's own
  staged copies (`.<name>.tmp-<uuid>`) that an interrupted write left. The directory fsync covers them. A copy that
  cannot be removed fails the request, whose order counts as tried. A request answered Replaced or Behind removes
  nothing."
- Current, about take-overs: "on taking over a new owner drops the slots' state-file stamps" and "On the local host,
  which gets no delivery pass, the take-over sends removals of both files instead (R-QXX9C). Either take-over step is
  best effort (R-VFXDK)."
- PR 5: "before taking over, a new owner drops the slots' state-file stamps, and sends no take-over if that fails" and
  "On the local host, which gets no delivery pass, the helm instead records before the take-over that cleanup is due,
  and sends removals of both files at each connection until both are confirmed (R-QXX9C, R-VFXDK). The removals are best
  effort."

**R-VFXDK**, `crates/farhelm-helm/src/credentials/CONTRACT.md`, PR 5. Confirmed by the maintainer: ledger entry
`take-over-credential-cleanup-lost-on-restart.md`.

- Current summary: "After Take over, clear state-file stamps before delivery (sending both removals on the local host),
  bounded by one command timeout; failures keep the connection usable, stay pending for the next connection, and warn on
  managed hosts (retries and worker replacement in detail)."
- New summary: "Before a hello that carries a take-over, durably record that cleanup is due: clear a managed host's
  state-file stamps, or mark the local host. Without that no take-over is sent. The local host gets both removals at
  each connection until both are confirmed, best effort and logged only. A restart cannot lose the cleanup."
- Current detail to replace: from "When a connection's hello carried a take-over and succeeded" through "Neither a
  skipped pass nor a match against the old stamps clears the warning."
- New detail: "Before a connection sends a hello that carries a take-over, the helm drops the state-file stamps
  (`claude_environment`, `codex_environment` and `github`, the ones identity adoption also removes, R-KYHFQ) from the
  host's delivery record and commits that, under the host's delivery lock and within the connection attempt's budget
  (R-D77PC). Unknown stamps are the record that cleanup is due, so it survives a lost reply, an edit or a restart, and
  the next connection's pass writes or removes both files. If the write fails, the attempt fails, no take-over is sent
  and the approval stays for the next attempt. If the take-over does not go through, the cost is one repeated delivery,
  or one needless removal on the local host. After a power loss the write can be lost like any other recent one
  (R-ZVRRD).

  The local host has no managed credentials and no stamps. The same step commits a "cleanup due" mark in its row
  instead. While the mark is set, each connection sends removals of both files (R-QXX9C) before the host is shown
  connected, side by side and bounded together by one command timeout. The mark is cleared when both are confirmed
  (R-YRX91). Failures are logged with fixed text and leave the connection usable."
- The "Why" paragraph stays. `enforced_by` names the reworked tests.

**R-QXX9C**, `CONTRACT/environments-credentials.md`, PR 5. Confirmed by the maintainer: the same ledger entry.

- Current summary: "Taking over this machine's local host, where Farhelm delivers no credentials, removes the GitHub
  token and API endpoint files another Farhelm delivered there, so sessions started there afterwards no longer get them.
  Cleanup remains best effort on each connection. While this helm keeps running, it retries unfinished cleanup on
  subsequent connections. Local failures are logged only."
- New summary: "Taking over this machine's local host, where Farhelm delivers no credentials, removes the GitHub token
  and API endpoint files another Farhelm delivered there, so sessions started there afterwards no longer get them. It is
  best effort and tried again at each connection until both removals are confirmed, also after Farhelm restarts. Local
  failures are logged only."
- The detail stays.

**R-HR7TV**, `crates/farhelm-helm/src/credentials/INTERNALS.md`, PR 5. Follows from the settled decision.

- Current summary ends: "an environment host's environment binding, or a row that is still an ordinary SSH host."
- New summary ends: "an environment host's environment binding, a row that is still an ordinary SSH host, or, for the
  take-over cleanup mark alone (R-VFXDK), the local row."
- The detail stays.

**R-Q6YPE**, `crates/farhelm-helm/src/credentials/INTERNALS.md`, PR 5. Follows from the settled decision.

- Current summary ends: "identifying name, revision and creation UUID (list in detail)."
- New summary ends: "identifying name, revision and creation UUID (list in detail); the local host's holds only the
  take-over cleanup mark."
- Added to the detail: "The local host gets no delivery, so its record holds no home and no stamps, only the mark that
  cleanup after a take-over is due (R-VFXDK). Identity adoption keeps that mark."

**R-XVWGW**, `crates/farhelm-helm/src/credentials/CONTRACT.md`, PR 5. Follows from the settled decision; wording only.

- Current detail: "Steps the connection takes before calling the hook, such as a take-over's settlement (R-VFXDK), may
  await first."
- New detail: "Steps the connection takes before calling the hook, such as the local host's removals (R-VFXDK), may
  await first."

**R-D77PC**, `crates/farhelm-helm/src/manager/INTERNALS.md`, PR 5. Follows from the settled decision.

- Current summary: "One connection attempt has a 20-second budget covering the transport, hellos, identity recording and
  the browser-link setting."
- New summary: "One connection attempt has a 20-second budget covering the transport, recording that credential cleanup
  is due before a take-over (R-VFXDK), hellos, identity recording and the browser-link setting."

### Concern answers

- R-3BX7G (supervisor wire): no. Same messages.
- R-6D400 (terminal and agent host wire): no. Nothing there changes.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): yes. One helm schema step, stamps become unknown earlier, and the local row's delivery
  record can hold the cleanup mark, an optional field that needs no schema step. Contracts:
  `crates/farhelm-helm/src/store/CONTRACT.md` and R-FZTH7.
- R-QMPWJ (running sessions): no. Running processes keep their environment, and no launch data changes.
- R-C5698 (installer and updater layout): no.
- What another component or version sees: yes, the helm database (as above). An older helm refuses a newer schema as
  usual. No snapshot fixture pins the record.
- What survives a restart: yes, and that is the point: take-over cleanup now does. Contract: R-VFXDK.
- Installer, updater, Mac bundle or release site: no.
- CLI surface or what an agent sees: no.
- Outbound connection, credential flow, trust decision or destructive action: yes. Credential files are removed in more
  cases. Contracts: `CONTRACT/environments-credentials.md`, `crates/SHARED/agent-credentials.md`. Only Farhelm's own
  named files and their staged copies are ever removed.
- Per-harness or per-provider branch: no. The match on credential source stays exhaustive, and the schema step names
  environment rows as schema 109 does.

### Routing

- `scripts/spec-for crates/farhelm-helm/src/provisioning/credential_delivery.rs crates/farhelm-helm/src/provisioning/backend.rs crates/farhelm-helm/src/manager.rs crates/farhelm-helm/src/store.rs crates/farhelm-supervisor/src/service/credential_files.rs`
  (one command; two shards)
- `scripts/spec-for --part environments-credentials`
- `scripts/spec-for --part durability-and-upgrades`

## Release note

No release note needed.
