### What this was about

Nine review findings, all decided on the 2026-12-12 triage page, about terminal tabs, session-list menus, the terminal's
file status line and terminal streams. One PR each:

- **Stopping or suspending a sandbox or container session named tabs that did not exist.** On such a session running
  with no terminal tabs open, the row menu entry, its hover help, and the Stop and suspend confirmations still said they
  would close terminal tabs. They now leave tabs out when the row lists none. The guard that refuses the action when a
  tab opens in the meantime is unchanged.
- **A killed tab stayed listed as running.** Closing a tab whose terminal process would not exit cleanly kills it. If
  the cleanup after that failed, the dead tab stayed in the tab strip as if it were running. It also kept refusing Stop
  until a cleanup retry succeeded, which could take up to a minute per attempt. Such a tab is now hidden as soon as the
  close confirms its process ended, and neither Stop nor Delete's open-tab guard counts it any more. Cleanup keeps
  retrying in the background.
- **A right-click menu stays where it opened** (spec only: the app already behaves this way; only the written rules
  changed). As you decided, the specs now say a right-click menu stays put while the list shifts and closes if its row
  goes away, while a menu opened from a row's ⋯ button moves with the row.
- **Shift+F10 on a marked row opens the combined menu** (spec only: the app already behaves this way). As you decided,
  the specs now say Shift+F10 mirrors a right press: on a marked row with two or more marked rows shown it opens the "N
  marked" menu beside the row. The ⋯ button still opens that row's own menu.
- **A marked menu's metadata action stole terminal focus.** Pin, Mark read/unread, Mute and Move to an existing group,
  chosen from a right-click marked menu (or, on macOS, from a click on the marked bar's ⋯), moved focus to the session
  list instead of returning it to the terminal you were typing in. Focus now goes back where it was before the menu
  opened. Only when it was on the marked bar's ⋯, which vanishes with the bar, does it move to the list.
- **A copy failure was wiped by a finishing download.** A terminal's downloads and its "copy contents" share one status
  line. A download finishing after a failed copy replaced "Copy failed" with "Saved to", which then faded, so you lost
  the only explanation. A copy finishing during a download also left the line blank while the download still ran. Now a
  success never replaces a failure that is showing, and the line goes back to "Downloading…" or "Copying…" while work
  still runs.
- **The skipped-copy notice claimed too much.** When a newer copy was started, the older one said something implying the
  newer copy had succeeded, even when it later failed. It now says "Copy skipped: a newer copy was started". As you
  decided, the latest click still wins.
- **Closing a tab acted on newer state than you saw.** Two things were read at the moment of the key press instead of
  from what was on screen: the setting that asks before closing a tab, and whether the session had already ended. A
  Cmd+W in the brief moment before the session's end card appears could even fall through to deleting the session. Now a
  close aimed at a tab still drawn as running after the session ended is refused, and Delete is offered only when the
  screen already showed the ended session.
- **An undecodable stream message reconnected forever.** If the helm sent a message on a terminal's or agent pane's live
  stream that the app could not decode, the app reconnected, got the same message again and looped every half second
  without end. Such a message now counts as a protocol fault: after the usual retries, the pane stops on the red "stream
  error" band naming "an undecodable message".

### Things you should know

- **A newer failure on the file status line still replaces an older one.** This is the one place the app still differs
  from the written spec for that line, and it is not new: the line has always held one message. If a download fails
  while "Copy failed" shows (or the other way round), the newer failure replaces the older one before your next click.
  The spec says a failure stays until your next click and is not erased by a copy. The plan fixed the success case,
  which is what you decided. I first wrote the failure case into the specs as a known gap, but a later spec review
  pointed out that accepting a new gap is your call. So the spec keeps its promise unchanged, and the difference is
  raised below as a question instead.
- The right-click menu and Shift+F10 spec text is exactly what you approved. The spec text for the copy notices adds one
  phrase you did not approve, about messages that are cut off or hidden, because that phrase reached main after the plan
  quoted the rule.
- The spec text for undecodable messages leaves out one clause of the approved wording, because that clause pointed to
  the wrong related rule. Behavior is as approved.
- The skipped-copy change updates the not-yet-released changelog entry about newer copies winning instead of adding a
  second one, because that notice has only shipped in release candidates.

### Open questions and possible follow-ups

- **Should a showing failure survive a newer failure on the file status line?** Options:
  1. Keep the first failure until you click. Small, but the newer failure's reason is never shown.
  2. Show both failures (a second line, or the two joined). Nothing is lost, but it needs layout work.
  3. Accept the current behavior and add the gap to the spec.

  I recommend option 1: it matches what the spec already promises.
- Possible follow-up, not filed: an over-size stream message is still treated as a lost connection rather than a
  protocol fault, so it could loop the same way the undecodable message did.
- Possible follow-up: the plain Stop action on an ordinary session (not a sandbox or container) still mentions terminal
  tabs in its hover help and row-menu entry even with none open. Its confirmation is asked only when tabs exist, so the
  question itself is accurate.
- Possible follow-up: an unused function in the helm already fails the dead-code lint on main.
- Tests not written: none pins that a right-click session menu stays where it opened (or closes when its row goes away).
  None covers a right press on a marked row while the marked bar's ⋯ already held focus. None races a click on a tab's ×
  button against a frame that has not been drawn yet, because the test harness redraws on every click. Cmd+W races are
  covered.
- Two spec sentences overstate the code, both older than this work: one says finished tabs are ignored everywhere, but
  one place still sees them; Delete's guard is described as checking the shell, but it checks the tab's terminal
  process. A wording fix only.

### PRs

1. Stopping or suspending a sandbox or container session no longer names absent tabs:
   https://github.com/scode/farhelm/pull/5488/changes
2. A killed tab whose cleanup failed is hidden and no longer blocks Stop or Delete:
   https://github.com/scode/farhelm/pull/5489/changes
3. Specs: a right-click session menu stays where it opened: https://github.com/scode/farhelm/pull/5490/changes
4. Specs: Shift+F10 on a marked row opens the marked menu: https://github.com/scode/farhelm/pull/5502/changes
5. A marked menu's metadata action keeps terminal focus: https://github.com/scode/farhelm/pull/5505/changes
6. A copy failure stays on the file status line, and progress returns:
   https://github.com/scode/farhelm/pull/5509/changes
7. The skipped-copy notice says a newer copy was started: https://github.com/scode/farhelm/pull/5515/changes
8. Closing a tab acts on what was on screen: https://github.com/scode/farhelm/pull/5519/changes
9. Undecodable stream messages end the stream on the error band: https://github.com/scode/farhelm/pull/5527/changes

### Checks

Run now, each on the PR's final code (focused test selections through the test recorder; run ids are the recorder's
short ids):

- PR 1 (#5488): session-list Stop and suspend tests, 31 passed (run 9da3e601).
- PR 2 (#5489): terminal-tab and session tests including the new end-to-end test with a frozen terminal process, 28
  passed (84a97a29). After the whole-stack review fix: session and tab tests, 7 passed (id not recorded). The new
  Delete-guard test fails with the fix disabled.
- PR 4 (#5502): session-list menu tests, 53 passed (ecafdac7).
- PR 5 (#5505): marking, context-menu, group and bulk tests, 50 passed (11a5f3fe); both new tests fail with the fix
  disabled.
- PR 6 (#5509): file status line tests, 56 passed (a07c883c).
- PR 7 (#5515): file links plus copy button and text input, 81 passed (23f223ef); together with tab tests, 169 passed
  (9e04df4e).
- PR 8 (#5519): tab set, session pane and main view, 359 passed (a4dc75ef); after the review fix, tab set 114 passed
  (b6237ce0). Both new tests fail with the fix disabled.
- PR 9 (#5527): helm client, 100 passed (20b2c7af); app terminal, agent pane and session pane, 648 passed (b29df82a).
  All four new app tests fail with the app's handling disabled.
- Lints with warnings as errors on the app and supervisor crates, after the PRs that changed them: clean. The helm
  client (PR 9) was linted with dead-code warnings allowed, because of the unused helm function above.
- On every PR that touched them: spec check (0 errors), changelog fragment format, test-sleep check and Markdown
  formatting all pass; the agent-instructions check passed on PR 7, which moved a spec rule between files.

Reused: none. Skipped: the full test battery, since each change is local to the suites above; CI, which runs only on
demand; tests for PR 3, which changes only specs and comments.

### Review gate and spec review

Every PR had an independent code review. None found a blocking bug. PR 8's review found one real race, a close aimed at
a tab drawn as running after the session ended, which was fixed and covered by a test. The other findings were wording,
tests or documentation, applied in their PRs. Not applied: one internal rename with no behavior change. The over-size
message issue above was left as a follow-up.

Spec-compliance reviews ran on each PR that edits a spec and on the whole stack. The whole-stack review found three
fixes, all applied in their PRs: Delete's guard counting killed tabs, a stale tab-close rule, and the status-line
wording. A second review limited to those fixes caught the accepted-gap wording described above, which was then taken
out. Outcome: reviewed, then the fixes were verified by that second review.

### Landing

#### What else landed, and how it met this plan

Since this stack was based, main gained the experimental-agent-labels plan (launcher badges and search results), a batch
of retired-agent fixes, host credential and update fixes, and two spec tool changes that warn about undeclared module
use and rule citations. launcher-and-template-fixes landed just before this plan in the same round. None of it touches
the terminal tabs, the row menus, file links or terminal streams; the cross-plan review found no interaction. The only
overlap was the session list's module manifest, where main and this plan each added a dependency; the landing kept both.

#### Reviews at landing

The cross-plan review and the spec-compliance review (three shards) ran on the rebased stack. Fixes made at landing:

- A file-contents copy refused at once (a file over 10 MB, or an image on Linux) still cancelled an earlier copy pending
  in the same terminal, so nothing reached the clipboard. The rule you approved for this plan says a copy refused before
  reading cancels no earlier copy; this plan made that true across terminals, and the landing made it true within one
  terminal too. The earlier copy now keeps reading and lands, while the refused copy's failure stays on the status line.
  A new test covers it, and the not-yet-released changelog entry's context says so.
- Three modules this plan touches used other modules without declaring them (the session list, the session sweep and
  host launching); the landing declared them, so changes to those modules now route to their rules. This was
  pre-existing.
- A size note in the components module was updated for the summary this plan added.

Because the copy fix changed code, a fresh delta review ran on the fixed stack. It confirmed the copy fix and the
declarations. So: reviewed, then verified via delta review.

Not fixed at landing: the reviewers again flagged that a newer failure on the file status line replaces an older one
before the next click, while the spec says a failure stays until the next click. This is the open question the report
already raises, and accepting it as a known gap is your call, so the landing left the spec text as the plan wrote it and
the report's question stands.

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
