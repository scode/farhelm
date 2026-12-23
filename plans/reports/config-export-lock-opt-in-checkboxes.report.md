## What this was about

Settings → Export & import saves your Farhelm configuration to a file. Saved credentials go into it only if you check
**Include credentials (unencrypted)**, and a red "Not encrypted." banner stays up while that box is checked. A second
box includes the outbound tunnels of your SSH hosts.

On the Mac, the system's Save panel does not block the Settings window behind it. So you could check the box, click
**Export configuration…**, change your mind and uncheck it while the Save panel was open, and see the banner go away.
Clicking Save then still wrote every saved credential to the file unencrypted, because the export used the choice from
when you clicked Export. The tunnels box had the same problem.

In triage you decided to lock both boxes while the Save panel or the export is active, and to say so in the product
rules. This plan did that.

## Things you should know

- Both boxes are now locked from the click on Export until the export ends or you cancel the Save panel. The banner
  stays up the whole time if credentials are going into the file. To change your mind, cancel the Save panel; the boxes
  then unlock.
- The boxes are also locked while an import is picking, checking or loading its file. The rule text in the plan said so,
  and the page has always done only one of these things at a time.
- I handled two very quick races the plan did not mention, because in both the page could stop matching the file.
  Clicking a box right after Export, before the screen redraws, now does nothing. If you uncheck a box and click Export
  before the screen redraws, the export still uses the choice you were last shown, as it did before, so credentials
  still go into the file unless you cancel the Save panel. What changed is that the page now goes back to showing that
  choice and its banner, so you can see it.
- If you search Settings for one of the two choices while it is locked, picking the result opens the page at its top and
  leaves you in the search field. Other settings that are unavailable at that moment already worked this way. The rule
  about search results (R-2KR14) did not mention such cases, so I added them. That edit was not in the plan.
- The product rule about exporting and importing (R-5YFKT) has the wording from the plan, and the change history kept
  with the product rules records your decision.

## Open questions and possible follow-ups

None.

## The PRs

- [#5984](https://github.com/scode/farhelm/pull/5984/changes): locks both export choices while a file panel, an export
  or an import is active.

## Checks

Run on the final code. Only one comment in a test changed after the test run.

- All tests of the Settings pages and of the checkbox control: 385 passed (run `8ca3d08c`). Five of those tests are new.
  They click the boxes with the Save panel open, during the export, with the Open panel open and while an import file is
  checked; they try both quick races; and they search for a locked box.
- All five new tests were also run with the matching part of the fix taken out. Each failed, as it should (runs
  `9817d80d`, `1c268dda`, `21ab1513` and `e118ca24`).
- Screenshot comparison of the scenes that show this page: no differences (runs `d022251c` and `bb0158da`).
- `cargo clippy` for the desktop app, formatting, the check for fixed sleeps in tests, the changelog format check, and
  the check that rule files and citations are well formed: clean.

Reused: none.

Skipped:

- The rest of the test suite. The change is confined to the Export & import page and to search results that lead there.
- A try on a Mac, which this run did not have. The tests hold the Save panel open the way the Mac does, with Settings
  still usable behind it.

## Review gate

- Code review (one fresh Opus reviewer at high effort): no blocking findings and two small ones, both fixed with tests.
  If you searched for a box while it was locked, the page could jump to it much later, when the export ended and the box
  unlocked. And one of my test checks would have proved nothing on a Mac.
- Spec-compliance review: reviewed by one reviewer, then verified with a second, narrower review, which was clean. The
  first asked for the search rule edit described above, and for the history to credit you only with what you decided:
  the lock during an import came from the plan. It also pointed out the second quick race.
- User-facing text review: skipped, because no text shown in the app changed.

### Landing

#### What else landed

This plan was one of ten small changes that landed together, in this order: clicks on a slash menu that has just moved
(`slash-menu-click-unshown-frame`, #5971), `/clear` in a guarded session when output is lost
(`guarded-clear-gap-fail-closed`, #5964), bulk Replace (`bulk-replace-direct-agent-snapshot`, #5967), sessions being
deleted while their agent can't be reached (`refused-direct-agent-closed-ended`, #5973), failed launches whose agent may
still run (`direct-agent-failed-before-host-column`, #5977), importing an SSH host that is this machine
(`import-colliding-ssh-host-clear-trust`, #5972), the export choices in Settings
(`config-export-lock-opt-in-checkboxes`, #5984), and three changes to written rules only: approval cards for launches
(`restore-launch-card-spec-requirements`, #5974), and what skipping the sandbox question allows in the launcher
(`launcher-sandbox-skip-live-state-spec`, #5975) and in Add host (`add-host-sandbox-skip-size-spec`, #5979).

Main had gained reply tables and other changes to shared parts of the app since this plan was built. None of them
affects this page. The plan about importing an SSH host (#5972) changes the import side of the same feature, and the two
agree.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another reviewer checked how the ten plans
and the recent changes on main work together. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Checks

Checks run now, on Linux, on the round's ten plans together. The code that landed is the same as in commit 340ff123,
called the landed version below. The commits on main have other IDs, and main has one more change that these runs did
not include: a test of table column widths that no longer needs a graphics card (#5989). It reached main as this landing
began, and none of the ten plans touches it.

On the landed version:

- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2565 passed (run 839bbfa2-f64e-4abb-9800-9a4cce64fd2d). The 13 others are ignored by design.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Just before the landing's last fix, which makes bulk Replace refuse a session whose agent may still be running:

- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2339 passed (run
  550d0f8a-2aae-4390-9d39-c546b1db6b73). The 2 others are ignored by design.
- The end-to-end tests of directly run agents and of a session's life,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(direct_agents|session_lifecycle)::/)'`, on a boat
  sandbox: 112 passed (run b046db89-5003-445f-91d9-5d1b5eca32a1). In one of them, the step that needs zsh was skipped,
  because the sandbox has none.
- The test for the session list, with the landing's fix to the list taken out on purpose: it fails, as it should (run
  037717c8-9da7-4632-8305-10efc571eac5).

Before the landing's fixes, which changed only the supervisor and the text of rules:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4976 passed in all (runs 3c260946-45d2-4c5a-bdf3-086896996855 and 8e670956-10b0-47ac-aa2b-3003e0773b72).
  The 4 other tests in the suite are ignored by design.
- `python3 scripts/check-gui-goldens.py` for every scene of direct sessions and of settings export and import, which
  compares each with its reference picture: all match (run d905b5fc-0a55-4da4-9c90-ff5c146d1bfc).

These were not repeated, because the later fixes don't change the helm or the desktop app, and the supervisor suite
covers the last one.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The rest of the end-to-end tests, and the installer and provisioning tests, because nothing they cover changed.
- Real agents and a Mac. The landing has no Mac, and a real agent can't be made to lose output or fail a launch at the
  right moment.
- On-demand CI. Landing does not require it.
