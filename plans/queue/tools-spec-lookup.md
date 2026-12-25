# Tools: the rule lookup

Nothing changes in the app. `scripts/spec-for`, the tool that tells a reviewer which rules apply to a change, stops
leaving out or mislabeling rules in follow-up reviews, and its checks stop passing on bad input or hiding a warning.

## Goal

- A file that a follow-up edit turns from "scan the titles" into "read the summary" carries the
  `(newly routed since <prev>)` mark on its own line and in the JSON entry, not only in the note at the top.
- When a follow-up edit gives a file a new reason to be read, the follow-up listing
  (`--diff <base>..<head> --since <prev>`) shows every pinned rule the whole change needs from that file, also when the
  follow-up edit alone would need fewer. Each reason appears once, marked or unmarked, never both.
- When a follow-up edit moves a file away from a module and also edits that module's manifest, the listing shows the
  manifest as it is now, not as it was before the edit.
- A follow-up edit that both adds a bookkeeping file (a changelog fragment, a docs note) and makes a module's rules
  required reading reports that module as newly routed. A follow-up that adds only the bookkeeping file still reports
  nothing newly routed.
- `spec-for check` reports a citation of `spec-lore/frozen/SPEC.md` in the directories that have a legacy spec of their
  own, and still accepts their mentions of that own file.
- `spec-for check --warnings --diff <arg>` exits 2 with a clear error when `<arg>` names a file or an option instead of
  a revision.
- After an edit that only narrows a module's manifest, `spec-for check --warnings --diff` shows the resulting warnings
  about code that cites rules the module no longer declares.
- `spec-for check --warnings` no longer takes `config.toml` or `manifest.json` in a rule for `.cargo/config.toml` or a
  review queue record.

## Outcomes

- `trailing-spec-for-since-omits-newly-routed-tag-on-escalation.md` (`fix code`): the fallback that tags an entry
  without a new reason also applies to escalated entries; a test with an entry that goes from listed to must-read. PR 2.
- `trailing-spec-for-check12-exempts-frozen-spec-citations.md` (`fix code`): the exemption applies only to citations
  without the frozen-directory prefix; a self-test case. PR 1.
- `trailing-spec-for-since-pinned-rules-merge-bugs.md` (`fix code`): widen the pinned set in the equal-tier branch too,
  tag reasons in place there, and share `merge_base`'s code for rules missing at head. "Best done together with the
  other two merge findings on the same function." PR 2.
- `trailing-spec-for-warnings-diff-skips-rev-check.md` (`fix code`): resolve each revision before diffing and end the
  revision arguments with `--`; one test for a path and one for an option. PR 1.
- `trailing-spec-for-warnings-diff-hides-check14-on-narrow.md` (`fix code`): either match warnings that name the module
  directory of a changed manifest, or put the manifest path in the warning text; a test. PR 1.
- `trailing-spec-for-since-keeps-stale-base-mapping-text.md` (`fix code`): at equal tier, an entry from the current
  revision replaces one from the older mapping, keeping merged reasons and pinned rules; one follow-up test. PR 2.
- `trailing-spec-for-check16-bare-basename-false-positive.md` (`fix code`): either limit the basename fallback to the
  rule's module subtree, or keep it repository-wide and exclude tool configuration, queue records and fixtures; a test.
  PR 1.
- `trailing-spec-for-since-bookkeeping-suppresses-escalation.md` (`fix code`): record on each entry the highest tier
  that non-bookkeeping reasons gave it, and treat an entry as bookkeeping-only only if that tier did not rise. Excluding
  every escalation would bring back the false alarm the current test guards against. PR 3.

No entry states a size gate. The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are
binding.

## Decisions already made

By the maintainer:

- All eight are fixed under "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest"
  (2026-12-24). The two findings about the same tool that this answer dropped (obligations added and then removed
  between two reviews, and the parsing of test-only Rust code) stay dropped: do not fix them here.
- Small fixes in the same code share a PR; larger ones keep their own (2026-12-24).

Planner's choices:

- **The three merge findings share PR 2**, although two of them are over 40 lines (estimated at 90 and 45). The
  authority is the pinned-rules outcome itself: "Best done together with the other two merge findings on the same
  function." All three change `merge_entry` and the loop over the head listing, and separate PRs would add branches in
  one and remove them in the next. PR 2 is not a precedent for grouping anything else.
- **Check 14 names the manifest in its text** rather than the filter matching the module directory. Matching the
  directory would also show every other warning about any file at or below the module; for `crates` that is most of the
  list. Naming the manifest shows only this kind, and makes `check --warnings <manifest>` work too.
- **Check 16 keeps the repository-wide lookup and excludes** `.cargo/`, `review_feedback_queue/` and every `fixtures/`
  directory. Tried on main at planning: this removes all three reported false warnings and adds two true ones about
  `scripts/install.sh`, whose name a fixture had made ambiguous. Limiting the lookup to the module's subtree removes
  only one of the three, because the other two rules sit in root product parts, whose module is the whole repository.
  `.config/` is not excluded: its one file, `nextest.toml`, is what a rule using that name would mean.
- **Bookkeeping stays its own PR.** It changes how every listing is built, not only how two are merged.

## Implementation outline

Everything is in `scripts/spec-for` and `scripts/test-spec-for.py`. Each PR updates the tool's module docstring where a
sentence there changes meaning. Function names below are as on main at planning.

At planning, every scenario below was run against main's tool and a private copy with these changes, on fixture
repositories built with the self-test's helpers. Each fault appeared on main, except the one marked unreachable, and was
gone in the copy. `DiffSinceTest` and `PinnedRulesAndScopedBlastRadiusTest` passed on the copy.

### PR 1: checks that pass or stay silent wrongly

- `_scan_old_citations_file`: skip a match for `exempt_names` only when its `prefix` does not end in `FROZEN_DIR + "/"`.
  Queued plans are unaffected, since `_CITING_PREFIX_QUEUED` already drops the frozen spelling before this line. Test:
  extend `test_the_frozen_copys_path_is_a_citation` with a file under `crates/terminal-host/` that has a frozen citation
  (reported) and a mention of the directory's own spec (not reported).
- `diff_changed_paths`: resolve the base and, when given, the head with
  `git rev-parse --verify --end-of-options <rev>^{tree}`, inside the existing `try` that turns a failure into exit 2,
  and pass the resolved IDs to `git diff ... --`. This also lets a branch named like a folder work. Tests:
  `--diff=<existing path>` and `--diff=--stat` each exit 2, beside the bad-revision case in
  `test_check_warnings_diff_filters_to_changed_paths_and_preserves_open_questions`.
- `run_checks`, check 14's warning: append the owning module's `manifest_path` in parentheses. `names_path` and the
  filter stay as they are. Tests: a diff that only removes a module's `implements` entry shows the warning for the
  unchanged source file that cites the part. The fixture needs another module that still implements the part, or check 7
  fails. The exact text in `test_part_citations_from_code_warn_when_undeclared` changes with it.
- `named_file`: filter the bare-name candidates by the excluded places above, held in one named constant with a comment
  saying why each is there. Filter before the "exactly one file" test, so an excluded file neither matches nor makes a
  name ambiguous. A path written with a directory, or found at the root or in the module, is not filtered. Check 9 does
  not use this function and must keep accepting these names. Test: a bare name whose only file is under `.cargo/` gives
  no warning; one shared by a real file and a fixture warns about the real file.

Not built: no change to check 17's text, no sharing of code between `diff_changed_paths` and `diff_inputs`.

### PR 2: one merge for follow-up listings

- Extract the index-widening branch of `merge_base` into a helper that takes two index-tier entries of one file and the
  head revision's spec, and returns the first widened to the rules of both. It keeps today's handling of a pinned rule
  that is missing at head. `merge_base` calls it, and so does `merge_entry` in place of its own copy.
- `merge_entry` in `resolve_diff_since`: today's replacement for a higher tier also happens at equal tier when the
  listed entry comes from the older mapping and the new one from the head mapping. In both cases the replaced entry's
  reasons are kept, and pinned rules are united when both are index-tier. Its main reason is marked "(base mapping)"
  only when the replaced entry itself came from the older mapping and the new entry does not give the same reason, as
  `merge_base` does.
- `merge_entry` adds a reason so that a reason and its newly-routed twin never both appear: a tagged reason replaces its
  untagged one in place, and an untagged one is dropped when the tagged one is there.
- The loop over the head listing still skips entries with nothing new since `<prev>`; every entry it keeps then goes
  through `merge_entry`, and its hand-written equal-tier branch goes away. When the file is already listed at the same
  or a higher tier it passes only the new reasons, or the marked main reason when there is none. That single fallback
  covers remapped, widened and escalated entries.
- `merge_entry`'s unused `extra_reasons` parameter goes.

Tests, all through the command line except the helper's: an implementer goes from index to summary under the same reason
and its entry has the tag; the follow-up edits code of a module that pins one rule and, in a manifest, adds a pin on a
second rule that the earlier review already had from another module, and both rules are listed; a follow-up touching two
pinning modules gives each reason once; a follow-up edits a claimed file, drops the claim and changes `implements`, and
`--summaries --json` has the new manifest and `mapping` `head`.

Uncertain: the second part of the pinned-rules finding, a pinned rule deleted at head losing its text, could not be
produced through the command line. Deleting the rule changes the part's file, and a changed part is always listed with
its summary, never as pinned rules. The shared helper satisfies the outcome, and a direct test of the helper covers it.
Do not build a scenario or a new code path for it.

### PR 3: escalation beside a bookkeeping file

- `Entry` gets one field: the highest tier given by anything but a bookkeeping-only owner, or none. `Listing.add` keeps
  it. `resolve` tells the listing when it is adding the ancestors and own files of an owner that is not in
  `full_owners`; every other listing counts as non-bookkeeping without further changes.
- `merge_base` keeps the higher of the two sides' values.
- `is_bookkeeping_only_expansion` in `resolve_diff_since` is false when the entry is escalated and this tier is higher
  than in the earlier listing. A file the earlier review did not list needs no such test: all its reasons are new, and
  the existing look at the reasons decides it.
- The field is not added to the JSON output.

Tests: the mixed follow-up reports the module's CONTRACT as newly routed; the existing
`test_bookkeeping_only_follow_up_does_not_mark_spec_routing_expanded` stays unchanged and passes.

### Checks to run

`python3 -B scripts/test-spec-for.py` and `python3 -B scripts/spec-for check` for each PR, as `.agents/validation.md`
lists them: seconds each, nothing compiled. Both must also hold on the real tree: `check` reports 0 errors, and the PR 1
change in its warnings is explained. No other suite is affected. The inventory entry in `.agents/validation.md` stays
true, so it is not edited.

The PRs have no effect a user sees, so they are typed `chore` and need no changelog fragment (`AGENTS.md`, "Conventional
Commits" and "Changelog fragments").

## PR stack

| # | Bookmark name       | Findings                                                                | Rough size | Rule files |
| - | ------------------- | ----------------------------------------------------------------------- | ---------- | ---------- |
| 1 | `checks-tell-truth` | frozen citation, revision check, check 14 on narrowing, bare file names | 110 lines  | none       |
| 2 | `follow-up-merge`   | newly-routed tag, pinned rules, stale mapping text                      | 200 lines  | none       |
| 3 | `bookkeeping-tier`  | bookkeeping hides an escalation                                         | 80 lines   | none       |

Sizes include tests. PR 1 holds four fixes of about 15 to 40 lines each.

## Dependencies

None. `rules-reach-their-code` corrects manifests that this tool reads and changes no code of it, so either can land
first. A manifest edit there changes which warnings appear, so compare warning counts only against the same main. Its
manifest edits and this plan share no text beyond `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md` and
`review_feedback_queue/INDEX.md`, which every plan for triage outcomes edits.

The command-line parsing and `resolve_part` stay as they are.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tools-spec-lookup`: after claiming the plan, find its directory with
`cargo xtask records path plan/tools-spec-lookup`, then invoke the `agent-resumeable` skill with that file's absolute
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tools-spec-lookup/<nn>-<short-name>`. Never mark a PR
ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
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
`farhelm-plan-tools-spec-lookup-watchdog.json` in the parent directory of the executing checkout, never in the record.
Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory, and any
build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check` before
every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-JF35D: a changed command or flag updates every rule naming it. No command or flag changes here.
- R-JZ3D1: tooling assumes a single-user machine; the revision check guards against mistakes, not against an attacker,
  and needs nothing beyond that.
- R-WT3JB: no checks added only to detect hypothetical corruption; nothing is built for the unreachable case in PR 2
  beyond the helper the outcome asks to share.
- The concern triggers of root `INTERNALS.md` (R-3BX7G and those after it) name `scripts/spec-for --diff` as their
  check: trigger matching and its targets stay as they are.

### Must change

None. No rule describes how `scripts/spec-for` merges, marks or filters; its module docstring does, and each PR updates
it.

### Concerns

- R-3BX7G (supervisor wire): no, no product code changes.
- R-6D400 (terminal and agent hosts): no, same reason.
- R-RDJKN (hosted endpoints): no, the tool makes no connection.
- R-ZM4W8 (saved data): no, the tool stores nothing.
- R-QMPWJ (older sessions and resumed conversations): no.
- R-C5698 (installer and updater layout): no, the tool is not shipped.
- Wire message, protocol version or saved format: no. The tool's JSON output keeps its keys.
- What survives a restart: no.
- Installer, updater, Mac bundle or release site: no.
- The command line agents are taught, or what an agent sees in its terminal: no. That is the `farhelm` program; this is
  a repository script, and its options do not change.
- Outbound connection, credentials, trust or destructive action: no.
- A per-agent or per-provider branch: no.

## Release note

No release note needed.
