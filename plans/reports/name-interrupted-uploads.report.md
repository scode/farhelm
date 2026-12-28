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

### Landing

The banner about an interrupted batch of uploads now names every file.

This landed together with four other plans. #7119 changes which chat message an upload belongs to. The banner still
names every interrupted file, whichever message it was for. Since this work was built, main had gained the ten plans of
the previous round (#7098, #7100, #7101, #7104, #7105, #7106, #7108, #7109, #7111 and #7113), seven earlier plans
(#7087, #7088, #7089, #7094, #7097, #7102 and #7103), an SSH test (#7095), the v0.48.2 release notes, a corrected Mac
test, changes to how plans are reviewed (#7115, #7138 and #7140), planning text and product council records. #7113 adds
a window notice of its own, and it appears in the new layout correctly. An independent reviewer compared the five plans
with each other and with what main had when this round started, and found no conflict in behavior. I checked my own
later fixes and what main gained after that (the finished release notes, #7138, #7140, planning and council text)
myself. That later text changes no app code. The only conflict was in the TODO list, where I removed only this plan's
entry and kept the others.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. Because it
changes a product-wide rule, two independent reviewers together read all of it again here. They found nothing to fix.

They noted two things that remain:

- An interruption can post two banners at once: one for files that may have arrived and one for files that were never
  sent. If the second is taller than the notice area, you see its start and have to scroll up to the first.
- If Farhelm itself loses its connection and reconnects while files are uploading in a session you aren't viewing, a
  notice about the lost connection follows the upload banner. The area then opens at the bottom, so with a long list you
  see the last names and have to scroll up for the count and whether the files were sent. The report's statement that a
  long banner opens at the outcome doesn't hold in this case.

I left both because every name can still be reached by scrolling and the plan asked only for the names. Neither has a
TODO entry, so they need one if you want them changed. I also left three older style warnings, described with the checks
below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the helm, the supervisor and the
protocol with all five plans in place. All 13,769 that ran passed (`569817f5-ce45-4e54-9caf-14f9905847ac`). After that I
only changed the missing-file reminder in #7119, its tests and some rule text. I ran the desktop interface's tests again
on the final code, and all 7,373 passed (`7c5cc59a-caaa-4e89-b871-8869d0c5f3e2`). The first run skipped 34 tests that
are marked to be run separately, mostly benchmarks and helpers that other tests start. Two of them need a real Mac.

All 196 tests of the command line tool passed (`cb102589-f115-4388-b067-4a72d013d2fc`). They ran before my fixes, which
don't touch that tool.

An earlier run of the unit tests had one failure (`d777f482-11e2-4445-909f-b31822784c86`): the older test that #7123's
taller Stop card affected. It's fixed in #7123.

I also ran the reminder's tests on an x86_64 Linux test machine. They passed on the final code, and four of the five new
tests failed with parts of the fix taken out, as they should (`8fbf51d0-77e4-4720-be38-dc56a80e461c`). The fifth failed
on the earlier mistake it guards against (`1dc2e627-4788-4ca8-b604-5e57999c9e51`). My first versions of these tests
failed on mistakes in their own setup (`bc4c6b76-b8d4-4201-b556-b2dd9a8acf5f`, `30357c7f-98a7-4dee-b5b5-ff8f987383c1`,
`8e8eeb9a-6003-4ee1-adbe-c43d5f4f4a51`, `bd17d0b8-b181-4a4f-bf4f-8d0cb7eff11b`, `5cb38ba1-3def-4e50-8df5-038e177a7fc0`,
`6d395bd2-7419-49e3-a140-33623225d727`, `ff8f0fca-6fa6-4a90-bd0e-553f5c5d9a0c`, `0fc56741-7c2c-482a-abb8-dbffec26a267`,
`14b3cab8-91bb-424b-bd02-7575ad99a312`, `0810969a-06dc-4081-9efd-b2056f81b58b`, `682d8dec-7b19-49b5-9ef4-ba6022111b0d`
and `e94d86e7-70a7-4a83-a1d0-348e93bb43bb`). I corrected them. The first of these runs also hit the Stop card failure
described above. Three more runs failed while I worked on the fix. In one, the test showed that an earlier version left
too little room (`c760452f-aba7-4b50-91ab-6a4d077f2a68`). One ran on a half-finished edit
(`63b53e10-d663-492f-9096-039bea88f90e`). In the third, the smallest window had so many notices that they don't fit even
with the list at one line, and the test now allows for that (`35de6226-cdb8-476d-952e-3e9a2a3daa09`).

The reference screenshots all match on the final code (`f8e11b1d-cabb-4cb1-b4aa-9589851cb35e`).

The Rust linter passed for the whole project, and again for the desktop interface on the final code. I allowed three
style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a roundabout error
check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are
unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the end-to-end and installer tests because the unit tests cover the changed parts with stand-ins for the
hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO, instruction
and test delay checks passed. After these runs I only reworded one code comment and one rule, and moved the five PRs
onto a newer main that had gained only planning and council text. The code is otherwise identical.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-supervisor -p farhelm-proto --lib
cargo nextest run --locked -p farhelm --bins --test spawn_cli
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(a_long_draft_and_reminder) | test(missing_file) | test(a_long_reminder) | test(the_note_and_a_long_refusal)
      | test(a_refused_drop_and_an_unsent)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
