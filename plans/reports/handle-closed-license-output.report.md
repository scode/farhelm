# Desktop license output

## What this was about

Piping `farhelm-desktop --licenses` to `head` or quitting a pager early could print a Rust panic and make the command
fail even though the reader already had what it wanted. The desktop command now matches `farhelm licenses` and exits
successfully without a diagnostic when the reader closes the pipe.

## Things you should know

Other output errors still fail the command. The error names the license notices and includes the operating system's
reason. The command still prints the same text as the Open-Source Notices window and exits before starting the app.

## Open questions and possible follow-ups

None.

## PRs

- [#7056](https://github.com/scode/farhelm/pull/7056/changes) Handle early closure of desktop license output.

## Checks run, reused and skipped

- On x86_64 Linux, recorded `cargo nextest run --locked -p farhelm-desktop --bin farhelm-desktop` passed all three tests
  with no skips (d51ae1d9-deaa-4901-b6aa-c1f51f765309). They check the exact bytes, immediate and partial writes to a
  closing pipe, and the distinction between a closed pipe and a full disk on write and flush.
- `cargo build --locked -p farhelm-desktop --bin farhelm-desktop` passed. A recorded process check of
  `farhelm-desktop --licenses` (19840ee2-917e-4b41-97eb-b3f8107df89b) saw 945,481 bytes including dependency and font
  notices, silent success with a closed pipe and exit 1 with a diagnostic on a full device.
- Rust and Markdown formatting, diff whitespace, changelog format, instruction references, test delay and spec checks
  passed. The spec warnings concern existing rules unrelated to license output.
- No earlier runs reused. Skipped the full workspace and GUI suites and a Mac build because the change is confined to
  platform-independent output before app startup. The window and the other binary are unchanged.

## Review outcome

Opus found no correctness issues. Both wording suggestions were applied. The whole stack passed spec review at
`8dc200c60732`. Gemini 4 Neon found no user-facing wording issues.
