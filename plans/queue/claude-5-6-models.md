# Offer the current Claude models

The launcher suggests one Claude model, `claude-fable-5`. Someone who wants Opus or Sonnet has to know the exact ID and
type it. Offer the current Claude models.

## What was asked

The TODO.md entry this plan covers:

> **Update the launcher's model catalog for Claude Opus 5.6 and Sonnet 5.6.** Anthropic announced Claude Opus 5.6 and
> Claude Sonnet 5.6 on 2026-12-21 (https://www.anthropic.com/claude-opus-5-6-and-sonnet-5-6). The new API model IDs are
> `claude-opus-5-6` and `claude-sonnet-5-6`. Pricing is unchanged from 5.5: Opus 5.6 costs $4/M input and $20/M output
> tokens, Sonnet 5.6 $2/M input and $10/M output tokens. Both models use preserved thinking and support summarized
> thinking. Thinking is always on, and a request that turns it off returns an error.

The maintainer settled the scope (2026-12-21): list `claude-opus-5-6` and `claude-sonnet-5-6` as current models, and
move the `fable` family to `claude-fable-5-2`, keeping `claude-fable-5` as an older model. Haiku stays out.

## Acceptance criteria

- With Claude chosen, the launcher and the template editor list the models above, each with efforts `low`, `medium`,
  `high`, `xhigh` and `max`.
- Typing `opus` or `sonnet` in the launcher highlights the current model, and a launch passes its full ID to Claude Code
  (R-PZTP9). Before the catalog has loaded, Enter on the word waits instead of storing it as a custom ID (R-HX6HR).
- Older Claude IDs in saved templates and recent launches still work, listed under Older models where the catalog has
  them.
- `farhelm agent` and `farhelm spawn` launches accept the same IDs with `--model`, and a listed Claude ID alone picks
  Claude (R-CYK8Y). The command line takes full IDs only and still doesn't list models (R-WF3TF).

## Decisions already made

- [Claude Code's documentation](https://code.claude.com/docs/en/model-config) gives the five efforts for these models.
  It has no "off" effort and Farhelm's Claude effort list has none either, so always-on thinking needs no work. Say
  nothing about pricing or thinking in the app.
- Claude Code before 2.1.354 may refuse the 5.6 models, and before 2.1.321 Fable 5.2. Farhelm doesn't check for that, as
  with every other model.
- Typing `opus` or `sonnet` with Claude chosen used to pass that word to Claude Code. It now picks the full ID
  (R-PZTP9). Templates, `--model` and saved launches keep the literal word. Say so in the changelog fragment.
- Once `opus` and `sonnet` are family words, choosing another built-in agent that takes a model and typing one gets the
  existing refusal that Claude offers it (R-0WA5C). The current bare IDs are also reserved for Claude (R-T25SQ), so
  another agent refuses `claude-opus-5-6` where it took it as a custom model before, saved templates included. That is
  the intended rule. A provider-prefixed ID still works, and so does a bare name on OpenCode, which reads it as
  `opencode/<name>`. Custom agents still take all of these as literal values (R-MNKMN).
- No default model changes. Farhelm still leaves the choice to Claude Code when none is picked.

## Implementation outline

One PR, following #5776, which did the same for Muse. It extends the existing table and adds no mechanism.

1. In `crates/farhelm-helm/src/launches.rs`, add `claude-fable-5-2` (family `fable`), `claude-opus-5-6` (`opus`) and
   `claude-sonnet-5-6` (`sonnet`) to `CATALOG`, each with `CLAUDE_EFFORTS` and `latest: true`. Set `claude-fable-5` to
   `latest: false` and keep its efforts (R-KPES3, R-79PS0). Append the new rows after the existing Claude one: the paid
   drift turn runs on the first current row. No test pins the Claude rows today, so add one, as
   `muse_catalog_matches_the_model_and_effort_pickers` does for Muse.
2. Add `opus` and `sonnet` to `CATALOG_FAMILIES` in `crates/farhelm-proto/src/launcher.rs`, in alphabetical order.
   `catalog_families_match_the_launchers_reserved_words` checks the match.
3. Update tests that use `claude-fable-5` as the current Claude model only where the change makes them wrong: the
   launcher and template tests in `crates/gui/farhelm-gui/src/`, `crates/farhelm/tests/e2e/structured_launches.rs` and
   `restart_with_resume.rs`. Fixtures that use `sonnet` as an exact ID with no family keep working. Leave them alone.
4. In `crates/farhelm/tests/e2e/real_agent_capture/drift/`, make the screen matcher read a version written with a dot
   ("Opus 5.6"), and check that the "switched to opus" fallback notice in `reasoning_effort.rs` can't mistake a launch
   on Opus for a fallback. The effort case keeps testing one Claude model. Don't run the drift tests. They spend vendor
   turns and need an explicit request. Say in the report that they weren't run.
5. Update GUI goldens that show the model list (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").
6. Make both rule edits under "Must change", with their history entry. Add the changelog fragment and remove the TODO
   entry.

## Scope reassessment

Before building a substantial departure from the outline above, have a fresh-context sub-agent at your own model and
effort review it. Give it the request, the decisions, the outline, the current diff and the proposed departure: what
changed, why it's necessary and which simpler alternative you ruled out. A new parser, registry, recovery protocol or
compatibility layer can signal one, and so can a mechanism that repeats an existing one or a generalization the outline
didn't plan. A second corrective review of the same component also calls for reassessing whether the component is needed
before another repair round. The charter, in full:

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

A close reuse-versus-duplication call within the agreed scope is yours to decide after that review. Log it as DECISION.
Sub-agents get bounded units within the outline. One that finds it needs an unplanned mechanism leaves that part out and
says so in its report.

## Running this plan

- **Checkout first.** This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or
  jj workspace containing your working directory. Confirm that one of its remotes points there before anything else. If
  not, stop, write nothing (no log either) and say the plan has to start from a checkout of the project. Every path here
  is relative to that checkout's root.
- **Log and resume.** The working log is `log.md` in the plan's record, `plan/claude-5-6-models`, whose directory
  `cargo xtask records path plan/claude-5-6-models` prints after you claim the plan (`plans/.agents/outside-files.md`).
  Invoke the `agent-resumeable` skill with that file. If it exists, read all of it and carry on from there, checking it
  against the open PRs and VCS state. If it doesn't, this is a fresh start.
- **No weaker delegates.** Never send a unit of this work to a weaker model or lower effort than your own, and never
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this plan is
  the instruction to stop it. Sub-agents at your own model and effort are fine where they would finish sooner at the
  same quality. Give concurrent ones separate worktrees or jj workspaces if they could conflict, and merge the results
  yourself. The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists are exempt from this
  paragraph: the resume check, the cold reads, the spec-compliance review and the user-facing text review. So is the
  review gate below. Launch a model your harness lacks through `scode-harness-shellout`.
- **PRs.** Build a linear stack with the `jjstack` skill on `main@origin`, or on this plan's own open PRs when resuming,
  per `plans/.agents/executing.md`, "Executing one plan". Never build on another plan's PRs. Bookmarks are
  `plan/claude-5-6-models/<nn>-<short-name>`. PRs stay drafts. Never mark one ready and never merge. Correct a PR by
  restructuring it, not by adding a fix on top. Code added in one PR and deleted in a later one means the stack is
  shaped wrong. Commit messages, changelog fragments and validation follow `AGENTS.md`, "Conventional Commits",
  "Changelog fragments" and "Tests and validation".
- **Review gate.** Before finishing any PR, have its changes reviewed by a single fresh-context agent on Claude Opus 5.6
  at high effort. This is a demand for that model and effort. The prompt names the checkout root, the commit range and a
  findings file, and carries this charter: review the changes for general correctness (bugs, unhandled cases, broken
  invariants, wrong behavior against this plan's acceptance criteria), design (whether the shape of the change fits the
  codebase and the goal, and whether a simpler shape would) and idiomatic code for the languages involved; report
  findings to the named file, most severe first, with the file, the quoted code, what is wrong and the smallest fix;
  edit nothing and touch no VCS state. For changed tests, also give it the full text of `.agents/test-authoring.md`.
  Address the findings before moving on.
- **Resource watchdog.** Right after opening the log and before the first sub-agent, start the watchdog that ships with
  the `scode-build-goal` skill (`scripts/watchdog` beside its `SKILL.md`, symlinks resolved). Follow that skill's
  "Resource watchdog" section for running it under your harness, proving it works on throwaway status files first,
  acting on shortages and stale heartbeats, and the fallback. The status file is
  `farhelm-plan-claude-5-6-models-watchdog.json` in the parent directory of this checkout, never in the record. Watch
  the checkout root, the home directory, `/tmp`, the status file's directory, your scratch directory and any build
  directory you create elsewhere, every 60 seconds at the default alert levels. On a shortage, stop launching work, free
  what this run owns and wait for `check` to pass. Run `check` before each launch. Record the handles in the log and
  stop the monitors at the end.
- **Decisions.** Log major design choices as they happen, labeled DECISION, with the alternatives. Routine forks within
  the scope are yours to settle.
- **Never ask in conversation.** Nobody is watching. Ask the maintainer nothing there, not even an optional question or
  an offer. Decide a fork and log it, or block. Put things worth knowing and possible follow-ups in the report. A
  material scope expansion, a weakened guarantee, a missing required behavior or an unapproved rule change that needs
  the maintainer is a block per `plans/.agents/executing.md`, "Executing one plan", step 10. A review finding or a log
  entry never authorizes one.
- **Off limits.** Never edit `plans/`, the docs pages under `website/src/content/docs/` or `scripts/docs-shots/`. Leave
  a short pointer in `website/docs-notes.d/` only for a gotcha the diff and `CONTRACT/` would hide. Never touch the live
  install.

## Done

Every PR exists as an open draft in one linear stack that together meets the acceptance criteria, each has passed its
review gate, and the latest `## Decisions` entry, if any, is satisfied. The last code PR removes the TODO entry this
plan covers. Merging isn't part of it.

## Spec compliance

Lists from the planning review. Each edit under "Must change" is a step of the PR it names, made with the code that
makes the old text false. New wording may be adjusted to what gets built if the promise stays the same. The review runs
again per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and `.agents/spec-compliance-review.md`,
"Repeating a review". A rule change that isn't listed here and needs the maintainer is a block.

### Must honor

- R-KPES3, R-79PS0: one latest row per family. A replaced model keeps its row, ID and efforts.
- R-0MJYJ, R-HX6HR: `CATALOG_FAMILIES` equals the families the catalog serves. An exact family word waits for the
  catalog.
- R-PZTP9: a family word in the launcher stores the full ID. Templates and `--model` stay literal.
- R-5N5HH, R-SBTHP: a family word preselects its latest model. Current models come first, replaced ones under Older
  models.
- R-0WA5C, R-T25SQ: other agents refuse Claude's family words and current bare IDs.
- R-XB084: an older ID stays usable, also as a custom model on an agent without an entry for it.
- R-58YZZ: typing a model never changes a chosen agent.
- R-CYK8Y: a known Claude ID alone picks Claude.
- R-DZD9X: OpenCode still accepts a bare name another agent lists.
- R-MNKMN: custom agents keep taking literal models such as `opus`.
- R-KRCHY: an effort outside the model's list can't launch.
- R-WF3TF: the agents listing says whether a model is accepted, not which ones exist.
- R-N4N6K, R-X51GJ: the helm owns the catalog. No model list in the GUI or CLI.
- R-J8PDG: a drift-test edit keeps vendor configuration private.

### Must change

**1. New rule in `CONTRACT/harness-claude.md`, first under "Launch and credentials".** Its Fable part was confirmed by
the maintainer (2026-12-21); the rest follows directly from the TODO entry. Mint the ID with `scripts/spec-for new-id`.
Current text: no current rule. In the file's `scope`, insert "model and effort choices, " before "Guarded flags".

Summary:

> - R-NEW: The launcher suggests current Claude Fable, Opus and Sonnet models and one older Fable (list in detail), and
>   accepts literal custom IDs. Farhelm passes the model with `--model` and the effort with `--effort`. Every Claude
>   launch, with or without a chosen model, offers low, medium, high, xhigh and max effort.

Detail:

> ### R-NEW: Claude models and efforts
>
> The launcher suggests `claude-fable-5-2` (family `fable`), `claude-opus-5-6` (`opus`) and `claude-sonnet-5-6`
> (`sonnet`), and lists `claude-fable-5` (`fable`) under Older models.

Its `enforced_by` names the new test that pins the Claude rows and
`test:crates/farhelm-helm/src/launches.rs::explicit_choices_use_each_harnesses_documented_flags`. Record the
maintainer's answer about scope, dated, in `spec-lore/HISTORY.md`, "Harnesses and agent integration".

**2. R-0WA5C, detail, `CONTRACT/launch-agent-options.md`.** Follows directly: #5669 reworded this message and missed the
rule. The summary stays.

Current:

> For a family word or current model ID offered only by other agents, the launcher says “Claude has no sol model; choose
> an agent that offers it.” If only one agent offers it, the message names that agent, as in “Codex has no fable model;
> choose Claude to use it.”

New:

> For a family word or current model ID offered only by other agents, the launcher says “Claude doesn't offer sol.
> Switch to an agent that offers it.” If only one agent offers it, the message names that agent, as in “Codex doesn't
> offer fable. Switch to Claude to use it.”

### Concerns

All "no". The model is already a free string in a launch and the catalog is served only to the helm's own GUI, so no
wire, stored format, CLI, installer or trust change follows. A saved template that pairs another agent with a current
bare Claude ID stops applying, as R-T25SQ specifies.

## Release note

No release note needed.
