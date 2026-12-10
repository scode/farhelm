### What this was about

The session list shows each agent session as working, waiting or idle, and flags a session whose agent is asking whether
to trust its workspace. Farhelm works this out by reading the agent's terminal screen, with per-agent rules written
against screens captured from older agent versions. When a vendor redraws its interface, those rules can quietly stop
matching: the status falls back to guessing from screen changes, and a question the agent asks no longer shows as
waiting. Until now, nothing checked the rules against the agents people actually have installed.

The plan adds that check as a new `screen_status` category of the opt-in real-agent drift tests
(`python3 -B scripts/run-harness-drift.py --no-upgrade --category screen_status`). It launches Claude, Codex, Muse and
Antigravity in an untrusted directory. Each agent's workspace-trust question must read as a recognized question, list
the session as waiting and raise the trust flag, and keep doing so for ten seconds. The test never answers the trust
question. It then drives Claude, Codex and Muse through:

- the idle prompt;
- a turn that shows as working, and its end;
- an approval dialog, and on Claude also a question from its AskUserQuestion tool, each of which must list as waiting;
- the model picker, and on Claude also the transcript view, which must leave the session listed idle.

Every step checks both what Farhelm's screen rules conclude and what the session list shows. No user's real vendor
configuration is touched. A unit test fails if an agent gains screen rules without joining the category.

The first live run found three places where Farhelm already misreads the current agents:

- **Claude Code 2.1.341**: opening `/model` listed the session as waiting, as if Claude were asking for approval. The
  picker's key-hint line was reworded, and Farhelm recognized the picker only by the old wording.
- **Codex 0.175.0**: the workspace-trust question was listed as waiting but not flagged as a trust question. Its
  key-hint line gained "^c quit", and the rule required the line to end before that.
- **Antigravity 1.5.27**: the workspace-trust question could stop being recognized, leaving the session listed idle with
  no trust flag. Antigravity sometimes draws its model and effort on their own row below the menu, and the rule only
  accepted them on the same row as the key hints.

The plan had ruled out changing Farhelm's screen rules, so the executor blocked with three options:

- **A**: fix the three rules in this plan, in a new PR below the tests.
- **B**: ship the tests as they are and file three TODO entries. The category would then fail on every drift run until
  the rules were fixed.
- **C**: re-capture the agent screens first, fix the rules against the new captures in a separate change, and land this
  plan after both.

The landing monitor answered on your behalf with A. Its reasons: each fix only widens a rule, so screens recognized
today stay recognized; B would ship a category that always fails; and C would make this plan wait on two other pieces of
work when the fix needs no new captures. It asked for unit tests built from what the live agents showed, keeping at
least one old-layout case per rule, for the captured agent screens to stay untouched, and for the Antigravity case to be
run more than once.

All three rules now accept both the old and the new screens. That fix is a separate PR at the bottom of the stack
(#5252), with a `fix` changelog entry.

### Things you should know

- **The Antigravity fix is confirmed live.** In the original failure, Antigravity was recognized at first and then
  missed once its separate model-and-effort row appeared, so a check that stopped at the first recognition could pass
  either way. The trust check therefore holds the question under observation for ten seconds and prints the screen's
  last rows when the hold ends. Two Antigravity-only runs after the fix both ended on the separate-row layout, still
  recognized and flagged.
- **The ten-second hold applies to all four agents, and one bad sample fails it.** That is deliberate: the session list
  would show that sample too, as a trust flag that drops and comes back. The terminal emulator applies synchronized
  output, so a half-drawn frame is not expected to trigger it. If this ever flakes, the failure message includes the
  screen that broke it.
- **Older Claude versions are still covered.** Farhelm now recognizes the model picker by "s to use this session only",
  which both the old and the new key-hint lines contain. The check for the old "Enter to set as default" is kept as
  well, so the old wording is documented in the rule. The new line's "enter to save" is deliberately not used, because
  it is generic enough that a different dialog using it would wrongly stop showing as waiting.
- **Codex ignores Enter for its first few seconds.** Codex draws its prompt before it has finished starting, and an
  Enter sent in that window is dropped. The test works around this by sending Enter again while the prompt stays idle
  (up to six times, five seconds apart); the live runs needed one resend. The landing monitor, answering the block,
  chose to leave the product side of this alone.
- **The Antigravity fix has one accepted gap.** Output that happens to look like Antigravity's indented model-and-effort
  row, directly below a trust menu left on screen, would keep that menu recognized. It needs an indented
  `<text> · <text>` row right under "enter Confirm", which is unlikely in agent output. The spec records this as an
  accepted gap.

### Open questions and possible follow-ups

- **Re-capture the agent screens.** The spec says Farhelm's screen rules are checked against captured screens of current
  agent releases. The captures are from Claude Code 2.1.319, Codex 0.166.0, Muse 1.4.14 and Antigravity 1.5.13, older
  than the agents the live run used. As the block's answer asked, this plan covers the three newer screens with
  hand-written unit tests instead, and the spec records that as an interim accepted gap until the next re-capture.
  Running the re-capture flow (`docs/agent-screen-fixtures.md`) would let the captured-screen tests cover the new
  layouts. It spends vendor turns, which is why it was left out here.
- **Codex `/model` right after start.** In Codex's startup window its busy spinner briefly lists the session as working,
  and a `/model` opened then kept that working status until the picker closed. This is cosmetic and was left alone, as
  described above. If you want it fixed, it would be its own TODO entry.

### PRs

- #5252 fix: recognize the current Claude, Codex and Antigravity screens (the three widened rules, their unit tests, the
  spec wording, a changelog entry).
- #5241 test: expose the screen readers to the drift tests (test-only hooks that let the drift tests ask Farhelm's
  screen rules what they conclude, compiled only for tests).
- #5242 test: check screen status against the live agents (the `screen_status` category, its documentation, and the
  removal of its TODO entry).

### Checks

Run:

- Live drift runs, `python3 -B scripts/run-harness-drift.py --no-upgrade --category screen_status`, with Claude Code
  2.1.341, Codex 0.175.0, Muse 1.4.28 and Antigravity 1.5.27, as recorder runs:
  - Full category, all four passed: antigravity `8ab0a8ef`, claude `f0e417cf`, codex `cbe38533`, muse `a34ce924`.
  - Antigravity only, twice more after the end-of-hold printout was added: `1c3e6230` and `2dbd79fd`. Both passed, and
    both ended on the separate-row layout.
  - An earlier full run on the fix, before the review changes, also passed all four: antigravity `3ea2ae2f`, claude
    `69f7e065`, codex `366b6118`, muse `89f8f73b`.
- `cargo fmt`, and `cargo clippy -p farhelm --test e2e`. The latter's only warning is the existing unused
  `save_ntfy_config` in the helm, which main also has.
- `scripts/check-test-sleeps.py` found no delays without a rationale.
- `dprint check` on the changed Markdown, and `python3 releasing/check-changelog.py format`.
- `python3 -B scripts/spec-for check`: seven errors, all citations of R-4FXJF and R-A6JEC in other plans' files under
  `plans/`. Main has the same seven.

Reused:

- Recorder run `95617b9c`:
  `cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e -E '<screen rules, captured-screen and drift unit tests>'`,
  118 passed, on the stack as first pushed this round (`87dae9db`). The edits made after it changed only spec text and
  the changelog entry, so its coverage still applies.
- `cargo clippy -p farhelm-supervisor --all-targets`, with and without the test hooks, was clean on the fix PR before
  its last edits. Those edits changed only comments in a unit test and spec text, so its coverage still applies.

Skipped:

- The full test battery and the other drift categories. The product change is confined to the screen rules, and the
  unit-test selection above runs every test of them.

### Review gate

- **Per-PR review: each PR passed a fresh-context Opus 5.5 high review.**
  - #5252: the first review led to stricter Antigravity handling. Its first restructure would have mistaken the old
    key-hint line for a model-and-effort row, which the captured-screen tests caught. The review also led to the
    either-hint Claude rule and the documented gap. The re-review found no correctness issues. Two wording nits were
    fixed.
  - #5241 passed its review earlier in the plan, and nothing in it changed except the rebase.
  - #5242 was reviewed again after the hold was added. That review found no bugs. Its main point, that a passing hold
    could not show which layout it covered, led to the end-of-hold printout. It also suggested folding two polling loops
    into one: the model-picker check and the trust-question hold. That was declined, because the two differ in timing
    and in what their failure messages explain.
- **Spec-compliance review: clean.**
  - The fix PR had its own review before its first push. That review led to:
    - the trust rules' spec saying the menus come from captured or live-seen screens;
    - the new Claude picker test being listed as evidence for the rule that a recognized screen with no state keeps the
      previous status;
    - the module that holds the screen rules declaring that it affects waiting alerts.
  - The whole stack was reviewed before delivery. That review found two spec gaps, both fixed in the fix PR:
    - The rule that screen rules are held to real captured screens had become stale. It now carries the interim accepted
      gap described under follow-ups.
    - The Antigravity look-alike-row gap had been documented only in code. It is now an accepted gap in the spec.
  - The re-review found nothing more to fix. One record-only note: the plan's goal file cites the wrong rule ID for
    "test hooks are never shipped". The hooks are still compiled only for tests, so nothing follows from it.

### Landing

#### What landed with it

Nothing that interacts with it. Since the stack was based, main gained the boat test harness rework (#5254), which also
narrowed the rule against startup sweeps and locks (R-7NVTN) to the user-facing product, plus plan bookkeeping. This was
the only plan in the round. None of that touches the screen rules, the drift tests or anything this plan relies on.

#### Review

An independent reviewer and I read the stack against main and against the plans still being built, with a skeptical eye
on whether the three widened rules now misread some other screen:

- **Antigravity:** no new false reading beyond the accepted gap the report describes. The trust menu's own key-hint line
  has the same `<a> · <b>` shape as the model-and-effort row, and the rule correctly refuses to set it aside.
- **Codex:** only the menu that offers "Back" accepts the new "^c quit" hint, as the live screen showed.
- **Claude:** two misreadings remain, both of the same kind as with the old wording, so not new. The model picker would
  read as waiting again if its footer wraps in a pane narrower than about 79 columns. And any other Claude screen whose
  bottom two rows contain "s to use this session only" would be taken for the model picker, so the session would keep
  its previous status (idle, say) instead of showing waiting.

The drift test is long, but each of its mechanisms has a stated reason. The spec-compliance review was clean. It found
no root product promise changed, only module rules the plan's answered block asked for, and the test hooks compiled only
for tests.

#### The fix the landing made

The independent reviewer found that the Antigravity accepted gap, in both the spec (R-PQ813) and the code comment, said
a model-and-effort-shaped row "directly below" a stale trust menu keeps it recognized. The code also accepts blank rows
between the menu and that row. The landing reworded both to say the row must be the last one, with only blank rows
between. Only wording changed; the reviewer confirmed the new text matches the code. The same correction applies to the
report's description of that gap, which says the row sits right under "enter Confirm".

#### Possible follow-ups

- The test resends Enter when an agent ignores it (the Codex startup window the report describes). The resend is sent
  only after the screen stayed idle for five seconds, but if `/model`'s picker opened in the instant between the last
  check and the resend, the resent Enter would choose a model in the picker. In Claude Code that saves the default model
  for new sessions. The test keeps private copies only of the files where Claude records workspace trust, and uses the
  user's own Claude settings otherwise, so this would change the default model of whoever runs the drift tests. That
  qualifies the report's statement that no real vendor configuration is touched. In Codex it would select a model too.
  It has not been seen, and the window is small. Resending only while the typed command is still in the input box would
  close it.
- The report's own follow-ups stand: re-capturing the agent screens, and Codex's brief working status at startup.

#### For plans still being built

- `directly-integrated-harnesses-acp` (#5245 to #5249) adds a second Antigravity harness, which Farhelm drives over the
  Agent Client Protocol instead of through Antigravity's terminal interface. Four exhaustive matches this plan added
  (one in the screen-reader test hooks, three in the `screen_status` drift test) will stop compiling when it rebases.
  The right resolution is to put the new harness in their "no screen or trust rules" arms. The reviewer checked that the
  category's coverage test then passes.
- `crates/farhelm/CONTRACT.md` has one `depends` line that this plan, `drift-subagent-report-rejection` (#5240) and
  `drift-bracketed-paste-delivery` (#5253) each edit. Their rebases must keep every entry.
- Smaller mechanical conflicts are waiting for the same two plans: the drift tests' shared imports against #5240, and
  the per-harness module's map at the top of `agent_kind/mod.rs` against #5253.

#### Checks

These checks ran on the rebased stack just before the landing's one fix, which changed only a code comment and one spec
sentence, so the build and test results still apply to the landed tree. `cargo fmt --all -- --check`, `dprint check` on
the edited spec file and `spec-for check` ran again after the fix, with the same results. Main after the merges is the
landed tree plus plan bookkeeping. The Rust builds and tests ran on the maintainer's SSH test worker, an arm64 (aarch64)
Ubuntu machine, to keep them off the shared development host; the source checks ran locally.

- `cargo clippy -p farhelm-supervisor --all-targets`, with and without the test hooks (`--features test-seams`), on the
  test worker: no warnings.
- `cargo clippy -p farhelm --all-targets` and `cargo clippy -p farhelm --bins` (the shipped binary, hooks off), on the
  test worker: only the unused `save_ntfy_config` warning in the helm that main already has.
- The screen rules' unit tests, the captured-screen tests and the drift tests that need no live agent
  (`cargo nextest run -p farhelm-supervisor -p farhelm --lib --test e2e`, filtered to the tests under `agent_kind::` and
  `real_agent_capture::drift::`), on the test worker: recorded run 083f0344-85c1-491b-a3d8-7b79459c3aa9, 199 passed,
  with no runtime skips. They include the three new rule tests and the new check that every agent with screen or trust
  rules is in the `screen_status` category. The count is higher than the report's 118 because this filter takes every
  per-harness test, not only the screen rules' and the captured screens'.
- `cargo fmt --all -- --check`, the test-sleep check, the changelog format check, and `dprint check` on the seven
  changed Markdown files: passed.
- `python3 -B scripts/spec-for check`: eight errors, none from this plan. All eight are in plan files already on main,
  citing two rules that other plans' unlanded PRs add: R-4FXJF (`ssh-host-credentials`) and R-A6JEC
  (`directly-integrated-harnesses-acp`). One of them is in this plan's own report, which names both rule IDs where it
  explains the errors; that is why the report counts seven and the landing eight. Main before this plan's PRs reports
  the same eight, and they go away as those two plans land with their rules.

Reused: the executor's live `screen_status` drift runs on Claude Code 2.1.341, Codex 0.175.0, Muse 1.4.28 and
Antigravity 1.5.27. The full-category runs (antigravity 8ab0a8ef, claude f0e417cf, codex cbe38533, muse a34ce924) ran on
the final screen rules and test, before the executor's last test change, which only prints the screen's last rows when
the trust-question hold ends. The two Antigravity-only runs (1c3e6230 and 2dbd79fd) ran with that printout. After them,
the executor changed only comments, spec text and the changelog entry, and pushed the stack as 87dae9db. These runs
spend real vendor turns and run only by opt-in, and nothing they exercise has changed since: the landing rebased the
stack onto a main that gained only the boat test harness, and its fix is wording. Skipped: every other suite and drift
category, since the product change is confined to the supervisor's screen rules, whose tests all ran above.
