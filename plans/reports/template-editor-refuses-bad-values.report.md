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
