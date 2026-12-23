## What this was about

When you launch into a new Tensorlake sandbox, Farhelm normally asks first and shows the sandbox's CPU, memory and disk.
The setting "Create Tensorlake sandboxes without asking" turns that question off. A code review pointed out what this
means if the recipe changes at the last moment: say someone raises it from 2 to 64 CPUs just before you press Launch.
Farhelm then creates the larger, more expensive sandbox, although the launcher still showed the smaller one.

In triage you decided that this is what the setting means. Turning it on covers whatever size the recipe has at that
time, and Farhelm doesn't ask again. The product rules didn't say so, which left the finding open to being raised again.

This plan writes your decision down. It changes only spec text; Farhelm behaves as before.

## Things you should know

The rules now say the following:

- With the setting on, a launch that skips the question uses the size the recipe has when Farhelm accepts the launch.
  That is also true if you save a new size after pressing Launch, while the launch waits its turn.
- The same goes for a launch that continues from the question about setting up conversation reporting for an agent.
- The setting covers only your own launches. A launch an agent asks for still needs your Allow on its approval card.
- Farhelm can still ask while the setting is on, for example on the second try after a launch failed. If it asks, the
  size you confirm is binding: if the recipe has changed since, the launch is refused and you are asked again.

The plan had proposed wording for the rules. Some of it didn't match what Farhelm does, so the final text differs. For
example, it said the size is fixed when the launch is sent, but it is fixed a moment later, when Farhelm accepts it. The
decision itself is unchanged.

## Open questions and possible follow-ups

None. The matching decisions about Add host and about showing the size on agents' approval cards have their own plans in
the queue.

## The PRs

- [#5975](https://github.com/scode/farhelm/pull/5975/changes): the rules say what skipping the sandbox question allows.

## Checks

- Run now, all passing: the spec tree check (`python3 -B scripts/spec-for check`) and the Markdown format check
  (`dprint check` on the edited files).
- Reused: none.
- Skipped: all Rust, desktop app, website and installer tests, because only spec text and records changed. There is no
  changelog entry either, because nothing changes for users.

## Review outcome

- **Code review** (Opus, high effort): no serious findings. It compared the new text with the code and made six points,
  mostly places where the text wasn't quite true. All six are fixed.
- **Spec review:** reviewed, then corrected locally. Its one finding was that the text spoke of the setting being on,
  although Farhelm can still ask then. The text now speaks of launches that skip the question.
- **In-app wording review:** skipped, because no text in the app changed.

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

The matching change for Add host (#5979) landed right after this one, and the two agree. The rebase had a conflict in
the history file, where I kept both entries.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another reviewer checked how the ten plans
and the recent changes on main work together. They found nothing to fix here.

One sentence in the executor's report is out of date: the Add host decision is no longer waiting in the queue, because
its plan landed with this one.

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
