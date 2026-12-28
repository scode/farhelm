# Name every interrupted upload

## What this was about

When a batch of uploads was interrupted, the banner named three files and gave a count for the rest. You couldn't tell
which other files to check. Each banner now starts with the count and what Farhelm knows about delivery, then lists
every file in order, including repeated names.

## Things you should know

Files that were still queued were never sent. For uploads already in progress, check the destination before retrying.
Some, all or none may have arrived. Farhelm still reports those groups separately.

A long banner opens at the outcome. The notice area still takes at most half the window. You can scroll to the last file
and Dismiss without losing your place in the terminal. The inline messages are unchanged.

## Open questions and possible follow-ups

None.

## PRs

- [#7114](https://github.com/scode/farhelm/pull/7114/changes) Show every interrupted upload in the grouped banners.

## Checks run, reused and skipped

- The recorder ran
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(upload) | test(attachment) | test(interrupt) | test(banner) | test(notice)'`
  on x86_64 Linux with four slots and no retries. All 448 passed without runtime skips at `b55062b74c3a`
  (`7d3a9a02-1c80-44ab-aab7-7323c7de7916`). These cover grouping, escaping, accessible text, scrolling, focus and
  independent dismissal across a reset.
- An earlier run with `test(window_notice)` in place of `test(notice)` failed the new scrolling test
  (`1efdccf4-bd6c-4f74-9e33-77f1f5410e89`). I had required the entire wrapped line to fit in view at once. I corrected
  the test to check each end separately. Two attempts stopped during setup without a recorder ID. The exact test and
  then all 230 selected tests passed at `7f7ae832c4c5` (`393a3a80-3daf-4129-85d2-926ee82a2bc2` and
  `a61bf712-307f-4b4a-a88b-9a81257a67d2`).
- The recorder ran `python3 scripts/check-gui-goldens.py --jobs 16 --update` before and after code review
  (`678ccf50-17f4-4df8-bc3c-c8789096c27b` and `a33e054f-c6bd-45fe-96aa-a28042132d1a`). I checked all six changed
  pictures in both runs. Only the upload notices, restored stack and session recovery screens changed in light and dark
  mode. After wording review I reran the 448 tests (`e5c582a2-7395-4cbb-b7a8-8ce7068bc86a`, all passed without runtime
  skips) and the full render (`5c7f0dc1-1af4-4679-b8b2-ee9c6f2fbae2`) at `37568472ed7c`. I inspected both changed
  pictures. The last name wraps above Dismiss. Only the two picture hashes changed since, so those results still apply.
  All 826 Linux captures match the final reference list.
- `rustfmt --check`, `git diff --check`, `dprint check`, `python3 scripts/check-agents-md.py` and
  `python3 releasing/check-changelog.py format` passed. After an interrupted run,
  `python -B scripts/check-test-sleeps.py` found explanations for all 335 delays. `python3 -B scripts/spec-for check`
  reported 370 warnings and no errors.
- I skipped the full workspace suite because the change is confined to desktop notices. Upload transport and recovery
  are unchanged.

## Review outcome

Opus caught that an oversized banner opened on its last names, hiding the outcome. I fixed that, clarified uncertain
delivery and title punctuation, and checked focus after dismissal. Both spec reviewers found the whole stack clean at
`9b7260ad1622`. The wording reviewer pointed out that a banner for files still queued could appear alone without saying
why they weren't sent. I made both the singular and plural messages explicit and verified the corrections locally at
`18fea2602d67`. They changed no behavior or rule coverage.
