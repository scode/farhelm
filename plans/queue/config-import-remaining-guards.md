# Goal: a configuration import refuses the last three kinds of work that began before it

You are the executing agent. This file is self-contained: you have none of the planning conversation. It is run under
`plans/.agents/executing.md`, "Executing one plan", whose steps govern claiming, pushing, blocking, delivering and
closing. Where this file cites an instruction file, follow that file as it stands when you run.

## The checkout

The goal runs inside a checkout of the project, which is the GitHub repository `scode/farhelm`. The checkout is the
nearest Git worktree or jj workspace containing your working directory (the innermost one; a `.git` file counts). Your
first action is to confirm that one of its remotes points at that repository. If none does, stop before the resume
protocol, write nothing (the log included), and say that the goal has to be started from a checkout of the project. Do
not try an enclosing checkout instead. Every project path below is relative to that checkout's root.

Read the state of `main`, bookmarks and PRs when you start. Line numbers are left out on purpose; find the named
functions.

## The goal

Settings → Export & import can replace a helm's whole configuration, recipes and custom agents included. Work that read
the old configuration just before an import committed, and only starts afterwards, must not act on the new one. An
earlier plan (`config-import-recipe-build-generation`) did this for recipe builds, Rebuilds, preparations and
environment launches: the helm counts committed imports, the work notes the count before it reads anything, and it is
refused if the count has moved by the time it registers. Three cases are still open. Close them with that same counter.

1. **An open Add sandbox offer.** Continue in Add host freezes a recipe in a one-use offer. If an import finishes before
   the user answers, the helm builds a billed sandbox from the replaced recipe, and can record that build's snapshot on
   the imported recipe of the same name.
2. **Deleting a recipe.** A Delete that passed its first check just before an import committed can go on to delete the
   imported recipe of the same name.
3. **Launching a custom agent in a new sandbox or container.** The launch reads the custom agent's definition just
   before it notes the import count, so it can run the replaced command.

All three are rare: they need an import to commit inside a short window, and the desktop app normally allows no import
while an offer is open. They are being closed for correctness and to finish one mechanism, so the change has to stay
small.

### Acceptance criteria

- An Add sandbox offer for a new host is refused with 409 when a configuration import has committed since that offer's
  Continue began, or holds recipe admission closed when the host is registered. This holds whether the question was
  answered or skipped ("Create Tensorlake sandboxes without asking"). No host row is left behind and nothing is sent to
  Tensorlake. A fresh Continue then works.
- The offer still survives everything else it survives today. Recipe edits do not discard it, and neither does an import
  that ended refused before the answer, since that import replaced nothing.
- Running setup again on an existing sandbox host behaves as before.
- A recipe Delete that began before an import committed is refused with the existing import 409 when the imported
  configuration still has a recipe of that name. That recipe stays, and no provider cleanup starts. When the import
  dropped the name, the Delete can answer 404 for an unknown recipe instead. A Delete overlapped only by a refused
  import goes ahead if it reaches admission after that import has ended.
- A user's launch of a custom agent in a new sandbox or container is refused with the existing import 409 when an import
  commits after the launch began and before its environment is registered, including while the custom agent's definition
  is being read. When an earlier check already fails against the imported configuration (the recipe or custom agent is
  gone, or the recipe's size or setup details changed), the launch is refused for that reason instead. Either way it
  leaves no environment row.
- Every refusal because of an import reads "this overlapped with a configuration import; try again once the import has
  finished", which is true both while an import runs and after it finished, however long ago.
- The rules, `TODO.md` and the review queue say what is now true (see "Implementation outline").

## Decisions already made

The request, verbatim from `TODO.md`, "Plan follow-ups":

> **Close remaining configuration-import generation-guard gaps on Add sandbox offers, recipe Delete, and custom-agent
> launches.** Three small gaps remain outside the recipe-build import counter: an Add host sandbox offer can outlive a
> configuration import and build from the pre-import recipe (and record its snapshot on an imported recipe of the same
> name; also queued in `review_feedback_queue/trailing-add-sandbox-answer-survives-import.md`), a recipe Delete that
> passed its initial check right before an import commits can delete an imported recipe of the same name, and launching
> a custom agent in a new sandbox or container reads the custom agent definition just before recording the import
> counter. Close these together (settling whether open Add sandbox offers should be discarded on import). From plan
> `config-import-recipe-build-generation`.

Settled with the maintainer on 2026-12-23. These are not yours to change:

- **Open Add sandbox offers.** A configuration import that commits after Continue began makes that offer unusable,
  answered or skipped. It is refused and the user presses Continue again. This confirms the new R-E9DEE and R-DRTZS
  texts under `### Must change`, word for word.
- **The refusal's words.** Everything an import refuses says "this overlapped with a configuration import; try again
  once the import has finished", replacing "a configuration import is replacing this Farhelm's configuration; try again
  when it finishes". The old sentence would have someone who answers an offer long after the import ended wait for
  nothing. If the user-facing text review proposes other words, keep these and put its proposal in the report.
- **Review gate.** opus at high effort reviews every PR.
- **Release note.** None is needed. The changelog fragment still is.

Binding repository constraints:

- R-F64VS: the December 2026 decision that an offer keeps its recipe across edits (R-E9DEE) stands. This plan adds the
  one exception the maintainer confirmed, an import, and nothing else.
- R-DRTZS: an import refuses busy work instead of waiting, and an import that ends refused refuses only work that asked
  to start or register while it held recipe admission.
- R-7NVTN: no start-up sweep and no new cross-process lock.
- `AGENTS.md`, "Code rules": no per-provider branches in shared code.

Planner's proposals, which you may change with a logged DECISION if the acceptance criteria still hold:

- Use the existing import count for all three, with no new state beyond one number in the pending offer.
- Compare counts when the offer is answered, instead of clearing pending offers when an import commits. A Continue still
  in flight across the commit would store its offer after the clear and slip through.
- Keep the refusal's words in one place, the constant `CONFIG_IMPORT_IN_PROGRESS`, and reword it there. Add no second
  text and no branch that picks between two. Rename the constant if its name now misleads.

Out of scope:

- An agent's launch keeps the command shown on its approval card. The card is what the user approved (R-6CE4M), so an
  import that commits while the card is open does not refuse the launch for its custom agent. The recipe's scope is
  still checked after Allow. Do not change this; the rule text below states it.
- Adding an ordinary SSH host, and running setup again on an existing sandbox host. The first uses no recipe. The second
  has an environment host, which already blocks every import (R-CC2S1).
- A Delete or launch request that arrives after an import has committed. It acts on the configuration it finds.
- The desktop app, the wire protocol, the database schema and the import route's lock order.

## Implementation outline

One PR, titled as a `fix`. The existing mechanism is in `crates/farhelm-helm/src/environment/build.rs`:
`RecipeBuilds::import_generation()` gives the count to note, `Registry::ensure_not_imported(since)` refuses while an
import holds recipe admission closed or after one committed, and `ConfigImportAdmission::clear_unrecorded_failures()`
advances the count on commit only. Nothing about it needs generalizing.

1. **Custom-agent launches** (request, gap 3). In `ProvisioningService::start_session_environment`
   (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs`), note the count before `prepare_sandbox_launch`, which
   reads the custom agent. The comparison after the row is registered stays where it is. Fix the comment that explains
   where the count is noted.
2. **Recipe Delete** (request, gap 2). In `delete_recipe_owned` (`crates/farhelm-helm/src/environment/recipes.rs`), note
   the count first, before waiting for the registration lock and before `recipe_delete_refusal`. Give
   `RecipeBuilds::begin_delete` that count as a parameter and replace its own `importing` test with
   `ensure_not_imported`, mapped to `DeleteAdmissionRefusal::ConfigImport` as `start_definition` in
   `crates/farhelm-helm/src/tensorlake/build.rs` maps it to its own refusal. It stays in the same hold of the registry
   lock that marks the recipe as deleting. The 409 mapping exists. Update the other `begin_delete` callers, all of them
   tests or test helpers.
3. **Add sandbox offers** (request, gap 1). Give `TensorlakeAddPlan` the count, noted first thing in
   `probe_tensorlake_owned`, before it waits for a planning slot and before its first read of the API key or recipe. In
   `start_tensorlake_add`, for a new host only, call `ensure_not_imported` after `register_tensorlake_host`, first thing
   in the block whose failure already removes the row. The order matters: once the row exists it blocks an import, so a
   check before registering would leave a window. Session launches already do it this way. Say in the field's docs why
   reruns do not compare it. The checks before registration keep their own words: an import that dropped the recipe or
   cleared the API key is refused there, as today.
4. **Refusal text and comments made false.** Reword the shared refusal as settled above, and the doc on that constant,
   which defends the old words for work that overlapped a finished import. Then correct these, citing the rule IDs
   rather than restating the rules:
   - in `environment/build.rs`: the docs on `Registry::import_generation`, `ensure_not_imported` and
     `clear_unrecorded_failures`, where they say who is covered; and the doc on `DeleteAdmissionRefusal::ConfigImport`,
     which says the import is running right now;
   - in `environment/recipes.rs`: the comment at the top of `delete_recipe_owned` that lists what is refused before
     anything is cancelled;
   - in `provisioning/tensorlake_add.rs`: the comment in `start_tensorlake_add` that says catalog edits do not rewrite
     an offer and deletion revokes it (an import now does too);
   - in `provisioning/service.rs`: `config_import_activity`, which says an Add keeps its frozen definition across an
     import;
   - in `config_routes.rs`: the comment at the commit.
5. **Spec edits**, as listed under `### Must change`, in this same PR.
6. **Bookkeeping**, in this same PR: remove the `TODO.md` entry quoted above; remove
   `review_feedback_queue/trailing-add-sandbox-answer-survives-import.md` and its `INDEX.md` line
   (`review_feedback_queue/AGENTS.md`, "Lifecycle"; if `TRIAGE_OUTCOMES.md` has gained an entry for it, that entry
   graduates as that section says); and the changelog. This finishes an earlier fix, so while
   `releasing/changelog.d/config-import-recipe-build-race.md` is unreleased, extend it instead of adding a fragment
   (`AGENTS.md`, "Changelog fragments"). Add the three cases. Its "very short window" does not describe an Add sandbox
   question, which can stay open for minutes, and its "the text shown is the same" stops being true once the refusal is
   reworded. If that fragment has shipped by then, add a new one of kind `fixed`.

### Tests

`with_import_during` in `build.rs` runs a whole import, committed or refused, between a future's start and its first
store read, without sleeps. It polls the future once, so give it a future that reads the store itself rather than one
that hands the work to a spawned task: `delete_recipe_owned` or `probe_tensorlake_owned`, not their wrappers. A case
where the import falls between Continue and the answer does not need it: between an ordinary probe and an ordinary
answer, admit an import on the registry, call `clear_unrecorded_failures`, and drop the admission. In
`tensorlake_add_tests.rs`, `fixture()` gives the Tensorlake service its own registry until `bind_session_launch` runs,
so simulate the import on `f.tensorlake.builds()`, not on the harness state's. Cover:

- a custom-agent launch with an import committed while its definition is read: refused as a conflict, no environment
  row, nothing sent. Model it on `an_import_committed_while_a_launch_reads_its_recipe_refuses_the_launch` in
  `session_launch_failure_tests.rs`, and make sure it fails without step 1;
- a recipe Delete with an import committed during its first read: 409, the recipe still stored, no cleanup;
- an offer answered after an import committed: refused as a conflict, host rows unchanged, no provider call, and a
  second Continue and answer accepted. The nearest model is
  `a_recipe_deleted_while_its_creation_plan_is_offered_refuses_and_registers_nothing` in `tensorlake_add_tests.rs`;
- an offer whose Continue was itself overtaken by the commit: refused when answered. Only this case fails if the probe
  notes the count too late.

Optional, where they fit as an extra assertion or input in a test above or an existing one: an offer still accepted
after a refused import; a Delete that goes ahead after one; one of the offer cases submitted as a skip; and an agent's
launch allowed after an import committed under its open card, admitted with the card's command. Compare the refusal with
the constant, not with a copy of its words.

The existing tests that an offer survives a recipe edit must pass unchanged. Fold cases together where one test reads
better than two.

### Scope reassessment

The expected size is a few dozen lines of product code plus tests, rules and comments. A new lock, a persisted value, a
second counter, a change to the import route's order, or a change to the desktop app would be a substantial departure.
Before implementing one, run a fresh-context review at your own model and effort. Give it the request, the decisions,
this outline, the current diff and the proposed departure (what changed, why it is necessary, which simpler alternative
was ruled out), a private findings file, and this charter:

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

Repeated corrective reviews of the same component also call for this before another round of repairs. A close
reuse-versus-duplication call within the agreed scope is yours to make after the review; log it as a DECISION.
Sub-agents you give work to stay inside this outline: an unapproved mechanism is left unimplemented and reported back.

## Resume protocol

After the checkout check, and once you hold the plan's claim, invoke the `agent-resumeable` skill with the plan's
working log: `log.md` in the directory that `cargo xtask records path plan/config-import-remaining-guards` prints
(`plans/.agents/outside-files.md`, "Files outside the repository"). If the log exists, read all of it, compare it with
the open PRs and the repository, and continue from where the work stands. If it does not, this is a fresh start. Nothing
is logged beside the checkout.

## Execution mode

No-workhorse mode, the default for plans. Send no unit of your own decomposition to a weaker model or a lower effort
than your own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active when you start, stop it for this goal. Sub-agents at your own model and effort are allowed when they would finish
the work sooner at the same quality, though this change is probably too small for that to pay. If concurrent agents
could conflict, give them separate jj workspaces and merge the results yourself. You own the stack and the PR.

The review gate and the scope reassessment are not units of your decomposition. Neither are the sub-agents that
`plans/AGENTS.md`, "Sub-agents this file requires", lists (the resume check, the cold reads, the spec-compliance review,
and the user-facing text review at the model that file fixes): they are exempt from this section. Launch a sub-agent
natively when the harness has the model, and through `scode-harness-shellout` otherwise.

## PR discipline

Use the `jjstack` skill. One PR is expected, with the bookmark `plan/config-import-remaining-guards/01-import-guards`.
If you find a reason to split, keep a linear stack of small PRs, with each spec edit in the PR whose code makes the old
text false and the bookkeeping in the last one. Bookmarks are `plan/config-import-remaining-guards/<nn>-<short-name>`.

The base is `main@origin`, or this plan's own open PRs on a resume; never another plan's PRs. Set it up as
`plans/.agents/executing.md`, "Executing one plan", step 6 says, and stay on it: no rebase onto a newer `main` during
the run or before delivery. PRs stay drafts. Never mark one ready and never merge. When a PR needs correcting, including
one from an earlier run of this plan, restructure it instead of adding a correction on top. Never edit `plans/`.

Commit and PR text follow `AGENTS.md`, "Conventional Commits". Do not edit pages under `website/src/content/docs/` or
anything under `scripts/docs-shots/`. This change needs no `website/docs-notes.d/` note.

## Review gate

Before a PR is finished, have its changes reviewed by one fresh-context agent on **opus at high effort**. The maintainer
chose that reviewer for every PR of this plan, so it is an explicit demand for the model and effort. Its prompt names
the repository root, the commit range or bookmark, a findings file in your scratch directory, and carries this charter
in full, since the reviewer has no other context:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Include this file's acceptance criteria in the prompt. For test changes, also give it the full text of
`.agents/test-authoring.md`. Address what it finds before moving on. The spec-compliance review comes after this gate,
not before it.

## Validation

Choose checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and `.agents/validation.md`,
"Finishing work" plus the entries that apply. This is a helm-only Rust change with spec, Markdown and test edits, so
expect the affected `farhelm-helm` tests run through `python3 scripts/record-test-run.py`, clippy and formatting, the
test-sleep check, `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`, and
`python3 -B scripts/todo-picker.py check`. The reworded refusal is in-app text, so the user-facing text review runs
once, at step 11 of `plans/.agents/executing.md`. Do not run the whole battery. The live-install fence in `AGENTS.md`
applies throughout.

## Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's own watchdog, the
Deno script `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. Do not write another one.

- **Status file:** `farhelm-plan-config-import-remaining-guards-watchdog.json` in the parent directory of the executing
  checkout, derived as that skill's "Placing the files" describes. It never goes in the record's directory.
- **Watched paths,** each passed as `--path`: the checkout root, the home directory, `/tmp`, the status file's
  directory, your scratch directory, and any worktree or build directory you later create on another filesystem (restart
  the sampler to add one). The interval is 60 seconds, with the script's default alert levels.
- **Claude Code:** run `watchdog observe --status <file>` under one Monitor and
  `watchdog sample --status <file> --path <dir>...` under a second, both at the maximum timeout. When either expires or
  restarts, stop the other, arm both again with the observer first, then run `check`. An expiry is routine; a monitor
  exit is a monitoring failure.
- **Codex:** arm `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, then run `check` and carry on. After each callback, acknowledge it and arm a
  fresh observer. After a `STALE`, also stop the hung sampler through its handle, act on any alert in its output, and
  arm a new one. A `codex exec` session uses the fallback.
- **Acting on it:** on `ALERT`, `WORSE`, or a `check` that reports a shortage, stop launching work, remove worktrees and
  build caches this run owns, wait for or stop the job most likely responsible, and resume once `check` passes. If
  nothing you own frees enough, log it as a blocker and keep launches paused. On `STALE`, `ERROR`, a monitor exit or a
  failing `check`, pause launches, stop a hung sampler before starting another so that two never write the same file,
  and resume once `check` passes. A sampler that dies again before writing a sample, or a source still unreadable after
  a restart, is logged as a blocker and retried at the next natural boundary. `RECOVERED` and `FRESH` need only a
  `check`. Run `watchdog check --status <file>` before every new workload and at natural boundaries.
- **Verification,** once per session before the real monitors, on throwaway status files in your scratch directory with
  `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its
  status file is reported as an exit; a sampler with `--stall-after 2`, watched by an observer armed first, gives
  `STALE` within two intervals of the missed sample. Stop the throwaway runs.
- **Fallback:** if neither mechanism exists or verification fails, log that, run the sampler as a plain background
  process, and rely on `check`. Do not poll the status file on a timer. Without `deno`, launches pause until it is
  installed.
- **Lifecycle:** log the monitor handles, status path, watched paths and mechanism, and include them in handoff notes.
  If the status file's heartbeat is still fresh at the start of a session, stop the earlier session's monitors through
  their logged handles, or else the `pid` in the file, before starting yours. Ignore callbacks from runs this session
  did not start. A resumed session runs `check` before its first launch. Stop your monitors when the plan closes.

## Decisions and the unattended fallback

Log major design decisions in the working log as you make them, labelled DECISION, with the alternatives, above all ones
that could reasonably have gone the other way.

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no optional question,
no offer of more work, no closing "should I also". Every fork is either yours to decide and log, or a block. Decide
routine implementation forks inside the agreed scope, and drop planner-invented machinery that the acceptance criteria
turn out not to need. Block, per `plans/.agents/executing.md`, "Executing one plan" (Blocking), when the remaining work
needs a material widening of scope, a weakened guarantee, a dropped acceptance criterion, or a rule change that needs
the maintainer and is not listed below. Finish independent authorized work first. A review finding or a log entry is not
authorization. Things worth knowing and possible follow-ups go into the report as statements.

If one of the three gaps turns out to be closed already on your base, keep its test, drop its code change, log it and
say so in the report. That is not a block.

## Done criterion

Every PR of the plan exists as an open draft and has passed its review gate, and the latest `## Decisions` entry in this
file, if there is one, is satisfied. Writing and delivering the report is your closing step under
`plans/.agents/executing.md`, not part of the goal. Merging is not yours.

## Spec compliance

Reviewed at planning per `.agents/spec-compliance-review.md`. The execution-time review is the one
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 require; with one PR, a single review can cover both
as step 8 describes. `.agents/spec-compliance-review.md`, "Repeating a review", decides whether anything is reviewed
again. Verified local text and spec corrections do not restart the code review, scope reassessment or unaffected runtime
checks. A rule change not listed here that needs the maintainer is a block.

### Must honor

- R-DRTZS: the import's fixed lock order, its refusal of busy work without waiting, and that a refused import refuses
  only work that asked to start or register while it held recipe admission.
- R-CC2S1, R-YQD2C: an environment host or recorded recipe artifact blocks an import. The check after registration
  relies on this.
- R-TV26A, R-5YFKT, R-818J3, R-D49ES: the import route, its confirmation and what refuses it do not change.
- R-E9DEE otherwise: edits do not discard an offer, the offer is one-use and bounded, and a probe makes no API call.
- R-FPR86: using up a plan rechecks the facts it relied on before any planned action. The import count is one more fact.
- R-HW2HV, R-2BNDN, R-7QNC4, R-AFB81: a shown confirmation stays bound to its offer, skips are rechecked, and the next
  Continue gets a fresh plan.
- R-DMA03, R-QTTKZ, R-0YV8G, R-VH3G7: the row precedes billed work, a failed handoff removes it as never created, and
  reruns are unchanged.
- R-BQNDA, R-A55N7, R-AM4NQ: the reply, the offered limits and building from the confirmed definition are unchanged.
- R-MSEN9: a destructive confirmation authorizes only what the prompt said. This plan applies it to a Delete requested
  before the commit. A Delete requested after the commit is existing behavior and out of scope.
- R-NX2GG: a stale confirmation may still be answered as long as the helm refuses what is no longer valid. The offer
  refusal serves this rule.
- R-F64VS, R-4DGJ9: the conflict with the confirmed offer decision was raised with the maintainer and settled on
  2026-12-23. Every contract that repeats that decision is reconciled in the same PR. R-HW2HV, R-2BNDN, R-A55N7, R-AM4NQ
  and R-FPR86 stay true; R-DRTZS, R-E9DEE and R-S8BCN change.
- R-469ZQ, R-S8BCN, R-YYTZ3, R-6ZTX0, R-G6YCY, R-KF51V: Delete's lock, in-use check, admission, refusals and cleanup
  keep their order. Only R-S8BCN's list of other 409s changes, below.
- R-4PAYJ, R-3C4T1, R-TBEXT, R-5ZPB9, R-CXHEN, R-25N6W: Delete's early local refusals, cleanup and final checks stay as
  they are. R-4PAYJ's list of early refusals already leaves out the import, so its text does not change.
- R-HGDWZ, R-55JHY, R-623VR, R-8B4V6: launch admission and consent scope are unchanged, and a custom agent is still
  compiled once, at admission.
- R-6CE4M, R-XC261, R-TQM8X, R-XRQAT, R-VC2HW: an agent's launch uses the launch and scope its card showed.
- R-VZZNA: the shared launch function also serves agents' launches. Check that path when changing it.
- R-327ED, R-WEF8J, R-88QNM: build admission, definition mismatch warnings and failed place checks are unchanged.
- R-0GZCQ: every refusal reaches the user as a concrete, actionable error.
- R-R73TB, R-CMWST, R-H9ZJQ, R-7NVTN, R-S6GA7: no error-code reinterpretation, per-provider branch, sweep or cancellable
  accepted work is introduced.

### Must change

The maintainer confirmed the new R-DRTZS and R-E9DEE texts on 2026-12-23. Use them word for word. The R-S8BCN edit was
not put to the maintainer: it follows directly from the request.

**R-DRTZS** (`crates/farhelm-helm/INTERNALS.md`). Confirmed with the maintainer. Its Add offer part needed that; the
Delete and custom-agent parts also follow directly from the request.

Summary, current text:

> A recipe build, Rebuild or preparation that read its recipe, API key or SSH access before that commit, or an
> environment launch that read its recipe before it, is refused if it registers after it; an Add host offer keeps its
> frozen definition (R-E9DEE).

New text:

> Work that began before that commit and registers after it is refused: a recipe build, Rebuild or preparation, a recipe
> Delete, an environment launch (an agent's counts only once it starts, after its Allow), and a new host's Add sandbox
> offer whose Continue began before it, whether answered or skipped (R-E9DEE).

Detail, current text (end of the first paragraph):

> The same goes for an environment launch that read its recipe before the commit and registers its environment after it.
> An import that ends refused refuses only work that asked to start or register while it held recipe admission. The
> check for an import that has already committed does not cover a recipe Delete, or an Add host offer, which keeps the
> definition it froze (R-E9DEE).

New text:

> The same goes for an environment launch that began before the commit and registers its environment after it, since it
> reads its custom agent and recipe in between; for a recipe Delete that was requested before the commit and had not yet
> closed the recipe's admission, which would otherwise delete an imported recipe of the same name; and for a new host's
> Add sandbox offer whose probe began before the commit, however much later it is answered or skipped. An agent's
> environment launch is checked only once it starts, after its Allow and the checks that follow it. It keeps the command
> its approval card showed (R-6CE4M) and reads the recipe again, held to the scope on the card (R-XRQAT), so an import
> that commits while the card is open does not by itself refuse it. A setup rerun needs no check, since its environment
> host blocks every import (R-CC2S1). An import that ends refused refuses only work that asked to start or register
> while it held recipe admission.

Add the new tests to its `enforced_by`.

**R-E9DEE** (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`). Confirmed with the maintainer, since it narrows the
2026-12-21 decision that an offer keeps its recipe.

Summary, current text:

> A Tensorlake probe checks key, recipe and alias locally and freezes recipe, size and sandbox name in a bounded one-use
> plan covering ownership and permitted billed work, with no API call; it may create Farhelm's SSH key when missing,
> under R-XJC7V's condition that the UI says so.

New text:

> A Tensorlake probe checks key, recipe and alias locally and freezes recipe, size and sandbox name in a bounded one-use
> plan covering ownership and permitted billed work, with no API call. Recipe edits leave the plan usable, but a new
> host's plan is refused if a configuration import committed after its probe began, or holds recipe admission closed
> when the host is registered (R-DRTZS). The probe may create Farhelm's SSH key when missing, under R-XJC7V's condition
> that the UI says so.

Detail, current sentence:

> Consumption checks eligibility against current facts, keeps the frozen definition despite later edits, and honors the
> recorded host’s recovery facts.

New text:

> Consumption checks eligibility against current facts, keeps the frozen definition despite later edits, and honors the
> recorded host’s recovery facts. For a new host it is refused when a configuration import committed after the probe
> began, or holds recipe admission closed when the host is registered (R-DRTZS): the recipe now under that name can be
> another installation's, and the build would be recorded on it. A new probe offers the current recipe.

Add the new offer tests to its `enforced_by`.

**R-S8BCN** (`crates/farhelm-helm/src/environment/CONTRACT.md`), detail only. Follows directly from the request.

Current sentence:

> The marker (`HelmMarker::RecipeInUse`) tells it apart from the route's other 409s: a capture to confirm, cleanup that
> failed, a Delete already running, a configuration import in progress.

New text:

> The marker (`HelmMarker::RecipeInUse`) tells it apart from the route's other 409s: a capture to confirm, cleanup that
> failed, a Delete already running, a configuration import that holds recipe admission closed or that committed while
> the Delete was being admitted (R-DRTZS).

**History** (`spec-lore/crates/farhelm-helm/src/tensorlake/HISTORY.md`, "Decisions"). Add a dated entry citing R-E9DEE
and R-DRTZS that records the maintainer's 2026-12-23 decision that an import makes an open Add sandbox offer unusable,
and says the 2026-12-21 decision about edits stands. No rule is retired, no rule ID is added, and no rule text changes
beyond these three.

### Planning checklist of concerns

- R-3BX7G (supervisor wire): no. Only helm admission changes; no message, stored launch or protocol version.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. The count and the offers live in the helm's memory and are gone after a restart, as
  today. No schema, file format or default changes.
- R-QMPWJ (running sessions): no.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no. The refusals use existing 409s, and nothing matches on the reworded text.
- What survives a restart: no.
- The CLI agents are taught, or what they see: no new command or flag. A refused environment launch already reports this
  error.
- An outbound connection, credential flow, trust decision or destructive action: yes, narrowly. Recipe Delete is
  destructive, and it only gains a refusal. An offer authorizes billed work, and it only becomes easier to refuse.
  Contracts opened: `CONTRACT/destructive-consent.md`, `CONTRACT/tensorlake-hosts.md`,
  `CONTRACT/environments-recipes.md`, `crates/farhelm-helm/src/environment/CONTRACT.md`.
- Per-harness or per-provider branches: no.
- Manifests: no new file, dependency or product part is expected.

## Release note

No release note needed.
