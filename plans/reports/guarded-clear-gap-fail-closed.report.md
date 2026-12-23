### What this was about

In a session started in guarded mode, the agent has to ask before it acts. For Antigravity (ACP), the agent Farhelm runs
directly rather than in a terminal, `/clear` opens a new conversation and then puts that conversation into a mode that
asks. If some of the agent's output was lost between those two steps, Farhelm trusted the last mode the agent had
reported and sent the prompts waiting for the new conversation. The lost output could have said that the switch was
refused, or that the agent had left that mode. A prompt could then run without approvals in a session the user had
started as guarded.

At triage you decided that the session should fail in this case, as it already did when output was lost while it
started.

It is rare: it needs more output than Farhelm keeps, or a single answer over 4 MiB, in the moment `/clear` takes to
finish. No real agent is known to have hit it.

### Things you should know

- **What the user sees now.** The session takes no more prompts, drops each waiting prompt with a warning, and shows
  this error: "Some of the agent's output was lost while the new conversation was being set up, so Farhelm could not
  confirm that it is in guarded mode. No prompts will be sent." The user can go on with Replace, or with Restart where
  the session offers it. The error does not mention either, because Restart is not offered for every session.
- **Other failures during `/clear` get a better warning too.** A prompt dropped because `/clear` failed used to say "the
  agent's session failed to start", which was wrong for a session already running. It now says "the new conversation
  could not be set up". A session that really fails to start keeps the old text.
- **What did not change.** If the output is lost before the agent opens the new conversation, the old one goes on with a
  warning. Sessions that are not in guarded mode also go on with a warning, as before.
- **The plan was blocked once.** The required wording review could not run where the plan was first built. The landing
  monitor ran it elsewhere, on the required model, and answered the block. Both wording changes above come from that
  review.
- **Two product rules changed**, both in the way you confirmed at triage: what lost output does to a `/clear` (R-BWGME),
  and when a guarded session must fail (R-3CZP5).
- **The PR adds a changelog entry**, although the plan called for no release note, because every fix needs one.

### Open questions and possible follow-ups

- **One narrow way to miss a mode change remains.** After the new conversation is confirmed to be guarded, `/clear` sets
  the model and effort again. If output is lost before that request has reached the agent, `/clear` goes on, and a
  report that the agent had left guarded mode could be in what was lost. Prompts would then be sent unless the agent
  repeats its mode in a later answer. This was so before the plan. It is left because the current rule explicitly lets
  `/clear` go on there, and changing that is your decision. Failing the session in that case too would close it, at the
  cost of also failing sessions where nothing had gone wrong.
- **One similar warning still blames the start.** If the agent asks for permission after `/clear` has failed, the
  request is cancelled with a warning that says "after its session failed to start". It is left because it was not one
  of the two texts the wording review covered, and changing it would have needed another review. It is a small wording
  fix.

### The PRs

- #5964: a guarded `/clear` that loses output after opening the new conversation fails the session. Draft, one PR in
  all.

### Checks

Run on the final version:

- The 398 tests of the directly run agent, through the test recorder: all pass (run
  `83ac120d-b505-4906-a384-146925c5f76c`). They cover lost output both while the guarded switch is pending and while the
  model is being set, and both dropped-prompt warnings.
- Lint, formatting, the test-delay check, the changelog format check and the spec tree check: all pass.

Run earlier, on the version before the two wording changes: the old behavior was put back on purpose, and four of the
ten tests selected for that failed, as they should (run `9186b413`; the plan's log kept only this short form of the id).
It was not repeated, because the wording changes do not touch that decision.

Skipped: tests with a real agent, which cannot be made to lose output at the right moment, and desktop app tests, since
the app's code did not change.

Main moved while the plan was blocked. It gained only desktop table layout work, review-queue notes and plan
bookkeeping, so the PR was moved onto it without conflicts.

### Review outcomes

- **Code review:** nothing that had to be fixed. Two documentation points were fixed; the third is the first follow-up
  above.
- **Check against the product rules:** reviewed clean, then corrected locally. After it, two test references and the two
  wording changes were added. No rule changed after the review.
- **Wording review:** run by the landing monitor on the whole PR as it was before the two wording changes. It had two
  findings, the error's text and the dropped-prompt warning, and both were taken. It was not run again, as the answer to
  the block allowed.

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

Three fixes to how Farhelm reads what a directly run agent, such as Antigravity (ACP), sends (#5958, #5959 and #5963)
reached main after this plan was built. They change the same part of the code but not `/clear`. The rebase had no
conflict in the code.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another reviewer checked how the ten plans
and the recent changes on main work together. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Leftover

**Lost output while `/clear` sets the model and effort can still hide that the agent left guarded mode.** This is the
first open point in the executor's report. Prompts could then run without approvals in a session started as guarded. I
left it because the current rule explicitly lets `/clear` go on there, so closing it is your decision. The choice is to
fail the session in that case too, which also fails sessions where nothing had gone wrong, or to accept the gap. I
recommend failing the session: it is very rare, and it is what you chose for the rest of `/clear`.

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
