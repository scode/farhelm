### What this was about

If a token didn't reach a host, you could open the credential, leave the replacement blank and click Save. The warning
disappeared even though nothing was sent. Even Back could clear it. And while Settings was saving changes before
closing, an editor could send its own save out of turn and leave you unaware of a missed delivery.

The maintainer adopted the council's two confident recommendations in the
[Settings review](../../product-council/decisions/2026-12-31-settings-save-and-warning-feedback-landed-review.md). Save
now stays disabled for an empty or whitespace-only token. If you type spaces and choose Save when closing, Settings
keeps the draft and says "a credential value is required".

### Things you should know

The banner and each host's error now name the credential. To try again, replace that token again or choose Retry from
the affected host's menu in the main window's Hosts panel. Retry reconnects the host. The warning in Settings reports
the last failed delivery, so a successful reconnect won't clear it there.

Within the same Settings window and configuration, Back, Cancel, adding a credential and successful edits or deletions
of other credentials leave the warning alone. Deleting the named credential or replacing it without reported failures
clears it. A replacement with missed hosts takes over the one report, even for another credential.

While Settings saves a page or saves before closing, you can still navigate and search. Save waits in the credential,
recipe and custom agent editors. The recipe leave question starts on Keep editing if Save is unavailable. You can still
discard the recipe until its own write starts. If that write succeeds the question goes away with the editor. Close
still waits for editor saves already underway. Add host's recipe editor works as before.

### Open questions and possible follow-ups

For the user experience effort I'd plan one small follow-up on retry guidance in Hosts. Someone starting there can miss
the advice in Settings. This plan covered only Settings. Its existing busy buttons and questions were enough to prevent
overlapping saves, so I wouldn't add another shared control.

Keep the separate queued case where a later custom agent failure can hide an earlier missed delivery during Close. It
can happen even with saves in order and needs a decision about showing both results. Another queued issue concerns
typing just before pressing Save in the credential or recipe editor. The editor can send the new text before you've seen
it on screen. This plan prevents a second save during another write. It leaves the separate question of which draft a
press should send to that review.

### PRs

- [#7530](https://github.com/scode/farhelm/pull/7530/changes) keeps named delivery warnings and prevents blank
  replacements.
- [#7535](https://github.com/scode/farhelm/pull/7535/changes) keeps editor saves in order while Settings saves.

### Checks run, reused and skipped

On Linux, all 778 selected Settings and Add host tests passed on `891a90db` with no runtime skips
(`cargo nextest run --locked -p farhelm-gui --lib -E 'test(settings::) | test(hosts::add::)'`, run
`0651aa53-09b6-4faf-ad17-14e60cdf3e8a`). Two earlier new tests failed on accessible label case and simulated reply
order. Both passed individually after fixture corrections and in that combined run. With the same nextest command and
narrower filters, the earlier observations were

- Editor save guards and Close waiting for earlier saves (`adaac8d9-750d-4abc-bde9-8c1b3ad1369f`, 5 of 6 passed). The
  corrected `recipe_save_and_leave_wait_for_a_page_save` passed alone in `8fca1516-0b2c-429b-b000-5ed7a3abd9a8`.
- Recipe leave during page and closing saves (`38d8fdfd-cf17-452e-bb43-fa7e78e41554`, 1 of 2 passed). The corrected
  `the_leave_question_goes_with_the_recipe_saved_by_close` passed alone in `a490a4c6-ef5d-4e6c-9151-f551a8ce4a57`.

GUI Clippy reported only existing warnings elsewhere. Formatting, test delay, instruction, TODO, changelog and spec
checks passed. The spec checker reported 373 warnings.

The final edits only clarified a summary and test comments, so the same runtime and lint results apply. Settings and
embedded recipe screenshot comparisons matched on `2706f8ec` (run `eabef667-507c-4855-a4f5-050977b63575`,
`python3 scripts/check-gui-goldens.py --jobs 16 --scene 'settings-*' --scene host-add-tensorlake-recipe-editor`). The
later leave question fix doesn't affect those scenes. Skipped unrelated suites because the changes are confined to the
desktop Settings flow and its shared recipe editor.

### Review gate

Opus High reviewed each PR. Corrections included keeping the leave question from outliving a saved recipe. Both parts of
the whole-stack spec review completed. I corrected and verified the summary and comments locally. Neon High suggested
capitalizing the validation error. I kept the exact lowercase wording required by the plan.

### Landing

This was the only plan in the round. While it was being built, main gained two code changes. One disables
Restart/Replace for marked sessions while every session that can start is already starting (#7529). The other makes the
launcher ask for a fresh press before a YOLO answer wakes a sleeping host (#7531). I read both against this plan, and so
did an independent reader. Neither affects it. Both change how sessions start, and this plan only changes what happens
inside Settings and the recipe editor it shares with Add host.

The rebase conflicted only in `TODO.md`, where this plan and main removed neighboring finished entries. I removed both.
The code, tests and specs match the delivery exactly.

Because of those changes on main, and because this plan edits rules about credentials, I had the whole rebased change
reviewed again for spec compliance by two independent readers. They found no bugs. The rule changes match what you
approved when the plan was written.

They did find one developer note about Settings that the plan had made untrue. It still said that the question you get
when leaving an edited recipe never comes up during a save and always offers Save. Now it can come up while Settings is
saving something else, with Save unavailable. I corrected the note in #7535. No code or rule changed, so I closed this
locally with the formatting and spec checks.

The landing adds no leftovers to the ones in the report above.

On Linux x86-64 I ran the desktop app's whole library suite on the rebased tree through the recorder, with
`cargo nextest run --locked -p farhelm-gui --lib`. All 8,450 selected tests passed with no runtime skips (run
`3db36e0e-22be-443e-ac23-f4630de31519`). The 28 tests left out are benchmarks and golden tools that only run when asked
for. That run came before I corrected the note, which changed no code.

`cargo fmt --all --check`, the test delay check, the changelog format check, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check` and `dprint check` on the changed Markdown all passed.

I reused the executor's Clippy result and screenshot comparison, since the rebase left the plan's code unchanged and
main's changes were in other parts of the app.
