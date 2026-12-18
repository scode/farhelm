### What this was about

Host settings (the dialog a host's menu opens) had grown into one long scrolling column: Connection, Appearance,
Checkouts, the five Permissions switches and, on SSH hosts, Credentials. The TODO entry asked for something much more
structured, and at planning you asked for it to follow the Settings dialog's style. You settled these points:

- a 720 by 600 pixel dialog, capped by the window;
- the five existing sections as separate pages, in their existing order;
- Discard and Save pinned in the footer for the checkout folder and the credentials;
- when you close with unsaved changes, the dialog asks first and offers Keep editing and Discard, with no Save;
- unsaved dots on the Checkouts and Credentials sidebar entries;
- no release note.

Host settings is now a split dialog like Settings. A fixed sidebar lists the sections, one page shows at a time, and the
header and footer stay put. Connection's Destination and Alias are still edited in place (Edit, then Save or Cancel),
and Appearance and the Permissions switches still save as soon as you change them. What changed:

- The checkout folder and the credentials save with Discard and Save in the footer. Before, each had its own Save button
  within its section. The credentials button is now plain **Save** (it was **Save credentials**). A credential save's
  result shows pinned above the footer, so a short window cannot hide it under the buttons.
- Closing with an unsaved checkout folder now asks first, as unsaved credential choices already did. The question names
  whichever of the two is unsaved. Before, the folder draft was dropped without asking.
- Drafts, saves in progress and their result lines survive switching sections. The one exception is an open
  **Destination** or **Alias** field with nothing being saved: leaving Connection cancels it, so an Escape pressed on a
  later page cannot cancel a field you cannot see.
- If you press a footer button and the section changes before you release it (by keyboard, say), the release does
  nothing on the new section's button.

The six host settings screenshot goldens (reference pictures the tests compare the drawn dialog against) are redrawn for
the new layout, and the TODO entry is removed.

### Things you should know

- **New with this change: Escape can drop a refused Destination or Alias edit without asking.** You type a new
  Destination, press Save, and switch to another section while the save is out. Then the helm refuses it, for example
  because a session launch on that host started meanwhile, or because the value is not one it accepts. The field stays
  open on Connection, showing what you typed and the refusal, so you can go back and correct it. But if you press Escape
  on the section you are on instead, Host settings closes and what you typed is lost, with no question. This could not
  happen before, when everything was one page. It matches an older gap, unchanged by this plan: clicking the close
  button while a Destination or Alias field is open closes the dialog and drops what you typed. I recorded both as known
  gaps (rule handle R-VJ0D4), and a test pins the new case. The two spec reviewers disagreed on whether this new gap
  needed your approval. The one responsible for that rule judged it covered by the plan, because the plan says a field
  on a hidden page must not catch Escape and limits the close question to Checkouts and Credentials. I agreed that it is
  within the approved plan, so it ships as a documented gap, but I still recommend closing it: it is the first open
  question below.
- The plan said no release note is needed, but the repository's rules require a changelog fragment for every
  user-visible PR, so the dialog PR has one. Its context paragraph tells the release curator that you wanted no note, so
  curation can drop it.
- The docs pages still show the old dialog. "Manage hosts" says "Click **Save credentials**" and its Host settings
  screenshot is the single column. The YOLO screenshot on "Start a session" shows the old Permissions section. A note
  for the next docs refresh names both. The docs tooling that lists pages affected by a host settings change did not
  include "Start a session", so a later change would not have flagged it. It does now.
- One scene in the screenshot batch script, which takes pictures to compare against the older web app's screenshots, was
  already broken on main: it waited for help text that no longer exists. It now opens Permissions from the sidebar
  before taking its picture.
- The golden named `host-settings-dialog-end` no longer shows the end of anything: it now shows the Credentials page.
  The goldens kept their names so the notes comparing the desktop app with the older web app, which cite them by name,
  stay valid.

### Open questions and possible follow-ups

- Should Host settings ask before Escape drops a refused Destination or Alias edit on another section? Options:
  - (a) Leave it as a documented gap, which is what ships now.
  - (b) Have Escape on another section and the close button both ask first when a Destination or Alias edit would be
    lost, with a third variant of the close question naming Connection. That is one more wording variant and its tests,
    and it closes the older close-button gap too.

  I recommend (b) as a small follow-up. Typed text should not vanish without asking, and the app's other editors already
  ask before dropping an unsaved draft.
- A docs refresh for "Manage hosts" and "Start a session".

### The PRs

- #5689 refactor: share settings layout helpers with host settings (no behavior change in Settings).
- #5692 feat: split host settings into a section sidebar (the dialog, the close question, spec updates, the changelog
  fragment).
- #5693 test: redraw host settings goldens for the section sidebar (goldens, TODO removal, docs note, docs tooling
  entry).

### Checks run, reused and skipped

- Recorder runs (`cargo nextest run --locked -p farhelm-gui -E <filter>`):
  - 64d538a0: Settings goldens and Settings tests on the helpers PR, 110 of 110 passed.
  - 2c6c614d: host settings tests, Settings tests and Settings goldens on the dialog PR, 158 of 158 passed.
  - 40f04c03, 61bbda1f and 5200df88: the host settings tests after each review round, all passed (51, 51 and 52 tests).
  - 8a0f5862: the host settings tests after the final wording fixes, 52 of 52 passed.
- Mutation checks: each review fix in the dialog PR was reverted in turn, and the new test aimed at it failed (recorder
  runs 08848291, af7eebcc and 59239d2b, failing as intended).
- Goldens (`python3 scripts/check-gui-goldens.py`):
  - A full `--update` (5f18fcff) changed only the six host settings pictures across the whole catalog. I inspected them
    and published them to the private golden store.
  - A comparison of `--scene 'host-settings-*'` against the new manifest (00830e8c) passed.
- On the final code: `cargo clippy -p farhelm-gui --all-targets` and `cargo fmt` clean. `scripts/check-test-sleeps.py`:
  no delay without a rationale. `releasing/check-changelog.py format`: ok. `scripts/spec-for check`: 0 errors.
  `scripts/test-gui-screenshot-batch.py`: 47 passed.
- Reused: the Settings tests and goldens results above (on the helpers and dialog PRs before their last fixes, and on
  the goldens PR) still apply at the final revision. After them, the dialog code changed only in the close question's
  wording, and the host settings tests ran again on that change. The other final fixes touched only spec wording, a
  history line, the docs tooling entry and the docs note. No golden shows the close question.
- Skipped: the workspace-wide test battery and the desktop end-to-end smoke. The change is confined to one dialog's
  drawing and event handling in the desktop app, which the tests above cover, and touches no helm, supervisor or wire
  code.

### The review gate's outcome

- Code review gate (one fresh reviewer per PR):
  - The helpers PR came back clean.
  - The dialog PR's first round found four problems, all fixed, each with a new test:
    - a footer press landing on the next section's button before that section was drawn;
    - a refused field cancelled by switching between two other sections;
    - credential save results hidden under the pinned Save;
    - a test of cancelling on switch that checked a reopened dialog rather than the field that had been typed in.

    A second look at the fixes asked for three small additions, all applied: the credential result can now be reached
    with Tab, and two tests were made stricter.
  - The goldens PR came back with one low finding, the broken screenshot batch scene above, which was fixed.
- Spec-compliance review:
  - Dialog PR: reviewed, then fixed without another full review pass (the fixes changed no behavior, so the review
    process lets the final whole-stack review cover them). The fixes were rule wording, a test added to a rule's list of
    enforcing tests, and the Escape gap written down as a known gap.
  - Whole stack: reviewed by two reviewers splitting the rules, then verified by a further review of just the fixes. The
    fixes were the summary of the new section-switching rule (it now names the footer and normal Tab order), a history
    line that credited you with a detail you had not decided, the docs tooling entry, and a heading.
  - Apart from the Escape gap above, nothing needed your approval beyond your planning decisions.
- User-facing text review: five wording fixes applied, all on the close question for an unsaved checkout folder. It now
  says "unsaved checkout folder changes" rather than "an unsaved checkout folder", which also reads right when the
  change was clearing the field. Its hover help no longer says "this checkout folder" when you close from another
  section.
