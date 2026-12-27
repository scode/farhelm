# Follow-ups after repairing launcher, template, and naming-dialog tests

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of tests-launcher-and-templates
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent repairs fixed the quick-launch naming dialog so an incoming rename from the agent keeps the full suggested name
selected until you start typing, strengthened automated tests for templates, the launcher, and sleeping hosts that stay
busy while waking, and refreshed several reference screenshots. Three follow-up questions came out of reviewing these
changes:

1. **Uncommitted input-method text overwritten during a session rename:** When you are typing a session name using an
   input method (such as Japanese, Chinese, or accented characters) in the quick-launch naming dialog or the ordinary
   Rename dialog — while your characters are still being composed before you press Enter to commit them — an incoming
   rename from the agent or another window overwrites the text box and discards your uncommitted characters. Farhelm's
   written product rules explicitly require that session list updates preserve the Rename dialog's draft, selection, and
   input-method composition. Should Farhelm fix this in the shared text field used by these dialogs so uncommitted
   composition is protected (and bundle a related already-tracked bug in the same field where an incoming rename moves
   your text cursor after you positioned it without typing yet), or leave it broken and narrow the written rule (a
   choice that would require the maintainer's approval because it drops an existing guarantee and discards text the user
   is typing)?
2. **Broken maintainer screenshot comparison tool and failing automated check:** The maintainer tool that builds a
   visual comparison page of Farhelm's reference screenshots refuses to run today — and its own automated self-test
   fails — because 103 newer reference screenshots (mostly for the chat view) are missing from its list of screenshot
   titles. Ordinary reference screenshot checks are unaffected, and ordinary Farhelm users never see this tool. Should
   Farhelm leave the comparison tool broken until someone next wants to build a comparison page, or plan a small
   follow-up to repair it and stop future screenshot additions from silently breaking it again?
3. **Anything else needed after these changes:** Beyond those two questions, does anything else in these changes need a
   fix, follow-up, or decision?

## As the user

1. I quick-launch a session or open Rename and start typing a name in Japanese. While I am still choosing characters
   with my input method, the agent gives the session a title (or another window renames it). My unfinished text vanishes
   and the incoming title takes its place, even though someone typing plain English letters keeps their typing in the
   exact same moment. I expect Farhelm to leave the text I am actively composing alone.
2. As an ordinary Farhelm user, I never see this tool. As the maintainer, I run into it in two ways: the visual
   comparison page refuses to build even when I only want to review unrelated launcher screenshots, and an automated
   check fails every time the full repository test list runs, forcing me to verify again that the failure is old and
   unrelated.
3. After a quick launch, if the agent renames the session before I start typing, the new suggested name stays fully
   selected so what I type replaces it instead of getting tacked onto the end. If I already moved the cursor to edit, it
   does not reselect everything. Everything else in this work strengthened automated tests and reference screenshots
   without changing how Farhelm behaves.

## Decision

1. **Uncommitted input-method text overwritten during a session rename — confident:** Fix this in the shared text field
   used by these dialogs so incoming updates never overwrite active input-method composition in the quick-launch naming
   dialog, the ordinary Rename dialog, or other fields sharing that behavior. Hold the latest incoming value while
   composition is in progress: if you commit your characters, your edit stays; if you cancel composition without having
   edited anything, the field catches up to the latest incoming title. Avoid reselecting the field while composition is
   active, and bundle the related already-tracked cursor-jump fix (keeping your text cursor in place when an incoming
   rename arrives before you type) in the same change. Narrowing the written rule to accept losing uncommitted text was
   turned down because discarding active user typing breaks both user expectations and Farhelm's existing rule.
   - _Limits:_ If another window renames the session while you are actively typing or composing a new name, saving your
     dialog still replaces that title with what you typed (necessary, because saving a rename intentionally sets your
     chosen name; cancelling leaves the other window's title in place; small).
2. **Broken maintainer screenshot comparison tool — confident:** Plan a small follow-up to repair the screenshot
   comparison tool and make its automated self-test pass again by handling the 103 missing reference screenshots and
   preventing the title list from silently going out of date whenever new reference screenshots are added. Leaving the
   tool and its automated check broken was turned down because it disables the comparison tool completely and produces a
   recurring noise failure whenever all repository checks run.
   - _Limits:_ If the repair registers the 103 missing screenshots with written titles and checks the title list
     whenever reference screenshots change, adding a new reference screenshot carries the small chore of writing a
     title; if instead the tool falls back to showing untitled screenshots under their raw filenames, some entries on
     the comparison page would show raw filenames instead of descriptive titles until written (both avoidable by
     choosing the other design; small, because either affects only maintainer screenshot reviews).
3. **Anything else needed — confident:** Nothing else needs to happen beyond items 1 and 2.
   - _Limits:_ None beyond items 1 and 2.

## Why

1. Discarding uncommitted input-method text loses active user input and violates both `CONTRACT/sessions-lifecycle.md`
   (`R-W077Z`: draft, selection, and IME composition survive listing updates) and the maintainer's earlier ruling that
   typed text stays where it is (`2026-12-24-last-choice-wins.md`). In `crates/gui/farhelm-gui/src/drafts.rs`,
   `DraftInput::follow` calls `set_text` whenever `draft.touched` is false, because the input toolkit deliberately
   withholds `TextInputEvent::Changed` during marked-text composition. `TextInputState::holds_marked_text` already
   exists in `crates/gui/farhelm-gui/src/components/text_input.rs` (already used by `abandon_paste`). Updating
   `DraftInput::follow` to hold the latest incoming value while `holds_marked_text` is true — applying it if composition
   is cancelled without edits so pressing Enter in the naming dialog cannot send a stale old title over the agent's new
   one, and reporting whether text was actually replaced so `RenameEditor::pushed`
   (`crates/gui/farhelm-gui/src/session_list/rename.rs`) does not call `select_all` over an active composition — fixes
   naming, Rename, group rename, and settings fields together at low cost. Bundling
   `review_feedback_queue/pushed-rename-moves-caret-in-rename-field.md` in the same function addresses both related
   issues cleanly.
2. On main today, `crates/gui/farhelm-gui/tests/goldens.txt` lists 410 distinct scenes while
   `docs/gpui/screenshot-scenes.json` lists 307 (all valid), leaving 103 missing entries (94 of them `direct-agent-*`).
   Because `validate_scenes` in `scripts/gui-screenshot-batch.py` requires an exact match for both capture and page
   generation, the whole tool refuses to run and its committed unit test `scripts/test-gui-screenshot-batch.py` (listed
   in `.agents/run-all-tests.md` and `.agents/validation.md`) fails on main. Repairing broken maintainer tools and
   broken committed checks follows the maintainer's ruling (`2026-12-24-faults-in-maintainer-tools.md`). Adding 103
   titles alone would drift again on the next golden addition; either wiring the catalog check into
   `check-gui-goldens.py` / `gui-goldens.py publish` (keeping the strict refusal so pages never look falsely complete,
   as B and C favor) or letting untitled scenes fall back to their plain names (as A suggested) prevents recurrence at
   low cost.
3. Inspecting all seven commits (`c0cc50b76` through `cde7248e9`) confirms the naming-dialog selection fix (`R-GSGD4`)
   has tests and a changelog fragment, reselects only when the whole previous title was still selected (ordinary Rename
   does not start selected), the template/launcher/shared-GUI/busy-host tests were repaired and fault-checked, `R-D2GV0`
   moved cleanly to `layers/CONTRACT.md`, and the updated reference screenshots still cover an unhighlighted amber
   Experimental badge in the narrow launcher scene (no extra wide duplicate needed).

## Where the members differed

- **Q4:** All three members agreed unanimously and confidently on Option A from round 1, including bundling the related
  caret-jump fix. Members A and B additionally noted that simply marking the field as edited during composition would
  leave a stale title behind if the user cancels composition, so the incoming update should wait and apply on cancel.
- **Q5:** All three members agreed unanimously and confidently on Option B from round 1. Members B and C favored
  registering the 103 missing titles and wiring the strict catalog check into normal screenshot-manifest validation so
  comparison pages cannot silently omit scenes, while Member A suggested letting the page fall back to plain scene names
  so missing titles stop breaking the tool (and noted retiring the tool if unused). Because all three agreed on
  repairing the tool and preventing future drift in a small follow-up, no debate round was needed.
- **Q6:** All three members agreed unanimously and confidently on Option A (nothing else needed) from round 1.

## Members' answers

### Q4: A, first answer

#### As the user

I quick-launch a session and start typing its name in Japanese. While I'm still choosing characters, the new agent gives
the session its own title. My half-typed name vanishes and the agent's title takes its place. I would be annoyed,
because I was plainly typing. Someone typing plain English letters keeps their text in the same moment, so I could never
guess why mine was lost.

#### Decision

Never replace text the user is still composing. If they confirm it, their text stays. If they cancel it without having
changed anything, the field then shows the session's new title. Fix the jumping caret in the same change.

#### Why

The user is typing, and Farhelm throws it away. The written rule already promises otherwise, and the maintainer has said
typed text stays where it is.

I confirmed the cause. The text field doesn't announce a change while characters are being composed, so Farhelm believes
the field is untouched. The fix belongs in the shared field code, where it also protects the settings fields that follow
outside changes. Farhelm can already tell when a field holds unconfirmed text.

One detail matters: simply counting composition as an edit is not quite right. If the user cancels, the old title would
stay, and pressing Enter in the naming dialog could then send that old name over the agent's new one. The update should
wait and be applied after a cancel.

#### What the user would still run into

None.

#### Doubts

I read the code and didn't reproduce it. The caret fix needs a small choice of its own. The queued note's first option,
keeping the caret in place, looks right.

Option: A Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I quick-launch a session and start converting a Japanese name while the agent is getting going. The agent gives the
session a title just as I'm choosing the characters. My unfinished name disappears. The same thing could happen while
renaming an existing session from another window.

I would expect Farhelm to leave the text, selection and candidate I'm working on alone.

#### Decision

Protect unfinished composition in both dialogs and the other fields that follow incoming changes. Fix the related caret
jump in the same work, preserving the user's selection when an untouched field takes a new value.

#### Why

The input toolkit deliberately withholds its ordinary change notification while text is being composed. The draft
therefore still looks untouched, and replacing its contents discards the composition. Farhelm already knows how to
detect marked text, including while focus is moving.

The shared draft field should remember the latest incoming value without replacing text under composition. The naming
dialog should also avoid reselecting text during composition. Committing should preserve the edit against subsequent
updates. Cancelling without editing should let the field catch up to the latest title.

This preserves both existing promises about untouched fields following changes and about typing surviving refreshes. The
toolkit already has an automated way to exercise composition.

#### What the user would still run into

If another window changes the title while I am typing, my eventual Save can replace that title. That follows the
existing meaning of Rename. Cancelling instead should leave the other window's title in place.

#### Doubts

None. The maintainer's decision recorded in the launcher plan and the written editing rules both support preserving the
user's work.

Option: A Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

I quick-launch a session or open Rename, and start typing a name using an input method for Japanese, Chinese, or
accented characters. While my underlined characters are still being composed—before I press Enter to commit them—the
agent or another window renames the session. Suddenly the text box replaces itself with the incoming title and wipes out
the characters I was actively typing. That breaks my flow, loses my input, and violates what I expect from a dialog I am
typing into.

#### Decision

Fix this at the shared text field so active input-method composition counts as in-progress user typing and incoming
updates never overwrite uncommitted characters, in both the naming dialog and the ordinary Rename dialog (and any other
field sharing that behavior).

#### Why

This is a real user-facing bug that discards active user input and violates both the written rule (`R-W077Z` in
`CONTRACT/sessions-lifecycle.md`: draft, selection, and IME composition survive listing updates) and the maintainer's
earlier ruling that typed text stays where it is. The root cause is in `DraftInput::follow`
(`crates/gui/farhelm-gui/src/drafts.rs`), which calls `set_text` whenever `draft.touched` is false, even though
uncommitted IME composition has not yet fired `TextInputEvent::Changed`. `TextInputState::holds_marked_text` already
exists in `components/text_input.rs` (and is already used by `abandon_paste` for the exact same reason). Checking it in
`DraftInput::follow`—and having `follow` report whether it actually replaced the text so `RenameEditor::pushed` does not
call `select_all` over an active composition—fixes naming, Rename, group rename, and settings fields at once with
negligible complexity. Bundling the closely related caret-jump fix
(`review_feedback_queue/pushed-rename-moves-caret-in-rename-field.md`) in the same function makes sense under Principles
12 and 13.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

I never see this. The maintainer meets it in two ways: the page for comparing pictures of the app refuses to build, and
a committed test fails every time all tests are run. The second is the more likely annoyance, since someone has to work
out again that the failure is old and unrelated.

#### Decision

Repair it in a small follow-up, and make sure that adding a new picture can't break the page again.

#### Why

I ran the test: it fails with exactly 103 missing entries. The tool can't do its job at all, and the test is on the list
for "run all tests", so the failure will keep coming back. The maintainer's ruling favors fixing tools that are broken
outright.

Adding 103 titles alone treats the symptom. People add pictures without knowing about this second list, so it will drift
again. The simplest lasting fix is to let the page show a picture without a title under its own name, and to stop
treating a missing title as an error. Titles can then be added where the name isn't clear enough. The alternative is to
have the ordinary picture check complain about a missing title, which keeps the list complete but adds a chore to every
new picture.

#### What the user would still run into

- With the first approach, some pictures on the maintainer's page would carry a plain name instead of a written title.
  Nothing fundamental requires that. Writing the titles removes it, and it would hardly bother anyone.

#### Doubts

If the maintainer no longer uses the comparison page, retiring it and its test would be better than repairing it. I
found no sign of that decision.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

As the maintainer, I want to compare screenshots after changing the launcher. The comparison page refuses to open
because unrelated chat screenshots have no entries in its catalog. Even reviewing an older capture doesn't get me past
that refusal.

#### Decision

Restore the comparison page by registering the missing scenes with useful titles. Make the existing catalog check part
of the normal validation for changes to the screenshot manifest or catalog.

#### Why

I counted 410 distinct scene names in the manifest and 307 in the catalog. All 307 are still valid. Of the 103 missing
names, 94 belong to the direct agent view.

Both capture and page generation load the catalog through the same validation, so the omission disables the whole tool.
Its committed test checks the same condition. The ordinary screenshot comparison still works separately.

This is an established failure of a maintainer tool and a committed check. The existing validator already identifies
every missing entry without fetching pictures. Running it when the inventory changes is a cheap way to prevent another
backlog.

I would keep the refusal. Silently leaving scenes out would make a comparison page look more complete than it was.

#### What the user would still run into

Someone adding a new scene must supply a descriptive title. That is a small authoring cost. Generating titles from
filenames could remove it, but names alone often don't explain what the picture is meant to demonstrate.

#### Doubts

None. The report's earlier count of 102 has grown to 103 in this checkout.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I never run Farhelm's screenshot comparison tool. As a maintainer or contributor trying to visually review GUI changes
or run the repository's full test list, the comparison script refuses to run at all and its committed unit test fails
immediately on main.

#### Decision

Plan a small follow-up to register the 103 missing screenshot scenes with titles in the scene catalog so the comparison
tool and its unit test pass again, and wire the catalog check into golden updates so future new scenes cannot silently
break them again.

#### Why

On main today, `crates/gui/farhelm-gui/tests/goldens.txt` lists 410 goldens while `docs/gpui/screenshot-scenes.json`
lists only 307—103 missing, mostly `direct-agent-*` scenes. Because `validate_scenes` in
`scripts/gui-screenshot-batch.py` requires an exact match, both the script itself and its committed test
(`scripts/test-gui-screenshot-batch.py`, listed in `.agents/run-all-tests.md` and `.agents/validation.md`) fail on main.
The scene list is still actively maintained (five recent commits up through Dec 25). Under the maintainer's precedent
(`2026-12-24-faults-in-maintainer-tools.md`), broken maintainer tools and broken committed checks get fixed. Under
Principle 12, registering the 103 scenes alone is not enough because drift will immediately recur whenever someone adds
a golden; checking the scene list during `check-gui-goldens.py` or `gui-goldens.py publish` (or running
`test-gui-screenshot-batch.py` automatically when `goldens.txt` changes) prevents silent breakage at minimal cost.

#### What the user would still run into

None once the follow-up lands.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q6: A, first answer

#### As the user

After a quick launch, the suggested name stays selected even if the agent renames the session first, so what I type
replaces it. That is what I'd expect. If I have already moved the caret, the new title appears and my typing joins it.
The only surprises I can find there are the lost composition and the jumping caret, both covered by Q4.

#### Decision

Nothing else needs to happen.

#### Why

I read the naming dialog change in full, and the report and scope of the other six commits.

- The dialog selects the new title again only if the whole old one was still selected, so it doesn't undo a choice the
  user made.
- Both cases have tests, and the written rule and the release note say the same thing.
- Ordinary Rename doesn't start with the name selected, so it doesn't need the same treatment.
- The other commits change only tests, pictures and rule text.

The report mentions that no wide picture shows the Experimental badge in its normal color any more. The plan asked for
that, and the narrow picture still shows it.

#### What the user would still run into

None beyond Q4.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I quick-launch a session, type a short name over the suggested one and press Enter. I expect exactly that name. If I
deliberately move to the end of the suggestion first, I expect to append text instead.

I also expect a refused template shortcut to leave my existing launch choices alone, and a sleeping host that stays busy
eventually to give me the launcher back.

#### Decision

No additional follow-up beyond the shared editing fix in Q4 and the screenshot catalog repair in Q5.

#### Why

The naming change preserves full selection when the title changes, and the tests distinguish typing over the whole name
from adding a character after moving the caret. The latter test deliberately leaves the precise caret position
unspecified. Q4 should close that gap.

The other changes give the tests better evidence. They inspect the fields a refused template would actually change,
count preparations, use the app's installed keyboard shortcuts, and distinguish time spent waiting on a busy host from
time spent on an accepted Resume.

The changed screenshots cover highlighted Experimental badges, while a narrow launcher scene still covers an ordinary
amber recent-setup badge. I see little benefit in another wide screenshot solely to duplicate that coverage.

#### What the user would still run into

None beyond Q4 and Q5. The remaining differences in screenshot coverage don't change anyone's experience of the
launcher.

#### Doubts

I assessed the screenshot setup and manifest changes from source and the recorded results. I did not inspect the
privately stored reference pictures.

Option: A Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

After a quick launch, when an agent renames the session before I start typing in the naming dialog, the new suggested
name stays fully selected so what I type replaces it instead of getting tacked onto the end. If I already moved the
cursor to edit the name, it doesn't reselect everything. Everything else in this work only strengthened automated tests
and reference pictures.

#### Decision

Nothing else needs to happen after these changes, beyond Q4 and Q5.

#### Why

Inspecting the plan, report, and all seven commits (`c0cc50b76` through `cde7248e9`) shows every outcome was delivered
cleanly: the naming dialog preserves full selection on pushed renames with a changelog fragment and updated rule
(`R-GSGD4`), the template/launcher/shared-GUI/busy-minute tests were repaired and verified against deliberate faults,
`R-D2GV0` moved to `layers/CONTRACT.md`, and the eight Experimental-badge, Custom-flags, and divider-focus goldens were
captured and published (with the narrow launcher still keeping an unhighlighted amber Experimental badge at rest). All
Linux and macOS GUI tests, smoke/lifecycle suites, and golden checks passed at landing. The only real
follow-ups—uncommitted IME text in `DraftInput::follow` (plus the related queued caret-jump item) and the 103
unregistered goldens breaking `test-gui-screenshot-batch.py`—are already covered by Q4 and Q5.

#### What the user would still run into

None, beyond what Q4 and Q5 already cover.

#### Doubts

None.

Option: A Confidence: confident Limits: none
