### What this was about

Farhelm has a dormant feature, switched off at the helm, that lets one agent send a follow-up prompt into another
running Claude or Codex session. Farhelm types the prompt as one bracketed paste and then a submit key: Enter for
Claude, Tab for Codex (Codex's Enter steers the running turn; Tab waits behind it). None of the supervisor's own tests
can show that the real agents still behave the way this relies on, so the TODO entry asked for live drift tests: the
agent turns bracketed paste mode on, a multi-line prompt arrives whole without being submitted early, the submit key
works at idle, and a prompt sent while the agent is working queues behind the running turn.

This plan adds that as a new opt-in drift category, `prompt_delivery`, with one live case per agent the supervisor
delivers to (Claude and Codex). Each case starts one session, checks the paste mode, delivers a two-line prompt with a
tab in it at idle, and then, while a small script holds the agent's first turn open, delivers a second prompt and checks
that it waits for that turn to end. A unit test ties the list of live cases to the supervisor's own answer about which
agents have a delivery route, so an agent that gains one cannot ship without a live case. The plan also moved the rule
that fixes the two submit keys (R-D8ZF7) unchanged to the spec file that owns the per-agent answer, and corrected a rule
summary (R-ZD519) that left out a refusal its detail already stated: delivery is also refused until Farhelm's copy of
the agent's screen has caught up with its terminal.

The plan blocked once. Claude Code 2.1.341 fails the busy check: it shows the second prompt as "Queued" and does not
interrupt the running script, but as soon as the script finishes it hands the queued prompt to the model inside the same
turn, before the turn's own reply. The model then answered only the second prompt, and the reply the first prompt asked
for never appeared. The landing monitor answered the block on your behalf (2026-12-10, recorded under "Plan decisions to
revisit"): keep the check strict, deliver with Claude's busy case failing, file the open question in "Plan follow-ups",
and mark the failure as known in the drift-test docs so later drift runs do not file it again. Nothing changed in how
Farhelm delivers prompts, and the feature stays switched off.

### Things you should know

- Claude's live case fails by design until the follow-up below is settled. Every drift run that includes this category
  exits nonzero for that reason. The drift-test docs now say so, point to the follow-up entry by its bold title, and
  tell whoever runs the drift tests to still triage any other failure in this category, or a change in how Claude's busy
  check fails.
- The plan's done test changed with the decision: every check passes on Codex, and on Claude every check passes except
  the busy one. That held on the final code: Codex passed (run 9d06b2af-2105-4e99-9d3c-4a441853756a); Claude passed the
  paste-mode and idle two-line checks and failed only the busy check, in the same way (run
  778a2056-a05d-4d7d-935c-3b3bf144bf22). Earlier runs on earlier revisions of the same test agree: Codex passed in
  1edefe77-0cf1-4985-917e-6deef2248205, 93bf3b2d-2408-4e34-8d0a-c9514748bb42 and 42c094a8-873d-4987-9f83-12cf5bab1c8b;
  Claude failed the busy check the same way in 8c1c23ad-7f3b-4399-bb72-0e3f053ecac4,
  18233749-9f17-4b9a-8ad7-2b3bb2606fdd, 732ad3cd-91d5-4f61-876e-8e1673775b89 and 6e121565-cdf0-45a2-8fe3-a648ff3205e1.
- The busy check judges where the agent drew the second prompt relative to the first prompt's reply, not what the model
  chose to answer, so a model that happened to answer both prompts would still fail it on Claude.
- A code comment in the supervisor claimed the Claude route was verified to queue while busy. It now says what the live
  case found and points to the follow-up entry.
- Each case spends three short turns. The cases are ignored in normal test runs, CI and the release gate, like every
  drift category.

### Open questions and possible follow-ups

- The open product question is filed in TODO.md's "Plan follow-ups" as **Decide how a follow-up prompt reaches a working
  Claude.** It has to be settled before the feature is switched on: either find a Claude submit route that waits for the
  running turn to end (which changes R-D8ZF7), or accept Claude's behavior and document it (which changes the case's
  busy check). The design history kept for this feature records an earlier vendor check that found Claude 2.1.302
  queuing a pasted prompt after the running turn. I cannot tell whether Claude changed between 2.1.302 and 2.1.341 or
  that earlier check could not see the difference this test looks for. Either way, whoever settles the follow-up should
  add a history entry saying what 2.1.341 does; the TODO entry does not say so, so it is noted here.
- The farhelm crate's spec manifest still does not declare some supervisor modules the crate and its tests use directly
  (its database, installation and launch modules), so spec changes there are not routed to it. That predates this plan.
  The plan listed three manifest edges; two of them (the supervisor's terminal-host module, exported and depended on)
  landed on main with the screen-status drift plan first, so this stack carries only the third, the supervisor core
  module.

### The PRs

- #5253 — the test seam exposing which agents have a prompt-delivery route, and the spec moves and summary fix.
- #5255 — the `prompt_delivery` drift category, its docs and known-failure note, the follow-up TODO entry, and the
  supervisor comment correction.

### Checks

Run now, on the rebased stack:

- `cargo nextest run -p farhelm --test e2e -E 'test(/prompt_delivery::/)'` through the recorder: 5 of 5 passed (run
  c85e4acb-01cf-4a4c-bb08-a8524ac03b26).
- `python3 -B scripts/run-harness-drift.py --no-upgrade --category prompt_delivery`: Codex passed, Claude failed only
  the busy check as described above (runs 9d06b2af-2105-4e99-9d3c-4a441853756a and
  778a2056-a05d-4d7d-935c-3b3bf144bf22). It ran without upgrading the agents, so against the installed Claude Code
  2.1.341 and Codex 0.175.0, the versions every earlier run used.
- `cargo clippy -p farhelm -p farhelm-supervisor --all-targets --features farhelm-supervisor/test-seams`: no warnings in
  either crate. With `-D warnings` the build stops at an existing unused-method warning in the helm crate
  (`save_ntfy_config`), which this stack does not touch and which is on main as well.
- `cargo fmt --check` on the supervisor and farhelm crates, `dprint check` on the changed Markdown, and
  `python3 -B scripts/spec-for check` (no errors in the stack's files; its only errors are pre-existing citations in
  other plans' files).

Reused from before the rebase:

- `python -B scripts/check-test-sleeps.py`: clean. The new test file is byte-identical since then.
- The supervisor's prompt-strategy unit test: passed (run 72f7ceea-09b1-4405-9587-67829acec1d3). Since then the module
  holding it changed only in comments, and the clippy run above compiled it again.

Skipped: the workspace test battery and other runtime suites. The stack changes no product code: it adds ignored live
tests, a test-only seam, unit tests that ran above, comments, specs and docs.

### Review gate

Each PR passed its Opus 5.5 high review gate, and so did the rebase and the decision's additions. Every valid finding
was fixed in the PR it belonged to, among them a busy check that depended on what the model answered rather than on
where the agent drew the prompt. The spec-compliance review of the whole stack (two reviewers, one per half of the
routed rules) found no rule violated, made stale or missing and nothing that needs you. Its one fix-in-this-work
finding, a badly wrapped paragraph in a spec file, is fixed. The rule moves and summary fix match the plan exactly. Its
record-only notes: the kept design history for re-enabling agent prompts still says Claude queues a pasted prompt until
the turn ends, which the follow-up above should add to; and no rule cites the new guard test that ties the live cases to
the supervisor's delivery list, though one could.

### Landing

#### What landed with it

This was the only plan in the round. Since the stack was built, main gained `drift-subagent-report-rejection`, landed on
2026-12-10, and one TODO entry recording the landing monitor's decision on the ACP plan's text size question. That plan
reworked the helpers the drift categories share (how they wait for an agent to come to rest, read its command line, and
use Codex's shell mode), and this plan's new category uses those helpers. The rebase conflicted in three places, each
resolved by keeping both sides: the list of modules `crates/farhelm` depends on, the drift-test docs (both new
categories' run commands and paragraphs, each with its known-failure note), and TODO.md, where each plan had removed its
own "Drift test feature coverage" entry, so neither remains. The new category compiled against the reworked helpers
unchanged. It had kept its own copy of a screen text the helpers now share, which the landing fixed (below).

#### Review

An independent reviewer and I read the stack against main and against the plans still being built. Two spec-compliance
reviewers, one per half of the routed rules, checked it against the spec tree. Neither found anything to fix or anything
that needs you. We checked that:

- the submit-key rule moved word for word with its ID, and the corrected delivery-rule summary matches both its own
  detail and the supervisor's code;
- the new manifest entry letting the farhelm crate's tests reach the supervisor's core module follows the precedent the
  conversation-capture module set for the same tests;
- the widened submit-key unit test (the report's prompt-strategy unit test) now checks every agent kind. The list it
  replaced had left out Antigravity and the custom kind;
- each of the busy check's seven failure verdicts has a unit fixture, so none can pass by accident, and its time limits
  add up to 23 seconds, under the 30 seconds the held script waits.

The busy check carries more machinery than its verdict needs. The verdict comes from the final screen and the held
script's outcome; the script's heartbeat file and the three-second watch only make an interrupted turn fail sooner. That
is extra code, not wrong code, so it stays.

#### The fix the landing made

One fix, folded into #5255. The category kept its own copy of the "esc to interrupt" text that marks a running turn,
which the shared drift helpers now hold for every category. It now uses the shared one, so a vendor rewording that hint
is fixed in one place. A comment in it also named two helpers by names they lost when main reworked them, and it now
names the shared helper. The report says the test file came through unchanged from earlier checks; that is no longer
true of the landed file, though the change has no effect at run time.

#### Possible follow-ups

- The report's follow-up stands: settle how a follow-up prompt reaches a working Claude. When it is settled, two places
  that cite the TODO entry need updating with it: the comment on the per-agent delivery choice in the supervisor, and
  the known-failure paragraph in the drift-test docs.
- A drift run over every category now ends with two known Claude failures by design, this category's busy check and
  `subagent_rejection`'s. Both are marked as known in the drift-test docs.
- If the shared wait for an agent to come to rest took a condition, this category's own copy of that loop could go, and
  three places that look up a session's status in the session list could share one helper.

#### For plans still being built

- `directly-integrated-harnesses-acp` adds an Antigravity harness that Farhelm delivers prompts to directly rather than
  by typing them. After it rebases, two of this stack's tests fail at run time until it acts:
  - the per-agent submit-key test needs an arm for the new kind;
  - the category's guard test expects a live paste case for every agent with any delivery route. It should count only
    agents that run in a terminal or have the typed route.

  Its rebase also meets mechanical conflicts in the delivery route's doc comment, the delivery-rule summary (keep both
  additions), the supervisor service manifest's front matter, and the farhelm crate's dependency list.
- `ssh-host-credentials` rewrites lines next to the supervisor service manifest's exports line this stack changed; keep
  both sides.

#### Checks

The Rust build and tests ran on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine, to keep them off
the shared development host; the source checks ran locally. Everything ran on the rebased stack, and the checks the
landing fix could affect ran again after it. Main after the merges is the tested tree plus plan bookkeeping.

- `cargo clippy -p farhelm-supervisor -p farhelm --all-targets`, on the test worker, before and after the fix: only the
  unused `save_ntfy_config` warning in the helm that main already has. This build compiles the supervisor's new test
  seam and the new category against the shared drift helpers main gained since the stack was built.
- `cargo clippy -p farhelm --bins`, on the test worker, before the fix (which changed only test files): the same single
  warning. It shows the shipped binary builds without the seam, which only test builds turn on.
- The tests under `real_agent_capture::` that need no live agent, plus the supervisor's submit-key unit test
  (`cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e`, filtered to those), through the recorder on
  the test worker: 97 passed, with no runtime skips, both before the fix (run 97f19375-5e20-4073-8f68-a01d447e9a44) and
  after it (run 0fc8bbdf-fece-4719-a7fd-f9152a210a27). That includes the category's five tests, its guard test among
  them, and the report's prompt-strategy unit test, so these runs replace the report's reused run of it.
- `cargo fmt --all -- --check` and the test-sleep check (`python -B scripts/check-test-sleeps.py`), before and after the
  fix, and `dprint check` on the changed Markdown and spec files: passed.
- `python3 scripts/check-agents-md.py`, since the drift-test docs page is the real agent tests' flow file: no errors in
  any file this stack touches. Its errors are in two queued review feedback files, plus one warning in the triage
  archive, all already on main.
- `python3 -B scripts/spec-for check`: ten errors, none from this plan, the same ten main has. All ten cite two rules
  that unlanded PRs of the plans `ssh-host-credentials` and `directly-integrated-harnesses-acp` add: six in those two
  plans' own files and four in the report of `drift-status-dialog-detection`. They go away as those two plans land.

Reused: the executor's live runs of this category
(`python3 -B scripts/run-harness-drift.py --no-upgrade --category prompt_delivery`), in which Codex passed (run
9d06b2af-2105-4e99-9d3c-4a441853756a) and Claude failed only the known busy check (run
778a2056-a05d-4d7d-935c-3b3bf144bf22). They spend real vendor turns and run only by opt-in. Nothing on their path has
changed in behavior: the test file came through the rebase unchanged, the shared helpers main reworked are ones it does
not call at run time, and the landing fix swapped its busy-hint text for the shared constant holding the same text.
Skipped: every other suite and drift category, since the stack changes no shipped code: it adds an opt-in test category,
a seam compiled only for tests, a unit test, comments, spec files, docs and TODO.md.
