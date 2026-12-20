# Muse model choices

## What this was about

The session launcher still suggested a Spark contributor model that Muse Code had retired. You chose the three current
models from the Muse Code 1.5.1 checks at planning. The launcher now offers Wonder 1.0, Ember 1.1 and Spark 1.3. You can
type wonder, ember or spark to find the corresponding model.

## Things you should know

- All three offer Minimal, Low, Medium, High and xhigh. Ember also offers Max. Wonder and Spark started without
  complaining about Max during planning, but their effort menus omitted it. Farhelm follows those menus.
- With a custom ID or no model selected, you can choose Minimal through Max. Muse decides which effort it actually uses.
- Farhelm leaves saved launches alone. With Muse selected, it still passes `muse-spark-1.3-contributor` through as
  typed. Muse no longer offers it. Choose a current model to avoid relying on that ID. A template with only the retired
  ID can no longer select Muse for you.
- The live model and effort checks now use the launcher's catalog directly. They previously substituted Ember for the
  retired model. The checks recognize the input prompt without waiting for Ember's name to appear.

## Open questions and possible follow-ups

No decision is outstanding. The Muse guide still lists Low through xhigh. The next docs refresh can add Minimal and
explain when Max is available. A separate switch for contributor mode was outside this plan.

## PRs

- [#5776](https://github.com/scode/farhelm/pull/5776/changes) updates the Muse model suggestions and effort choices.

## Checks run, reused and skipped

- Recorded Linux `cargo nextest run` for launch compilation, launcher choices, saved launches, structured launches and
  the non-live drift checks passed 271 tests twice. The first build overlapped test edits
  (9058c9ed-75ee-473a-bc18-c483ad63fc0e), so I used the repeat on c73ad105 (079d5d15-8609-4d01-86e9-d1da19cd73f6). No
  runtime skips. No earlier run reused.
- Clippy with warnings denied for all targets in farhelm, farhelm-helm and farhelm-proto passed. Rust formatting,
  whitespace, test-delay and changelog checks passed. Spec and instruction checks passed with warnings, including an old
  archive citation.
- The changed Markdown covered by dprint passed. Repository-wide dprint failed on four files unchanged from the base
  (the validation and run-all-tests instructions, Mac VM trial notes and archived triage outcomes).
- The focused checks cover the catalog and launch paths. I skipped the full suite and live vendor turns. The effort
  choices use the planning probes and the prompt check uses the layout captured from Muse Code 1.5.1.

## Review gate

Opus 5.5 at high effort found no correctness defect. I clarified the changelog and test descriptions, checked the
launcher's choices against the compiler and narrowed the startup test to distinguish a different model's prompt from a
trust question or old input. Both shards of the combined PR and whole-plan spec review were clean at c73ad105. The only
follow-up was the guide above. The app displays different model IDs with unchanged wording, so the wording review did
not apply.

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained only the queue's own bookkeeping (claims for
other plans and this plan's report delivery), so there was no other plan's work for this stack to interact with or be
reviewed against. The rebase applied without conflicts, and the stack's diff after it is byte for byte the one the
executor delivered.

The landing monitor read the diff itself. The launcher now suggests Wonder 1.0, Ember 1.1 and Spark 1.3 for Muse Code,
with Max offered only on Ember, a custom model or no model, which is what you settled at planning. A saved launch that
names the retired contributor model and also names Muse still passes that ID to Muse. One that names only the retired
model no longer picks Muse by itself, as the report says. The opt-in live Muse checks now wait for the empty input row
instead of Ember's name, so they also work when another model is selected.

#### The landing's spec review

Skipped: the rebase left the stack unchanged and nothing else landed, which are the conditions under which the landing
relies on the executor's own review. The executor's combined review of the one PR and the whole plan finished clean at
the delivered revision.

#### Fixes the landing made

None. Nothing in the executor's report became untrue.

#### Checks

Checks run now, on the stack rebased onto the latest main, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt -- --check` for helm, proto and the farhelm crate,
`dprint check` on the changed Markdown, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py`,
`python -B scripts/check-test-sleeps.py` (no unexplained delays) and `git diff --check` on the stack's changes. All
passed. After the merge, the landing confirmed that main matches the tested tree apart from the queue's own files.

These ran on an arm64 Linux test machine against the same tree. Both passed:

- `cargo clippy --all-targets -p farhelm-helm -p farhelm-proto -p farhelm -- -D warnings`.
- The recorder run of `cargo nextest run --lib -p farhelm-helm -p farhelm-proto` (run
  f1ec2e26-f863-4d2d-8724-7e2186e0c291, 2,608 passed, no runtime skip messages; the 3 tests nextest skipped are ignored
  by default and unrelated). This includes the new tests of the three Muse models and their effort choices and the test
  that a saved launch naming the retired model needs an explicit agent.

Reused: the executor's recorder run 079d5d15-8609-4d01-86e9-d1da19cd73f6 (launch compilation, launcher choices, saved
launches, the structured launch end-to-end test and the non-live drift checks), at the delivered revision. The rebase
changed nothing in the stack's diff and main gained only queue files, so that run tested the same code.

Skipped: the live drift tests, which spend real vendor turns and run only when asked; GUI snapshot tests, since no
rendered scene changed; and the rest of the end-to-end suite, which this catalog change does not reach.
