# Reword the six messages that wrap an agent's name in parentheses

## Goal

Six messages in the New session launcher and the Templates editor put an agent's name inside parentheses, put a
parenthesis right after it, or add `'s` to it. That reads badly now that an agent is called `Antigravity (Farhelm)`, and
it already did for `Grok (old)`. Give all six new wording, for every agent, with the exact text below. The request names
five. The sixth, the Command tab's mark on a retired agent, was found while planning and has the same fault.

The original request, from TODO.md:

> **Reword the five launcher and template-editor messages that produce nested parentheses or `)'s` with
> `Antigravity (Farhelm)`.** Five older patterns wrap the agent name in parentheses or append `'s`, giving awkward text
> such as `"Model: gemini-… (Antigravity (Farhelm), past launch)"`, `"… (Antigravity (Farhelm) doesn't support …)"`,
> `"Antigravity (Farhelm) (not supported)"`, and `"sent once, as Antigravity (Farhelm)'s first message"` (across
> launcher search model rows, multi-agent launcher model rows, the permission-change notice when switching agents, the
> template editor's unsupported mark, and the launcher prompt note). Reword all five cleanly across every agent—for
> example using `·` separators (`"Model: gemini-… · Antigravity (Farhelm) · past launch"`), a dash in the permissions
> notice, and `"sent once as the first message to Antigravity (Farhelm)"`. From plan `rename-antigravity-farhelm`.

### The new wording

All code is under `crates/gui/farhelm-gui/src/`. `{agent}` is what `harness_label` returns. Find each string by its
text, since line numbers move.

| Message                                                                            | Where                                            | Old                                                                           | New                                                                           |
| ---------------------------------------------------------------------------------- | ------------------------------------------------ | ----------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| Model result in the launcher's command search                                      | `launcher/search.rs`, `Row::words`, `Row::Model` | `Model: {id} ({agent})`                                                       | `Model: {id} · {agent}`                                                       |
| The same, for a model known only from an earlier launch                            | same place, `Row::HistoryModel`                  | `Model: {id} ({agent}, past launch)`                                          | `Model: {id} · {agent} · past launch`                                         |
| Row of the model field when it lists several agents' models                        | `launcher/view/model_field.rs`, `row_words`      | `{id} ({agent})`                                                              | `{id} · {agent}`                                                              |
| Red banner after an agent switch made the permissions more dangerous               | `launcher/draft.rs`, `Escalation::message`       | `Permissions changed: {before} → {after} ({agent} doesn't support {before}).` | `Permissions changed: {before} → {after} - {agent} doesn't support {before}.` |
| A stored agent the template editor no longer offers                                | `templates/editor/rows.rs`, `Field::Agent`       | `{agent} (not supported)`                                                     | `{agent} · not supported`                                                     |
| A retired agent that a saved command still declares, on the launcher's Command tab | `launcher/view.rs`, the "Agent type" select      | `{agent} (not offered)`                                                       | `{agent} · not offered`                                                       |
| Note beside the launcher's "Initial prompt" label                                  | `launcher/view.rs`                               | `sent once, as {agent}'s first message`                                       | `sent once as the first message to {agent}`                                   |

### Acceptance criteria

- Each message reads as in the "New" column, for every agent, on screen and as the control's accessible name.
- An experimental agent's model rows still end their accessible name with ` · Experimental` and still show the whole
  badge, and long model ids, the agent and `past launch` still paint whole in the narrow results.
- None of the messages in the table wraps a built-in agent's name (what `harness_label` returns) in parentheses, follows
  it directly with a parenthesis, or adds `'s` to it. A custom agent's `{name} ({id})` stays as it is.
- Nothing but the words changes: the same rows, order, filtering, search matching, picks, refusals and saving.

## Decisions already made

- The `·` separator and "the first message to" come from the request. `·` already separates parts in these lists (a
  custom agent's name and id).
- The permissions banner uses a hyphen with a space on each side, not an em dash. The maintainer chose "A dash" on
  2026-12-23 and added: "Except make it a hyphen, not an em dash." This is their wording, so no later review of code or
  user-facing text changes it back. A finding that asks for an em dash there is answered with this decision. It covers
  this message only: other messages keep their em dashes ("Restart unavailable — …").
- The wording is the same for every agent. No agent gets its own form.
- Marks that hold no agent's name stay as they are, because nothing nests there (the maintainer's answer on 2026-12-23:
  "Leave them"): `(not supported)` after a permission or an effort level (`templates/summary.rs`, and the generic
  `choice` and the stored effort in `templates/editor/rows.rs`), `(not registered)` after a custom agent's id, and
  `(reset to default)` (`templates/fields.rs`). In the one-line template summary, `·` separates fields, so "Approve ·
  not supported · Claude" would read as three of them.
- A registered custom agent keeps its `{name} ({id})` form in recent launches (`launcher/recents.rs`,
  `launcher/view/search.rs`) and in the question before deleting one (`settings/custom_agents.rs`). The request is about
  built-in names.
- The Settings section buttons' accessible names (`settings/frame.rs`: `{label} (3 matches)`,
  `{label} (unsaved changes)`) also put a parenthesis after an agent's name. They are outside the request and stay.
  Report them as a follow-up.
- `hook_setup.rs` says "{agent}'s configuration" only for Grok and Antigravity, whose names hold no parentheses. It
  stays.

## Implementation outline and requirement sources

The work is edits to existing format strings, the comments that describe the old forms, one label in a rule's detail,
one manifest entry, and the tests that assert the old text. There is no new type, helper, state or setting. Do not add a
shared "agent with note" formatter: the messages differ in every part but the name.

- In `Row::words`, the model id stays a host-text part of the sentence, and only the text around it changes. The
  past-launch suffix becomes ` · past launch`.
- Correct R-GFBK1's detail to the text under "Must change" below, in the same PR.
- Add `"R-07RYQ"` to `implements_rules` in `crates/gui/farhelm-gui/src/launcher/model/CONTRACT.md`. That module owns
  `launcher/view/model_field.rs`, which shows a model name carried over from a cloned session (`model_display`) and
  draws every listed model id as host text (`row_words`), so it decides whether R-07RYQ holds there. The other launcher
  modules that do this already name the rule.
- Comments to correct: on `Escalation::message` and `Row::words` (both say the words are the old app's), and on
  `badged_wrapping` in `launcher/view/search.rs`, which quotes the old suffix. The template editor's comments still call
  its mark "not offered", an older label the app no longer shows: four in `templates/editor/rows.rs` (the module docs,
  the `Field::Agent` options, `choice` and `word`), and the one on
  `a_direct_agent_switched_to_command_refuses_saving_until_replaced` in `templates/editor_tests.rs`. Say "not supported"
  there, in parentheses where the comment is about the generic choice, which keeps them.
- Tests that assert the old text at planning time: `launcher/search_tests.rs`, `launcher/environment_recents_tests.rs`,
  `launcher/escalation_tests.rs`, `launcher/draft_tests.rs`, `launcher/search_view_tests.rs`, `launcher/view_tests.rs`
  (`show_all_lists_every_agents_models_and_picking_one_switches_the_agent` and `check_retired_command`),
  `launcher/custom_flags_tests.rs`, `templates/editor_tests.rs` and `templates/leave_tests.rs`. Search for the old forms
  rather than trusting this list. `templates/summary_tests.rs` asserts the permission mark, which stays.
- The updated banner tests assert the whole sentence, so the hyphen is pinned: `launcher/escalation_tests.rs`,
  `launcher/draft_tests.rs` and `launcher/search_view_tests.rs`.
- At least one test must cover each message with a name that ends in a parenthesis: `Antigravity (Farhelm)`, or
  `Grok (old)` where Antigravity can't appear. A command can't declare Antigravity, so the Command tab's mark uses
  `Grok (old)`, which `check_retired_command` already runs. Extend an existing test where one fits (the template editor
  and the model rows already have one).
- Several screenshot goldens of the launcher show the prompt note, one shows the permissions banner, and others may show
  model rows. Update and publish them as `.agents/validation.md` describes for the GPUI app goldens, after looking at
  each changed picture for wrapping or truncation the new words cause.
- Before finishing, search the app's crates again for the same pattern in messages added since planning. Report any you
  find as follow-ups. Do not reword them here.

Where the requirements come from:

- The request: the five messages, every agent, and the example forms.
- The maintainer's answers on 2026-12-23: the hyphen in the permissions banner, and the marks that stay.
- Repository rules: those under "Spec compliance", and `.agents/test-authoring.md` for the tests.
- Planner choices: including the Command tab's mark, leaving custom agents and the Settings names alone, and one PR.

## The PR

One PR, `plan/agent-name-parentheses/01-agent-name-wording`, type `fix`. It holds the six messages, tests, goldens, the
rule and manifest edits, the changelog fragment, and the removal of this plan's entry from TODO.md ("Reword the five
launcher and template-editor messages …", in "Plan follow-ups"). The nested parentheses already shipped (with
`Grok (old)`, and with the name `Antigravity (ACP)`), so the change gets a fragment of its own rather than an edit to
the rename's.

## Starting and resuming

1. Checkout check, before anything else. This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The
   checkout is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file counts
   as well as a `.git` directory), never an enclosing one tried after the nearest one fails. Confirm that one of its
   remotes points at that repository. If none does, stop, write nothing (the log included), and report that the goal has
   to be started from a checkout of the project. Every project path in this file is relative to that checkout's root.
2. Resume protocol. Run `cargo xtask records path plan/agent-name-parentheses` from the checkout root. The `log.md` in
   the directory it prints is this plan's working log. Invoke the `agent-resumeable` skill with that file's absolute
   path. If the log exists, read it and carry on from where it stops, checking it against the open
   `plan/agent-name-parentheses/*` PRs and the repository, never starting over. If it does not exist, this is a fresh
   start.
3. Follow `plans/.agents/executing.md`, "Executing one plan", for the claim, the base, pushes, records, blocking,
   delivery and closing. This file says what to build. That file says how a plan runs.
4. Start the resource watchdog ("Resource watchdog" below) before the first delegation or build.

## Execution mode

No-workhorse mode. Do not send any unit of your own decomposition to a weaker model or a lower effort than your own, and
do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If galaxy-brain is already
active, stop it: this file is the instruction to. Sub-agents at your own model and effort are fine when they are likely
to finish sooner without costing quality, though this plan is small enough that none may be worth it. Concurrent agents
that could conflict run in separate worktrees or jj workspaces whose results you merge back. You own the stack and every
PR. A sub-agent whose model you cannot launch natively, the reviewers included, goes through `scode-harness-shellout`.

The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists are exempt from the ban above: the resume
check, the cold reads of a Blocked question and of the report, the spec-compliance review, and the user-facing text
review. The review gate keeps the model and effort named under "Review gate", and the scope reassessment runs at your
own model and effort.

## Scope reassessment

Before a substantial departure from the outline (a new mechanism, a mechanism that does the job of an existing one, a
generalization the outline does not plan, or a change to when a click is accepted, a launch is allowed or a template is
saved), run a fresh-context review of the departure at your own model and effort. Give it the original request, the
decisions, the outline, the current diff, and the departure: what changed, why it is necessary, and which simpler
alternative you ruled out. Repeated corrective reviews of the same code also call for one before another repair round.
Its charter, in full:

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

A close reuse-versus-duplication call that stays within the agreed scope is yours to decide after that review. Log it as
a DECISION. Keep sub-agents inside the outline: one that finds it needs an unapproved mechanism leaves that part undone
and reports it.

## PR discipline

- Use the `jjstack` skill. The base is `main@origin`, or this plan's own open PRs on a resume, never another plan's PRs.
  Do not rebase onto `main@origin` during the run or before delivery (`plans/.agents/executing.md`, "Executing one
  plan", steps 6, 8 and 11).
- Bookmarks are `plan/agent-name-parentheses/<nn>-<short-name>`. PRs stay drafts. Never mark one ready and never merge
  one.
- A PR that needs correcting is restructured, not corrected by another PR on top. That holds for every open PR of this
  plan, including ones an earlier run built.
- Commit messages and PR titles follow `AGENTS.md`, "Conventional Commits". Changelog fragments follow `AGENTS.md`,
  "Changelog fragments". Choose and report validation by `AGENTS.md`, "Tests and validation", and the files it names.
- Never edit `plans/`, the docs pages under `website/src/content/docs/`, or `scripts/docs-shots/`.

## Review gate

Before finishing the PR, have its changes reviewed by one fresh-context agent on `opus` at `high` effort. That model and
effort are a demand, not a suggestion. Launch it natively or through `scode-harness-shellout`. It has no other context,
so the prompt gives the checkout root, the commit range, this file's path, the file to write findings to, the full text
of `.agents/test-authoring.md`, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Apply the supplied test-authoring rules to
> changed tests. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address what it finds before moving on. The spec-compliance review and the user-facing text review are separate and come
after it, as `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, order them.

## Resource watchdog

Mandatory for the whole run. Use the Deno script `scripts/watchdog` that ships next to the `scode-build-goal` skill's
`SKILL.md`, resolved to its real path with symlinks followed. Do not write your own. Its module docs describe each
subcommand.

- Status file: `farhelm-plan-agent-name-parentheses-watchdog.json` in the parent directory of the executing checkout,
  never inside the plan's record.
- Watched paths, each passed to `sample` as `--path`: the checkout root, the home directory, `/tmp`, the status file's
  directory, your own scratch directory, and any worktree or build directory you later create on another filesystem
  (restart the sampler with it added). Interval 60 seconds, the script's default alert levels.
- In Claude Code, run ``watchdog observe --status <file>`` under one Monitor and `watchdog sample --status <file> --path
  <dir>...` under a second, both at the 30-minute maximum. Arm the observer first, then the sampler, then run `check`.
  When either expires or is restarted, stop the other and arm both again in that order. An expiry is routine. An exit is
  a monitoring failure.
- In Codex, arm `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, then run `check` and keep working. On each callback, acknowledge it and arm
  a fresh observer. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's
  `stdout.log`, and arm a new one. A `codex exec` session gets no wake-ups and uses the fallback.
- On `ALERT`, `WORSE` or a failing `check`: stop launching work, remove worktrees and build caches this run owns, wait
  for or stop the work most likely responsible, and resume only once `check` passes. If nothing you own frees enough,
  log a blocker and keep launches paused. On `STALE`, `ERROR` or a monitor exit: pause launches, stop a hung sampler
  before starting another so two never write one status file, and resume once `check` passes. A sampler that dies again
  before its first sample is a logged blocker, retried at the next natural boundary. Run
  `watchdog check --status <file>` before every new workload and at natural boundaries.
- In each session, prove it first with throwaway status files in your scratch directory and `--interval 5`: a sampler
  with `--synthetic-alert` delivers an `ALERT`, a sampler killed through the `pid` in its status file is reported as an
  exit, and one with `--stall-after 2`, watched by an observer armed first, produces `STALE` within two intervals. Then
  stop the throwaway runs.
- If the harness has neither mechanism or it fails that proof, say so in the log, run the sampler as a plain background
  process, and rely on `check`. Do not poll on a timer or lengthen the interval. Without `deno` there is no watchdog:
  launches pause until it is installed.
- Log the monitor handles, the paths and the mechanism. A resumed session stops an earlier session's monitors through
  the logged handles, or through the status file's `pid` when its heartbeat is still fresh, starts its own, and runs
  `check` before its first launch. Stop your monitors when the plan closes.

## Decisions while running unattended

Log each design decision that could reasonably have gone another way in the working log, labelled DECISION, with the
alternatives.

Nobody reads this session's conversation. Never ask the maintainer anything there: no question tool, no approval or plan
prompt, no offer of more work, no turn that ends waiting for an answer. Every fork goes one of two ways. If the request,
the decisions here, the specs and the code settle it well enough, decide it, log it and carry on. If it would weaken a
guarantee, drop required behavior, materially widen the scope, or change a rule that needs the maintainer and is not
listed under "Spec compliance", it is a block (`plans/.agents/executing.md`, "Executing one plan", step 10). Finish and
push what does not depend on the answer first. A review finding or a logged decision never authorizes such a change.
Things worth knowing and possible follow-ups go into the report as statements.

## Done

The plan is done when its PR exists as a draft and has passed the review gate, the acceptance criteria hold, the TODO
entry is gone, and the latest `## Decisions` entry in this file, if any, is satisfied. Delivering the report is the
closing step, not part of the goal.

## Spec compliance

Routed at planning with:

- `scripts/spec-for crates/gui/farhelm-gui/src/launcher/search.rs crates/gui/farhelm-gui/src/launcher/draft.rs crates/gui/farhelm-gui/src/launcher/view.rs crates/gui/farhelm-gui/src/launcher/view/model_field.rs crates/gui/farhelm-gui/src/launcher/view/search.rs crates/gui/farhelm-gui/src/templates/editor/rows.rs crates/gui/farhelm-gui/src/templates/summary.rs crates/gui/farhelm-gui/src/templates/INTERNALS.md crates/gui/farhelm-gui/src/launcher/model/CONTRACT.md crates/gui/farhelm-gui/src/launcher/search_tests.rs crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs crates/gui/farhelm-gui/src/launcher/escalation_tests.rs crates/gui/farhelm-gui/src/launcher/draft_tests.rs crates/gui/farhelm-gui/src/launcher/search_view_tests.rs crates/gui/farhelm-gui/src/launcher/view_tests.rs crates/gui/farhelm-gui/src/launcher/custom_flags_tests.rs crates/gui/farhelm-gui/src/templates/editor_tests.rs crates/gui/farhelm-gui/src/templates/leave_tests.rs crates/gui/farhelm-gui/tests/goldens.txt`
- `scripts/spec-for --part launcher-composer`, `--part launch-agent-options`, `--part session-creation`,
  `--part templates`

### Must honor

- R-2456G: the banner names both modes and explains that the new agent does not support the previous one.
- R-W7G0Z: the prompt box's label says it is sent once as the first message.
- R-CE2QH: when the model field shows other agents' models, each row is suffixed with its agent.
- R-X7A0R and R-JE7NV: an experimental agent's rows keep their badge, and a badged model row's accessible name still
  ends with ` · Experimental`.
- R-NTGC2: the Command tab still offers only agent types a command may declare. A retired declaration stays visible
  until cleared, with only its mark reworded.
- R-72V1B, R-BKGDB and R-GFBK1: a stored agent the editor does not offer stays visible and prevents saving.
- R-SN1KA and R-WQSFF: saved old Grok and Cursor choices stay readable.
- R-48XTJ: one wording for every agent, with no branch on individual agents.
- R-07RYQ, R-V21EK and R-N9C6S: a model id stays a host-text part of its sentence, never concatenated into plain text.
- R-R6TZG: consent, warning and status text reaches assistive technology.
- R-VE9DD: tests that depend on wrapping use the real text system.

### Must change

The one rule change was not put to the maintainer, because it does not need them. It corrects a label and follows
directly from the settled behavior.

- R-GFBK1 (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`), detail only. It names an older label for the mark this
  plan rewords. No obligation changes, so it does not need the maintainer.
  - Current: "A stored template that already declares another type keeps it as the "not offered" entry, so the editor
    shows what the template holds (R-72V1B)."
  - New: "A stored template that already declares another type keeps it as the "not supported" entry, so the editor
    shows what the template holds (R-72V1B)."

### Concerns

The supervisor wire, terminal and agent hosts, the release site, persisted state, running sessions, and the installer
and updater (R-3BX7G, R-6D400, R-RDJKN, R-ZM4W8, R-QMPWJ, R-C5698): no to each. Only words drawn by the app change, and
none are stored or sent. No public interface or shared contract changes. One module's manifest gains an entry for a rule
it already follows (R-07RYQ).

The CLI agents are taught and what an agent sees in its terminal: no. An outbound connection, credential flow, trust
decision or destructive action: no (the permissions banner keeps its trigger, Undo and dismiss, and only its sentence
changes). A per-harness or per-provider branch: no, one wording for every agent (R-48XTJ).

The execution-time review runs as `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, say, and
`.agents/spec-compliance-review.md`, "Repeating a review", decides any repeat. A rule change that is not listed here and
needs the maintainer is a block.

## Release note

No release note needed.
