### What this was about

This is about the sessions Farhelm draws itself, over the agent's own protocol (ACP). Antigravity (ACP) is the only
agent that uses them so far. Such an agent runs in a small background process of its own, its host, which keeps running
when the Farhelm service on that machine (the supervisor) restarts.

Sometimes a launch is cut short, so Farhelm has a failed session but no address for its host. After a restart Farhelm
took that to mean that no host had ever started. That isn't always true. While Farhelm was still trying to find the host
again, it could record the launch as failed, although the host was running. The next restart then stopped looking for
the host and listed the agent as ended. Delete, Replace and Uninstall skip their running-agent checks for an agent that
has ended, so they could act on a session whose agent was still working.

You decided in triage that Farhelm should record the proof instead of guessing it. It now does: a failed session is
marked as having left no host only when Farhelm knows that. Without proof, a launch that Farhelm couldn't confirm is
listed as unknown, and a session already recorded as failed is listed as failed with an agent that may still be running.
Neither counts as ended.

### Things you should know

- Failed sessions from before the update have no mark. The plan accepted that they would all read as possibly running.
  The code review found that this would have been worse than expected: the app refuses to delete a failed session that
  it can't identify and can't tell has ended, so old failed sessions with nothing running would have been stuck for
  good.
- I therefore added something the plan didn't have. When the supervisor starts, it looks up each such session's own
  launch record. If there is no record, or the host it names is gone, the session reads as ended and can be deleted. If
  the host still answers, or can't be checked, the session keeps reading as possibly running.
- A session of that last kind can't be stopped, deleted or replaced from the app, and it counts as running for
  Uninstall. That lasts until Farhelm's service on that machine restarts and finds the host gone, or the machine itself
  restarts. That is the safe side, and it should be very rare: it needs a launch cut short in the way described above.
- A restart of the machine that Farhelm has recorded also counts as proof, since no host survives one.
- The mark means that the launch left no host behind. The plan said "before starting any host", but Farhelm sometimes
  starts a host, the launch then fails, and Farhelm ends the host and confirms that it is gone. That case gets the mark
  too, and the new rule says so (R-N0C8H).
- Two other listings change. A session last recorded as running, for which Farhelm has nothing tracking the agent, is
  now listed as unknown. Before, it was listed as exited, which was a guess. This should be unusual: sessions whose
  agent is known to be gone still read as exited. The other change is the second item under "Open questions".
- If creating such a session fails after its host may have started, Farhelm now makes the same check for a leftover host
  that Restart already made.

### Open questions and possible follow-ups

- One rare gap was there before and remains. If Farhelm can't save that a launch succeeded, it ends the host again. If
  it then can't confirm that every process the agent started is gone, it still records the launch as failed and ended.
  So a session can be listed as ended while a leftover process still runs. The host itself is confirmed gone, so the new
  mark is still correct. I tried a fix, but it made a repeated create request report success for an agent that had been
  ended, so I took it out. A proper fix has to change what that request answers, which is outside this plan.
- Is it acceptable that one kind of failed launch no longer shows its reason? If Farhelm stops before it has confirmed a
  launch, and that launch then fails and its host goes away, the session is now listed as unknown. Before, it was listed
  as failed, with the reason. It stays that way until the machine restarts, the create request is repeated, or you
  delete the session. Restart also works, but only if the session already had a conversation to resume. This follows
  from what the plan asked for, so I kept it, and the rule now names it (R-1PMHJ). Accepting the startup lookup as proof
  here too would show the reason again, but would rely more on the lookup, including its gap in the next item. I
  recommend leaving it: the case is rare, and unknown is the safe answer.
- Another gap comes from older versions. After a rare failure, one of them could delete the launch record of a session
  whose agent then still started. The lookup finds no record for it and lists it as ended, as before the update. I left
  it because there is nothing else to check it by. The rule names this gap as well (R-CF6Z6).
- For whoever lands these: another plan stops an agent from being shown as ended while Farhelm closes its connection to
  it (`refused-direct-agent-closed-ended`), edits a neighbouring sentence of the same rule (R-CF6Z6). The two don't
  contradict each other, but the second to land may need a small text merge.

### PRs

- [#5977](https://github.com/scode/farhelm/pull/5977/changes): the fix, its tests, the rule changes and a changelog
  entry. It also removes the review finding from the queue and archives its triage record.

### Checks

- Run: 1392 tests of the supervisor's database, session handling and ACP sessions, all passing (recorder run
  `a6063646-e36e-4085-a44b-d98589eb8f90`). They include the new tests, among them one that upgrades an older database.
- Run: 77 end-to-end tests of creating and restarting sessions and of ACP sessions, all passing (recorder run
  `66ef6569-bfa9-407c-973a-bfa52dfb589d`). One of them skipped its check because it needs zsh, which this machine
  doesn't have. This change doesn't touch that.
- Run: the new tests with parts of the change broken on purpose. Each failed for the reason it should (recorder runs
  `441e94cb-2bc1-4d7a-a6c4-fc469bf1a145`, `681f404c-9983-4e35-aff5-e7060c939132` and, without the lookup at startup,
  `ece41220-a9aa-4aa5-a33e-561b2770d126`).
- Run, all passing: `cargo fmt --all -- --check`, `cargo clippy` on the supervisor, protocol and helm crates,
  `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format`, `scripts/check-agents-md.py` and
  `scripts/spec-for check`.
- Only rule text, code comments and the triage record changed after the test runs.
- Reused: none.
- Not covered by a test of their own: the leftover-host check after a failed create, because it needs a process that
  survives being killed, and a session whose failure is no longer shown (the second item under "Open questions").
- Skipped: a real Antigravity session, because the case needs a launch cut short at one exact moment. Also the desktop
  app, helm, browser and installer tests, because only the supervisor's behavior changed.

### Review gate

- Code review (opus, high): five findings. The main one was the stuck old sessions above. That one, the machine restart
  as proof and the leftover-host check are fixed. The other two are the first two items under "Open questions". A second
  review of the fixes found them right, except for the one I took out.
- Scope reassessment: because the lookup at startup wasn't in the plan, a separate reviewer checked whether it was
  needed. It recommended a smaller version, which is what I built.
- Spec-compliance review: the first pass found that the code follows the rules, but that two rules left out the gaps
  described above, the triage record left out what I added, and the spec's index didn't list the database module under
  two rules it now affects. All are fixed. A second review of those changes was clean. It called the startup lookup the
  closest call: it goes beyond the plan's text, but every session it lists as ended was already listed that way before.
  Two comments were corrected locally afterwards, and the PR link was added.
- User-facing text review: skipped, because no wording in the app was added or changed.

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

The rebase joined this plan with two others about when an agent counts as ended. With the one about sessions being
deleted (#5973) there were conflicts in the shared rule, where I kept both plans' conditions. With the one about bulk
Replace (#5967) there was no conflict, but a real problem, described next.

#### The landing's review

Every reviewer of this plan found the same problem, and so did I. This plan makes a session show as unknown when it was
last recorded as running, but Farhelm has lost track of its agent and has no proof that it is gone. The bulk Replace
plan had meanwhile given the session list its own way of judging this, so after the rebase the list still showed such a
session as exited. Delete, Replace and Uninstall could then have treated an agent that was still running as ended. This
should be rare: it needs a Restart that finishes just as Farhelm's service on that machine stops, for example.

I fixed it in this PR. The list now uses this plan's rule, and bulk Replace refuses such a session, because Farhelm
can't tell whether it has a conversation to resume. Both have new test cases. Two fresh reviewers then checked the
landing's fixes and found nothing wrong with them.

One reviewer also looked at the check at startup that the executor added for old failed sessions, which the plan did not
have, and judged that it needs no decision from you, because every session it lists as ended was already listed that way
before.

With this fix the executor's report is right again, with two additions. Bulk Replace refuses such a session, which the
report doesn't mention. And the text merge it expected with the plan about sessions being deleted (#5973) is done.

The executor's question to you is still open: whether it is acceptable that one kind of failed launch is now listed as
unknown, without its reason. The executor recommends accepting that, and so do I. It was left because it is a product
decision.

The executor's test runs were made before the rebase. The runs under Checks replace them.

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
