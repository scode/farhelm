### What this was about

Stop could end an agent's work or a shell's background jobs without asking if there were no extra terminal tabs.

### Things you should know

Stop and Stop and suspend now ask once for the selection if an agent is working, a shell may still be running, or tabs
would close. An idle agent without tabs still stops immediately. Farhelm treats a shell with unknown status as
potentially running because it has no evidence the shell exited.

Confirming one working agent doesn't authorize stopping another shown as idle. If that second agent starts working after
the confirmation, its supervisor refuses the Stop and the row shows why. Other Stops continue. Stop and suspend leaves
that host running if a Stop fails. Other hosts proceed independently. Try again to see the current warning. Even if you
agreed to suspend other work on the same machine, that alone doesn't authorize ending the agent's work.

Skip session confirmations lets Stop end work even if it started after the click. Warnings about suspending possible
work or skipping sessions still apply. Supervisors need the updated protocol to enforce this check. Existing API callers
that omit the new option keep their previous behavior.

### Open questions and possible follow-ups

None.

### PRs

- [#7030](https://github.com/scode/farhelm/pull/7030/changes) Ask before stopping work and recheck on the host.

### Checks run, reused and skipped

The first 243 backend tests passed (`34096dc8-7cde-446c-be05-7cb543480ad2`). After review, all 245 passed at `200df59d`
(`6432a080-cf2a-4ee4-a2f5-acf3b27da78d`), including work the supervisor hadn't yet reported to the desktop.

The first desktop run had one failure in 2,097 tests (`8fa36212-2f03-4d4a-93ab-7d1ba3d5cebc`). In isolation the next
switch didn't send a save after a warning appeared (`2eb51d1b-810e-488a-8c46-2bbabb780b9b`). Shortening the help
restored room for the switch. The isolated case passed (`2da53297-7e12-47e1-9b4a-6b39c3339932`), then all 2,097 passed
at `bf622723` (`285006f9-9f9c-41cb-8518-a0b966b72dab`). The desktop smoke test passed 48 steps including the working
agent without tabs (`fcf957b2-52be-4c4b-a5f5-6baf2e19a0d7`). The headless Linux desktop couldn't own the clipboard, so
the harness skipped paste.

I inspected the ten changed Stop and Settings screenshots in both themes and updated their references. The other 812
were unchanged (`04e7d347-d6d6-433c-8cb3-84a6de3e82be`).

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop guards and wire compatibility' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm -p farhelm-proto --lib -E 'test(/stop|restart.*work|protocol_version|session_requests::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop guards and wire compatibility' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm -p farhelm-proto --lib -E 'test(/stop|bulk_replace_finishes|restart.*work|protocol_version|session_requests::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'desktop Stop and Stop and suspend' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(session_list|session_pane|settings|launcher::(pending_tests|replace_with_tests|restart_with_tests))::/)'
RUST_BACKTRACE=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Settings concurrent save' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^settings::tests::a_press_during_another_settings_save_says_why_it_sent_nothing$/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Settings concurrent save' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^settings::tests::a_press_during_another_settings_save_says_why_it_sent_nothing$/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'desktop Stop and Stop and suspend' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(session_list|session_pane|settings|launcher::(pending_tests|replace_with_tests|restart_with_tests))::/)'
python3 scripts/record-test-run.py --kind development --selection 'GPUI app end-to-end smoke' --concurrency 'one app run, steps in order' --termination-grace 30 -- python3 -B scripts/gui-e2e-smoke.py
python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16 --update
```

Formatting, GUI lint, smoke inventory, test delays, instructions and changelog checks passed. The spec check reported
374 warnings and no errors. The final screenshot references and archive link leave the tested code unchanged. I skipped
live agents and unrelated suites because the fixtures exercise the status transitions and the actual desktop and
supervisor paths.

### Review gate

Opus High identified the smoke test's timing assumption, missing screenshots, shell wording and gaps in host coverage. I
addressed those and kept the host refusal when work starts after the click. A suspension warning cannot authorize
stopping new work. I applied Gemini 4 Neon High's wording feedback and shortened the Settings explanation after the
layout failure. Spec review deferred to landing (#6855).

### Landing

Stop now asks before ending work even without extra tabs. Protocol 128 lets the supervisor refuse a Stop if an idle
agent began working after the click and the user hadn't authorized stopping that work.

This was the only plan in the round. Main gained only plan records since delivery. The independent interaction review
found no conflicts. Five reviewers covered the full spec review deferred at delivery. I closed the corrections locally
because they changed no behavior or test expectations. I clarified how confirmation applies to each selected row,
removed a misleading test failure message, linked existing tests and corrected the spec summary's size allowance
explanation.

One follow-up emerged at landing. The Settings and Stop, restart and resume guides still describe Skip session
confirmations on Stop as covering only tabs. The next docs refresh should explain that it also covers working agents and
live shells. Warnings about possible activity during suspension and skipped sessions still apply. Code PRs leave those
pages to the docs workflow.

All 516 selected tests passed on the rebased code at `080a692b` (run `c23c39c7-8252-4632-be60-41ec64e6eb99`). All ten
smoke inventory tests passed. Formatting, whitespace, instructions, changelog and test delay checks passed. The final
spec check at `e55e7c9f` reported 374 warnings and no errors.

```sh
python3 scripts/record-test-run.py --kind development --runner nextest <selection-and-concurrency> -- \
  cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm -p farhelm-proto -p farhelm-gui --lib \
  -E <Stop-filter>
python3 -B scripts/test-gui-e2e-smoke.py
python3 -B scripts/spec-for check
python3 scripts/check-agents-md.py
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
git diff --check HEAD^ HEAD
dprint check <changed-Markdown-except-archive>
rustfmt --edition 2024 --config skip_children=true --check <changed-Rust-files>
```

I reused the 48-step smoke run and screenshot comparison reported above for the delivered UI at `06c7d29a`. The rebase
and landing corrections left that UI unchanged. Clipboard paste remains unverified on headless Linux. I skipped live
agents and the full suite because the selected tests cover the work transitions, confirmations and protocol checks
directly.
