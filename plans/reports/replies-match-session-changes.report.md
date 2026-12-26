# Session actions match the list they came from

## What this was about

The review queue held ten problems in which the list of sessions changed while an action, a question or a slow reply was
still open, and Farhelm then did the wrong thing or told you something untrue.

- **It opened or started the wrong thing.** After you deleted the open session, Farhelm could open another one that was
  being deleted too. When Replace asked whether to start a YOLO session, two of its three answers started whatever the
  session had become by then, not what the question had shown, and one of them also turned the host's question off.
- **It got stuck or forgot.** New group failed every time once one of its sessions was gone. Agents that started many
  sessions pushed your own recent setups out of New. A tunnel's port on your computer stayed open after its session was
  gone.
- **It said something untrue, or nothing.** Replace said that both sessions still existed when the original was gone. A
  Stop that took longer than 20 seconds and then could not close a tab told nobody. The quick switcher, Rename and the
  waiting line named a session's own sandbox by a generated name and not as the sidebar does.
- **Two smaller ones about Farhelm's log.** A host could add lines to it, or disguise them.

On 2026-12-24 you decided to fix all of them. All ten are fixed, with the limits below. The sandbox name is fixed in the
three places you decided on.

## Things you should know

- **Every answer to Replace's YOLO question now covers only what the question showed.** If the session or its host
  changed meanwhile, nothing is replaced and the session says so. "Start, and don't ask again on this host" saves the
  host's setting first. If the Replace is then refused or fails, the setting stays saved, and the session's message says
  so. If the window neither lists the session nor has it open by then, no message tells you that the setting was saved;
  you accepted that on 2026-12-25.
- **Replace keeps the group, pin and mute of an original that somebody else deletes meanwhile.** Farhelm clears all
  three when such a Delete ends, and the new session would have started without them. It now gets what the original had
  when you chose Replace. One case is not exact: if you unpin, unmute or ungroup the original while the new session
  starts, and the other Delete then ends before Farhelm copies the three, the new session still gets what you had just
  removed. I left that case, because both have to happen during one start and following it would take a good deal more
  machinery.
- **A slow Delete that fails in the end leaves its session passed over** when Farhelm picks the next session to open,
  until you delete it again and get an answer, or the app reconnects. The plan chose this, because such a session is
  only passed over: a click still opens it.
- **New group now goes on without sessions that are gone, but still fails while a filter is on or the list is cut
  short.** The dialog can't tell then whether a session is gone or only not shown, and a group quietly smaller than you
  asked for would be worse. The plan set this limit, since what you decided covers sessions that the list proves gone.
- **New group and Rename keep the keyboard focus when their session goes.** Save and Create now go inactive the way a
  busy button does, and the line that explains it is announced to screen readers. For Rename that goes a little beyond
  the plan, because the two dialogs share that code.
- **The Stop message changed.** When Stop times out, it now points to Notifications for tabs that could not be closed.
  The notice names the host, the session and the tabs. A Stop that _fails_ after the 20 seconds still says why only in
  Farhelm's log. I left it because two other reports in the review queue already cover it
  (`timed-out-action-line-never-settles`, `late-restart-launch-failure-only-logged`).
- **A sandbox or container with an alias shows its recipe's label** in the quick switcher, the waiting line and Rename,
  such as "dev sandbox", as it already does in the sidebar. Typing the alias, or the generated name of one without an
  alias, still finds the session.
- **A tunnel's port closes with the host's next complete session list**, so it can stay open for a moment after the
  session is gone. A host that is only disconnected keeps its tunnels.
- **Your recent setups now have their own limit of 100 launches per host.** Setups that were already forgotten do not
  come back.
- **Six rule changes were not in the plan, or not in these words.** All describe what the code does, and the rule
  reviews found none that needed you:
  - Replace carries over the group, pin and mute also when the original goes while the new session starts (R-GBQAC);
  - a host answers "no such session" to an ordinary Delete only when it has no such session, which Replace now relies on
    (R-YNYEV);
  - the helm tells the app that a Replace is still going on only when it really continues after its 20-second limit; you
    don't see this mark itself (R-JEEEJ);
  - your recent setups come from the agents and shells you start yourself. Commands, and sessions that agents start,
    neither count nor push one out (R-6AHDZ; the plan had this in less exact words);
  - the choice of the next session also leaves out sessions on a Tensorlake sandbox that you created in Hosts, when that
    is being deleted (R-6B2BH);
  - a change to the hosts never moves the quick switcher's selection off a session that is still listed (R-GKGJR).

## Open questions and possible follow-ups

None of these needs an answer now.

- **Three more places show a sandbox's generated name**: the card for an unavailable host, a waiting approval and the
  card that appears over a session's row. The question before a bulk action and Replace's YOLO question don't use the
  sidebar's label either. Left over because you have not decided on them, and an approval may need the exact name. They
  stay in the review queue (`environment-sessions-show-internal-resource-name`).
- **New group still clears the marks when the name is already in use**, so you have to mark the sessions again. Left
  over because your decision covered only sessions that are gone. It is now part of another queued finding about the
  same rule (`small-marked-actions-clear-the-marks`).

## The PRs

- [#6712](https://github.com/scode/farhelm/pull/6712/changes): text and session IDs from a host can't add or disguise
  lines in Farhelm's log.
- [#6713](https://github.com/scode/farhelm/pull/6713/changes): Replace succeeds when the original is already gone.
- [#6714](https://github.com/scode/farhelm/pull/6714/changes): Notifications says which tabs a late Stop could not
  close.
- [#6715](https://github.com/scode/farhelm/pull/6715/changes): a session's tunnels close once its host no longer has it.
- [#6716](https://github.com/scode/farhelm/pull/6716/changes): agents and commands no longer push out your recent
  setups.
- [#6717](https://github.com/scode/farhelm/pull/6717/changes): every answer to Replace's YOLO question starts what it
  showed.
- [#6718](https://github.com/scode/farhelm/pull/6718/changes): Farhelm opens no session that is being deleted by itself.
- [#6719](https://github.com/scode/farhelm/pull/6719/changes): New group goes on without sessions that are gone.
- [#6720](https://github.com/scode/farhelm/pull/6720/changes): the quick switcher, the waiting line and Rename use the
  sidebar's name for a sandbox or container.

## Checks run, reused and skipped

Run now, on the build sandbox unless it says otherwise. "The top" is the state of the last PR.

- All tests of the desktop app, the helm and the shared protocol crate:
  `cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto`. Run before the last wording fixes: 9016
  passed, 22 skipped (run cd67febf-faeb-44d2-933b-5d881f8d792d, last PR at 1a728ad0ad88). After them, all tests of the
  app again: 5947 passed, 19 skipped (run 330492e9-6d51-404e-ba23-2ffdd2c20235, last PR at 22120d72ac72). Since then one
  comment was rewrapped.
- Clippy with warnings as errors, all targets, for the same three crates:
  `cargo clippy --locked … --all-targets -- -D warnings`, passed on the same code, and again for the app after the
  wording fixes.
- Each of #6712 to #6719 compiles by itself, tests included:
  `cargo check --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto --all-targets`, passed. After that, only one
  sentence that the app shows was reworded in #6717 and one in #6719, with their tests. The third reworded text is in
  #6720, which the runs above cover.
- Source checks at the top, on this machine: `cargo fmt --check`, dprint, the changelog fragments, the instruction and
  rule checkers and the test sleep check, all without errors.

Reused from earlier in this plan:

- End to end with a real helm, host and command line (tunnels, merged hosts, agents listing and starting sessions,
  GitHub checkouts, agent launches): 60 passed, none skipped itself (run 1a94f445-56e0-4141-9fe4-03ffc106b5cd, last PR
  at eb1a2d634fae). Since then only what Replace copies from the original and the app's three texts changed. None of
  these tests use either, and the other tests cover both.
- The host's own tests around Delete, Restart and requests: 103 passed (run ee423995-a38e-4f1f-a25f-a951ee4de3ff). This
  plan changed only comments, one test's name and one test's message in that crate, and nothing there since.
- Clippy for the host's crate and for the command line, the other clients, the fixtures and the terminal hosts: passed
  at eb1a2d634fae or just before it. Nothing in those crates changed since.
- Pictures of the quick switcher, Rename, New group, Replace's YOLO question, notices, sessions and approvals: unchanged
  against the stored ones, on this machine (run 215d075d-d8e4-49f6-8b7b-0311da3ca94a, at 36e78a48c333). Since then the
  app has changed only in comments, tests and the three texts of the wording review below, and no picture shows those
  texts.

Earlier runs of this plan failed in eight tests. All were new tests of this plan, or existing ones that relied on what
it changes. Each was corrected and passed later.

Skipped:

- The other picture scenes, the browser and installer tests, and the macOS app: nothing they show or cover changed.
- Tests with real agents: they are opt-in, and nothing about how an agent runs changed.
- The full end-to-end and host suites: this plan changes no code that the host runs, and the parts of the end-to-end
  suite that meet the changed code ran.

## The review gate's outcome

- **Code review.** A fresh reviewer read each PR, and again the later change to what Replace carries over. The findings
  were fixed, except where the plan had already decided otherwise or the gain was too small for the machinery. The one
  of those that you could notice is the inexact case of Replace's group, pin and mute above.
- **Rule review.** Each PR that changes a rule was reviewed, and then the whole stack by four fresh reviewers. Two of
  them objected to one thing: Replace could lose the original's group, pin and mute, which was only written down as a
  known gap. It is now fixed, and three fresh reviewers checked that change. They found one sentence of a rule too
  strict, which was then corrected without another review, since nothing in the behavior changed. Outcome: reviewed,
  verified by a review of the changes, then corrected locally. No finding needed your decision.
- **In-app wording.** One review of all texts that the stack adds or changes, by Gemini 4 Neon at high effort. It had
  three findings, and all three were fixed: the waiting line says "Replacing in dev sandbox…" and no longer "on"; a
  Replace whose YOLO question went out of date says that nothing was replaced; and New group, with none of its sessions
  left, says "These sessions are no longer available. You can copy the name or cancel." The tests of these texts were
  updated and pass.

### Landing

#### What else landed

Six plans landed together in this round.

- Before this one: `recipes-and-containers-settings` (#6683 to #6690); `screen-readers-hear-changes` (#6660 to #6670);
  `screen-readers-reach-controls` (#6651 to #6659); `launcher-finds-agents-and-models` (#6649, #6650, #6682, #6704,
  #6705, #6707, #6710 and #6711).
- After it: `agent-commands-answer-cleanly` (#6698 to #6703).

Four of the other plans meet this one, without conflict:

- `recipes-and-containers-settings` makes compact rows say that a sandbox or container failed to delete. This plan
  doesn't open such a session by itself.
- `screen-readers-reach-controls` makes a screen reader say that Save and Create are unavailable when this plan turns
  them off.
- `launcher-finds-agents-and-models` searches the recent setups that this plan keeps.
- `agent-commands-answer-cleanly` changes one of the same files of rules, about opening links. This plan's change there
  is about tunnels.

Main had gained all fifteen plans of the round before this one (#6540 to #6695, with gaps), and 19 test PRs of the round
before that one. `launcher-lists-stay-steady` and `host-setup-questions-hold` had changed the quick switcher and the
question about YOLO, so I joined three PRs by hand (#6717, #6719 and #6720) and adapted tests in #6717, #6718 and #6719:

- The question about YOLO keeps main's order, which saves the host's setting first, and this plan's check that nothing
  changed since the question was shown.
- In the quick switcher, main says so when you pick a session that is gone, and this plan keeps the selection where it
  was. Both now hold.
- A session on an ordinary host keeps main's name for that host. One in its own sandbox or container gets this plan's
  name.

While I checked the round, you merged two more fixes in the app. #6734 ignores the later clicks of a double-click on
permission requests, forms and approval cards. #6739 puts the warning at the top of the question about importing
settings. Neither touches what this plan changes. The rest that main gained is one small correction to a message, one
test fix, and bookkeeping.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all six plans against each other and against what main gained, partly in samples. They worked by
reading, before #6734 and #6739 came in. I read those two against the round myself. They found no broken rule, no bug,
and nothing that needs a decision from you. They read the joined places with particular care.

**One thing about the app was decided at landing (#6720).** If the selected session leaves the quick switcher's list and
was the last match, the match above it is now selected. Main already did that when you pick a session that turns out to
be gone. When a change to the hosts takes the last match away, main and this plan both selected New, where Enter opens
the launcher. Now both cases work the same way. The rule (R-GKGJR) says so, and a test covers it. The reviewers read the
code, the rule and the test, and agreed.

I also removed the full text of one rule that only repeated its short form (R-VWVKA, #6720), and corrected the
description of one test (#6717). No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- **"The line that explains it is announced to screen readers"** (New group and Rename) says too much. A screen reader
  can read that line, but it is not spoken when it appears. No rule asks for that.
- **"Six rule changes were not in the plan"**: the landing added one more, to R-GKGJR, as described above.
- The quick switcher, the waiting line and Rename also use main's corrected name for an ordinary host now.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main,
  also those it calls "final". The results below are from after it.

#### Leftovers

The executor's two follow-ups still stand, with the reasons given in the report. Both are in the review queue: three
more places show a sandbox's generated name, and New group clears the marks when the name is taken.

From the landing's reviewers. I left all of it alone:

- **In the quick switcher, New can stay selected.** If a change to the hosts takes away the only match, New is selected,
  and it stays selected when a second change brings the match back. It takes two such changes while the switcher is
  open, and you see the selection.
- **Replace copies the group, pin and mute in more steps than it needs.** It is right as it is, and changing it brings
  you nothing.

#### Checks

Checks run now, on the six plans of this round together. What lands is the content of commit 581f6aec, which includes
#6734 and #6739. Merging gives the commits new ids. A few runs are from earlier states of the round, and each says so.
Between those states and 581f6aec, the landing changed only tests, comments, the text of rules, a release entry and
review records. The only other difference is #6734, #6739 and a TODO entry from main. Both of these PRs change only the
app. #6741 reached main while this round was landing and is not in 581f6aec. It changes only an explanation in
`vendor/README.md`, next to one that `screen-readers-hear-changes` adds, so I rebased the plans that were still to land
and kept both texts. What lands otherwise equals 581f6aec. After that rebase I repeated only the checks that read the
documentation, and they passed.

On the test worker (Linux on arm64):

- On 581f6aec: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6277 passed, and
  the 19 others are ignored by design (run 16b1f8bc-52a9-4768-8463-b4b42adf1d0a).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On an earlier state, 9c6722f2: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the first, 48 passed, and the one that pastes
  is always skipped on Linux (run ca8e533b-a334-4799-9f7b-49e21540c289). Every step of the second passed (run
  77df37e3-720b-4946-a460-3254976e628e).
- On an earlier state, 0274a3b7: Farhelm's own tests of the interface toolkit,
  `cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support` with the test files that
  `.agents/validation.md` lists; all passed (run c72167ce-c649-4714-b044-3162b98dc9cd). The toolkit has not changed
  since.

Two earlier runs of the app's tests, while I fitted the plans to main, failed: 5 of 6274 tests (run
b68987b9-7795-43fe-986b-eb5399ac1d86), then one (run 582861ab-1900-439c-a1a2-a13c6b5af790). These tests, some from main
and some from the plans, still expected what one side alone did. I adapted them, and they pass in the run above.

On a rented cloud machine (Linux on x86_64):

- On an earlier state, fa014cc6: all tests except the app's,
  `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7654 passed, one failed, and the 180 others are
  ignored by design (run 2630b34c-4530-4b36-b402-10fe82e6406b). The end-to-end tests are among them, also the one that
  builds a real container image. One of those that passed checked nothing, because it needs zsh and the machine had
  none.
- **The one failure is a known fault in a test, not in this round's work.** The test is
  `a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server`. It looks too early whether tmux has moved its
  program to a place of its own, and fails before it reaches what it is about. FLAKES.md and TODO.md already describe it
  with that cause, and no plan of this round changes the test. On the final tree I ran it alone on the same machine, and
  it passed (run b73f8a20-da23-4c37-a02b-e8039bc9175a).

On a Mac hosted by GitHub, started for this landing because `screen-readers-reach-controls` changes how the interface
toolkit reports to a screen reader on each system:

- On 581f6aec: the tests of the app, of the desktop program around it, of the terminal's text model and of the key
  mapping, `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`
  (run 75456827-84eb-4da1-8d91-26f5a3ce2ca9). It started 6653 tests, left out the 19 that are ignored by design, and
  ended as a success. GitHub's copy of the log lost lines, the closing summary among them: it shows 5543 of the tests
  passing and none failing, so for the rest the evidence is the run's own successful result. Also the tests of the
  interface toolkit's Mac part, `cargo test --locked -p gpui_platform_macos --lib` (run
  63521959-de1d-4184-b6dc-7410d9c94129): 23 passed, and one is ignored because it needs someone logged in at the Mac.
  Both are in GitHub's run 51893164635.

On the development machine, all on 581f6aec:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  497ffb48-2eb8-45f3-93b7-e2e9119ca8c7).
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98 passed (run
  843c9257-f174-43b9-9ff7-c1598ee7f79d).
- These passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's 51 commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. Farhelm's patches to the interface toolkit
  still rebuild the changed files from the originals.
- `dprint check` (Markdown formatting) on the changed files names only two files that main already had unformatted.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account. Tests imitate it.
- The tests of the installer. The round changes nothing that they cover.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
