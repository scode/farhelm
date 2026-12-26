## What this was about

An older launch template can still be useful even if Farhelm won't let you save its command again. Undo works by saving
the old copy. When that would fail, a single click on **Delete permanently** used to remove the template for good. You
chose to require confirmation in that case.

## Things you should know

The question shows the saved name even if you've typed a new one. It explains why there's no Undo and starts on
**Cancel**. Escape before confirming keeps the draft. Once you confirm, Escape doesn't stop the deletion. If the helm
refuses, the question stays open and shows the reason.

Deletion still acts on the latest copy under the name shown. If someone fixes it while the question is open, confirming
still deletes it permanently. Ordinary **Delete** still works immediately with about ten seconds to undo. Cancelling the
question leaves any earlier Undo on its original timer. A successful deletion ends that offer.

## Open questions and possible follow-ups

Making the earlier Undo easier to see and explaining when it ends belong to the separate plan for ordinary template
deletion.

## PRs

- [#6898](https://github.com/scode/farhelm/pull/6898/changes) asks before permanently deleting an older template.

## Checks run, reused and skipped

- Recorded `cargo nextest run --locked -p farhelm-gui -E 'test(templates::)'` on Ubuntu x86-64. One of 489 tests
  initially expected focus to return to Cancel even after Escape during a pending request
  (5e19631d-ad67-4c57-8c50-b373142c99f8). That keypress deliberately prevents a later refusal from moving focus. The
  corrected test and a new test simulating Mac clicks passed (f4a92699-1e8a-4e11-a9e4-ab63f2890841). All 490 then passed
  (4dd4e54e-c0a0-4f1b-86bc-c584bba2e112). After two refusal messages changed, all 38 tests in `templates::leave_tests::`
  passed (f38e17e6-fde2-4c00-bdd5-00570034dc45). Reused the remaining coverage at 99566ebf because only those messages
  and the archive link changed.
- Rust and Markdown formatting, test delay checks, changelog format, instruction links and spec structure passed. The
  spec checker reported 386 warnings on unchanged rules. No native Mac run on the Linux worker. Skipped screenshots
  because no existing scene shows this question and the shared prompt layout didn't change.

## Review

Spec review deferred to landing (#6855). Opus High caught focus loss after Mac clicks, unclear advice during another
write and missing keyboard references. I addressed these and verified the corrections. Neon High identified two refusal
messages that now tell you to choose Cancel before checking the template again.
