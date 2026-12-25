# Prepared checkouts never block a launch

The checkout that Farhelm keeps ready no longer makes a launch fail because of a moved tag, a signature setting or a
file a Git hook changed, where an ordinary clone would work. Farhelm also goes on preparing checkouts after an old
checkout folder disappears or an old copy can't be deleted, and a refused repeat of a create no longer removes a session
that Farhelm can see has run.

## Goal

- Creating a session from a ready checkout works after the repository moved an existing tag, and the checkout has the
  tag where the repository has it now.
- It works when the user's Git refuses unsigned merges, as an ordinary clone does.
- When a Git hook left changed or new files in the ready checkout and the update would overwrite one of them, Farhelm
  makes an ordinary clone into the still-empty folder and the session starts. When the update doesn't touch those files,
  the ready checkout is still used.
- After the user changes the checkout folder and removes the old one, unplugs its drive, or deletes the hidden folder of
  ready checkouts, the next checkout launches again prepare a ready checkout in the current folder and tidy the
  repository cache. A cleanup that fails, for example because the old folder can't be opened, is logged and its location
  stays recorded, except that a deleted and recreated hidden folder in the current checkout folder is recorded afresh.
- A leftover copy that Farhelm can't delete stops neither the cleanup of other leftovers nor the preparation of the next
  ready checkout. It is logged and stays recorded.
- A refused repeat of a create leaves a session in the list, with its title and settings, when its record has a terminal
  address, a conversation report, a later launch, or a state that only a started session reaches. Otherwise the attempt
  is still removed.
- The help of **Keep a checkout ready for faster launches** says which cached clone goes when, once it is turned off.

## Outcomes

- `spare-checkout-moved-tag-fails-launch.md` (`fix spec+code`), PR 1. Force tag updates in the ready checkout's fetch,
  with `--force` or an explicit forced tag refspec, and update the rule and the test that pins the arguments. Rule to
  change: R-E3XBD. About 35 lines.
- `spare-checkout-signature-setting-fails-launch.md` (`fix spec+code`), PR 2. Pass `--no-verify-signatures` to the final
  merge, since a fresh clone doesn't verify either. Rule to change: R-N5ZT0. About 25 lines.
- `spare-checkout-dirty-file-fails-launch.md` (`fix spec+code`), PR 3. Before moving, compare the changed and untracked
  files with what the update would touch, and fall back to a normal clone when they overlap. Rule to change: R-WM8AM.
  About 75 lines.
- `old-checkout-folder-gone-stops-spares.md` (`fix code`), PR 4. Log and keep failures at locations other than the
  current checkout root, and carry on preparing at the current root. About 75 lines.
- `undeletable-spare-blocks-preparation.md` (`fix code`), PR 5. Go on past a child that can't be discarded, report it,
  and don't let it stop the preparation. Raising the depth limit alone would only move the problem. About 50 lines.
- `refused-create-retry-deletes-used-session.md` (`fix code`), PR 6. Require the same signs of an unused session before
  removal as the sibling check does. Otherwise keep the session. About 40 lines.
- `spare-help-overstates-discard.md` (`fix code`), PR 7. Reword to: each repository's cached clone is discarded after
  you next check it out on that host, or after 30 days unused. About 10 lines.

The line counts are estimates; none of these entries sets a size gate. The entries in `TRIAGE_OUTCOMES.md` under these
headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer (2026-12-24):

- "Whatever it does to be faster falls back to the slower way when it fails." This governs PRs 1 to 5.
- The remaining gaps where something of the user's is lost are closed. This governs PR 6.
- Every untrue message gets the smallest correction that makes it true. This governs PR 7.
- The three take findings name an ordinary clone as an alternative or common fallback. For the moved tag and the
  signature setting, the entries put forcing the tags and `--no-verify-signatures` first.
- Question `undeletable-copies-add-up`: may old ready checkouts that Farhelm can't delete add up on disk, for the few
  repositories where that happens? Answer: "Accept it as a known gap". This governs PR 5, which sets no limit on them.

By the planner:

- **Tags and signatures are fixed at the Git command, not by a fallback.** Both are the first form in their entries. A
  fallback after a failed fetch would ask for credentials a second time, which R-VVXAA rules out. A fallback for the
  signature setting would keep a ready checkout those users could rarely use.
- **`--force` rather than a tag refspec.** A refspec on the command line replaces the configured ones, so the branches
  would have to be spelled out as well.
- **Git answers the overlap question.** `git -c core.fsmonitor= read-tree -n -m -u HEAD <tracking>` is a dry run of the
  two-tree update that the fast-forward makes. One bounded query then covers changed, staged and untracked files, with
  no path lists to parse or compare. The simpler form in the entry, declining every changed checkout that is behind,
  would take the ready checkout away from everyone whose hook touches a file.
- **A failed cleanup never ends the background attempt, whichever location it was at.** The finding proposes to stop
  when the current location is uncertain. `prepare` already checks that location strictly before it creates anything, so
  a second classification of errors by location is not needed.
- **A replaced folder of ready checkouts is recorded again.** The assessment names this second route to the same
  failure, and continuing past the cleanup alone does not end it: `prepare` refuses too. R-AT4SS already lets Farhelm
  adopt what is in that folder.
- **The terminal kind is left out of the check in PR 6.** The sibling check compares it with the kind the retry would
  start, because a takeover rewrites the row. A removal rewrites nothing, and the evidence for it was gathered for the
  row's own kind. A difference is no sign of use, and the outcome asks for "the same signs of an unused session".
- **PR 2 stands alone.** Its rule says that a signature setting of the user's is not applied, which is close enough to a
  security rule to keep it apart from PR 1, although both are small and in one function. PRs 3, 4 and 5 are over 40
  lines each. PRs 6 and 7 are in other code.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-N5ZT0,
  R-RAE6N, R-MYDGV, R-DS43B.

## Implementation outline

Lab check of the Git behavior (Git 2.43.0, throwaway repositories, 2026-12-24): the current fetch exits 1 on a moved tag
("would clobber existing tag") and `--force` updates it. `merge --ff-only` with `merge.verifySignatures=true` exits 128
on an unsigned newer commit, exits 0 when up to date, and exits 0 with `--no-verify-signatures`. The `read-tree` dry run
and the real merge agreed for a changed, a staged and an untracked file in the way, for changed and untracked files
elsewhere, and for an ignored file in the way (both go ahead). The dry run changed nothing and ran no smudge filter or
hook; it can run a clean filter, as Git does to compare a file. A program set as `core.fsmonitor` does start, unless the
command gets an empty `core.fsmonitor`. On a heavily loaded machine the dry run took about 0.5 s with 60,000 files and
up to 2.5 s with 200,000, also with nothing to update.

### PR 1: moved tags

- `take_with_rename` in `crates/farhelm-supervisor/src/spare_take.rs`: add `--force` right after `fetch`. The fixture
  wrapper finds `fetch` by its position, so the option goes behind it.
- Tests in `crates/farhelm-supervisor/src/launch.rs`: `SpareFixture::new` adds a tag that `advance` moves to the new
  commit and force-pushes. `spare_take_updates_refs_filters_and_hooks_in_final_folder` asserts before the take that the
  tag is at the old commit, and afterwards that it is at the new one. It fails today with "spare fetch exited with
  status 1". The argument assertion in `spare_take_unchanged_avoids_cache_and_preserves_identity` follows.
- Rules: R-E3XBD. Honors R-VVXAA, R-9ZF76, R-PY7ND.

### PR 2: signature setting

- The same function's `merge` arguments become `merge --ff-only --no-verify-signatures <tracking>`.
- Test: a take with `merge.verifySignatures=true` in the fixture's private `.gitconfig` and an unsigned newer commit
  succeeds and ends on that commit. The premise that plain `merge --ff-only` is refused under that setting is asserted
  first, in a separate clone. The argument assertion follows.
- Rules: R-N5ZT0.

### PR 3: files in the way

- In `take_with_rename`, after the ancestry check and before `verify_destination`, run the dry run through the existing
  `Queries::run`. Anything but a successful exit returns `Ok(false)`, like the checks around it.
  `run_checkout_preparation` then makes the ordinary clone, and the claimed copy is left for the supervisor's cleanup,
  as today.
- The query passes `-c core.fsmonitor=`, so that no program of the user's starts for it, and gets its own limit of ten
  seconds: `Queries::run` takes the limit as an argument, and the other queries keep one second. It reads the whole file
  list on every take, so under one second a large repository would never use its ready checkout. A timeout still means
  an ordinary clone. The query can also decline a file whose content is unchanged but whose timestamps no longer match
  Git's index. Refreshing the index first would write to it, for a case that only costs time.
- Each declined take leaves a full copy until the supervisor's next start, whose existing cleanup removes it (R-348NA).
- The module comment of `spare_take.rs` ("structural uncertainty means ordinary clone") and the one on `QUERY_CAPS`,
  which names only the ancestry check, follow.
- Not built: listing or comparing paths, and cleaning or stashing the hook's changes. A merge that still fails after the
  move keeps today's handling (R-DZ855).
- Tests: `spare_take_final_merge_failure_retains_checkout_and_refuses_restart` keeps its assertions about the kept
  checkout and the refused Restart, but gets its failure from the Git wrapper, which exits nonzero for `merge`. A new
  test covers a changed tracked file and an untracked one that the update would overwrite: after exactly one fetch of
  the ready checkout, the real shim ends Ready through an ordinary clone, on the newer commit. It also covers a changed
  file elsewhere: the take succeeds, the file keeps the hook's content, and a recording program set as `core.fsmonitor`
  in the fixture shows no call from the dry run. A staged file would only test Git.
- Rules: R-WM8AM, R-KTMR7, R-JZFWY, R-9ZF76, R-N2WX2.
- Uncertain: how older Git answers for an ignored file in the way. It may decline where 2.43 goes ahead. Either is safe.

### PR 4: old or replaced folder

- `attempt` in `crates/farhelm-supervisor/src/service/spare_builder.rs`: move the closure's body into a small function
  that takes the cache, the trigger and the root identity. In it, a failed `discard_except` is logged as a warning with
  the repository and the error, and the function goes on: with ready checkouts off it returns `None`, so only the cache
  is consolidated; with them on it calls `prepare`.
- At the end of `attempt`, return the build's result alone. The cleanup's failure is already logged there, and passing
  it on as well would log a successful attempt as "background spare failed".
- `prepare` in `crates/farhelm-supervisor/src/spare_checkouts.rs`: when the recorded identity of the namespace at the
  current root no longer matches, replace it with the opened namespace's identity and clear the recorded ready checkout,
  instead of failing. An occupied ready slot without a recorded identity is still refused before the record is written,
  so nothing recorded is lost in that case.
- `sweep_locations` stays as it is. It already keeps a failed location and goes on to the next one, and startup's
  `sweep_owner` already continues after such a failure.
- An old root that opens but holds no hidden folder still counts as cleaned up, as today. That includes the empty mount
  point of an unplugged drive, whose copy is then forgotten. The outcome of the discarded finding
  `unmounted-root-forgets-spare-location` leaves code and rules there as they are, so no rule text here mentions it.
- The attempt's last step sweeps the same locations again, so a lasting failure is logged twice per attempt. That is
  accepted; nothing is added to suppress it.
- The comment on `prepare` ("never silently forgets old locations") becomes: "Old roots keep their records and an
  occupied ready slot is never adopted. A namespace replaced at the current root is recorded afresh (R-9D0NT)."
- The checkouts module's manifest gains `crates/farhelm-supervisor/src/service/core` in `depends`, since
  `spare_builder.rs`, which it owns, uses it.
- Not built: dropping a location whose root is missing (R-9D0NT keeps it), a second record of a replaced folder, a
  notice in the app, or a retry.
- Tests: in `spare_builder.rs`, a record that names a missing root and the current one: the new function returns a build
  at the current root and the missing location is still recorded; with ready checkouts off it returns `None` and no
  error. In `spare_checkouts.rs`, two repositories of one owner are prepared, the hidden folder is deleted, and the
  first is prepared again: preparing the second then succeeds and its record holds the new identity. Another
  repository's ready checkout in the new folder is untouched.
- Rules: R-MYDGV, R-9D0NT, R-VNXNX, R-9D6XX. Honors R-NR0GV, R-3E8Q6, R-3FFNQ, R-YP1CQ.

### PR 5: a leftover that can't be deleted

- `sweep_namespace` in `spare_checkouts.rs`: run the body for each name in a closure, keep the first error with its name
  and count the others, and go on with the next name. After the loop, fail with that error and the count.
  `sweep_locations` then keeps the original location and its identities, as for any failure today, and PR 4 lets the
  attempt continue.
- Not built: a higher depth limit, or remembering which leftovers can't be deleted. Each later cleanup tries them again.
- Test: two leftover building folders that can't be deleted, one with a tree deeper than the remover's 32 levels and one
  with a write-protected folder that holds a file, and a third ordinary one. After one `discard_except`, both are parked
  under trash names and the third is gone, whatever order the directory lists them in. Today the first one ends the
  loop. The call returns an error, the location is still recorded, and `prepare` then succeeds.
- Rules: the text PR 4 leaves in R-MYDGV covers this; PR 5 adds the leftovers to its detail and to R-RAE6N. The
  maintainer's answer goes into `spec-lore/HISTORY.md`, "Managed checkouts", citing R-RAE6N, R-MYDGV and R-CH45P
  (R-SMCM7). Honors R-93NKP, R-6CTF7, R-VNXNX.
- An undeletable leftover used to stop further preparation, so there was at most one. Now each further one can stay:
  after a changed setting, a failed build, 30 unused days, or a declined take whose copy the next supervisor start tries
  to remove. PR 3 makes declined takes more common. Nothing limits their number, which the maintainer accepted
  (`undeletable-copies-add-up`).

### PR 6: refused repeat of a create

- `crates/farhelm-supervisor/src/store.rs`: move the condition of `restart_pending_launch` on the row (empty address,
  outcome `launching`, `interrupted` or `error`, no conversation source, generation 0) into one small function. The
  takeover keeps its terminal kind comparison beside it. `rollback_delete` with `untouched_only` reads those columns in
  its transaction and applies the same function in place of its generation condition. A missing row still passes, as
  today.
- When the check fails, `delete_untouched_retry` returns `false` and `record_refused_create` in
  `crates/farhelm-supervisor/src/service/core.rs` already keeps the session and says that the refusal wasn't recorded.
  Its reason becomes "skipped: the session has already run, or was restarted or deleted meanwhile". The comments there
  and on `delete_untouched_retry` follow.
- The repeat is then answered as an internal error that quotes the conflict, as for a session restarted meanwhile today.
  R-1F0W7 promises only `Conflict` and is corrected.
- Not built: settling the key. It stays pending, and a later repeat that passes the checks returns the session.
- Tests, beside `a_refused_retry_rollback_spares_a_restarted_session`: rows at generation 0 with a pending key that are
  exited, running or stopping, have an address, or have a conversation report keep the row and the key; rows that are
  launching, interrupted or failed without any of these are removed and the refusal recorded. The takeover's tests stay
  unchanged.
- Rules: R-DS43B, R-1F0W7. Honors R-VQ08N, R-HSF8C, R-FBJMY.

### PR 7: the help

- `SPARE_HELP` in `crates/gui/farhelm-gui/src/settings/checkouts.rs`. The last sentence becomes: "Turning this off only
  affects future checkouts; each repository's cached clone is discarded after you next check it out on that host, or
  after 30 days unused." The doc comment above it cites R-A4C2C instead of quoting it.
- No new test: only words change, and an assertion that repeats them would prove nothing. The settings tests are run,
  since some measure the page.
- Rules: R-A4C2C. The user-facing text review (`.agents/user-facing-text-review.md`) covers this text and PR 6's reason
  at the end of the plan.

PRs 1 to 7 each carry a changelog fragment (`fixed`).

## PR stack

| # | Bookmark                  | Findings                                           | Rough size | Rule files edited                                                                                            |
| - | ------------------------- | -------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------ |
| 1 | `01-moved-tags`           | `spare-checkout-moved-tag-fails-launch.md`         | 35         | `crates/farhelm-supervisor/src/checkouts/CONTRACT.md`                                                        |
| 2 | `02-signature-setting`    | `spare-checkout-signature-setting-fails-launch.md` | 25         | `crates/farhelm-supervisor/src/checkouts/INTERNALS.md`                                                       |
| 3 | `03-files-in-the-way`     | `spare-checkout-dirty-file-fails-launch.md`        | 80         | `CONTRACT/checkouts.md`, `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` and `INTERNALS.md`            |
| 4 | `04-old-folder-gone`      | `old-checkout-folder-gone-stops-spares.md`         | 90         | `CONTRACT/checkouts.md`, `crates/farhelm-supervisor/src/checkouts/CONTRACT.md` (manifest) and `INTERNALS.md` |
| 5 | `05-undeletable-leftover` | `undeletable-spare-blocks-preparation.md`          | 60         | `CONTRACT/checkouts.md`, `crates/farhelm-supervisor/src/checkouts/INTERNALS.md`, `spec-lore/HISTORY.md`      |
| 6 | `06-refused-repeat`       | `refused-create-retry-deletes-used-session.md`     | 60         | `crates/farhelm-supervisor/src/store/CONTRACT.md`, `crates/farhelm-supervisor/src/service/core/CONTRACT.md`  |
| 7 | `07-ready-checkout-help`  | `spare-help-overstates-discard.md`                 | 10         | `CONTRACT/checkouts.md`                                                                                      |

## Dependencies

None.

Nearby work that only shares files, in either order: `restored-backup-keeps-newer-work` adds a generation condition to
another refusal path in `store.rs`; `deletes-spare-what-you-use` edits R-B9MTB in `CONTRACT/checkouts.md`;
`git-credentials-ssh-hosts` changes `run_guard` in `spare_builder.rs` and relies on the single fetch of R-9ZF76, which
stays; the finding `spare-record-limit-test-uses-invalid-json.md`, planned elsewhere, edits a test in
`spare_checkouts.rs`.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/checkout-spares-never-block`: after claiming the plan, find its directory with
`cargo xtask records path plan/checkout-spares-never-block`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/checkout-spares-never-block/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-checkout-spares-never-block-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-VVXAA: a failed fetch of a ready checkout fails the clone stage, with one fetch and no second credential prompt.
- R-DZ855, R-R11AS, R-9MZ90: after the first entry has moved, a failure keeps the content and is not repeated.
- R-8DTSD, R-303V6, R-SKGAD, R-GEQ3K: the checks of the upstream branch and the oldest Git a take supports stay as they
  are.
- R-HQ05T: the ordinary clone goes through the cache, with no way around a cache failure.
- R-DGW4M, R-JC0B6: an attempt uses its create's frozen switch and folder.
- R-AJ5AV: the take's Git commands keep the chosen GitHub token's settings.
- R-YDC3X, R-4W9RX, R-T14D8, R-KK22G, R-W02AG, R-BWWFN: a take opens and claims its folders as today, reads no record
  and takes no cache lock; a ready checkout is complete, independent and used once.
- R-EEY1T, R-HQY29: the destination is checked again right before the move.
- R-P0G71, R-20EX4, R-ENNYF: the fetch and the update run visibly, in today's order, and the update's hooks and filters
  run in the final folder.
- R-B63VS, R-PG6DD, R-ZDHZA: what a request authorizes and what a background build runs do not change.
- R-PY7ND, R-EFW47: the visible fetch and merge start no Git cleanup.
- R-NR0GV, R-3E8Q6, R-X6FRP, R-NG5F5, R-BC1YA: cleanup removes a ready checkout only at its recorded identity, and
  otherwise only this repository's private names in a verified folder.
- R-PE2MX, R-RX9VA, R-TTN2M, R-3JS56, R-HZE9X: the record's fields, limits and write order do not change.
- R-2RM31, R-X4J3N, R-348NA, R-RAZEW, R-N9JB5: a background attempt never removes a claimed copy; only startup does.
- R-93NKP, R-6CTF7: the depth limit and the confined remover stay.
- R-3FFNQ, R-4PYXC, R-YP1CQ, R-9QEWR, R-EXM5Q, R-YVD31, R-G98RR, R-HAR01, R-7Y8AV, R-2JKFH, R-FMJAG: what an attempt
  does, one at a time, logged per repository, with no automatic retry.
- R-AT4SS, R-NCW8M, R-CAKMB, R-K281D: what others change inside the hidden folder is not defended; outside it the guards
  stay.
- R-7NVTN, R-DCCV6: no new or wider start-up sweep, and no recovery machinery for a broken disk.
- R-CH45P (`INTERNALS.md`): leftovers that add up without a limit are a leak. PR 5 makes an exception for undeletable
  ones, stated in R-RAE6N, which the maintainer accepted (`undeletable-copies-add-up`); the rule's own text does not
  change.
- R-VQ08N, R-ZEPEX, R-9W2C0, R-EVMXY, R-9XRNS, R-MPB3Y, R-CZKAR, R-T6ZVQ, R-QE606, R-RAZTM, R-GQ3YZ, R-PHCN9, R-TA5D5:
  one create yields one session, and a repeat relaunches only what it agrees with.
- R-HSF8C, R-FBJMY, R-N0C8H, R-D2PVJ: what an empty address, the terminal kind and a failed launch mean.
- R-FVQNC, R-BCP5M, R-TCFSK, R-C927G, R-GYT7W, R-09180, R-C9BZJ: only a settled refusal without a session proves that a
  create was refused.
- R-0GZCQ, R-X0VQ2: a refusal says what happened, and failures are logged.
- R-QRFJF, R-JTDBW: the Checkouts section of Settings and its search entry stay.
- R-GQKEJ: Farhelm changes no Git configuration of the user's.

### Must change

- **R-E3XBD** (`crates/farhelm-supervisor/src/checkouts/CONTRACT.md`), PR 1. Follows from the outcome.
  - Current summary: "A usable spare claim prints `Farhelm: updating a checkout prepared earlier from GitHub.` and
    fetches with `--prune --prune-tags`, following the remote HEAD."
  - Proposed summary: "A usable spare claim prints `Farhelm: updating a checkout prepared earlier from GitHub.` and
    fetches with `--force --prune --prune-tags`, following the remote HEAD."
  - Current detail: "Beyond R-EPYQH: the fetch is
    `git -c gc.auto=0 -c maintenance.auto=false -c remote.<remote>.followRemoteHEAD=always fetch --prune --prune-tags <remote>`.
    The remote HEAD key is passed on every take-capable Git."
  - Proposed detail: "Beyond R-EPYQH: the fetch is
    `git -c gc.auto=0 -c maintenance.auto=false -c remote.<remote>.followRemoteHEAD=always fetch --force --prune --prune-tags <remote>`.
    The remote HEAD key is passed on every take-capable Git.

    Why `--force`: without it Git 2.20 and later refuses to move an existing tag and the fetch fails, while an ordinary
    clone gets the tag where upstream has it now."
- **R-N5ZT0** (`crates/farhelm-supervisor/src/checkouts/INTERNALS.md`), PR 2. The outcome settles the behavior ("Pass
  --no-verify-signatures to that merge, since a fresh clone doesn't verify either."). Follows from the outcome. The
  completion criteria name this exact option.
  - Current summary, unchanged: "After the move, the shim fast-forwards in the final folder, then runs the post-clone
    command and publishes Ready."
  - Current detail: "Beyond R-N2WX2: the shim runs
    `git -c gc.auto=0 -c maintenance.auto=false merge --ff-only <full tracking ref>` in the final allocated folder.
    Interrupted or failed preparations stay non-restartable under the existing preparation state rule.

    Why: so changed-file filters and `post-merge` see the final path."
  - Proposed detail: "Beyond R-N2WX2: the shim runs
    `git -c gc.auto=0 -c maintenance.auto=false merge --ff-only --no-verify-signatures <full tracking ref>` in the final
    allocated folder. Interrupted or failed preparations stay non-restartable under the existing preparation state rule.

    A user's `merge.verifySignatures` setting is therefore not applied to this step. It completes a clone, and an
    ordinary clone doesn't apply that setting either.

    Why: so changed-file filters and `post-merge` see the final path."
  - `enforced_by` gains the new test.
- **R-WM8AM** (`crates/farhelm-supervisor/src/checkouts/INTERNALS.md`), PR 3. Follows from the outcome. Its title
  changes from "Structural refusals" to "Refusals before the move".
  - Current summary: "Gitfiles, bare repositories, redirected directories and leftover alternates refuse a take; hooks
    and filters stay, and a dirty spare is not refused for being dirty."
  - Proposed summary: "Gitfiles, bare repositories, redirected directories and leftover alternates refuse a take; hooks
    and filters stay. Changed or untracked files refuse it when the update would overwrite them (ignored files aside),
    not merely for being there."
  - Current detail: "Beyond R-KTMR7: these are refusals of the take, not metadata the shim rewrites."
  - Proposed detail: "Beyond R-KTMR7: these are refusals of the take, not metadata the shim rewrites.

    After the fetch and before the move, Git itself says whether the update would overwrite anything, through a dry run
    of the fast-forward's two-tree update: `git -c core.fsmonitor= read-tree -n -m -u HEAD <full tracking ref>`. Any
    other answer than success, a timeout included, refuses the take. That can also refuse a file that only looks changed
    to Git, which costs an ordinary clone. An ignored file in the way need not refuse the take; the fast-forward then
    replaces it.

    To compare a changed file, Git may run its clean filter in the claimed folder. No smudge filter or hook runs there,
    nor a program set as `core.fsmonitor`.

    Why: after the move the fast-forward would fail on such a file, when an ordinary clone is no longer possible."
  - `enforced_by` gains the new test.
- **R-KTMR7** (`CONTRACT/checkouts.md`), PR 3. Follows from the outcome.
  - Current summary: "An empty, unexpected or structurally unusable spare falls back to the ordinary cache-and-clone
    path before any content moves."
  - Proposed summary: "An empty, unexpected or structurally unusable spare, or one with changed or untracked files that
    the update would overwrite (ignored files aside), falls back to the ordinary cache-and-clone path before any content
    moves."
  - The detail has no text of its own. `enforced_by` gains the new test.
- **R-9ZF76** (`crates/farhelm-supervisor/src/checkouts/CONTRACT.md`), PR 3. Follows from the outcome ("fall back to a
  normal clone when they overlap").
  - Current summary: "A structural refusal before any content moves falls back to an ordinary clone; a failed spare
    fetch fails the clone stage with no second clone or credential prompt."
  - Proposed summary: "A refusal before any content moves, structural or for files the update would overwrite, falls
    back to an ordinary clone; a failed spare fetch fails the clone stage with no second clone or credential prompt."
  - Current detail: "Beyond R-VVXAA: a structural refusal leaves the claim for supervisor cleanup and clones into the
    still-empty allocation. A successful take makes exactly one fetch; a successful fetch followed by a structural
    refusal may then use the explicitly required ordinary clone."
  - Proposed detail: "Beyond R-VVXAA: a refusal before the move leaves the claim for supervisor cleanup and clones into
    the still-empty allocation. A successful take makes exactly one fetch; a successful fetch followed by such a refusal
    (structural, or files in the way, R-WM8AM) may then use the explicitly required ordinary clone."
  - `enforced_by` gains the new test.
- **R-N2WX2** (`CONTRACT/checkouts.md`), PR 3. Follows from the check the outcome asks for.
  - Current summary: "For a spare, Git hooks and checkout filters ran at build time elsewhere; at launch they run only
    for the update, with `post-merge` not `post-checkout` (known gap)."
  - Proposed summary: "For a spare, Git hooks and checkout filters ran at build time elsewhere; at launch they run only
    for the update, with `post-merge` not `post-checkout`, except that the check before it can run a clean filter (known
    gap)."
  - Current detail: "The filters include Git LFS and process filters."
  - Proposed detail: "The filters include Git LFS and process filters. The check for files in the way, made before the
    move, can also run a clean filter, in the hidden folder."
- **R-JZFWY** (`crates/farhelm-supervisor/src/checkouts/INTERNALS.md`), PR 3. Follows from the outcome.
  - Current summary: "The take's Git metadata queries are silent and bounded (4096 stdout bytes, one second); the fetch
    and merge have no timeout (known gap in detail)."
  - Proposed summary: "The take's Git metadata queries are silent and bounded (4096 stdout bytes; one second, or ten for
    the check for files in the way); the fetch and merge have no timeout (known gap in detail)."
  - Current detail: "The queries run with stdin closed and stderr discarded, and the existing bounded process-group
    runner owns kill and reap. The actual fetch and merge inherit the terminal.

    Known gap: the ancestry check (R-8DTSD) shares the bound although it walks the newly fetched history, so on a very
    large fetch it can time out and decline to an ordinary clone after the fetch."
  - Proposed detail: "The queries run with stdin closed and stderr discarded, and the existing bounded process-group
    runner owns kill and reap. The actual fetch and merge inherit the terminal.

    The check for files in the way (R-WM8AM) gets ten seconds because it reads the whole file list on every take; under
    one second, large repositories would never use their ready checkout.

    Known gap: the ancestry check (R-8DTSD) walks the newly fetched history within one second, so on a very large fetch
    it can time out and decline to an ordinary clone after the fetch. The check for files in the way can do the same on
    an extremely large repository, a very slow disk or with a slow clean filter."
- **R-MYDGV** (`crates/farhelm-supervisor/src/checkouts/INTERNALS.md`), PRs 4 and 5. Follows from the outcomes, and the
  known gap in PR 5's detail from the maintainer's answer to `undeletable-copies-add-up`.
  - Current summary: "Missing ready content alone never lets the record forget a location that still has a claim;
    failures keep the record."
  - Proposed summary (PR 4): "Missing ready content alone never lets the record forget a location that still has a
    claim; a cleanup failure keeps the record (exception: R-9D0NT) and does not by itself end the background attempt."
  - Current detail: "A cleanup failure is logged."
  - Proposed detail (PR 4): "A cleanup failure is logged, at the current checkout root as well as at an old one, and the
    attempt goes on. Preparation makes its own checks of the current root; when it refuses, the attempt ends without
    consolidating the cache."
  - Proposed detail (PR 5): "A cleanup failure is logged, at the current checkout root as well as at an old one, and the
    attempt goes on. Preparation makes its own checks of the current root; when it refuses, the attempt ends without
    consolidating the cache.

    A folder that can't be removed, for example because it is nested too deeply (R-93NKP) or holds write-protected
    folders, doesn't stop the cleanup of the others. Each later cleanup tries it again.

    Known gap, an exception to R-CH45P: folders that can't be removed add up (R-RAE6N)."
  - `enforced_by` gains each PR's test.
- **R-9D0NT** (`crates/farhelm-supervisor/src/checkouts/INTERNALS.md`), PR 4. Follows from the outcome and R-AT4SS.
  - Current summary: "An old spare location stays recorded until this repository's ready slot and generated private
    names there are positively absent."
  - Proposed summary: "An old spare location stays recorded until this repository's ready slot and generated private
    names there are positively absent, except that preparation records a replaced namespace at the current root afresh
    (detail)."
  - Current detail: "This holds even after a create selects another checkout root."
  - Proposed detail: "This holds even after a create selects another checkout root, and while an old root can't be
    opened, for example because it was removed.

    When the owner directory at the current root was removed and created again, preparation records the new one's
    identity in place of the old and forgets the old ready checkout (R-AT4SS). An occupied ready slot there is still
    refused, and the record is then left as it was."
  - `enforced_by` gains the new tests.
- **R-VNXNX** (`crates/farhelm-supervisor/src/checkouts/INTERNALS.md`), PR 4. Follows from the outcome and R-AT4SS.
  - Current summary: "The namespace is fsynced before the record forgets a removed ready identity or retires a location;
    a failed cleanup or barrier keeps the evidence."
  - Proposed summary: "The namespace is fsynced before the record forgets a removed ready identity or retires a
    location; a failed cleanup or barrier keeps the evidence, unless preparation then finds the namespace replaced
    (R-9D0NT)."
  - Current detail: "A failed cleanup or barrier keeps the original identity and location, even when the removal itself
    completed. An absence-only retry still needs the namespace barrier before it retires the evidence."
  - Proposed detail: "A failed cleanup or barrier keeps the original identity and location, even when the removal itself
    completed. An absence-only retry still needs the namespace barrier before it retires the evidence. The one exception
    is a namespace replaced at the current root, which preparation records afresh (R-9D0NT)."
  - `enforced_by` gains the replaced-folder test.
- **R-9D6XX** (`CONTRACT/checkouts.md`), PR 4. Follows from the outcome. The detail does not change.
  - Current summary: "Turning spares off affects future creates: each repository's spare is discarded after its next
    clone stage on that host; a create at another root discards the old root's spare first."
  - Proposed summary: "Turning spares off affects future creates: each repository's spare is discarded after its next
    clone stage on that host; a create at another root discards the old root's spare first. When such a cleanup fails,
    the spare stays recorded for a later one."
  - `enforced_by` gains the new test in `spare_builder.rs`.
- **R-RAE6N** (`CONTRACT/checkouts.md`), PR 5. The first paragraph follows from the outcome. The known gap, an exception
  to R-CH45P, follows from the maintainer's answer to `undeletable-copies-add-up`.
  - Current summary: "Spare discard renames owned content to private trash names and uses identity-checked confined
    removal that never follows symlinks or crosses mounts."
  - Proposed summary: "Spare discard renames owned content to private trash names and uses identity-checked confined
    removal that never follows symlinks or crosses mounts; a copy it can't remove is retried later and stops neither the
    other cleanups nor the next spare (known gap: such copies can add up)."
  - Current detail: none.
  - Proposed detail: "A copy that can't be removed doesn't stop the cleanup of the others or the preparation of the next
    spare. Each later cleanup tries it again.

    Known gap: a copy that Farhelm can't remove, for example because its folders are nested too deeply or
    write-protected, stays and uses disk space, also after a supervisor restart. For such a repository each discarded,
    unfinished or declined spare can add another, without a limit."
  - `enforced_by` gains PR 5's test.
- **R-DS43B** (`crates/farhelm-supervisor/src/store/CONTRACT.md`), PR 6. Follows from the outcome.
  - Current summary: "Rollback settles a reservation `Failed` only after confirming the session's terminal is gone, and
    never for a session kept as a launching record; a failed session that is kept gives no refusal proof (R-FVQNC)."
  - Proposed summary: "Rollback settles a reservation `Failed` only after confirming the session's terminal is gone, and
    never for a session kept as a launching record; a failed session that is kept gives no refusal proof (R-FVQNC). A
    refused retry removes the earlier attempt's session only while its row has none of the signs of a launch listed in
    the detail."
  - Current detail: "This applies to the ordinary rollback paths. A launching record stays pending. A kept failed
    session settles `Failed`, but does not qualify for the refusal proof while it exists."
  - Proposed detail: "This applies to the ordinary rollback paths. A launching record stays pending. A kept failed
    session settles `Failed`, but does not qualify for the refusal proof while it exists.

    For a refused retry, the signs of a launch are a recorded address, a conversation report, a later generation, or an
    outcome other than launching, interrupted or error. With any of them the session and its pending reservation stay,
    and the reply says that the refusal was not recorded. Activity times are not among the signs. Known gap: a session
    that ran can show none of them, for example when a reboot interrupted it before its launch was confirmed, and is
    then removed."
  - `enforced_by` gains the new test.
- **R-1F0W7** (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`), PR 6. Follows from the outcome ("Otherwise
  keep the session."). It states how today's code already answers when a refusal can't be recorded.
  - Current summary: "A pending first attempt is relaunched only from its stored row and only if its launch, its folder
    (after `~` expansion) and, when the retry gives one, its title agree with the retry's; otherwise the retry is
    refused with `Conflict`."
  - Proposed summary: "A pending first attempt is relaunched only from its stored row and only if its launch, its folder
    (after `~` expansion) and, when the retry gives one, its title agree with the retry's; otherwise the retry is
    refused with `Conflict`, or with `Internal` when the refusal can't be recorded (detail)."
  - Current detail: "Beyond R-WS66A (keyed creates are judged by what they resolve to now): every attempt resolves
    afresh and the helm keeps no record of a key. A create the first attempt left pending is still relaunched from its
    stored row (`validate_retry`), never from the retry's resolution, and only when launches, folders and titles agree;
    a stored one that differs is refused as a `Conflict`. The folder is compared after `~` expansion; a title the retry
    leaves out is not compared.

    Why: under a request fingerprint the helm approved and YOLO-checked the retry's launch, folder and title, so a
    differing stored launch would run unseen."
  - Proposed detail: "Beyond R-WS66A (keyed creates are judged by what they resolve to now): every attempt resolves
    afresh and the helm keeps no record of a key. A create the first attempt left pending is still relaunched from its
    stored row (`validate_retry`), never from the retry's resolution, and only when launches, folders and titles agree;
    a stored one that differs is refused as a `Conflict`. The folder is compared after `~` expansion; a title the retry
    leaves out is not compared.

    When the refusal can't be recorded, for example because the earlier session shows signs of a launch and is kept
    (R-DS43B), the reply is `Internal`. It quotes the conflict and says that the key is not spent.

    Why: under a request fingerprint the helm approved and YOLO-checked the retry's launch, folder and title, so a
    differing stored launch would run unseen."
- **R-A4C2C** (`CONTRACT/checkouts.md`), PR 7. Follows from the outcome. The summary does not change.
  - Current detail: "The help explains one extra checkout's disk space per repository and host, promptless login-shell
    preparation, earlier file times and Git hooks and filters, and discard on the next create or after 30 days unused.
    It links the full earlier-clone caveats (R-DJZYG, R-N2WX2)."
  - Proposed detail: "The help explains one extra checkout's disk space per repository and host, promptless login-shell
    preparation, earlier file times and Git hooks and filters, and that after turning it off each repository's cached
    clone is discarded after that repository's next checkout on the host or after 30 days unused. It links the full
    earlier-clone caveats (R-DJZYG, R-N2WX2)."

### Concerns

- R-3BX7G (supervisor wire): no. No message, stream or stored launch changes.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no format change. The spare record keeps its fields; PR 4 replaces an identity in it that
  no longer matches. PR 6 reads existing columns. An older supervisor reads both as before.
- R-QMPWJ (running sessions): no. The take runs in a new session's preparation only, and finished checkouts are
  untouched.
- R-C5698 (installer and updater layout): no.
- Does it change what an older or newer component sees? No.
- Does it change what survives a restart? Yes, in one case: a session that ran now survives a refused repeat of its
  create (PR 6). `crates/farhelm-supervisor/src/store/CONTRACT.md` is the contract. Undeletable copies also stay on disk
  (PR 5, R-RAE6N).
- Does it change the installer, updater, Mac bundle or release site? No.
- Does it change the agents' CLI or what an agent sees in its terminal? The reason inside an existing error changes
  words (PR 6). No command, flag or output format changes.
- Does it add an outbound connection, credential flow, trust decision or destructive action? No new one. PR 2 leaves out
  a signature check that an ordinary clone never made. After a take declined by PR 3, the ordinary clone can ask for
  credentials again, as after today's other refusals that follow the fetch. PR 5 goes on deleting this repository's own
  leftovers after a failure. PR 6 deletes less.
- Does it add a branch per harness or provider? No.

### Approved sentences in full

The entries above give these as edits. Once the named PR is in, the sentence reads as here, which is what the maintainer
approved. Where another plan has changed the same sentence on `main` first, keep its change and make only this plan's.

## Release note

No release note needed.
