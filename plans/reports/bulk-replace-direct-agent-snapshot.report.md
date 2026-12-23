## What this was about

Replacing several sessions at once ("bulk Replace") starts a new session for each selected one and deletes the old one.
It must refuse a session whose agent still has a conversation to resume, because deleting the session loses the way back
to that conversation.

For an agent Farhelm runs directly, without a terminal (today only Antigravity (ACP)), that check looked at the agent's
state several times in a row. If the agent named its conversation and then exited around those looks, Farhelm could see
an ended session with nothing to resume, and delete it. The window is a fraction of a second. A code review found it; no
report of it happening is known.

Triage decided to fix this by looking once, and to stop and ask if the change came to more than about 100 lines. It came
to 149 added and 46 removed, so an earlier executor blocked the plan. The landing monitor answered on your behalf: land
it as it is, because the extra lines are tests, comments and one shared way to build a session's row, not a new feature.

Bulk Replace now takes a single look at the agent and decides from that. It makes the same check again right before it
deletes the old session. The session list builds each row from a single look too. That isn't meant to change anything
you see in the list.

## Things you should know

- **Bulk Replace refuses a little more than before.** "Unsaved" here means a conversation the agent named that Farhelm
  hasn't written to its database, so a Restart can't find it later. If an agent has ended and the last conversation it
  named is unsaved, bulk Replace now refuses that session, whether or not the timing was close. You can still replace it
  on its own, which gives up that conversation. One exception stays as it was: an unsaved conversation started by
  `/clear` ends when the agent's host process goes away, so it is not a reason to refuse. The landing monitor accepted
  the stricter refusal for you, and the changelog entry says it.
- **No test reproduces the exact timing.** It would have to make the agent exit between two of the old looks, and there
  is no longer a gap between looks to aim at. The new test covers the state the race leaves behind: an ended agent whose
  conversation is unsaved.
- **`TODO.md` already lists both calls** the landing monitor made for you, the size and the stricter refusal, under
  "Plan decisions to revisit".

## Open questions and possible follow-ups

No decision is needed. Three things are left for other plans or for landing:

- **Bulk Replace can still delete a session that shows a launch error while its agent is still running.** This was so
  before, and it is a different cause from the one this plan fixes. The queued plan `direct-agent-host-loss` covers it.
  That plan also lists, as work to do, two things this change already contains: refusing when the agent's host is gone
  and the conversation is unsaved, and one line of spec bookkeeping. Its executor will find them done.
- **An unsaved conversation can still be lost in one rare case.** If another Farhelm supervisor takes over the agent's
  host process right after the agent names a conversation, and that host then ends, this supervisor forgets the
  conversation without having passed it on. Bulk Replace could then delete that session without a refusal. This existed
  before and needs a change to how Farhelm lets go of a host, so it was left alone here. `direct-agent-host-loss` plans
  exactly that change, so I recommend nothing extra.
- **The plan `direct-agent-failed-before-host-column` has to be fitted together with this one.** It is still in
  progress, and it changes how Farhelm judges a session whose agent never got a host process. Part of that change is in
  code that the session list and bulk Replace no longer go through after this fix. If both land without anyone noticing,
  they merge cleanly, but the list and bulk Replace keep the old judgment for those sessions. It can't be done here
  because that change isn't on `main` yet. The landing monitor should carry it over when it rebases whichever of the two
  lands second.

## The PRs

- [#5967](https://github.com/scode/farhelm/pull/5967/changes): bulk Replace decides from one look at the agent.

## Checks

Run now, on the change moved onto a newer `main`:

- 469 tests, all passing (run `b0b9e636-dbab-4240-b3c6-9fce57331f41`): the supervisor's tests of bulk operations,
  directly run agents, session status and the periodic session update
  (`cargo nextest run --locked -p farhelm-supervisor --lib` with a filter for those four).
- Clippy for the supervisor with warnings as errors, Rust formatting, the test delay check, the changelog format,
  Markdown format and spec tree checks. All pass.

Reused from the earlier executor:

- With the old check put back, the new test fails, as it should (run `6c3ba2da-799f-4f57-ae22-f839e2f6359f`). That was
  before the code review's fixes. They changed how often the agent's state is read, not what bulk Replace refuses.

Skipped: the supervisor's other tests, because they don't touch bulk Replace, directly run agents or a session's status;
and the end-to-end, desktop app, website and installer tests, because nothing in those areas changed.

## Review outcome

- **Code review** (Opus, high effort): no serious findings. All its points were fixed except two: the size, which became
  the question the landing monitor answered, and the rare lost conversation described above.
- **Spec review:** reviewed, then verified via a delta review, which was clean. It added one missing link between the
  code for directly run agents and the rule on bulk actions. No rule text changed. Only the changelog wording changed
  afterwards, which needs no new review.
- **In-app wording review:** skipped, because no user-visible in-app text changed.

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

The executor asked for this plan to be fitted together with the one about failed launches (#5977), which landed two
places after it, and that turned out to be needed. This plan gave the session list its own way of judging whether an
agent has ended. After the rebase the list therefore missed the other plan's new rule, without any conflict to show it.
A session whose agent might still be running could have been listed as exited, and Delete, Replace or Uninstall could
have treated that agent as ended. I fixed that in the other plan's PR (#5977), and its landing notes have the details.

#### The landing's review

Three reviewers checked the rebased change against the specs, each with a part of the rules, and for bugs. Another
reviewer checked how the ten plans and the recent changes on main work together. All of them found the problem above,
and nothing else to fix.

Two statements in the executor's report are out of date. The failed-launch plan is no longer in progress, and the two
are now fitted together. Its test runs were made before the rebase, and the runs under Checks replace them.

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
