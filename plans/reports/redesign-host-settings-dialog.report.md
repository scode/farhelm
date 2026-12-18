### Since the last review

The first round's three PRs, #5689, #5692 and #5693 (the shared helpers, the section sidebar and its reference
screenshots), are on main and unchanged. This round adds one PR, #5705, which closes the gap your follow-up asked about.

### What this was about

After the first round, Host settings could still throw away a Destination or Alias you had typed without asking, in two
ways:

- clicking the close button or the footer's Close while the field was open;
- pressing Escape on another section after this sequence: you typed a new Destination, pressed Save, and switched
  sections while the save was still being sent; the helm then refused it, and the field stayed open on Connection
  holding what you typed and the refusal.

You decided to fix it, with these limits:

- those close paths ask first, in the same question that already covered the checkout folder and credentials;
- the question names every section with unsaved changes through one pattern;
- it speaks only of dropping your local changes and never promises the host keeps its current value, because a
  Destination save that timed out can still be applied by the helm afterwards;
- Discard refuses to close if a save started, or a section the question did not name became unsaved, after it opened;
- unsaved dots stay on Checkouts and Credentials only, and Keep editing stays on the section you were on;
- block if the fix turned out much more complex than planned, for example if it needed changes to the Settings dialog's
  own close handling, a second close flow, helm or protocol changes, or a broad rework of section switching or keyboard
  focus.

What changed for the user:

- Closing Host settings by either close control, or by Escape from another section, now asks when an open Destination or
  Alias field holds text you typed that differs from what the host stores. One question covers Connection, Checkouts and
  Credentials in any combination, for example "Discard unsaved changes in Connection and Credentials?" with the line
  "You have unsaved changes in Connection and Credentials. Discarding closes Host settings and drops these changes. It
  does not cancel a save already sent."
- An open field you did not type into, or typed back to what the host stores, does not ask. Neither does a field whose
  save just succeeded and is about to close.
- These stay as they were: Escape on Connection with a field open cancels only that field; the field's own Cancel;
  leaving Connection cancels a field with nothing being sent; Host settings stays open while any save is being sent.
- Discard checks again before closing. If a save started, or a section it did not name became unsaved (input that
  reached the dialog before the question was drawn), it leaves Host settings open, and the next close asks afresh.
- Beyond what you decided: a save that holds Host settings open (Destination, Alias, checkout folder or credentials)
  that starts while the question is open closes the question, leaving the dialog, the section and your drafts as Keep
  editing does. That only happens when a click on a Save reaches the dialog in the instant before the question is drawn,
  or a key press reaches a Save that such a click left focused. Without it, a Discard pressed after that save finished
  could close Host settings over the save's result, a refusal included. The code review found this.
- Unsaved dots and Keep editing are as you decided: dots only on Checkouts and Credentials, and Keep editing leaves you
  on the section you were on.

### Things you should know

- Keyboard focus is not always right after a click that lands in the instant between a close and the question being
  drawn:
  - If the click starts a save, the question goes away. On macOS, where a click does not move focus, focus then lands on
    the dialog itself rather than back in the field you were typing in. The tests use Linux click behavior and check
    only that focus stays inside Host settings, which it does; I did not check which control holds it there.
  - If the click does something that does not hold Host settings open, the question stays open with keyboard focus still
    on the control you clicked, underneath it. Two examples: a Save refused before sending because a session launch is
    in progress, or one of the Permissions section's switches, which still flips and saves at once as it always has.
    Carrying out input that arrives before the screen updates is already accepted behavior (rule handle R-5NHH8); only
    where focus ends up is new to note.

    While focus sits there, Tab moves it into the question and Escape closes the question. Space or Enter go to the
    control underneath, as they would without the question: on a Permissions switch they flip it again, which saves at
    once; on a Save they press it again, and a save that starts takes the question away. So no typed draft is lost, but
    a key press can still change a Permissions setting while the question is showing. This comes from reading the
    keyboard handling, not from a test.

  Both come from how the app's dialog layering treats input that arrives before a new dialog is first drawn, for every
  dialog, not only Host settings. Fixing that is a broad keyboard-focus change to the shared dialog layering, the kind
  of change your decision said to block on rather than take on in this round, and the decision's own guarantees do not
  need it. The window is a fraction of a second. It is the follow-up below.
- The wording review changed the question's line from "Checkouts has unsaved changes" to "You have unsaved changes in
  Checkouts", which reads better for every combination. The footer's own note beside Discard and Save ("Checkouts has
  unsaved changes") is unchanged from the first round, where it follows the Settings dialog's footer. I left the footer
  as it is so the two dialogs' footers keep the same wording; aligning the question and the footer would mean changing
  the Settings dialog's footer too.
- The changelog entry for the redesign now also says that closing asks about a typed Destination or Alias.

### Open questions and possible follow-ups

- Make the shared dialog layering handle input that arrives before a new dialog is drawn. A dialog would pull keyboard
  focus into itself if a click left it underneath, and a dialog closed before it was ever drawn would return focus to
  where it came from. This would cover the focus cases above in every dialog. I recommend it as a TODO follow-up of low
  priority: it is a rare, sub-second race, no typed draft is lost in it, and the one setting a stray key press can
  change (a Permissions switch) shows its new state on its switch as soon as the question is gone.

### The PRs

- #5705 fix: ask before host settings drops a typed destination or alias (the close question and its checks, tests, the
  internal spec rule for the dialog and a dated note of your decision, the changelog entry).

### Checks run, reused and skipped

- Recorder runs of the host settings tests
  (`cargo nextest run -p farhelm-gui --lib -E 'test(hosts::settings::tests::)'`):
  - f182a45f and 0e325ff1: the first complete version, 58 of 58 passed.
  - e9e35315: after the first review round's fixes, 59 of 59 passed.
  - fde38251: the final code with the reworded line, 59 of 59 passed. Since then only code comments and the spec rule's
    wording changed.
  - 0999ff43, 3a544c7f and fd9910e9 failed while new tests were being written: two on a wrong way of putting focus back
    in the field, one on a wrong final assertion. The tests were corrected; the product code was not at fault.
- Mutation check: with the new close-the-question-on-save step disabled, its test failed as intended (23ea0d87).
- Probes behind the focus note above: bdfb9867 showed where focus lands on macOS; ef777711 tried closing the question
  only after the next drawn frame. The test harness never draws a frame at that point, so the close never ran in tests
  and the approach could not be verified; it was dropped.
- On the final code: `cargo clippy -p farhelm-gui --all-targets` and `cargo fmt` clean; `scripts/check-test-sleeps.py`
  found no delay without a rationale; `releasing/check-changelog.py format` ok; `scripts/spec-for check` 0 errors.
- Reused: nothing.
- Skipped: the Settings tests and the screenshot comparisons, since this round changes no Settings code and no reference
  screenshot shows the close question; the workspace-wide battery and the desktop end-to-end smoke, since the change is
  confined to one dialog's event handling, which the tests above cover, and touches no helm, supervisor or wire code.

### The review gate's outcome

- Code review gate, round 1: one serious finding, that Discard could close Host settings over a save that started and
  finished while the question was open. It is fixed as described above, with a test that clicks Save in the instant
  before the question is drawn. Two findings asked for stricter tests (the timed-out save case and the typed-back alias
  case), both applied. A fourth, that such a click left keyboard focus underneath the question, went away with the same
  fix, since the question now closes.
- Code review gate, round 2: found no other way for a save to start while the question is open. Its two remaining
  findings are the focus cases under "Things you should know", left for the follow-up.
- Spec-compliance review: one review covered both this PR and the whole round. It found the work matches your decision,
  with nothing needing your approval and the complexity limits holding: five files, no new stored state, no second close
  flow. Reviewed, then corrected locally: a rule sentence said the question closes "as Keep editing would", which
  overstated where focus goes on macOS, and code comments now cite the rules on a timed-out save landing later and on
  early input.
- User-facing text review: one wording fix, the question's line above.

### Landing

#### What else landed

Since this PR's base, main gained the plan's own queue bookkeeping and #5706, which only edits two TODO entries (the
Tailscale status lookup and showing failure details in the GUI). Neither touches code or specs, so nothing could
interact. This was the round's only plan.

#### The landing's spec review

Skipped, on the clean-rebase rule. The executor's final spec review covered this PR in full, with its findings corrected
locally. This was the only plan in the round, main gained only bookkeeping since the PR's base (the queue files and a
TODO-list edit, both of which the skip rule counts as bookkeeping), and the rebased diff is byte-for-byte the delivered
one.

#### Fixes the landing made

One wording fix. The landing's cross-plan review found it: a fresh reviewer reading the diffs before anything merges,
which runs even when the spec review is skipped. It found no fault in the behavior. The fix was closed locally, with no
delta review, since only rule wording and one code comment changed; the spec check reports no errors on the touched
files.

The internal rule for the close question said Discard closes Host settings only while "no save has started". The code is
narrower. Discard waits only for the saves that already hold the dialog open: a Destination or Alias, the checkout
folder, or credentials. A Permissions, Appearance or Tailscale switch also saves at once, but its save has never held a
close. So if a click on such a switch lands in the instant before the question is drawn, Discard still closes the dialog
while that save is out. The rule now names the saves Discard waits for and says a switch's save is not one of them, and
one code comment that gave "a switch" as a press that "starts no save" now says the same.

This narrows how your decision's "Discard refuses to close if a save started" reads: it means a save that holds Host
settings open, not a switch's. Read "if a save started" in the report the same way, both in your decision and under what
changed for the user. No behavior changed at landing: the code was already like this when the executor's reviews passed
it, and before this plan the close button could already close the dialog while a switch's save was out. In the
instant-before-the-question case, the switch's save carries on after the dialog closes; what the user sees if the helm
then refuses it was not checked. If you want Discard to wait for switch saves too, that is a follow-up. I did not take
it on at landing because it changes behavior the close button already has.

#### Checks

Checks run now, on the rebased PR before the landing fix:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --check`, `dprint check` on the changed files,
  `python3 releasing/check-changelog.py format` and `python -B scripts/check-test-sleeps.py` (322 delays inspected, none
  lacking a rationale).
- The desktop app's screenshot goldens, locally (`python3 scripts/check-gui-goldens.py`, recorder run
  6746a61b-0c21-47ef-84bb-cc9b9cecba40): every picture matched, the first round's Host settings scenes included.
- On the test worker (Linux): `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, clean; and through the
  recorder, `cargo nextest run -p farhelm-gui --lib -E 'test(/^hosts::/) | test(/^settings::/)'`
  (e044583b-dc14-4491-9f58-2947f227bf1f, 658 passed), which covers this PR's Host settings tests and the Settings dialog
  whose footer it mirrors.

These include the Settings tests and the screenshot comparisons the report skipped.

After the landing fix, which changes only spec text and one code comment: `python3 -B scripts/spec-for check --warnings`
on the two touched files (0 errors, no warning naming them), `dprint check` on the spec file and `cargo fmt --check`.
The runs above still cover the landed code, since the fix changes no code.

Reused: the executor's runs listed in the report, made on the PR before the rebase. The rebase changed nothing in the
PR's diff, and main gained only bookkeeping and a TODO-list edit, so they still apply.

Skipped: the workspace-wide battery and the desktop end-to-end smoke, for the report's reasons: the change is confined
to one dialog's event handling, which the tests above cover, and touches no helm, supervisor or wire code.
