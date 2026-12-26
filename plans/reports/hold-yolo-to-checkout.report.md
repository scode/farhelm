## What this was about

A host that asks before launching in YOLO mode offers **Start, and don't ask again on this host**. While that question
was open, a reconnect could change the checkout folder even for the same repository and session name. The permanent
answer could then change the host preference and launch in the new folder. You chose to hold that answer to the same
folder as the two one-time answers.

## Things you should know

Farhelm checks the folder before saving and again before launching. If it has already changed, nothing is saved or
launched. If it changes during a successful save, Farhelm tells you the host will now start YOLO sessions without
asking, leaves the setting in place and stops the launch. Review the new folder before pressing Launch again.

You can edit or close the form while the first check waits for the folder. Once the save starts, the form stays open
until the reply. If another folder check is pending then, you can already see that the setting was saved. Only an answer
that actually wakes the host after the launcher said it would allocate a folder on wake can start in a different folder.
An independent reconnect doesn't get that exception.

## Open questions and possible follow-ups

No decision needed. At the next docs refresh, I'd update the YOLO confirmation section of Start a session to explain
when Farhelm checks the folder and when the host preference can survive a canceled launch. Guide changes belong to the
separate docs flow.

## PRs

- [#6930](https://github.com/scode/farhelm/pull/6930/changes) keeps permanent YOLO approval tied to the original
  checkout.

## Checks run, reused and skipped

All 999 launcher tests passed on Ubuntu x86-64 at 4164694f with
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::/)'` (run `c2545649-70ff-4e33-bd77-effd2da504b1`).
They cover changes before and during the save, the same folder on a new connection, wake, failed previews and saves,
focus, edits, templates and closing the form.

The first checkout, wake and YOLO selection at 7c5eb069 passed 156 of 161 (run `9463967d-83c7-4ea7-91c0-354440f2a7bf`).
Five new tests missed the launch history read when the form reopened. The first repair at 813b0772 introduced a new
checkout configuration revision too early and all five still failed (run `c9ffb559-a206-4ec8-95ff-5717edc0c2bf`). After
isolating that read from the revision change, the five passed at dc563345 (run `7f5c46f5-4f74-4fb2-9059-6dfb8bc045fe`)
and in the 996 launcher tests (run `dafb2f9d-bda3-48d3-8c19-1bb0ae1ed5d9`).

Focused tests passed for repeated choices at fc665525 (two cases, `938578ce-7320-4245-8453-d8dd03a3a6c8`), after a
refusal at 3fbbf975 (`f71be7a6-8a45-4e5b-8fc3-19c4bfc726c2`) and after automatic folder numbering at 4164694f
(`80997f73-d825-4763-b93f-60efa3419568`).

The focused runs used the same command with these `-E` filters in order.

- Initial selection `test(/^launcher::(checkout_tests|yolo_tests|wake_tests)::/)`
- Both five-case retries
  `test(/^launcher::(checkout_tests|yolo_tests)::(a_failed_preview_stops_the_permanent_answer_before_saving|closing_before_the_preview_cancels_stop_asking_silently|editing_before_the_preview_cancels_stop_asking|stop_asking_rechecks_the_folder_after_saving|stop_asking_refused_after_preview_keeps_the_question)$/)`
- Repeated choices `test(/^launcher::checkout_tests::choosing_yolo_again_/)`
- After refusal `test(=launcher::checkout_tests::choosing_yolo_again_keeps_the_saved_notice)`
- Automatic numbering `test(=launcher::checkout_tests::automatic_numbering_preserves_the_saved_notice)`

Formatting, changelog, instruction links, test delay rationales and spec structure passed. The spec checker reported 382
warnings, none about the rules changed here. No earlier test results were needed. The tests drive the real launcher with
a simulated host so they can hold replies at precise points. I didn't change a live host preference or start a real YOLO
session. I skipped unrelated suites and screenshot comparisons because the change is confined to launcher behavior and
no captured scene changes.

## Review gate

Opus High found that an edit could hide a successful save, a failed folder check could give a misleading reason and
template presses could be ignored before saving. I corrected those cases and added regression coverage.

The full spec review and follow-up reviews caught cases where choosing YOLO again without editing the form could dismiss
the question or hide the save and refusal, even after Farhelm automatically tried the next folder number. I fixed them
and verified the changes via delta review. The final review was clean. Gemini 4 Neon found no wording issues.
