# Remove session parent tracking

## Goal

The TODO entry:

> Reconsider agent parent/child relationships: either remove them or make them useful. Current parent tracking is
> optional, and fleet `agent create`/`clone` do not record the asking session, so the parent filter cannot reliably
> answer which sessions an agent created. This is largely unused complexity today; assess whether useful tracking is
> worth keeping before extending it. The current limitation is explicitly accepted in R-TD0NZ.

The maintainer's decision when this was planned:

> Remove it. Take the tracking out everywhere. `--parent` is still accepted but does nothing, so an agent that learned
> the flag doesn't break.

Today `farhelm spawn --parent <id>` records which session started the new one. The value goes through the helm to the
supervisor, is stored with the session, and comes back in every session listing. Nothing else sets it, and neither the
app nor the agent commands show it. The only thing that reads it is a list filter that no control offers.

Acceptance criteria:

- `farhelm spawn ... --parent <value>` (any value its current argument shape parses) does exactly what the same command
  without `--parent` does: the same request, the same single ID on stdout, nothing on stderr. That includes an ID that
  names no session.
- `farhelm spawn --help` and `farhelm agent instructions` do not mention `--parent`. (The manual never did.)
- No session record carries a parent: not on the wire, in the helm's HTTP replies, in the helm's list filters, or in the
  supervisor's database.
- An upgraded database keeps every session, with everything but its recorded parent.
- A keyed create first run before the update without `--parent` still replays its session when retried after it.
- `git grep` finds no parent field, filter or column for sessions, apart from the null slots in the frozen encodings,
  the old migration steps and their fixtures, the ignored flag, and history.

## Decisions already made

- **`--parent` stays on `farhelm spawn` as a hidden flag that takes any value and is ignored.** A value that starts with
  a hyphen still needs `--parent=-x` (R-T5BK9). The maintainer asked for this, and R-V6CP2 and R-ZZXEG allow an old
  spelling to become a no-op. "Any value" is a small widening: today the helm refuses an ID other than the caller's own,
  but a flag that does nothing has no wrong value.
- **It prints nothing.** A note on stderr would be noise an agent might act on, and there is nothing for it to do.
- **It is hidden from `--help`.** The other flags kept only for old callers (`--profile-id`, `--confirm-yolo`) are
  hidden the same way.
- **The stored column is dropped, not left unused.** That is this repository's practice for `supervisor.db`: schema 19
  dropped `archived`, 24 dropped the conversation-scan columns, 25 dropped the session's profile columns, 26 dropped the
  old launch columns and 34 dropped the tmux names. The recorded parents of existing sessions are deleted with it. The
  planning page told the maintainer so (R-W79B6).
- **The protocol version goes up by one.** The comment on `PROTOCOL_VERSION` says a field removal earns the next bump,
  and R-Y8JWQ says not to avoid one. Use the next number after whatever `main` has when the PR is written (114 at
  planning time, which no release tag has yet; v0.48.0-rc.11 has 112). Other queued plans bump it too, so re-check when
  rebasing.
- **The frozen retry encodings keep their parent position, always null.** A create without a parent already encodes
  `null` there, so its bytes do not change, and R-W1XCE and R-791W0 forbid reshaping them. A new tag would refuse every
  outstanding key for no benefit.
- **Accepted: a keyed `spawn --parent` first run before the update and retried after it is refused as key reuse.** Its
  stored bytes hold the parent and the retry's do not. R-J3J0B already says this is what happens to a retry whose shape
  changed across an upgrade: refused, never a second session. Matching the old bytes would mean carrying the parent over
  the wire for good. The planning page told the maintainer.
- **The helm's cached session rows are not rewritten.** `SessionInfo` ignores unknown members, so an old row's `parent`
  is skipped until the next listing replaces the row. The same was done for `source_profile` (R-S3SEB, R-W8FW7).
- **The rule edits need no further approval.** They follow from the maintainer's decision and weaken no security
  boundary. A parent never granted anything, so the check that a caller names only itself goes with the value it
  checked.
- **No highlight in the release notes** (maintainer, 2026-12-23). The changelog fragment puts the change in the full
  list.

## Implementation outline

This is a removal. It adds one migration step and no mechanism.

**Where a parent goes today.** `Cmd::Spawn` in `crates/farhelm/src/main.rs` and `SpawnArgs` in `agent_client.rs`, then
`SpawnPlacement.parent` on the wire, then `create_for_agent` in the helm's `agent_requests.rs` (which refuses any ID but
the caller's), then `AgentCreateDispatch`, `CreateSpec` (`sessions.rs`) and `CreateExtras` (`client.rs`), then
`ControlMsg::CreateSession.parent`, then the supervisor's `CreateRequest` and `CreateInputs`, the fingerprint, and
`StoredSession.parent`. It comes back as `SessionInfo.parent`. The helm checks that value as an ID (`session_cache.rs`)
and qualifies it (`qualify_session_info`), and can filter by it (`ListQuery`, `SessionFilter`, `SessionQuery`).

**The flag.** Keep `parent: Option<String>` on `Cmd::Spawn` with `hide = true` and a comment saying why it is still
there. The dispatch arm stops binding it (its `..` already covers the other hidden flags). Leave its argument shape
alone, so everything that parses today still parses.

**The frozen encodings.** There are four, and each needs the null spelled out where a reader will look for it:

- `create_fingerprint` (`"session_launch_v1"`) and `named_create_fingerprint` (`"named_session_launch_v1"`) in
  `crates/farhelm-supervisor/src/service/core.rs` are tuples. Put `()` in the parent position; serde writes it as
  `null`. `same_plain_create_after_permission_migration` decodes the first one. Leave its tuple type alone: it already
  reads and writes `null`.
- `FreshCreateFingerprint::GithubCheckout` (`github_checkout_v4`) is both written and read back during reconciliation,
  and refuses unknown fields. Keep `parent: Option<String>` there, always written as `None` for a new create, so reading
  a stored row can't start failing. A decoded value stays as it is when the fingerprint is written back or compared
  (wrapper approval during recovery does both), and nothing else uses it. Do not clear it.
- `AgentRequestDigest::Create` (`agent_create_v1`) in the helm keeps a `parent: ()` member.

**The database.** Schema step 45 (the next after `main`'s, 44 at planning time) runs
`ALTER TABLE sessions DROP COLUMN parent` in one transaction with the version stamp. The recent steps check that their
column is absent before adding it, because some test fixtures rewind only the version stamp; this one checks that it is
present before dropping it, for the same reason. Remove the column from the fresh schema, raise
`SUPERVISOR_SCHEMA_VERSION`, and add the step to the list in `apply_schema`'s docs. Steps 9 to 10 and 33 to 34 keep
naming `parent`: they describe the shape of an old database.

**Same word, different thing. Leave these alone:** the folder browser's `parent` (`ControlMsg`'s directory listing,
`DirectoryBrowse`, the browse routes and their tests); the asking session, which many comments and test names call the
parent of a spawn; process parents in conversation capture; `working_copy.origin_session_id`; `SpawnPlacement` itself
with `inherit_agent` and `inherited_launch`; the `key_lives_with_session` and `spawned` markers; and the asking
session's delete fence, which every creating request takes with or without a parent (R-MZC01).

**Nothing else reads the flag.** Templates, `agent create`, `agent clone`, approval cards, the agent session listing and
the app's own launcher never carry a parent. The one other caller is the fake agent's `spawn-parented` line
(`crates/farhelm-fixtures/src/fake_agent.rs`), which the desktop end-to-end smoke uses to tell two replies apart. Keep
it: it now shows that the real command still accepts the flag. Its two comments about parents need correcting.

**Out of scope:** any replacement tracking, an audit trail of who started what, showing lineage anywhere, a warning for
`--parent`, retiring the flag, and other unused wire fields such as `CreateSession.inherit_agent`.

## PRs

Branches are `plan/remove-session-parent-tracking/NN-<name>`, bottom-up.

1. **`refactor: stop recording which session started another`** (`01-stop-recording`)
   - The list filter goes: remove `parent` from `ListQuery` and `list_filter` (`crates/farhelm-helm/src/sessions.rs`),
     `SessionFilter` with its builder and match arm (`store.rs`), `SessionQuery`
     (`crates/farhelm-proto/src/ui_channel.rs`) and `session_list_path` (`ui_channel.rs`), plus the comments that list
     the filter dimensions (`aggregate.rs`, `session_cache.rs`, `SessionFilter`'s docs) and `ListQuery::id`'s "Resolved
     like `parent`". `SessionQuery` has no version to bump: the app embeds its helm.
   - Tests: take the parent cases out of `every_filter_dimension_narrows_the_list_on_its_own` and
     `the_session_filter_matches_by_the_documented_rules`. The first also covers a bare session reference being refused
     with a 400: turn its `?parent=root-session` case into `?id=root-session`, which nothing tests today.
   - `docs/gpui/parity/approvals-and-agent-spawned-sessions.md` names the filter's test twice; say there that the filter
     was removed.
   - The flag becomes the hidden no-op. Remove `parent` from `SpawnPlacement`, `CreateSession`, `SessionInfo` and
     `CreateFields`, and from everything between them listed above. `StoredSession` loses it and the store stops reading
     and writing the column, which stays in the table, null for new rows, until PR 2. The session `SELECT` in `store.rs`
     reads columns by position, so renumber the ones after it.
   - Fix the null slots in the four encodings.
   - Correct the comments that still describe a recorded parent, which the compiler cannot find: search for `parent` and
     `parentage` in every file this PR touches and in `crates/farhelm-helm/src/manager.rs`, and leave the other meanings
     listed under "Same word, different thing". The docs of `SpawnPlacement` become "Marks a create as `farhelm spawn`:
     it lands on the asking session's own host (R-BE7NZ)." `spec-for check` accepts a citation of a retired rule, so
     grep for the five retired IDs too.
   - `session_views_qualify_prefix_looking_suffixes_and_related_references` and
     `mutation_replies_qualify_all_session_reference_fields` in `crates/farhelm-helm/src/sessions_tests.rs` index
     `["parent"]` in JSON, which fails only when run. Remove just those assertions and say in the docs that two
     reference fields are qualified, the session's own and its checkout's origin (R-E8PAW, R-MBYYR).
   - Bump the protocol version, rename `protocol_version_is_pinned_at_114`, and give its docs the usual sentence for the
     new version.
   - `CreateFields::check`'s message becomes "cwd, launch, title, initial prompt, and checkout fields together are …".
   - Update the `crates/farhelm-helm/http-contract/session-list.json` snapshot.
   - All the spec edits under "Must change".
   - A changelog fragment, `kind: removed`: "`farhelm spawn --parent` no longer does anything. It recorded which session
     started the new one, but Farhelm never showed or used that. Commands that still pass it keep working." Second
     paragraph: "Caveat: a spawn that used both `--parent` and an idempotency key before the update is refused, not
     replayed, when it is retried after it. No second session is started."
   - Tests:
     - In `crates/farhelm/tests/spawn_cli.rs`, keep `--parent` in
       `success_is_one_stdout_line_and_the_wire_request_preserves_every_flag` (an inheriting spawn) and
       `a_spawn_with_launch_flags_is_relayed_to_the_helm`, with the value `no-such-session`. Drop their parent
       assertions, add the first one's empty-stderr check to the second, and say in both docs that the ignored flag is
       there on purpose.
     - `spawn_requires_inherit_agent_or_a_launch_flag` in `crates/farhelm/src/main.rs` keeps its `--parent` case and
       also asserts that the long help does not show the flag, the way `the_yolo_override_is_refused_under_both_names`
       does.
     - Rename `a_spawn_creates_on_its_own_host_with_its_parent` to `a_spawn_creates_on_its_own_host`, without its parent
       cases, and update the rules that cite it (R-FJYK7, R-4FDET, R-8AECG).
     - The pinned encodings. `session_launch_v1` has literal pins with and without a parent
       (`the_persisted_fingerprint_encoding_is_pinned`), and `agent_create_v1` has one literal pin with a parent and a
       digest pin without. The cases without a parent must pass with their expected text untouched. The ones with a
       parent change to `null`, and that is the only pinned text that may change. The other two encodings have no pin,
       so add an assertion to an existing test for each: in the same pin test, one literal for
       `named_create_fingerprint`, taken from the code before this PR's change; in
       `fresh_fingerprint_binds_and_recovers_the_resolved_launch`, that the encoding has `"parent": null`, and that it
       still decodes with that member set to `"parent-id"`.
     - Delete the bad-parent row in the helm's `cache_admission_and_reads_require_representable_session_references`.
       Setting it to `None` would make it an admissible row.
     - `SessionInfo` JSON with a leftover `parent` member still decodes (extend
       `a_session_cached_with_terminal_kinds_still_decodes`).
     - The real-stack spawn in `crates/farhelm/tests/e2e/agent_listing_real_stack.rs` keeps passing `--parent`; its
       assertion about the recorded parent goes.
   - The wire JSON pins in `crates/farhelm-proto/src/lib.rs` lose their `parent` members.
   - This PR touches several dozen files, most of them only to delete `parent: None,` lines from test fixtures. The
     compiler finds them. Say so in the PR description so the reviewer can skim them.
2. **`refactor: drop the stored session parent`** (`02-column`)
   - The schema step, the fresh schema, `SUPERVISOR_SCHEMA_VERSION`, and the docs list.
   - Tests: a schema-44 database with a parent on one row opens with the column gone and that row's other fields,
     credential included, unchanged. `migrated_and_fresh_schemas_agree` covers the shape. Fixtures that rewind a current
     database to before schema 34 need the column put back first, because the 33 to 34 step copies it by name: add it
     inside `restore_pre_v34_terminal_columns`, which they all go through, and extend its docs. `V33_TERMINAL_TABLES`
     rebuilds the current table itself and copies `parent` by name: select `NULL` for it there. Fixtures built from
     literal old DDL need nothing.
   - An entry in `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md`, with the number the step really gets:
     "2026-12-23 (R-BPV4V, R-W79B6): supervisor schema 45 dropped `sessions.parent`, and the recorded parents of
     existing sessions with it. The planning page told the maintainer that they would be deleted. Source: the
     `remove-session-parent-tracking` plan."
   - Remove the TODO entry.

## Validation

The evidence that matters is the encoding pins, the migration test, the existing retry tests, and a real
`farhelm spawn --parent` through a real helm and supervisor. All of it runs on Linux. The end-to-end test needs a
systemd user manager; check in the retained output that it was not skipped.

- PR 1: the helm's session-list, filter and UI-channel tests, and the `farhelm-proto`, `farhelm-helm` and
  `farhelm-supervisor` unit tests around creates, listings, fingerprints and the relay's size check; `spawn_cli.rs` and
  `agent_cli.rs`; the real-stack agent test; and a clippy build of all targets, since the desktop app and its tests
  build `SessionInfo` values too.
- PR 2: the supervisor's store tests, and the tests in `service/core.rs` that open the frozen schema-17 and schema-23
  fixtures.

The Mac app needs no check of its own: nothing it draws changes. If the GUI crates cannot build on the executing
machine, use a worker that can, because clippy across all targets is what proves no use is left.

The create-size refusal is the only text a user can see that changes. It loses one word.

## How to run this plan

This section is addressed to the session executing the plan. `plans/.agents/executing.md`, "Executing one plan", governs
claiming, pushing, blocking, delivering and closing; where it and this section differ, it wins.

**Checkout.** The goal runs inside a checkout of `scode/farhelm`: the nearest Git worktree or jj workspace containing
the session's working directory, with a remote that points at that GitHub repository. Confirm that first. If it is not
one, stop before anything else, write nothing, and say that the goal must be started from a checkout of the project.
Every repository path here is relative to that checkout's root.

**Working log and resuming.** The working log is `log.md` in the plan's record, `plan/remove-session-parent-tracking`.
After claiming the plan, `cargo xtask records path plan/remove-session-parent-tracking` prints the record's directory
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that log's
path. If the log exists, read it all, check it against the open PRs and the version-control state, and carry on from
there. If it does not, this is a fresh start. Record progress as it happens, and log every consequential design choice
as a `DECISION` entry with the alternatives considered.

**Execution mode.** No-workhorse. No unit of this work goes to a weaker model or a lower effort than the executing
session's own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active, this plan is the maintainer's instruction to stop it for this run. Sub-agents at the session's own model and
effort are fine where they finish the work sooner without costing quality, in separate worktrees or jj workspaces if
they could conflict; the executing session merges their results and owns the stack and every PR. Exempt from the rule
about models are the review gate below and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", lists, the
spec-compliance review and the user-facing text review among them. A sub-agent whose model the harness cannot launch
natively goes through `scode-harness-shellout`.

**Resource watchdog.** Before the first delegation or build, start the `scripts/watchdog` script from the
`scode-build-goal` skill's own directory (path with symlinks resolved), and keep it running until the plan closes. Its
status file is `farhelm-plan-remove-session-parent-tracking-watchdog.json` in the parent directory of the executing
checkout. Resolve all paths to absolute ones when starting it.

- Run `watchdog sample --status <file>` with `--path` for the checkout, the home directory, `/tmp`, the status file's
  directory, the session's scratch directory, and any worktree or build directory on another filesystem. Keep the
  default 60-second interval and alert levels.
- In Claude Code, run `watchdog observe --status <file>` under the Monitor tool first, then the sampler under a second
  Monitor, both at the maximum timeout, and re-arm both together when either expires. In Codex, run
  `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, and arm a fresh observer after each event. Then run
  `watchdog check --status <file>`.
- First prove the mechanism in each session on throwaway status files with `--interval 5`: `--synthetic-alert` must
  deliver an `ALERT`, a killed sampler must be reported as an exit, and `--stall-after 2` must produce `STALE`. If the
  harness has neither mechanism or it fails this test, log that, run the sampler as a plain background process, and rely
  on `check`. Never poll the status file on a timer. Without `deno` there is no watchdog, and launches wait until it is
  installed.
- Run `check` before every new workload and at natural boundaries. On a shortage, launch nothing new, remove worktrees
  and build output this run owns, stop the delegate most likely responsible, and resume only when `check` passes. On a
  monitoring failure, pause launches until monitoring is restored; stop a hung sampler before starting another.
- Record the monitor handles and paths in the log. A resumed session stops an earlier session's monitors (through the
  logged handles, or the `pid` in a status file whose heartbeat is fresh) before starting its own.

**Stack and PRs.** Build a linear stack of small, reviewable draft PRs with the `jjstack` skill, on `main@origin` or on
this plan's own open PRs when resuming, never on another plan's PRs. Bookmarks are
`plan/remove-session-parent-tracking/<nn>-<short-name>`. Do not rebase onto `main@origin` during the run or before
delivery. When a PR needs correcting, restructure it rather than adding a correction on top; that includes this plan's
PRs from an earlier run. Never mark a PR ready and never merge. Never edit `plans/`. Commit messages, PR text, changelog
fragments, documentation passes and validation follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and
"Tests and validation", and the files they name.

**Review gate for every PR.** Before a PR is finished, have its changes reviewed by one fresh-context agent on Opus at
high effort (`opus`, `high`). This model and effort are the maintainer's explicit demand. The reviewer starts with none
of the executing session's conversation. Give it the checkout root, the PR's commit range, this plan file, a findings
file in the scratch directory, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> plan's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, each with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no
> version-control state.

When a PR changes tests or fixtures, also give it the full text of `.agents/test-authoring.md`. Resolve the findings
before moving on, and before launching a spec-compliance review of the same PR.

**Scope reassessment.** Before building anything that departs substantially from the implementation outline (a new
subsystem, persistent state, compatibility layer or protocol, a second mechanism for a job an existing one does, or a
generalization the outline does not plan), and before a third round of fixes to the same component, get a fresh-context
review at the session's own model and effort. Give it the request, the decisions, the outline, the current diff, what
would change and why, the simpler alternative ruled out, a findings file, and this charter:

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
> product files or version-control state.

**Unattended fallback.** Nobody is watching this run. Never ask the maintainer anything in conversation: no question
tool, no optional question, no offer of more work, no turn that ends waiting for a confirmation. Every fork goes one of
two ways:

- A routine choice within the agreed scope is decided, logged as a `DECISION`, and built. That includes dropping
  planner-invented machinery when the requested behavior and the rules still hold.
- A material expansion of scope, a weakened guarantee, a required behavior left out, or a rule change that needs the
  maintainer and that `## Spec compliance` or a `## Decisions` entry does not approve is a block
  (`plans/.agents/executing.md`, "Executing one plan", step 10). Finish the independent work first. A review finding or
  a logged decision never authorizes one of these.

Things the maintainer should know and possible follow-ups go into the report as statements.

**Done.** The goal is achieved when every PR listed above exists as an open draft and has passed its review gate, the
stack together meets the acceptance criteria, the last code PR removes this plan's TODO entry, and the latest
`## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", steps 11 and 12), not part of the goal.

## Spec compliance

### Must honor

- R-V6CP2, R-ZZXEG, R-A2BX8, R-ZD671: `--parent` stays accepted and keeps its argument shape.
- R-6TQQR: the change is reviewed against the running-sessions contract.
- R-JF35D: every rule that names the flag changes in the same PR as the flag.
- R-W1XCE, R-791W0: the retry encodings keep their bytes; only the value in one position is now always null.
- R-J3J0B, R-9XRNS, R-H61H7: a retry that no longer matches is refused, never run twice.
- R-3DX2F, R-TWG51, R-C5NQ2: stored fresh-checkout snapshots still decode and reconcile.
- R-SG24V, R-3VCPS, R-0Z7AZ: named, inherited and digested retries compare as before.
- R-GHG95, R-BHMV9, R-62WE3, R-Y8JWQ, R-HECB1, R-5V0X2: a removal takes a new protocol number, older supervisors are
  refused at the hello and show that they need an update, and no code handles the old shape.
- R-S3SEB, R-W8FW7: old cached rows still list, with no cache rewrite.
- R-ST22X, R-BPV4V, R-K25S1: the schema step is atomic and one-way.
- R-E86XX, R-401EN: the schema 34 step is unchanged.
- R-W79B6: the maintainer was told that the recorded parents are deleted.
- R-4TE2D, R-MZC01, R-XMMNT: the asking session's delete fence stays as it is.
- R-RS4TZ, R-FJYK7, R-4FDET, R-76B1T: a spawn still asks the user, stays on its own host, and keeps its key's scope.
- R-VQKYV, R-2ZTGW: session and checkout-origin IDs keep their checks and full form.
- R-DC0AK, R-AR07K: the create size check still counts everything else a create carries.
- R-MTH87: the agent session listing keeps its shape.
- R-TMYWJ, R-T5BK9: `--parent` satisfies no launch requirement and takes a hyphen-leading value only as `--parent=-x`.
- R-AF6SM, R-KMQPJ, R-JS9B1, R-0776A: peers on the older protocol are refused at the hello.
- R-KXF2K, R-DWH4Q, R-MD34X, R-3374B, R-NCDCD, R-KF45V, R-QT869: every create encoding keeps its bytes for creates
  without a parent.
- R-QYFNR, R-K205G: a retry across the YOLO classification still matches.
- R-XAD6J, R-7YWEQ, R-G2DD6: legacy digests and stored checkout snapshots stay readable.
- R-J2SY6, R-VQ08N, R-1F0W7, R-A0RYG: key lifetime, one session per intent, and what a pending relaunch compares.
- R-R8TJB, R-E8PAW, R-DHK74: session and checkout-origin IDs keep their cache admission, qualification and prefix.
- R-7J8AC, R-FZ8NX, R-5CAC5, R-4XKDA: dropping the recorded parents is this work's own decision, nothing else in the
  database is lost, and earlier schema steps stay as they are.
- R-F64VS, R-SMCM7, R-4DGJ9: the maintainer's decision replaces two confirmed rules; the history says so, and nothing in
  the code still cites them as current.
- R-FAE6X, R-3PVQA: approval cards still name the session that asks.
- R-BE7NZ, R-8AECG, R-5Z9R4, R-H9FC0, R-96QQ9: a spawn's host, required flags and one ID on stdout.
- R-EJKGK, R-BC1VC, R-TM4A8: the remaining list filters and the create size sum keep their meaning.

### Must change

No entry needs the maintainer: each follows from the settled decision above. All of them land in PR 1.

**Retired** (remove the rule and add its `retired:` line, with one dated entry naming this plan, to the module's
history):

- R-8R7K7, `crates/farhelm-proto/CONTRACT.md`: "Parent filters compare the host/session pair, alongside any
  independently supplied host filter."
- R-TD0NZ, `CONTRACT/agent-cli-core.md`: "The resulting incomplete parent filter is an accepted limitation, not a
  missing correctness guarantee."
- R-FP4NW, `CONTRACT/agent-cli-core.md`: "Parent tracking is not comprehensive: `farhelm spawn --parent` can record a
  parent, while `farhelm agent create` and `clone` need not record the asking session."
- R-FYR46, `CONTRACT/agent-cli-core.md`: "A session's parent reference is optional organizational metadata with no VCS
  meaning; an agent-created session may have none."
- R-YMBBX, `crates/farhelm-helm/src/agent_requests/CONTRACT.md`: "A spawn's parent must be the asking session, and the
  relay holds that session's delete fence for the whole request." The fence is R-MZC01's and stays. The allowance in the
  same file's manifest says "67 rule summaries", which becomes 66; take the size from the edited file. History, in
  `spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md`: "2026-12-23 (R-YMBBX): removed with session parent
  tracking. A spawn named its parent, and the helm refused any but the asking session. The delete fence the rule also
  described is R-MZC01's and stays; source: maintainer decision 2026-12-23, planning of the
  `remove-session-parent-tracking` plan".

R-TD0NZ and R-FP4NW are listed as maintainer-confirmed on 2026-09-07 in `spec-lore/HISTORY.md`. Leave that line and add
the new decision under "Agent CLI": "2026-12-23 (R-WFSX2, R-FYR46, R-FP4NW, R-TD0NZ): the maintainer chose to remove
session parent tracking rather than make it useful, and to keep `farhelm spawn --parent` accepted as a flag that does
nothing, so an agent that learned it does not break. This replaces the decisions under "Optional parent metadata"
confirmed on 2026-09-07. Only `farhelm spawn --parent` ever recorded a parent, and only a list filter that no control
offered read it; source: maintainer decision 2026-12-23, planning of the `remove-session-parent-tracking` plan".

**Rewritten**:

- R-WFSX2, `CONTRACT/agent-cli-core.md`, and its section heading "Parent metadata", which becomes "No session
  hierarchy".
  - Current: "There is no mandatory session hierarchy: an optional parent reference is usable by the API but does not
    nest the list and implies nothing about VCS state." The detail heading is "No mandatory hierarchy".
  - Proposed summary: "Sessions form no hierarchy: no session record says, and no session list shows, which session
    started it. `farhelm spawn --parent` is still accepted, hidden from help, and does nothing (one retry across the
    update in detail)."
  - Proposed detail, under "No session hierarchy": "`--parent` takes any value (one that starts with a hyphen only as
    `--parent=-x`, R-T5BK9), prints nothing and is not sent to the supervisor. It is not part of what a keyed retry is
    matched by (R-9XRNS, R-3VCPS), so a retry may add or drop it. It stays because an agent or a resumed conversation
    that learned the flag may still pass it (R-ZZXEG)." New paragraph: "Accepted gap: a keyed spawn first run with
    `--parent` by a release that still recorded it, and retried after the update, is refused as key reuse, with or
    without the flag. It never starts a second session (R-J3J0B)."
  - `enforced_by`: the two `spawn_cli.rs` tests and the `main.rs` test named under PR 1, and `review`.
  - The manifest `scope` in the same file says "parent metadata"; make it "no session hierarchy". Both allowances for
    this file in `CONTRACT/index.md` say "84 rules", which becomes 81, and the size one says "parent metadata".
- R-2X1BJ, `CONTRACT/agent-cli-core.md`, detail. Current:
  "`farhelm spawn --cwd /home/user/ws/auth-followup --title auth-followup --agent claude --parent "$FARHELM_SESSION_ID"`."
  Proposed: the same without `--parent "$FARHELM_SESSION_ID"`.
- R-25XFK, `crates/farhelm/src/agent/CONTRACT.md`. Current:
  "`farhelm spawn [--cwd <dir>] (--inherit-agent | <launch flags>) [--title ...] [--parent ...] [--idempotency-key ...]`
  is the in-session spawn CLI; `--inherit-agent` needs `--cwd` (R-96QQ9)." Proposed: the same without `[--parent ...]`,
  ending "(R-96QQ9), and a hidden `--parent` is accepted and ignored (R-WFSX2)."
- R-H2DPE, `crates/farhelm-helm/src/agent_requests/CONTRACT.md`. Current: "(templates in order, flags as
  `TemplateFields`, host name, spawn parent), not a launch"; detail "an optional host name, and for a spawn a placement
  naming the parent." Proposed: "(templates in order, flags as `TemplateFields`, host name, whether it is a spawn), not
  a launch"; detail "an optional host name, and for a spawn a placement, which marks it as created on the asking
  session's own host."
- R-SCFE9, same file. Current: "`agent_create_v1` (host name, templates, flags, spawn parent)"; detail "and whether it
  is a spawn with its parent." Proposed: "`agent_create_v1` (host name, templates, flags, whether it is a spawn)";
  detail "and whether it is a spawn. Its `parent` member is always null and stays because the JSON is frozen (R-791W0)."
- R-D59F5, same file. Current: "A created session's ID, parent and origin are checked"; detail "the ID, parent and
  working copy origin each satisfy the same". Proposed: "A created session's ID and origin are checked"; detail "the ID
  and working copy origin each satisfy the same".
- R-MT5QX, `crates/SHARED/agent-relay.md`. Current: "(launch+parent 64 KiB, host name,"; detail "The launch flags' JSON
  and the length of any spawn `--parent` are summed and must fit the 64 KiB create cap together: the parent travels
  beside the flags in `SpawnPlacement`, not inside them." Proposed: "(launch flags 64 KiB, host name,"; detail "The
  launch flags' JSON must fit the 64 KiB create cap."
- R-N51DP, same file. Current: "(for an agent create, the launch flags' JSON plus any spawn `--parent`, R-MT5QX)";
  detail "the launch flags' JSON plus any spawn `--parent` length, which R-MT5QX holds". Proposed: "(for an agent
  create, the launch flags' JSON, R-MT5QX)"; detail "the launch flags' JSON, which R-MT5QX holds".
- R-MBYYR, `CONTRACT/session-identity.md`. Current: "use them for the session, its parent and its checkout's origin
  session." Proposed: "use them for the session and its checkout's origin session."
- R-H2AN6, same file. Current: "also for parent and checkout-origin IDs and for cached rows before display." Proposed:
  "also for checkout-origin IDs and for cached rows before display."
- R-34SJ0, `CONTRACT/session-creation.md`. Current: "(directory, commands, title, a spawn's parent and the rest of the
  launch)". Proposed: "(directory, commands, title and the rest of the launch)".
- R-D11RG, `crates/farhelm-proto/src/launch/CONTRACT.md`. Current: "(parent, directory, stored-JSON launch bytes".
  Proposed: "(directory, stored-JSON launch bytes".
- R-CHFBM, `crates/farhelm-proto/CONTRACT.md`, detail. Current: "The shared admission predicate also validates parent
  and checkout-origin IDs". Proposed: "The shared admission predicate also validates checkout-origin IDs".
- R-MD34X, `crates/farhelm-supervisor/src/store/CONTRACT.md`. Current:
  "`("session_launch_v1", parent, cwd, title, launch)`". Proposed: "`("session_launch_v1", null, cwd, title, launch)`",
  with this added to the detail: "The null is the position of a spawn's parent, which creates no longer carry;
  `named_session_launch_v1` has the same null. It stays because the encodings are frozen (R-W1XCE), so a reservation
  made without a parent still matches. One made with a parent does not (R-J3J0B)."
- R-J3J0B, same file, detail; the summary stays. Current: "A retry that crosses an upgrade with an old key whose shape
  changed is refused as key reuse (`Conflict`)." Proposed: the same, then a new paragraph: "Accepted gap: this includes
  a keyed `farhelm spawn --parent` first run before Farhelm stopped recording parents, even when the retry repeats the
  same command. The stored fingerprint, or the request digest in it, was made with the parent, and the retry's is made
  with null."
- History for R-MD34X, R-J3J0B and R-PWQWX, in `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md`: "2026-12-23
  (R-MD34X, R-J3J0B, R-PWQWX): the maintainer chose to remove session parent tracking. New creates write null where
  `session_launch_v1`, `named_session_launch_v1` and `github_checkout_v4` held a spawn's parent. A new tag would have
  refused every outstanding key, so only keys first used with `--parent` stop matching. Matching those too would have
  meant carrying the ignored value over the wire for good. Source: the `remove-session-parent-tracking` plan."
- R-PWQWX, same file, detail. Current: "(title, parent reference, stop annotations, captured conversation identity and
  the rest)". Proposed: the same without "parent reference,".
- R-VVQ91, `CONTRACT/global.md`, detail. Current: "Its metadata (title, parent reference, stop annotations, captured
  conversation identity) survives helm loss". Proposed: the same without "parent reference,". It is one item in a list
  of examples; what the rule promises does not change.

**Added:** none. The accepted flag is R-WFSX2's, and the schema step is covered by R-BPV4V and R-ST22X.

### Concern answers

- R-3BX7G (supervisor wire): **yes**. Three messages lose a field. Read `crates/farhelm-proto/CONTRACT.md` with its
  launch submodule, `crates/SHARED/agent-relay.md` and `CONTRACT/durability-and-upgrades.md`. The grid and direct-agent
  streams do not change.
- R-6D400 (terminal and agent host wire): **no**. No host, tag, snapshot or checkpoint carries a parent.
- R-RDJKN (release site and web): **no**. Nothing fetched or published changes.
- R-ZM4W8 (persisted state): **yes**. The supervisor drops a column, and old rows in the helm's cache hold an ignored
  member. Read both stores' contracts and `durability-and-upgrades`.
- R-QMPWJ (running sessions): **yes**. An agent in a running or resumed session may still pass `--parent`. It is
  accepted. Read `SHARED/running-sessions.md` and `crates/farhelm/src/agent/CONTRACT.md`.
- R-C5698 (installer and updater layout): **no**. No file, unit or bundle changes.
- What an older or newer component sees, and whether a snapshot fixture changes with it: **yes**, as under R-3BX7G and
  R-ZM4W8. The helm's `session-list.json` contract snapshot changes with it.
- What survives a restart, or what a running session needs after an update: **yes**. Recorded parents do not survive the
  update; everything else does. A running session needs only the flag.
- Installer, updater, Mac bundle, release site: **no**.
- The CLI surface agents are taught, or what an agent sees in its terminal: **yes**, slightly. The flag leaves
  `spawn --help`; the taught manual never named it. Contracts: `CONTRACT/agent-cli-core.md` and
  `crates/farhelm/src/agent/CONTRACT.md`.
- An outbound connection, credential flow, trust decision or destructive action: **no**. The removed check only kept a
  caller from recording somebody else as its parent. It granted nothing.
- A per-harness or per-provider branch: **no**.

### During execution

The spec-compliance review runs on every qualifying PR and on the whole stack before delivery
(`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11), and `.agents/spec-compliance-review.md`,
"Repeating a review", decides when it is repeated. Each edit under "Must change" is made in the PR named there. A rule
change this section does not list is a block if it needs the maintainer.

## Release note

No release note needed.
