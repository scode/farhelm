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
