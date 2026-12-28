### What this was about

When an agent asked to stop another session, the approval card gave you no way to tell whether you would interrupt a
task or close a terminal running a build. The card now shows the target's status and open terminal tab count, even if
the session is filtered out of the sidebar. It marks last-known or unavailable information. When the displayed facts
change, all answers pause for another 700 milliseconds.

### Things you should know

If the card showed zero tabs when you approved, Farhelm checks again before stopping anything. It refuses if a tab is
open or it cannot verify that all tabs are closed. This also applies to a last-known zero and either Always allow
choice. A refusal can leave the permission you granted in place.

Approval still covers the session, including a replacement program. A positive count lets Stop close all tabs, even ones
opened later. An unavailable count gives no protection against closing tabs. A future request covered by a standing
grant has no card and no zero-tab check. The separate Restart dialog is unchanged.

### Open questions and possible follow-ups

No decision needed. The supervisor can report an empty list when it cannot read the launch directory. The existing Stop
check refuses to proceed if it cannot verify that zero. Changing the supervisor protocol was outside this plan.

### PRs

- [#7123 Show live status and tab count on agent Stop requests](https://github.com/scode/farhelm/pull/7123/changes)

### Checks run, reused and skipped

Two combined builds were interrupted before tests (5dc7e72b-0c29-4ea9-841c-08a133e3e68e and
83e6db2b-4b42-4190-81a1-a65c255ac796). Both ran
`env CARGO_BUILD_JOBS=2 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop approval status, zero-tab consent and dispatch' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto -p farhelm --lib --bins -E 'test(approvals::) | test(agent_requests::) | test(agent_instructions::) | test(stop_approval_follows) | test(session_list::status) | test(sounds::owner)'`.
I then ran each selection separately. No runtime skips.

- Protocol at f346fa96, 14 passed, 472 filtered (28aa9ea1-3e26-4d06-9f90-c34376b22ae2).
  `env CARGO_BUILD_JOBS=2 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop card wire compatibility' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-proto --lib -E 'test(approvals::)'`
- Helm at 9d9cada6, 231 passed, 2,667 filtered (293c7028-a5b0-418a-8b10-b4cda7a464df).
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop approval status, zero-tab consent and dispatch' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(approvals::) | test(agent_requests::) | test(stop_approval_follows)'`
- GUI at 66a191b7, 165 passed, 7,112 filtered (62758895-79d8-4ba8-a5a0-110a548a7aa2).
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop approval status, zero-tab consent and dispatch' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(approvals::) | test(session_list::status) | test(sounds::owner)'`
  The first run of this same command failed because a new test used the main window shortcut in a smaller test window
  (869f4154-fb60-4199-a22d-a5a0b10e9e4f). Using Tab passed alone (c09f6a83-6943-47f0-829d-840d1f78f7d4) using the same
  command with `-E 'test(stop_requires_the_rearmed_card_to_be_shown)'`, then in the selection
  (99c2aa06-453e-4239-960a-2cc27eee0ed1). A later run of the selection was interrupted before returning a result or
  recorder ID. The run listed here passed after retry.
- CLI at 66a191b7, 14 passed, 165 filtered (381d3811-8900-49a6-b392-6f5e479591aa).
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Stop approval status, zero-tab consent and dispatch' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm --bin farhelm -E 'test(agent_instructions::)'`
- The terminal-covered-link comparison showed the expected new rows in both themes
  (3cf13755-8076-47ee-88e2-650d24d0b5ce). Only those two pictures changed in the 826-picture update
  (0061e0bb-067b-46ee-a115-29e29f359aef). Inspected and published both. Both themes matched after the wording edits
  (f3c31fe9-be99-4b49-beac-222230a6a1f5). Both comparisons ran
  `env FARHELM_GOLDENS_DIR=<refs> python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens: terminal-covered-link' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16 --scene terminal-covered-link`.
  The full update used `--selection 'GPUI app goldens'` and replaced the scene selector with `--update`.
- Formatting, diff, instruction, TODO, changelog and delay checks passed. Spec checks reported 370 warnings and no
  errors. No new warnings on touched files. The earlier CLI run used the same command before wording edits
  (2720784b-6569-4c46-be28-65d941a601f9). The selected runs still cover the same code. Later edits were in other crates,
  test formatting or the screenshot manifest. I checked existing supervisor coverage for open, unverifiable and closed
  tabs by inspection. No supervisor changes.

### Review gate

The Opus review prompted matching the explanation to the heading for agents and shells and checking the two changed
pictures. Four reviewers checked the spec at f73c09a4. I corrected one comment locally. The wording review led to a
clearer explanation when zero tabs are open, simpler last-known labels and clearer agent instructions. I verified these
changes locally and checked that the delivered revision ac7c6062 matches the tested tree.
