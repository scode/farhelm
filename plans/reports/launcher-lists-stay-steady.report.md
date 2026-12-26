# The launcher, the switcher and the template list act on the row you chose

## What this was about

The review queue held thirteen problems in three lists that start or open sessions: the column of recent setups and
templates beside the session launcher, the quick switcher, and the template list that Cmd+J opens. Most came in three
kinds.

- **Clicks and Enter acted on something else.** If the recent setups changed while the mouse button was down, the form
  was filled from the setup that had moved into the pressed one's place. When templates changed in another window, the
  highlight in the template search you get by typing `tl:` in the switcher could move to a different template. A
  template started by its shortcut could end up in the folder of a session you clicked just after the press.
- **Nothing happened, and nothing said why.** Enter on a greyed-out row beside the launcher did nothing. Enter on the
  switcher's New, Quick launch or template rows during a launch closed the switcher and started nothing. Picking a
  session that had been deleted in the meantime closed the switcher, reset your filters and could leave another session
  open.
- **Searches missed things, and one hint was untrue.** Typing `~/src` in the switcher did not find sessions whose folder
  is shown that way. A folder typed in another spelling hid its recent setups. The switcher's hint said that Enter on an
  unmatched name starts a session, while it opens the session launcher.

Three were smaller. A greyed-out search result was hard to read while highlighted. The Cmd+J list went back to its first
template after templates could not be loaded for a moment. And a template named `heading` shared an internal name with
the title above the templates, with no visible effect known.

On 2026-12-24 you decided that stray input is ignored, that your last choice wins, that typed text stays, and that a
refusal is reported where you pressed. All thirteen are fixed, with the limits below.

## Things you should know

- **A session that was deleted can still be picked while the sidebar is filtered**, and also when the list is too long
  for Farhelm to send all of it, or after it failed to load. The switcher then closes as before, your filters may be
  reset, and another session may end up open. The plan accepts this gap, because asking Farhelm first would slow down
  every pick for a rare case.
- **After a deleted session is dropped from the switcher, the highlight stays on the row it was on.** If the dropped row
  was itself highlighted, the session below it is highlighted, or the one above it when it was the last match. So a
  second Enter does not start a template or open the session launcher by accident, unless no other session matches. The
  plan did not say this. A reviewer found that the first version got it wrong.
- **When you hold Enter down in the switcher or the template list, only the first press counts.** A refused pick leaves
  the list open, so the repeats could otherwise start something the moment the wait ends.
- **A template you chose that is then deleted elsewhere stays chosen**, though no row is highlighted then. Enter opens
  the session launcher, which says that the template was not found.
- **In the Cmd+J list, one change made elsewhere can still move the highlight.** If a template named exactly what you
  typed appears, it is highlighted, until you press an arrow key. That is how the list already worked, and the rule now
  says so.
- **A greyed-out row is no longer dimmed as a whole while it is highlighted**, in the launcher, the switcher and the
  template list, since dimming made its words hard to read. The test checks the text colors but not the colors of the
  small icons.
- **The switcher's empty field reads differently too.** It now says "Jump to a session, or type a name for a new one…",
  and the hint below it "if nothing matches, opens the session launcher with that name". Your triage decision named only
  the hint. The wording review asked for both, since the old field text made the same untrue promise. The longer hint
  moves to a row of its own, so the top of the empty switcher is one text row taller.

## Open questions and possible follow-ups

None of these needs an answer now.

- **The help on the switcher's New row still says "title"** ("Open the session launcher with this title"), where the row
  and the launcher say "name". Left over because the wording review had already run and did not cover this sentence. It
  stays in the review queue.
- **The docs page about launch templates says that a template without a folder starts in the host's last used one.** In
  fact the open session's folder comes first, when that session is on the same host. The page was wrong before this plan
  too. Left over because code changes do not edit docs pages; only this report records it.
- **The scripts that take the docs screenshots still name two recent setups by position**, which no longer works. Until
  they are changed, retaking the "Start a session" screenshots fails. Left over because code changes may not edit those
  scripts. A note for the next docs session says what to change.

## The PRs

- [#6551](https://github.com/scode/farhelm/pull/6551/changes): greyed-out rows beside the launcher say why on Enter and
  are readable, a folder in another spelling finds its setups, and a template named `heading` works.
- [#6552](https://github.com/scode/farhelm/pull/6552/changes): a press on a recent setup never fills the form from
  another one.
- [#6562](https://github.com/scode/farhelm/pull/6562/changes): a template's shortcut uses the folder of the session that
  was open at the press.
- [#6563](https://github.com/scode/farhelm/pull/6563/changes): the switcher finds folders as they are shown, its hint
  and empty field are true, and the template list keeps your choice when templates fail to load.
- [#6572](https://github.com/scode/farhelm/pull/6572/changes): the `tl:` list keeps your template when others change.
- [#6575](https://github.com/scode/farhelm/pull/6575/changes): while a launch or a host change is under way, the
  switcher's New, Quick launch and template rows say what they wait for.
- [#6590](https://github.com/scode/farhelm/pull/6590/changes): picking a deleted session says so and drops the row.

## Checks run, reused and skipped

The work was moved onto a newer `main` before it was finished. `main` had changed nothing in the app code these PRs
touch, and only the review queue's bookkeeping files needed merging.

Run on the moved work:

- Every test of the desktop app, on all seven PRs together (`cargo nextest run -p farhelm-gui`): 5910 passed, none
  failed, 19 skipped because they need special setups, run `e80718dd-d2b4-43da-9328-301d56390fb0`. After it, only one
  new test, comments, line breaks in the rule files and the list of reference pictures changed. The switcher's and the
  template list's tests then ran again (`cargo nextest run -p farhelm-gui --lib -E 'test(quick_switcher)'`): 71 passed,
  run `01b35ae5-0142-4853-9365-ee224976be39`.
- The new test that the switcher's words fit the smallest window fails when the window is made narrower (run
  `16c2fdba-dbd0-43cd-a691-a7b7c6e843a8`) and when the hint is made too long (run
  `3686e600-41fb-4729-b8a8-a57753dd09eb`), as it should.
- All reference pictures were drawn again (`check-gui-goldens.py --update`, run `09797eb5-7905-4dff-92a7-ca176a6f965d`).
  Only the four that show the switcher's empty field changed. They were looked at and replaced.
- Clippy on the desktop app (`cargo clippy -p farhelm-gui --all-targets`), the formatters (`cargo fmt --check`,
  `dprint check`), the check for waits in tests (`check-test-sleeps.py`), and the checks of the rule files
  (`spec-for check`) and the release note drafts (`check-changelog.py format`) are clean on the final version. Each PR
  also compiles on its own, tests included (`cargo check`).

Reused from before the move, because neither the tests nor the code they cover changed since:

- The new tests of #6551 and #6552 were run against the old behavior, and four tests failed as they should (run
  `45c82c94-643b-4517-8ff1-2091c71a22a8`). The three quick-launch tests of #6562 failed against the old behavior too;
  the id of that run was not kept.

Skipped: the tests of Farhelm's other parts, the browser and the installer, because nothing outside the desktop app
changed. Nothing was tried on a Mac; the changes are not specific to one system.

## The review gate's outcome

- **Code review**: a separate Opus reviewer read each PR. It found real defects in two. In #6551 a highlighted
  greyed-out result was still hard to read, some recent setups stayed hidden for a folder in another spelling, and one
  test proved nothing. In #6590, dropping a deleted session could move the highlight to another row. The rest were
  outdated or badly wrapped comments and docs in #6562, #6563 and #6575, and the reference pictures of #6563. All are
  fixed. Three suggestions were not taken: two would have changed only the code's shape, not what Farhelm does (one of
  them removed a case the plan asks to keep), and one would have saved a little work per keystroke that nobody would
  notice. A second Opus reviewer read the later wording change. It found that the new test could miss a hint that wraps,
  that the four pictures were out of date, and two wrong comments. All are fixed.
- **Rule review**: #6552 to #6590 were each checked against the product's rules, and then all seven PRs together. #6551
  changes no rule, so it had no check of its own. Two reviewers found all seven clean together. Afterwards one test
  reference was added to a rule, which was checked without another review. The PR reviews had asked for three small
  corrections (one entry that ties a docs page to a rule, one test reference and one outdated comment). The first was
  checked again by a reviewer. No rule changed that the plan does not list. Moving the work to the newer `main` and the
  wording change needed no new rule review: they change no rule, and involve none that the reviewers had not already
  read.
- **Wording review**: the plan stopped once, because this review needs Antigravity, which is signed out on the machine
  that built this. The agent that lands the plans answered for you: it ran the review on its own machine, with Gemini 4
  Neon at high effort, over all seven PRs, and told this plan to take the findings. There were two, and both were taken:
  the switcher's empty field and the hint below it have the new words quoted above. It also corrected three release note
  drafts, which said "New" for the session launcher or promised too much. It was not repeated, because no other
  on-screen words changed afterwards.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- After it: `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561);
  `settings-pages-keep-edits` (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to #6571);
  `terminal-links-open-whole` (#6573, #6574 and #6576 to #6581); `launcher-environments-explain` (#6591 to #6599);
  `session-pane-cards-offer-help` (#6600 to #6605); `menus-and-help-stay-clear` (#6582 to #6589); `tests-direct-agent`
  (#6620 to #6623); `rules-terminal-and-agents` (#6606 to #6619); `rules-hosts-and-app` (#6624 to #6637);
  `rules-sessions-and-launching` (#6638 to #6647); `trash-counts-and-warnings` (#6671 to #6674 and #6681);
  `rules-reach-their-code` (#6691 to #6695).

Two of the other plans meet this one:

- `launcher-environments-explain` also changes the search of the quick switcher. Its rows now find "Local (this
  machine)" or your alias, and this plan's find a folder typed with `~`. I joined the two in #6599, so one search does
  both.
- `host-setup-questions-hold` greys host commands while a session starts, with the words that this plan's greyed rows
  use. They don't conflict.

Main had gained fourteen of the fifteen plans of the round before this one (#6429 to #6545, with gaps). One of them,
`tests-launcher-and-templates`, had rewritten the helper that finds a recent setup in the reference pictures. I adapted
it to this plan's new way of telling setups apart (#6552). While I checked the round, main also gained #6706 and #6709,
which record reviews, TODO entries and opinions of the product council, and #6708, which corrects the words of one
refusal about configuration imports. The rest that main gained is a change for dictation apps on a Mac (#6675), a test
fix (#6676) and bookkeeping.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found no broken rule, no bug, and nothing that needs a decision from you.

I changed nothing in this plan apart from that helper and the bookkeeping. The landing made small fixes in other plans
of the round. None changes this plan. No new words appear on screen because of the landing, so the wording review was
not repeated.

#### What changed in the report

- "`main` had changed nothing in the app code these PRs touch" was true of the executor's own move. In the landing's
  rebase main had changed several of these files, and the helper above needed work by hand.
- The report's follow-up about the docs screenshot scripts concerns the script for the "Start a session" page. Another
  script, for the pictures in the release notes, also finds recent setups by position, and the report doesn't mention
  it. It only retakes pictures of a release that is already out, so nothing needs doing.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's three follow-ups still stand, with the reasons given in the report: the word "title" in one help text,
the docs page about launch templates, and the docs screenshot scripts.

From the landing's reviewers. I left both alone:

- **If the deleted session was the only one the switcher listed,** the highlight falls on Quick launch or New. A second,
  separate Enter then starts your marked template or opens the session launcher. The report says this ("unless no other
  session matches"). I left it because it breaks no rule: the message about the deleted session is on screen by then,
  and a held Enter does nothing.
- **A comment on one older test** still describes a wording that the switcher no longer uses. It misleads nobody about
  what the app does.

#### Checks

Checks run now, on the fifteen plans of this round together. What lands is the content of commit 97ee7bdf, on top of
what main gained while I checked: #6706, #6708, #6709 and bookkeeping of plans. None of the runs below includes those.
#6708 changes only the words of one refusal and its release entry, in files that this round doesn't touch, and no test
of this round quotes that refusal. Merging gives the commits new ids. "The fixes" below are the landing's own, made
after the first reviews. The notes of these plans describe them. One changes what the app does: which addresses in the
terminal are links. The others change comments, tests, the text of rules and a release entry.

On the test worker (Linux on arm64):

- On commit 97ee7bdf: the tests of the terminal's text model, which decides what is a link,
  `cargo nextest run --locked -p farhelm-grid-model`; 146 of 146 passed (run 637bdbdd-33d7-4e9e-97b9-5a5afe043dc3).
- With two deliberate mistakes in the code for links, the test of long addresses fails, as it should (runs
  3d98059c-7906-46dc-9b0e-85c280919ad9 and 3b6d55fd-c655-4e52-a670-2d9931561665). Without them it passes (run
  3cf6c1b8-050f-4e43-b61f-ef664f92f0b8).
- On commit 47c68c16, which differs from 97ee7bdf only in one rule, one comment, that test and a release entry: all unit
  tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6130 passed, and the 19 others are
  ignored by design (run 013cdbc8-bc8f-41b2-9c54-97d67a5c85d1).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit 520ba46e,
  before the fixes. Of 49 steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  685bef50-75a9-4ad2-b864-46ef9cbc7436). Every step of the second passed (run 008b01e3-709c-48aa-b35e-154db50634a0).
  Neither has a step about links.

On a rented cloud machine (Linux on x86_64), on commit c279e0b3, before the fixes. Outside the app, they change only
comments and the text of rules, and the text model was tested again as said above:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7624 passed, one failed,
  and the 180 others are ignored by design (run 9cffc016-b91c-4562-8e9c-b70d12e53c11). The end-to-end tests are among
  them, also the one that builds a real container image. One of those that passed checked nothing, because it needs zsh
  and the machine had none.
- **The one failure is a fault in a test, not in this round's work.** The test is
  `github_checkout_dispatch_paths_preserve_authority_and_require_configuration`. It lets the program that keeps a
  session's terminal refuse to start, and checks that Farhelm reports the refusal. Its stand-in for that program
  sometimes ends before Farhelm can look at it, and Farhelm then gives another reason. I ran the test 400 times as it is
  on main, and it failed 164 times. With a stand-in that first reads what Farhelm sends it, it failed in none of 400.
  The ids of these two runs were not kept. No plan of this round changes that test or its stand-in, so I left it. After
  the round I will record it in FLAKES.md and TODO.md, with that fix.

Two earlier runs, while I fitted the plans to main, had failures of my own making, which are fixed. Two of 965 tests
around the joined code still expected what one side alone did, and once the app's tests did not compile (runs
9fa8524a-dd8a-4690-8b5f-ea2dffbc37a2 and c42300e3-dc5a-44ad-a435-68b7d02a28d0). All of these tests are in the later run
of the app's tests above.

On a Mac hosted by GitHub, started for this landing because several plans change code that only a Mac runs:

- On commit 47c68c16, which differs from 97ee7bdf as said above: the tests of the app, of the desktop program around it,
  of the terminal's text model and of the key mapping,
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`; 6506
  passed, and the 19 others are ignored by design. The tests of the window toolkit's Mac part,
  `cargo test --locked -p gpui_platform_macos --lib`; 23 passed, and one is ignored because it needs someone logged in
  at the Mac. Both are in GitHub's run 51871181232.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 65dd9589, before the fixes. Nothing
  differs from the plans' own new pictures (run 3f81641f-3660-445e-9721-e84383eb42fc). The fixes don't change how
  anything is drawn.
- These passed on 97ee7bdf: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The first of them also passed at each of the
  round's 118 commits.
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app, passed on commit
  753e20b1, an earlier state of the round. Since then the tool has not changed, and in the app's own code only comments,
  rule text and one test have.
- `dprint check` (Markdown formatting) on the changed files names only two files that main already had unformatted.

Skipped:

- Trying the changes by hand on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account. Tests imitate it.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- The tests of the installer. Of what they cover, the round changes only a comment.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
