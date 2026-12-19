# Fix the terminal test’s readiness race

## What this was about

The Linux release check failed when a test caught its own helper writing to a pipe. It needed to see the child exit
while the helper still held the terminal open, then receive more terminal output. The child could exit as soon as it
read the helper’s process ID from the pipe, before the shell restored the helper’s standard output.

## Things you should know

A separate shell now writes the helper’s ID to the cleanup file and then the pipe. The helper keeps its output on the
terminal throughout. The test still checks the exit code and live helper at child exit. On Linux it also checks the
output descriptor then and asks for another line afterwards. macOS revokes the terminal at exit. The test is back in the
deflake sweep. No shipped behavior changed.

## Open questions and possible follow-ups

If the child dies before opening the pipe, the writer can be left waiting for a reader. The cleanup guard covers the
long-lived helper. I left the short-lived writer without a second guard to avoid signaling a reused process ID.

## PRs

- [#5727](https://github.com/scode/farhelm/pull/5727/changes) keeps the descendant’s stdout on the PTY during readiness.

## Checks run, reused and skipped

The exact test passed 20 of 20 isolated Linux runs in recorder batch `9f16e560-9661-4246-8639-d90dddd25bd8` with four
slots and zero retries. Each ran
`cargo nextest run -p terminal-host --test host_lifecycle -E 'test(=the_exit_is_reported_while_a_descendant_holds_the_pty)'`.
This checked the new fixture. I didn’t measure the old failure rate.

Terminal-host formatting and all-target Clippy, the test delay check, dprint, the TODO checker, the instruction checker
and whitespace checks passed. The instruction checker warned about an unrelated archived citation. The runtime batch
covered `ad9a0acf` with the fixture edit. Clippy and the delay check covered `519a1cf9`. I reused those results at
`a2a7e7df` because only comments and bookkeeping changed afterwards. I skipped broader suites and macOS because only
this fixture changed and the descriptor check that failed runs on Linux.

## Review gate

Opus 5.5 at high effort found no correctness defect. I clarified the cleanup limitation, the observation points and the
archive entry. The whole stack passed spec review at the submitted revision. I skipped the wording review because no
in-app text changed.

### Landing

#### What else landed

Nothing that could interact with this round. Since this PR's base, main gained only queue bookkeeping (this plan's
report and other plans' claims), and this was the round's only plan.

#### The landing's spec review

Skipped, because nothing could have changed since the executor's own review. That review covered the whole PR at the
delivered revision and was clean. This was the round's only plan, main gained only queue files since the PR's base, and
the rebased diff is byte-for-byte the delivered one.

#### Fixes the landing made

None. The landing's cross-plan review (a fresh reviewer that reads the diffs before anything merges, and runs even when
the spec review is skipped) found nothing to fix. It confirmed that the helper's own output never leaves the terminal
now, because only the separate writer process redirects its output to the cleanup file and the pipe. It also confirmed
that the writer ignores the hangup sent when the child exits, so it cannot fail spuriously at that moment. The flake's
original entry moved to the archive unchanged, followed by a new closing entry. The TODO entry that asked for this fix,
the flake's Deflake entry in TODO.md and its exclusion from the deflake sweep are all gone.

It noted one small thing for the record. The archive's closing entry names the plan's branch ("Fixed in
`plan/descendant-pty-readiness/01-keep-stdout`") rather than the PR, and the branch is gone once the plan lands. The
history of that line still leads to #5727. The landing left it rather than edit archive text after review. If you want
the PR number there, it is a one-line follow-up.

Nothing in the executor's report was made untrue. Its open item stands: if the child dies before opening the pipe, the
short-lived writer can be left waiting, and no cleanup covers it.

#### Checks

Checks run now, on the rebased PR, which is the tree that landed:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on the changed Markdown
  files, `python3 -B scripts/todo-picker.py check` and `python -B scripts/check-test-sleeps.py` (322 delays inspected,
  none lacking a rationale).
- On the test worker (arm64 Linux): `cargo clippy -p terminal-host --all-targets -- -D warnings`, clean; and through the
  recorder, `cargo nextest run -p terminal-host` (bf20d4e2-0198-4a59-a200-a4776503bfaf, 116 passed, 1 skipped), the
  whole terminal host crate, including the changed test. The skipped test, `write_golden_fixtures`, writes protocol
  fixtures and is marked to run only by hand. This is one arm64 pass of the crate, alongside the executor's 20 isolated
  x86-64 runs of this test.

Reused, all made on the PR before the rebase: the executor's 20-run batch of this test
(`9f16e560-9661-4246-8639-d90dddd25bd8`), its instruction checker run (`python3 scripts/check-agents-md.py`) and its
whitespace checks. The rebase changed nothing in the PR's diff, and main gained only queue bookkeeping, so they still
apply.

Skipped: other crates' tests and the end-to-end suites, since only this one test's setup changed; and macOS. The check
that failed is Linux-only, but the new writer step also runs there. It is plain POSIX shell, so no macOS run was made.
