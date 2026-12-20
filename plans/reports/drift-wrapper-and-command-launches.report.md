### What this was about

We wanted to know whether Restart could recover the same conversation through a shell wrapper or a handwritten command.
The existing checks for built-in launches left that risk untested. All eight tracked terminal agents recalled a random
label after Restart and sent fresh reports for the same conversation in both new cases. We found no product bug.

### Things you should know

The wrapper stays alive above Claude, Codex, Muse and Antigravity. It replaces itself with Grok Build, OMP, Goose and
Pi. Both launches check for the environment variable the wrapper supplies. Codex also has to run its separate home probe
through the wrapper without session credentials.

The second case supplies its own start and resume commands. Seven agents check the expanded working directory with a
space and an apostrophe in its name. The OMP command keeps the agent first after environment assignments for capture, so
it skips that path check. Codex also has to open the workspace without asking for trust. These are opt-in tests. Running
both categories in full costs 32 vendor turns.

### Open questions and possible follow-ups

None. Coverage is limited to the installed versions below and one wrapper layout per agent.

### PRs

- [#5793](https://github.com/scode/farhelm/pull/5793/changes) checks wrappers and shares the existing Restart checks.
- [#5794](https://github.com/scode/farhelm/pull/5794/changes) checks handwritten commands and removes the covered TODO.

### Checks run, reused and skipped

On Linux, `python3 -B scripts/run-harness-drift.py --no-upgrade --category wrapper_prefix --category declared_command`
passed all 16 cases at `917216eaef1b`. No agent was upgraded. We reused those results at `4fb245c19c88` because review
edits left all 16 commands and expected outcomes unchanged. They clarified marker checks, guarded a future combination
of environment assignments and strengthened invalid-command tests.

| Installed version                                        | Wrapper PASSED · run ID                | Declared command PASSED · run ID       |
| -------------------------------------------------------- | -------------------------------------- | -------------------------------------- |
| Antigravity 1.6.1                                        | `e5a44823-1185-4c8f-b145-0d141bfa11d9` | `bb15cc73-ca47-435c-badd-b55480423fc6` |
| Claude Code 2.1.353                                      | `f5998a71-5e57-47c9-ad60-d8245332305d` | `4a88b006-8a01-4e97-8278-a4f2341ea0ce` |
| Codex 0.179.0                                            | `fd206cb3-b662-4c4e-b758-3607f71f3f88` | `7da9856d-f795-4907-9d59-50756054dbaf` |
| Goose 1.62.0                                             | `ddb88808-4429-44a0-8624-f94cfa090ac6` | `79c65e69-5181-4383-aae4-18f8e3aa6c7a` |
| Grok Build 2.0.15 (unified f5c6f2a85b5a, public 1.0.106) | `2f962f43-3d68-4433-bd3e-d9ff1c86d9ec` | `46a59b8e-25fe-4a88-a07d-96e70fc088f9` |
| Muse Code 1.5.1 (1.5.1-R11278.1)                         | `cf27e946-a92f-49d0-a686-0b0e363e2f0b` | `e19837bf-a1ff-4667-9c48-31db11dd6df7` |
| OMP 19.7.1                                               | `c6f82ffd-8db0-4569-b777-adf816281806` | `05c8fd0d-a427-4a97-b6c4-18fdac9e4078` |
| Pi 1.9.0                                                 | `dd1c3a0d-8e6c-467b-b170-d764ace7bad7` | `a8ccf281-5c47-479b-869c-ab415c1b3d79` |

The recorder ran `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'` to check launch
construction, rejection and cleanup. All selected tests passed without runtime skips.

- Wrapper draft and reviewed revision `65de16fc5912` passed 117 and 118 tests (`1fb7d64b-3c43-4302-b282-a18584a2037d`,
  `6fdd66f0-1c56-47b2-8359-c3f9b40c6d7e`).
- Combined draft and reviewed revision `4fb245c19c88` each passed 121 tests (`46c3a364-cb62-42ff-a8c2-65b153f666e5`,
  `a1644dd7-ecb4-47ff-ba86-774c00bb33cf`).

`--list` found eight agents in each category. `scripts/summarize-test-runs.py` found all 20 selected records. The
changed test target passed `cargo clippy -p farhelm --test e2e -- -D warnings`. Rustfmt on the changed Rust files and
dprint on the drift guide passed. `git diff --check`, `scripts/check-test-sleeps.py`,
`scripts/spec-for check --warnings --diff` and `scripts/check-agents-md.py` passed with routing and archived citation
warnings. We skipped the full workspace suite and Python runner tests because only test cases and documentation changed.

### Review gate

Opus 5.5 at high effort reviewed each PR. We addressed the findings, including clearer probe diagnostics and checks for
the specific reason a command was refused. The whole stack was reviewed against the spec at `4fb245c19c88`, then
corrected locally. Four comments now describe OMP and Goose more precisely. The final revisions `1505121b9b22` and
`921a62320b72` differ from their reviewed revisions only in those comments, so the runtime and Clippy results still
apply. No in-app text changed, so the user-facing text review was skipped.

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained only process documentation and queue
bookkeeping. The default TODO planning flow now also offers unplanned TODO entries linked to an effort (#5792). The TODO
entry this plan removes is not linked to an effort, so that change would not have offered it differently. Separately, a
planning PR queued the disposable-billing-safe-stop plan and linked its TODO entry to it (#5795); it merged after this
stack was tested. Neither changed code, specs or tests, and the landing monitor and an independent reviewer each found
no interaction with this plan. The rebase applied cleanly and left the plan's changes exactly as delivered.

#### The landing's spec review

It ran, because main had gained changes to the planning and effort instructions, not just the plan queue's own files. A
fresh review of the rebased stack, which also checked what main gained, came back clean. The stack changes no rule, and
the tests agree with every rule they rely on.

Observations from the review that need no change:

- The new wrapper test cites the Restart rule that most agents work with a shell staying alive above them, while OMP can
  lose conversation capture in one such layout (an accepted gap). That gap is why the OMP case uses a wrapper that
  replaces itself. The spec tooling flags the citation because test code cannot implement a product rule. That is
  expected: the drift tests' existing citations get the same flag.
- An older finding in the review-feedback queue says the Grok drift cases skip the check Farhelm runs before launch and
  Restart to confirm the installed Grok is Build 2.x. Any wrapper turns that check off, and the test setup always passes
  Grok's home through one. So a Grok release whose version output Farhelm would reject could still pass every drift
  case. This plan keeps that setup, so the finding also covers the new Grok cases. It stays with the review-feedback
  triage.

#### Fixes the landing made

- **Drift test guide wording.** The wrapper section said the wrapper must pass Codex's home probe through "without
  writing to its output or requiring a session token or supervisor socket". The probe tolerates other output, and the
  test goes further: its wrapper fails the probe if the probe receives a session token or supervisor socket at all. It
  now says the wrapper must pass the probe through, and that the test's wrapper writes nothing to the probe's output and
  fails the probe if it receives a session token or supervisor socket. This was a reviewer's optional suggestion,
  corrected in #5793 and checked with the spec tooling (no errors, and the edit brings no new spec rule into scope).

#### Checks

Checks run now, on the stack rebased onto the latest main at the time. The landed tree differs from it only in the
bookkeeping described after this list. These passed:

- `python3 -B scripts/spec-for check` (0 errors)
- `rustfmt --edition 2024 --check` on the five changed drift test files
- `python3 -B scripts/todo-picker.py check`
- `python3 scripts/check-agents-md.py`
- `python -B scripts/check-test-sleeps.py` (no unexplained delays)
- `git diff --check` on the stack's changes

`dprint check` on the four changed Markdown files reported two files, `.agents/run-all-tests.md` and
`.agents/validation.md`, as not formatted. In both, the lines it would rewrap are in sections this plan does not touch
(the brick-test helper entries). Main's own copies of the two files fail the same way, so this predates the plan. The
plan's own lines are formatted, and the other two files passed. A `dprint fmt` of those two files would fix main.

After the merges, the landing confirmed that main matches the tested tree apart from the plan queue's own files and one
TODO.md line, where the planning PR that merged during the landing (#5795) linked an unrelated entry to the plan it
queued.

Reused: the executor's runs, listed in the report above. They are one run of each of the 16 real-agent drift cases; four
recorder runs of `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'` (a draft and a
reviewed revision of the first PR, then of the whole stack); and `cargo clippy -p farhelm --test e2e -- -D warnings`.
They still apply: the rebase left the plan's changes exactly as delivered, the landing's one fix changed a sentence in
the drift test guide, and main gained no code since the stack's base.

Skipped: the rest of the end-to-end suite and every other test, since the plan changes only the opt-in drift tests and
documentation. Also skipped: a fresh run of the real-agent drift cases, which spends vendor turns and runs only when
asked; and on-demand CI, which landing does not require and which leaves the opt-in drift cases out.
