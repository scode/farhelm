### What this was about

Switching apps could close the launcher's search results or reset a list. Enter on return could then do something
different from what the user had picked. Search also missed names and words users could see, and long host names could
hide that Launch would wake a host. This plan covers the ten findings selected in triage.

### Things you should know

Returning to the same control preserves its state, including a list closed with Escape. Moving to another control still
dismisses the list. If history changes while you're away, the launcher can drop a highlight so Enter won't take a
different row. Click back into Folder or Repository to reopen its list. Up and Down also reopen Repository.

Use `recent:` to combine words from a setup in any order. A query such as `recent:guarded fast` can match across fields
without underlining the words individually. In ordinary search, permission and effort words still offer setting choices.
Full product names and the shell shortcuts `shell` and `terminal` match as whole phrases. An exact registered agent ID
still wins over an alias. From a shell, typing a model query searches all agents. Choosing a matching model switches to
its agent. Typing alone leaves the shell selected.

`host:` offers the same new environments as the Host menu. Picking one sets up the destination without launching. Long
host names wrap so you can see the status. The default local label still fits on one line. Review caught a case where a
taller row could put Folder suggestions over the input. The list now clears both the field and its warning. Hovering
over a sandbox recipe shows its size even without a label.

### Open questions and possible follow-ups

The launcher index has 17 findings left. None of the other reports I checked calls for extending the shared app-switch
handling outside the launcher. I'd take the already planned launcher form and confirmation work next, then reassess.
After typing `owner/repo`, press Enter or click the matching row to choose it. Tab just moves focus. Until you choose,
Launch asks you to select a repository. Making Tab accept the text could select a repository you were only using to
filter the list. That would change the explicit selection rule and needs a separate product decision. The guide now
explains where suggestions come from. I left a note for the next website refresh about search shortcuts and multi-word
queries because this plan excludes edits to the website's docs pages.

### The PRs

- [#7515](https://github.com/scode/farhelm/pull/7515/changes) keeps launcher choices across app switches.
- [#7516](https://github.com/scode/farhelm/pull/7516/changes) matches recent setups, agent names and new environments.
- [#7517](https://github.com/scode/farhelm/pull/7517/changes) shows host status and recipe size and corrects checkout
  guidance.

### Checks run, reused and skipped

A Linux worker ran `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-gui --lib -E <filter>`
for the GUI tests below and the same recorder with `python3 scripts/check-gui-goldens.py --jobs 16 --update` for
screenshot comparisons. I skipped the full suite because the changes are confined to the launcher, shared recipe help
and guidance.

- App switching and lists passed 449 tests at `ab894e19` (`adf42f86-1d4a-474a-8093-79ebb2fd8203`). I reused 447 results
  because the later test helper preserved the same center clicks and production code was unchanged. Both strengthened
  tests passed at `6af8deb0` (`f7f5eb07-1cc6-48c5-a5a1-a4fe0cb996eb`) after correcting how the test locates the editor
  and clicks inside the text.
- Search passed all 165 tests after the wording fix at `704e6c20` (`a34a24d7-7065-48bb-85b3-43390c598384`).
- Host, environment, folder and checkout tests passed all 364 at `6960ef86` (`d4f78e3c-e2de-4432-85f0-5ca869f60283`).
  Two earlier fixtures already wrapped before adding the status. The tests now check that premise. After correcting the
  local label spacing, all 900 Linux screenshots matched the references (`6b7ce475-1ae4-469d-9add-9b09404998de`).

`cargo clippy --locked -p farhelm-gui --all-targets --no-deps` matched the baseline. Formatting, whitespace, instruction
links, TODOs, changelog and test-delay checks passed. The spec checker reported 370 warnings and no errors.

### Review gate

A fresh GPT-6.3 Astra reviewer at medium effort checked each draft. Review led to stronger caret, focus and no-launch
checks and the Folder layout correction above. Reviewers verified the fixes.

The whole-stack spec review at `35d645be` found one test comment that repeated the host alias rule. I replaced that
sentence with a fixture note and a citation in `0744dde6` and verified the correction locally. The Gemini 4 Neon wording
review found one issue. The command form can sit beside search, so an empty permission search now points to “Runs in
YOLO mode” by name. I updated its test too. These edits leave the layout and behavior unchanged. No screenshot scene
shows that message, so the screenshot comparison still applies.

### Landing

Transcript selection, keeping warnings through Rename and cancelled text composition landed while this plan was in
progress. The three launcher patches rebased unchanged. An independent review of the interactions and a full two-reader
review of the launcher changes found no issue that needed a fix.

Switching apps cancels a drag in the transcript independently of the launcher's list state. The changes to composition
apply only to the conversation editor. Rename can change the live title and warnings while a launcher is open. Search
still works on the draft and respects the restrictions on changing a host or folder.

On Linux, all 1,852 selected tests passed on `fe15ebf0`, the same tree as `d466d4ef`. The filter excluded 6,591 tests.
None skipped at runtime. Recorder run `6958909a-ffa7-4bd5-aa8c-ad59ebe494eb` used four test slots and no retries.

`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(launcher|environment_ui|hosts|components::tests::text_input|selection)::/) | test(composition) | test(app_switch)'`

The following checks passed. The spec checker reported 371 warnings and no errors.

`git diff --check origin/main HEAD && python3 -B scripts/spec-for check && python -B scripts/check-test-sleeps.py && cargo fmt --all -- --check && python3 scripts/check-agents-md.py && python3 -B scripts/todo-picker.py check && python3 releasing/check-changelog.py format && git diff --name-only --diff-filter=AM origin/main HEAD -- '*.md' | xargs dprint check`

I reused the 900 Linux screenshot comparisons at `6960ef86` from run `6b7ce475-1ae4-469d-9add-9b09404998de` for the
launcher layout. The later message change appears in none of those scenes, and the intervening changes leave their
launcher state and layout intact. I skipped unrelated suites because the rebase introduced no other behavior changes.
