# Goal: a provider-neutral idea of where a new environment goes, in templates, the remembered default and launch checks

You are the executing agent. This file is self-contained: you have none of the planning conversation. It is run under
`plans/.agents/executing.md`, "Executing one plan", whose steps govern claiming, pushing, blocking, delivering and
closing. Where this file cites an instruction file, follow that file as it stands when you run.

This plan runs after `sandbox-launcher-polish` has landed. That plan makes New sandbox always available in the launcher,
which removes the last reason the launcher's place defaults differ by provider, and it edits the same functions. If your
base does not have it, block with that as the reason.

## The checkout

The goal runs inside a checkout of the project, which is the GitHub repository `scode/farhelm`. The checkout is the
nearest Git worktree or jj workspace containing your working directory (the innermost one; a `.git` file counts). Your
first action is to confirm that one of its remotes points at that repository. If none does, stop before the resume
protocol, write nothing (the log included), and say that the goal has to be started from a checkout of the project. Do
not try an enclosing checkout instead. Every project path below is relative to that checkout's root.

Read the state of `main`, bookmarks and PRs when you start. Line numbers are left out on purpose; find the named
functions.

## The goal

A new environment is a recipe at a place: today the Tensorlake account, or a container host. Much of the shared code
still thinks in "container hosts, or else Tensorlake". Adding a third provider, or a second kind of place, would mean
finding each such spot. Three of them are named here: replace each with the place itself, or with what the helm already
has per provider. The fourth item is about the agent CLI, whose default stays and whose refusal gets better.

1. **Templates.** Applying a template checks that its place exists only when the place is on a host. The desktop app
   lists the account place among the places it knows. The helm's two callers leave it out, and pass only because of that
   exception.
2. **The remembered container host.** The preference that gives New container its default is a container-host number.
3. **Launch and setup checks that name Tensorlake in shared code.** An agent launch passes the Tensorlake account into a
   generic provider method. The refusal to let an agent remove a sandbox host, and the guard that keeps an unfinished
   sandbox from being set up as an ordinary SSH host, are written for Tensorlake at places that serve every provider.
4. **A container-only recipe with no host named.** `farhelm agent create --recipe NAME` without `--container-host` means
   a Tensorlake sandbox. A recipe that only containers can run is therefore refused, but a missing API key is reported
   first, and no refusal says that `--container-host` is what's missing.

This plan is Wave 3's second half of the linked effort.

### Acceptance criteria

Behavior that changes:

- `farhelm agent create --recipe NAME` with no `--container-host`, for a recipe whose base cannot run in a Tensorlake
  sandbox, is refused before any card, whatever state the Tensorlake account is in. The refusal names `--container-host`
  and `farhelm agent hosts`.
- `farhelm agent create --help` and `farhelm agent instructions` say that such a recipe needs `--container-host`.
- Probing an unfinished sandbox through ordinary SSH setup is still refused, now in the words that updating it already
  gets. The row of an unfinished container, whose destination is no SSH endpoint (R-EH3SH), is refused there too.

Behavior that must not change:

- Without `--container-host`, every other recipe goes to a Tensorlake sandbox, or is refused with what is wrong. Farhelm
  never picks a container host that nobody named.
- Every accepted and refused template application, in the launcher, quick launch, the Templates editor, and agent and
  CLI creates, with the same words.
- New container's default host, in the launcher and in the Templates editor, which starts on the first container host
  and ignores the last one used. Where the last one is stored and what an upgrade keeps do not change either. An export
  still leaves it out, and an import still keeps this installation's own.
- `--container-host`, `--recipe`, `--host` and their combinations, what a named container host does or is refused for,
  and the request the CLI sends.
- An agent launch with no local SSH key is refused before a card. An agent's removal of a sandbox host is refused before
  a card. An unfinished sandbox cannot be adopted, probed or updated through ordinary SSH setup.

Shape:

- The spots above contain no provider name, provider comparison or container-host special case outside the provider
  implementations and the exhaustive methods on place, provider, recipe base, host kind, binding and handle. The store's
  reading and writing of its own container-host column is one of those implementations. Two mappings stay, because they
  are what the input means: an old template with only a recipe is a Tensorlake sandbox, and in an agent's
  `create --recipe` a named `--container-host` is a container host and an absent one is the Tensorlake account. The new
  refusal's words belong to the second.
- In the helm, no provider-generic signature takes the Tensorlake account. In the desktop app the launcher passes the
  account as its own availability type by design; leave that alone.

## Decisions already made

The request, verbatim from `TODO.md`, "Plan follow-ups":

> **Wave 3: provider-neutral template placement, CLI defaults, and latent launch cleanup.** Replace binary
> `container_hosts` vs. `TensorlakeAccount` placement in templates (`apply_template`),
> `Preferences::last_container_host`, and the agent CLI's `--container-host` default (coordinating with v2
> agent-requested hosts so the CLI changes once), and clean up the remaining latent admission/launch leaks
> (`ProviderHandle::preflight_agent_launch`, `remove_host_for_agent` wording, and `probe_owned`'s synthetic-destination
> / copied-state guard). From plan `recipe-maintenance`.

The related later item, also from `TODO.md`:

> **Agent-requested Tensorlake hosts.** Let an agent request a host by naming an existing recipe, behind the user's
> approval.

The maintainer selected this entry for planning without further instructions.

Settled with the maintainer on 2026-12-23:

- When an agent names a container-only recipe and no container host, Farhelm keeps refusing and says how to fix it. The
  alternative was to start it on the container host New container would pick. This settles the entry's "CLI default": it
  stays a Tensorlake sandbox. The maintainer confirmed the sentence R-VZRF9 gains, word for word as "Must change" has
  it.
- The plan's work needs no release note.

Constraints from the repository and the effort:

- `AGENTS.md`, "Code rules", and R-48XTJ, R-0GR9Q, R-H9ZJQ: exhaustive provider and place methods, no comparisons,
  `matches!` or wildcard arms in shared code. Read the map in `crates/farhelm-helm/src/environment/mod.rs` first.
- R-C2J4H: the desktop app's provider wording stays in `crates/gui/farhelm-gui/src/environment_ui.rs`. The helm's
  belongs in its environment module.
- R-ZZXEG, R-ZD671: a flag agents were taught stays accepted and keeps its meaning.
- R-6A9D5: hosts the user owns are Tensorlake only. A later host request therefore names a recipe and nothing else, and
  needs no place flag. Nothing here has to be shaped for it.
- The effort's rules: no new per-provider column on `hosts`, heavy storage migrations wait until a third provider is
  actually built, and `farhelm-supervisor` learns nothing about provider lifecycle.

Planner's proposals, which you may change with a logged DECISION if the acceptance criteria still hold:

- No new `--place` flag. Two spellings for one choice would have to be taught and kept, for a set of places that has two
  members.
- One shared function beside `Place` in `farhelm-proto`: every place that exists, given the container hosts. The rule
  for where a new environment starts in the desktop app stays in the app, its only user.
- The preference's type changes and its storage does not. The app receives a list of last places with at most one per
  provider. The store fills it from the existing `last_container_host` column. Only a provider with several places ever
  needs an entry, and there is one. A third provider with several places would need its own storage, and that is when to
  write a migration. The launch history cannot replace the column: it is trimmed to its newest 100 entries.
- The three launch and setup checks reuse what the helm has: `CreationPolicy::session_reason`, the guard in
  `plan_update_owned`, and wording by `ProviderKind` as `suspended_refusal` does it. No trait method is added.
- An account place counts as existing whether or not the account is set up, as today. A template names a place, and
  readiness is the launch's refusal.

Out of scope: other shared text that says "sandbox or container" (it is true of both providers and names neither),
per-provider columns that already exist, agent-requested hosts, and every item the effort brief leaves for later waves.

## Implementation outline

Two PRs. Line numbers are left out on purpose; find the named functions.

### PR 1, `01-known-places` (a `refactor`)

1. Add the shared function beside `Place` in `crates/farhelm-proto/src/environment.rs`. Build the list by going through
   `ProviderKind::ALL` with an exhaustive match that says which places each provider has, so that a new provider cannot
   be left out without a compile error (R-48XTJ).
2. In `crates/farhelm-proto/src/launcher.rs`, `apply_template` refuses any place missing from
   `TemplateContext::known_places`, account places included: its condition on `place().host()` goes. Say in that field's
   docs that a caller that can place a session in a new environment lists every place that exists, ready or not, and
   that `farhelm spawn`, which keeps its own host, lists none. R-Q9RWS gains the same statement.
3. The helm builds the same list twice, in `plan_environment_create` and `resolve_agent_create`
   (`crates/farhelm-helm/src/agent_requests.rs`). Both use the shared function, and so does `check` in
   `crates/gui/farhelm-gui/src/templates/apply.rs`, in place of its filter. `farhelm spawn` passes no places and no
   recipes on purpose, and keeps doing so. It holds its host fixed, and that refusal comes first. The docs of
   `Placement` and `resolve_placed` (`crates/farhelm-helm/src/agent_launch.rs`) and of `plan_environment_create` speak
   of "container places"; the lists now hold every place.
4. In `crates/farhelm-proto/src/ui_channel.rs`, `Preferences::last_container_host` becomes `last_places`, a list of
   `Place`. `read_preferences` in the store fills it from the existing column. `record` in
   `store/environment_history.rs` keeps writing that column through `Place::container_host`, as it does now. No schema
   version, migration, column list or bundle rule changes; the bundle code only follows the field's new name. Say at the
   decoding that the column holds the one provider with several places. The app attaches only to the helm from its own
   build (R-RH35H: the embedded helm serves only its own window), so the renamed field needs no compatibility handling.
   A client still cannot write it.
5. `environment_choices` in `launcher/destination_rows.rs` collects places and picks each provider's default with one
   function there: the last place used while it is among the places offered, else the first offered.
   `ProviderUi::launch_place` and `ProviderUi::template_place` go. Two differences stay with the caller:
   - The launcher offers the usable container hosts, and the account place always, as `sandbox-launcher-polish` left it.
     The editor offers every place.
   - The launcher passes the last places. The editor passes none, so New container in a template still starts on the
     first container host (R-JWW47).

   Correct the docs that name the two methods: the module docs of `environment_ui.rs`, `launcher/destination_rows.rs`
   and `launcher/view/placement.rs`. The docs of `new_container_shows_its_rows_with_unusable_hosts_disabled` in
   `launcher/environment_view_tests.rs` quote R-2D97P's old sentence. Replace the quotation with "R-2D97P: New container
   starts on the last container host used while it is usable, else on the first usable one;".
6. Spec edits, all under "Must change": R-2D97P's wording, R-Q9RWS, the test on R-JWW47, and the rule IDs the manifest
   of `crates/farhelm-proto/src/launch` gains.

### PR 2, `02-launch-checks` (a `fix`)

1. **The refusal that names the flag.** In `plan_environment_create`, an explicit recipe without a container host still
   means the Tensorlake account. Look up that recipe's stored base there, and when `RecipeBase::supports` says that the
   place's provider cannot run it, refuse: before the templates are applied, before the account is looked at and before
   any card. An unknown recipe falls through to the refusal it gets today. A named container host that cannot run the
   recipe keeps today's "cannot run there" words, and so does a recipe that comes from a template. Suggested words:
   "recipe "web-dev" cannot run in a Tensorlake sandbox. To run it in a container, name the host with --container-host,
   using a name from farhelm agent hosts. Nothing was started."

   Say it before the attempt too:
   - `crates/farhelm/src/main.rs`, `--recipe`. Suggested: "Create the session in a new sandbox or container built from
     this recipe, behind a card that always asks; a Tensorlake sandbox unless --container-host is given, which a recipe
     that runs only in a container needs. Folder is the new home (--gh clones there)."
   - One sentence in the paragraph on `create --recipe` in `crates/farhelm/src/agent_instructions.rs`. How taught text
     reaches agents, and what stays accepted, is in `crates/farhelm/src/agent/CONTRACT.md` and
     `SHARED/running-sessions.md`.

   The help of `--container-host` and the docs of `AgentVerb::CreateEnvironment` stay true and are not edited.
2. **The agent launch's key check.** Tensorlake's `places()` (`crates/farhelm-helm/src/tensorlake/hosts.rs`) fills
   `creation.session_reason` when Farhelm's SSH key is not ready, with the words agents get today. They differ from the
   app's words in `places_for_gui`, so give them their own constant beside those. `launch_environment_for_agent` already
   finds that place: it keeps the reason and refuses with it where `preflight_agent_launch` runs now, after the recipe
   and request checks. Then remove `ProviderHandle::preflight_agent_launch`. A failed read of the account settings must
   not make `places()` itself fail, because the launch task and other callers use it too; report it in `session_reason`
   as well, with the existing unreadable-account words. `reason` keeps coming from the API key alone, since the launch
   task refuses on it. Nothing here creates a key (R-DMAPJ). The launch task ignores the new reason: `ensure_prepared`
   checks the key itself.
3. **Host removal by an agent.** `remove_host_for_agent` keeps its condition and its position before any card. Its words
   come from a function over `ProviderKind` beside `suspended_refusal` in `crates/farhelm-helm/src/environment/mod.rs`,
   given `row.kind.environment_provider()`, which is set for exactly the kinds whose removal deletes a machine.
   Tensorlake's words stay as they are. The container words cannot be reached today and need no test. Name the function
   in that file's module docs, in the list of text the helm writes per provider: those docs are the map R-0GR9Q refers
   to. The comment above the refusal says that agents cannot request a sandbox either. They can (R-VZRF9), so correct
   it: what agents may not do is delete one.
4. **The setup guard.** `plan_update_owned` in `crates/farhelm-helm/src/provisioning/service.rs` already refuses an
   environment host whose install coordinates are missing, in the provider's words. Move that block into one helper and
   call it from `probe_owned` too, in place of its Tensorlake-only check and at the same point, so the refusals of
   suspended, changing and deleting environments keep their order around it. Keep the comment there that says why
   discovery must not adopt such a host. The probe's refusal then reads "initial Tensorlake setup has not passed the
   supervisor state check; run setup again to continue". Leave the store's second check alone
   (`HostKind::require_discovered_install_admission`): it is already exhaustive, and stricter for containers.
5. The edit to R-VZRF9 with its history entry, R-7S8S4 in the manifest of `crates/farhelm-helm/src/agent_requests`, a
   changelog fragment, and removal of the `TODO.md` entry quoted first under "Decisions already made".

### Tests

- `farhelm-proto`: the list of places with and without container hosts; and `apply_template` refusing an unlisted
  account place and accepting a listed one. Existing tests that relied on the account place passing now list it.
- GUI: a table for the default rule, with a last place that is not offered while others are, and several places with no
  last place. The template, editor and `new_container_defaults_to_the_last_container_host` tests pass with only their
  setup changed. `entering_an_environment_chooses_its_first_recipe_and_place` in `templates/editor_tests.rs` gains a
  remembered container host that is not the first, and still starts on the first.
- Store: `environment_history_raw_create_remembers_place_without_a_recent_setup` reads the new field, still refuses a
  client's write of it, and gains a sandbox launch that leaves the remembered container host alone.
- Agent requests, the place list of an ordinary create: a recipe template for the Tensorlake account, stacked under a
  later template that names an installed host, still creates the session on that host. `resolve_agent_create` has to
  list the account for that, which the `apply_template` tests do not reach.
- Agent requests, the new refusal: a recipe for containers only with no host named, once with no API key saved and once
  with the account ready. Both name `--container-host` and `farhelm agent hosts`, and neither shows a card.
  `a_recipe_that_cannot_run_there_is_refused_without_a_card`, the case with a named host, passes unchanged.
- Agent requests, launch checks: `tensorlake_agent_launch_with_no_local_key_refuses_before_the_card` and
  `host_remove_refuses_a_tensorlake_host_without_a_card` pass unchanged.
- Setup guard: the case in `tensorlake_add_tests.rs` that probes a copied sandbox by its SSH destination passes
  unchanged.

### Scope reassessment

Most of this is replacing one shape with another, or a second copy with the first. A database migration, a new CLI flag,
a changed wire request, a container host chosen for an agent, a new provider trait method, a general "place
capabilities" type, or renaming existing Tensorlake tables and routes would be a substantial departure. Before
implementing one, run a fresh-context review at your own model and effort. Give it the request, the decisions, this
outline, the current diff and the proposed departure (what changed, why it is necessary, which simpler alternative was
ruled out), a private findings file, and this charter:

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
working log: `log.md` in the directory that `cargo xtask records path plan/sandbox-template-places` prints
(`plans/.agents/outside-files.md`, "Files outside the repository"). If the log exists, read all of it, compare it with
the open PRs and the repository, and continue from where the work stands. If it does not, this is a fresh start. Nothing
is logged beside the checkout.

## Execution mode

No-workhorse mode, the default for plans. Send no unit of your own decomposition to a weaker model or a lower effort
than your own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active when you start, stop it for this goal. Sub-agents at your own model and effort are allowed when they would finish
the work sooner at the same quality. If concurrent agents could conflict, give them separate jj workspaces and merge the
results yourself. You own the stack and the PR.

The review gate and the scope reassessment are not units of your decomposition. Neither are the sub-agents that
`plans/AGENTS.md`, "Sub-agents this file requires", lists (the resume check, the cold reads, the spec-compliance review,
and the user-facing text review at the model that file fixes): they are exempt from this section. Launch a sub-agent
natively when the harness has the model, and through `scode-harness-shellout` otherwise.

## PR discipline

Use the `jjstack` skill. Two PRs are expected, with the bookmarks `plan/sandbox-template-places/01-known-places` and
`plan/sandbox-template-places/02-launch-checks`. Keep the stack linear if you find a reason to split further, with each
spec edit in the PR whose code makes the old text false and the `TODO.md` removal in the last code PR. Bookmarks are
`plan/sandbox-template-places/<nn>-<short-name>`.

The base is `main@origin`, or this plan's own open PRs on a resume; never another plan's PRs. Set it up as
`plans/.agents/executing.md`, "Executing one plan", step 6 says, and stay on it: no rebase onto a newer `main` during
the run or before delivery. PRs stay drafts. Never mark one ready and never merge. When a PR needs correcting, including
one from an earlier run of this plan, restructure it instead of adding a correction on top. Never edit `plans/`.

Commit and PR text follow `AGENTS.md`, "Conventional Commits". Do not edit pages under `website/src/content/docs/` or
anything under `scripts/docs-shots/`.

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
"Finishing work" plus the entries that apply. Expect the affected `farhelm-proto`, `farhelm-helm`, `farhelm-gui` and
`farhelm` tests through `python3 scripts/record-test-run.py`, clippy and formatting, the test-sleep check,
`python3 -B scripts/spec-for check` (two manifests gain rule IDs), `python3 releasing/check-changelog.py format` and
`python3 -B scripts/todo-picker.py check`. No golden should change; one that does is a regression. Setting up a host can
now show a different refusal and the CLI's help changes, so run the user-facing text review once, at the end of the plan
(`.agents/user-facing-text-review.md`). The live-install fence in `AGENTS.md` applies throughout.

## Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's own watchdog, the
Deno script `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. Do not write another one.

- **Status file:** `farhelm-plan-sandbox-template-places-watchdog.json` in the parent directory of the executing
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

If part of the request turns out to be done already on your base, keep its test, drop its code change, log it and say so
in the report. That is not a block.

## The effort

This is an ordinary code plan, so do not edit the effort brief. Leave its `Status:`, direction, existing decisions, the
`## Review of sandbox-template-places` section and any new `TODO.md` entries to plan review. In the delivery report,
reassess the effort: what you learned, any shared code you met that still assumes two providers, and whether the next
wave (the Settings tabs, the setup wizard and Tensorlake leaving Experimental) looks ready to plan, how much of it to
take on at once, or whether to stop. Build nothing from the brief that this file does not ask for.

## Done criterion

Every PR of the plan exists as an open draft and has passed its review gate, and the latest `## Decisions` entry in this
file, if there is one, is satisfied. Writing and delivering the report is your closing step under
`plans/.agents/executing.md`, not part of the goal. Merging is not yours.

## Effort

`efforts/disposable-environments-and-tensorlake-v1.md`

## Spec compliance

Reviewed at planning per `.agents/spec-compliance-review.md`. The execution-time review is the one
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 require. `.agents/spec-compliance-review.md`,
"Repeating a review", decides whether anything is reviewed again. Verified local text and spec corrections do not
restart the code review, scope reassessment or unaffected runtime checks. A rule change not listed here that needs the
maintainer is a block.

Confirmed by the maintainer: the sentence R-VZRF9 gains, word for word. Every other change below follows from the
request or only states what already holds, and needed no question.

### Must honor

- R-7M02H, R-V8Z4G, R-7K4D5, R-JF35D, R-9BKGJ: flags and their combinations, recipe templates through `--template`,
  every mention of a flag kept in step, and a folder as the new home.
- R-ZZXEG, R-A2BX8, R-ZD671, R-V6CP2, R-0M53W: taught commands stay accepted and keep their meaning, and the manual's
  verb list stays generated.
- R-GHTWC, R-4DZPF, R-VC2HW, R-6CE4M, R-XRQAT, R-623VR, R-YKJJ5: an agent's environment launch always asks, and the card
  shows what will be admitted.
- R-TQM8X, R-PZPBN, R-0GZCQ: a launch the helm can already refuse gets no card, the helm rather than clap says which
  flag is missing, and the refusal can be acted on.
- R-8K281: `Unavailable` means that nothing holds the request. The key refusal keeps that kind, since nothing was
  started.
- R-5A0QJ, R-GHG95, R-62WE3, R-BHMV9: the agent request keeps its shape and meaning: a recipe and, for a container, the
  container host's display name.
- R-M0J81, R-BKQQT, R-WH3TY, R-W3J69, R-93YW1: a named host is resolved by the display name `farhelm agent hosts`
  prints, and an ambiguous one is refused.
- R-2YMN1: agents on other hosts cannot target a session-owned host entry, with `--container-host` either.
- R-Y6BQB: such entries stay out of those agents' host listings, which the new refusal points to.
- R-45WQF: a container's session-owned host is no template destination, so the shared place list leaves it out.
- R-CWJ7Q, R-4XR99: what makes a container host unusable in the launcher, and that admission reads each provider's
  availability directly.
- R-1Z1R5, R-4FDET: `farhelm spawn` keeps its own host and refuses a template that sets one.
- R-8AECG: where a create lands. A spawn refuses a template's host through the launcher's host-fixed rule.
- R-428V4, R-DMAPJ, R-HGDWZ, R-55JHY, R-XJC7V: what a sandbox launch needs. Checking for the key never creates it.
- R-KEW1Q, R-Q83K2, R-P0J9P, R-8WQ9G, R-53E06: keyed, `--conversation` and confined requests are refused before a place
  is looked at.
- R-CPHK4, R-YJGJ9, R-NEFS8, R-PQX7A, R-4M20R: what agents may read and write in templates, how a template holds a
  recipe, and that a clone keeps its source's place.
- R-RHA5A, R-43XN2, R-94924, R-AZKKN, R-M72RW, R-82KPV, R-DSP39, R-CM2KA, R-P14BV: recipe and place stay together, and
  one shared function applies a template, all or nothing, the same from every origin.
- R-WKNSN: the helm applies templates and flags through the function the app uses, so the CLI and the launcher agree.
- R-GGHZ4: templates stack and the later one wins, so an ordinary create can meet a recipe template and needs every
  place.
- R-N5PTQ: a template names an ordinary host by its install identity. An environment target does not use that field.
- R-JWW47, R-6E2MM, R-W2PMD, R-B0KFE: what the editor and the launcher offer. The editor starts on the first container
  host.
- R-2D97P: New container's default does not move. Only the rule's wording changes.
- R-WF938: New beside an environment session preselects that session's recipe and place, not the default.
- R-9E7MH: a recent setup keeps its own recipe and container host, and a missing one stays unavailable.
- R-0S4WZ, R-DA72H: which launches teach the remembered container host. An agent's never does.
- R-4VQPH: the launch history comes from the user's submitted selection.
- R-91NWJ, R-7S8S4, R-24Q9F, R-H806G, R-ZXC3S, R-M5KBT: an agent never deletes a sandbox by removing its host, and what
  else a host removal does or refuses stays.
- R-GPVEN: a host verb resolves its host, and refuses this machine and the asking session's own, before any card.
- R-HTK3H, R-W601X, R-1435D, R-DMMTA, R-C4QBW, R-WP8W5, R-EH3SH: the setup guard, what it protects, and the refusals
  around it. A container row's destination is not an SSH endpoint.
- R-HMYCS: saved prepared facts are not install coordinates, so nothing dials an unfinished sandbox.
- R-VJ73V: the Tensorlake executor admits with one explicit write and imports no discovered identity.
- R-VH3G7: a setup probe refuses a suspended, changing or deleting sandbox before it touches the key or saves an offer.
- R-0JSSM: adding a destination that already has a host entry is refused before anything contacts it.
- R-NDRWS: the three points at which Add refuses a taken destination or alias stay where they are.
- R-6A9D5, R-M6SGN, R-88WM4, R-A4RH6, R-QDM1V, R-KKFCJ: which hosts users own, which providers a recipe base supports,
  and which hosts can hold environments.
- R-48XTJ, R-0GR9Q, R-H9ZJQ, R-C2J4H, R-YVY2M, R-8HBF7, R-WVPRC: the provider boundary, its map, and readiness per
  recipe and place.
- R-YDKKK, R-YQD2C, R-5YFKT, R-3F6RH, R-XQSR9, R-CC2S1: what a configuration bundle carries. An export leaves out the
  remembered container host, and an import keeps this installation's own.
- R-0SDB4, R-ZV6NH, R-6R5W6, R-A39SS, R-QSAZ4, R-5MTN3, R-SHJD9, R-ZE775, R-RH35H: one shared, pushed preferences row
  that only the app embedding the helm reads.
- R-F64VS, R-SMCM7: how the maintainer's answer is recorded and protected.

### Must change

**R-VZRF9** (`CONTRACT/agent-cli-environments.md`), detail only, in PR 2. Confirmed by the maintainer on 2026-12-23. The
summary stays.

Current text:

> The environment is built from that recipe. The container host is named by the display name `farhelm agent hosts`
> reports.

New text:

> The environment is built from that recipe. The container host is named by the display name `farhelm agent hosts`
> reports.
>
> Without `--container-host`, a recipe whose base cannot run in a Tensorlake sandbox (R-88WM4) is refused before any
> card, whatever state the Tensorlake account is in, and the refusal names that flag and `farhelm agent hosts`.

Add the new test to its `enforced_by`.

**R-2D97P** (`CONTRACT/launcher-flow.md`), in PR 1. Follows from the settled behavior: Farhelm remembers one container
host, and "last usable host used" could be read as the most recent of several. The default does not change. Summary,
current text:

> New container shows Recipe and Container host (default: last usable host used, else first usable); unusable-Podman
> hosts are disabled with a reason, and a note says if the recipe builds on first launch.

New text:

> New container shows Recipe and Container host (default: the last container host used while it is usable, else the
> first usable one); unusable-Podman hosts are disabled with a reason, and a note says if the recipe builds on first
> launch.

Detail, current sentence:

> New container shows Recipe and Container host, defaulting to the last usable container host used, then the first
> usable one.

New sentence:

> New container shows Recipe and Container host, defaulting to the last container host used while it is usable, else the
> first usable one.

Add the new table test of the default to its `enforced_by`.

**R-Q9RWS** (`crates/farhelm-proto/src/launch/CONTRACT.md`), in PR 1. Follows from the request: the check of a
template's place covers every place, so a caller that can create new environments owes it a complete list. Users see no
change. In the summary, current text:

> undeclarable command agents, fixed or unknown hosts.

New text:

> undeclarable command agents, fixed or unknown hosts, and a recipe or place the caller did not list (a caller that can
> create environments lists every existing place, the Tensorlake account included).

In the detail, current text:

> On the Command tab it also refuses a shell or directly integrated agent such as Antigravity (Farhelm) as a declaration
> (R-YHNGN).

New text:

> On the Command tab it also refuses a shell or directly integrated agent such as Antigravity (Farhelm) as a declaration
> (R-YHNGN). `apply_template` also refuses a new environment whose recipe or place the caller did not list. The
> Tensorlake account is a place like any other, so a caller that can place a session in a new environment lists every
> place that exists, ready or not. `farhelm spawn`, which keeps its own host (R-1Z1R5), lists none.

Add the new `apply_template` test to its `enforced_by`.

**R-JWW47** (`CONTRACT/launcher-flow.md`), in PR 1. The text stays. Its `enforced_by`, now only `review`, gains
`test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::entering_an_environment_chooses_its_first_recipe_and_place`
and keeps `review`, since the test does not cover the whole rule.

**Manifests.** In PR 1, `implements_rules` in `crates/farhelm-proto/src/launch/CONTRACT.md` gains `R-RHA5A` and
`R-43XN2`. `apply_template` already decided both. In PR 2, `implements_rules` in
`crates/farhelm-helm/src/agent_requests/CONTRACT.md` gains `R-7S8S4`, which `remove_host_for_agent` already decides.

**History.** In PR 2, at the top of "Maintainer-confirmed decisions" in `spec-lore/HISTORY.md`:

> - 2026-12-23 (R-VZRF9): the maintainer chose to keep refusing `farhelm agent create --recipe` when the recipe runs
>   only in a container and no container host is named, and to have the refusal say how to fix it. Starting it on the
>   host New container would pick was the alternative; that host can be the user's own machine, though the agent never
>   named it. Source: the planning questions page of the `sandbox-template-places` plan.

No rule is retired.

### Planning checklist of concerns

- R-3BX7G (supervisor wire): no. The agent request keeps its format, and an absent container host keeps its meaning.
  Contracts opened: `crates/farhelm-helm/src/agent_requests/CONTRACT.md`, `crates/farhelm-proto/CONTRACT.md`,
  `crates/farhelm-proto/src/launch/CONTRACT.md`.
- R-6D400 (terminal and agent host wire), R-RDJKN (release site and web), R-C5698 (installer and updater layout): no.
- R-ZM4W8 (persisted state): no. The column that remembers the last container host keeps its name, type and meaning. An
  export still leaves it out and an import still keeps this installation's value (R-YDKKK, R-YQD2C). Contracts opened:
  `crates/farhelm-helm/src/store/CONTRACT.md`, `CONTRACT/settings-and-preferences.md`,
  `CONTRACT/durability-and-upgrades.md`.
- R-QMPWJ (running sessions): no. Nothing that was accepted is refused, and no taught flag changes its meaning
  (R-ZD671). Contract opened: `SHARED/running-sessions.md`.
- What an older or newer component sees: an older CLI against a newer helm gets the new refusal. A newer CLI against an
  older helm gets today's. The preferences field that changes is read only by the app that contains the helm.
- What survives a restart: the remembered container host, as today.
- The CLI agents are taught, or what they see: yes, one refusal, one flag's help and one taught sentence. Contracts
  opened: `crates/farhelm/src/agent/CONTRACT.md`, `CONTRACT/agent-cli-environments.md`.
- An outbound connection, credential flow, trust decision or destructive action: yes, narrowly. The setup guard and the
  agent's host removal are protective checks, and they may only get stricter. Contracts opened:
  `crates/farhelm-helm/src/environment/CONTRACT.md`, `CONTRACT/tensorlake-hosts.md`.
- Per-harness or per-provider branches: removing them is the point; what remains is in exhaustive methods.
- Manifests: no new file or dependency. Two manifests pin three rules that their modules already decide, as "Must
  change" says.

## Release note

No release note needed.
