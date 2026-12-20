### What this was about

Marking several sessions used to leave you with no way to suspend their environments together. Plain Stop skipped billed
sandbox sessions because stopping the programs alone could leave the sandbox running and billing. The marked bar and the
right-click menu for multiple marks now offer Stop and suspend, Suspend and Resume where they apply.

### Things you should know

- **Suspend affects the whole environment.** Even unmarked sessions freeze. As agreed, quiet hosts can suspend without a
  question, including hosts with unmarked idle sessions. If activity is possible or a row would be skipped, one question
  covers every included host. Skip session confirmations can suppress the tab warning alone. Resume runs immediately.
  Starting a stopped container cannot restore exited processes.
- **Stop and suspend stops only selected sessions.** Suspension then freezes unmarked sessions on that host too. If an
  unmarked session is running or its activity is uncertain, Farhelm asks first. An idle unmarked session can freeze
  without a question. Whenever a question opens, it lists the known unmarked sessions that will freeze. The helm checks
  all targets on each host before starting. One failed Stop leaves that environment running and potentially billing, but
  the remaining Stops still run. If all Stops succeed and cleanup or suspension fails, the row offers Suspend with a
  fresh activity check. Other hosts proceed independently. If the helm takes over 20 seconds, the desktop says the work
  may still be running. Check Hosts before assuming billing has stopped.
- **Consent follows the selection.** If a filter hides one promised Stop before you confirm, the whole affected host
  waits for another press. Otherwise a program you were told would stop could freeze instead. A busy sibling also holds
  back its host. Skipped rows stay marked and keep any earlier recovery offer. Admitted rows clear on completion, even
  on failure, unless you made a newer marking choice.

### Open questions and possible follow-ups

I recommend continuing with one focused plan for idle suspension of billed environments (Step 1c). A grouped Stop can
outlive the desktop's wait. The idle timer must account for work still running in the helm on both the single and
grouped paths. That coordination, the idle criteria and recording why suspension happened belong together and were
explicitly deferred. Once those land, check billing visibility, provider policies and both Stop paths together before
planning the recipe and host creation changes. If those checks hold, plan the next wave together as separate changes.
Leave recipe-dependent agent installation for later if its behavior is still undecided.

The two session guides still describe the old bar. Code plans leave guide edits to the docs refresh, so I left a note
covering the quiet-host exception and stopped containers.

### PRs

- [#5819](https://github.com/scode/farhelm/pull/5819/changes) lets the helm stop a group and suspend its host once.
- [#5824](https://github.com/scode/farhelm/pull/5824/changes) checks activity and handles consent and partial failures.
- [#5827](https://github.com/scode/farhelm/pull/5827/changes) connects both marked controls and updates Settings help.

### Checks run, reused and skipped

- Linux `cargo nextest run -p farhelm-proto -p farhelm-helm --lib` filtered to grouped Stop and Stop and suspend passed
  11 tests (`50d067a8-4393-4185-97f5-14acb4eee813`). An initial compile failed on a missing deserialization default
  (`ef197405-d583-4cbe-a270-7a7df4fea192`). Both decoder tests passed after the fix
  (`4975e31f-069b-4c54-bd9b-baed09054989`).
- Linux `cargo nextest run -p farhelm-gui --lib` filtered to session list, session pane, operations and Settings passed
  1,310 tests (`9e85c545-1bbe-40b5-b027-79c624383f95`). An earlier test expected a multi-selection menu with one row
  marked (`280023d8-50f1-47b2-92e2-86b17f284897`). It passed with two marks in isolation
  (`d9967e7b-b1af-42b6-bc2e-4583bfb27487`) and in the broader run.
- `python3 scripts/check-gui-goldens.py` passed before the Settings wording change
  (`d65e9ebb-8fae-487d-8a57-7cd4b5347b2c`). The full `--update` changed only the inspected dark and light Sessions
  settings pictures (`13f30da1-c0df-4310-ad6b-400ff74b370a`).
- No earlier runtime passes were needed for final coverage. The only change after the final runs at `d8ed2c6c` was
  recording those two pictures in the manifest. All 17 retained runs were discoverable, including both failures.
- Formatting, Clippy, spec, instruction, changelog and test-delay checks passed with existing documentation warnings.
  Skipped unrelated suites and live provider calls. The helm and desktop tests use controlled replies to exercise
  partial failures and timeouts without incurring charges.

### Review outcome

Opus 5.5 reviewed each PR. The first spec review led to local comment and summary corrections. The second and third
passed follow-up reviews after changes to consent accessibility, recovery messages and Settings help. The whole stack
passed a follow-up review after fixes to the timeout explanation and a race where an early suspension update could hide
a tab cleanup failure. Gemini 4 Neon raised 19 wording issues. I addressed them and verified the wording locally,
including distinguishing skipped Stop and suspend from a failed Stop.
