# Delete a failed Tensorlake entry after clearing the API key

## Goal and settled decision

The maintainer approved this follow-up on 2026-12-26, after Q5 in
`product-council/decisions/2026-12-26-replaced-key-keeps-sandboxes-review.md`.

- **Allow Delete on a failed Tensorlake entry without a saved API key when nothing is recorded at Tensorlake.** When a
  failed Tensorlake row has neither a saved sandbox ID nor an outstanding creation request, Delete makes no Tensorlake
  request when a key is saved, yet currently refuses without a saved key and can block recipe deletion. Relax `R-SQ526`
  (and `crates/farhelm-helm/src/tensorlake/INTERNALS.md` `R-7X291`) so Delete removes such a row locally even without a
  saved API key, without touching any same-name sandbox, and warns the user to check Tensorlake for leftovers in case a
  crash or an older version lost the tracking record. Keep the saved-key requirement for any entry that has a sandbox ID
  or an outstanding creation request. From plan `replaced-key-keeps-sandboxes`.

A rejected create can leave the entry behind. Saving an arbitrary key proves nothing in that case. After the user
confirms **Delete sandbox**, the entry and its reference to the recipe must be gone even after restart. The recipe still
has its own deletion checks. A missing record cannot prove that no sandbox exists.

No other plan has to land first. This leaves Clear, recipe cleanup order, SSH host removal, session reconnect and
leftover discovery alone.

## Start and resume

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Use the nearest enclosing Git worktree or jj workspace, counting a Git file
as well as a directory. On mismatch stop before writing anything, including the log, and report that the goal must start
in Farhelm. Never try an enclosing checkout. Paths in this goal are relative to that root.

Follow `plans/AGENTS.md`, "Flows and reading lists", Executor, and `plans/.agents/executing.md`, "Executing one plan".
After claim and recheck, read the freshly fetched goal at `plans/queue/delete-empty-tensorlake-without-key.md` including
Decisions. Use the record `plan/delete-empty-tensorlake-without-key`. Resolve its directory with
`cargo xtask records path plan/delete-empty-tensorlake-without-key` and invoke `agent-resumeable` with the resolved
absolute path of its `log.md`. A missing log means a fresh start. Otherwise read it all and resume after reconciling it
with actual changes, open PRs, Decisions and queue state. Follow steps 5–7 including the independent check of “where
this stands”. Follow `plans/.agents/outside-files.md` for settings, notes and pushes. Reconcile on every resume or
compaction.

## Resource watchdog

Immediately after the resume protocol and before delegating, start your own Deno watchdog. Resolve `scripts/watchdog`
beside the installed `scode-build-goal` skill with `realpath`. Use
`farhelm-plan-delete-empty-tensorlake-without-key-watchdog.json` in the parent directory of the executing checkout per
that skill's “Placing the files”, outside the record. Reconcile previous monitors first. For a fresh heartbeat stop the
earlier owned runs by logged handles or, if unavailable, the verified sampler pid in that file. Never run two writers.
Ignore other runs' callbacks.

- Each session first verify delivery on separate throwaway status files at `--interval 5` using the real mechanism.
  Check that `--synthetic-alert` delivers ALERT, killing the test sampler by its recorded pid reports exit, and
  `--stall-after 2` with observer first reports STALE within two intervals of the missed sample. Stop the test runs.
- Run `watchdog sample --status <file> --interval 60` with a `--path` each for checkout root, home, system temporary
  directory, status directory and session scratch directory. Restart with added worktree or build paths on other
  filesystems. Keep default thresholds. Disk alerts below 5 GiB (one quarter for disks under 20 GiB) or below both 10%
  and 20 GiB. Memory including cgroup limits alerts below both 10% and 4 GiB. Expect updates at each further quarter
  lost and recovery.
- In Claude Code use separate 30-minute Monitors, `watchdog observe --status <file>` first, then sample. Act on each
  line. Rearm both together on expiry or restart, stopping the other first, then check. Unexpected exit is failure.
- In interactive Codex use `skillette-codex-wake-on-exit` for separate runs, observer first with `--exit-on-event`, then
  sampler. Check immediately. Callbacks arrive at turn end. Acknowledge observer exit 10 and rearm it. On STALE (two
  intervals) stop the hung sampler via `wake-on-exit stop`, act on alerts in its stdout log, restart sampling and check.
  Sampler exit is failure. Use own handles only.
- Without reliable callbacks (including noninteractive Codex or failed verification), log that and use a background
  sampler with explicit checks. Never poll on a timer or slow sampling. Missing Deno pauses launches until restored.
- Run `watchdog check --status <file>` at startup, after rearming, before every workload launch and at each return, PR
  boundary and handoff. ALERT, WORSE or shortage pauses launches. Free owned gated worktrees and caches, wait for or
  stop the responsible owned delegate. STALE, ERROR, unexpected exit or unreadable or stale status pauses launches until
  repaired. Stop a hung sampler before replacing it. Log an unresolved shortage, repeated death before a sample or
  persistent unreadability as a blocker and retry at the next natural boundary. Resume only after a passing check,
  including on FRESH or RECOVERED.
- Log handles, run directories, watched paths, status location and delivery mechanism. Carry state in handoffs and stop
  owned monitors at close.

## One draft PR

Use `jjstack` on the step 6 base, `main@origin` or this plan's own carefully rebased open PRs on resume. Never build on
another plan or rebase again mid-run or before delivery. Use
`plan/delete-empty-tensorlake-without-key/<nn>-<short-name>`, starting with `01-local-delete`. Keep the behavior,
warning, tests and rules together. If splitting becomes necessary keep the linear stack small and independently
reviewable. Rewrite corrections into their owning PR, including resumed PRs. Follow step 9 before every push, verifying
the claim with `queue status` and pushing records first. Leave all PRs drafts. Never mark ready or merge. Only queue
commands change plan state. Code PRs never edit `plans/`, docs pages or screenshot specs.

### Proposed implementation

1. Route actual paths with `scripts/spec-for` and the product part with `scripts/spec-for --part tensorlake-hosts`. Read
   the required sets, applicable details, histories and the map in `crates/farhelm-helm/src/environment/mod.rs`. Make
   all three edits under “Must change” with the behavior.
2. In `crates/farhelm-helm/src/tensorlake/hosts.rs`, move the existing no-resource return in `delete_binding` after the
   successful settings read and before requiring the API key. Require both `sandbox_id` and `pending_create_at` to be
   absent in the locked binding. Keep settings read errors as failures. Neither a failure label, the start window, a
   missing fingerprint nor a failed lookup establishes this case. Return the existing host-specific
   `Destroyed::Tensorlake(SandboxDeleted::never_created(host))` without a Tensorlake call, including a name lookup. No
   Forget offer or consent flag is needed. Update nearby comments to explain the limits of that proof.
3. Keep the ordinary `forget_host_locked` route, provisioning lock, connection hold and shared connection release, proof
   check, durable row and cached-session removal, actor, tunnel, provisioning and feed cleanup. Preserve retry on
   failure. Trace shared failed-launch cleanup and seal completion through the same proof path. A fresh failed launch
   with neither record can complete its existing cleanup locally even if the key has since gone. Keep the existing
   launch notice, seal and retry rules. Never infer absence for a tracked resource. Leave setup, Suspend, Resume,
   session and bulk actions, key settings, snapshot ownership and recipe checks alone.
4. In `crates/gui/farhelm-gui/src/environment_ui.rs`, extend the Tensorlake arm of `ProviderUi::delete_consequence` in
   the existing Hosts confirmation. Show both possible consequences every time, with and without a saved key. Only the
   helm has the authoritative binding at removal. Keep the sandbox name, irreversible loss of all sessions, running
   processes, files, checkouts, unpushed changes and snapshots except recipe bases on this helm for whole-sandbox
   deletion. Qualify that consequence with words like “If Farhelm has neither a sandbox ID nor a pending creation
   request, it removes only this entry. Check Tensorlake for leftover sandboxes in case a crash or an older version lost
   the record.” Keep the warning accessible and readable before consent. No extra dialog, state, API field or second
   cleanup path.
5. In the last code PR remove the covered TODO.md entry by its bold heading if present. Follow `AGENTS.md`,
   “Conventional Commits”, “Changelog fragments” and “Tests and validation”, including the unreleased follow-up rule.
   Leave the release answer alone.

### Evidence

- In `crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs`, move the empty-row assertion out of
  `an_ordinary_failure_never_offers_to_forget` into a positive Hosts removal regression. Exercise a failed entry after a
  definite refusal with the key cleared and with a saved key. Check success without Forget, durable removal, and loss of
  this recipe reference. Show that an otherwise unused clean recipe can then be deleted and other references or
  artifacts still have their usual protections. Use the existing fake and `hosts_tests.rs` coverage to show zero API
  calls from Delete and an intact same-name sandbox and snapshots. Isolate unrelated actor traffic.
- Keep negative controls. A saved ID or a pending create of **any** age still requires a key. Check keyless 409 and
  retention, no offer while a create might still appear, and the existing marker and separate consent for eligible
  unconfirmed cases. Keep ordinary outages and unreadable settings out of Forget. Exercise keyed pending recovery,
  changed-key “not found”, retry, snapshot exclusions and busy host refusal with the existing tests.
- In `crates/gui/farhelm-gui/src/hosts/environment_tests.rs` extend
  `delete_sandbox_always_asks_naming_the_sandbox_and_what_goes_with_it`. Check the conditional warning and full loss
  text, no skip, Cancel first, no request on Cancel and ordinary Delete on confirmation. Retain the separate Forget and
  Podman tests.
- Apply `.agents/test-authoring.md` and do a separate documentation pass over every touched file. Follow
  `.agents/test-evidence.md` and `.agents/validation.md`, “Finishing work”. Run focused recorded helm and GUI tests
  covering the above and shared launch cleanup. Check Rust formatting, Markdown formatting, test sleeps, changelog
  format, `python3 -B scripts/spec-for check` and touched-path warnings. Use stand-ins, never a live installation.
  Assess remaining risk at the tip.

## Delegation, review and completion

No-workhorse mode is explicit. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never send your work to a weaker model or lower effort. Consider same-model, same-effort helpers
when faster at equal quality, isolating concurrent writers in separate worktrees or jj workspaces. Own integration and
all PRs. Required independent reviews are exempt, including the resume check, cold reads of Blocked questions and
reports, spec-compliance review and user-facing text review in `plans/AGENTS.md`, “Sub-agents this file requires”.
Launch natively when available, otherwise use `scode-harness-shellout` for the demanded model.

Before finishing each PR require one fresh-context **Opus high** reviewer without the author's conversation. Supply the
runtime checkout root, range or bookmark, goal, full verbatim `.agents/test-authoring.md` and a named private findings
file. Review general correctness, bugs, missing cases, invariants and acceptance criteria, design fit and simpler
alternatives, and idiomatic use of each language. Report most severe first with file, quoted code, problem and smallest
fix. Edit only the findings file and touch no VCS state. Resolve findings before moving on. Never substitute a different
gate.

Before a substantial departure, unplanned duplication or generalization, or another repair round after repeated
corrections, reassess necessity in fresh context at your own model and effort. Reuse a suitable independent checkpoint.
Supply the request, decisions, outline, constraints, current diff, proposed departure, reason, rejected simpler option
and named private output. Use this charter.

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

Bound helpers to the outline. Have them return unapproved dependencies unimplemented with checks and gaps. Decide
routine forks, including close in-scope reuse choices, and log major choices as DECISION with alternatives. Remove
unnecessary machinery. Apply scope reductions to both code and gates. Never ask anything in conversation or offer
extras. Put observations and follow-ups in the report. For an uncovered expansion, weakened guarantee, omission or
required maintainer decision, pause dependent work, finish independent work and block per `plans/.agents/executing.md`,
“Executing one plan”, step 10. A review or log entry grants no authority.

Done means every draft PR exists, has passed its gate and together they meet acceptance and the latest Decisions, which
override conflicting plan text. Then follow steps 11–12 for final reviews, delivery and close. Delivery is separate from
the goal.

## Spec compliance

### Must honor

- R-SMCM7, R-4DGJ9, R-F64VS, R-Y07XH, R-765KA. Preserve earlier decisions outside the explicit exception. Keep summaries
  safe to follow alone.
- R-48XTJ, R-0GR9Q, R-H9ZJQ, R-YVY2M, R-C2J4H, R-8HBF7, R-C01GH. Keep the decision in the provider and the wording in
  exhaustive UI dispatch.
- R-8ZHNE, R-48K13, R-NA0CR, R-PDTPC, R-NJ35R, R-9953G, R-KJ5VF, R-569FE, R-4PAGG, R-MSEN9, R-R6TZG. Keep the
  accessible, unskippable Hosts confirmation, all losses, Cancel first and consent limited to what was shown.
- R-ZSN74, R-2GEDF, R-RHMWC, R-V61JM, R-A9HEB, R-ATE0W, R-7JSGJ, R-D7QJJ, R-689P5, R-9FJHP, R-PEHDG. Keep setup failures
  visible. Preserve key reach, pending-create recovery and timing, bounded cleanup, recipe bases and separate Forget
  consent.
- R-QPNYR, R-YER9T, R-GHBEP, R-37D2V, R-EE48X, R-3YTCW, R-BY75T, R-B9R0S, R-D3VYB, R-JKZVP. A name alone gives no
  authority here. Keep leftover discovery and deletion separate.
- R-HMJBJ, R-6JWHW, R-44QNG, R-QHKRK, R-FEHMM, R-6D95X, R-01QBK, R-1R701, R-XTYXT, R-QS05Z, R-9D4GG. Preserve the
  connection hold, row-specific proof, seal handling, release order and retry.
- R-RVEBF, R-10W5P, R-VW8VG, R-74XK6, R-7D4YH, R-GNCXH, R-RF83A, R-WP8W5, R-0YV8G, R-RMEXQ, R-JM5AR, R-3FF5Q, R-6XCCZ,
  R-898GY. Keep locking, durable removal, runtime cleanup and feed publication.
- R-S6GA7, R-97TAW, R-YFS7C, R-JC44E, R-A7P8K, R-6EA17, R-3575J, R-9JJ4R, R-6ZWQB, R-9DAVH, R-AJ1SR, R-068V0, R-0GZCQ,
  R-09A25. Keep helm authority, prompt replies, busy refusals and visible failures.
- R-DS5H8, R-F4YP1, R-7EY82, R-5TXJT, R-S8H3A, R-0NTQR, R-4WPC7, R-6Y7V6, R-PWMJ4, R-7NVTN, R-T7Y68, R-7GYHB, R-HE8FA.
  Preserve failed launch reporting, cleanup limited to the new environment, session visibility and separate session
  deletion warnings. No new sweep or lock.
- R-7S8S4, R-8HXRD, R-Y79SG, R-4KYSS, R-91NWJ, R-9EWET, R-RAVMJ, R-QAZZH. Keep agent, uninstall and lifecycle
  restrictions and key handling unchanged.
- R-5ZPB9, R-S8BCN, R-469ZQ, R-ST7V9, R-GR406, R-4PAYJ. Keep recipe in-use checks, independent cleanup requirements and
  reply bounds.
- R-KT45S, R-C3KTG, R-07KG1, R-YDC47, R-R73TB, R-QC2AG, R-XYM7C, R-X654M. Keep the helm in charge of accepted work. No
  new calls or exposure of credentials.
- R-HXPNJ, R-T55JR, R-KZ5JW, R-YNKQ8, R-9K1CK, R-V4P1S, R-45V35, R-E05H7, R-07RYQ, R-N9C6S. Preserve focus, readable
  warnings and escaped destination text.
- R-2JEE1, R-CYFE7, R-2TZ5M, R-4S1GB, R-RAYAX, R-45WFZ, R-TRBNN, R-G9KB0. Keep one stable question visible before
  answering and retain ordinary refusal handling.
- R-1ASHS, R-4NHYT, R-XTSRJ, R-0762X, R-818J3, R-NYP2Z. Preserve operation, import, launch and preference guards.
- R-AHFM9, R-1AZV3, R-K8ZS0, R-JPHQX, R-9Z36J, R-EQYJ5, R-W070H. Preserve removal progress, failure visibility and
  notifications.
- R-M101V, R-G6YCY, R-KF51V, R-6ZTX0, R-HXMHF, R-7JSJ7, R-AGMPB. Separate recipe and unowned sandbox safeguards still
  apply.
- R-X1JQC, R-S5M76, R-7J8AC, R-W79B6. Preserve durability guarantees and the lost-record caveat.
- R-1CA9Z, R-T2TN6, R-RQX27, R-T7BJX, R-HSMRA. Exercise the real confirmation with the existing GUI helpers.

### Must change

Apply these replacements in the behavior PR. The maintainer explicitly confirmed the R-SQ526 and R-7X291 relaxation on
2026-12-26. This supersedes the 2026-12-24 key requirement only for the stated case. R-TDZ5G follows directly from that
approval. The proposed prose records the decision. Keep the IDs, preserve earlier history and append the decision and
its limits to `spec-lore/HISTORY.md` and the corresponding `spec-lore/crates/farhelm-helm/src/tensorlake/HISTORY.md` and
`spec-lore/crates/farhelm-helm/src/environment/HISTORY.md`. Update all three enforcement lists with actual positive and
applicable retained negative tests, replacing the old ordinary-failure reference for R-SQ526 and adding its prompt test.

#### R-SQ526 in `CONTRACT/tensorlake-hosts.md`

Current summary and detail

> With a saved API key, a Tensorlake row with neither a saved sandbox ID nor an outstanding create is removed without
> touching any same-name sandbox; any leftover is the user's to handle (known gap in detail).
>
> Such a removal forgets only the entry (R-QPNYR). The API-key requirement still applies: without a saved API key the
> removal is refused and the host stays listed (R-ZSN74). A row like this records nothing at Tensorlake, so the refusal
> does not offer to forget it.
>
> Known gap: when a legacy installation or a power loss lost both records, the entry cannot recover its sandbox by name;
> the user removes the host entry and handles any leftover sandbox explicitly.

Proposed summary and detail

> With neither a saved sandbox ID nor an outstanding create, Delete removes only the entry, with or without a saved API
> key, without contacting Tensorlake or touching any same-name sandbox. The Hosts confirmation warns the user to check
> Tensorlake for leftovers if a crash or an older version lost the records.
>
> The ordinary Delete confirmation covers this local removal (R-QPNYR). There is no second question about forgetting an
> unconfirmed sandbox (R-ZSN74).
>
> Known gap: a crash, power loss or older installation can lose both records. A name alone cannot identify a leftover
> sandbox. The user handles any leftover explicitly.

#### R-7X291 in `crates/farhelm-helm/src/tensorlake/INTERNALS.md`

Current summary and detail under “Removing a row that never sent a create”

> A row with neither saved ID nor outstanding create is removed without looking up its name or deleting any sandbox or
> snapshot; the API key is still required.
>
> Beyond R-SQ526 (such a row is removed without touching a same-name sandbox): removal still refuses without the API
> key, and does not offer to forget the row.

Proposed summary and detail under “Removing a row with neither record”

> With neither saved sandbox ID nor outstanding create, removal needs no API key, makes no Tensorlake call, deletes no
> sandbox or snapshot and offers no Forget. Either record still requires a key for deletion.
>
> Beyond R-SQ526, even an old outstanding create counts until resolved. The missing records permit local removal only.
> They establish nothing about a same-name sandbox (R-YER9T).

#### R-TDZ5G in `crates/farhelm-helm/src/environment/CONTRACT.md`

Current summary and detail under “Removal needs the API key”

> Removing a Tensorlake host without an API key is refused with 409; the entry is forgotten only if the user then
> chooses that in a second question (R-ZSN74), never as a fallback.
>
> Beyond R-ZSN74 (a removal made without a saved API key leaves the host listed with the reason): the refusal's status
> is 409.

Proposed summary and detail under “When removal needs the API key”

> With neither a saved sandbox ID nor an outstanding create, Tensorlake host removal is local even without an API key
> (R-SQ526). Otherwise a missing key refuses deletion with 409 and keeps the host listed with the reason. Only separate
> consent in Hosts can forget an eligible unconfirmed entry (R-ZSN74, R-V61JM).
>
> A create that may still appear keeps the ordinary refusal without a Forget offer. Passing the settle window alone
> never turns a recorded create into local removal.

### Concern checks

Reviewed both store CONTRACTs, `CONTRACT/durability-and-upgrades.md`, `CONTRACT/settings-and-preferences.md` and
`CONTRACT/security.md`. The existing manifests cover the change. No new routing trigger is needed.

- R-3BX7G and R-6D400. No supervisor, terminal or agent host wire change. No protocol, stored format, field meaning,
  default or fixture changes for older or newer components.
- R-ZM4W8. The keyless success now survives restart like keyed removal. Keep the helm store CONTRACT (R-7D4YH) and
  existing durability and settings guarantees. No new persistence, migration, restart work or changes to supervisor or
  desktop state.
- R-QMPWJ. No change to running sessions across updates or the fate of sessions on a tracked sandbox.
- R-RDJKN and R-C5698. No release site, web deployment, installer, updater or Mac bundle change.
- No agent CLI, terminal behavior, new outbound call, credential flow, trust grant or shared provider or harness branch.
  The existing destructive action admits one more local case. Apply `CONTRACT/destructive-consent.md`,
  `CONTRACT/keyboard-focus.md` and `CONTRACT/tensorlake-hosts.md`. The warning conveys the existing uncertainty before
  the click. No broader consent or new remote authority.

Run the whole-stack spec-compliance review once from the step 6 base to tip under `plans/.agents/executing.md`,
“Executing one plan”, step 11, then its holistic user-facing text review. Apply `.agents/spec-compliance-review.md`,
“Repeating a review”. Verified local text and spec corrections do not restart ordinary review, scope reassessment or
unaffected runtime checks. Block on any unlisted rule change needing maintainer approval unless Decisions already cover
it.

## Release note

No release note now; ask during the release.
