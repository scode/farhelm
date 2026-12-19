## What this was about

Three terminal integration test binaries had their own copies of the same wait loop. Changing one could have left the
others using a different timeout. The spawn, client and stop test binaries now use the existing shared poll.

## Things you should know

The poll tries the condition before checking the ten-second deadline and waits 20 ms between attempts. Each test still
decides how to tell whether its process is alive. A successful stop must still have ended the host by the time the
command returns. The tests allow its child to exit later. No product behavior changed.

## Open questions and possible follow-ups

An older comment in the stop tests says a sleeping program would outlive its agent host until the sleep finishes.
Ordinary shutdown also sends the child's group a hangup signal, which can end the sleep early. The test uses `cat` and
checks that it exits, regardless of the cause. The comment can be dropped separately.

## PRs

- [#5731](https://github.com/scode/farhelm/pull/5731/changes) shares the terminal host polling helper.

## Checks run, reused and skipped

- All 31 tests passed on Linux with no skips in recorded run `de068179-3e6e-4e85-89fb-8def02893bbb`.
  `cargo nextest run -p farhelm --test terminal_host_spawn --test terminal_host_client --test terminal_host_stop` ran
  each test in its own process so the zombie checks see only that test's children.
- Clippy with warnings denied passed on all three targets, including the two newly compiling the support module.
  Formatting for the farhelm crate, the test sleep checker and diff whitespace checks passed.
- No earlier checks reused. Skipped other suites because only these three binaries changed how they call the poll. The
  support module itself changed only in comments.

## Review gate

Opus 5.5 at high effort found no correctness issues. I clarified which waits use the shared timeout and updated the
fixture comments. The whole-stack spec review was clean at `3057b8892e57`. Skipped wording review because no user-facing
text changed.
