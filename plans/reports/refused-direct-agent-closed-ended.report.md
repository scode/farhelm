## What this was about

An Antigravity (ACP) session runs its agent in a separate host process that Farhelm's supervisor talks to. Sometimes the
supervisor gives up on such a host for good, for example because the host's saved state can't be read. From then on it
can't tell whether an agent still runs there, even if it saw the agent exit earlier. The session then shows as failed,
and Farhelm doesn't count its agent as ended.

A code review found a gap in that. When you deleted such a session, or its supervisor was stopping, the session was
listed as having an ended agent until the host was dealt with, which can take up to about a minute. If you uninstalled
Farhelm from that machine in the same window, the check that stops an Uninstall while sessions still run could let it
through, although an agent might still have been running. The review found this by reading the code. Nobody is known to
have hit it.

At triage this was recorded as a fix without a question to you, because the existing rules already say that such a
session must not count as ended.

Such a session no longer counts as ended while it is being deleted or its supervisor is stopping, so an Uninstall in
that window now refuses. Underneath, once the supervisor closes its connection to a session's agent process, it answers
that it can't tell whether the agent still runs.

## Things you should know

- This also covers a failed session whose agent ended normally. While such a session is being deleted or restarted, or
  its supervisor is stopping, it now doesn't count as ended for that short time. An Uninstall, or another Delete or
  Replace of that session, started in that moment can refuse, and works again once the operation is over. The rule text
  approved with the plan covers every closed connection, because once closed it no longer shows whether the supervisor
  had given up on the host before.
- One rare case gets worse. If a Restart fails and writing the previous run back to the database then fails too, for
  example because the disk is full, the session is stuck until its supervisor restarts. Stop, Restart and the app's
  Delete refuse, mostly saying to try again shortly, which doesn't help. That was already so for a session whose agent
  still ran, and is now also so for one whose agent had ended. The executor first fixed this, then took the fix out when
  the spec review objected: your rule that a machine's own disk is assumed healthy accepts the results of a failed disk
  write and asks for no recovery code (R-DCCV6). That is why it is left as it is.
- Triage set a limit of about 100 lines for code, tests and spec text. The change adds 96 and removes 29, and many of
  the removed ones are rewrapped text. Work went on because added lines alone are within the limit; counting both, it
  is 125.
- Beyond the plan, three spec files (host setup and Uninstall, agents' own requests, session actions) now list the rule
  about ended sessions as one they depend on. No rule changed by this.

## Open questions and possible follow-ups

None.

## The PRs

- [#5973](https://github.com/scode/farhelm/pull/5973/changes): stops a closed connection from reporting its agent as
  ended, adds tests, and removes the finding behind this plan from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm-supervisor --lib`, filtered to the tests of Antigravity (ACP) sessions' agents,
  of session status and of session deletion: 442 of 442 passed (run `d4e9f3b5-0ee6-47d6-813a-417fd11be93a`). Only spec
  files and the triage record changed after it.
- Both changed tests were also run against the old behavior, before the code review's small edits to them, and failed as
  they should (run `d8e3ee6e-7457-42fa-a17a-0524ac6170b4`).
- `cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/spec-for check` passed.

Reused: nothing.

Skipped:

- The wider test suites. Uninstall, agents' own requests and session actions do read the changed answer, but their code
  didn't change, and "not known to have ended" is an answer they already handled.
- Nobody tried it by hand in the running app, because it needs a host the supervisor has given up on and an Uninstall
  within seconds of a Delete.
- Nothing was built or run on a Mac, because this change has no Mac-only code.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found the fix itself correct. It raised the failed Restart case
  described above, and asked for a clearer PR text and a better test name, which were done.
- The spec-compliance review: reviewed, then verified by three further reviews of what changed. They asked for the added
  fix for the failed Restart to be taken out, and for the three spec files above to declare what they rely on. The last
  review was clean. Only the PR's number in the triage record changed afterwards.
- The user-facing text review was skipped, because no wording in the app changed.

### Landing

#### What else landed

This plan was one of ten small changes that landed together, in this order: clicks on a slash menu that has just moved
(`slash-menu-click-unshown-frame`, #5971), `/clear` in a guarded session when output is lost
(`guarded-clear-gap-fail-closed`, #5964), bulk Replace (`bulk-replace-direct-agent-snapshot`, #5967), sessions being
deleted while their agent can't be reached (`refused-direct-agent-closed-ended`, #5973), failed launches whose agent may
still run (`direct-agent-failed-before-host-column`, #5977), importing an SSH host that is this machine
(`import-colliding-ssh-host-clear-trust`, #5972), the export choices in Settings
(`config-export-lock-opt-in-checkboxes`, #5984), and three changes to written rules only: approval cards for launches
(`restore-launch-card-spec-requirements`, #5974), and what skipping the sandbox question allows in the launcher
(`launcher-sandbox-skip-live-state-spec`, #5975) and in Add host (`add-host-sandbox-skip-size-spec`, #5979).

The plan about failed launches (#5977), which landed right after this one, changes the same rule about when an agent
counts as ended. The rebase had conflicts there, in the rule and in comments. I kept both: an agent counts as ended if
Farhelm saw it exit while still connected to it, or if there is proof that the launch left nothing running.

#### The landing's review

Two reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs, and another
reviewer checked how the ten plans and the recent changes on main work together. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Checks

Checks run now, on Linux, on the round's ten plans together. The code that landed is the same as in commit 340ff123,
called the landed version below. The commits on main have other IDs, and main has one more change that these runs did
not include: a test of table column widths that no longer needs a graphics card (#5989). It reached main as this landing
began, and none of the ten plans touches it.

On the landed version:

- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2565 passed (run 839bbfa2-f64e-4abb-9800-9a4cce64fd2d). The 13 others are ignored by design.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Just before the landing's last fix, which makes bulk Replace refuse a session whose agent may still be running:

- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2339 passed (run
  550d0f8a-2aae-4390-9d39-c546b1db6b73). The 2 others are ignored by design.
- The end-to-end tests of directly run agents and of a session's life,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(direct_agents|session_lifecycle)::/)'`, on a boat
  sandbox: 112 passed (run b046db89-5003-445f-91d9-5d1b5eca32a1). In one of them, the step that needs zsh was skipped,
  because the sandbox has none.
- The test for the session list, with the landing's fix to the list taken out on purpose: it fails, as it should (run
  037717c8-9da7-4632-8305-10efc571eac5).

Before the landing's fixes, which changed only the supervisor and the text of rules:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4976 passed in all (runs 3c260946-45d2-4c5a-bdf3-086896996855 and 8e670956-10b0-47ac-aa2b-3003e0773b72).
  The 4 other tests in the suite are ignored by design.
- `python3 scripts/check-gui-goldens.py` for every scene of direct sessions and of settings export and import, which
  compares each with its reference picture: all match (run d905b5fc-0a55-4da4-9c90-ff5c146d1bfc).

These were not repeated, because the later fixes don't change the helm or the desktop app, and the supervisor suite
covers the last one.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The rest of the end-to-end tests, and the installer and provisioning tests, because nothing they cover changed.
- Real agents and a Mac. The landing has no Mac, and a real agent can't be made to lose output or fail a launch at the
  right moment.
- On-demand CI. Landing does not require it.
