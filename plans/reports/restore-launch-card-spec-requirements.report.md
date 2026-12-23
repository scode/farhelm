## What this was about

When an agent runs a `farhelm` command that starts a session, Farhelm can ask you first, on an approval card. The spec
has a rule for what that card must show. An earlier cleanup that shortened long spec summaries (#5463) dropped three
things from the rule, and no other rule stated them:

- the agent's choices, such as model, effort, custom agent and permission flags;
- the full start command and the full resume command;
- the explicit statement that the ID of an existing conversation is also shown on cards that carry a first message or a
  wrapper command the agent supplied. (The shortened rule still asked for the ID on any approval naming a conversation.)

The cards themselves never stopped showing any of this, so nothing went wrong for users. The risk was that someone
changing the cards from the spec could have left out what you are approving. A code review found the gap, and at triage
you decided to restore them.

The rule (R-PQBQ7) now states all three again, in its summary and in its details. No code changed.

## Things you should know

- The rule now asks for slightly more than it did before the cleanup. The old wording asked for the commands only on
  cards that showed a command instead of an agent. The new wording asks for them on an agent's card too, beside the
  choices. The plan specified this, and the cards already do it.
- An agent that resumes over its protocol, such as Antigravity (ACP), has no separate resume command. Its card says that
  Restart runs the same command and resumes the conversation, and the rule now says so.
- Execution added three small things the plan did not list: a sentence saying that a shell's card shows the shell and
  its command, which another rule already required; the reason the resume command is on the card (a later Restart
  normally runs it without asking about YOLO again); and a history entry recording your decision, so that the next
  person who shortens this rule knows why the text is there.

## Open questions and possible follow-ups

Nothing here blocks approval. Two possible follow-ups remain, both there before this change:

- For a managed checkout, the rule says the card shows the exact folder and the repository. The rule for cards that
  create a new sandbox or container says they show whatever any launch card shows. Those cards show only the repository,
  because the folder does not exist until the machine does. The card is sensible and the wording is not. Execution left
  it alone because writing in an exception would narrow what an approval card promises, which needs your decision. I
  recommend one sentence saying so in the rule for new sandboxes and containers (R-GHTWC). The queued plan
  `agent-launch-env-card-size-prepare` already changes that rule, but not this part of it.
- No test checks that a launch card shows a custom agent. The code does show it. Every other choice the rule names has a
  test. Execution left the test out because this plan was limited to the spec. The rule is marked as checked by review
  as well as by tests until there is one.

## The PRs

- [#5974](https://github.com/scode/farhelm/pull/5974/changes): restores the launch-card requirements in the spec, lists
  the existing tests that cover them, and removes the finding behind this plan from the review queue.

## Checks

Run now:

- `python3 -B scripts/spec-for check`: no errors, and none of its warnings are about the changed spec files.
- `dprint check` on the changed spec files, the review queue's index and the open triage records: passed. The triage
  archive was not included: it already had formatting differences in older entries, which are frozen.
- `python3 scripts/check-agents-md.py`: no errors, and one warning that was there before this change.

Reused: nothing.

Skipped: all runtime tests, because no code or test changed. The code review found gaps in the rule's list of tests,
which were filled with existing tests. The spec review then read them and confirmed that the final list covers the rule,
apart from the custom agent.

## Review gate

- The code review (a fresh Opus reviewer at high effort) compared the rule with the code that draws the cards and found
  nothing serious. It raised four points. Three are fixed: the list of tests, the history entry's account of the old
  wording, and the reason given for showing the resume command. The fourth is the managed checkout wording under
  possible follow-ups.
- The spec-compliance review, by a fresh reviewer, found the change clean and covered by your triage decision and the
  plan. Afterwards one word was added at its suggestion ("normally", about what a later Restart runs) and checked
  locally, and the PR's link went into the triage record.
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

The two rule changes about skipping the sandbox question landed right after this one. They don't touch approval cards,
and the three don't contradict each other.

#### The landing's review

One reviewer checked the rebased change against the specs, and another reviewer checked how the ten plans and the recent
changes on main work together. They found one thing to fix. The short form of the rule (R-PQBQ7) could be read as
letting a card for Antigravity (ACP) show only the note about resuming, without the start command. The full rule and the
app always show the start command. I reworded the short form to say so. What the card shows did not change.

Two fresh reviewers then checked the landing's fixes and found nothing wrong with them.

The executor's report still stands.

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
