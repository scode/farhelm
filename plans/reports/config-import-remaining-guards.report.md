### What this was about

Settings → Export & import can replace all of a Farhelm's recipes and custom agents at once. If some other work read the
old ones just before the import finished and started just after it, it would act on the wrong configuration. An earlier
plan closed this for recipe builds, Rebuilds, snapshot preparations and most session launches. Three cases were left:

- **An open Add sandbox question.** The question keeps the recipe it was asked about. Answered after an import, it built
  a billed sandbox from the replaced recipe, and could record the snapshot on the imported recipe of the same name.
- **Deleting a recipe.** A Delete that had just passed its first check could remove the imported recipe of that name.
- **Starting a custom agent in a new sandbox or container.** The session could run the command of the custom agent that
  the import had replaced.

All three are now refused, using the check the earlier plan added. At planning you decided that an import makes an open
Add sandbox question unusable, whether it is answered or skipped, and you chose the words of the refusal.

### Things you should know

- After such a refusal nothing is left behind: no host, no sandbox, and the recipe stays. Trying again works on the
  imported configuration. For an Add sandbox question that means pressing Continue again.
- A refusal that names the import now always says "this overlapped with a configuration import; try again once the
  import has finished". The old words told people to wait for an import that could be long over.
- All three were rare. The import had to finish in the short time while a Delete or a launch was still being checked. An
  Add sandbox question can stay open for minutes, but the app normally allows no import while it is open. It took
  something like a lost connection in the middle of an import.
- An import that is itself refused changes nothing, so an open question stays valid, and a Delete that arrives after it
  goes ahead. Editing a recipe doesn't discard an open question either, as you decided on 2026-12-21.
- An import can also remove or change what the work needs, and then an earlier check may answer first, without
  mentioning the import. A Delete can say the recipe is unknown. An Add sandbox answer can say the recipe was deleted or
  the Tensorlake API key is missing. A launch can say the recipe or custom agent is gone, or that the recipe's size or
  setup changed. The work is still refused. The plan allows this.

Three things are still not refused, as the plan says:

- When an agent asks to start a session and an import finishes while its approval card is open, your Allow still starts
  the command the card showed, because that is what you approved. The recipe is read again after the Allow, and the
  launch is refused if it is gone or no longer matches the size and setup on the card.
- Adding an ordinary SSH host, because it uses no recipe.
- Running setup again on an existing sandbox, because a Farhelm that has a sandbox host refuses every import.

### Open questions and possible follow-ups

- **The refusal starts with a small letter.** A refused launch reads "Not launched. this overlapped with a configuration
  import; try again once the import has finished". For a refused Delete, a refused snapshot build and an open Add host
  dialog it stands alone. If you have already left Add host, the Hosts panel puts "Add host: " before it. The wording
  review proposes "This overlapped with a configuration import. Try again once the import has finished." I recommend
  taking it: the meaning is the same and it reads better everywhere except after "Add host: ". Farhelm's similar
  refusals are mixed: some start with a capital and some don't. I left it because you chose the exact words, and the
  plan told me to report other proposals instead of using them. The old words started with a small letter too.

### The PRs

- [#6070](https://github.com/scode/farhelm/pull/6070/changes): the three refusals, the new words, tests, the written
  rules, the changelog, and the finished entries removed from TODO.md and the review queue.

### Checks

Run on this change (the tests through the test recorder):

- The helm's tests for adding and starting hosts, recipes, containers and Tensorlake
  (`cargo nextest run -p farhelm-helm -E 'test(/^(provisioning|environment|tensorlake)::/)'`): 776 passed, run
  `ee64bb13-2292-41e3-acd1-678b9e5bb887`. This is the last run, and it includes the test extended after the next one.
  Only two code comments changed after it.
- The same tests plus those for importing, agent requests and the app's connection
  (`cargo nextest run -p farhelm-helm -E 'test(/^(provisioning|environment|tensorlake|config_routes|store::config_bundle|agent_requests|ui_channel)::/)'`):
  1053 passed, run `6ead17f1-e1a1-4816-94af-3b3fb58f91a2`. This was an earlier version of the PR.
- The four new tests, and the older one for a launch reading its recipe, with each new check switched off in turn
  (`cargo nextest run -p farhelm-helm -E 'test(/an_import_committed_while_a(_launch|_delete|n_add)/)'`). Each new test
  failed when its own check was off, as it should: runs `ac06a846-0b2e-44f9-8b05-d7cf2a15c643` (launch),
  `d7f153d9-414c-4558-93d3-c50c64703072` (Delete), `cecb0a1c-7d3e-4f61-b120-c39ae381785f` (import during Continue) and
  `80aaf29a-16e8-4e17-8196-8d0f750a6d36` (import before the answer). With all checks on they passed, run
  `35510ada-b84c-4894-b0d0-e41718b8c5cf`. The switches were temporary and are not in the PR.
- Source checks, all passed: `cargo fmt --all -- --check`, `cargo clippy -p farhelm-helm --all-targets -- -D warnings`,
  `dprint check` on the changed documents, `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format`,
  `scripts/spec-for check` and `scripts/todo-picker.py check`.

Reused: that earlier run, for the import, agent request and app connection tests. It still applies because only one Add
sandbox test and some comments changed after it, and the first run above covers that test.

Skipped:

- The helm's other tests, because they cover code this change doesn't touch.
- The desktop app, supervisor and web suites, because none of their code changed, and nothing in them depends on the old
  words.
- A real import against a real Tensorlake account. The race is too short to hit on purpose, and it would spend money.
  The tests run a whole import at the exact moment instead.

### Review gate

- Code review (opus, high effort): three low findings, all fixed. The PR's title promised too much, a comment missed the
  case of a sandbox removed in the meantime, and no test answered a question while an import was still running.
- Spec-compliance review by two fresh reviewers, each with half of the rules: nothing needs your decision. The two rule
  texts you confirmed are used word for word (R-DRTZS, R-E9DEE). A third changed without being put to you, as the plan
  says, because it follows from the request: the list of reasons a recipe Delete can be refused now includes an import
  that finished while the Delete was being admitted (R-S8BCN). They found two inaccurate code comments, which I
  corrected and checked locally without another review.
- User-facing text review (Gemini 4 Neon, high effort): one proposal, the capital letter and the period described above,
  not applied.

### Landing

#### What else landed

This plan landed in the same round as the one that rewords six messages with an agent's name in them (#6069). The two
share nothing but `TODO.md`, where each removed its own finished entry. That was the only conflict.

The Antigravity question forms (#6059, #6060, #6061, #6065) and the fix for permission requests that could show an
outdated command (#6068) reached main after the version this plan was built on. Neither touches recipes, imports or
adding hosts.

#### The landing's review

Two reviewers checked the rebased plan against the specs, each for half of the rules, and read its code and tests for
bugs. One of them also followed every place that checks for a finished import, step by step, against an import that
starts, finishes or is refused at each point. They found no way around the check, and no host or sandbox that a refusal
leaves behind. If Continue had to create Farhelm's SSH key, that key stays, as intended. They worked by reading and ran
no tests. The landing changed no code and no wording.

The report needs one small correction. It says that an open Add sandbox question stays valid when an import is itself
refused. That holds once the import has ended. An answer given while such an import is still running is refused too, and
you have to press Continue again. The rule you confirmed says the same.

#### Leftovers

The landing leaves nothing new behind. The three tests that did nothing (see Checks) are a gap I already reported when
the Antigravity question forms landed. I left it again because it has nothing to do with this plan and needs a small fix
of its own. The executor's open point still stands: the refusal starts with a small letter, and the wording review
suggests a capital and two sentences. I left it because you chose the exact words. It doesn't need a decision before you
approve.

#### Checks

Checks run now, on Linux, on commit 0238f6cc, which holds both of this round's plans, rebased. This is what landed.

- The library tests of the helm and of the app's connection to it,
  `cargo nextest run -p farhelm-helm -p farhelm-helm-client --lib`; 2463 reported as passed, and 2 others are ignored by
  design (run 551e0738-3848-4ed9-aa64-fe2f88c143c3). Three of them did nothing: two that install Farhelm on a host and
  one that uninstalls it. They look for Farhelm's test build in a folder that the newer Rust version (#6051) no longer
  uses. Neither plan caused that, and neither changes what those tests cover.
- The desktop app's whole library suite, `cargo nextest run -p farhelm-gui --lib`; 5161 passed, and the 4 others are
  ignored by design (run 9b38a852-2176-4876-b05c-e58dde1fcb2e).
- The reference pictures, `python3 scripts/check-gui-goldens.py`; all matched (run
  b397df11-a7d4-489e-b84f-2737538ebd5a).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- These passed too: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`,
  `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py` and `dprint check` (Markdown formatting)
  on the documents that the plans change.

Reused: the executors' runs with a check or a wording broken on purpose, and their reviews of the wording. The rebase
left the code and the words of both plans unchanged.

Skipped:

- The supervisor's tests and the end-to-end tests. Neither plan changes the supervisor or the messages between it and
  the helm. The import plan does change the helm, but the helm's library tests above run a whole import against each of
  the three refusals.
- A real import against a real Tensorlake account. It would cost money, and the moment is too short to hit on purpose.
- On-demand CI. Landing does not require it.
