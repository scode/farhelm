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
