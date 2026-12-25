# Deleting spares what you still use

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
`cargo xtask records path plan/deletes-spare-what-you-use` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/deletes-spare-what-you-use/` pull requests. If it does not exist,
this is a fresh start.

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

- Status file: `farhelm-plan-deletes-spare-what-you-use-watchdog.json` in the parent directory of the executing checkout
  (`plans/.agents/outside-files.md`, "Files outside the repository").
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

Three deletes in Farhelm can take something the user never chose to delete. Farhelm accepts a checkout folder that lies
inside its own hidden trash, so emptying the trash later destroys checkouts made there. It accepts one inside a hidden
ready-made clone too, and throws that clone away with everything in it. And deleting a cloud sandbox also deletes a
snapshot of it that a recipe builds from, so the recipe can no longer be rebuilt.

After this plan, Farhelm refuses a checkout folder inside its own hidden folders and says what to change, and deleting a
sandbox keeps every snapshot that a recipe on this helm uses as its base. The findings are
`trash-delete-destroys-nested-archives.md`, `spare-cleanup-destroys-nested-checkouts.md` and
`sandbox-delete-removes-recipe-base-snapshot.md`.

## Acceptance criteria

- With the checkout folder set to a path in or below a `.farhelm-trash` folder, or the older
  `farhelm-archived-working-copies` folder, both the launcher's preview and the launch are refused. This holds when no
  active checkout is left under the outer folder. (`trash-delete-destroys-nested-archives.md`)
- The same holds for a path in or below `.farhelm-spares`. (`spare-cleanup-destroys-nested-checkouts.md`)
- The refusal also applies when the setting reaches such a folder through a symlink, when the last part of the path does
  not exist yet, and when the folder name differs only in upper and lower case. (both)
- The refusal says that the folder belongs to Farhelm and which settings to change. Nothing is created on disk. (both)
- An ordinary checkout folder, including one that contains a trash or spare folder, works as before. (both)
- Deleting a sandbox host, or the last session of a session sandbox, deletes the sandbox's snapshots except those a
  recipe on this helm names as its base. (`sandbox-delete-removes-recipe-base-snapshot.md`)
- Deleting a sandbox listed under "Sandboxes not on this helm" keeps the same snapshots. (same finding)
- Once the other snapshots are gone, the delete counts as finished: the host leaves the list, or the leftover does.
  (same finding)
- If Farhelm cannot read its recipes, it deletes no snapshot, keeps the entry listed with the reason, and a retry
  finishes the job. (same finding)

## Settled decisions

**Decided by the maintainer** (`TRIAGE_OUTCOMES.md`, 2026-12-24)

- To "Should Farhelm close the rare gaps that leave a secret or permission in place, or destroy files and work?" the
  maintainer chose "Close them all": "Each gets its smallest fix. Two credential gaps share one change, and so do the
  two checkout folder ones."
- Trash: "Refuse checkout folders inside Farhelm's own hidden folders". Ready-made clones: "The same refusal."
- Snapshots: "Keep snapshots a recipe uses". "The kept snapshot still costs money." "The rule states the behavior."
- Every fix is "Covered by a test."

**Repository constraints**

- Provider behavior stays in the provider's own code, with no comparison of providers in shared code (`AGENTS.md`, "Code
  rules"; R-48XTJ).
- A Tensorlake host is forgotten only after its cleanup succeeded (R-ZSN74, R-1R701), and every step of a removal may be
  repeated (R-PEHDG).
- A failed operation shows an actionable error (R-0GZCQ).
- Root resolution creates nothing (R-1NYXP), and preview and creation resolve a root the same way (R-B9MTB).

**The planner's choices**

- _The refusal sits in `Supervisor::resolve_checkout_root`._ Preview and both checks at creation already call it, and it
  works on the path after symlinks are resolved. One check there covers every way to set the folder.
- _It looks at every component of the resolved path._ Farhelm owns everything in those folders (R-CAKMB), so depth does
  not matter.
- _The setting itself is still accepted._ The helm cannot see the host's symlinks, so only the host can judge the path.
  The user learns of it at the preview, before launching.
- _Checkouts that already sit inside a hidden folder get no extra protection._ The maintainer picked the refusal as the
  whole fix. No second guard is added to the trash remover or the spare cleanup.
- _A kept snapshot is one a stored recipe names as its base now._ A recipe on another helm cannot be seen, so its base
  is still deleted. The rule says so.
- _The recipes are read after the snapshots are listed, just before deleting._ That leaves the smallest gap for a recipe
  saved meanwhile. A recipe saved in the remaining moment is not protected, and no lock is added for it.
- _The four delete questions, and the note about deletion before a sandbox is created, say so in fixed words._ They
  state today that the sandbox's snapshots go, which would become false. A short exception ("except any that a recipe
  uses as its base") keeps them true. They do not look up or name the snapshot or recipe: the maintainer's option left
  that out. Short labels, hover help and progress lines keep their general wording (R-765KA).

**Fallbacks**

- If an existing test relies on a checkout root whose path has one of the reserved names, move the test's root. Do not
  narrow the check.
- If Tensorlake turns out to report no source sandbox for snapshots a user made, such snapshots were never deleted. Keep
  the filter anyway: it costs nothing and the fake covers it.
- `warnings-name-the-loss` changes the question about deleting one session, and R-CGF1W, to say that the checkout is
  deleted permanently and not moved to Trash. Whichever lands second keeps both additions: that one is in the first
  sentences, this one in the last.

## Implementation outline

**Checkout folders.** `resolve_checkout_root` in `crates/farhelm-supervisor/src/service/core.rs` resolves the configured
folder, appends the missing part and returns the canonical path. Its callers are `github_checkout_preview` and
`validate_destination`, which calls it before and after creating the folder. Add the check once the full canonical path
is known, missing part included: refuse if `reserved_checkout_name` (`crates/farhelm-supervisor/src/working_copies.rs`)
is true for any component. It already matches the two trash names and `.farhelm-spares`, ignoring case, so one line and
one message cover both findings. The refusal is an `InvalidRequest` that ends with the advice the function already gives
for an unusable folder: this host's Checkout folder in its settings, or the Default checkout folder in Settings →
Checkouts.

`fresh_root_constraint_error` keeps its check for a checkout inside another managed checkout. Remove its trash branch,
which the new check always reaches first, and point any test of it at the new refusal.

**Snapshots.** `Tensorlake::delete_binding` in `crates/farhelm-helm/src/tensorlake/hosts.rs` and
`Tensorlake::sweep_orphan` in `crates/farhelm-helm/src/tensorlake/orphans.rs` each list the account's snapshots and
delete those whose `sandbox_id` is the sandbox's. Give both one shared helper that decides which snapshots to delete, so
the exception cannot be added to one and missed in the other. It reads `HelmStore::tensorlake_recipe_rows`
(`crates/farhelm-helm/src/environment/recipes.rs`) and leaves out the ID in each `RecipeBase::TensorlakeSnapshot`. Match
`RecipeBase` exhaustively, as `refuse_owned_snapshot` does. Each caller keeps its own error wording.

The builder and preparer cleanup in `crates/farhelm-helm/src/tensorlake/build.rs` already keeps recorded snapshots and
is not changed: a recipe cannot use one of those as its base (R-9ANMT).

**The questions.** The texts, with the exception added:

- `delete_consequence` in `crates/gui/farhelm-gui/src/environment_ui.rs`: "Delete the whole sandbox? Every session,
  running process, file, checkout, unpushed change and snapshot in it, except any snapshot that a recipe uses as its
  base, will be permanently removed. This cannot be undone."
- `session_delete_consequence` there, last sentence: "If this is the last session in the sandbox, the entire sandbox,
  its files, and its snapshots, except any that a recipe uses as its base, will be permanently deleted."
- `whole_delete_warning` there, asked when Farhelm can't reach the sandbox and in bulk Delete: "… processes, files,
  unpushed changes, and snapshots, except any snapshot that a recipe uses as its base."
- The leftover question in `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs`: "Its files, sessions and
  snapshots will be deleted, except any snapshot that a recipe uses as its base."
- The note before creation, in `CreationSummary::new` (`environment_ui.rs`) and its twin `setup_disclosure`
  (`crates/farhelm-helm/src/environment/mod.rs`), which must match: "Deleting its last session irreversibly removes the
  sandbox, every process, its files and snapshots, except any snapshot that a recipe uses as its base."

There is no new stored state, message or setting.

**Out of scope:** guards in the trash remover or spare cleanup, protection for checkouts that are already nested, naming
the kept snapshot or its cost in the questions, and any list of kept snapshots.

## Pull requests

1. `plan/deletes-spare-what-you-use/01-refuse-trash-roots`: `fix(supervisor): refuse a checkout folder inside the trash`
   - Finding: `trash-delete-destroys-nested-archives.md`.
   - Adds the check to `resolve_checkout_root` for every reserved name, with its message, and removes the old trash
     branch.
   - Rules: R-B9MTB.
   - Tests, beside `missing_checkout_roots_refuse_ambiguous_paths_reserved_names_and_changed_binding`: the finding's
     sequence with only retired rows left; the trash folder itself; a folder deep inside it; a missing last part; a
     symlink into it; the legacy name; a different case. Preview and `validate_destination` both refuse, and nothing is
     created. A root that merely contains a trash folder is accepted.
   - Changelog fragment (`fixed`) for both kinds of folder, and the finding's ledger and queue bookkeeping.
2. `plan/deletes-spare-what-you-use/02-refuse-spare-roots`:
   `test(supervisor): cover checkout folders inside ready checkouts`
   - Finding: `spare-cleanup-destroys-nested-checkouts.md`. PR 1's check already refuses this case, so this PR proves it
     and settles the finding.
   - Rules: none.
   - Tests: a root at `.farhelm-spares/<owner>/<repository>` and one below it are refused at preview and at creation,
     for the same repository and for another.
   - No changelog fragment; PR 1's covers it. Ledger and queue bookkeeping.
3. `plan/deletes-spare-what-you-use/03-keep-recipe-bases`: `fix(helm): keep a recipe's base when deleting its sandbox`
   - Finding: `sandbox-delete-removes-recipe-base-snapshot.md`.
   - Adds the shared helper, uses it in both deletes, and adjusts the four questions and the note before creation.
   - Rules: R-ZSN74, R-AGMPB, R-PEHDG, R-BY75T, R-CGF1W, R-HE8FA, R-HMJBJ.
   - Tests: `crates/farhelm-helm/src/tensorlake/hosts_tests.rs` (one snapshot is a recipe's base: it stays, the others
     go, and the host can be forgotten; an unreadable recipe deletes no snapshot and a retry finishes); the same for a
     leftover in `orphans.rs`; the pinned texts in `hosts/environment_tests.rs`,
     `session_list/environment_delete_tests.rs`, `settings/tensorlake_sandbox_tests.rs` and
     `launcher/sandbox_view_tests.rs`.
   - Changelog fragment (`fixed`) that says a kept snapshot still costs money. Ledger and queue bookkeeping.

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

- R-CAKMB (`CONTRACT/checkouts.md`): Farhelm owns its checkout roots, trash and spare folders.
- R-AT4SS (`CONTRACT/checkouts.md`): what others put in the spare folder stays unprotected. Unchanged.
- R-YM25R (`CONTRACT/checkouts.md`): where spares live, and that checkout naming avoids that name.
- R-1NYXP (`CONTRACT/checkouts.md`): configuration and preview create nothing.
- R-R10CQ, R-ZXVMG, R-JRGQJ, R-1PNW8 (`crates/farhelm-supervisor/src/checkouts/CONTRACT.md`): how a missing root
  resolves, is previewed and is created, and which names are reserved.
- R-3GKXF (`CONTRACT/checkouts-trash.md`): a trash delete removes only the selected records' archives.
- R-0GZCQ (`CONTRACT/global.md`): failures show an actionable error.
- R-QPNYR, R-1R701 (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`): cleanup finishes before a host is forgotten.
- R-9ANMT (`CONTRACT/environments-recipes.md`) and R-REK0H (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`): a recipe
  cannot use a snapshot Farhelm built.
- R-8T4SM (`CONTRACT/environments-recipes.md`): a base change keeps the built snapshot until a rebuild.
- R-JGA4K, R-DNXCK (`CONTRACT/environments-recipes.md`): unfinished leftover cleanup stays listed and needs its own key.
- R-8ZHNE (`CONTRACT/tensorlake-hosts.md`), R-T5Y4Q (`CONTRACT/environments-sandbox-sessions.md`): both deletes always
  ask.
- R-9FJHP (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`), R-XTYXT (`CONTRACT/environments-sandbox-sessions.md`):
  the sandbox's ID is saved before it is terminated, and cleanup finishes before the host is forgotten.
- R-MSEN9, R-KZ5JW (`CONTRACT/destructive-consent.md`): a question says what the delete does, and consent covers only
  that.
- R-765KA (`CONTRACT/global.md`): general statements may leave out a narrow exception.
- R-48XTJ (`INTERNALS.md`): no provider branches in shared code.

### Must change

- **R-B9MTB** (`CONTRACT/checkouts.md`), PR 1.
  - Current: "Root paths: symlink ancestors resolve canonically; unresolved `..` in a missing suffix, dangling symlinks
    and a resolution changed since preview are refused; `~` expands on the host."
  - Planned: "Root paths: symlink ancestors resolve canonically; unresolved `..` in a missing suffix, dangling symlinks,
    a path in or below one of Farhelm's trash or ready-checkout folders and a resolution changed since preview are
    refused; `~` expands on the host." The detail names the folders (`.farhelm-trash`,
    `farhelm-archived-working-copies`, `.farhelm-spares`) and adds: "Why: Farhelm deletes those folders' contents, so a
    checkout made there would be deleted with them."
  - Follows from the settled decision.
- **R-ZSN74** (`CONTRACT/tensorlake-hosts.md`), PR 3.
  - Current: "Removing a recorded sandbox terminates it and deletes all its snapshots, forgetting the entry only after
    both succeed; a refused or keyless removal keeps it listed."
  - Planned: "Removing a recorded sandbox terminates it and deletes its snapshots, except any that a recipe on this helm
    uses as its base, forgetting the entry only after both succeed; a refused or keyless removal keeps it listed."
    Detail adds: "A kept snapshot still costs money. Farhelm cannot see recipes on other helms, so a base only they use
    is deleted."
  - Follows from the settled decision.
- **R-AGMPB** (`CONTRACT/environments-recipes.md`), PR 3.
  - Current: "Delete asks plainly before terminating an unowned sandbox and deleting its snapshots."
  - Planned: "Delete asks plainly before terminating an unowned sandbox and deleting its snapshots, except any that a
    recipe on this helm uses as its base."
  - Follows from the settled decision.
- **R-PEHDG** (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`), PR 3.
  - Current summary: "waits up to 30 seconds for termination, deletes its snapshots, then forgets the row". Current
    detail: "deletes those whose `sandbox_id` is the sandbox's (a missing one counts as deleted)".
  - Planned: the summary says "deletes its snapshots that no recipe uses as its base"; the detail adds "and that no
    stored recipe names as its base. If the recipes cannot be read, no snapshot is deleted and the removal fails,
    although the sandbox is already terminated; the entry stays listed, and removing it again finishes the job." Its
    restatement of R-ZSN74 changes too.
  - Follows from the settled decision.
- **R-BY75T** (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`), PR 3.
  - Current summary: "then terminates it and deletes its snapshots". Current detail: "deletes snapshots by source
    sandbox ID using the existing bounded removal calls".
  - Planned: both add "except any that a stored recipe names as its base".
  - Follows from the settled decision.
- **R-CGF1W** (`CONTRACT/environments-sandbox-sessions.md`), PR 3.
  - Current detail: "the sandbox, every process and file in it and its snapshots are deleted too".
  - Planned: "the sandbox, every process and file in it and its snapshots, except any that a recipe uses as its base,
    are deleted too". `warnings-name-the-loss` changes an earlier part of the same sentence and the summary; keep both.
  - Follows from the settled decision.
- **R-HE8FA** (`CONTRACT/environments-sandbox-sessions.md`), PR 3.
  - Current summary: "The whole-sandbox confirmation warns everything in the sandbox (incl. unlisted sessions) will be
    removed". Current detail: "every session, process, file, checkout, unpushed change and snapshot in the sandbox will
    be removed, including sessions Farhelm does not list".
  - Planned summary: "warns everything in the sandbox (incl. unlisted sessions), except a recipe's base snapshot, will
    be removed". Planned detail: "every session, process, file, checkout, unpushed change and snapshot in the sandbox,
    except any snapshot that a recipe uses as its base, will be removed, including sessions Farhelm does not list".
  - Follows from the settled decision.
- **R-HMJBJ** (`crates/farhelm-helm/src/environment/CONTRACT.md`), PR 3.
  - Current detail: "Tensorlake destruction also removes the sandbox's snapshots."
  - Planned: "Tensorlake destruction also removes the sandbox's snapshots, except any that a recipe uses as its base
    (R-ZSN74)."
  - Follows from the settled decision.

### Concern answers

- R-3BX7G (wire): no. No message or field changes; the refusal uses an existing error kind.
- R-6D400 (running hosts): no. No terminal or agent host code is touched.
- R-RDJKN (site and feedback): no.
- R-ZM4W8 (persisted state): no. Recipes are only read.
- R-QMPWJ (older sessions): no. Sessions in a nested checkout still list, restart and delete. Only new checkouts are
  refused.
- R-C5698 (installer, updater, uninstall): no.
- What an older or newer component sees: no.
- What survives a restart: no.
- Installer, updater, bundle or release site: no.
- Commands agents are taught, or what an agent sees: yes, slightly. `farhelm agent` launches into a new checkout get the
  same refusal text. Contract: `CONTRACT/agent-cli-launch.md`. No command changes.
- Outbound connection, credential, trust decision or destructive action: yes. Two destructive actions delete less than
  before. Contracts: `CONTRACT/tensorlake-hosts.md`, `CONTRACT/environments-recipes.md`,
  `CONTRACT/destructive-consent.md`. There is no new connection.
- A branch per harness or provider outside its place: no. The filter is in the Tensorlake provider; the wording is in
  the existing exhaustive UI module.

### Routing

- `scripts/spec-for crates/farhelm-supervisor/src/service/core.rs crates/farhelm-supervisor/src/working_copies.rs`
- `scripts/spec-for crates/farhelm-helm/src/tensorlake/hosts.rs crates/farhelm-helm/src/tensorlake/orphans.rs crates/farhelm-helm/src/environment/recipes.rs`
- `scripts/spec-for crates/gui/farhelm-gui/src/environment_ui.rs crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs crates/farhelm-helm/src/environment/mod.rs`
- `scripts/spec-for --part checkouts`
- `scripts/spec-for --part checkouts-trash`
- `scripts/spec-for --part tensorlake-hosts`
- `scripts/spec-for --part environments-recipes`
- `scripts/spec-for --part environments-sandbox-sessions`
- `scripts/spec-for --part destructive-consent`

## Release note

No release note needed.
