## What this was about

Some messages in the New session launcher and the Templates editor put an agent's name in parentheses, put a parenthesis
right after it, or added `'s` to it. That reads badly when the name itself ends in a parenthesis, as in Antigravity
(Farhelm) and Grok (old): "Model: gemini-4-neon (Antigravity (Farhelm), past launch)".

Your TODO entry named five such messages. Planning found a sixth, the mark on a retired agent on the launcher's Command
tab. All six now have the new wording, the same for every agent:

| Where                                                                     | Now reads                                                                                                                          |
| ------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| A model in the launcher's search                                          | `Model: gemini-4-neon · Antigravity (Farhelm)`, with ` · past launch` after it when the model is known only from an earlier launch |
| A model in the model list when it shows every agent's models              | `gemini-4-neon · Antigravity (Farhelm)`                                                                                            |
| The red banner when switching agents makes the permissions more dangerous | `Permissions changed: Approve → Guarded - Antigravity (Farhelm) doesn't support Approve.`                                          |
| An agent in a saved template that the Templates editor doesn't offer      | `Grok (old) · not supported`                                                                                                       |
| A retired agent in a saved command, on the launcher's Command tab         | `Grok (old) · not offered`, followed as before by ` · Choose another agent, or pick None.`                                         |
| The note beside "Initial prompt"                                          | `sent once as the first message to Antigravity (Farhelm)`                                                                          |

The banner has a hyphen rather than an em dash, as you asked on the planning page.

## Things you should know

- **Only the words changed.** The same rows appear in the same order, and searching, picking and saving work as before.
- **Marks that don't follow an agent's name keep their parentheses**, as you decided on the planning page: "(not
  supported)" after a permission or an effort level, "(not registered)" after a custom agent's id, and "(reset to
  default)". So the Templates editor now shows both forms: `Grok (old) · not supported` for an agent, and "(not
  supported)" for a permission or an effort level.
- **Custom agents still show their id in parentheses after their name**, as in "My agent (my-agent)", in recent
  launches, in some launcher search results and in the question before deleting one. A custom agent whose own name ends
  in a parenthesis still reads badly there. The planner left these alone because your request was about built-in agents.
  I recommend leaving them, since you choose those names yourself.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **Screen readers still hear a parenthesis after an agent's name in Settings.** The buttons for the Settings sections
  are announced as, for example, "Antigravity (Farhelm) (3 matches)" while searching, or "Antigravity (Farhelm) (unsaved
  changes)". The words on screen don't have this. The plan left it out because it is outside your request. Execution
  searched the app and found no other message that does this to a built-in agent's name. I recommend rewording these the
  next time that part of Settings changes. It isn't worth a plan of its own. No TODO entry records it, so it needs one
  if you want it done.
- **No test would notice a change to the Templates editor's "(not supported)" after a permission or an effort level**,
  one of the marks you decided to keep. It is unchanged. Execution found the gap while checking the tests and left it,
  because it was there before and this plan doesn't touch that mark. I recommend leaving it, since a change there would
  only be a change of words.

## The PRs

- [#6069](https://github.com/scode/farhelm/pull/6069/changes): the whole change, with its tests, the updated reference
  pictures and the changelog entry. It also removes the TODO entry.

## Checks

Run now:

- The launcher's and the Templates editor's tests,
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^launcher::/) | test(/^templates::/)'`: 1110 of 1111 passed (run
  `9cebfc5d-0b9b-460a-8eef-8758c3f99fdf`). The one failure was a test that still expected the old words for a custom
  command's agent in the Templates editor. After correcting that test, all 371 Templates editor tests passed (the same
  command with `-E 'test(/^templates::/)'`, run `efb0347f-804f-4ce6-b968-6ee7f58f2fc4`). After the code review, all 71
  tests of the launcher's search passed (`-E 'test(launcher::search_view_tests)'`, run
  `80f152c8-093d-46ba-be15-3e9e087dbcd3`). Apart from one code comment, the app's code is the same in all three runs and
  in the PR.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py --update` (run
  `d4c31ec5-7053-4213-8f1a-274bfa56886c`): 21 scenes changed, each in light and dark. Each changed in one line of text
  only. Execution looked at that line in all 21 light pictures, and nothing wraps or is cut off. The dark ones changed
  in the same place. 19 show the note beside "Initial prompt", one the banner and one the Templates editor's mark. No
  picture shows a model row or the Command tab's mark. For the search results, a test checks that long model ids, the
  agent and "past launch" are drawn whole in a narrow window. For the model list and the Command tab's mark, tests check
  the words but nothing checks wrapping or cut-off text. The new words there are as long as the old ones.
- Eight deliberately broken versions. Seven each put one message's old words back, or an em dash in the banner, and the
  tests caught all seven. The eighth took the parentheses off the Templates editor's "(not supported)" after a
  permission or an effort level, and no test noticed (see the follow-ups).
- `cargo clippy` with warnings as errors, `cargo fmt --check`, the test sleep check, the changelog format check, the
  TODO list check and `python3 -B scripts/spec-for check`: no errors. The format, changelog and spec checks ran again on
  the version in the PR. The others ran before the last corrections to code comments and the changelog.

Reused: nothing.

Skipped: the supervisor, helm, end-to-end and installer tests, because only words the app draws changed and none of
those tests looks at them. The app's other tests weren't run, for the same reason.

## Review gate

- Code review (a fresh Opus reviewer at high effort): no problem with the code. It had two small findings, both fixed.
  The test for long model ids didn't check that the agent's name is drawn whole for a model from an earlier launch, and
  the changelog entry misdescribed the old Templates editor wording. The fixes weren't sent back to this reviewer. The
  spec-compliance reviewer read them.
- Spec-compliance review (one fresh reviewer, over the whole change): clean, and nothing needed your decision. The one
  rule whose text changed is an internal one about which agents a Command template offers. It quoted an older label for
  the Templates editor's mark and now quotes "not supported", as the plan said. The reviewer's notes led to small
  corrections to two code comments and the changelog entry's background text. They came after this review and weren't
  reviewed again, since they changed only comments and that background text.
- User-facing text review: clean, on the version in the PR.
