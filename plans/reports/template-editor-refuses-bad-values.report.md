### What this was about

Five review findings: three about templates that never launched or couldn't be changed or deleted, and two small defects
around quick launch and status lines. They were found by reading the code; nobody reported them.

- **Repositories.** In a template that starts from a GitHub repository, you could paste a web address or leave off the
  owner, and Save took it. Every launch from the template was then refused, because the text isn't `owner/repo`.
- **Models for Grok Build.** If you changed the agent type of a template with a model to Grok Build, which offers no
  choice of model, Save took that too, and every launch was refused.
- **Names with a slash.** Naming a template `web/api` failed with an error about a command path that didn't mention the
  name. An agent could create such a template with your approval, and the app could then neither change nor delete it.
  Renaming it left the old copy behind.
- **Holding Cmd+X.** On a Mac, holding Cmd+X a little too long to cut text in a New session field cut the text and then
  started a quick-launch sequence, which took what you typed next.
- **Silent lines for screen readers.** When a shortcut has no template to start, the Templates dialog opens with a line
  that says why. A screen reader found an empty status there, and also at "Loading recipes…" in Settings and at "Loading
  credentials…" on the Credentials page and above the credential choices of a recipe or a host.

During triage you decided to fix the first four. Your general answers were that something that can never work isn't
saved, that templates which are already stuck can be deleted, and that stray input is ignored. The status lines were
scheduled without asking you, because an existing rule already requires status text to reach screen readers (R-R6TZG).
On 2026-12-24 you approved the new wording of the rule about held quick-launch keys (R-22S0V).

All five are fixed in the app. Save now refuses such a repository or model and says why, in the Templates editor and in
**Save as template**. New names can't contain `/` or `\`, and the message says so, also to an agent. Templates already
stored under such a name can be changed, renamed and deleted in the app, with Undo.

### Things you should know

- **A template stored with a bad repository or model has to be repaired before any other change to it is saved.** That
  includes a rename. It can still be deleted, with Undo.
- **A model set to "Default" on a Grok Build template is refused as well, although that template launches today.** The
  editor already refuses an effort set to "Default" there, and the plan chose to treat both the same. You remove the
  model from the template once, and it saves again.
- **A bad repository is refused only when you save, not while you type.** A half-typed `owner/repo` is never valid, so
  an error on the field would show during every normal entry.
- **Cut in the Edit menu can now do nothing in one case.** On a Mac, Cut with nothing selected in a New session field
  starts a quick-launch sequence, as Cmd+X does. Right after you let go of a held key, and before another key or a
  click, that menu item may do nothing instead. I couldn't check on a Mac how often that really happens. The plan
  accepted this, because the app can't tell a menu choice from a repeat of the held key at that moment.
- **Importing a configuration still accepts a template name with a slash.** Refusing it would make an older export
  impossible to import, and such a template is no longer stuck. An import also still accepts a bad repository or model,
  and the app then asks you to repair it at the next save.
- **A repository with invisible characters can no longer be carried along.** You can paste characters that don't show,
  and the editor used to keep them in a template as long as you didn't touch that field. No GitHub repository has such
  characters, so Save now refuses them there, and the message spells them out. To repair such a template, remove the
  field and add it again. The plan hadn't noticed that a rule promised otherwise (R-FFS9P), so I added this exception to
  it.
- **One hint is hidden now.** The one about leaving the model blank or entering any model ID no longer shows under a
  model that the agent type can't take, because Save refuses both there.

### Open questions and possible follow-ups

Nothing here has to be decided before this lands.

- **An agent can still store a model for Grok Build.** With your approval, an agent's `template create` or
  `template edit` stores such a template, and every launch from it is refused, as before. The new check is part of the
  app's own Save, which agents don't go through. I left this because the finding and the plan covered only the app, and
  refusing an agent's command is a change of its own. I suggest a small follow-up that refuses it there as well, with
  the same reason. A bad repository isn't affected: an agent's command already refuses it.
- **The docs page about templates says only that names can't contain spaces.** Code plans don't edit docs pages, so I
  left a note for the next docs refresh.

### The PRs

- [#6302](https://github.com/scode/farhelm/pull/6302/changes): refuses to save a template with a repository or a model
  that can't work.
- [#6303](https://github.com/scode/farhelm/pull/6303/changes): refuses new names with a slash, and lets the app change
  and delete the stored ones.
- [#6304](https://github.com/scode/farhelm/pull/6304/changes): makes a held Cmd+X start no quick-launch sequence.
- [#6305](https://github.com/scode/farhelm/pull/6305/changes): gives the four status lines words for screen readers.

### Checks

Run now, on a Linux test machine:

- The tests of templates, Settings, New session, quick launch and the shared controls in the app, the server side's
  template, agent request and connection tests, and all tests of the shared message types: 2,914 passed. This was the
  final code plus an addition to one test of importing a configuration, which I removed afterwards
  (`cargo nextest run -p farhelm-gui -p farhelm-proto -p farhelm-helm` over that selection, run
  8aa333a8-0565-4cba-b999-854074c9fb8c).
- All tests of the app's interface and of the shared message types, shortly before the last corrections: 5,844 of 5,845
  passed (the same command over a wider selection, run 78be145e-17d8-4d92-8abb-66402ebea468). The one failure was a
  wrong expectation in a new test of this plan. That test passes in the final run above.
- A check that the tests would notice if a fix went missing. I undid the fixes of all four PRs, in three rounds, and 21
  different tests failed because of it, each about one of these fixes (runs 04b7c009-c51b-4276-afad-4d1bd12fad4c,
  1f7b9e71-4b8d-4f00-bdef-849b2368820f and 5afd313c-025b-43ae-b1d2-d537c4ef3195). A twenty-second failed only because of
  the wrong expectation above.
- The lint check with warnings as errors: clean (`cargo clippy --all-targets -- -D warnings` over the three changed
  packages).

Run now, on the development machine:

- The desktop app's reference pictures of templates, recipes and credentials, on the final code: all match
  (`scripts/check-gui-goldens.py --scene ...`, run 946492b3-82be-4430-b47a-612f60b7a840). I skipped the other pictures,
  because these fixes don't touch what they show.
- The source checks for formatting, changelog fragments, test delays and instruction files: clean (`cargo fmt`,
  `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`).
- The check of the spec tree (`scripts/spec-for check`) reports five errors, all in the plan files of two other plans,
  `keep-dictated-speech` and `restart-finds-the-conversation`, which name rules that don't exist. They were there before
  this plan.

Skipped:

- A Mac and a real screen reader: neither was available to this run. The Cmd+X fix is tested with the Mac's key rules on
  Linux, and the four lines are tested through what the app hands to screen readers.
- The tests of the supervisor and of the end-to-end suite: nothing they cover changed.

### Reviews

- Code review: one fresh reviewer per PR. None found a case where Save accepts or refuses the wrong thing. The changes
  that followed are small: the hidden hint above, two more tests in the template editor, a stronger test for the held
  keys, and corrected comments and release notes. One finding, that the new refusal could show an invisible character as
  it is, turned out not to happen. I still made the message use the app's usual protection against such characters, and
  kept a test.
- Spec-compliance review: the first PR's review found the rule about invisible characters that this plan had made untrue
  (R-FFS9P). I corrected it, and a follow-up review was clean. The other three PRs were clean, and so was the whole
  stack at the end. After that I only filled the PR numbers into the triage archive. Nothing needed your approval beyond
  what the plan had.
- User-facing text review: clean, no changes.

### Landing

#### What else landed

Five plans landed together in this round. `direct-approvals-show-the-action` (#6247, #6249 to #6251, #6270, #6272 and
#6276), `containers-leave-nothing-behind` (#6234 to #6243, and #6307) and `files-arrive-whole` (#6281 to #6290) came
before this one. `direct-transcript-reads-right` (#6246, #6248, #6252, #6269, #6271, #6275, #6278 and #6279) comes after
it. None of them touches what this plan changes.

Main had also gained work since this plan was built, and I read it against this plan:

- **Questions before something hidden is lost** (#6253 to #6257). #6256 asks before you delete a saved credential, on
  the same page where this plan gives "Loading credentials…" words for screen readers. Both changes are there. The only
  line I had to merge by hand is in a list of what that page depends on (#6305).
- **Export and import** (#6260 to #6267). An import still accepts a template name with a slash, as the report says, and
  you can change and delete such a template in the app.
- **Dictation** (#6180, #6187, #6217 and #6244), **Restart and conversations** (#6185, #6188, #6202, #6204, #6220, #6221
  and #6231), **conversation history** (#6258, #6259, #6268, #6273, #6274 and #6277), and **sandbox setup** (#6190,
  #6194, #6207, #6218, #6233 and #6245). They don't conflict with this plan.

The rest was bookkeeping of plans.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no bug, no broken rule, and nothing that needs a decision from you.

On their advice I corrected six open review findings that quoted words or described behavior that this plan changed.
They are in all four PRs, and the findings stay open.

The rebase changed nothing in this plan's code or in its on-screen text, so the wording review was not repeated.

#### What changed in the report

- The spec check no longer reports errors. The rules it missed have landed.
- What the report calls "the final code" is from before the rebase onto a newer main. The results below are from after
  it.

#### Leftovers

The executor's two follow-ups still stand, with the reasons given in the report: an agent can still store a model for
Grok Build, and the docs page about templates needs an update. The first is already in the review queue
(`agent-template-saved-with-unoffered-choices.md`), so nothing gets lost if you do nothing now.

The reviewers added one point, about tests. **The test of a held Cmd+X does not press the real keys.** It sets up the
held key and then calls Cut itself. So nothing has shown yet that a really held Cmd+X on a Mac behaves as the test
assumes, and the report says that nobody tried it on one. I left it because tests on Linux can't do better.

#### Checks

Checks run now, on the five plans of this round together. What lands is the content of commit c269710b. Merging gives
the commits new ids. The first full set of checks ran on commit d1b61f48, all five plans rebased onto the newest main.
After it, the landing made the small fixes that the notes of these plans describe: an empty box over the terminal while
a recording uploads, and two refusals with a doubled full stop in the middle. So I ran the lints and the unit tests that
these fixes touch again, on commit f6110a3f. After that only words changed: two refusals about container hosts with the
tests that quote them, a comment, and two open review findings. One test also got a check for doubled full stops. So I
ran the helm's unit tests once more, on c269710b. The end-to-end tests and the reference pictures from before the fixes
still count, because the fixes don't touch what they cover.

On the test worker (Linux on arm64):

- On f6110a3f, with the fixes: `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On f6110a3f: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5623 passed, and the 19
  others are ignored by design (run c4cf9adc-0e7f-4bc8-9e2c-fe12e1a2237e).
- On commit 3e0188cf, which has all the fixes but not the last change of words: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. 48 of 49 steps of the first passed, and the step that pastes
  is always skipped on Linux (run 14c650ad-258d-470d-a5a3-c6f02d89a315). The second, which starts, updates and ends the
  app, passed (run afe72f47-6705-47b6-88c1-05a91eca3f37).
- On c269710b: the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`; 2496 passed, and the 2 others
  are ignored by design (run fce200f4-87f4-4ada-bc57-5f532db02903).
  `cargo clippy --locked -p farhelm-helm --all-targets -- -D warnings` passed too.
- On d1b61f48, before the fixes: the same lints passed, and so did
  `cargo clippy --locked -p farhelm --bins -- -D warnings`. The unit tests of the helm, the supervisor (the part of
  Farhelm on each host), the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5864 passed, and the 15 others are ignored by design (run 884a6a4d-c941-454d-bc5e-1e44f609e5d9).
- On d1b61f48: of the desktop app's unit tests, 5620 passed and 2 failed (run 93128958-bc5a-4785-a4b4-2758c75f952a).
  Both failed because of the empty box, which is described in the notes of `files-arrive-whole`. It is fixed, and both
  pass now.

On a rented cloud machine (Linux on x86_64):

- On d1b61f48: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 657 passed, and the 114
  others are ignored by design or left out by that selection (run c51aedd7-e5c6-4f95-8223-04b40e2a9f52). Two of the 657
  checked nothing. One needs zsh, and the machine had none. The other is about a warning when Podman fails to stop a
  container, and it skipped itself again on f6110a3f (run 2e1ff54c-1903-4c0d-9e6e-90a0293195bb). See the next point.
- **Why that test skipped itself.** Before Farhelm uses systemd, it starts a small throwaway unit, kills it and waits
  until it is gone. If the kill comes before systemd has put the process into the unit, nothing is killed. Farhelm then
  waits 15 seconds and decides that systemd didn't answer in time. I confirmed this on the test worker with a script
  that does the same steps: the unit survived 82 of 100 kills sent as soon as systemd listed it, and none of 100 sent
  once systemd called it active. For a user, a first session could be refused after 15 seconds, and work on the next
  try; I conclude that from the code and haven't seen it happen. It is in main already, and no plan of this round
  touches it. I left it out of these plans for that reason, and will record it in `FLAKES.md` and `TODO.md` after this
  round. On c269710b, on the test worker, the test did run: 5 of 5 times alone (the first is run
  43a40099-45f1-4309-b2b8-ac263a2440d2), and in 2 of 5 runs together with the three others of its group (runs
  ce85036b-99d0-4b85-bed4-2e7931e28250 and b4c0f39b-b2e6-40a2-9e8f-6c7ed12dffd6). It passed each time.
- On f6110a3f: the helm's unit tests; 2496 passed, and the 2 others are ignored by design (run
  a7ce361d-5bc5-41cf-964f-29707587408d).
- On c269710b: the test that builds a real container image and runs containers with a real Podman,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`; it passed (run
  a2060bae-c517-4b9b-a0db-c35398bea784). So did the helm's 12 tests about forgetting a host (run
  c3839803-85a1-4911-bcbf-46aae207fd73).
- Before the first full set, `cargo check --locked --workspace --all-targets` failed once, because a new test did not
  fit main's version of the code it calls. It passed once that was right.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on d1b61f48; nothing differs (run
  42a51bf5-e676-4218-b700-95d1df1e45a6).
- These passed on c269710b: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the files that the landing changed. In the whole repository, it names
  only files that fail on main too.

Skipped:

- Anything on a Mac, because none was available. That matters most for `files-arrive-whole`, whose download mark has
  never been tried on one.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- The new cases of `containers-leave-nothing-behind` on a real container host, such as a full disk or a removed host.
  The real Podman test covers the ordinary life of a container, not those.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the smoke test
  above drives the real app through its basic steps.
- On-demand CI. Landing does not require it.
