### What this was about

The TODO entry "Back up and restore (or export and import) configuration": someone who sets Farhelm up on one laptop and
then moves to a new one had to configure everything again by hand. You settled the design at planning: moving between
laptops rather than backup; a file holding a cleaned copy of the helm's database; credentials only on an explicit
opt-in, and then unencrypted; exact-same-version as the only guarantee, with a blunt "try anyway"; the page under
Settings → General; and the wording of the page and both confirmation questions.

What is built: Settings → General → **Export & import**. **Export configuration…** saves a file through a Save panel.
The file holds the preferences, remote SSH hosts, launch templates, checkout settings, custom agents, recipes, alert
settings and recent GitHub repositories. It never holds this installation's identity (what its remote hosts know it by),
its sessions, its sandboxes or the per-app desktop settings. **Import configuration…** opens a file and has the helm
inspect it before anything changes. It then asks the centered confirmation question, which starts on Cancel and is never
skipped by **Skip session confirmations**. The question shows what the file holds, which version wrote it, and any
unsaved Settings changes the import would discard. A confirmed import replaces the configuration in one step and keeps
this machine's identity and its running sessions. It disconnects remote hosts the file no longer lists and closes open
localhost tunnels, so the one-time tunnel warning is asked again. Then it starts connecting the imported remote hosts,
which show **Take over** while the old laptop still owns them.

### Things you should know

- **A departure from the approved plan: this machine keeps its own "without asking" switches.** The plan had the
  importing machine take the old machine's permission switches for its own host (running agents without asking, opening
  links, and the like). The security rules say such a grant belongs to the one installation it was given to and never
  moves to another; taking over a host's identity resets the switches for the same reason. So I kept the rules: the file
  no longer carries these switches for the exporting machine's own host, and the importing machine keeps its own. Remote
  SSH hosts keep theirs, since they stay the same installations. Keeping the plan's behavior instead would need a change
  to the security rules, which needs your approval. Recommendation: leave it as built.
- **An import no longer clears the automatic remote-host update setting.** If the old machine never set it, the new
  machine keeps its own setting. Without this, an import could have switched a development build to automatic updates
  until its next restart (a development build saves "off" when it starts, so it never updates hosts it shares with a
  release).
- **An import without credentials clears this machine's.** When the file was exported without **Include credentials
  (unencrypted)**, importing it removes the named credentials, the Tensorlake API key and the ntfy token and topic saved
  on the machine you import into, and turns alerts off until you enter them again. Recipes and remote hosts keep their
  API addresses but lose their credential selection; pick the credential again in each. You decided at planning that an
  import without credentials leaves none behind. The confirmation question and the docs page say so.
- **When an import is refused.** The helm refuses while the importing machine still has a sandbox or container Farhelm
  created, or a recipe with built images or unfinished work, and names what to delete first; the question then offers no
  confirm button. It also refuses, naming what to wait for, while a session is starting, a host is being added, changed
  or removed, a recipe build or deletion is running, or Settings is saving, testing, clearing or deleting something.
  Farhelm's own background checks for containers never cause a refusal.
- **Other versions.** A file from a different Farhelm version gets the blunt warning and **Try to import it anyway**,
  which upgrades a temporary copy of the file's database with the normal upgrade steps; the live configuration is
  replaced only once that succeeds. A file from a newer Farhelm whose database this one cannot read is refused outright,
  before any question.
- **If the connection drops mid-import.** When the desktop app cannot tell whether the helm applied an import (the
  connection ended after the whole file was sent, or the helm answered with a server error), the page says the
  configuration may have been replaced and asks you to check, rather than claiming nothing changed. A file that did not
  arrive whole is never applied.
- **A hang found and fixed in review.** The first version of the import could hang the helm if a session was deleted at
  the same moment. Review caught it and the import's order of steps was changed. A new test runs an import against a
  session delete; I confirmed by reading the code, not by running it against the old version, that the test would have
  caught the hang.
- **Size limit.** The helm refuses to export a configuration whose file would exceed 64 MiB, with a plain error on the
  page, and refuses to inspect or import a larger file. Ordinary configurations are far below that.
- **Credentials are exported only if the box was ticked when you clicked Export.** The box starts unticked every time
  Settings opens.
- **Screenshots.** Every Settings screenshot in the screenshot comparison changed, because the sidebar gained a row, and
  two new scenes cover the page and the import question. I looked at the new scenes and a sample of the changed ones
  before republishing the reference pictures.

### Open questions and possible follow-ups

- **Try it on a Mac.** The page and the Save and Open panels are covered by the desktop app's tests and screenshots, not
  by a run on a real desktop. Recommendation: export and import on your Mac with a devbuild before the next release.
- **Settings spec size.** The Settings product spec is now about 0.5 KB over its size budget. I raised its budget rather
  than merging separate promises into one rule. Alternative: split the Settings spec. Recommendation: keep the raised
  budget.
- **A development build and an explicit "on".** A file whose machine saved automatic remote-host updates as on still
  turns them on when imported into a development build. That is a choice the user made, carried in the file, so I left
  it. If development builds should always stay off, a follow-up can re-apply their "off" after an import.
  Recommendation: leave it.
- **Tests worth adding.** That the exported file holds no permission switches for the exporting machine's own host; that
  an imported SSH host keeps every one of its permission switches (today only one is tested); that a file from a
  different file-format version, or with contents this version does not recognize, is refused (reviewed, not tested);
  that the Settings page shows the right error for an oversized configuration (the 64 MiB limit is tested inside the
  helm only); and that ticking the credentials box just before the click is honored. Recommendation: one small follow-up
  with the first four; the last is a short, reviewed code path.
- **No command-line export or import.** As decided, v1 is Settings only.

### PRs

- #5568: the configuration file format, and the helm's export, inspection and import of it.
- #5575: the helm's export and import endpoints, and what a running helm does after an import.
- #5582: Settings → General → Export & import, its tests and screenshots, docs, and the TODO entry's removal.

### Checks

Test runs, through the test recorder, on the final code of each PR unless noted:

- Whole stack, `cargo nextest run -p farhelm-helm -p farhelm-helm-client`: the complete helm and helm client suites
  952d5e17 (2288 passed, 2 skipped), at the top of the stack after every fix.
- #5568, `cargo nextest run -p farhelm-helm`: configuration file tests 33a83136 (30/30), on that PR alone after the
  whole-stack review's fixes.
- #5575, `cargo nextest run -p farhelm-helm`: configuration file and endpoint tests 16e61b9e (39/39) at the top of the
  stack after the whole-stack review's fixes. During the code-review fixes, a whole-suite run, 87cfec21, failed one
  test: the fixer reported that an edit it had just made left that test waiting on itself, and corrected the test;
  ee272e67 then passed all 784. I did not reproduce the failure.
- #5582, `cargo nextest run -p farhelm-gui`: desktop app 18aeca2d (494/494) after the last change that affects tests
  (the element identifier change); later edits were comments, wording and formatting. Screenshot comparison: f9b3f964
  failed as expected before republishing (only Settings scenes differed; kept as evidence), then f65776ad and adb81a94
  passed; the screenshot scene list check passed.

Static checks, not through the recorder: `cargo clippy` on the helm and the desktop app (only one warning that predates
this work), `cargo fmt --check`, `scripts/spec-for check` (no errors), `dprint` on the changed files,
`releasing/check-changelog.py format`, and `scripts/check-test-sleeps.py` on each PR's test changes.

Reused: none. Earlier runs on superseded revisions (ca567171, 636f0704, 42aaeae9, ccc88218, dd5f850e, 0814a33e,
ee272e67, e3259077, fd5b1f36, 645a0be1) are not counted as evidence for the final code.

Skipped: the full workspace test battery (the changes are confined to the helm, its client and the desktop app's
Settings, covered above); the screenshot comparison after the last edits (comments, wording and element identifiers,
which do not affect pictures); a desktop run on a Mac (not available here).

### Review gate

- Code review: an independent review of each PR, and a second review of each PR's fixes. Every code-review finding was
  fixed; the hang above was the only severe one.
- Spec-compliance review: each PR was reviewed, corrected, and confirmed by a second, narrower review of the
  corrections.
- Whole-stack spec-compliance review before delivery: it found the two behavior problems described above (this machine's
  own permission switches, and the automatic update setting) plus wording. Both behavior fixes went into the first PR,
  and a second, narrower spec review confirmed them; its remaining findings were wording and comments, which I corrected
  without a further review. The two behavior fixes were checked by spec review and the tests above, not by a separate
  code review. Its suggested tests are listed under follow-ups.

### Landing

#### What else landed, and how it met this plan

This stack was built on an older main. Since then main gained, among others, several Settings changes this plan's Export
& import page meets:

- settings-dialogs-and-focus: when a Settings close is stopped by a refused or failed save, Settings now scrolls to the
  control whose outcome stopped it, so the reason is in view.
- A leftover list's Delete on Containers or Tensorlake (a container or sandbox Farhelm created and lost track of) now
  holds a closing Save until it finishes.
- A helm client change that added to its rules, a template check applied when a template is saved, and the tunnel
  consent warning staying up until its save is stored.

Two more plans landed in the same round, just before this one: slash-command-selection (the desktop app's slash menu for
direct agents) and direct-agent-supervisor-lifecycle (the supervisor's Delete, Stop, Restart and startup reclaim for
direct agents). Neither touches configuration export or import, and the configuration file carries nothing about direct
agents.

The rebase conflicted in the shared triage and review-queue records, where both sides were kept, and in three spec
bookkeeping places, each resolved by keeping both sides: the product spec index's size allowances, the Settings module's
list of the rules it implements, and the spec history.

The cross-plan review, the monitor's and an independent one, found three interactions with no textual conflict:

- Main changed how a Settings close refusal names the page to show, so this plan's page no longer compiled. The landing
  first kept the plan's behavior (show the Export & import page from its top). The page's outcome line is its last
  element, though, so in a short window a failed export or inspection that stopped a close could leave its reason below
  the fold, against main's new rule that the reason is scrolled into view. The landing now reveals the Import button,
  with the outcome line under it, and adds a test in a short window.
- An import did not count an open Delete question, or a running Delete, on a Containers or Tensorlake leftover list. The
  import drops those pages, so it would have dismissed the question unanswered while the container or sandbox it asks
  about is still there. The landing refuses the import meanwhile, as a closing Save waits for one, with a line saying to
  finish the Delete first, and adds a test.
- The helm client's rules had grown on main, so this plan's added rule took their summary over its size limit. The
  landing recorded an allowance for it rather than cutting rule text.

A red check confirmed both new tests: with either code fix undone, its test fails.

#### Reviews at landing

The spec-compliance review ran on the rebased stack in five shards. Besides the three interactions above, it found these
to fix in this work, all rule text:

- The rules on prompts and on the operation store did not allow what the import does: close its question when the helm's
  answer leaves it unknown whether the import took effect, and report that the configuration may have been replaced.
  Both now say so, and so do the page's own rules.
- The import's rules did not list the Delete refusal above, and the helm, its environment module and its Tensorlake
  module did not declare rules they can affect (that an import replaces their configuration, and when an import is
  refused), so later changes to those modules would not have been checked against them. They now do.
- The history entry recording your confirmation that the export file is the one place stored secrets leave the database
  was not quite true, since stored secrets also go to hosts at launch. It now says the export file is the one place a
  stored secret is returned to the desktop app, with delivery to hosts unchanged.

Those fixes changed code and widened what reviews of this change route, so a delta review covered them, in three shards.
It found two more:

- The durability rule's summary said an import replaces the whole configuration except this machine's own host. Its
  detail and the code also keep a saved automatic remote-host update choice the file leaves unset, which is what stops
  an import from turning automatic updates on for a development build. The summary now says so too.
- An import resets Settings' custom agent and recipe forms, and with them takes away an unanswered Delete question in a
  form's footer. The focus rules said nothing closes a question it did not open, with one Settings exception (a Save
  chosen in an unsaved-changes question takes that question away). The landing added the import as a second exception
  rather than refusing the import: the import is the user's newer answer and replaces the very configuration that
  question is about, while a leftover list's question is about something the import leaves alone, which is why that one
  refuses the import instead. This was decided at landing, and the spec history says so. If you would rather an import
  be refused while such a question is open, that is a small follow-up.

A second delta review, in two shards, covered those and asked for two last text fixes: a history line for that
exception, and the Settings rule's summary naming the "may have been replaced" report. Both follow the reviewed detail
and code, so they closed locally after the spec-tree check and the delta routing (no newly routed rules) confirmed them.

So: reviewed, then verified via two delta reviews, and corrected locally.

The reviews recorded points that need nothing now:

- The Settings docs page lists what refuses an import as "still saving, testing, clearing or deleting something", which
  does not mention an open Delete question on a leftover list, and it does not mention the automatic-update nuance. Both
  are incomplete rather than untrue.
- Tests worth adding: the Tensorlake variant of the leftover Delete refusal (only Containers is tested), an inspection
  failure that stops a close, and what an import does to an open custom agent Delete question.
- Optional: the helm client could declare the import rule's path check too; a few doc comments (what a configuration
  reset does to a running container cleanup, the inspection's "template names") could be more precise; the summary of
  the stored-secrets rule says the export file "carries" them, which the detail qualifies.

Corrections to the executor's report:

- Under "When an import is refused": it is now also refused while a Delete question is open, or a Delete is running, on
  the Containers or Tensorlake leftover lists.
- An import now also takes away an unanswered Delete question in a custom agent's or recipe's form, as described above.

#### Checks

The round's three plans were checked together, stacked in queue order on the rebased main: slash-command-selection, then
direct-agent-supervisor-lifecycle, then config-export-import.

Checks run now, on the round's rebased stack with the configuration plan's compile fix but before the landing's other
fixes (each plan's notes describe its fixes):

- On the arm64 Linux test worker: `cargo clippy --workspace --all-targets`, clean apart from one warning already on
  main; `cargo build -p farhelm --bins`; the library and binary unit tests of every crate the three plans change,
  through `python3 scripts/record-test-run.py` (`cargo nextest run --lib --bins` with `-p` for `farhelm-gui`,
  `farhelm-helm`, `farhelm-helm-client`, `farhelm-proto`, `farhelm-supervisor` and `farhelm`, c1131013: 9105 passed, 19
  ignored by design); the `session_hold` integration test the lifecycle plan changes (28379c0a: 7 passed); the
  end-to-end modules over direct agents and restarts, `direct_agents`, `structured_launches`, `host_restarts` and
  `restart_with_resume` (b10bec84: 69 passed; one test, `the_protocol_survives_a_login_zsh`, skipped itself at runtime
  because the worker has no zsh, and none of the plans touches it).
- Locally: the desktop app's screenshot goldens, full comparison (`python3 scripts/check-gui-goldens.py` through the
  recorder, 925c8298: every picture matches). The slash plan changes the prompt editor's drawing and the configuration
  plan adds a Settings page.

Checks run now, after the fixes:

- On the test worker, after the configuration plan's code fixes: `cargo clippy -p farhelm-gui --all-targets`, clean; the
  desktop app's whole Settings test module (`cargo nextest run -p farhelm-gui --lib -E 'test(/^settings::/)'`). Its
  first run (b946f980) failed one test, the configuration landing's new scroll test, whose setup shrank the window
  before clicking Export, so the click missed; with the window shrunk after the export starts, the rerun (ebbf3757)
  passed all 333 tests, both new tests among them. Only rule text and one code comment changed after that run.
- A red check of the configuration landing's two new tests on the test worker: with both of its code fixes undone, both
  tests fail (2663ffb8). Without the scroll fix, the outcome line is drawn far below the visible part of the page;
  without the refusal, the import goes ahead.
- Locally, at the final head: `python3 -B scripts/spec-for check` (0 errors); `cargo fmt --check`; `dprint check` on the
  changed files; `python3 releasing/check-changelog.py format`; `python -B scripts/check-test-sleeps.py` (0
  unexplained); `python3 scripts/check-agents-md.py`.

Reused: the clippy, build, library, integration, end-to-end and golden runs above were on the head before the fixes.
Since then the slash and lifecycle plans changed only rule text, and the configuration plan changed rule text, its
Settings page's close refusal and import refusal, and two tests. The Settings rerun and the clippy run cover those code
changes, and neither changes any drawing at rest, so the earlier runs still cover the final head.

Skipped: the full test battery, because the runs above cover every crate and end-to-end area the plans change.
