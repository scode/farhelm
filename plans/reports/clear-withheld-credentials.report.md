# Keep naming the agent whose old settings block a host

## What this was about

On sandbox and container hosts, older versions of Farhelm wrote settings into Claude's and Codex's own files. Farhelm
clears those once before it writes new launch credentials to the host. If the clearing fails, because the settings file
is malformed for example, the host shows a warning that names the agent, so the user knows which settings to repair.

If writing the launch credentials then failed too, the host showed only the failed write. The user could no longer tell
which agent's settings needed repair. An earlier plan (`recipe-claude-legacy-credential-cleanup`) made that more likely,
because Farhelm now rewrites the credentials file on every pass while the clearing keeps failing.

You decided on 2026-12-22 to narrow this plan to that warning, since the earlier plan already does the clearing.

Now, when both fail in one pass, Host details shows both problems. Replacing a credential that such an agent uses
reports both too.

## Things you should know

- What Farhelm writes to the host, removes from it or records about it is unchanged.
- A pass that runs out of time still shows only the timeout, as before. The next connection retries.
- Replacing a GitHub token on such a host reports only the failed write, not the agent's settings problem, because a
  save reports only what affects its own choices. Host details shows both.
- The rule for failed clearing (R-5QXB1) now says that the warning names the agent even when the write fails, except on
  a timeout. It also now spells out existing behavior: Farhelm rewrites or removes the credentials file even when it
  doesn't know what the file holds. The wording is the plan's. The history file records your decision.
- One edit the plan didn't list: adding a test reference put the credentials part of the product spec slightly over its
  size limit. To make room, the detail sentence for gateways that need extra headers (R-WFWGH) was removed. It only
  repeated that rule's summary, which stays.

## Open questions and possible follow-ups

None.

## The PRs

- #6003 `fix: name the agent when its host's credentials can't be written`: the fix, one new test, one changed test
  expectation, the rule edits, a changelog fragment and the removed TODO entry.

## Checks

Run now:

- `cargo nextest run -p farhelm-helm --lib -E 'test(credential_delivery)'`: 72 of 72 passed (recorder run
  7c0ec939-71f2-4633-af56-993ab292bbe0). An earlier run failed because the new test expected the wrong wording for the
  JSON error (cc863952-2b8a-4500-8f0f-7f4fce1bd25f). The test was corrected, not the code.
- With the fix taken out, the new test and the changed one both fail, as they should
  (2b5afc05-b7ed-4f9b-9a94-9122807b0ca1).
- Clippy for `farhelm-helm`, formatting, the test-sleep check, the spec check, the TODO check and the changelog check:
  clean.

Reused: none.

Skipped: end-to-end, desktop, installer and provisioning container tests, because nothing here reaches them.

## Review gate

- Code review (Opus, high effort): no problems found; three overlong comment lines were rewrapped.
- Spec-compliance review of the whole change: reviewed clean at the delivered revision.
- User-facing text review: skipped. No text the user sees was added or reworded. Two existing messages now appear
  together, joined the way Farhelm already joins them for GitHub failures.

### Landing

#### What else landed

This plan was one of seven that landed together, in this order: remote localhost links on the Mac
(`non-strict-loopback-mac-refusal`, #6009), permission requests after lost agent output (`acp-gap-stale-tool-actions`,
#6002), ended sessions whose agent process Farhelm refused for good (`exited-unusable-direct-agent-unknown`, #6008),
sandbox size on approval cards (`agent-launch-env-card-size-prepare`, #5993), warnings about old agent settings
(`clear-withheld-credentials`, #6003), three small gaps around hosts and launches (`helm-hosts-and-launch-gaps`, #5995,
#6005 and #6006), and choices and processes lost with an agent's background process (`direct-agent-host-loss`, #6001,
#6004 and #6010).

Nothing that reached main after this plan was built changes how credentials are written to hosts, and none of the
round's other plans does. The rebase left the change as it was.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs. Three more reviewers checked how the seven plans
and the recent changes on main work together: one for the desktop app, one for the helm, and one for the supervisor and
the protocol. They found nothing to fix here. The first reviewer also checked the one edit that the plan didn't list:
removing a sentence from the rule about gateways that need extra headers. The rule's summary says the same, so nothing
is lost.

The executor's report still stands, except that its test runs were made before the rebase. The suites under Checks ran
on the rebased code. The executor's runs with parts of the change deliberately broken were not repeated.

#### Checks

Checks run now, on Linux, on the round's seven plans together. The code that landed is the same as in commit 62b530b1.
The commits on main have other IDs, and main also gained two small changes meanwhile, to the agents' records tool and to
planning documents, which do not touch this code. Part of the checks ran just before the landing's own fixes, on commit
4bc0c3a6. After that commit only one fix changed code, the one for a refused process after a failed Delete. It is in the
supervisor alone, and the supervisor's checks were run again with it. The other fixes changed comments and the wording
of rules.

On the version that landed:

- The supervisor library suite, `cargo nextest run --locked -p farhelm-supervisor --lib`, on a boat sandbox: 2209
  passed, and the 12 others are ignored by design (run 275b660b-6e70-4450-92a2-8341ac1ad429).
- The new test for that fix, run once with the fix taken out, on a boat sandbox: it fails as it should, because the
  session shows as ended again (run 419b34e1-d746-4ae9-b55d-0189bca9647b).
- `cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings` passed, on a boat sandbox.
- End-to-end tests with real helm and supervisor processes, on a boat sandbox:
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(MODULES)::/)'` with the modules `direct_agents`,
  `session_lifecycle`, `agent_relay`, `host_connection`, `host_restarts`, `structured_launches`, `restart_with_resume`
  and `merged_hosts`: 181 passed (run 5ee15e6d-8fb7-487a-ad3a-c23aca4c575e). One of them printed `SKIPPED`: the sandbox
  has no zsh, so the connection to a remote host whose login shell is zsh was not checked.
- `cargo fmt --all --check` and `python3 -B scripts/spec-for check` passed.

Just before the landing's fixes:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 5008 passed in all (runs ecd32f7d-f47d-4847-9e57-d02107f4eb88 and 416d6dd9-a42b-47ce-9fbb-2d1c46abc87a).
  The 4 other tests in the suite are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2349 passed, and the 2
  others are ignored by design (run dcfe23fa-5454-418d-a8f4-cc5f630a4bf1).
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2600 passed, and the 13 others are ignored by design (run 4e2df822-29eb-42b3-9d6c-a86323fa18ce).
- The tests of the terminal model and of the command that starts a session from another one,
  `cargo nextest run --locked -p farhelm-grid-model -p farhelm --lib --test links --test model --test paths --test fixtures --test spawn_cli`,
  on a boat sandbox: 156 passed (run 5b9f07d0-bfe3-4339-bd99-939cbdc7a994).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py`, which compares every scene of the app with its reference picture: all match
  (run 17da28bc-7ed9-4fed-ad6f-291e9dbfdac9).
- `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py` passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only an older entry in the archive of triage
decisions. That file's older records are not edited, so it was left alone.

Reused: no executor run is counted here as a pass of the landed code. The executors' runs with parts of a change
deliberately broken were not repeated. They show that the new tests notice the problems, on the code before the rebase.

Skipped:

- The other end-to-end tests, the smoke test that drives the real app, and the installer and provisioning tests. The
  library suites and the end-to-end tests above cover the code this round changes.
- A Mac. The landing has none, so the change to remote localhost links ran only in its unit tests.
- Live agents, which cost paid turns.
- On-demand CI. Landing does not require it.
