### What this was about

A refused New group lost the selection needed to try again. Disabled actions gave misleading advice, grips offered drags
with nowhere to drop, and a session opened from the switcher could stay offscreen. The stack addresses nine session-list
reports.

### Things you should know

- New group keeps marks through cancellation or failure and clears them on success. Restart and Replace explain which
  sessions need a resumed host or a different launch command. If a host becomes eligible again during a confirmation, it
  stays out of that operation. The explanation tells you to try again instead of claiming the host is still suspended.
- Pin in group moves a session to the top of its own group. A drag already underway keeps its grip so Escape still works
  if its last destination disappears.
- Title A–Z compares ASCII numbers by value. For example, repo-2 precedes repo-10. Equal numbers such as 02 and 2 let
  the rest of the title decide.
- Opening a session elsewhere brings its row or collapsed group header into view once, without moving focus or expanding
  the group. It waits for Hosts to close. A filter can still hide the row. A pointer holding the order steady or a
  focused YOLO question cancels the scroll. Hover cards explain failures and distinguish an out-of-date status from a
  stopped, suspended or deleting host.

### Open questions and possible follow-ups

I recommend stopping here for these nine findings. The same checks can explain disabled actions in several places, but
preserving the selection depends on when each operation succeeds. Moving, muting and pinning marked sessions still clear
the marks immediately. Keeping them for a second action is a separate choice, so I narrowed the existing feedback to
those cases. If you mark one running and one ended session, Restart/Replace disappears. You can unmark the running
session or restart the ended one individually. Hiding the action keeps the bar shorter but gives no clue why it
vanished. I recommend deciding whether to show it disabled with that explanation before scheduling another change. This
plan left availability alone because the choice needs a separate product decision.

The website guide still calls the grouped action **Pin to top**. The next docs refresh should use **Pin in group**.
Ordinary code plans leave the guide to that refresh.

### PRs

- [#7428](https://github.com/scode/farhelm/pull/7428/changes) keeps marks after refusal and explains skipped or
  unavailable actions.
- [#7434](https://github.com/scode/farhelm/pull/7434/changes) explains disabled controls and shows where pins and drags
  can go.
- [#7443](https://github.com/scode/farhelm/pull/7443/changes) sorts numbered titles, reveals opened sessions and adds
  failure details to hover cards.

### Checks run, reused and skipped

Recorded on Ubuntu 24.04 x86-64 with `python3 scripts/record-test-run.py --kind development`. Nextest ran four threads
without retries. Run IDs below.

- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^session_list::/)'` at 1f2d7a7f passed 1,061 of 1,062
  (ba877168-333b-47ae-961e-fb030b86b459). The test kept the pointer still through deletion and read the previous
  tooltip. A fresh hover tests what the control offers after deletion. The same command with
  `test(/a_stopped_host_keeps_replace_with_advice_until_deletion|a_question_narrows_and_closes_without_regaining_hosts/)`
  passed both cases at 69f47473 (0ff94171-76fd-4285-8590-4830dcfa93e3). The full list selection at 6cc6a715 passed all
  1,071 (5583e340-4ddf-4813-b9b1-f114cb674eb5).
- Expanded the GUI filter to `test(/^(session_list|session_pane)::/)` for opening sessions outside the list. All 1,596
  passed at 5e51fc0f (50d79191-0fbc-4f87-8367-8493c27fbdb5). After the resize fix and keyboard test, all 1,597 passed at
  d8e7c59c (b8e532ed-122d-4f2b-aabc-43b46aedbd39).
- `cargo nextest run --locked -p farhelm-helm --lib -E 'test(/^(aggregate::tests|sessions_tests)::/)'` at d8e7c59c
  passed all 21 aggregation tests, including numeric ties (6acef0e0-315a-4a35-91df-313a98ac3a12). The filter missed the
  session API, so I ran it with `test(/^sessions::tests::/)` as well. All 229 passed
  (6d711f39-e3bc-4c14-a2b7-be426a1af023).
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` at 661ea248 (419cbf33-1093-4ed8-b720-452439ed85a2) changed
  six Linux pictures. I checked each one. Only grips with nowhere to drop disappeared. All 892 pictures matched the
  updated references at d8e7c59c (458ae7df-c97d-4273-a6b1-c317412c1a2c).
- Formatting, the sleep check, instruction links, effort index, changelog, spec checks and
  `cargo clippy --locked --all-targets -p farhelm-gui -p farhelm-helm` passed. Spec checks reported 366 warnings. Clippy
  warnings were in untouched files. I skipped the full suite and platform builds because the changes concern shared list
  rendering, interactions and title comparison.
- After the wording review, the expanded GUI run at d0150936 passed all 1,597 again
  (593fa950-2abb-4f6d-aed1-02dbcc89f56b), including the held bell during deletion and open questions. I reused the helm
  and screenshot results at d8e7c59c because only spec summaries, the accessible name and its test changed. The hover
  text and pixels stayed the same.

### Review gate

A fresh reviewer checked each PR. I fixed a stale skip explanation after a host resumed, corrected comments, handled a
resize while Hosts covered the list and isolated keyboard activation from pointer behavior in a test.

Both reviewers checked the combined stack at d8e7c59c. The implementation complied. I corrected three summaries locally
to match the reviewed detail and tests for active drags, deletion taking priority and the advice to open Hosts after a
failed deletion. The user-facing text review prompted one correction. A screen reader now names the muted session before
explaining why it can't be unmuted. I kept the specified mixed-selection advice, pin help and deletion labels. I
verified the corrections locally through d0150936.

### Landing

Main had moved Home and End into the shared menu. I kept that navigation and the new explanation of why a session action
is unavailable. The group menu still checks the group separately. I also kept the other plan's changes to the list of
outstanding issues and the screenshots for chat permission requests.

If a session selected behind Hosts stops matching the filter, a sibling can still keep its collapsed group visible.
Review caught the list scrolling to that group on return. I fixed the scroll and added a test that the header still
marks the open session and the list stays put even if the session later matches again. I also corrected a chat test that
still expected the Latest button to disappear when scrolling back with no unread lines. The transcript changes on main
had made that expectation obsolete.

Both plans had full independent reviews after rebase. The session list and chat changes were also checked together
against main. Fresh reviewers checked the corrections across both plans and found no remaining issues. I rewrapped the
release notes for both plans. The landing edits introduced no new in-app wording, so the original wording reviews still
apply. I reused the GUI tests and screenshot checks after a change to how agents keep records. Both plan patches were
identical after rebasing.

The SSH worker was unavailable. I ran the following through `python3 scripts/record-test-run.py` on x86-64 Linux boats,
with four slots and no retries for nextest.

- `cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib` with
  `-E 'test(/^(aggregate|sessions|session_list|store|ui_channel)::/)'` passed 690 tests
  (956fb8c7-5983-4a33-b4d1-364a8b97cd0e) at 36875304. I reused this for title sorting because the later GUI and
  agent-record changes left the helm untouched.
- `cargo nextest run --locked -p farhelm-gui --lib` with
  `-E 'test(/^(session_list|session_pane|direct_agent|shortcuts|layers|prompt|components)::/)'` passed 3,414 of 3,415 at
  36875304 (607a6396-4c24-4246-9d0b-52fa2a7e2eaa). The test for returning to the fifth most recent chat still expected
  no Latest button after scrolling back. Running just that test reproduced the failure
  (c9e8ad8a-c18b-4141-a780-ea404a606b54). After correcting the expectation it passed alone
  (9d99df23-3f44-4383-a93b-ef29f5f4f30f). All 3,416 selected tests passed on the corrected stack at 17126314
  (af685b64-26a0-4f4f-a207-03905dd02280).
- `python3 scripts/check-gui-goldens.py --jobs 16` matched all 892 screenshots at 17126314
  (019ccb7f-6856-4ece-89c1-a3715cbefdf6).

`git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown, `scripts/check-test-sleeps.py`,
`scripts/check-agents-md.py`, `scripts/todo-picker.py check`, `releasing/check-changelog.py format` and
`scripts/spec-for check` passed. Two unrelated queued plans still cite an old heading. I skipped the full workspace and
on-demand CI because the risks here were list ordering, keyboard and pointer interaction, and chat layout.
