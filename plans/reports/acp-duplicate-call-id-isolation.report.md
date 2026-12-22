### What this was about

In an Antigravity (ACP) session, the agent asks for approval before it runs something, and Farhelm shows what it wants
to do beside **Allow**. When Farhelm doesn't know the details of what is being asked about, it must turn the request
down instead of showing it.

There was a case where it showed the wrong details. A session could be left running by an early v0.47.0 prerelease and
picked up by a newer version. Farhelm gives each command the agent runs an internal name. If the agent in such a session
had already used that same name for one of its own commands, a request about that command showed the details of a
different, newer one. You could then allow something you never saw. It takes an unusual coincidence, or an agent doing
it on purpose.

The same mistake let a tampered saved session go past the limit on how much detail Farhelm keeps for running commands.
That costs memory and has no other effect.

Triage recorded this as a code fix without asking you, because the rules already say what should happen (R-2G0T3,
R-AE47K). Farhelm now looks up the details for an approval by the command's own entry, not by a name two commands can
share.

### Things you should know

- The change is about 250 lines (153 added, 96 removed), and the plan said to stop and ask past about 100. The plan was
  blocked on that. The landing monitor answered for you: land it at this size, because it adds no new mechanism, the
  code itself gets shorter, and most of the added lines are the two tests triage asked for.
- No stable release left sessions in the state that shows the wrong details. Only v0.47.0 prereleases did.
- A saved session in which two commands share a name can still be picked up. Refusing it would cut you off from a
  session that is already running. In a session where that happens, a request about the older command is turned down
  until the agent reports that command's details again in full.
- In such a session, the two commands still share one expandable entry in the conversation, so their output can appear
  together there. Approval requests are no longer affected. This was left alone because the rules already accept it for
  sessions from those early prereleases (R-5B6V2), and the plan covered only approvals.
- Nothing else about approvals changes, and no rule changes its meaning. Two rules now also name the new tests.
- The changelog fragment is marked as having nothing for users, because no stable release had sessions like this. That
  matches the plan's "No release note needed".

### Open questions and possible follow-ups

- None.

### PRs

- [#5958](https://github.com/scode/farhelm/pull/5958/changes): the fix and its two tests. It also removes the review
  finding from the queue and archives its triage record.

### Checks

- Run on the final version, all passing: `scripts/spec-for check`, `scripts/check-agents-md.py`,
  `scripts/todo-picker.py check`, `releasing/check-changelog.py format` and `cargo fmt --all -- --check`.
- Reused from before the plan was blocked. Since then main gained only a desktop app terminal fix, with its rule and
  changelog text, and planning and review records. This PR's code is the same byte for byte.
  - All 305 tests of the part that runs these sessions pass (run `876a14ac-8cae-426c-a4d8-8633ee29c721`). After that
    run, only one code comment changed.
  - Both new tests fail against the old code, as they should (run `cc1cf6a1-dbba-4c13-be67-796bf2a9b4c0`).
  - `cargo clippy` with warnings as errors, and `scripts/check-test-sleeps.py`.
- Skipped: the supervisor's other tests, and every desktop app, helm, browser and installer test, because only the ACP
  driver in the supervisor changed.

### Review gate

- Code review (opus, high): no findings in the code or tests.
- Spec-compliance review: came back clean, with one optional suggestion for the wording of a comment, which was taken
  (reviewed, then corrected locally). Later changes only added the PR link and moved the PR onto current main.
- User-facing text review: skipped, because no text in the app changed.

### Landing

#### What else landed

This plan landed together with nine other small fixes, in this order: interrupted clicks on terminal links
(`terminal-non-left-outside-press-cancel`, #5966), link and file previews that must be on screen first
(`osc8-file-disclosure-presentation-wait`, #5965), the pause before a permission request takes an answer
(`ask-bar-covered-guard`, #5961), the slash menu's pick after a mouse click (`slash-pick-mouse-down-preserve`, #5957),
Tab in the slash menu (`slash-tab-unseen-moved-default`, #5960), hidden carriage returns (`layout-lines-keep-lone-cr`,
#5962), agent commands that share an ID (`acp-duplicate-call-id-isolation`, #5958), malformed diffs
(`acp-diff-non-string-text-reject`, #5959), unreadable command details (`acp-malformed-tool-call-field-parse`, #5963)
and the size of an imported configuration file (`config-bundle-unpack-oom-cap`, #5969). Since the oldest of these
branched, main had also gained tables in agent replies (`direct-agent-reply-tables`, #5922 to #5951) and three fixes to
held clicks and look-alike command names (#5954, #5955, #5956).

The two plans that landed after it, about malformed diffs (#5959) and unreadable details (#5963), change the same code.
The rebase had a conflict with the one about unreadable details, which I resolved so that both hold: details are looked
up by the command's own entry, and a command with details Farhelm couldn't read stays marked until the agent reports it
again in full.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another checked how the ten plans and the
recent changes on main work together. Both found nothing to fix here.

One statement in the executor's report is out of date: main has gained more than a desktop terminal fix since its test
runs. The runs under Checks replace them.

#### Checks

Checks run now, on Linux, on the round's ten plans together. The code that landed is the same as in commit 10eb10f8,
called the landed version below. The commits on main have other IDs.

On the landed version:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4966 passed in all (runs 758880ac-18b5-4d58-ab99-001f1ce7ca22 and 4b456ea0-1723-4337-8029-8090f27dcd47).
  The 4 other tests in the suite are ignored by design.
- The new test for an opened line that becomes a table's heading row, with its fix taken out on purpose: it fails, as it
  should (run 69d18d2b-5de1-4527-bb56-d991ee7784f2).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, on a boat sandbox, passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Just before the landing's last fixes, which changed the app's code in one place (how an opened line of a table is
remembered) and otherwise only texts:

- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2557 passed (run e8a91eec-4e6e-4bfa-92b6-f392003fb2ee). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2337 passed (run
  4c7a5a7c-fc8f-4d0b-92e8-e7c7f0ee8802). The 2 others are ignored by design.
- The desktop app library suite as it was then: 4965 passed (runs 4cd4e951-3d52-46c5-8831-31c2fb4efcc8 and
  f844f191-db68-4208-aa2f-6afe59fa7c3d).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py --scene '*direct*'`, which compares every direct session scene with its
  reference picture: all match (run 756c1fbe-2df5-4618-883a-537e30b5b897).

These were not repeated, because the last code change affects only which lines of a reply stay open, and the desktop
suite covers that.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The end-to-end, installer and provisioning tests, because the changes are inside the desktop app, the part that runs
  directly integrated agents and the reading of a configuration file, and the library suites cover those.
- Real agents and a Mac. The landing has no Mac, and a real agent can't be made to send malformed data on request.
- On-demand CI. Landing does not require it.
