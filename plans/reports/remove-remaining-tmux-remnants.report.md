## What this was about

Farhelm stopped running sessions in tmux several releases ago, but three TODO entries tracked the pieces kept for
installations that might still have an old tmux setup. Linux host setup and Update still deleted the tmux copy earlier
releases installed. Every supervisor start still looked for the private tmux server an older release left running, ended
it, marked its sessions interrupted and posted a notice. The supervisor database still stored a "tmux" terminal kind.
About 3,000 lines of test tooling for real tmux servers remained, along with assorted leftovers: a scan for paste
markers in typed input, an extra process scan on Delete for restarted sessions, test-only pauses, and "pane" naming
throughout the supervisor. You asked for all of it to go ("completely nuke all remaining remnants") and approved, at
planning, raising the upgrade floor to v0.39.0, converting old tmux rows in the database, keeping old notification rows
and old database migrations, dropping the restarted-session scan on Delete, and a full "pane" rename.

All of that is built, as six PRs (listed below as PR 1 to PR 6). What stays on purpose: stripping the user's own outer
`TMUX` variables from sessions, the one test of a tmux the user starts inside a session (and the tmux package that test
needs on CI and test workers), the xterm license notices and protocol docs, and the terminal-kind column itself, which
still tells a terminal host from an agent host.

## Things you should know

- **Updating needs v0.39.0 or later now.** An installation on v0.23.0 to v0.38.x is refused (the installer and the
  desktop updater exit with the existing below-floor code) and has to step through v0.39.0 first, or be uninstalled and
  reinstalled with its data kept. The same applies to a remote host. The changelog fragment's first paragraph is your
  settled release note, verbatim; its later paragraphs add the remote-host step-through and that stepping through is not
  possible from below v0.23.0.
- **Sessions the database still records in an old tmux terminal become Interrupted.** That should only exist where a
  v0.39.0+ start failed to end the old server, or on a remote host recovered from below the floor. The supervisor's
  database upgrade (schema 42) rewrites those rows to the terminal-host kind with no recorded terminal, interrupts any
  that were still recorded as live, and first settles any create still pending on them. One that had launched counts as
  created. One that had not fails, and the session launcher shows "Not launched." with the reason and "Start the session
  again". Old "ended the old terminals" notices stay as history. This is what you decided at planning.
- **Nothing ends an old private tmux server any more.** Where an earlier release failed to end it, or it outlived a host
  recovered from below the floor, an agent can still run there while its session shows Interrupted, until the user ends
  it or the machine reboots. Farhelm does not track that agent. Cloning the session starts a second agent beside it.
  Restart and Replace still stop it, because they find processes by the identifying environment variables every
  Farhelm-started process inherits; it survives them only if it was started with a wiped environment, which ordinary
  agents are not. Until now each supervisor start tried again to end that server. This follows from your decisions to
  raise the floor and remove the startup step, and the old startup step already accepted the same second-agent outcome
  when its ending failed. The wording that records it in the specs (on the terminal-kind rule R-GYJQN, the interrupted
  session's Restart R-A8JR4 and remote-host recovery R-KFY6N) is mine; see the open questions.
- **One deliberate departure from the plan.** The plan said to delete the spec's allowance that Restart on an
  Interrupted session in the app can leave a second agent running beside a surviving one, on the assumption that the
  case went away with the startup step. Review found it can still happen in the two cases above, so the spec keeps that
  allowance, narrowed to exactly what the previous bullet describes: an agent in such a server that Restart cannot reach
  because its environment was wiped (R-A8JR4).
- **Delete no longer scans every process for a session restarted at least once.** That scan existed because an earlier
  release's Restart could move a session out of an old tmux terminal and leave tabs nothing lists. What a user may now
  see: if a session was restarted out of an old tmux terminal under a release before v0.39.0, and a program from one of
  its old tabs was left running in the background outside any tab, deleting that session no longer finds and stops that
  program; it keeps running until the user ends it or the machine reboots. Programs still inside a tab are stopped as
  before. This follows from your approval to drop the scan, and is written down on the cleanup rule (R-V41AF).
- **Linux host setup and Update no longer remove the bundled tmux.** Hosts normally lost that copy when they updated to
  v0.39.0, which ran the removal. Only a host where that removal failed with a warning or never ran still has it. There,
  in the default layout (`farhelm` installed in Farhelm's own private directory), the old copy comes first on a
  session's `PATH`, so a `tmux` typed in a session runs it instead of the user's own. Deleting the `tmux` file in that
  private directory, or uninstalling, fixes it. Your TODO entry accepted that such a host keeps an unused copy; the note
  that it can shadow the user's tmux is recorded as an accepted gap on the provisioning rule (R-5E7BP). Host setup shows
  one step fewer; the host screenshots in the GUI golden set were regenerated (ten pictures).
- **The "agent has not reported its identity" notice: no visible change.** It no longer scans typed input for paste
  markers. Clients send a paste through the terminal stream, which judges the paste whole, and the input encoder strips
  the escape characters those markers start with, so the scan could not match. The terminal-side paste test now backs
  that rule.
- **Test-only changes:** a half-second pause before agents exit in the session lifecycle tests, and an extra error an
  Attach-racing-Delete test accepted, both existed for tmux and are gone; the race test now fails on any error other
  than "not found" or a retryable one.
- **Docs website:** the session list page still says an update ended an old terminal. Plans do not edit docs pages, so a
  note for the next docs refresh is in `website/docs-notes.d/`.
- **No rebase onto current main.** The stack is built on the main it started from. The three TODO entries it removes
  have moved further down TODO.md on main since, so the landing rebase should expect a TODO.md conflict there (keep both
  sides, minus these three entries). I did not otherwise compare the stack against what main gained.

## Open questions and possible follow-ups

None of these blocks landing.

- Do you accept the old-tmux-server gap as written (Clone starts a second agent beside an agent still running in an old
  server; Restart and Replace stop it unless its environment was wiped)? The alternative is to keep a narrow startup
  step that ends any surviving private tmux server, which brings back part of what you asked to remove. I recommend
  accepting it: the case needs an earlier failed ending or a below-floor host recovery, and the user can end the old
  server or reboot.
- The spec change history records your planning answers in one entry, and that entry lists the terminal-kind rule
  (R-GYJQN) as one your answers decided. The accepted-gap paragraph this stack added to that rule is my wording, not
  part of your answers. I recommend a one-line amendment to that history entry saying so, so a later reader does not
  take the paragraph as something you confirmed.
- Installations first set up by an older release can carry an installation record without the installation id later
  releases add, and an upgrade adds it. The installer test suite now expects an upgrade from v0.27.0 to be refused, so
  nothing tests that upgrade any more. If it broke unnoticed, an update of such an installation could be refused or
  leave it without an id; I have not traced the exact symptom. I did not check whether an installation at v0.39.0 or
  later can still carry such a record. I recommend checking that first: if none can, drop this; if some can, add a test
  fixture for it.
- `cargo clippy -D warnings` fails on main for the helm and CLI crates because of an unused function in the notification
  settings code. Removing it would let that static check run unmodified.
- The explanation shown when you open an interrupted session with no terminal ("session … has no terminal: it ended
  while no supervisor was watching …; restart offers to resume the conversation, in a new terminal") reads awkwardly.
  Its colon and semicolon chain is shared with the two sibling messages for a missing terminal or agent host, and for an
  interrupted Antigravity (ACP) session it says "terminal" where there is none. This predates the stack, which changed
  only the parenthetical, so the wording review's proposed rewrite of all three is left as a follow-up.
- The rule saying that stopping the supervisor's service ends whatever runs under it (R-YWC78) is true of uninstall's
  own stop but reads as if any stop did; an ordinary stop does not. Pre-existing wording; a one-line clarification would
  help.
- Two naming leftovers sit outside the rename you approved, and neither is shown to users. A few internal identifiers in
  the supervisor still say "window", a tmux word but not the "pane" vocabulary the rename covered. One agent-integration
  file that Farhelm installs into an agent's configuration still says "pane" inside; renaming it would change the file
  Farhelm installs, which a refactor meant to change no behavior should not do. Either could be a small follow-up if you
  want the tmux vocabulary gone everywhere.

## The PRs

- PR 1 (#5690) `feat!: raise the upgrade floor to v0.39.0`
- PR 2 (#5691) `feat: drop the bundled tmux removal step from linux host setup`
- PR 3 (#5694) `feat: stop ending old tmux terminals at supervisor startup` (database schema 42, old notices, the
  interrupted wording)
- PR 4 (#5695) `test: remove the tmux test tooling`
- PR 5 (#5700) `perf: stop scanning every process when deleting a restarted session` (plus the paste scan, test pauses,
  CI and worker wording, the docs note)
- PR 6 (#5701) `refactor: rename the supervisor's tmux-era pane vocabulary` (also removes the three TODO entries)

## Checks

Run, all through the test recorder, all passing (the revision is the PR's commit the run covered):

- PR 1 at 2a0d27c9: `python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py'` (run 99e4d5d8, brick-test
  coordinator) and `bash scripts/test-install-sh.sh --farhelm target/debug/farhelm` (run bc925942, 557 checks).
- PR 2 at cc437457: `cargo nextest run -p farhelm-helm --lib -E 'test(provisioning)'` (run 4ea6b2aa, 474 passed) and
  `cargo nextest run -p farhelm-gui --lib -E 'test(hosts::)'` (run d4484a20, 307 passed), plus a full GUI golden update
  in which exactly the five host scenes changed (two appearances each).
- PR 3 at 32d2d405: `cargo nextest run -p farhelm-supervisor --lib` (run a32d3839, 2089 passed, 12 skipped),
  `cargo nextest run -p farhelm-proto --lib` (run 5fb1fa80, 370 passed) and
  `cargo nextest run -p farhelm --test e2e -E 'test(host_creates::)'` (run de28cee2, 23 passed); after its code review,
  the tests the fixes touched (run 251b218c at f232a5ae, run 9ba78d93 at 9c58f3f6).
- PR 4 at 72c7a6c5: `cargo nextest run -p farhelm-teststate --lib` (run 8718a89d, 51 passed) and the stock-tmux
  scoped-stop e2e test with its new cleanup guard (run d694ed2e; it ran against a real tmux, not skipped).
- PR 5 at a4a79c3b: its capture, delete-scope, teardown and renamed tests (run 50eedf93, 69 passed), its three e2e tests
  (run 01b6efa3, 3 passed) and two GUI notice tests (run d170a79b, 2 passed); after its code review, the reworked race
  test (run b31aff35 at 4f4f0486, 1 passed).
- PR 6 at 7526f1a2: `cargo nextest run -p farhelm-supervisor --lib -E 'all()'` (run 653185f8, 2089 passed, 12 skipped)
  and the renamed e2e tests (run b1f56b5a, 13 passed); after its code review, the one test its fix touched (run 8a607a94
  at cc9fddb1, 1 passed).
- After the final reviews: the schema 42 migration test with the reworded refusal
  (`cargo nextest run -p farhelm-supervisor --lib -E 'test(schema_42_settles_and_rewrites_the_tmux_rows_and_keeps_the_rest)'`,
  run f758e406 on PR 3 at 5fa84aab), and `cargo check -p farhelm-supervisor` for the tab-close wording (PR 6 at
  71eb63e3), which no test asserts.
- Static checks on the pushed tip (PR 6 at 71eb63e3, which contains every PR): `cargo fmt --all --check` clean;
  `dprint check` clean on every file the stack touches (it flags only `TRIAGE_OUTCOMES_ARCHIVE.md`, which the stack does
  not touch); `scripts/spec-for check` 0 errors; `scripts/check-agents-md.py` 0 errors (one warning, about that same
  untouched archive); `releasing/check-changelog.py format` ok; the test-sleep checker 322 delays, none without a
  rationale.
- Static checks on each PR as it was built: `cargo clippy -D warnings` (the helm and CLI crates fail on main's unused
  function noted above, so those ran with dead-code allowed) and `releasing/generate-workflow.py --check` (the release
  workflow changes by one step name). Not rerun at the tip: since then only spec text, comments and two string literals
  changed.

Reused: the pushed heads are PR 1 2a0d27c9, PR 2 8ccb5830, PR 3 5fa84aab, PR 4 6e509a9c, PR 5 f48f643b and PR 6
71eb63e3. Since the revisions above, each PR changed only in spec text, comments, doc comments and the two error strings
the "after the final reviews" item covers, and PRs 4 to 6 were rebased onto those text changes without conflicts, so the
earlier runtime runs still apply.

What is verified for the new floor: the installer suite runs the real install script and checks that updating an
installation at v0.27.0 is now refused with the below-floor exit code, and the brick-test coordinator's unit suite runs
with v0.39.0 as its floor. The desktop updater's refusal code is unchanged and reads the same constant, but its unit
tests use their own floor values, so nothing here exercises the desktop updater against v0.39.0 itself; the brick test
on a real Mac would.

Skipped: the full battery, the desktop smoke, the brick test on a real Mac and provisioning on a real host. The other
behavior changes (the database upgrade, Delete's cleanup choice, provisioning's step list, test tooling) are covered by
the targeted runs above; I found no risk that only a full run would catch. No CI run was started (CI runs only on
demand).

## Review gate

- **Code review:** every PR had a fresh review at the plan's required model and effort, and each finding was fixed in
  the PR where it was found: four on PR 1 (an installer test that still expected an upgrade from below the new floor,
  missing remote-host and below-v0.23.0 caveats, an overstated history line), one on PR 2, four on PR 3 (the interrupted
  explanation named only a reboot, a misleading settlement message, a weaker test comparison, stale comments), none on
  PR 4, two on PR 5 (the race test's error acceptance was too loose, the changelog wording), and three on PR 6 (comments
  and a stale assertion).
- **Spec-compliance review:** PRs 1, 2, 3, 5 and 6 were reviewed on their own. PR 4 was not, because it changes only
  test tooling and no spec rule; the whole-stack review covers it. PR 1 came back clean. The others asked for wording
  fixes, which were made in the PR and checked against the rules the review cited; PR 5's fixes changed which rules
  apply to it, so they got a second, narrower review, which asked for one more summary fix. Then the whole stack was
  reviewed before delivery and asked for four wording repairs, all in PR 3 (the accepted gaps above, what an empty
  terminal address means on a converted row, and moving a confirmation note into the rule history). A second, narrower
  review of those repairs found the new gap text overstated what Restart and Replace leave running. That last fix
  narrows the wording to match the existing cleanup rules, which were already reviewed, and was not reviewed again; the
  review rules allow a wording fix of that kind without another pass. Nothing needed your decision.
- **User-facing text review** (Gemini 4 Neon at high effort, over the whole stack): three findings. Two wording fixes
  were applied: the refusal for a create left pending in an old tmux terminal (PR 3, its test updated, run f758e406) and
  the context of a failed tab close, which said "reaping" (PR 6). The third, a rewrite of the interrupted session's
  missing-terminal explanation, was declined as pre-existing (see the follow-ups).

### Landing

#### What else landed, and how it met this plan

The plan's six PRs (#5690, #5691, #5694, #5695, #5700, #5701) merged in order. This plan was the only one in the round.
Since the stack was based, main gained the Host settings redesign (a split dialog with a section sidebar, with its
screenshots), a cleanup of the release brick test's virtual machines, the agent host's test-coverage requirements and
new tests, a new TODO entry and queue bookkeeping. Several files changed on both sides: the brick test's instructions
and coordinator script, the desktop app's host screenshot list and scenes, two agent instruction files, the spec history
and TODO.md. Each side changed different parts of them, the rebase met no conflict, and the stack's own changes were the
same before and after it. The TODO.md conflict the report expected did not happen; the three entries this plan resolves
are gone and main's entries are kept. Nothing main gained relies on tmux, the old v0.23.0 floor or the number of host
setup steps, and main changed neither the database schema nor the wire protocol.

#### Fixes the landing made

Three wording fixes, each made in the PR whose text it corrects:

- In the host setup spec (#5694), the uninstall rule said that stopping the supervisor's service ends whatever runs
  under it, including an earlier release's private tmux server. Only uninstall's own stop does that; an ordinary stop or
  restart ends only the supervisor. The new accepted gap for recovering a host from below the upgrade floor relies on
  exactly that difference, so the rule now says it. The same gap also said those sessions show as interrupted, which
  holds only when the user kept the host's data directory; it now says so. Both corrections follow from rules that
  already state how the service is stopped. The landing checked them against those rules itself; no fresh reviewer
  looked at this fix.
- In the cleanup spec (#5700), the new accepted gap for Delete on a session once restarted out of an old tmux terminal
  named only leftover programs that the earlier release's move out of tmux could not attach to any tab. It now also
  names programs still running in an old tmux server that was never ended, the case the terminal-kind rule already
  admits. A fresh review of that part of the specs covered this fix (below).
- Two captions in the desktop app's screenshot list (#5691) still described the setup as nine steps; they now say eight,
  and seven checked green for the failed setup. No picture changed.

#### Reviews at landing

The landing's spec-compliance review ran, since main had gained more than queue bookkeeping since the stack's base. It
covered the rebased stack and what main gained, split across four reviewers. Two came back clean. One asked for the host
setup wording fix above. One asked for the cleanup wording fix above, but its context was cut short partway through its
reading, so its part of the review ran again in full, by a fresh reviewer, on the stack with all three fixes in; that
run came back clean. Nothing needed your decision. The reviewers judged the two accepted gaps the stack adds beyond the
plan's wording (the old tmux server on the terminal-kind and Restart rules) to follow directly from what you approved;
they stay open for you as the report's first question.

A separate check for interactions with what main gained (the cross-plan review) found none. It did find the two captions
still saying nine steps, fixed above. No PR touches the plan queue or a published docs page.

#### Things you should know

Nothing else in the report was made untrue by the landing. The report's follow-up asking to clarify the uninstall rule's
wording about stopping the service is done (the first fix above); its other open questions stand. Two reviewers added
notes for the record that bear on them:

- The spec history entry for your planning answers lists the terminal-kind rule without saying its accepted-gap
  paragraph is the executor's wording; the report's second question proposes the one-line fix.
- The rule for choosing a new upgrade floor says it is the first release of the previous upgrade epoch (the period
  between two floor raises), which here would be v0.38.0, while the upgrade logic this raise relies on (ending the old
  terminals at startup) first shipped in v0.39.0. You approved v0.39.0 by name, so this raise stands, but the formula
  would pick too low a floor again in the same situation. Options: change the rule so the floor is the later of that
  release and the first release containing the upgrade logic the raise relies on, or leave it and settle each raise by
  hand. I recommend the first, since this raise had to override the formula. A possible follow-up.
- The installer test that upgraded an installation record without the installation id later releases add now expects a
  refusal, so the shell-level upgrade of such a record is no longer exercised; the unit tests still cover it. This is
  the report's third question.

`cargo clippy -D warnings` still fails on main because of the unused notification settings function the report names.
The build stops at the helm crate, so the crates built after it, the CLI among them, are not linted that way; with only
dead code allowed, the whole workspace is clean.

#### Checks

Checks run now, on the rebased stack before the landing fixes and again after them where noted:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --check`, `dprint check` on the changed files,
  `python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py` (322 delays inspected, none
  lacking a rationale), `python3 scripts/check-agents-md.py` (0 errors) and
  `python3 releasing/generate-workflow.py --check`, all on both revisions.
- The brick-test coordinator's unit suite through `python3 scripts/record-test-run.py`
  (`python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py'`): 339 passed, recorder runs
  12683cb7-10a7-488e-965d-4630bbc76650 (before the fixes) and da3753d1-90dd-440a-97ad-ccb370fb10c3 (after). It checks
  that the coordinator's floor matches the code's v0.39.0.
- The desktop app's screenshot goldens, locally, before the fixes (`python3 scripts/check-gui-goldens.py`, recorder run
  4e1a9638-a893-4a45-af74-de6ff83539b2): every picture matched, including this plan's redrawn host setup scenes beside
  main's new Host settings scenes. The later fixes change no picture.
- On the test worker (Linux), before the fixes, which touch no code:
  `cargo clippy --workspace --all-targets -- -D warnings` fails only on the existing unused function above, and passes
  with `-A dead_code`; and through the recorder, `cargo nextest run -p farhelm-supervisor --lib`
  (b5d2ecd7-6283-4e1a-b1c6-1391a0ffd095, 2089 passed, 12 skipped), `cargo nextest run -p farhelm-proto --lib`
  (7a91c23b-e3ac-4dd7-a4eb-090f3b03c703, 370 passed), `cargo nextest run -p farhelm-helm --lib -E 'test(provisioning)'`
  (7451cef6-8b6b-47fd-a96b-4695c0818d0e, 474 passed) and
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^hosts::/) | test(/^settings::/)'`
  (248c903d-036e-4f67-a375-5aebb4fb876d, 651 passed).

Reused: the executor's runs listed in the report, made on the stack before the rebase, among them the installer suite,
the supervisor's end-to-end tests the stack changed and the schema 42 upgrade test. The rebase left the stack's own diff
unchanged, main gained nothing in the supervisor, helm, protocol or installer, and the landing fixes are spec text and
two captions, so they still cover the landed code.

Skipped: the full battery, the desktop smoke, the brick test on a real Mac and provisioning on a real host, for the
report's reasons; nothing main gained adds a risk only they would catch.
