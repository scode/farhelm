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

### Landing

#### What else landed

Two plans landed together in this round, this one first. The other is `tensorlake-snapshot-and-setup-follow-ups` (#6777,
#6783 and #6802).

Since this plan was started, main had gained eight other changes and eleven from the last round, besides the bookkeeping
of the plans:

- `keep-typed-messages` (#6763, #6766, #6769, #6770, #6771 and #6773), the move of many review findings into the user
  experience effort (#6796) and a note about an unreliable test (#6799).
- `host-setup-update-and-uninstall-follow-ups` (#6778, #6779, #6789, #6790, #6791 and #6792),
  `credential-delivery-follow-ups` (#6775, #6781, #6786 and #6787) and `tailscale-short-name-scoping` (#6782).

The last three work on the same connections to hosts. Their new commands on a host, such as the version check before a
Setup or Update of a stopped host and the reading of the setting that keeps sessions running after a logout, now skip
greetings too. If a host's startup files still get in the way there, Farhelm treats that as "could not find out". It
never takes it for "nothing installed" or "another machine".

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the two plans against each other and against what main gained. They found one bug and one new test
that would have failed. Nothing needs a decision from you.

The landing changed five things:

- **Forget this host was still offered in one case where the host had answered** (#6797). If the host printed a greeting
  and SSH then ended with its own error status, as it does when the connection drops at that point, Farhelm took it for
  a host that doesn't answer. For a container host whose machine and account Farhelm has never recorded, Hosts then
  offered to forget it and all its containers. Now a greeting counts as an answer in that case too, as you had decided.
  One rare case is left, the third under Leftovers. A new test covers it.
- A new test imitated a host's reply in the form it had before the last round changed it, so it would have failed
  (#6797). It now uses the current form. The product was right.
- The rule for greetings promised an explanation for every failure. It now says what the report says: setup, Update,
  uninstall and container commands that time out keep their ordinary message (#6800).
- A note for the docs writer says that an SSH login which forces a fixed command can no longer connect (#6800). No page
  mentions it yet.
- Two of the three review findings that this plan closes had moved into the user experience effort, so they are now
  removed there (#6784 and #6800). In TODO.md only this plan's own entry is gone.

Two fresh reviewers checked the first three changes and found nothing wrong. I added the docs note after that, and
nobody else has reviewed it.

#### What changed in the report

- "Forget this host is available only if Farhelm already has the machine and account on record" wasn't true for the case
  above. It is now.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
  The rule checker now gives 385 warnings instead of 379, and still no errors.
- The PRs are no longer drafts.
- The rest still holds.

#### Leftovers

The report lists none. The reviewers noticed four small things that I left alone. Nothing tracks them.

- If a host prints a greeting and SSH then ends with its own error status, a session connection says that SSH could not
  connect or log in, although the login had worked. The plan set this order on purpose, because that status usually does
  mean a failed connection.
- If a host prints more than 64 KiB and SSH fails at the same moment, the message can blame the greeting instead of SSH.
  The plan asks Farhelm to stop reading right at the limit, and the moment is very short.
- If a connection drops just after Farhelm's command has started on a container host that was never recorded, Forget is
  still offered. It was before this plan too, and Farhelm asks again whether the host answers when you confirm.
- One test is missing. If a session connection that hangs after a greeting went back to saying that the startup file
  "ended", no test would notice. The code is right today, and it is only a matter of wording.

#### Checks

Checks run now, on the two plans of this round together. What lands is the content of commit 27cf55b2. Merging gives the
commits new ids. Some of the large runs are from commits a little before it:

- 078e2356 is the first version after the rebase. After it, the landing changed one function, the check behind **Forget
  this host**, and its tests, one other test of the container checks, and the texts of two rules, and added two notes
  for the docs writer.
- 5275703a has all of that except the two notes.

On the test worker (Linux on arm64):

- On 078e2356: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6414 passed, 19 are
  ignored by design (run 01fb429f-d414-4e66-b69a-eef60159ade2).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed. The app's own code has not
  changed since.
- On 078e2356: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  b3e7033f-7c9c-4945-acd7-631975befe71). Every step of the second passed (run f9f2f197-23c1-4251-8f65-bc42954f199e).
- On 5275703a: the unit tests of the container checks, of forgetting a host and of changing its address,
  `cargo nextest run --locked -p farhelm-helm --lib` with a filter; 142 passed (run
  b71e4cae-98dd-4c08-8be4-9d9da15a0690). `cargo clippy --locked -p farhelm-helm --all-targets -- -D warnings` passed
  there too, which covers the code that the landing changed.

On two rented cloud machines (Linux on x86_64):

- On 27cf55b2: all unit tests of the helm, `cargo nextest run --locked -p farhelm-helm --lib`; 2750 passed, 2 are
  ignored by design (run f93b8c25-a9dd-4c42-a73b-612ae03fb28c).
- On 078e2356: all tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7868 passed,
  1 failed, 180 are ignored by design (run d6cbd4f3-6fde-4358-9c62-a976f2451688). The failure is the new test that
  imitated an old form of a host's reply. It is fixed and passes in the run above. One of those that passed checked
  nothing, because it needs zsh and the machine had none.
- On 078e2356: the app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  00a4e40e-4578-49a1-b578-23ed969f269a).

On the development machine:

- On 27cf55b2, these passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's 7 commits),
  `python3 -B scripts/test-gui-agent.py` (the tests of the tool with which agents drive the app),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown formatting) on the changed files, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- On 078e2356: `python3 -B scripts/check-gui-lints.py` and `python3 scripts/check-crate-layering.py` passed.

Skipped:

- A Mac, a real Tensorlake sandbox and a real remote host with noisy startup files. The tests use stand-ins for all of
  them.
- The project's own on-demand CI. Landing does not require it.
