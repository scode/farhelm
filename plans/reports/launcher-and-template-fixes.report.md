### What this was about

This plan fixed ten small problems found in trailing review in three places: the launcher's recent setups, the YOLO
confirmation ("Start YOLO session anyway" / "Start, and don't ask again on this host"), and the Templates editor. Each
problem got one PR, in one stack. "PR 01" to "PR 10" below are positions in that stack; "The PRs" gives each one's
GitHub number. "The approved text" means the rule wording you approved when the plan was made. Here is what each problem
was and what changed:

- **A recent setup's wrapper prefix was cut off.** In the launcher, a recent setup with a wrapper prefix (say
  `env CI=1 nice -n 5 ...`) showed only a clipped part of it, both in the empty-field list and in search results. Enter
  on a highlighted recent setup launches it straight away, so two setups whose prefixes differed only in the clipped
  part looked the same to a keyboard user. The detail strip under the list already scrolls with Page Up/Page Down to
  show a setup's whole Custom approval flags. It now also shows the whole wrapper prefix, in monospace, below the flags.
  The launcher rule for that strip now covers wrapper prefixes too (R-BW6CV, with the approved text).
- **Custom agents with the same name looked identical in recent setups.** Two registered custom agents can share a
  display name, and recent setup rows showed only the name. A row now adds the agent's ID in parentheses when another
  registered custom agent, or another recent setup shown in the list, has the same name. That includes a setup whose
  registration was deleted, which shows its saved ID as its name. Unique names stay as they were.
- **Enter after the launcher narrowed did nothing, without saying why.** When the launcher window got too narrow for the
  side column while a recent setup or template there was highlighted, the highlight was dropped, and the next Enter was
  swallowed with no message. A second Enter then launched the plain form, which in "Replace with" deletes the source
  session. That Enter now shows the existing "That choice is no longer available; choose a current result" notice, in
  every launcher mode, as the launcher rule already said (R-WHFSN). An Enter that never had a highlight is still dropped
  silently.
- **Editing the launcher during "don't ask again" let it close before the host answered.** After "Start, and don't ask
  again on this host", the launcher waits for the host to save the setting. Editing any field during that wait closed
  the YOLO question and let Escape or Close shut the launcher, so the "this host now starts YOLO sessions without
  asking" message (R-Y0FQK) was lost. The launcher now stays open until the host answers, even after an edit.
- **A refusal stayed on screen after its cause was gone.** If Save as template was open when the user chose "Start, and
  don't ask again on this host", nothing launched and the launcher showed "Finish or cancel saving the template before
  launching." That text was frozen at that moment, so it stayed after the user cancelled the template panel. The
  launcher now shows such a refusal on its live refusal line, which clears as soon as the cause is gone.
- **"Don't ask again" on a suspended host failed with a false message.** If a sandbox or container host suspended (or
  stopped) while the YOLO question was open, "Start YOLO session anyway" woke the host and launched, but "Start, and
  don't ask again on this host" closed the question with "The launch changed" and did nothing. You chose to make the
  permanent answer work the same way: it now saves the host setting, wakes the host and launches, as long as the woken
  host is the same verified installation the question was asked about. The rule about the YOLO answer carrying through a
  wake now says so (R-M95NG, the approved text).
- **Template editor controls could edit the wrong template.** In the Templates editor, a click that landed on a field
  control after another template was opened, but before the window redrew, changed the newly opened template's draft.
  Save and Duplicate already checked for this; now every field control does (remove field, add field, agent and
  permission choices, and so on).
- **Command templates could declare an agent that only runs as an agent launch.** A Command template naming Antigravity
  (ACP), Bash or Zsh can never be applied. The editor, the helm's template save and the agent template CLI all accepted
  it anyway, and the CLI even put up an approval card for it. All three now refuse it with the same wording the launcher
  uses when such a template is applied. The helm's rule for the shared template save check now lists this refusal
  (R-MDN9D, the approved text).
- **Antigravity (ACP) Guarded help had an empty "Flags:" line.** ACP sets Guarded over its protocol, not with
  command-line flags, so its Guarded hover help and screen-reader description showed "Flags:" followed by nothing. The
  line is now left out when an agent has no Guarded flags.
- **The rule about clearing Custom on an agent switch was broader than the Templates editor.** The launcher clears
  Custom and its words when the agent type changes. The Templates editor deliberately keeps them, so the user can review
  them before Save, and refuses Save when the new agent does not offer Custom. You chose to scope the rule to the
  launcher (R-P2C21, the approved text), so the product's behavior did not change; a new editor test pins what the
  editor does.

### Things you should know

- **Some saved templates will be offered for deletion.** After this change, a stored template that names Antigravity
  (ACP), Bash or Zsh and is a Command template, or has any command field set, fails the save check. Under the existing
  rule for stored templates that fail it (R-95N90), the Templates list then offers to delete it permanently, with no
  Undo. Applying any such template was already refused in every launcher state before this stack: on the Agent tab the
  launcher refused its command field, and on the Command tab it refused its agent. So nothing that worked is lost.
- **The refusal can blame the wrong field.** The approved rule refuses such an agent when the template is a Command
  template or sets any command field. So an Agent template with a leftover command field and an ACP or shell agent is
  refused on Save too. That refusal blames the agent type and says "Choose it on the Agent tab", even though the
  template is already an Agent template. It does not mention the leftover command field, which is the actual cause. The
  agent template CLI's refusal also says "Choose it on the Agent tab", which refers to the desktop editor.
- **Behavior change from main: during a "don't ask again" save, Launch waits too.** Holding the launcher open after an
  edit means Launch does nothing until the host answers. Before, a New sandbox launch pressed during the wait asked its
  sandbox question right away. Holding only Escape and Close would not have been enough, because a launch that goes
  through closes the launcher before the host's answer arrives. The test that pinned the old behavior was rewritten to
  the new one. While it waits after an edit, the launcher shows no reason for the wait, and a helm that never answers
  keeps it held until the connection resets.
- **Template shortcuts still work once an edit closes the YOLO question.** While "don't ask again" is saving, a template
  press does nothing as long as the question is open. After an edit closes the question, template presses apply again
  (the rest of the launcher stays held), because that question's save can no longer launch anything. That is how main
  already behaved. The plan's spec checklist asked for template presses to stay held for the whole save, but its own
  step for this PR said the opposite, and the code follows that step. The internal rule for it (R-MC5FK) now says this
  explicitly, and cites the test that pins it.
- **The wrapper prefix comes after the flags in the detail strip.** When both the Custom flags and the wrapper prefix
  are long, neither order keeps both fully in view. Flags stay first so the existing promise about seeing the
  distinguishing flag still holds (putting the prefix first broke that promise's test). The prefix is one Page Down
  away.
- **The narrowing notice also covers a highlight that never showed.** It appears for any recent setup or template
  highlighted with Down before the narrowing, even if the window narrowed before that highlight was drawn. That matches
  the rule's "explicitly highlighted choice" and what Restart with already did.
- **"Don't ask again" across a wake needs the host's installation identity.** A host whose installation identity is
  unknown still gets "The launch changed" from the permanent answer while suspended. Only the one-time answer works
  there, as before.
- **Changelog.** PRs 01 through 08 each add a fragment. The ACP help fix (PR 09) amends the unreleased Antigravity (ACP)
  fragment instead of adding its own, since ACP has not shipped in a stable release yet. PR 10 changes only a rule and a
  test, so it has no fragment.
- **Another queued plan rewrites the same rule.** `plans/queue/retired-cursor-polish.md` carries an approved rewrite of
  the agent-switch rule (R-P2C21) that is based on its old, unscoped text. Applied as written after this stack, it would
  drop the "launcher only" scoping. See the first rule-text follow-up below.

### Open questions and possible follow-ups

What users see:

- While a "don't ask again" save is pending after an edit, show a reason for the held Launch, Escape and Close (for
  example "Waiting for the host to save the setting"), and consider a time limit so a helm that never answers does not
  hold the launcher until the connection resets.
- Make the Save refusal for an Agent template with a leftover command field and an ACP or shell agent name the command
  field instead of the agent type. That needs either narrowing the rule's condition to "is or would be a Command
  template" (a rule change), or running the editor's field checks before the save check.
- Give the agent template CLI's refusal its own wording instead of the desktop editor's "Agent tab".

Rule text:

- Revise `plans/queue/retired-cursor-polish.md` so its approved rewrite of the agent-switch rule (R-P2C21) keeps this
  stack's "launcher only" scoping, before that plan runs.
- Add a product rule saying the agent template CLI refuses an unusable template before showing an approval card. Today
  only the helm's internal rule and tests cover it.
- Add a launcher rule for showing a custom agent's ID beside a shared name in recent setups.
- Update the rule listing which agents are "(not offered)" in Command templates (R-QWZHF), the reason given for ACP
  being excluded (R-GFBK1), and the docs page on launch templates, which still name only Cursor and old Grok, to mention
  ACP and the shells.
- Make the save check's rule (R-MDN9D) a complete list of what the check refuses, and move it next to the check itself:
  the rule sits with the helm, but the check is code shared by the helm, the desktop app and the CLI, so a change to the
  shared code alone does not bring the rule into a spec review (both pre-existing).
- Reword the rule for the YOLO answer through a wake (R-M95NG) to say "suspended or stopped", since stopped container
  hosts already take the same path.
- Narrow or drop the part of the YOLO message rule (R-Y0FQK) that has the message appear next to a newer YOLO question,
  which the launcher now almost never allows.
- The launcher rule says the recent-setup detail strip is not a Tab stop (R-BW6CV), while the keyboard-focus rule says a
  scrollable region with nothing focusable in it gets its own Tab stop (R-A06TZ). Settle which wins, for example by
  listing the strip as an exception in the keyboard-focus rule (pre-existing).
- Scope the rule that replacing an agent clears incompatible choices (R-8RFZD) to the launcher, as was done for the
  agent-switch rule; the Templates editor keeps those choices (pre-existing).
- Mention in the scoped agent-switch rule (R-P2C21) that `farhelm agent template edit --agent` also keeps Custom words;
  the approval card shows them.
- Route the launch-flow rule about the YOLO question (R-505C2) to the launcher modules that implement it, by naming it
  in their spec declarations, so a change to those modules brings it into review (pre-existing).
- Add history lines recording your approval of the detail-strip rewrite (R-BW6CV) and the YOLO-through-a-wake rewrite
  (R-M95NG). The other two approved rewrites have them. Optional.

Tests:

- Look into whether the helm host-provisioning tests should build their own `farhelm` instead of starting whatever build
  the shared build output holds; here that build was newer than the code under test and the tests failed (see "Checks").
- Add the new narrowing tests to the narrowing notice rule's enforcement list (R-WHFSN).
- Add a test that pages through a recent setup with a long wrapper prefix and no Custom flags.
- Add a test that a template press while the YOLO question is still open and its "don't ask again" save is pending
  leaves the draft unchanged, so that half of the template-press rule (R-MC5FK) rests on more than review.
- Add tests for "don't ask again" across a wake: a fresh GitHub checkout on a sleeping host, a stopped container showing
  "Starting", a host without an installation identity, and the managed-checkout, Replace with and Restart with variants.
  The code reviewer read those paths as safe.

### The PRs

1. [#5467](https://github.com/scode/farhelm/pull/5467/changes) fix: show a recent setup's whole wrapper prefix before
   Enter
2. [#5473](https://github.com/scode/farhelm/pull/5473/changes) fix: tell same-named custom agents apart in recent setups
3. [#5475](https://github.com/scode/farhelm/pull/5475/changes) fix: explain an Enter lost to a narrowing launcher
4. [#5479](https://github.com/scode/farhelm/pull/5479/changes) fix: keep the launcher open until a YOLO setting is saved
5. [#5481](https://github.com/scode/farhelm/pull/5481/changes) fix: clear a stale YOLO answer's refusal with its cause
6. [#5487](https://github.com/scode/farhelm/pull/5487/changes) fix: let "don't ask again" wake a suspended host and
   launch
7. [#5506](https://github.com/scode/farhelm/pull/5506/changes) fix: bind template editor controls to the editor that
   drew them
8. [#5522](https://github.com/scode/farhelm/pull/5522/changes) fix: refuse saving a command template with an
   undeclarable agent
9. [#5525](https://github.com/scode/farhelm/pull/5525/changes) fix: drop the empty Flags line from Antigravity (ACP)
   Guarded help
10. [#5528](https://github.com/scode/farhelm/pull/5528/changes) docs: scope clearing Custom words on an agent switch to
    the launcher

### Checks

All runtime tests went through `python3 scripts/record-test-run.py --kind development`, running
`cargo nextest run -p <crate> --lib -E '<filter>'` with 4 test slots and no retries, unless noted.

Run, each on that PR's code with every earlier PR below it, before the whole-stack spec fixes. All passed except the
runs meant to fail (each named below as failing as expected) and the failures listed under "Failed, and kept":

- PR 01: launcher tests (106), run 7bf67d5e; full golden update `scripts/check-gui-goldens.py --update`, run 0a650eb1.
  Only the four recent-setup Custom-flags pictures changed (light, dark and both narrow); they were inspected and
  published to the goldens storage ref.
- PR 02: launcher tests (107), run 062b79d9; `scripts/check-gui-goldens.py` launcher scenes compared with no
  differences.
- PR 03: all GUI launcher tests, run 2612f0b7; the recent-setup test after review changes, run 5a5a5535.
- PR 04: all GUI launcher tests, run 4dedf51b. Run d86f66bd, with the fix disabled, failed as expected (regression
  proof).
- PR 05: all GUI launcher tests, run 2207d840; YOLO, sandbox and wake tests after review, run a601506b;
  `check-gui-goldens.py --scene 'launcher-*'`, run 463f2e96. Run ac36f896, with the old behavior put back, failed as
  expected.
- PR 06: GUI launcher and prompt tests, run c1a2f7f5; `check-gui-goldens.py --scene 'launcher-*'`, run c8b5032f. Run
  7040a8a0 (wake branch disabled) and run 73b5b9e1 (snapshot check disabled) failed as expected.
- PR 07: GUI template tests, run 553e6830. With the new guard disabled, runs 9edbd1f3, b4a57a8a and 19b038e1 each failed
  as expected for a different control.
- PR 08: proto launcher plus GUI launcher and template tests (1083), run f439f72f; helm template and agent-template
  tests (16), run 5be09ad4; full helm and proto library tests, run 8679d883 (2488 passed, 4 failed; see below).
- PR 09: GUI permission and session-row mark tests (51), run 71f3d784, then the same selection again after the review
  changes; `check-gui-goldens.py --scene 'launcher-experimental*'` (the scenes that choose ACP), run bda07842.
- PR 10: the new Templates editor test, run 5411bb4c (after the review changes).
- Every PR: `cargo clippy` on the touched crates' library and tests (clean apart from one existing unused-function
  warning in a file no PR touches), `cargo fmt`, `scripts/check-test-sleeps.py` (no new unannotated sleeps),
  `python3 -B scripts/spec-for check` (0 errors), and `python3 releasing/check-changelog.py format` where a fragment
  changed.

Reused for the final stack (tip commit 777569c11cf3): every run above. Each covered its PR's code as it was before the
whole-stack spec fixes, with all earlier PRs below it. The broadest runs are PR 08's, with PRs 01 to 08 together: the
proto launcher and GUI launcher and template tests (f439f72f), the helm template tests (5be09ad4) and all helm and proto
library tests (8679d883). Launcher goldens were last compared at PR 06 (c8b5032f). After them, PR 09 changes only the
Guarded help text, covered by its own run (71f3d784) and the ACP golden scenes (bda07842) on top of PR 08, and PR 10
changes only a rule text, a comment and one test (5411bb4c, on top of PR 09). The whole-stack spec fixes after all of
these changed only two module spec declarations, one internal rule and one code comment, none of which a test or golden
reads. Run again after those fixes: `python3 -B scripts/spec-for check` on the changed files (0 errors, no warnings on
them) and the Markdown formatter.

Failed, and kept:

- The four helm host-provisioning tests failed in run 8679d883 and in a narrow rerun, run 8f1d8953. The `farhelm`
  command they start came from a build output shared with other work, where it had been rebuilt from newer code than
  this stack: it reported protocol version 106, while this stack speaks 105, and the helm refused it. The failure says
  nothing about this stack, which does not touch host provisioning, but those four tests have no passing run on it. They
  were not rerun with a build of this stack, since it does not touch host provisioning. Not recorded as a flake.
- Earlier same-session failures were in tests written in this stack and fixed before push: runs ddbce6a7, f7a73cb6,
  7039e457, 982558d1, 096d3518, e7b2ab96, 77adcfd5, 5b55c321 and 13df901a.

Skipped:

- Goldens for PR 04 and PR 07, which change no drawing.
- A separate golden run for PR 03: its notice is the same drawing as the existing stale-choice launcher scene, and the
  launcher golden runs for PR 05 and PR 06 (463f2e96, c8b5032f), which include PR 03's code, passed.
- Goldens for PR 08: no golden scene shows a Command template with ACP or a shell. The one shell-template scene has no
  launch kind and no command field, which the new check does not refuse.
- Wider tests for PR 10, which changes only a rule text, a comment and its own test.
- The full test battery and CI: each PR's checks cover the code it touches.

### Review gate

- **Code review:** every PR had one fresh Opus 5.5 review at high effort. None found a bug. Their design points and test
  improvements were applied, or kept as listed under "Things you should know" and the follow-ups.
- **Spec review per PR** (the PRs that edit spec files):
  - PR 01: reviewed, then verified via delta review. The first review asked for the recent-setup views to be covered by
    the security rules, because they draw text that comes from the host. A delta review of that fix was clean.
  - PR 06: reviewed clean at its revision.
  - PR 08: reviewed (both halves of its routed rules), then corrected locally: a history entry was added for the rule
    change. Not re-reviewed, because a history line about an already-reviewed change may close locally.
  - PR 10: reviewed clean, then corrected locally: a launcher test comment quoting the old rule text was updated. Not
    re-reviewed, for the same reason (comment only).
- **Whole-stack spec review** before delivery: reviewed, then verified via delta review. Two fresh reviewers each
  covered half of the routed rules over the whole stack. They found nothing that needs you and four things to fix, each
  fixed in the PR it belonged to:
  - The launcher search pane is now covered by the destructive-actions rules, because its Enter decides whether Replace
    with or Restart with fires (PR 03).
  - The launcher's launch module is now covered by the helm-connection rules, which the new "don't ask again" hold
    relies on (PR 04).
  - The internal rule on template presses during a "don't ask again" save (R-MC5FK) now says what the code does (see
    "Things you should know"; PR 04).
  - A code comment in the Guarded help now cites its rule (R-50PZM) instead of restating it (PR 09).

  Because two of those fixes changed which rules apply, a third fresh reviewer checked them against the newly covered
  rules. All complied. Its one remaining item was to record the template-press decision in the plan's record, which I
  did. A last wording fix to that rule's rule citations was closed locally (no new rules routed, spec check clean).

### Landing

#### What else landed, and how it met this plan

Since this stack was based, main gained the experimental-agent-labels plan (experimental badges, long experimental names
kept whole in narrow launcher results, each saved value isolated in recent-setup summaries, and launcher search results
keyed by their choice instead of their slot), a batch of retired-agent fixes (a retired agent's Custom words shown
read-only, a template prompt refused while a retired agent is selected, Replace with in bulk start), and two spec tool
changes that warn about undeclared module use and rule citations. terminal-tabs-menus-and-streams landed right after
this plan in the same round.

- The keyed search results broke two of this plan's tests, which looked rows up by their old slot-numbered names: the
  narrow-launcher wrapper test and the same-name custom agent test. The landing changed both to find rows the way main's
  own tests now do. No product code was affected.
- The launcher search view and the agent-options rule for what an agent switch keeps (R-P2C21) were changed by both
  sides. The landing merged them by hand: main's scoping for retired agents and launcher drafts, plus this plan's rule
  that the Templates editor keeps Custom words for review. Both reviewers checked the merged text against the code.
- terminal-tabs-menus-and-streams does not touch the launcher; no interaction.

#### Reviews at landing

The cross-plan review and the spec-compliance review (two shards) ran on the rebased stack. Besides the two broken tests
above, they found two things to fix, both made as landing fixes:

- The rule for answering "Don't ask again" across a wake said only a suspended host is woken, but the launcher also
  starts a stopped container host that way. The rule now says "a suspended host or a stopped container", in its detail
  and in the related launcher rule's summary. This was one of the report's suggested follow-ups, so that follow-up is
  done.
- The recent-setup and search views had been tied to the whole security part, when they honor only its rule about
  drawing host-supplied text safely. The landing ties each to that rule alone (with the rules it already had), so
  unrelated security changes no longer route to them. The report's account of the PR 01 review ("covered by the security
  rules") now means that one rule.

The manifest change routed new rules, so a fresh delta review ran on the fixed stack and found only the wording fix
above, which was then closed locally. So: reviewed, then verified via delta review, then corrected locally.

#### Checks

The round's two plans were checked together, stacked in queue order (launcher-and-template-fixes below
terminal-tabs-menus-and-streams) on the rebased main.

Checks run now, on the combined stack before the landing fixes:

- `python3 -B scripts/spec-for check`: 0 errors; `cargo fmt --check`; `dprint check`;
  `python3 releasing/check-changelog.py format`; `python -B scripts/check-test-sleeps.py` (0 unexplained);
  `python3 scripts/check-agents-md.py`: all pass.
- GPUI goldens for the launcher, template editor, session, terminal, tab and stop screens: pass.
- On the arm64 Linux test worker: `cargo clippy` (workspace, and all targets) clean apart from one warning already on
  main; `cargo build`; library tests through `python3 scripts/record-test-run.py` for the supervisor (4e5556d0, 1972
  passed), helm (7f68c863, 2144 passed), helm client (07fbee83, 95 passed) and protocol (ef3454d7, 365 passed); the
  end-to-end host-tab, terminal-tab, tab-lifecycle and supervisor-stop modules (07ba48e1, 49 passed, no runtime skips).
- GUI library tests (590b79a8) failed exactly two launcher tests, broken by a change main gained meanwhile (launcher
  search results keyed by their choice instead of their slot). Both were fixed as landing fixes.

Checks run again after the landing fixes: GUI `cargo clippy --all-targets` clean, and GUI library tests (3791f063, 4092
passed, including the two fixed tests and the new copy test). After that only spec text changed (wording fixes, one of
them reverted), checked with `spec-for check` (0 errors) and `dprint check` on the touched files.

Reused: the other crates' library tests, the end-to-end modules and the goldens from the first run, because the landing
fixes changed only GUI code, its tests and spec text, and nothing they draw.

Skipped: the full test battery, desktop and browser suites, because neither plan touches the web client, installer or
desktop packaging, and the run above covers the crates both plans change.
