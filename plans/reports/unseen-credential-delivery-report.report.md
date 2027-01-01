# Show credential delivery warnings before closing Settings

## What this was about

You replace a token and switch sections while Farhelm sends it to the hosts that use it. The token saves, but one host
doesn't answer in time. Previously the unsaved dot disappeared and Settings could close without ever showing you which
host needed attention. The same thing happened if you chose **Save** when closing and a later custom agent save failed.

As agreed in the review of the credential save fixes, Settings now marks **Credentials** with an amber ! and points
there during Search without interrupting your typing. If you haven't seen the report yet, closing brings the list of
hosts with delivery warnings into view once. You can also click the marked row. Seeing the overview clears the mark. The
report stays in this Settings window until you replace that token without warnings, delete it, import a configuration or
another save reports delivery warnings.

## Things you should know

A failed custom agent save still comes first. Suppose you switch sections after that error, click **Close** and choose
**Discard**. Settings drops the listed drafts and stays open at the top of **Credentials** so you can see the report.
Fixing the draft and choosing **Save** on close also shows the report once the save succeeds.

If you start typing in Search while that save is running, Settings leaves your search and focus alone when it finishes.
It stays open and points to Credentials. Click **Close** again with no edits left and Settings shows the unseen report.
A glimpse between saves or behind a dialog doesn't count. Once you've seen the report, it won't hold up another
**Close**.

This changes what Settings shows. It doesn't retry delivery. To retry, replace the credential again or choose **Retry**
from the affected host's menu in **Hosts**.

## Open questions and possible follow-ups

Stop here for the Settings report. The two ways to miss it had the same cause, and the existing warning and close
controls cover both. The separate host retry guidance plan covers what to do at the host. Reassess after that work
before scheduling more under the user experience effort.

Two unrelated Claude Code screenshot references still say Claude (Farhelm) excludes the home folder and its parents.
[#7564](https://github.com/scode/farhelm/pull/7564/changes) removed that restriction and wording before this work. I
left those references for a separate refresh because this change affects neither that page's text nor its layout.

## PRs

- [#7568](https://github.com/scode/farhelm/pull/7568/changes) Show credential delivery warnings before Settings closes.

## Checks run, reused and skipped

- On Linux x86_64, `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^settings::/)'` passed 623 of 623,
  including the short-window Escape and covered report cases. No runtime skips. Run
  `fc24573b-7a53-43e2-94b8-706966fd334a`. An earlier build caught a missing test helper before any tests ran
  (`59048510-a5f3-4311-bea7-5b54d5ed28e4`). The next two runs passed 621 and 622 tests as coverage grew
  (d8c6a1b8-88cf-4b26-b71d-9277c7943092 and 0e44b8aa-6040-4fa8-8f11-c666b96451ae).
- `python3 scripts/check-gui-goldens.py --scene 'settings-*'` matched 120 of 122 images. Only the light and dark Claude
  Code images differed as described above. Run `6c44aea9-6974-452a-bd72-a150d5de365c`. The focused Credentials, Search
  and refused-close comparison
  (`--scene 'settings-credential*' --scene 'settings-search*' --scene settings-notifications-close-refused`) matched all
  14 in `4915a6f8-513b-4dc7-b4cc-9a60f3916b1b`.
- After shortening the notice, the same nextest command with `-E 'test(/^settings::credential_tests::/)'` passed all 59
  credential tests on the final tree (`0c8e3bc5`). No runtime skips. Run `52a55b4c-358f-48f7-8e40-00b11ba3e35f`.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `dprint check` on
  changed Markdown, `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check --warnings`,
  `python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format` passed. The spec checker
  reported 375 warnings, none on the changed rules.
- Reused screenshot results from `545dae58` because none of the reference scenes show an unseen report. I reused the
  full Settings suite and GUI Clippy from `3a50f3ff` (`80cf3d6c` has the same tree). Only one notice changed after that.
  Skipped unrelated workspace tests because only the Settings dialog changed. Credential storage and host delivery are
  unchanged.

## Review gate

Opus found that a close question could obscure a report and that the sidebar comment described only refusals. Both are
fixed. A new test covers Save and Discard while the question covers the report.

The whole change went through spec review, then a fresh delta review verified the corrections. A dialog opened from an
approval request can cover Settings too. The warning stays marked underneath it. The wording now accounts for a late
reply or a cleanup failure after a successful installation. A warning alone doesn't tell you whether the host received
the token.

Gemini 4 Neon at high effort suggested one wording change. I shortened the notice to “Credential saved. See Credentials
for hosts with delivery warnings.” I verified that correction locally against the reviewed rules. No behavior or rule
changed.

### Landing

This landed together with [#7569](https://github.com/scode/farhelm/pull/7569/changes), which explains **Retry** in Host
settings and the host's menu, and with the plan that lets an agent replace another session
([#7558](https://github.com/scode/farhelm/pull/7558/changes),
[#7560](https://github.com/scode/farhelm/pull/7560/changes),
[#7563](https://github.com/scode/farhelm/pull/7563/changes)). The report suggests reassessing the user experience effort
once the host guidance is done. It is now, so that reassessment can happen whenever you like.

The two credential plans agree on what to do. Settings keeps what happened during your save, and Host settings follows
the host. After a successful **Retry**, Host settings drops its warning while an open Settings window still shows the
report.

The two old Claude Code screenshots that the report left for later are up to date. The previous landing refreshed them
for the home folder wording, and the agent replace plan changed them again, for its new folder trust help.

The rebase needed no decisions. An independent reader checked the rebased change against the specs and went through the
orders in which a save, a failure, Search and closing can happen. Settings can't refuse to close for ever. I know of one
rare way left to miss the report, described below. The review before delivery covered the whole change, so one reader
was enough this time.

The reader noticed that this plan also fixes an item in the review queue: a failed custom agent save hiding the hosts
that missed a credential. I removed that item in #7568 so nobody plans it again. I changed none of this plan's code
during the landing.

One leftover: if you press **Close** and then Escape so quickly that Settings hasn't been redrawn in between, it can
close before the report appears. The host still has its amber dot and its warning in **Hosts** afterwards. The reader
comparing the three plans found this by reading the code, and nobody has seen it happen. The review queue already has
the same problem for a failed save (`trailing-fresh-escape-close-dismiss-settings.md`). Both need the same fix, a change
to when Settings counts something as seen, so I left them to be decided together.

These checks cover all three plans together, on Linux x86-64 with four test slots and no retries.

- All 17,579 tests of the workspace except the desktop wrapper passed (run `8b720672-0a62-49c2-a3ee-adb67955cf8f`). That
  was just before the last corrections, which changed only comments, spec text, review queue items that the credential
  plans fix and the ten screenshot references. One case skipped itself, because it needs zsh and the test machine has
  none.
- The screenshot comparison first failed on exactly the ten Settings pictures that the agent replace plan changed (run
  `ab9082d6-aefb-4518-9998-6573c667641d`). After the update, all 920 pictures match (run
  `1c3743a7-38a0-446f-9cab-54e46e379470`).
- Clippy passes on the combined code for every crate, the desktop wrapper included, with warnings as errors.

`cargo fmt --check`, the test delay check, the changelog format check, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` and `dprint check` on the changed
Markdown all passed.

I skipped sessions with real agents, which need your go-ahead. I didn't repeat the user-facing text review. The landing
changed no wording in the app, only what agents read from the command line in the agent replace plan.
