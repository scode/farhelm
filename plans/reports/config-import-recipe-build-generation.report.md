### What this was about

Importing a configuration file in Settings replaces what Farhelm has saved, including its recipes, its SSH hosts and its
Tensorlake API key. While an import runs, recipe work is held off, and recipe work already running refuses the import.

There was a gap between the two. A recipe build, a Rebuild, or the preparation of a snapshot or image for a new session
first reads the recipe, the Tensorlake API key and SSH access, and only then counts as running. If an import started and
finished during those reads, nothing noticed. The work then went ahead with the old recipe and the old key. It could
start a sandbox billed to the Tensorlake account the user had just replaced, and record its result in an imported recipe
that happened to have the same name.

At triage you decided to fix this in the code. It is rare: the whole import has to finish while the build is still
reading. It was found in code review; nobody is known to have hit it.

### Things you should know

- **What the user sees now.** Such work is refused with the message Farhelm already showed while an import is running:
  "a configuration import is replacing this Farhelm's configuration; try again when it finishes". In this case the
  import has in fact just finished, so the user can try again at once. That uses the imported configuration, and fails
  if the import removed the recipe or the API key it needs.
- **An import that is itself refused does not turn away work that merely overlapped it.** Work is refused only if it
  tried to start while that import was still running, as before.
- **Starting a session had the same gap, and is fixed too.** The plan named builds, Rebuild and preparation. The code
  review found that starting a session in a new sandbox or container reads the recipe a little earlier, before the
  environment exists that would stop an import. It now makes the same check. This is about ten lines and uses the same
  mechanism.
- **One response code changed.** A Rebuild at a container host that is refused because of an import now answers as a
  conflict (409). It used to answer as an internal error (500). The text is the same.
- **Two written rules were extended**, although the plan expected no rule changes: the one on what an import locks and
  refuses (R-DRTZS), and the one on when a recipe build answers with a conflict (R-327ED). Without that they would have
  left out the new refusal. Neither weakens a promise, and neither needed your approval.
- **The PR adds a changelog entry**, although the plan called for no release note, because every fix needs one.

### Open questions and possible follow-ups

Both of these existed before this plan and are not part of the finding you triaged, so they were left alone.

- **An Add sandbox offer can outlive an import.** When a user adds a sandbox as a host, Farhelm shows an offer and keeps
  the recipe as it was when the offer was made, on purpose, so that a later edit does not change what the user agreed
  to. If an import happens between the offer and the confirmation, the sandbox is still built from the old recipe,
  though with the current API key, and the result can be recorded in an imported recipe of the same name. Whether the
  desktop app lets a user get there was not checked. The likely fix is to discard open offers when an import finishes.
  It was left because it changes a deliberate behavior, which is your decision. I would take it as a small follow-up.
- **Deleting a recipe has a similar short gap.** A recipe Delete that made its first check before an import finished can
  still go ahead afterwards, and delete an imported recipe of the same name. The window is as short as the one fixed
  here, and the same check would probably close it. It was left because it is a different operation, which neither the
  finding nor the plan covers. I would fix it together with the item above.

### The PRs

- #5987: recipe work and session starts that began before a configuration import are refused once it has finished.
  Draft, one PR in all.

### Checks

Run on the final code (only comments, rule text and the changelog entry changed afterwards):

- The 794 tests of the server's recipe, container, sandbox, import and host setup code, through the test recorder: all
  pass (run `9e7bb135-1066-4be1-86ea-dc73491d50a2`). Three of them skipped themselves because they need a built Farhelm
  program or SSH to the local machine. They do not cover this change.
- The four new tests, which together cover every place that now checks, are part of that run. Each lets an import finish
  at exactly the moment that used to be missed.
- Lint, formatting, the test-delay check, the changelog format check and the spec tree check: all pass.

Run earlier, to show that the first three new tests catch the problem: with the check taken out, all three failed, as
they should (run `5412a321-2b0e-4877-9b26-174d8a31312a`). With the check changed on purpose to also turn work away after
an import that was itself refused, all three failed too, as they should (run `18c9a5b5-194f-41a0-8393-5d76d3ba8965`).
The fourth test, for starting a session, was added later and was not tried against broken code.

Skipped: desktop app tests, since the app's code did not change, and builds against the real Tensorlake service, where
an import cannot be made to finish at the right moment.

### Review outcomes

- **Code review:** nothing serious; two medium and three small findings, all fixed. The most important was the gap when
  starting a session.
- **Check against the product rules:** reviewed, then verified with a second, narrower review of the corrections, then
  one more sentence corrected without another review. All corrections were to rule text and comments: the first version
  of the extended import rule claimed slightly more than the code does. The code was found to do what you decided, and
  nothing needed your decision.
- **Wording review:** skipped, because no text in the app changed.

### Landing

#### What else landed

This plan was one of five that landed together, in this order: Escape after switching back to an agent session
(`parked-direct-agent-escape-disarm`, #5992), Delete of a session whose terminal hangs
(`readoption-placeholder-adopted-process`, #5983), recipe work during a configuration import
(`config-import-recipe-build-generation`, #5987), old credentials on recipe hosts
(`recipe-claude-legacy-credential-cleanup`, #5986), and questions and switches that wait until they are on screen
(`act-on-shown-frame`, #5988, #5991 and #5994).

Two other changes to importing a configuration reached main after this plan was built: a limit on how much a file can
unpack to (#5969), and what happens to an SSH host that is the importing machine (#5972). Neither affects this one. The
rebase had conflicts only in the triage records.

#### The landing's review

Two reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs. Another
reviewer checked how the five plans and the recent changes on main work together. They found one thing to fix. The short
form of the import rule (R-DRTZS) promised slightly more than the full rule and the code. It left out that an Add host
offer keeps the recipe it was made with, and it would have covered launches of custom agents in a case the code doesn't.
I reworded it to match. Nothing in how Farhelm behaves changed.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Leftover

**An Add sandbox offer can outlive an import, and deleting a recipe has a similar short gap.** Both are open points in
the executor's report, and both existed before. I left them for the executor's reasons: the first changes a deliberate
behavior, so it is your decision, and the second is a different operation. I recommend one small plan for both, as the
executor does.

**Starting a custom agent in a new sandbox or container still has a similar gap.** The executor's report says the gap
when starting a session is fixed. That is true for the recipe, but not for the custom agent. Farhelm reads the custom
agent just before it notes that no import has happened, so an import that finishes between those two steps goes
unnoticed, and the session starts with the custom agent as it was before. The reviewers noticed this. I left it because
the plan covers recipes, API keys and SSH access, and it needs an import to finish within an instant. It fits in the
same small plan.

#### Checks

Checks run now, on Linux, on the round's five plans together. The code that landed is the same as in commit 908f5e10.
The commits on main have other IDs. The builds and tests ran just before the landing's fixes, on commit c1be2194, whose
code is identical: the fixes changed only one rule's short form, one TODO entry and a line break in the triage archive.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4991 passed in all (runs e049850c-5628-4d93-8f7d-091821c12159 and 9e17bf44-257b-4904-a167-011401d67964).
  The 4 other tests in the suite are ignored by design.
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2567 passed (run b14a1732-2372-45c7-bf3d-48b36a943136). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2345 passed (run
  4099e507-ce37-44cc-9ae5-ad0607f2be39). The 2 others are ignored by design.
- The end-to-end tests of terminals and of a session's life,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(host_terminals|session_lifecycle)::/)'`, on a boat
  sandbox: 96 passed (run 329ed5be-02d5-46e3-a600-ecdda472fb9c).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py` for every scene of hosts, questions, confirmations, settings and direct
  sessions, which compares each with its reference picture: all match (run e3c9c34f-6c71-4b4a-8dd2-50fef361c2e6).
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/test-gui-agent.py` passed.

On the landed version: `python3 -B scripts/todo-picker.py check` and `python3 -B scripts/spec-for check` passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's older records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The smoke test that drives the real app. The executor ran it for the questions and switches, and nothing that reached
  main since then changes how a question is answered.
- The rest of the end-to-end tests, and the installer and provisioning tests, because nothing they cover changed.
- Real recipe hosts, the Tensorlake service and a Mac. The landing has none of them.
- On-demand CI. Landing does not require it.
