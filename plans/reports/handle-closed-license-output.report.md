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

### Landing

Piping `farhelm-desktop --licenses` to `head`, or quitting a pager early, now ends quietly and counts as success. A full
disk or any other output error that reaches the command still fails it with the reason.

This was the only plan in the round. Since the work was based, main had gained #7054 (remember maximizing the window on
first launch) and #7052 (drop the `· exp` mark from the chat prompt line). The first changes the same app, but
`--licenses` returns before any window code runs, so neither affects this plan. #7057, which makes the agents' records
tool explain its failures and fetch less, reached main just before this merged. It came after the reviews, so I checked
it myself. It has no code, rules or text in common with this plan.

The rebase conflicted only in the TODO list, where this plan and #7054 had each removed their own entry. I kept both
removals. I also corrected one code comment, which cited a rule about release checks for something that rule doesn't
say. The code itself is as delivered.

Two fresh reviews ran at landing, and both were clean. One checked the whole change against the product's rules and
followed it into the release build and the notices window. The other compared it with what main had gained before #7057.
I made the comment fix after them and verified it locally.

One gap remains. If the command starts with a standard output it isn't allowed to write to, such as a file opened only
for reading, it prints nothing and still reports success, because Rust's standard library ignores that error. The
reviewer knows this from the library and didn't run it. The command did the same before this plan, and
`farhelm licenses` does too. I left it because it takes an unusual setup and is separate from a reader closing the pipe.

I ran no new runtime tests. The code is as the executor tested it, and nothing main gained affects it. I reused the
executor's three passing tests (`d51ae1d9-deaa-4901-b6aa-c1f51f765309`) and its check of the real command with a closed
pipe and a full device (`19840ee2-917e-4b41-97eb-b3f8107df89b`). Both ran on x86_64 Linux. Nobody ran this on a Mac.

On the test worker (arm64 Linux), the Rust linter passed for the desktop app before the comment fix, both as normally
built and with its agent testing feature. I allowed one lint, because the supervisor's session start code already fails
it on main (an error type with one much larger case, `large_enum_variant`). It still needs a fix, and I left it because
it is unrelated to this work.

The spec check reported no errors and the same 371 warnings the executor saw, both before the merge and on main
afterwards. I reran it and the Rust formatting check after the comment fix. The whitespace, changelog, instruction,
TODO, Markdown formatting and test delay checks passed before it. Main now matches the tree I checked, apart from #7057,
status changes in the plan queue and another plan's newly delivered report. I skipped the other test suites because only
this one command changed.

```sh
cargo clippy --locked -p farhelm-desktop --all-targets -- -D warnings -A clippy::large-enum-variant
cargo clippy --locked -p farhelm-desktop --all-targets --features agent -- -D warnings -A clippy::large-enum-variant
python3 -B scripts/spec-for check --warnings
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed-Markdown>
cargo fmt --all --check
git diff --check <base> <tip>
```
