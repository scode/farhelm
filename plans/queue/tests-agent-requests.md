# Tests: agent requests to the helm

Nothing changes for someone using Farhelm today. Tests will notice later mistakes in how Farhelm answers agents'
`farhelm` commands that would slip past them now, and two checks that can never fail are removed.

## Goal

Each bullet names behavior that is right today, and what has to be true of the tests afterwards.

- An agent that lists the machines sees the machine it runs on marked, and no other. A helm that always marked the first
  row, the last row or this machine fails a test. The description of the end-to-end test claims only what its one
  machine can show.
- An agent in a sandbox or container cannot edit a saved template. Letting the edit through fails a test.
- An agent that lists templates sees the quick-launch mark and the number key of a template that has them, and neither
  on one that does not. Dropping or mixing them up fails a test.
- A copy of a sandbox or container session that has a GitHub repository shows that repository on its approval card.
- An agent on an ordinary machine cannot start a session in someone else's sandbox or container through a saved template
  that names that machine. It gets no card, and nothing is sent.
- On a machine that asks before YOLO launches, a launch whose choices look careful but whose command skips the checks is
  refused because of its command. The test shows first that its example counts as not YOLO.
- The tests of what Farhelm remembers from a launch no longer claim to check workspace trust through a value that is
  always empty.
- If the target machine reconnects while an agent's Stop waits for the user, the old Allow stops nothing.
- If the asking machine's connection goes away after the user's Allow but before Farhelm starts the action, the action
  is not carried out.
- When the user allows an agent's launch in a new container and it succeeds, the agent gets the ID of the new session.
- For a Tensorlake sandbox the user's Allow is enough to start the launch, also when automatic creation is off.
- Every new or strengthened test fails when the behavior it guards is broken on purpose, and passes on the unchanged
  product.

## Outcomes

All are `fix code`. None states a size limit; "about N lines" is an estimate that includes tests.

- `asking-host-marker-test-gap.md` (PR 1): with the test fleet that keeps both machines connected, also ask from the
  remote one and require that only its row is marked. Correct the end-to-end test's description. About 30 lines.
- `current-host-marker-test-asks-from-local-only.md` (PR 1): ask from a connected SSH host as well and assert that its
  row is the only one marked. About 30 lines. The same repair settles both findings.
- `confined-agent-template-edit-untested.md` (PR 1): add an edit of the stored `elsewhere` template to the refused list
  and assert that the templates are unchanged. Optionally make the list an exhaustive match, so that a new request type
  has to choose. About 20 lines.
- `agent-template-listing-shortcuts-untested.md` (PR 1): list once between the create and the clear, expecting the mark
  and key 3 on that template and neither on a second one. About 20 lines.
- `environment-clone-repository-untested.md` (PR 1): give the source in the existing clone test a repository and assert
  it on the approval card, and if easy in the launch request. About 20 lines.
- `template-aimed-at-environment-host-untested.md` (PR 1): store a template whose host is the sandbox's own identity in
  the existing test, and assert that creating from it is refused with no card and nothing sent. About 25 lines.
- `forged-launch-yolo-test-already-yolo.md` (PR 2): take the forged launch's choices from the composed launch, and
  assert first that the forged launch counts as non-YOLO. About 8 lines.
- `workspace-trust-default-tests-check-retired-field.md` (PR 3): check the setting that now stores the trust choice, or
  delete the two dead assertions. About 15 lines.
- `agent-stop-reconnected-target-untested.md` (PR 4): add the Stop version of the Delete test, asserting Conflict with
  "Nothing was stopped", and cite it from R-YART0. About 60 lines.
- `approved-request-origin-recheck-untested.md` (PR 5): hold one approved cross-host request between the Allow and the
  recheck, as the host-add test does, drop the asking host, and assert the refusal and that nothing was sent. Cite it
  from R-XC261 and R-YB868. About 80 lines.
- `agent-environment-launch-success-untested.md` (PR 6): either a stand-in provider that succeeds with a scripted
  supervisor, asserting the new session's ID, or one agent launch added to the existing container end-to-end test. A
  Tensorlake launch with automatic creation off would be a second case. About 180 lines.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer decided on 2026-12-24, for all of these at once: fix the tests that have an obvious repair and guard real
behavior, and drop the rest. Dropped are tests that need new test machinery, repeat another test or guard something
trivial.

The planner's choices:

- **The refused list becomes an exhaustive match.** The outcome leaves it optional, so it may be dropped with a logged
  DECISION. It costs a few lines, changes no answer, and settles the cause: today a forgotten command is let through
  silently.
- **The repository is checked on the clone's card only.** The launch half of that test calls the create directly. With a
  repository, that create first asks the supervisor to preview a checkout, which the test's scripted supervisor does not
  answer. That is not easy in the outcome's sense.
- **The trust assertions are deleted, not replaced.** The outcome allows both. Only the Settings route and a
  configuration import change the switch. No create or Replace writes it, so an assertion on it would guard a path that
  does not exist. The old value is documented as neither read nor written (R-7TNHT).
- **The recheck gets the existing test-only gate.** Nothing between the Allow and the recheck waits, so no test can land
  there without one. `HostWriteGate` already does this for host changes and creates.
- **The successful launch uses a stand-in, not the end-to-end test.** The fixture with the real container provider over
  fake commands exists and already carries a user's launch to success. The end-to-end test needs a container engine.
- **The Tensorlake case stops at admission.** What differs from the container case is only that the Allow replaces the
  question about charges. After that both share one path, whose success the container test shows. The offline test
  account is enough for it. A second success would need another module's fixture and an edit of an unrelated test.
- **The launch tests live with the other agent request tests**, whose helpers they use. Only a few members of the
  container fixture become visible.
- **The agent request module declares what it already uses.** It starts launches through the provisioning service, in a
  method the Tensorlake module owns, and its manifest names neither. PR 6 tests that call and adds both.
- **No test of the answer "still being set up".** The outcome's Completion criteria do not ask for it.

## Implementation outline

Test names below are suggestions. For every changed test, break the guarded line once, see the test fail, and restore
it. Record that in the working log. If a test shows that the product is wrong, do not change the product here: that is a
block for that outcome.

### PR 1: five repairs in the agent request tests

All in `crates/farhelm-helm/src/agent_requests.rs`, except the end-to-end test's doc comment.

1. **Marked machine.** `the_production_handler_marks_the_asking_hosts_row` uses `two_host_fleet`, which takes the remote
   host down. Switch it to `host_fleet`, where both stay connected. Ask once from each host with `origin_of`
   (`local-live` from the local host, `remote-a` from the remote one). Each time both hosts are listed and the only
   `current` row is the asker's. Hosts are listed by ID with the local one first, so the two questions together tell the
   right rule from first row, last row and local row. In `crates/farhelm/tests/e2e/agent_listing_real_stack.rs`, the doc
   comment of `the_shipped_agent_commands_are_answered_by_the_real_helm` says that marking the first or the local row
   would fail it. With one host it cannot tell. Say that it shows the marker reaches the command's output on exactly one
   host and one session row, and point to the helm test for which host. Rules: R-EZRYD.
2. **Template edit from an environment.** In `confined_agents_reach_only_their_own_environment`, add an
   `AgentVerb::TemplateEdit` of `elsewhere` with a changed name to the refused verbs. Read `launch_templates` before the
   loop and compare after it. In `HelmAgentRequests::handle`, replace the `matches!` before the dispatch with an
   exhaustive method on `ParsedAgentVerb`, without a wildcard arm, that says whether a confined agent is refused
   outright. Every command keeps today's answer. Of those that return false, the host and session listings, the
   lifecycle commands, create and prompt apply the scope where they resolve their host or target (R-P0J9P). The agents
   listing, open-url and notify are not restricted by it, on purpose (R-6FCWV, R-FCT4G, R-MJVWY). Say so in the method's
   docs. Rules: R-53E06, R-DFYFM, R-YJGVF, R-P0J9P, R-TQG7C.
3. **Shortcuts in the listing.** In `agent_template_shortcut_only_edit_and_listing`, store a second template without
   shortcuts and list between the create and the clear. `fast` has `quick_launch` and key `3`; the second has neither.
   The final assertion on `launch_templates()[0]` must find `fast` by name now. Add the citation to R-W5QJT. Rules:
   R-FZ48T, R-W5QJT.
4. **Repository on the clone card.** In `an_environment_clone_keeps_a_launch_todays_catalog_would_refuse`, set
   `github_repo` on the source with `parse_github_repo("owner/project")`. Assert that the `LaunchEnvironment` card has
   `repo` `owner/project` and an empty `cwd`. Leave the launch half as it is. Rules: R-PQX7A, R-4M20R, R-6CE4M.
5. **Template aimed at an environment.** In `ordinary_agents_cannot_delete_or_target_other_environments`, store a
   template whose `host` is `owned-install`, the identity `owned_environment` scripts. Assert the premise first: the
   host view of the environment has that identity and is session-owned. Then create from the template with no `--host`
   and expect `InvalidRequest` with "names an install no host here has". The existing checks at the end of the loop
   cover "no card" and "nothing sent". Without the filter in `template_host_identities`, the identity would be known.
   The second filter, in `template_host_row`, would then end the create in an internal error, which the test tells apart
   from this refusal. Rules: R-2YMN1, R-Y6BQB, R-24Q9F, R-CPHK4.

### PR 2: the forged launch starts out as not YOLO

In `the_agent_rule_vouches_only_for_launches_farhelm_composed` (`crates/farhelm-helm/src/yolo_guard.rs`), take
`selection` as well as `resume` from the composed launch. Today the test uses the choices it started from, in which the
permission is unset, and such a launch counts as YOLO whatever its command says. Assert `forged.yolo() == Some(false)`
before the refusal, so that only the comparison of the command lines can refuse it. Rules: R-6HYAQ, R-P9FQE.

### PR 3: two dead trust assertions go

In `crates/farhelm-helm/src/sessions_tests.rs`, `remembered_defaults_follow_the_submitted_launch_not_the_reply` and
`a_plain_replace_records_no_launch_choices_from_the_listed_row` each assert that `remembered_workspace_trust` is not
true. Nothing writes that field, so neither can fail. Delete both assertions, and the words in the two tests' docs that
claim a check of trust. Every other assertion in both tests stays: R-0S4WZ, R-183AG and R-5KF5P cite the first test.
Rules: R-0S4WZ, R-183AG, R-5KF5P, R-3WWNF (trust comes from the destination's policy and the Settings switches).

### PR 4: a Stop whose target reconnected

In `agent_requests.rs`, move the body of `agent_delete_refuses_a_target_reconnected_while_approval_waited` into a helper
that takes the command to send and returns the card's action and the outcome. The Delete test keeps its name, because
R-YB868 cites it, and its assertions. Add `agent_stop_refuses_a_target_reconnected_while_approval_waited`: the card is a
Stop card, and the outcome is `Conflict` with "connection changed" and "Nothing was stopped". `do_stop_session`
(`crates/farhelm-helm/src/sessions.rs`) gives that answer. The scripted peer never answers a Stop, so a Stop that is
sent anyway hangs and fails the bounded wait instead of passing. Add the citation to R-YART0. Rules: R-YART0, R-VRPSF.

### PR 5: the asking host goes away after the Allow

- In `approved` (`agent_requests.rs`), add the `#[cfg(test)]` call of `hold_at_host_write_gate(origin.host)` between
  `approvals::ask` and the check of the origin, as `host_add_for_agent` has it. The product build does not change. The
  gate is used once and only for the host a test names; the tests that install it today name the target host, or use
  host add, which does not go through `approved`. So none of them stops at the new place.
- Update the docs of `HostWriteGate` and `hold_at_host_write_gate` (`crates/farhelm-helm/src/approvals.rs`): every
  approved action except opening a link, which does not go through `approved`, can now also be held before the check of
  its asking host. Add that a test of the window before a host write asks from another host than the one it changes.
- Add `an_approved_create_is_refused_when_its_asking_host_goes_away`, after the pattern of
  `agent_create_keeps_the_approved_connection_through_dispatch`. The local host asks for a create on the remote one. The
  gate is installed for the local host, the card is allowed and the gate is reached within the usual bound. Then the
  local host is taken down, and two premises are asserted: the origin is no longer live, and the target's connection is
  still the one from before. After the release the outcome is `Unavailable` with `ORIGIN_GONE_REFUSAL`, and the target
  has seen no create. Without the recheck the create reaches the target, because the later checks look only at the
  target.
- Correct the sentence about the gate in R-KVPYX, and add the citations to R-XC261 and R-YB868. Rules: R-XC261, R-YB868,
  R-DYWG3, R-KVPYX.

### PR 6: an agent's launch that succeeds

Both tests go in `agent_requests.rs`, beside `an_allowed_environment_launch_runs_the_launch_task`, and use its helpers.

- **Container.** First run the fixture's existing success test on the base, since landed plans changed provisioning code
  it runs. `session_launch_failure_tests::Fixture` (`crates/farhelm-helm/src/provisioning/`) is already visible in the
  crate. Make its `harness`, `at_session_run` and `peer` visible too. Hold the session's start with
  `commands.gate_session()`, ask from the place host for a `CreateEnvironment` of `dev` on that host, allow the card,
  wait with `at_session_run`, attach `peer` and release. The outcome is `Created`, and its session's ID is `initial`
  under the new host's entry (`Harness::session_ref`). The peer saw one create.
- **Tensorlake, automatic creation off.** Use `container_fleet`, `built_agent_recipe(&h, false)` and `ensure_host_key`,
  as `agent_allow_refuses_a_changed_size_even_with_skip_enabled` does. Ask for a `CreateEnvironment` without a container
  host and allow the card. The test's account is offline, so the launch task fails after it registered the sandbox.
  Assert that the answer starts with the task's "Not launched." and does not contain "Confirm the charges", which is the
  refusal a launch without consent gets before anything is registered. Uncertain: the rest of the task's message.
  Confirm that nothing in this fixture reaches the network.
- Add the citations to R-4K56R, R-J2P84 and R-VC2HW. In the same manifest as R-4K56R, add
  `crates/farhelm-helm/src/provisioning` and `crates/farhelm-helm/src/tensorlake` to `depends`.
- Rules: R-4K56R, R-J2P84, R-VC2HW, R-003Z9, R-4DZPF, R-XRQAT, R-YQABS.
- Not built: a new provider stand-in, a case per command that can start an environment, or a test of the thirty-minute
  wait.

## PR stack

1. `01-request-test-gaps`: `asking-host-marker-test-gap`, `current-host-marker-test-asks-from-local-only`,
   `confined-agent-template-edit-untested`, `agent-template-listing-shortcuts-untested`,
   `environment-clone-repository-untested`, `template-aimed-at-environment-host-untested`. About 130 lines. Rule files:
   `CONTRACT/agent-cli-core.md`.
2. `02-forged-yolo`: `forged-launch-yolo-test-already-yolo`. About 8 lines. Rule files: none.
3. `03-dead-trust-checks`: `workspace-trust-default-tests-check-retired-field`. About 15 lines. Rule files: none.
4. `04-stop-reconnect`: `agent-stop-reconnected-target-untested`. About 60 lines. Rule files:
   `crates/farhelm-helm/src/approvals/CONTRACT.md`.
5. `05-origin-recheck`: `approved-request-origin-recheck-untested`. About 80 lines. Rule files:
   `crates/farhelm-helm/src/approvals/CONTRACT.md`, `crates/farhelm-helm/src/agent_requests/INTERNALS.md`,
   `CONTRACT/agent-cli-approvals.md`.
6. `06-environment-launch`: `agent-environment-launch-success-untested`. About 130 lines. Rule files:
   `crates/farhelm-helm/src/agent_requests/CONTRACT.md`, `CONTRACT/agent-cli-environments.md`.

PR 1 holds six findings but five repairs. PRs 2 and 3 are small but touch other code, so they stay apart.

## Dependencies

None. No queued or drafted plan found so far changes an answer that one of these tests checks. When a plan that landed
first did change one, the test follows the behavior on main.

Shared text and code, no reason to wait:

- `deletes-finish-or-say-why` changes the detail of R-J2P84 and the wait in the environment launch handler. A launch
  that succeeds is answered as before. PR 6 only adds a citation.
- `trust-stays-with-its-machine` changes the detail of R-0S4WZ and adds a test beside the plain Replace test.
- `config-import-remaining-guards`, `containers-leave-nothing-behind`, `git-credentials-ssh-hosts` and
  `sandbox-template-places` edit the container fixture's file or the code that plans an environment launch.
- `host-commands-do-not-wait` changes what `do_stop_session` records after a Stop, not its refusal.
- `approval-cards-tell-everything` and `template-editor-refuses-bad-values` add cases to other agent request tests.
- `agent-commands-answer-cleanly` works on the same commands: what the command line prints, the option names in a
  refused create, and long links. It changes no answer tested here.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-agent-requests`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-agent-requests`, then invoke the `agent-resumeable` skill with that file's absolute
path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the version-control
state first. If it does not exist, this is a fresh start.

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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-agent-requests/<nn>-<short-name>`. Never mark a
PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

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
`farhelm-plan-tests-agent-requests-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-EZRYD, R-BTSG5, R-F1QEG: the asking session and its host are marked in the listings, and the real helm answers.
- R-53E06, R-DFYFM, R-JGA9J, R-P0J9P, R-TQG7C, R-BBQHE, R-C772H, R-G8KPB, R-JB4S7: an agent in an environment reaches
  only that environment, may not use the template or host commands, and gets the one fixed refusal before any card.
- R-FZ48T, R-W5QJT: the listing shows the quick-launch mark and key and withholds command text.
- R-PQX7A, R-4M20R: a copy of an environment session gets its own checkout of the source's repository.
- R-2YMN1, R-Y6BQB, R-24Q9F: agents elsewhere cannot delete an environment or place a session into one, by template
  either.
- R-CPHK4: agents never list, read or write recipe templates.
- R-6Q7WN: an agent's changes to the quick-launch mark obey the Templates editor's rule.
- R-6HYAQ, R-P9FQE, R-B42JS: on a host that asks before YOLO an agent starts no YOLO launch, and a launch counts as
  non-YOLO only when its command lines are what Farhelm composes.
- R-YJGVF, R-S521F, R-JM131, R-YS4YP: clone is refused there too, with the same sentence, for every provider alike.
- R-8WQ9G, R-CH25D, R-J62NK, R-N4TKJ: create, the lifecycle commands, the listings and prompt keep their own handling
  there.
- R-6FCWV, R-FCT4G, R-MJVWY: the agents listing, open-url and notify are not restricted by the environment.
- R-NEFS8, R-J23JK, R-N5PTQ: a copy keeps the source's launch, ordinary creates reject environment hosts, and templates
  name hosts by install identity.
- R-0S4WZ, R-DA72H: only what the user selects in the app, in a request that succeeded, shapes its defaults.
- R-183AG, R-5KF5P: what the first test of PR 3 proves about remembered permissions and wrappers stays proven.
- R-7TNHT: the old remembered trust value is neither read nor written.
- R-3WWNF, R-DAWVX, R-ZTZX0, R-P8B0C, R-KT45S: automatic trust comes from the destination's policy and the user's
  switches, never from what a host reports.
- R-VRPSF, R-DYWG3, R-6CE4M, R-WEFWM, R-2SRFP: an approval is used only on the connections it was given for, and for
  what the card showed.
- R-H4KCC, R-HFCDH, R-8K281, R-J2N01: host add's receipt, a killed command, what `Unavailable` means, and the accepted
  case of a change already started stay as they are.
- R-4K56R, R-J2P84, R-GX2TV, R-VC2HW, R-003Z9, R-4DZPF, R-XRQAT, R-YQABS, R-623VR, R-TQM8X: an agent's environment
  launch is checked, always asks, and then runs the launcher's own task.
- R-D59F5, R-YKTKW: a created session's ID is checked and stays on the entry that made it.
- R-48XTJ: no comparison of single providers in shared code. The new match is over agent commands.

### Must change

None needs the maintainer. Every edit but R-KVPYX's only adds a test to an `enforced_by` list, and R-KVPYX's corrects
how a test-only gate is described. No obligation changes. All follow from the outcomes. If another plan added a test to
a list first, keep it. A test that gets another name than the one below is cited under that name.

**R-W5QJT**, `CONTRACT/agent-cli-core.md`, PR 1.

- Current: "enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::the_templates_listing_withholds_command_text,
  test:crates/farhelm/tests/agent_cli.rs::templates_json_and_table_list_what_each_template_sets"
- Proposed: the same list, followed by
  "test:crates/farhelm-helm/src/agent_requests.rs::agent_template_shortcut_only_edit_and_listing"

**R-YART0**, `crates/farhelm-helm/src/approvals/CONTRACT.md`, PR 4.

- Current: "enforced_by:
  test:crates/farhelm-helm/src/agent_requests.rs::a_waiting_stop_never_reaches_a_removed_entries_replacement, review"
- Proposed: "enforced_by:
  test:crates/farhelm-helm/src/agent_requests.rs::a_waiting_stop_never_reaches_a_removed_entries_replacement,
  test:crates/farhelm-helm/src/agent_requests.rs::agent_stop_refuses_a_target_reconnected_while_approval_waited, review"

**R-XC261**, `crates/farhelm-helm/src/approvals/CONTRACT.md`, PR 5.

- Current: "enforced_by:
  test:crates/farhelm-helm/src/agent_requests.rs::a_withdrawn_connection_never_delivers_its_parked_answer,
  test:crates/farhelm-helm/src/agent_requests.rs::a_superseded_connection_is_refused"
- Proposed: the same list, followed by
  "test:crates/farhelm-helm/src/agent_requests.rs::an_approved_create_is_refused_when_its_asking_host_goes_away"

**R-YB868**, `CONTRACT/agent-cli-approvals.md`, PR 5.

- Current: "enforced_by:
  test:crates/farhelm-helm/src/agent_requests.rs::a_withdrawn_connection_never_delivers_its_parked_answer,
  test:crates/farhelm-helm/src/agent_requests.rs::agent_create_keeps_the_approved_connection_through_dispatch,
  test:crates/farhelm-helm/src/agent_requests.rs::agent_delete_refuses_a_target_reconnected_while_approval_waited"
- Proposed: the same list, followed by
  "test:crates/farhelm-helm/src/agent_requests.rs::an_approved_create_is_refused_when_its_asking_host_goes_away"

**R-KVPYX**, `crates/farhelm-helm/src/agent_requests/INTERNALS.md`, PR 5. The summary stays.

- Current detail: "A test-only gate in the approval table (`HostWriteGate`) parks an approved change just before it
  takes the locks, so the tests can land a GUI write in that window."
- Proposed detail: "A test-only gate in the approval table (`HostWriteGate`, whose docs say where it stops) lets the
  tests land a GUI write in that window."

**R-4K56R**, `crates/farhelm-helm/src/agent_requests/CONTRACT.md`, PR 6.

- Current: "enforced_by:
  test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_environment_launch_runs_the_launch_task"
- Proposed: the same list, followed by
  "test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_container_launch_answers_with_the_new_session"

**R-J2P84**, `CONTRACT/agent-cli-environments.md`, PR 6.

- Current: "enforced_by:
  test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_environment_launch_runs_the_launch_task, review"
- Proposed: "enforced_by:
  test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_environment_launch_runs_the_launch_task,
  test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_container_launch_answers_with_the_new_session, review"

**R-VC2HW**, `CONTRACT/agent-cli-environments.md`, PR 6.

- Current: "enforced_by:
  test:crates/farhelm-helm/src/agent_requests.rs::environment_launches_always_ask_and_deny_creates_nothing,
  test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_environment_launch_runs_the_launch_task"
- Proposed: the same list, followed by
  "test:crates/farhelm-helm/src/agent_requests.rs::an_allowed_tensorlake_launch_needs_no_second_confirmation"

The manifest of `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (PR 6) gains
`"crates/farhelm-helm/src/provisioning"` and `"crates/farhelm-helm/src/tensorlake"` in `depends`.

### Concerns

Concern triggers in root `INTERNALS.md`:

- R-3BX7G (what helm and supervisor send or accept): no. Only scripted peers in tests change.
- R-6D400 (running terminal or agent hosts): no. No host code changes.
- R-RDJKN (what is fetched from the web): no.
- R-ZM4W8 (what survives a restart or is read back): no. Nothing stored changes.
- R-QMPWJ (sessions from an older build): no.
- R-C5698 (installer, updater, release): no.

Path-independent checklist:

- What an older or newer component sees: no message, version, stored row or default changes.
- What survives a restart or an update: nothing changes.
- Installer, updater, Mac bundle, release site: not touched.
- Commands agents are taught, or what they see: no. The exhaustive match in PR 1 keeps every answer.
- Outbound connection, credentials, trust decision, destructive action: no. PR 1 rewrites the form of a trust check and
  PR 5 adds a test-only pause beside another; neither decides differently.
- Per-harness or per-provider branch: no.

## Release note

No release note needed.
