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
