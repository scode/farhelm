# Remote shell greetings

## What this was about

A greeting from a remote shell could make a Linux host look unsupported or turn a connection failure into a protocol
error. Farhelm now skips up to 64 KiB of output before its command starts, including greetings without a final newline.
This works for setup, updates, uninstall, container checks and session connections. The fallback to clearer errors alone
wasn't needed.

## Things you should know

**SSH logins that force a fixed command can no longer connect**, even if someone configured that command to run
Farhelm's proxy. As agreed, Farhelm needs the login shell to run the command it sends. The binary protocol and GUI
layout are unchanged.

If a greeting is too long or the shell prints text and exits early, Farhelm explains how to silence startup files for
non-interactive SSH commands. A session connection can also report a greeting followed by a hang. Setup and container
commands keep their timeout messages. Text arriving after the command starts gets separate advice because a background
job could still be writing. SSH login failures and session limits take precedence.

Hosts and Copy, ordinary SSH host setup, update and uninstall, and eligible container checks can show an escaped excerpt
of up to 128 raw bytes, marked when cut. Hosts retains its longer command detail. Skipped greetings stay out of later
errors. Logs, agent replies and setup inside session environments get no excerpt. User manager environment reads stay
private and uploads containing secrets retain their fixed error.

A container host that only prints a greeting has answered, but Farhelm can't confirm its identity. Forget this host is
available only if Farhelm already has the machine and account on record.

## Open questions and possible follow-ups

None. The covered TODO and all three feedback items are closed.

## PRs

- [#6776](https://github.com/scode/farhelm/pull/6776/changes) separates startup output from command output.
- [#6784](https://github.com/scode/farhelm/pull/6784/changes) handles setup, updates and uninstall.
- [#6797](https://github.com/scode/farhelm/pull/6797/changes) handles container checks and identity decisions.
- [#6800](https://github.com/scode/farhelm/pull/6800/changes) handles session connections.

## Checks run, reused and skipped

On Ubuntu 24.04, recorder run `6d01d040-b31d-4e02-88fa-be194fad5cd6` passed all 933 selected tests on the tree of
`6f4784ea91ec`. No runtime skips. I ran `cargo nextest run --locked -p farhelm-helm --lib` with a filter for SSH,
access, transport, manager, provisioning, Podman and forgetting hosts to cover how the same greeting affects each
operation.

An earlier fixture failed to compile because it lacked the new reader state (`dc4acee6-01a2-433d-a937-df2a009d1cac`). A
timeout fixture closed stdout too soon (`76273465-6d78-49ae-ae5f-6caad44a5614`, reproduced in
`a120598a-b8ba-4465-83eb-12864ec16c1c`). Both are fixed. The exact timeout case passed in
`708d7191-c8be-4fce-9644-390607bb5aea` and in the final selection.

Helm library and test Clippy passed with warnings denied for Rust code. Cargo reported manifest warnings. Formatting,
whitespace, changelog and test-delay checks passed. The spec and instruction checks reported 379 and 15 warnings
respectively, with no errors. These checks cover the new rules, file ownership, release fragment and test fixtures.

I reran the affected checks after the wording changes. No earlier pass substitutes for final coverage. The Linux tests
exercise simulated Mac replies. I didn't run native macOS tests on the Linux worker or the full desktop and installer
suites because the changes concern how the helm reads SSH output, with no layout or installer changes.

## Review gate

Opus at high effort reviewed each PR. The fixes included preserving the original SSH status, keeping diagnostic text
private and distinguishing an unconfirmed host from an unreachable one. The first PR passed spec review cleanly. The
other three were reviewed, then verified by delta reviews. Whole-stack review caught a non-UTF-8 greeting during the CPU
check. A delta review verified the correction. The final Gemini 4 Neon High review found five wording issues. I
corrected and verified those locally, including punctuation in combined errors and a truncation label with no visible
excerpt.
