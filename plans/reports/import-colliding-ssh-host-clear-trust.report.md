## What this was about

You can move your Farhelm setup to another machine by exporting it and importing the file there. If the old machine had
the new one under Hosts, the file lists the new machine as a remote SSH host. The import already removed that host's
recorded identity, because the new machine is itself that installation and two hosts can't both claim it.

It kept what you had allowed that host, though: its five "without asking" permissions, its credential choices and its
outbound tunnels, which let a host reach services on your machine. With no identity recorded, Farhelm accepts whichever
machine first answers at that address. If you changed the address, or another machine answered there, that machine would
have received permissions, credentials and tunnels meant for a different one. A code review found this by reading the
code, not from a report of it happening.

At triage you chose to fix all of it: clear the permissions, the credential choices and the tunnels together with the
identity, and make the import question count only what will be imported. Both are done.

## Things you should know

- **What changes for users.** An imported SSH host that is the machine you're importing on still arrives, but without
  permissions, credential choices or tunnels. Every other imported SSH host keeps them as before.
- **The import question** no longer counts tunnels on such a host. (The line shown after an import never mentioned
  tunnels, so it reads the same.)
- **Earlier imports are not repaired.** A host that an older version already imported this way keeps the permissions,
  credential choices and tunnels it arrived with. Clearing those settings on the host, or removing the host, fixes that.
  The plan covered only new imports.
- **A machine that has no identity recorded yet matches nothing.** An imported host then keeps its identity and its
  settings, as before. That doesn't reopen the problem: the kept identity still ties the settings to one installation,
  so a different machine at that address doesn't get them.
- Four product rules were updated, as the plan asked: what an import keeps (R-YQD2C), what the import question says
  (R-D49ES), how the tunnels are counted (R-1Z8ZE), and how moving a configuration works (R-CC2S1). The question and
  counting rules use shorter wording than the plan proposed, because their files are at their size limits. Both reviews
  compared them with the plan's text and found the same meaning.
- The change has a changelog entry as a fix, because it changes what an import keeps. The plan had expected no release
  note. The entry says so, for whoever puts the release notes together.

## Open questions and possible follow-ups

- **One sentence in the import question can be slightly wrong.** If the only tunnels in the file belong to the host that
  is this machine, the question says "SSH host outbound tunnels: not included", although the file has them and the
  import drops them. The warning after it, that importing clears the tunnels you have now, is still correct. I had
  changed the words to "none to import" and then took that back out. New wording in the app needs a review by one
  specific model through Antigravity, and Antigravity is signed out on the machine this ran on. The plan didn't ask for
  new wording, so I didn't hold up the fix for it. It is a small follow-up once Antigravity is signed in.
- **Antigravity needs signing in on that machine.** Until then, any plan run there that changes wording in the app can't
  get its required wording review and will block. An executor can't fix this, because signing in needs you.
- **The docs page on settings is now slightly wrong.** Under "Export & import" it says imported SSH hosts keep their
  outbound tunnels when that option was checked. That is no longer true for a host that is the importing machine. It is
  left over because code changes don't edit docs pages.

## The PRs

- [#5972](https://github.com/scode/farhelm/pull/5972/changes): clears the permissions, credential choices and tunnels of
  an imported SSH host that is this machine, counts only the tunnels that will be imported, updates the four rules, adds
  two tests, and removes the finding behind this plan from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm-helm --lib`, filtered to the configuration export and import tests: 48 of 48
  passed (run `b63db1df-98b9-4396-9a07-9c2eee4b28d0`). Only comments changed in that code after it.
- The two new tests with part of the fix taken out on purpose. Both failed each time, as they should: with the counts
  ignoring the match (run `7fe4d1a9-72a2-4aff-a86d-6a807f80f806`), and with the import keeping the permissions,
  credential choices and tunnels (run `78934e5f-7654-4b49-9de8-13882e6d29a0`).
- One earlier run failed, with 47 of 48 passing (run `7ca61208-4ef6-45fd-b59f-62c2cc6fb145`). A new test compared stored
  credential text exactly, although an import rewrites its formatting. The test was corrected.
- `cargo clippy` for `farhelm-helm` and `farhelm-proto`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/spec-for check` passed.

Reused: nothing.

Skipped:

- The wider test suites, because the change is confined to importing a configuration and counting what is in it.
- The desktop app's own tests and reference pictures, because the finished change doesn't touch the app's code. I ran
  them for the wording I then took out, so they say nothing about this PR.
- Trying an import between two real machines, because the tests already export from one Farhelm store and import into
  another that has the matching identity.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found no bug and four small things: the import sentence above,
  advice in the changelog entry that could have recreated the problem, an outdated comment, and two rules that didn't
  name the new tests. The advice and the comment are fixed. One of the two rules now names a test. The other, on how the
  tunnels are counted (R-1Z8ZE), doesn't, because its file has no room left. The import sentence is the follow-up above.
- The spec-compliance review of the whole change, by three fresh reviewers, asked for one correction, to a sentence in
  the rules' history. I corrected it, and took the import sentence back out, after that review. Both were checked
  locally, without another review.
- The user-facing text review was skipped, because the finished change alters no wording in the app.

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

A limit on how much an imported configuration file can unpack to (#5969) reached main after this plan was built and
changes the same part of Farhelm's code. The two don't affect each other.

#### The landing's review

Three reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs, and another
reviewer checked how the ten plans and the recent changes on main work together. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Leftover

**When the only tunnels in a file belong to the host that is this machine, the import question says "SSH host outbound
tunnels: not included".** The file does hold them, but the import leaves them out. This is the first open point in the
executor's report. The executor left it because new wording needs the wording review, which runs through Antigravity,
and Antigravity was signed out on that machine. I left it too, because a landing runs that review only when it changes
wording in the app itself. What gets imported is correct.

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
