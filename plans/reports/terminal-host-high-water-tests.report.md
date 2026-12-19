## What this was about

A terminal client can stop reading while the terminal host has exactly 256 KiB waiting to send. The host still needs to
act on a buffered shutdown request. Otherwise it could keep the terminal open indefinitely without ever starting the
one-second deadline for sending its final reply.

The host already handles this correctly. Two changes to its comparisons had survived earlier tests and were dismissed as
performance differences. The agent host review found that either change could prevent shutdown. You asked for the same
checks in the terminal host.

## Things you should know

The new tests set up the exact byte count and check each decision separately. Above 256 KiB, the host may wait for the
client to read. At exactly 256 KiB, the host must stop adding output and still act on shutdown. Both tests pass today.
Deliberately changing either comparison fails the corresponding test. Neither host's runtime behavior, protocol or saved
test fixtures changed.

## Open questions and possible follow-ups

None.

## PRs

[#5759](https://github.com/scode/farhelm/pull/5759/changes) protects terminal shutdown at the output limit.

## Checks run, reused and skipped

- Ran `cargo nextest run -p terminal-host` to check the new cases alongside existing lifecycle and protocol tests. 118
  passed, with only the fixture writer ignored (run `0e2073e4-570c-4b54-8f12-1d4452e1ff7d`).
- Ran `cargo mutants -p terminal-host` on the two comparisons with one test thread and the three high-water tests. The
  baseline passed and the new assertions caught both changes (run `9e55d82d-db7e-4e95-8cbc-2320dea14cf1`).
- Ran `cargo +nightly llvm-cov -p terminal-host --branch --summary-only -- --test-threads=1` to check the 95% line
  coverage requirement. Lines reached 96.24%, branches 82.11% (run `b1fea7c4-7ee1-4bb8-9711-00c978b98ca0`).
- Terminal host Clippy on all targets with warnings denied, Rust and Markdown formatting, whitespace, test delays,
  instruction references and spec structure passed. Existing warnings concern an archived heading reference and spec
  routing, including unrelated references to the TODO list.
- The runtime, Clippy and delay checks cover the code in `cfd3acb4`. Only prose changed afterward. Skipped the agent
  host suite because only prose changed there. No other runtime code or interfaces changed to warrant wider tests.

## Review gate

Opus 5.5 at high effort found no correctness defects. Clarified the boundary and recorded the targeted mutation run. The
whole stack passed spec review clean at `75486bb0`. Skipped the wording review because no in-app text changed.

### Landing

#### What else landed

This was the only plan in its round. Since the PR's base, main gained only the queue's own commits (claims and this
plan's delivered report). None of it changes code, a spec or a test, and the landing's cross-plan review found no
interaction with this plan. The rebase applied without conflicts and left the plan's own changes exactly as the executor
delivered and tested them.

The cross-plan review also checked the new tests against the terminal host's code and spec. The test helpers they use
behave as the tests assume. The tests' setup puts exactly 256 KiB in the outgoing queue, not a byte more or less.
Deliberately flipping either of the two comparisons makes its test fail for the reason that test describes. The updated
test documentation in both the terminal host and the agent host matches the terminal host's spec on input, shutdown and
resource bounds.

#### The landing's spec review

Skipped. The executor's final spec review of the whole PR was clean, this was the only plan in the round, main gained
only queue bookkeeping since the PR was based, and the rebase changed nothing in the plan's own diff (checked by
comparing the diff before and after the rebase).

#### Fixes the landing made

None.

Nothing in the executor's report became untrue.

#### Checks

Checks run now, on the plan's PR rebased onto the latest main, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt -p terminal-host -p agent-host -- --check`, `dprint check` on
the changed Markdown, `python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py`,
`python -B scripts/check-test-sleeps.py` (no unexplained delays) and `git diff --check` on the PR's changes. All passed.
After the merge, the landing confirmed that main matches the tested tree apart from the queue's own files.

Reused: the executor's recorder run of `cargo nextest run -p terminal-host` (run 0e2073e4-570c-4b54-8f12-1d4452e1ff7d,
118 passed), its targeted `cargo mutants -p terminal-host` run on the two comparisons (run
9e55d82d-db7e-4e95-8cbc-2320dea14cf1), its coverage run
(`cargo +nightly llvm-cov -p terminal-host --branch --summary-only -- --test-threads=1`, run
b1fea7c4-7ee1-4bb8-9711-00c978b98ca0, 96.24% of lines), and its terminal host Clippy with warnings denied. They covered
the code at `cfd3acb4`, an earlier revision of the PR; after that only comments and documentation changed. Since the PR
was based, main gained only the queue's own commits, and the rebase left the PR's changes identical, so the tested code
is the code that landed.

Skipped: the agent host suite and anything broader, since the PR adds two terminal host unit tests and changes only
comments and documentation elsewhere.
