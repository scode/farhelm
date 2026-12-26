# Clean up declined ready checkouts and cached repositories promptly, and let users clear them

You are the executing agent for the plan `ready-checkout-and-cache-follow-ups`. These are your instructions for one
unattended run that delivers a linear stack of four draft PRs. The run starts, or resumes, from what the plan's record
and GitHub show; nobody has to tell you which of the two it is.

This plan depends on no other plan.

## Goal

Farhelm keeps two copies of a GitHub repository on a host to make new checkouts faster: a **ready checkout** (the code
calls it a spare) in `.farhelm-spares` under the checkout folder, and a **shared repository cache** in `repo-cache`
under the host's state folder. Today leftovers of both can stay on disk for as long as the host's supervisor runs, and
nothing in the app mentions the second copy or frees either. When this plan is done:

1. A ready checkout that a launch turned down, or failed to use before moving anything, is deleted in the background,
   normally right after that launch, without slowing it.
2. The 30-day cleanup of unused ready checkouts and unused repository caches runs about once a day on each host as well
   as at supervisor startup, and skips repositories that are busy.
3. When preparing or building a ready checkout fails, the repository cache still gets its background maintenance.
4. Turning off **Keep a checkout ready for faster launches** discards the ready checkouts on the connected hosts right
   away.
5. Settings → Checkouts names both copies and lets the user clear them per host.

### Acceptance criteria

- After a declined ready checkout, a failed ready-checkout fetch or a failed destination check, the copy is renamed to
  private trash before the launch goes on, and the supervisor's worker deletes it. The launch's own outcome is the same
  as before. This also holds for concurrent launches of one repository, and when the ordinary clone that follows fails.
- The process that performs the launch still deletes nothing recursively, and a claim whose destination is uncertain is
  left alone.
- A failed preparation or build is logged and followed by one `git gc --auto` pass on the repository's cache, unless the
  attempt was cancelled or ran out of time. That pass never publishes a ready checkout.
- The daily sweep, the switch-off discard and Clear cache never touch working checkouts, Trash, a repository whose lock
  is held, or a claimed copy.
- `PUT /api/checkout-spare` with the switch off answers without waiting for any host, and one stalled host does not
  delay another.
- Clear cache answers within the helm's host reply bound, reports what was cleared, skipped and failed, and refuses a
  host that is not connected without dialing or resuming it.
- Settings → Checkouts matches the layout under "Decisions from the maintainer".
- Every spec edit under `## Spec compliance` is in the PR whose code makes the old text false.
- The three covered `TODO.md` entries and the two review-queue items are gone.

### Out of scope

- Measuring or showing cache sizes, a Refresh button, and a confirmation for Clear cache.
- Telling a host that was offline at switch-off time to discard when it reconnects.
- An immediate discard after importing a configuration that has the switch off.
- User-facing docs pages. A note in `website/docs-notes.d/` carries what the next docs refresh needs.
- Any change to working checkouts, their Trash, or what a launch does once files have started to move.

## Where the requirements come from

The four sources below are kept apart on purpose. A reviewer may challenge the planner's choices. The first three bind.

### 1. The covered TODO entries, word for word

> - **Delete declined ready checkouts in the background right after falling back.** When a launch declines a ready
>   checkout (for example because a Git hook touched a file changed by incoming commits) or fails to update it from
>   GitHub before handing files to the session, hand that copy to the existing post-launch background cleanup (renaming
>   it into the private trash namespace before returning) so it is deleted promptly without slowing the launch, instead
>   of piling up until the host service restarts. Test concurrent launches and a failed ordinary clone, and if this
>   lands before release update `releasing/changelog.d/spare-files-in-the-way.md`. From plan
>   `checkout-spares-never-block`.

> - **Run the 30-day cached-clone cleanup periodically and disclose and manage the shared repository cache.** Run the
>   30-day age sweep of unused ready checkouts and unused shared repository caches periodically on each host (roughly
>   once a day, coordinated with the ready-checkout worker and skipping busy repositories and active claims) rather than
>   only at service startup. Disclose both cached copies in Settings, discard ready checkouts promptly when **Keep a
>   checkout ready for faster launches** is turned off, and let users clear a host's cached repositories from Settings
>   (`review_feedback_queue/hidden-repository-cache-never-disclosed.md`). Do not let immediate switch-off propagation
>   delay the daily sweep and accurate help if notifying hosts right away proves complex; update the help text in the
>   meantime if the full follow-up waits. From plan `checkout-spares-never-block`.

> - **Keep running shared repository cache maintenance when ready-checkout preparation fails.** Whenever preparing or
>   updating a ready checkout fails for any reason (including restricted Linux containers blocking filesystem checks,
>   unexpected folders, or interactive GitHub credential prompts), log the failure and still run background maintenance
>   on the shared repository cache (`git gc --auto`), reusing the existing cache-only maintenance pass. From plan
>   `checkout-spares-never-block`.

### 2. Decisions from the maintainer

These are settled. Do not reverse them silently.

- **Layout, agreed from a visual preview.** In Settings → Checkouts, below the ready-checkout switch, there is a
  **Cached repositories** card with one line of explanation and one row per ordinary host. Sandboxes and containers that
  belong to a session are left out. Each row has a **Clear cache** button and shows one of five states:
  - idle;
  - clearing: the button cannot be pressed again but keeps keyboard focus;
  - cleared: the number of repositories cleared, and how many were skipped because they were busy;
  - failed: the number of failures and the first reason;
  - offline: the button is disabled and the host's state is shown.

  There are no sizes, no Refresh and no confirmation.
- **The switch's help**, above that card, is revised to disclose both cached copies, the prompt discard on connected
  hosts when the switch goes off, and the removal of copies unused for 30 days.
- **Spec updates.** The maintainer authorized every spec update that follows from this plan. That covers the
  `### Must change` list. An unlisted rule change that meets `.agents/spec-compliance-review.md`, "Rules that need the
  maintainer", is not covered and blocks.
- **Execution mode:** no-workhorse, an explicit choice. See "Execution mode".
- **Review gate:** `opus` at `high` effort, one fresh-context agent. See "Review gate".
- **Release note:** none needed. Changelog fragments are still required.

### 3. Binding repository constraints

- `AGENTS.md`, and each file its "Instructions by path" names for a path you touch. In particular "The live install is
  off-limits" and "Sharing the machine with other agents": every sweep and clear you run works on a temporary state
  folder made by a test harness, never on a real one.
- The module spec tree. The rules this work touches are under `## Spec compliance`. Three of them shape the design most:
  no new or widened startup sweep, lock or ownership marker (`R-7NVTN`), no recursive deletion in the launch process
  (`R-R11AS`), and exact claim evidence only at startup (`R-2RM31`).
- `plans/AGENTS.md` and `plans/.agents/executing.md`, which own claiming, pushing, blocking, delivering and closing.

### 4. Choices the planner made

The maintainer was not asked about these one by one. Each has its reason. Replace one only with a simpler design that
still meets sources 1 to 3, and log that as a DECISION.

1. **Only hosts connected at that moment hear about the switch going off.** An offline host discards each ready checkout
   after that repository's next checkout, once it is 30 days unused, or when the user clears its cache. The TODO entry
   warns against letting propagation grow, and a reconnect hook would send every host a cleanup on every reconnect for
   as long as the switch stays off.
2. **Clear cache removes both copies, also while the switch is on.** They are Farhelm's own copies and can be downloaded
   again. The cost is a slower next checkout.
3. **Switch-off and Clear cache also cancel a ready-checkout build that a launch still owes.** Otherwise that build
   would bring back a copy moments after it was cleared.
4. **A running clear does not hold an ordinary close of Settings**, a closing save that finishes meanwhile leaves
   Settings open, and a configuration import is refused until the clear answers. Leftover cleanup in Settings →
   Containers behaves the same way.
5. **Closing Settings drops a clear's outcome.** The clear carries on, and if it then fails only the host's log says so.
   Clearing again is harmless and shows what is left. Keeping the state outside the dialog would add an owner that the
   import checks would also have to know, for little gain.
6. **Clear cache takes no `expected_incarnation`.** It names no entries from an earlier listing and deletes no user
   work.
7. **An unanswered clear holds off a sandbox's idle suspension**, as an unanswered Trash delete does. The switch-off
   discard does not.
8. **Importing a configuration with the switch off sends no immediate discard.** The fallbacks in item 1 cover it.
9. **A clear reports counts and the first error**, not a list of problems per repository. The supervisor's log has every
   path.
10. **Both queued review findings are removed, not narrowed.** What remains of the second is stale docs text, and the
    docs note carries it.

## Implementation outline

Extend what exists; add no second mechanism beside it. The existing pieces are:

- the `trash-<uuid>` names in the spare namespace and the post-launch cleanup that already deletes them;
- the single `spare_builder` worker with its `disk()` helper, cancellation tokens and cache-only pass;
- `repo_cache::sweep` with its per-repository locks and `record_sweep_failure`;
- the helm's `delete_checkout_trash` route as the model for a bounded request to one host;
- `Button::busy`, the unordered request lane and the Settings → Containers rows.

New are one enum of sweep modes, one request/reply pair on the wire, one helm route and one Settings card. There is no
new persistent state, no new lock, no new worker and no database change.

### Declined ready checkouts

- A launch claims the ready slot as `.<repo>:claimed-<session>-<generation>`. Runtime cleanup never touches claimed
  names, which is why a declined copy stays until startup today.
- Git too old for a take (`R-SKGAD`) declines before claiming, so that ready checkout stays in its slot. This does not
  change.
- Once the claim is open as a `Candidate`, every return before anything has moved into the session's folder first
  renames the claim to `.<repo>:trash-<uuid>`. That covers:
  - every decline: unusable structure, a changed upstream branch, files in the way, a failed listing or preflight;
  - a failed ready-checkout fetch and a failed destination check;
  - a failed first move (`.git`), when the destination is then confirmed empty.
- The claim stays as it is when the destination is uncertain after a failed first move, and after any failure past the
  first move. It also stays when the claimed object could not be opened as a directory: the runtime remover cannot
  delete a non-directory, so trashing it would only make every later cleanup fail.
- The rename is one best-effort `rename_at_noreplace` within the already open owner directory. If it fails, log it, keep
  the original outcome and leave the claim for startup.
- Structure it as one wrapper around the part of `take_with_rename` that runs before the move, not as a call at each
  return. Keep the injected `rename` closure for claim and entry moves only, so that fault-injection tests stay
  meaningful.
- Add `spare_checkouts::trash_name(repo)`, used by the wrapper and by `discard_child`.
- Deletion is the existing post-launch path. `clone_finished` accepts `Failed` at `clone`, so a failed launch also wakes
  the worker, and `discard_except` removes every trash name. When a launch's trigger coalesces into a running attempt
  (`R-EXM5Q`), its trashed copy goes with the next attempt or the daily sweep.
- `trash_remover` is not involved. It owns the user's working copies in `.farhelm-trash`.

### Cache maintenance after a failure

All of it is in `service/spare_builder.rs`, plus one line in `launch.rs`.

- `next()`: when the checkout root cannot be verified and spares are on, log the cause and return the entry with
  `root_identity: None` instead of consuming it. `clean_up_and_prepare` already refuses that value, so no second branch
  is needed.
- `attempt()`: when `clean_up_and_prepare` fails, log it and go on with `prepared = None`, which already means the
  cache-only pass (`BuildSpec { target: None }`).
- `attempt()`: when a ready-checkout build ran and failed, log it and run one cache-only pass with the time left. Skip
  it when the supervisor is stopping, the entry is no longer current, or the ten-minute deadline has passed. `run_guard`
  returns `Ok(false)` for both cancellation and failure, so check `stopped` and `current` explicitly.
- One small helper writes the `BuildSpec` and calls `run_guard` for both passes. The fallback never publishes and never
  retries the build. The existing cleanup of the failed building folder still runs.
- `consolidate_repo_cache` returns success when the repository has no cache on disk. Otherwise a failed first clone, or
  a cleared cache, would log a Git error about work that does not exist.

### One sweep with three modes

Generalize `repo_cache::sweep` with `SweepMode`:

| Mode               | Ready checkouts                  | Shared repository caches                      |
| ------------------ | -------------------------------- | --------------------------------------------- |
| `Age30Days`        | removed when unused over 30 days | removed when unused over 30 days              |
| `DiscardReadyOnly` | all removed                      | untouched (`sweep_generations` is not called) |
| `ClearAll`         | all removed                      | all removed; the permanent `.lock` files stay |

- Every mode takes each repository's lock without waiting and skips a held one. Every runtime caller passes
  `LiveClaims { uncertain: true }`.
- The sweep returns `SweepReport { cleared_repos, skipped_busy, failures, first_error }`.
  - `cleared_repos` counts only repositories where content was removed, so a second clear reports zero although the
    `.lock` files remain.
  - `failures` counts each repository of which some part could not be removed, even if another part was, and each cache
    folder that could not be listed (an owner folder, or `repo-cache` itself). A sweep that could not look everywhere
    therefore never reads as complete.
  - `record_sweep_failure` still logs each failure with its path.
- Startup keeps `Age30Days` with its exact claim evidence and is otherwise unchanged.

### One worker and one queue

All runtime sweeps run on the existing `spare_builder` worker through `disk()`.

- **Daily tick:** `interval_at(now + 24h, 24h)` with `MissedTickBehavior::Delay`, the period injectable for tests. The
  clock counts only time the machine is awake, and a requested sweep does not move it. The tick is served only between
  attempts, and skips repositories with a pending entry through a small predicate.
- **Requests** of both scopes use one queue carrying a scope and a `oneshot` reply. The worker drains it before taking
  the next attempt. There is no separate flag and no early reply.
- **Cancelling builds:** queuing a request first rewrites every entry in `Builder::desired` to `enabled: false`,
  `running: false` and a fresh token, then wakes the worker. The running attempt sees its token gone and stops through
  the existing cancellation path without publishing. The rewritten entry still runs the cache-only `gc --auto` that the
  launch's clone is owed (`R-PY7ND`). The rule is the same for both scopes. It also withdraws a build still owed to an
  accepted create that is cloning (`R-DGW4M`); the repository's next create owes its own.
- If the worker has stopped, the reply channel closes and the request fails with an error.

### Wire

- `ControlMsg::ClearCheckoutCaches { req_id, scope }` and `CheckoutCachesCleared { req_id, result }`, with
  `CheckoutCacheClearScope { ReadyCheckoutsOnly, All }` and
  `CheckoutCacheClearResult { cleared_repos: u32, skipped_busy: u32, failures: u32, first_error: Option<String> }`,
  defined once in `farhelm-proto`.
- A helper in `farhelm-proto` cuts `first_error` to a fixed byte limit on a character boundary. The supervisor applies
  it when sending, and the helm again when receiving.
- The supervisor handles the request as an `AdmittedConnectionTask`, for full-authority connections only.
- `PROTOCOL_VERSION` takes the next number after the one on your stack's base. If `main` takes that number meanwhile,
  the landing rebase renumbers it; you do not.

### Helm

- `PUT /api/checkout-spare` with the switch off commits, bumps events, starts a helm-owned task and returns `204`. The
  task asks all connected hosts at the same time, each bounded by `HOST_REPLY_BOUND`. It re-reads `keep_spare` just
  before each send and skips the send if the switch is on again. No lock spans the check and the send: a switch turned
  on in between can still meet a discard on its way, which costs one ready checkout per repository. Failures are logged
  with bounded, escaped text. The task takes no activity guard.
- `POST /api/hosts/{id}/checkout-cache/clear`, with no body, sits on the protected owned-mutation router and follows
  `delete_checkout_trash`: `within_host_reply_bound_saying`, with `activity().mutation(host)` taken inside the bounded
  block and the target resolved by `host_client`.
  - An unknown host is `404`.
  - Any state other than connected is `409` naming it, with nothing dialed, resumed or queued.
  - Past 20 seconds it is `504`, saying that the host did not answer and that the clearing may still be carried out.
  - That helper logs a request that fails late. What a late sweep could not remove is in the host's supervisor log.
    Neither raises a bell notice.
  - It does not take the provisioning lock and does not treat session-owned hosts specially. Only the card leaves them
    out.

### Settings → Checkouts

- **The switch's help** names both copies and their folders, and explains the prompt discard on connected hosts, the
  later discard on others and the 30-day removal. PR 3 revises it; PR 4 adds that a host's copies can be cleared below.
- **The card** lists every `HostView` with `!host.is_session_owned` from the pushed host list, by display name. The
  button is disabled while the host is not connected, with that state shown. While clearing it is `Button::busy`, so it
  keeps keyboard focus and its Tab position. Follow the row style of Settings → Containers.
- **The request** is built with `ApiPath::api(&["hosts", <id>, "checkout-cache", "clear"])` and sent with
  `operations::send_unordered`, so a slow host never holds up preference saves or other hosts.
- **The outcome** is on the row: repositories cleared, busy ones skipped, and the number of failures with the first
  reason. Any failure makes the row a failure, whatever the other counts say. A refused or timed-out request shows its
  error there. Host names and text supplied by a host go through `HostText`. The outcome is exposed as a status to
  assistive technology.
- **State:** `SettingsDialog` owns the pending state and the outcomes. They survive switching Settings sections and are
  dropped by `configuration_replaced`, when Settings closes, and by a UI-session reset. A late reply then reaches no
  window. Rows and controls are keyed by host ID.
- **Closing and importing:** a `cache_clear_active` check stands beside `leftover_delete_active` (`settings/editing.rs`)
  in `finish_loop`, in `come_back` (`settings/transfer.rs`) and in `import_refusal`, where it has its own refusal text.
  `close_busy` leaves it out. It knows only the clears started in this opening of Settings.
- **Search:** Settings search indexes the card with static text.

## PR stack

Four PRs, bottom to top. The titles are proposals; `AGENTS.md`, "Conventional Commits", governs them. Each PR carries
its code, its tests, the spec edits its code makes necessary, and the changelog fragment `AGENTS.md`, "Changelog
fragments", asks for. Paths without a crate prefix under "Code" are inside the crate the PR names.

In every PR:

- New rule IDs come from `scripts/spec-for new-id`. Every new or changed rule names its tests in `enforced_by:`, or
  `review` where no test fits. Keep the existing entries that still hold.
- New comments cite the rule (`R-9D6XX`, `R-DGW4M`, `R-SPY06`) rather than restate when ready checkouts are discarded.

### PR 1: `fix: delete declined ready checkouts right after the launch`

Bookmark `plan/ready-checkout-and-cache-follow-ups/01-declined-checkouts`.

- **Code** (`crates/farhelm-supervisor/src`): `spare_take.rs`, `spare_checkouts.rs`. See "Declined ready checkouts".
- **Tests** in `launch.rs`:
  - `spare_take_deleted_branch_falls_back_to_real_clone` and `spare_take_files_in_the_way_fall_back_to_real_clone`
    expect a `:trash-` name instead of `:claimed-`.
  - A failed ready-checkout fetch trashes the claim.
  - A failed trash rename keeps the claim and the original outcome.
  - A failed first move trashes the claim when the destination is confirmed empty. An uncertain destination, or a later
    failed move, leaves it.
  - Concurrent launches of one repository, and a decline followed by a failed ordinary clone, both end with the worker
    having deleted the trashed copy.
  - A ready slot holding a plain file stays under its claimed name after the decline.
  - `spare_take_off_old_unknown_and_empty_decline` stays as it is. It pins that old Git leaves the slot untouched.
- **Comments:** the `spare_take.rs` module docs ("retain evidence", "The supervisor alone removes abandoned claimed
  trees"). The launch process now renames a declined or failed claim to trash; still only the supervisor deletes.
- **Spec:** `R-348NA` (declined copies), `R-AT4SS`, `R-9ZF76`, `R-N9JB5`, `R-2RM31`.
- **Changelog:** `releasing/changelog.d/spare-files-in-the-way.md` says the unused copy stays on disk until the host's
  supervisor starts again. Correct that if the fragment is still unreleased; otherwise add a fragment.

### PR 2: `fix: maintain the repository cache when a ready checkout fails`

Bookmark `plan/ready-checkout-and-cache-follow-ups/02-cache-maintenance`.

- **Code** (`crates/farhelm-supervisor/src`): `service/spare_builder.rs`, `launch.rs`. See "Cache maintenance after a
  failure".
- **Tests** in `service/spare_builder.rs` and `crates/farhelm/tests/spare_builder.rs`:
  - An unverifiable root, an occupied ready slot and a failed build each still run `gc --auto` and publish nothing.
  - No fallback runs after a cancellation or an exhausted deadline.
  - A repository without a cache is a quiet success.
- **Comments:** the docs of `clean_up_and_prepare`, `attempt` and `next` in `service/spare_builder.rs`, which say that a
  failed preparation ends the attempt.
- **Spec:** `R-3FFNQ`, `R-YVD31`, `R-MYDGV`, `R-YP1CQ`, `R-W6W7S`.
- **Review queue:** remove `review_feedback_queue/failed-preparation-skips-cache-cleanup.md` and its entry in
  `review_feedback_queue/INDEX.md`. This PR is its suggested fix.
- **Changelog:** a new `fixed` fragment.

### PR 3: `feat: clean up cached repositories daily and when switched off`

Bookmark `plan/ready-checkout-and-cache-follow-ups/03-daily-and-switch-off`.

- **Code:**
  - `crates/farhelm-supervisor/src`: `repo_cache.rs`, `spare_checkouts.rs`, `service/spare_builder.rs`,
    `service/core.rs`, `service/handlers.rs`, `service/request_modes.rs`. In `spare_builder.rs`, the two log texts that
    say evidence is kept "for startup" say "for a later cleanup".
  - `crates/farhelm-proto/src/lib.rs`.
  - `crates/farhelm-helm/src`: `client.rs`, `checkout_config.rs`, `lib.rs`, `rest_harness.rs`.
  - `crates/gui/farhelm-gui/src/settings/checkouts.rs`: `SPARE_HELP`, because this PR makes the current help false.
- **Tests:**
  - Sweep: each mode. A second `ClearAll` reports zero. Busy repositories and all claims are skipped. One failing
    repository does not stop the others. `DiscardReadyOnly` leaves an unselected cache generation in place. An owner
    folder that cannot be listed counts as a failure, and the other owners are still cleared.
  - Worker: the daily tick with a short period, skipping pending repositories. A request during a build cancels it
    without publishing and is served, and the owed cache-only pass still runs, for both scopes. The same holds for an
    entry whose clone has not finished, and a later create of that repository owes its own build again. A stopped worker
    answers with an error.
  - Wire: the round trip, the cap on `first_error`, `Unauthorized` on a session-scoped connection, and the conformance
    test in `service/request_modes.rs`.
  - Helm: `204` before any host answers; one stalled host does not delay another; re-enabling skips the send. For the
    clear route: `404`, `409` for every non-connected state, and `504` with no bell notice and with the activity guard
    held until the host answers, then dropped.
  - `crates/farhelm/tests/e2e/github_checkouts.rs`: switching off discards the ready checkout. A clear removes both
    copies and the next checkout works.
- **Comments:**
  - The `service/spare_builder.rs` module docs: attempts are no longer the worker's only job.
  - The `repo_cache.rs` module docs and the docs of `sweep`, which speak of a startup sweep only.
  - The list of routes in the `HOST_REPLY_BOUND` docs in `crates/farhelm-helm/src/sessions.rs` gains: "So is clearing a
    host's cached repositories, which carries on past the bound; a late failure reaches only the log." This edit also
    routes the helm's `sessions` module, whose INTERNALS no planning reviewer was given. Read it before the edit.
- **Spec:** `R-V7A8S` and `R-348NA` (daily sweep), `R-DGW4M`, `R-JC0B6`, `R-9D6XX`, `R-A4C2C`, `R-AM9XZ`, `R-FMJAG`, the
  new supervisor rule, `R-2RM31` (its callers), `R-47P4S`, `R-PVFKG`, `R-HAR01`, `R-RAZEW`, `R-Y79FZ`, `R-9QEWR`,
  `R-SPY06`, the new protocol rule with its `HISTORY.md` entry, `R-VX02Y`, the new route rule, `R-G5W07`, and the
  manifest edits of the `launches` and `service` modules.
- **Docs note:** revise `website/docs-notes.d/ready-checkout-limits.md`. The 30 days are now also checked daily, and
  turning the switch off discards promptly on connected hosts. Point the note at both `start-a-session.mdx` and
  `settings.md`.
- **Changelog:** a new `changed` fragment. If `releasing/changelog.d/spare-help-discard.md` is still unreleased, correct
  what it says about when a clone is deleted after the switch goes off.

### PR 4: `feat(gui): clear a host's cached repositories from Settings`

Bookmark `plan/ready-checkout-and-cache-follow-ups/04-clear-cache`.

- **Code** (`crates/gui/farhelm-gui/src`): `settings/checkouts.rs` (the card, and the help's clause about clearing),
  `settings.rs`, `settings/search.rs`, `settings/editing.rs` (what a closing save checks), `settings/transfer.rs` (the
  import refusals).
- **Tests:**
  - The button is busy, not disabled, while clearing: it keeps focus, ignores a second press and reports itself
    unavailable. A late reply takes no focus and overwrites no typed text.
  - The request uses the unordered lane. Outcomes show the counts, the skipped repositories and the first error, with
    host text escaped. Session-owned hosts are absent, and a host with an alias shows it.
  - Switching sections keeps a pending clear. An ordinary close does not wait, a finishing closing save keeps Settings
    open, and an import is refused while a clear is out. Settings closed during a clear and opened again shows an idle
    row, and the late reply changes nothing.
  - A focused host that disconnects or leaves the list keeps focus inside Settings. A host that drops during its own
    clear leaves the button busy and focused until the reply.
- **Comments:** the `settings/checkouts.rs` module docs (what the section holds), and the docs in `settings.rs`
  (`configuration_replaced`) and `settings/editing.rs` (`close_busy`) that list work which carries on by itself.
- **Spec:** `R-QRFJF`, the new Clear cache rule, the clauses about clearing in `R-V7A8S`, `R-9D6XX` and `R-A4C2C`,
  `R-NR1D5`, `R-56SP9`, `R-818J3`, `R-4EZSC`, the new Settings internal rule, `R-8X47Y`, and the `service` manifest's
  entry for the new Clear cache rule.
- **Goldens:** if a Settings → Checkouts scene changes, update `crates/gui/farhelm-gui/tests/goldens.txt` and the stubs
  in `src/goldens/settings.rs`, as `plans/AGENTS.md`, "Trivial fixes go in the work, not the report", describes.
- **Docs note:** add Clear cache to `website/docs-notes.d/ready-checkout-limits.md`, and: "It counts one extra copy per
  repository and host. There are two: the ready checkout in `.farhelm-spares` under the checkout folder, and the shared
  repository cache in `repo-cache` under the host's state folder, which stays whatever the switch says."
- **Review queue:** remove `review_feedback_queue/hidden-repository-cache-never-disclosed.md` and its entry in
  `review_feedback_queue/INDEX.md`. PR 3 and this PR fix everything in it except the docs page.
- **TODO:** this is the last code PR. Remove all three covered entries from `TODO.md`: "Delete declined ready checkouts
  in the background right after falling back", "Run the 30-day cached-clone cleanup periodically and disclose and manage
  the shared repository cache", and "Keep running shared repository cache maintenance when ready-checkout preparation
  fails". Nothing of them is retained.
- **Changelog:** a new `added` fragment.

## How to run it

### The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing the session's working directory (a `.git` file counts as well as a `.git` directory). Before anything else,
confirm that one of that checkout's remotes points at `scode/farhelm`; an SSH and an HTTPS URL are equivalent, with or
without `.git`. Never try an enclosing checkout when the nearest one fails the check. If it fails, stop before the
resume protocol, write nothing (the working log included), and say that the goal has to be started from a checkout of
the project.

Every project path in this file is relative to that checkout's root, called "the checkout the executing session runs in"
below.

### Working log and resuming

The working log is the plan's record, `plan/ready-checkout-and-cache-follow-ups`. After winning the claim, run
`cargo xtask records path plan/ready-checkout-and-cache-follow-ups` from the checkout root. The log is `log.md` in the
directory it prints, and `notes/` beside it holds what an earlier holder left for you. `plans/.agents/outside-files.md`
governs the record: when it is pushed, who may write it, and what a failure of the tool means. Never keep a log anywhere
else.

Right after the checkout check and the claim, invoke the `agent-resumeable` skill with that `log.md`'s absolute path as
the tool printed it.

- If the log exists, read all of it and resume where the last session stopped. Check it against reality first: the
  version-control state, the plan's open PRs and the plan file's `## Decisions`. GitHub is authoritative for what was
  pushed. Do the resume check in `plans/.agents/executing.md`, "Executing one plan", step 7. Never start over.
- If it does not exist, this is a fresh start, and the skill creates it.

### Execution mode

This plan runs in no-workhorse mode, by the maintainer's explicit choice.

- Never send a unit of your own decomposition to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active when the
  run starts, this file is the maintainer's express instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they are likely to finish the work sooner
  without costing quality. That is your judgment. Agents that might conflict can work in separate worktrees or jj
  workspaces, placed per `AGENTS.md`, "Agent scratch space", whose results you merge back. You own the stack and every
  PR.
- Launch a sub-agent natively, with model and effort set explicitly where the harness allows. When the needed model is
  not available natively, use `scode-harness-shellout`.

These are required by the repository's process and exempt from the rules above. None is routed through galaxy-brain
(`plans/AGENTS.md`, "Sub-agents this file requires"):

- the resume check;
- the cold read of a Blocked question, and the cold read of the report;
- the spec-compliance review, on your own model, one reviewer per shard;
- the final user-facing text review, on the model `.agents/user-facing-text-review.md` fixes, never another.

The review gate runs on the model it demands below, and scope reassessment runs on your own model and effort. Both exist
to be independent of the author.

### Resource watchdog

Right after the resume protocol and before the first delegation or slow build, start the watchdog and keep it running
for the whole run. This is mandatory: a full disk or an out-of-memory kill ends an unattended run with no signal beyond
a dead process.

**The script** is `scripts/watchdog`, the Deno script bundled with the `scode-build-goal` skill. Find the installed
skill through your harness, resolve symlinks with `realpath`, and use that file. Its module docs describe each
subcommand. Write no watchdog of your own.

**The status file** is `farhelm-plan-ready-checkout-and-cache-follow-ups-watchdog.json` in the parent directory of the
executing checkout, derived as the `scode-build-goal` skill's "Placing the files" section derives it. It is never in the
record's directory.

**What it watches.** Pass each of these to `sample` as `--path`: the root of the executing checkout, the home directory,
the system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
build directory you later create on another filesystem (restart the sampler with it added). The interval is 60 seconds.
Keep the script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, for one smaller
than 20 GiB), or under 10% free while also under 20 GiB; memory, any cgroup limit included, under 10% available while
also under 4 GiB. It reports a shortage once, again each time it loses another quarter, and once when it recovers.

**Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout of 30 minutes.
Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
status file is two intervals old, which catches a sampler that hangs without exiting. Whenever either is re-armed or
restarted, stop the other and arm both again, observer first, then run `check`. An expiry notice is routine. A monitor
exit is a monitoring failure.

**Codex.** Arm `watchdog observe --status <file> --exit-on-event` first, then the sampler with the same arguments as in
Claude Code, as two separate runs through `skillette-codex-wake-on-exit` (load the `skillette` skill and follow that
entry). Then run `check` and keep working. The observer goes first because it relays only events recorded after it
started. The sampler never exits on purpose, so its run wakes you only if it dies. The observer exits with status 10,
printing the event, on the first event after it started or on a heartbeat going stale. On that callback, acknowledge it
and arm a fresh observer. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that
run's `stdout.log`, and arm a new sampler. Then run `check` and act. Stop only your own runs, through their handles. The
wake-up arrives when the current turn ends, and only in an interactive session with a connected client; a `codex exec`
session uses the fallback.

**Fallback.** When the harness has neither mechanism, or it fails verification, say so in the log, run the sampler as a
plain background process, and rely on `check` before launches and at natural boundaries. Do not poll the status file on
a timer, do not lengthen the interval to save model turns, and do not count a process-exit notification as delivering
alerts from a sampler that is still running. Without `deno` there is no watchdog at all, which counts as a dead monitor.

**Verification.** In each session, before starting the real monitors, prove the mechanism on throwaway status files in
your scratch directory with `--interval 5`, run the same way as the real ones:

- a sampler with `--synthetic-alert` delivers an `ALERT`;
- a sampler killed through the `pid` in its status file is reported as an exit;
- a sampler with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two intervals of
  the sample it missed.

Stop the throwaway runs afterwards.

**Acting on it.**

- A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) is an instruction to act. Launch nothing new,
  remove finished worktrees and build caches this run owns, wait for or kill the process of yours most likely
  responsible, and resume launches only once `check` passes. When nothing this run owns can free enough, record the
  shortage in the log as a blocker; launches stay paused. A disk alert that cannot be cleared gives the claim back, per
  the paragraphs after step 12 in `plans/.agents/executing.md`, "Executing one plan".
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
  pauses new launches until monitoring is restored and `check` passes. Restart a dead or hung sampler, after stopping
  the hung one, so that two never write the same status file. A sampler that dies again before writing a sample, or a
  source that stays unreadable after a restart, is logged as a blocker and not retried before the next natural boundary.
- `RECOVERED` and `FRESH` need nothing beyond a `check`.
- Run `watchdog check --status <file>` before every new workload launch and at natural boundaries: a sub-agent
  returning, a PR finished, a handoff.

**Lifecycle.** Record in the log the monitor handles, the status and watched paths, the delivery mechanism, and the
watchdog's running state in every handoff note. If the status file's heartbeat is still fresh when a session starts, an
earlier session's monitors are still running: stop them through the logged handles where that works, and otherwise kill
the `pid` the status file names, before starting your own. Ignore callbacks from runs you did not arm. A resumed session
runs `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop your
monitors when the plan closes.

### PR discipline

- Use the `jjstack` skill to build a linear stack of reviewable PRs. Bookmarks are
  `plan/ready-checkout-and-cache-follow-ups/<nn>-<short-name>`.
- The base is what `plans/.agents/executing.md`, "Executing one plan", step 6, sets up: `main@origin`, or this plan's
  own open PRs on a resume, never another plan's. Stay on it. Never rebase onto `main@origin` between PRs or before
  delivery; the landing monitor does the one careful rebase. If `main` moves in a way that affects the stack, note it
  for the report.
- Every PR is a draft. Never mark one ready and never merge one.
- Correct a PR by restructuring it, not by stacking a correction on top. This holds for all of this plan's open PRs,
  including ones an earlier run built. Code added in one PR and deleted in a later one means the stack has the wrong
  shape.
- Before every push of a plan bookmark, follow step 9 of the same section. It confirms that the claim is still yours and
  pushes the records first.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. This plan does not change the custom-agent contract,
  so the one exception to that rule does not apply.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Fragments follow "Changelog fragments"
  there. Checks follow "Tests and validation" there and the files it names. Follow them as they stand when you run.
- Slow builds and tests run where the maintainer's settings say, per step 8 and `plans/.agents/outside-files.md`, "The
  maintainer's settings".
- Fold a small, obvious fix you notice into the owning PR, per `plans/AGENTS.md`, "Trivial fixes go in the work, not the
  report".

### Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent on `opus` at `high` effort. This is
an explicit demand for that model and effort, not a unit you may choose a model for. Launch it natively or through
`scode-harness-shellout`. It starts with none of your conversation. Give it this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt also names the root of the checkout, the commit range or bookmark to review, this goal file with its
`## Decisions`, and the file the findings go to. For test changes it carries the full text of
`.agents/test-authoring.md`, as `AGENTS.md`, "Tests and validation", requires.

Address what it finds before moving on. Finish this gate before launching the PR's spec-compliance review, so that code
fixes do not invalidate it.

### Scope reassessment

Before implementing a substantial departure from the outline, have it reviewed by a fresh-context agent at your own
model and effort. Give it the TODO entries, the maintainer's decisions, the outline, the current diff and the proposed
departure: what changed, why it is necessary, and which simpler alternative you ruled out. The charter, in full:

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

- A new parser, registry, recovery protocol or compatibility layer can signal such a departure. So can a new mechanism
  that does the job of an existing one, or a generalization the outline did not plan. These are examples, not a
  blacklist. In this plan, watch for a second worker or timer, a second cleanup path beside the sweep, and state kept
  outside the Settings dialog.
- A close reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within
  the agreed scope. Decide it after the reassessment and log it as a DECISION.
- Repeated corrective reviews of the same component also call for reassessing whether it is needed, before another
  repair round.
- Reuse an existing review or checkpoint that can answer the question. Do not schedule periodic reviews or review every
  helper.
- Give sub-agents bounded units within the outline. An unapproved new mechanism is outside their task: they leave that
  part unimplemented and report the dependency, with checks and incomplete work stated honestly.

A reassessment cannot authorize weaker behavior or a larger scope. "When nobody can answer" governs those.

### Decisions you make

Log each major design decision in the working log when you make it, under a scannable `DECISION` label, with the
alternatives you considered, above all when it could reasonably have gone the other way. The maintainer revisits these
later, so an unlogged decision is a hidden one.

### When nobody can answer

Nobody watches this conversation, so a question asked in it stalls the plan. Never ask the maintainer anything there: no
direct question, no harness question tool, no approval or plan-mode prompt, no "should I also ...?", no menu of next
steps, no offer of optional work, and no turn that ends waiting for a confirmation. That holds whatever a skill or a
harness default suggests. Every fork goes one of two ways:

- **It is yours to decide.** Routine implementation forks within the agreed scope are. Take the option that best fits
  this plan, its `## Decisions` and the specs, log it as a DECISION and carry on. Drop planner-invented machinery that
  turns out to be unnecessary when the requested behavior and the repository's constraints still hold.
- **It is a block.** A material scope expansion, a weakened guarantee, an omitted required behavior, or a rule change
  that needs the maintainer and is not covered below, cannot be authorized by a review finding or a log entry. First
  finish the independent work that is still authorized. Then block per `plans/.agents/executing.md`, "Executing one
  plan", step 10.

One fallback is agreed in advance, by the TODO entry itself: if telling hosts right away about the switch going off
proves complex, it must not hold up the daily sweep and accurate help. Deliver those with help text that matches what
was built, log the DECISION, and state the missing part in the report. The spec edits then say only what the code does.

Things the maintainer should know, optional ideas and genuine follow-ups go into the report as statements. They are
never a reason to stop, ask or block.

A `## Decisions` entry in this file, once there is one, is part of the goal and wins over anything here that it
contradicts.

### Before delivery

When every PR has passed its gate, `plans/.agents/executing.md`, "Executing one plan", step 11, says what comes next, in
order: the whole-stack spec-compliance review, the one user-facing text review (this stack changes in-app wording, so it
applies), and the report with its cold read.

### Done criterion

The goal is achieved when every PR in the stack exists as an open draft and has passed its review gate, the stack
together meets the acceptance criteria, and the latest `## Decisions` entry, if there is one, is satisfied. Merging is
not part of it. Delivering the report is your closing step as the executor, not part of the goal.

## Spec compliance

Five reviewers checked the drafted plan against the spec tree, in two passes. All five finished their coverage, and none
found a change that needs the maintainer.

During execution, the spec-compliance review runs as `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
say. All four PRs edit spec files, so each gets it. `.agents/spec-compliance-review.md`, "Repeating a review", decides
whether a fix needs another pass. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment or unaffected runtime checks.

A rule change that is not listed under `### Must change` and that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block. Any other unlisted rule change is an
ordinary co-change in the PR that needs it.

### Must change

Every entry is an explicit step in the PR it names. **Routine** means the edit follows directly from the TODO entries
and the settled behavior. The maintainer authorized these updates as a whole and confirmed no rule's wording separately,
so local wording corrections that keep the meaning are fine. **Maintainer-confirmed layout** marks an edit that records
the layout the maintainer agreed; its wording is still the planner's. No entry changes a security rule, a cross-cutting
principle or an approval condition.

Where a detail section is not mentioned, it stays as it is. "No detail text" means the rule's section holds only its
heading and `enforced_by`.

#### `CONTRACT/checkouts.md`

**`R-V7A8S`** (PR 3; the clauses about clearing in PR 4). Routine.

- Current summary: "On the ordinary clone path, the clone stage refreshes a per-host repository cache under the
  supervisor's state directory, then clones from GitHub using it; caches unused over 30 days go at startup."
- New summary, PR 3: "On the ordinary clone path, the clone stage refreshes a per-host repository cache under the
  supervisor's state directory, then clones from GitHub using it; caches unused over 30 days go at startup and in a
  roughly daily sweep."
- New summary, PR 4: the same, ending "at startup and in a roughly daily sweep, and a host's caches can be cleared from
  Settings."
- Current last sentence of the detail: "It is removed at supervisor startup after more than 30 days without a successful
  checkout."
- New last sentence, PR 3: "It is removed after more than 30 days without a successful checkout, at supervisor startup
  and by a roughly daily sweep on the host that skips busy repositories."
- New last sentence, PR 4: the same, ending "that skips busy repositories, and it can be cleared per host from Settings
  → Checkouts."

**`R-348NA`** (PR 1; the daily sweep in PR 3). Routine.

- Current summary: "Startup removes leftover building and claimed spare directories except claims in a live clone stage;
  spares are evicted with their caches after more than 30 days unused." No detail text.
- New summary, PR 1: "A spare that a launch claims and then declines, or fails to use before moving anything, is renamed
  to private trash before the launch goes on, so background cleanup deletes it, normally right after the launch; startup
  removes remaining building, trash and claimed spare directories except claims in a live clone stage; spares are
  evicted with their caches after more than 30 days unused."
- New summary, PR 3: the same, ending "after more than 30 days unused, at startup and in a roughly daily sweep."
- New detail, PR 1: "This covers the declines of R-KTMR7 and R-303V6 and a failed spare fetch (R-VVXAA). Git too old for
  a take (R-SKGAD) declines before claiming, so the spare stays ready. When the launch's background attempt was merged
  into an earlier one (R-EXM5Q), the copy goes with the repository's next cleanup. The rename is best effort: if it
  fails, the launch is interrupted, the claimed object is not a folder, or the destination is uncertain after a failed
  first move, the claim is left for startup."
- Added at the end of the detail, PR 3: "The daily sweep skips busy repositories and every claim."

**`R-AT4SS`** (PR 1). Routine. The accepted gap is unchanged.

- Current detail: "a launch can take a replaced spare as its own, and startup cleanup then deletes what the launch left
  behind."
- New detail: "a launch can take a replaced spare as its own, and a later cleanup then deletes what the launch left
  behind."

**`R-DGW4M`** (PR 3). Routine.

- Current summary: "Accepted creates and their retries keep their frozen spare and root choices."
- New summary: "Accepted creates and their retries keep their frozen spare and root choices, except that turning spares
  off, or clearing the host's cached repositories, cancels a spare build they still owe there."
- Current detail: "The frozen choices are the spare switch and the checkout root, whatever the current setting."
- New detail: "The frozen choices are the spare switch and the checkout root, whatever the current setting. A cancelled
  build leaves only cache maintenance (R-SPY06); the launch's own choice to take a ready spare stays, and the
  repository's next create owes its own build."

**`R-JC0B6`** (PR 3). Routine.

- Current detail: "Later configuration changes do not affect the create."
- New detail: "Later configuration changes do not change the create's own choices; R-DGW4M has their one effect, on the
  spare build it still owes."

**`R-3FFNQ`** (PR 2). Routine.

- Current summary: "When a spare is needed, the background attempt's cache refresh consolidates accumulated packs before
  cloning, otherwise it only consolidates the cache; that cleanup runs under the cache lock, so a later launch of that
  repository can wait for it (known gap)."
- New summary: "When a spare is needed, the background attempt's cache refresh consolidates accumulated packs before
  cloning; when none is needed, or preparing or building it fails (other than by cancellation or an exhausted deadline),
  the attempt only consolidates the cache; that cleanup runs under the cache lock, so a later launch of that repository
  can wait for it (known gap)."

**`R-YVD31`** (PR 2). Routine.

- Current summary: "A background attempt's failure is logged; a failed build leaves no spare, so a later launch clones
  normally."
- New summary: "A background attempt's failure is logged; a failed build leaves no spare, so a later launch clones
  normally, and after a failed preparation or build the attempt still maintains the repository cache unless it was
  cancelled or ran out of time."

**`R-9D6XX`** (PR 3; one clause in PR 4). Routine.

- Current summary: "Turning spares off affects future creates: each repository's spare is discarded after its next clone
  stage on that host; a create at another root discards the old root's spare first. When such a cleanup fails, the spare
  stays recorded for a later one."
- New summary: "Turning spares off affects future creates and asks the hosts connected at that moment, best effort, to
  discard their unused spares and stop spare builds; otherwise each repository's spare is discarded after its next clone
  stage on that host. A create at another root discards the old root's spare first. When such a cleanup fails, the spare
  stays recorded for a later one."
- Current detail: "The switch is the global Keep-a-checkout-ready switch. The background attempt discards the spare
  instead of building one."
- New detail: "The switch is the global Keep-a-checkout-ready switch. While it is off, the background attempt discards
  the spare instead of building one. A repository that is busy when its host is told is skipped, a host that could not
  be told is not told later, and a configuration import that turns the switch off tells no host. Those spares go after
  the repository's next clone stage on that host, or once unused for 30 days. For that reason a failed notification is
  only logged and never fails the save, an exception to R-0GZCQ."
- PR 4 changes "or once unused for 30 days" to "once unused for 30 days, or with **Clear cache**".

**`R-QRFJF`** (PR 4). Routine; maintainer-confirmed layout.

- Current summary: "Settings' Checkouts section holds the saved **Default checkout folder**, a monospace multi-line
  post-clone command, and the default-on **Keep a checkout ready for faster launches** switch."
- New summary: "Settings' Checkouts section holds the saved **Default checkout folder**, a monospace multi-line
  post-clone command, the default-on **Keep a checkout ready for faster launches** switch, and **Cached repositories**,
  which clears a host's cached copies."
- Current detail: "The post-clone command field sits below the folder, with the switch (R-EPYQH)."
- New detail: "The post-clone command field sits below the folder, then the switch (R-EPYQH), then **Cached
  repositories**."

**`R-A4C2C`** (PR 3; the clause about clearing in PR 4). Routine; maintainer-confirmed layout.

- Current summary: "The ready-checkout switch's help explains its costs and caveats (disk, promptless preparation, file
  times, hooks, discard) and links the full caveats."
- New summary: "The ready-checkout switch's help names both cached copies Farhelm keeps, explains the switch's costs and
  caveats (disk, promptless preparation, file times, hooks, discard), and links the full caveats."
- Current detail: "The help explains one extra checkout's disk space per repository and host, promptless login-shell
  preparation, earlier file times and Git hooks and filters, and that after turning it off each repository's cached
  clone is discarded after that repository's next checkout on the host or after 30 days unused. It links the full
  earlier-clone caveats (R-DJZYG, R-N2WX2)."
- New detail, PR 3: "The help names the ready checkout in `.farhelm-spares` under the checkout folder, one extra
  checkout's disk space per repository and host, which the switch controls, and the shared repository cache in
  `repo-cache` under the host's state folder, which ordinary clones keep whatever the switch says. It explains
  promptless login-shell preparation, earlier file times, and Git hooks and filters. It says that turning the switch off
  discards ready checkouts on connected hosts right away and elsewhere after that repository's next checkout, and that
  both copies go after 30 days unused. It links the full earlier-clone caveats (R-DJZYG, R-N2WX2)."
- PR 4 changes "and that both copies go after 30 days unused" to "that both copies go after 30 days unused, and that a
  host's copies can be cleared below".

**New rule**, under Checkout settings (PR 4). Routine; maintainer-confirmed layout. No current rule.

- Summary: "**Cached repositories** in Settings → Checkouts lists every host except session-owned ones, each with a
  one-click **Clear cache** that removes that host's repository caches and unused ready checkouts, never working
  checkouts, Trash, busy repositories or copies a launch has claimed, and reports the outcome on the host's row while
  Settings stays open."
- Detail: "There is no confirmation, since the copies are Farhelm's own and can be downloaded again. It clears both
  copies also while the ready-checkout switch is on. It cancels spare builds that are running or still owed to a launch
  (R-DGW4M), so a checkout being cloned at that moment gets no ready copy; the repository's next checkout prepares one
  again. Copies an interrupted launch left claimed stay until the host's supervisor next starts (R-348NA). R-B9MTB has
  the accepted gap for old checkouts made inside a ready-checkout folder. The list does not measure sizes. The button is
  unavailable while the host is not connected, unless a clear is still out. The outcome gives the repositories cleared,
  the busy ones skipped, and the number of failures with the first reason; a refused or timed-out request shows its
  error there (R-0GZCQ, R-07RYQ). Closing Settings does not stop a clear, but drops its outcome, an exception to
  R-0GZCQ: what could not be removed is in the host's log, and clearing again is harmless and reports what is still
  left."

#### `CONTRACT/settings-and-preferences.md`

**`R-NR1D5`** (PR 4). Routine. The parts not quoted stay.

- Current summary, in part: "Test, Clear or Delete, or a configuration export or import inspection".
- New summary, in part: "Test, Clear (a host's **Clear cache** aside) or Delete, or a configuration export or import
  inspection".
- Current detail, in part: "Recipe builds and deletes, leftover cleanup, Create SSH key and turning on lingering for a
  container host (R-8A4M7) carry on by themselves and do not hold it."
- New detail, in part: "Recipe builds and deletes, leftover cleanup, clearing a host's cached repositories, Create SSH
  key and turning on lingering for a container host (R-8A4M7) carry on by themselves and do not hold it."

**`R-56SP9`** (PR 4). Routine.

- Current summary: "If a dialog or menu opened from Settings, an unanswered Tensorlake key question, or an inline Delete
  confirmation or pending Delete in the Tensorlake or Containers leftover lists, is active when closing saves finish,
  Settings stays open (a form's own footer Delete confirmation is not one: R-T2QB1)."
- New summary: "If a dialog or menu opened from Settings, an unanswered Tensorlake key question, an inline Delete
  confirmation or pending Delete in the Tensorlake or Containers leftover lists, or a **Clear cache** started since
  Settings opened and still running, is active when closing saves finish, Settings stays open (a form's own footer
  Delete confirmation is not one: R-T2QB1)."
- Current detail: "An unanswered Tensorlake key question, an open inline Delete confirmation or a pending leftover
  Delete in the Tensorlake or Containers leftover lists keeps Settings open when a closing save finishes so that no
  question is dismissed unanswered and any in-dialog failure stays visible; ordinary Escape or Close still does not wait
  for leftover cleanup (R-NR1D5). The user closes Settings again after finishing with the newer action."
- New detail: "An unanswered Tensorlake key question, an open inline Delete confirmation or a pending leftover Delete in
  the Tensorlake or Containers leftover lists, or a **Clear cache** started since Settings opened and still running,
  keeps Settings open when a closing save finishes so that no question is dismissed unanswered and any in-dialog failure
  stays visible; ordinary Escape or Close still does not wait for leftover cleanup or a **Clear cache** (R-NR1D5). The
  user closes Settings again after finishing with the newer action."

**`R-818J3`** (PR 4). Routine. The parts not quoted stay.

- Current summary, in part: "a leftover list's Delete question or Delete, an unanswered Tensorlake key question,".
- New summary, in part: "a leftover list's Delete question or Delete, a **Clear cache** started since Settings opened
  and still running, an unanswered Tensorlake key question,".
- Current detail, first place: "An unanswered Tensorlake key question, an inline Delete question open in the Containers
  or Tensorlake leftover list, or a Delete it started that is still out, refuses them too, since the import drops those
  pages and would dismiss the question unanswered (R-2805S, R-56SP9)."
- New detail, first place: "An unanswered Tensorlake key question, an inline Delete question open in the Containers or
  Tensorlake leftover list, a Delete it started that is still out, or a **Clear cache** started since Settings opened
  that is still running, refuses them too, since the import drops those pages and would dismiss the question unanswered
  or lose the outcome (R-2805S, R-56SP9)."
- Current detail, second place: "a Tensorlake key question is unanswered, or a leftover list has an inline Delete
  question open or a Delete still out, nothing is imported".
- New detail, second place: "a Tensorlake key question is unanswered, a leftover list has an inline Delete question open
  or a Delete still out, or such a **Clear cache** is running, nothing is imported".

#### `CONTRACT/environments-sandbox-sessions.md`

**`R-AM9XZ`** (PR 3). Routine. `R-655AB` only points here and stays.

- Current detail, first place: "an unanswered checkout Trash delete or an approval pending for an agent on this host
  prevents auto-suspend."
- New detail, first place: "an unanswered checkout Trash delete, an unanswered clearing of the host's cached
  repositories or an approval pending for an agent on this host prevents auto-suspend."
- Current detail, second place: "A checkout Trash delete counts until the host answers or the request fails."
- New detail, second place: "A checkout Trash delete, or clearing the host's cached repositories, counts until the host
  answers or the request fails. The discard sent when ready checkouts are turned off does not count."

#### `crates/gui/farhelm-gui/src/store/CONTRACT.md`

**`R-8X47Y`** (PR 4). Routine. The detail already says that the caller decides, and the Containers leftover Delete
already draws itself busy.

- Current summary: "Keyless writes go through the store's keyless send: nothing draws them busy and no refusal is
  recorded, with the same refusal wording."
- New summary: "Keyless writes go through the store's keyless send: the store draws nothing busy for them and records no
  refusal (the caller may do both), with the same refusal wording."

#### `crates/gui/farhelm-gui/src/settings/INTERNALS.md`

**`R-4EZSC`** (PR 4). Routine. The parts not quoted stay.

- Current summary, in part: "(except a recipe's, R-NR1D5)".
- New summary, in part: "(except a recipe's Delete and clearing a host's cached repositories, R-NR1D5)".
- Current detail, in part: "A recipe's Delete is the exception: it carries on by itself and holds no close (R-NR1D5)."
- New detail, in part: "A recipe's Delete and clearing a host's cached repositories are the exceptions: they carry on by
  themselves and hold no close (R-NR1D5)."

**New rule**, under Checkouts and agent trust (PR 4). Routine. No current rule.

- Summary: "Clears of a host's cached repositories run independently of ordered preference and host saves, hold their
  button busy, keep pending state and outcomes across section switches, and are forgotten when Settings closes or on a
  configuration import or UI-session reset."
- Detail: "They are keyless sends on the unordered lane, for which the operation store keeps neither a busy state nor a
  refusal (R-8X47Y), so the dialog keeps both. Rows key their controls by host ID (R-SAMRN, R-ZQ9X6). The button is busy
  rather than disabled while clearing (R-7P3DR). An ordinary close does not wait (R-NR1D5), a finishing closing save
  keeps Settings open (R-56SP9), and an import is refused meanwhile (R-818J3, R-YBFYG)."

#### `crates/farhelm-supervisor/src/checkouts/CONTRACT.md`

**`R-9ZF76`** (PR 1). Routine. The rest of the detail stays.

- Current start of the detail: "Beyond R-VVXAA: a refusal before the move leaves the claim for supervisor cleanup and
  clones into the still-empty allocation."
- New start of the detail: "Beyond R-VVXAA: when a refusal or failure comes after the claim was opened and before
  anything moved, the shim renames the claim, best effort, to a private trash name in the same namespace. A failed first
  move counts while the destination is still known to be empty (R-R11AS). Runtime cleanup deletes the copy, normally
  after this launch's clone stage, or with the repository's next cleanup when the launch's attempt coalesced into an
  earlier one (R-EXM5Q). A claim that couldn't be opened or renamed stays for startup. A refusal then clones into the
  still-empty allocation."

**`R-FMJAG`** (PR 3). Routine.

- Current last sentence of the detail: "Failures are logged where they happen, and startup finishes sweeping the other
  repositories and reports any incomplete cleanup."
- New last sentence: "Failures are logged where they happen, and every sweep (startup, daily, switch-off discard and an
  explicit clear) finishes the other repositories and reports incomplete cleanup; a requested sweep's reply gives the
  number of failures and the first failure's text, cut to a limit."

**New rule** (PR 3). Routine. No current rule.

- Summary: "`ClearCheckoutCaches` is full-authority only and runs on the supervisor's own spare worker, which first
  cancels running and owed spare builds, skips busy repositories, leaves every claim for startup, keeps `.lock` files
  (R-WJ7CX), and answers once the sweep is done."
- Detail: "A session-scoped connection is refused `Unauthorized` (R-37AVQ, R-SJNQK). The request leaves the connection
  reader before waiting (R-N7GHQ), and a client that goes away loses only the reply (R-S6GA7). `ReadyCheckoutsOnly`
  leaves the repository caches in place; `All` removes both. A repository counts as cleared only when content was
  removed, so a repeated clear reports none, and it counts as a failure too when another part of it could not be
  removed. A folder of the cache that can't be listed counts as one failure, so a clear that could not look everywhere
  never reads as a complete one."

#### `crates/farhelm-supervisor/src/checkouts/INTERNALS.md`

**`R-N9JB5`** (PR 1). Routine.

- Current summary: "A take renames whatever occupies the ready slot into its claim without reading the recovery record;
  startup removes claims left after the clone stage."
- New summary: "A take renames whatever occupies the ready slot into its claim without reading the recovery record; a
  take that ends before moving anything renames an opened claim to private trash for runtime cleanup, and startup
  removes claims still left after the clone stage."
- Current detail: "Beyond R-348NA: both follow from anything inside `.farhelm-spares` that Farhelm did not put there
  being out of band."
- New detail: "Beyond R-348NA: taking whatever occupies the slot and removing leftover claims both follow from anything
  inside `.farhelm-spares` that Farhelm did not put there being out of band."

**`R-2RM31`** (PR 1; the list of callers in PR 3). Routine. The summary stays.

- Current detail: "Beyond R-348NA: runtime discard removes verified ready, building and trash objects (before building
  at a new root) through the same confined remover and namespace barrier."
- New detail, PR 1: "Beyond R-348NA: runtime discard removes verified ready objects its policy no longer keeps, and
  building and trash objects, through the same confined remover and namespace barrier. It leaves every claimed name for
  startup."
- New detail, PR 3: the same, starting "Beyond R-348NA: runtime discard (after a launch, daily, on switch-off and on an
  explicit clear) removes".

**`R-MYDGV`** (PR 2). Routine. The paragraphs on folders that can't be removed, the maintainer-confirmed known gap
included, stay as they are.

- Current summary: "Missing ready content alone never lets the record forget a location that still has a claim; a
  cleanup failure keeps the record (exception: R-9D0NT) and does not by itself end the background attempt."
- New summary: "Missing ready content alone never lets the record forget a location that still has a claim; a cleanup
  failure keeps the record (exception: R-9D0NT), and neither it nor a failed preparation ends the background attempt
  before cache maintenance."
- Current second sentence of the detail: "Preparation makes its own checks of the current root; when it refuses, the
  attempt ends without consolidating the cache."
- New second sentence: "Preparation makes its own checks of the current root; when it refuses, or the root cannot be
  verified, the failure is logged and the attempt only consolidates the cache (R-YP1CQ)."

**`R-YP1CQ`** (PR 2). Routine. The detail keeps the command and the statement that this work never marks the cache as
used.

- Current summary: "With spares off or a spare already ready, an attempt only runs `gc --auto` on the cache; the two
  modes are exclusive."
- New summary: "With spares off, a spare already ready, or a failed preparation, an attempt only runs `gc --auto` on the
  cache; after a failed build it runs that once in the time left, unless cancelled, and publishes nothing."
- Added to the detail: "A fallback pass never authorizes publishing the failed building folder. A repository with no
  cache on disk has nothing to consolidate, which is success."

**`R-W6W7S`** (PR 2). Routine.

- Current last sentence of the detail: "When no spare is needed, the attempt only consolidates the cache (R-YP1CQ)."
- New last sentence: "When no spare is needed, or preparing or building one fails, the attempt consolidates the cache on
  its own (R-YP1CQ)."

**`R-47P4S`** (PR 3). Routine.

- Current summary: "Startup sweeps `<state_dir>/repo-cache/` on a blocking worker, trying each permanent lock without
  waiting and skipping caches still in use."
- New summary: "Startup, and the single spare worker daily and on request, sweep `<state_dir>/repo-cache/` off the async
  runtime, trying each permanent lock without waiting and skipping caches still in use."
- Current detail: "A cache still in use belongs to a shim that survived a supervisor restart."
- New detail: "At startup, a cache still in use belongs to a shim that survived a supervisor restart. At runtime it can
  also belong to a live clone. The daily sweep runs between attempts, about 24 hours after startup or the last daily
  sweep, counting only the time the machine is awake, and also skips repositories with a pending attempt."
- The rule's title, "The startup cache sweep", becomes too narrow. Widen it.

**`R-PVFKG`** (PR 3). Routine.

- Current summary: "Under the lock the sweep removes unselected generations, staged selector leftovers and legacy trash,
  identified by exact private names with canonical UUIDs."
- New summary: "Under the lock the sweep, except a switch-off discard, removes unselected generations, staged selector
  leftovers and legacy trash, identified by exact private names with canonical UUIDs."
- Added at the end of the detail: "A switch-off discard touches only ready checkouts and their recovery record."

**`R-HAR01`** (PR 3). Routine.

- Current detail, in part: "a busy cache keeps and logs its ownership evidence for startup instead of adding another
  owed attempt."
- New detail, in part: "a busy cache keeps and logs its ownership evidence for a later cleanup instead of adding another
  owed attempt."

**`R-RAZEW`** (PR 3). Routine.

- Current summary: "Spare cleanup runs under the sweep's nonblocking repository lock, skips held locks, and evicts ready
  spares on the caches' 30-day observation."
- New summary: "Spare cleanup runs under the sweep's nonblocking repository lock and skips held locks; startup and daily
  sweeps evict ready spares on the caches' 30-day observation, while a switch-off discard and an explicit clear evict
  them all."

**`R-Y79FZ`** (PR 3). Routine.

- Current summary: "Evicting a cache unused for more than 30 days clears and syncs its selector first, and moves a
  legacy cache out of its slot before deleting it."
- New summary: "Evicting a cache, whether unused for more than 30 days or cleared on request, clears and syncs its
  selector first, and moves a legacy cache out of its slot before deleting it."

**`R-9QEWR`** (PR 3). Routine.

- Current summary: "With spares off, cleanup waits for the same clone-stage evidence before taking the cache lock."
- New summary: "With spares off, a launch's own cleanup waits for the same clone-stage evidence before taking the cache
  lock; the discard sent when the switch goes off waits for no launch and skips busy repositories."
- Current detail: "Beyond R-9D6XX: the cleanup discards the repository's spares."
- New detail: "Beyond R-9D6XX: the cleanup discards the repository's spares. A repository skipped as busy is cleaned up
  by its launch's own attempt if this supervisor registered one; otherwise its spare goes with R-9D6XX's later
  discards."

**`R-SPY06`** (PR 3). Routine.

- Current last clause of the summary: "turning spares off or changing the checkout root invalidates either phase."
- New last clause: "turning spares off, changing the checkout root or a cache-clear request invalidates either phase."
- Current detail: "Beyond R-EXM5Q: a pending gate here is the pending clone gate and token."
- New detail: "Beyond R-EXM5Q: a pending gate here is the pending clone gate and token. A `ClearCheckoutCaches` request
  of either scope also invalidates every entry: it turns the entry into cache-only work with a new token, which cancels
  a running attempt without publishing and keeps the consolidation its launch is owed (R-PY7ND)."

#### `crates/farhelm-proto/CONTRACT.md`

**New rule** (PR 3). Routine. No current rule.

- Summary: "`ClearCheckoutCaches` names a closed scope (`ready_checkouts_only` or `all`), is accepted from
  full-authority connections only (R-SJNQK), and is answered after the sweep by `CheckoutCachesCleared` with the number
  of repositories cleared, the number skipped as busy, the number of failures, and the first failure's text cut to a
  limit."
- Detail: "The scope and result types are defined once here and shared by supervisor, helm and GUI (R-5MTN3). The limit
  keeps the reply far below `MAX_FRAME_LEN` (R-069ZK), and the helm applies it again to what a host sends (R-BN9KY)."

**History** (PR 3). Routine. `spec-lore/crates/farhelm-proto/HISTORY.md` gains a protocol entry like those of the
earlier versions, with the number PR 3 takes.

#### `crates/farhelm-helm/src/launches/CONTRACT.md`

**`R-VX02Y`** (PR 3). Routine.

- Current summary: "`GET`/`PUT /api/checkout-spare` exposes only an explicit `enabled` boolean through the protected
  owned-mutation router; writes announce invalidation and keep the path-preview revision." No detail text.
- New summary: "`GET`/`PUT /api/checkout-spare` exposes only an explicit `enabled` boolean through the protected
  owned-mutation router; writes announce invalidation and keep the path-preview revision, and turning it off starts a
  best-effort discard on connected hosts without delaying the reply."
- New detail: "The helm asks the hosts at the same time, so a slow one does not hold up the others (R-AHFM9). It checks
  the switch again just before each send and skips the host if the switch is on; a change after that check can still
  meet a discard already on its way, which costs only the ready checkout. A failed request is only logged, bounded and
  escaped (R-BN9KY), for the reason R-9D6XX gives; what a host could not remove is in its own log (R-FMJAG)."

**New rule** (PR 3). Routine. No current rule.

- Summary: "`POST /api/hosts/{id}/checkout-cache/clear` clears one connected host's cached repositories as a protected
  owned mutation with no agent verb; it answers 404 for an unknown host and 409 naming any non-connected state, without
  dialing or resuming, and waits at most `HOST_REPLY_BOUND`."
- Detail: "Past the bound it answers 504 and says the clearing may still be carried out. A request that then fails is
  logged by the helm, bounded and escaped (R-BN9KY), and repositories a late sweep could not clear are in that host's
  supervisor log (R-FMJAG); neither raises a bell notice. It takes no provisioning lock (R-09A25). It checks no host
  incarnation, unlike Trash (R-P28Q5): it names no entries from an earlier listing, and what it removes can be
  downloaded again. A session-owned host is not refused; only Settings leaves it out."

**Manifest** (PR 3). Routine. Add `"R-AHFM9"`, `"R-09A25"` and `"R-AM9XZ"` to `implements_rules`, and
`"crates/farhelm-supervisor/src/checkouts"` to `wire_depends`.

#### `crates/farhelm-helm/src/manager/INTERNALS.md`

**`R-G5W07`** (PR 3). Routine. The rest of the detail stays.

- Current detail, in part: "A checkout Trash delete keeps one until the supervisor answers or the request fails, not for
  the removal the supervisor carries on afterwards."
- New detail, in part: "A checkout Trash delete keeps one until the supervisor answers or the request fails, not for the
  removal the supervisor carries on afterwards. Clearing a host's cached repositories keeps one until the supervisor
  answers or the request fails; the discard sent when ready checkouts are turned off takes none."

#### `crates/farhelm-supervisor/src/service/CONTRACT.md`

**Manifest.** Routine. Add `"R-V7A8S"` and `"R-9D6XX"` to `implements_rules` in PR 3, and the new Clear cache rule's ID
in PR 4.

### Must honor

Joined from all reviewers of both passes. Rules on the must-change list are not repeated here.

- **Startup, locks and ownership:** `R-7NVTN`, `R-CH45P`, `R-NVVVC`, `R-DCCV6`, `R-2N1JJ`. No new or widened startup
  sweep, inter-process lock or ownership marker, and no recovery machinery for local filesystem faults.
- **Confirmed decisions:** `R-SMCM7`, `R-F64VS`, `R-4DGJ9`. They stay, and the rules that detail them agree with them.
- **Server-owned work:** `R-S6GA7`, `R-CWTPV`, `R-97TAW`, `R-448M9`, `R-PPPBX`, `R-3FF5Q`, `R-Q87WE`. The save with its
  requests to the hosts, the clear route and the supervisor's clear finish without their client, with no redundant
  whole-handler task.
- **Wire:** `R-Y8JWQ`, `R-X5BBH`, `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-AF6SM`, `R-KMQPJ`, `R-5MTN3`, `R-069ZK`,
  `R-7WTY8`, `R-3SF5E`, `R-TNCXY`, `R-HECB1`. One clean protocol bump, shared types, bounded replies, clean refusal of
  older peers.
- **Authority and trust:** `R-KT45S`, `R-PKF9T`, `R-SJNQK`, `R-37AVQ`, `R-7MK1E`, `R-AHEN3`, `R-XBTEJ`, `R-BN9KY`,
  `R-CZJE4`, `R-S4PS3`, `R-HHDYN`, `R-C0PHS`, `R-1CJPZ`, `R-BEJTJ`, `R-GMX37`, `R-X654M`. Full authority only, no agent
  verb, no new outbound connection, effects confined to the target host, host text untrusted and bounded.
- **Errors and logs:** `R-0GZCQ`, `R-765KA`, `R-R73TB`, `R-DDPSF`, `R-YFS7C`, `R-CMWST`, `R-GZX6D`, `R-YNDD0`,
  `R-AC1JV`, `R-X0VQ2`. Failures of Clear cache show on the row, no blanket error mapping, logs bounded and escaped.
- **Waiting:** `R-N7GHQ`, `R-R9RPJ`, `R-1QVQG`, `R-T7TZV`, `R-F7JYD`, `R-EMX7P`, `R-V1P6N`, `R-AJH9F`, `R-AHFM9`,
  `R-09A25`, `R-JC44E`, `R-ZAP99`, `R-MBRDM`, `R-FECK4`, `R-APDH7`, `R-5SWCC`, `R-GG4FM`, `R-NX4XQ`. Sweeps stay off the
  connection reader and off terminal and listing paths, one host never delays another, and the reply is bounded at 20
  seconds.
- **Hosts:** `R-85V5V`, `R-JEEEJ`, `R-SKZ9H`, `R-VDBMV`, `R-EGQGR`, `R-JGN2F`, `R-0404Z`, `R-4EN7D`, `R-655AB`,
  `R-Y79SG`, `R-4TF9J`, `R-068V0`, `R-58HTW`, `R-RMEXQ`, `R-T8BX6`, `R-Y967T`, `R-VW8GB`, `R-E8182`. Hosts that are not
  connected refuse alike, suspended sandboxes are never resumed, the guard lasts as long as the clear, no bell notice.
- **Provider neutrality:** `R-48XTJ`, `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`, `R-QDM1V`, `R-6A9D5`. No provider comparison;
  `is_session_owned` is the only filter.
- **Taking and cleaning up ready checkouts:** `R-R11AS`, `R-DZ855`, `R-KTMR7`, `R-303V6`, `R-SKGAD`, `R-VVXAA`,
  `R-KK22G`, `R-4W9RX`, `R-3E8Q6`, `R-WM8AM`, `R-6CTF7`, `R-NR0GV`, `R-X6FRP`, `R-VNXNX`, `R-X4J3N`, `R-RX9VA`,
  `R-PE2MX`, `R-9D0NT`, `R-SSM0S`, `R-RAE6N`, `R-YAZMV`, `R-E3XBD`, `R-8DTSD`, `R-GEQ3K`, `R-NG5F5`, `R-BC1YA`. Rename
  only before the first move, no recursive deletion in the launch process, confined identity-checked removal, exact
  claim evidence only at startup, record format unchanged.
- **The worker and the cache:** `R-A8B1N`, `R-7Y8AV`, `R-PY7ND`, `R-WJ7CX`, `R-B2RTE`, `R-G98RR`, `R-M3R89`, `R-CD385`,
  `R-VSHMY`, `R-HECCG`, `R-S861H`, `R-P6FAG`, `R-ECH2D`, `R-6VEA3`, `R-1AJ7A`, `R-2N36C`, `R-2JKFH`, `R-TTN2M`,
  `R-EEYW6`, `R-B5V07`, `R-HZE9X`, `R-Z2AEG`, `R-C4TX6`, `R-RY0K3`, `R-M9SDT`, `R-EH7G0`, `R-H1V4Z`, `R-DJWKX`,
  `R-408BM`, `R-HTRKB`, `R-JYYEB`, `R-3JS56`, `R-7PAXE`, `R-EXM5Q`, `R-BWWFN`, `R-4PYXC`, `R-PG6DD`, `R-ZDHZA`,
  `R-8AK1X`, `R-EPYQH`, `R-M0BRM`. One runtime writer, permanent locks, one ten-minute deadline, no retries, no
  publishing from a fallback, frozen create choices.
- **Working checkouts and running sessions:** `R-T14D8`, `R-W02AG`, `R-BH3YR`, `R-HQ05T`, `R-EFW47`, `R-CAKMB`,
  `R-K281D`, `R-GQKEJ`, `R-MSEN9`, `R-9BG71`, `R-2SRFP`, `R-CR7XB`, `R-HXPNJ`, `R-JS9B1`, `R-5V0X2`, `R-0776A`,
  `R-7H7DZ`, `R-5519D`, `R-5CAC5`, `R-A2BX8`, `R-KGEXY`, `R-PR8CE`, `R-SNEXS`, `R-9X76K`, `R-FW38M`, `R-W79B6`,
  `R-SBZ3E`, `R-C8Q6V`, `R-0CP42`, `R-D49ES`. Only Farhelm's own cached copies are removed.
- **Stores, launch and credentials:** `R-3J0VK`, `R-W1XCE`, `R-C5NQ2`, `R-3DX2F`, `R-MD34X`, `R-74159`, `R-R3VHH`,
  `R-FRD6K`, `R-CHPVY`, `R-2AWF0`, `R-7D4TV`, `R-8RHAP`, `R-XXY10`, `R-YBCRR`, `R-YQD2C`, `R-YDKKK`, `R-AJ5AV`,
  `R-YR3Z7`, `R-1N0VC`, `R-7TQEK`, `R-EWAC4`, `R-58387`, `R-S3MJX`, `R-DRTZS`. No schema, default, history, command-line
  or token change.
- **GUI requests and state:** `R-D243J`, `R-17MA0`, `R-YYTPX`, `R-NK265`, `R-6QE7B`, `R-G39MG`, `R-SHJD9`, `R-7RSVJ`,
  `R-HV1DK`, `R-7P3DR`, `R-1ASHS`, `R-6HJWY`, `R-1ZM6T`, `R-PFA82`, `R-J76YW`, `R-PQZHY`, `R-H800G`, `R-51X61`,
  `R-898GY`, `R-DT3YT`, `R-KEJ14`, `R-B403W`, `R-SFGWP`, `R-RY5HT`, `R-V608W`, `R-4NHYT`, `R-XTSRJ`, `R-67WK1`.
  `ApiPath`, the unordered lane, a busy button, pushed hosts, no new operation key.
- **Settings:** `R-KJ5VF`, `R-MQYRV`, `R-G8CKR`, `R-SD8RV`, `R-JHRV0`, `R-2CT9W`, `R-E8CPJ`, `R-45WQF`, `R-EV4ZQ`,
  `R-JTDBW`, `R-2KR14`, `R-V4FJX`, `R-1VRAE`, `R-YBFYG`, `R-JT9J7`. One place for Clear cache, host names as shown
  elsewhere, search without asking hosts.
- **Focus, accessibility and components:** `R-R6TZG`, `R-AMCX3`, `R-1AA63`, `R-8E0C9`, `R-V4P1S`, `R-RBT5F`, `R-FSJA7`,
  `R-KR9GC`, `R-K8WN2`, `R-W4PPP`, `R-A06TZ`, `R-HHRNV`, `R-ZQ9X6`, `R-SAMRN`, `R-4K6V3`, `R-8MRC4`, `R-G645K`,
  `R-07RYQ`, `R-7KPFS`, `R-BHA03`, `R-V21EK`, `R-N9C6S`, `R-95RYK`, `R-NJES0`, `R-XWXS5`, `R-ZXHK1`, `R-BN6N3`,
  `R-BB5SS`, `R-CEG08`, `R-4J7VJ`, `R-J71VR`, `R-XBPQ5`, `R-V4D20`, `R-895Y0`, `R-RW94D`, `R-MGT79`, `R-8GH0R`,
  `R-PY5XD`, `R-2RRB3`, `R-XBDN6`, `R-3G09N`, `R-DBKX9`, `R-PCB77`, `R-AXZPT`, `R-2805S`, `R-GF2M4`, `R-2J825`,
  `R-G9KB0`. Late results move no focus, a press acts only on the host shown, states are announced, host text is
  escaped, existing theme tokens and components only.

### Planning checklist of concerns

- **Supervisor wire (`R-3BX7G`):** yes. Two messages and a protocol bump. Opened `crates/farhelm-proto/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`, the supervisor service and helm client contracts, and the protocol's grid,
  direct-agent and launch contracts with the agent-relay and agent-credentials shared contracts. None of that last group
  is affected.
- **Terminal and agent host wire (`R-6D400`), release site (`R-RDJKN`), installer and updater (`R-C5698`):** no.
- **Persisted state (`R-ZM4W8`):** no format, schema or default changes.
- **Running sessions (`R-QMPWJ`):** yes. A launch that survived a supervisor restart may hold a lock or a claim. Runtime
  sweeps skip both, and finished checkouts do not depend on the cache. Opened `SHARED/running-sessions.md`, the
  checkouts module's CONTRACT and INTERNALS, `CONTRACT/durability-and-upgrades.md`, and the terminal-host and agent-host
  contracts, which are not affected.
- **What an older or newer component sees:** yes, as for the wire. Older hosts show as needing an update.
- **What survives a restart:** no change. The daily timer starts anew.
- **Installer or updater layout, Mac bundle, release site:** no.
- **Commands agents are taught, or what an agent sees in its terminal:** no.
- **Outbound connection, credential flow, trust decision or destructive action:** yes, deletion only, of copies Farhelm
  made itself, on full authority. Opened `CONTRACT/destructive-consent.md`.
- **A branch per harness or per provider:** no. No `HostKind` branch is added.

## Release note

No release note needed.
