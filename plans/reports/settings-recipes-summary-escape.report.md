## What this was about

Settings → Recipes lists your recipes, each with a one-line summary of what it runs on, for example "Base: container
image debian:13 as root". The container image and the login user can be almost any text. They could hold invisible
characters, or ones that make text read backwards, and the list drew them as they were.

You can import a configuration that someone else made, and it can bring recipes with it. Such a recipe could look in
this list as if it ran a different image, or logged in as a different user, than it really does. A code review found
this by reading the code, not from a report of it happening.

At triage this was recorded as a fix without a question to you, because the security rules already say that text like
this must be shown with its hidden characters spelled out. The form that adds a Tensorlake host already did so for the
same summary.

The list now spells those characters out too, as visible codes such as `<U+202E>`.

## Things you should know

- Nothing changes for an ordinary recipe: the summary has the same words in the same order.
- An image or user written in a right-to-left script is shown as written, and no longer reorders the words around it.
- Only recipes based on a container image could be affected. The other bases (your own Tensorlake image or snapshot)
  accept only plain letters, digits and a few signs. They are now shown the same safe way anyway.
- The change has a changelog entry as a fix, because it changes what users can see. The plan had expected no release
  note, and the entry says so for whoever puts the release notes together.
- No spec rule changed. The list that tells reviewers which rules apply to the recipe settings was missing two existing
  rules, and now has them. The plan asked for the one about spelling out hidden characters (R-07RYQ). The spec review
  asked for the one about the summary shown when you add a Tensorlake host, which this code also writes (R-QRKZW).
- A separate finding in the review queue, about several rules missing from lists like that one, was updated to match.
  The change that makes Settings switches act only on the value shown on screen (#5944) edited the same finding, and
  landed while this plan was running. This plan's PR therefore conflicts with main, and its landing has to combine the
  two texts by hand and keep both updates.
- The triage record and the plan said to stop and ask you if the change grew past about 100 lines, not counting the
  changelog entry and the review records. Added and removed lines together come to 106 (82 and 24). Execution judged
  that to be "about 100" and went on. The count leaves out about 15 more lines that update the other finding in the
  review queue.

## Open questions and possible follow-ups

No questions. One possible follow-up: the form that adds a Tensorlake host spells out hidden characters in this summary,
but treats the whole line as one piece of text. An image name written right to left could therefore still reorder the
words around it there, which the display rules do not allow (R-N9C6S). It was like that before this change. It needs a
recipe based on a container image to be chosen in that form, and the form cannot create a host from such a recipe, so
the effect is limited to a confusing line of text. Execution left it alone because the plan, when it was written, put
that form out of scope.

## The PRs

- [#5947](https://github.com/scode/farhelm/pull/5947/changes): shows hidden characters in the recipe list, adds a test,
  and removes the finding behind this plan from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run -p farhelm-gui --lib`, filtered to the recipe tests and the tests for adding a host: 184 of 184
  passed (run `c4675726-3be1-48af-9c7f-3649495eec6d`). Only comments, the changelog entry, review records and the
  reviewers' rule list changed after it.
- The same command, filtered to the new test, with the old way of drawing the summary put back on purpose. It failed, as
  it should (run `d5fda760-bc4d-4140-b225-139609de3dfa`).
- `python3 scripts/check-gui-goldens.py --scene 'settings-recipes*'`, which draws the recipe list and compares it with
  the stored pictures: no difference (run `dd6bccea-4480-401b-84ff-4418a49c457e`).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/spec-for check` passed.

Reused: nothing.

Skipped:

- The wider test suites, because the change touches only how this one line is drawn.
- Nobody imported such a recipe by hand in the running app. The new test gives a simulated window two recipes, one with
  such characters and one written right to left, and checks both what is painted and what a screen reader is told.
- Nothing was built or run on a Mac, because this change has no Mac-only code.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found no bugs. It corrected the changelog entry, which claimed
  that a snapshot ID could hold hidden characters, and one comment. It also noted a risk for future code, not something
  a user can see today: the Tensorlake form receives the summary with its hidden characters still in it and spells them
  out itself, and only a comment tells other code to do the same. Execution left that, because changing it means
  changing the form the plan excluded.
- The spec-compliance review: reviewed, then verified via delta review. The first review, of the whole change, found
  that the change follows every rule it touches and asked for the second list entry described above. A second, fresh
  review of that addition found nothing to fix.
- The user-facing text review was skipped, because no wording in the app changed.

### Landing

#### What else landed

This was the only plan in its round. Since it branched, main had gained four fixes: the help for "Skip session
confirmations" (`skip-confirmations-help-single`, #5943), Settings switches that act only on the value on screen
(`settings-consent-switches-presentation`, #5944), which failed agent a **Replace with** question covers
(`replace-with-failed-run-pin`, #5945), and the folder-trust help in Settings (`agent-trust-scope-disclosure`, #5946).
None of them touches the recipe list.

The rebase had conflicts in two places. The triage records conflicted, and every plan's entry was kept. The review
queue's finding about rules missing from the Settings lists conflicted too, as the executor's report expected. The
landing combined its two versions by hand: it keeps #5944's advice for the main Settings and ntfy lists, and this plan's
update for the recipe list.

#### The landing's reviews

The spec review ran again on the rebased change and was clean. The same reviewer read the code and found no bugs. It
confirmed that the summary's words and order are unchanged, that only recipes based on a container image could be
affected, and that the new test would fail without the fix.

The landing made one fix: a sentence in that review queue finding still said that no Tensorlake host rule reaches the
recipe settings, which this plan had just changed. It was checked locally, without another review, because only queue
text changed.

#### Left for later

- **The recipe editor still shows such text as it is.** If you import a recipe whose container image or login user holds
  these characters and press **Edit**, the field shows the raw text, so it can still read as a different image. An edit
  field has to hold the real text, but Farhelm's Rename dialog adds a line with the hidden characters spelled out in the
  same case, and the recipe editor has no such line. This was so before this plan. The landing monitor left it because
  the plan covers only the list, and a new line in the editor is a change to how it looks. No TODO entry or queued
  review item mentions it.
- The follow-up in the executor's report, about the form that adds a Tensorlake host, is still open. The executor left
  it because the plan put that form out of scope.

The executor's report otherwise still stands.

#### Checks

Checks run now, on Linux, on the rebased change (commit dd3affc6). The landing's own fix came after them and changed
only text in one review queue file. `dprint check` on that file, `python3 -B scripts/spec-for check` and
`python3 scripts/check-agents-md.py` ran again and passed.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4856 passed and 4 were skipped
  (run 74b59770-74d4-4b7b-ad80-721efe05ac6e). The skipped tests are ignored by design.
- `python3 scripts/check-gui-goldens.py` for every Settings scene: all still match their pictures (run
  cad80181-bc46-4614-a5a6-4fe870a217f6).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This plan's entry is clean.

Skipped:

- The pictures outside Settings, because this plan changes only how the recipe list in Settings is drawn.
- The helm, supervisor and end-to-end tests, because only the desktop app changed.
- A macOS run, because the landing's checks run on Linux only.
- On-demand CI. Landing does not require it.
