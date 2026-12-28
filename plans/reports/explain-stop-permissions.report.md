## What this was about

An agent could be told to reload a window it doesn’t have. And if you chose Always allow on a Stop showing zero tabs,
nothing explained that the permission could survive a refusal and let the next Stop close tabs.

## Things you should know

The refusal says nothing in that session stopped and asks you to check its tabs. The agent’s instructions tell it to ask
you before retrying because its session list doesn’t show tabs. An older supervisor can still send the old wording. The
advice can’t prevent a blind retry.

If the dialog shows zero tabs when you answer, Farhelm refuses that Stop if a tab opens before the check or it can’t
verify the count. Either permission, once saved, stays on. A new Stop it covers can close tabs without asking. Requests
already waiting still need an answer.

“Always allow on … only” lets agents manage sessions on the requesting host. “Always allow from …” also covers other
hosts and launch templates. You can turn these off in Host settings. Host changes, new sandboxes or containers and Codex
resumes with an active or uncertain goal still need approval. The broader permission doesn’t lift sandbox, container,
YOLO or wrapper restrictions. These permissions and Stop checks are unchanged.

In a short window, you can now page through the approval text from Copy ID. This works on all approval dialogs. If
scrolling hides a focused button, Enter or Space brings it back before you can press it.

## Open questions and possible follow-ups

The separate refusal when an ended agent has started again still mentions a “display”. I left that wording in the review
queue because this plan covers tab refusals.

## PRs

- [#7174](https://github.com/scode/farhelm/pull/7174/changes) explains Stop refusals and lasting session permissions.

## Checks

I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop guidance and host permissions' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor -p farhelm --lib --bin farhelm -E 'test(/^(approvals::|hosts::settings::|agent_instructions::)/) | test(/closing_a_gone_placeholder_needs_tab_consent_before_stop|launch_directory_recovery_moves_only_the_unknown_terminal/)'`
at `42729df4`. In `d9796704-2b45-4679-b3d0-805e615a7f23`, 280 of 281 passed. The recovery test expected “terminal tabs
open”, a phrase the first edit dropped. I restored it and ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop guidance and host permissions' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor -p farhelm --lib --bin farhelm -E 'test(/launch_directory_recovery_moves_only_the_unknown_terminal|closing_a_gone_placeholder_needs_tab_consent_before_stop|each_permissions_help_follows_its_switch|scroll_keys_reach_the_stop_grants_from_copy_id/)'`.
All four passed in `9fc2965b-1faa-44d6-8669-b5c8c63c6816`. I repeated the original selection at `093a6e53`. All 281
passed in `c5476adf-73d7-434a-8ec1-8b6eccbe4236`.

Rust and Markdown formatting, whitespace, TODO, agent instructions, test delays and changelog checks passed. The spec
checker reported 366 warnings and no errors. I skipped unrelated suites and screenshot captures because the saved scenes
don’t show these Stop choices or permission descriptions.

## Review gate

Opus caught the refusal mismatch and missing exceptions. Gemini reviewed the wording. I clarified who can act inside a
session’s sandbox or container and when the tab check applies. Spec review found the keyboard gap and the possibility of
pressing a hidden answer. After the full review, two rounds of spec review verified the subsequent changes. The final
round found no remaining issues.

### Landing

When Farhelm refuses a Stop because tabs are open or it can't tell, it now says that nothing in that session was stopped
and asks for its tabs to be checked. Each Always allow choice on a Stop request, and each permission in Host settings,
explains what it covers. No permission or safety check changed.

This was the only plan in the round. Main had gained the prompt editing work since it was based, and nothing in it
affects this change. Three independent reviewers checked the whole change again, because it rewords rules about
approvals and stopping sessions. None asked for a change. A fourth compared it with what main gained, found no conflict,
and found the screenshot problem below.

**One correction to the report.** It says no saved screenshot shows these Stop choices. One does, the terminal picture
where a request covers a link. Its two versions, light and dark, now say "10 more lines" below the visible text instead
of "8 more lines", because the explanation is longer. I looked at both and updated them. I also added the new keyboard
scrolling to the draft release note.

**The Permissions page has become long to read.** With everything off, the help under "Manage sessions on this host
without asking" is 13 lines at the usual dialog size, and the help under "Run farhelm commands without asking" is 11.
Most of it is the same list of exceptions, once under each switch. You have to scroll past the first to reach the
second. A Stop request that offers both Always allow choices does the same on a smaller scale. The same four sentences
about tabs follow each one. It is accurate, and it's what the plan asked for. A single shared list of exceptions would
be shorter, but then a screen reader wouldn't read the exceptions out with each switch unless that was handled
separately. I left it because that is a design choice. It has no TODO entry.

**A separate problem on main.** The tool that drives the app in automated tests refuses its own command for typing text
into a terminal. Pressing keys one at a time still works, which is how I took the pictures. Since #7101 merged about 14
hours earlier, an invisible layer that absorbs repeated clicks always lies over the terminal, and that command refuses
anything covered. I saw this while taking pictures for this landing. The end-to-end tests that use the command on a
terminal should fail for the same reason, but I didn't run them. Typing isn't affected for people using the app. I left
it because this plan didn't cause it. It has no TODO entry.

The executor's open point still stands. The refusal for an agent that has started again still mentions a "display". The
executor left it in the review queue because this plan covers only the refusals about tabs.

**Run at landing.** All 10,792 unit tests of the desktop app, the supervisor and the command line passed on a Linux
cloud machine, because the test worker couldn't be reached (`955d058a-f624-48d4-ba7d-79ae4ef2e2fc`). Another 31 are
marked to run only on request, so this run left them out. After I updated the two pictures, the full Linux screenshot
comparison matched (`8edb7481-5ccf-4555-b9ea-1fe1ad5993ef`). A lint of the whole project passed. I turned off three
style rules that earlier landings found main already breaks. The formatting, whitespace, specification, TODO, changelog,
instruction and test delay checks passed.

The unit tests and the lint ran before I updated the pictures and the release note, which they don't depend on.

**Skipped.** End-to-end and helm tests, because only wording and the approval dialog's keys changed. I ran nothing on a
Mac.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor -p farhelm --lib --bin farhelm
python3 scripts/check-gui-goldens.py --update
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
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
