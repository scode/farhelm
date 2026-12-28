### What this was about

A user could press Launch in New or Clone while the host still looked connected and unknowingly wake a sandbox that had
just suspended. That starts billing again.

### Things you should know

If the host went to sleep unseen, the launcher keeps the draft and shows the host state beside the buttons. A fresh
press can wake it. Seeing the change while holding the mouse button is too late. A connected host or one already shown
asleep still takes one press.

Enter on a highlighted recent repository can fill the form even when it can't wake the host yet. If that setup targets a
different place from the form, the launcher checks the host the row offered. A managed checkout gets its new folder
after reconnection. A stale press can't launch later when a settings read finishes, and the launcher explains when it
cancels an earlier accepted launch. If the host falls asleep under a setup or YOLO question, answering the old question
cannot wake it. Review the current setup before pressing Launch again.

### Open questions and possible follow-ups

No decision needed. The phase stays readable even if the picker clips a long host name. Wider picker layout and
scrolling warnings were explicitly left for separate work. Hidden quick launches have no visible form and use the
consent given when the shortcut was set up. Restart with and Replace with already checked for an unseen wake. The
request explicitly preserved all three paths.

### The PRs

- [#7069](https://github.com/scode/farhelm/pull/7069/changes) requires a fresh press before an unseen host wake in New
  and Clone.

### Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::/)'`
  passed all 1,049 launcher tests on `2a2c7afe` (`ee45f63c-461a-467e-a8a0-67f68d4604c5`). They cover old buttons, held
  clicks, Enter, changed installations, pending setup, launch answers, recents, checkout allocation and real text
  widths.
- Three screenshot fixtures initially clicked before presentation (`8d0c73b3-1b54-44f4-b2b8-39523345d018`). After fixing
  them, their focused render and the full render passed. I inspected all eight changed pictures from the final recorded
  `scripts/check-gui-goldens.py --update` (`4a538287-268b-4711-8657-fa075dafe75b`). Only the host status changed in four
  scenes across both themes. After an interrupted comparison that produced no recorder ID, `--scene 'launcher-*'`
  matched the published references (`857b753c-ea0d-4dd7-8fe5-e0cc29838edd`).
- Reused the launcher tests and full render because only screenshot hashes changed afterward. Rust and Markdown
  formatting, instruction, test-delay, TODO and changelog checks passed. The spec checker reported 371 warnings and no
  errors. Skipped unrelated suites and live sandbox launches because the change is confined to desktop input and
  display, and the fake helm checks the commands without incurring charges.

### Review gate

Opus high caught the cancellation alert, missing setup-read coverage, misleading wording and the need to refresh
screenshots. All four were addressed. The whole-plan spec review led to a clarification about history folders, search
rule references and a comment correction. A delta review verified the corrections and identified two more scrolling
references, which I added and verified locally. I applied all four Gemini 4 Neon high wording fixes and verified the
labels, alerts and screenshots at the final revision.
