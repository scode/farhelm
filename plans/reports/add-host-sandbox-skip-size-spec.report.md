## What this was about

With "Create Tensorlake sandboxes without asking" turned on, pressing Continue in Add host creates the sandbox right
away. A code review noticed that the sandbox can be larger, and cost more, than the size the form showed: if the recipe
is edited around the time you press Continue, Farhelm uses the edited size and doesn't ask.

You decided at triage that this is what the setting means. Turning it on gives up confirming each sandbox, so it covers
whatever size the recipe has saved when Farhelm prepares the sandbox. The rules didn't say so, so the same finding could
have come up again. They now do, with the reason. Nothing in the app changed.

## Things you should know

- The new text covers only Add host. You made the same decision for starting a session in a new sandbox from the
  launcher. Its rules are updated by a separate plan (`launcher-sandbox-skip-live-state-spec`), not by this one.
- The rules still don't mention one exception: if you turn the setting on while Add host is already open, that form
  still asks. The app already worked that way. I left it out of the rules because it wasn't part of your decision, and
  it only means Farhelm asks once more than the rule suggests.
- No automated test covers the case you decided on. The existing tests use the same size in the form and in the sandbox,
  so they would still pass if Farhelm started asking about a changed size. I added no test because this plan changes
  only the rules. For now, review is what protects this behavior.
- The rule text differs in three small ways from what the plan proposed, without changing what you decided:
  - It says that any confirmation you are shown stays tied to the size it shows. The plan said so only for the setting
    being off.
  - It says that setting up an existing sandbox again keeps the size recorded for it, if one was recorded. The plan's
    sentence didn't mention the size.
  - It uses the correct code name for the sandbox size. The triage record and the plan had it wrong. The archived triage
    record keeps the wrong name, because those records are not edited.

## Open questions and possible follow-ups

None.

## The PRs

- [#5979](https://github.com/scode/farhelm/pull/5979/changes): adds the decision and its reason to the product rule for
  this setting and to the Add host dialog's own rule, records it in the spec history, removes the finding behind this
  plan from the review queue, and archives its triage decision.

## Checks

Run now, on Linux, and passed: `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, and `dprint check` on every edited file except the archive of triage decisions.

Failed, not because of this change: `dprint check` on that archive, which finds formatting differences in older entries.
This plan's entry is clean. I left the older ones alone because records in that file are not edited.

Reused: nothing.

Skipped: all builds and tests, because only spec text and review records changed.

## Review gate

- The code review (a fresh Opus reviewer at high effort) checked the text against the code. It found the wrong name and
  the imprecise sentence about an existing sandbox, and both were fixed. One optional remark was not taken: to state the
  exception for a form that is already open (see "Things you should know").
- The spec-compliance review: reviewed clean at the final text. Only the PR's number in the triage record changed
  afterwards.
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

The matching change for the launcher (#5975) landed just before this one, and the two agree. The rebase had a conflict
in the history file, where I kept both entries.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another reviewer checked how the ten plans
and the recent changes on main work together. They found nothing to fix here.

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
