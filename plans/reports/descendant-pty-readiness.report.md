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
