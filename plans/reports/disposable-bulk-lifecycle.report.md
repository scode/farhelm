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

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained no product code and no rules: changes to the
release test harness, review notes in the disposable environments effort brief, and two new TODO entries. The rebase had
one text conflict, in TODO.md, where main added an entry next to the one this plan removes; the landing kept both
changes. Apart from the landing's fixes below, this plan's changes are exactly as delivered.

A separate reviewer read main's new effort notes against this plan and found they agree with it. The notes say automatic
idle suspension must wait while a grouped Stop and suspend is still running. As its decisions say, this plan leaves that
to the idle-suspension work the report recommends next. The notes also ask for no new handling of sandboxes owned by
another helm, and this plan adds none.

#### The landing's spec review

It ran in full on the rebased stack, because main gained more than queue bookkeeping since the stack's base. The rules
split into three parts, each with its own reviewer, and those reviewers also checked what main gained against this plan.
A separate reviewer looked for interactions between this plan and what main gained that cause no text conflict, and
found none. Nothing needed the maintainer, and no rule was found violated: every rule the plan changes matches its
approved text. The review asked for the fixes below. One of them changes which rules a later change to the helm is
checked against, so a fresh reviewer checked the fixes afterwards, together with the helm code they newly tie to those
rules, and found nothing further to fix.

#### Fixes the landing made

- **Bulk question summaries.** Two rule summaries in the destructive consent rules said less than their own detail. One
  dropped the condition that bulk Stop and Delete do not ask when Skip session confirmations is on. The other said only
  for environment actions that an open bulk question can drop sessions but never add one, though that holds for every
  bulk question. Both summaries now match their detail, the tests and what the maintainer confirmed at planning (in
  #5827).
- **Linking the helm's grouped Stop to its rules.** Two session list rules say what the helm does in a grouped Stop and
  suspend: it runs the selected Stops one after another (R-YRP81), and a failed Stop leaves the rest to run (R-87FAP).
  The helm code that does this was not linked to those rules, so a later change to that code alone would not have been
  checked against them. It is now linked (in #5827).
- **Shared request file note.** A protocol rule still said the shared request file holds only launch requests. It now
  names the grouped Stop and suspend requests too (in #5819).
- **Test links.** Three of the plan's new tests now count as enforcing the rules they check: the marked controls
  following the host's state; a session that Stop and suspend is about to stop not counting, by itself, as activity that
  needs a question; and one grouped request per host (in #5827).

All of these change only rule text or routing metadata, not code or tests.

#### Left over

- **A launcher test fails on main, and not because of this plan.** An earlier plan (`disposable-visibility-and-vocab`)
  filed it under "Immediate" in TODO.md (`launcher::pending_tests::the_window_keeps_working_while_a_create_is_out`). It
  started failing with an earlier change that made Stop require the session's host to be registered
  ([#5797](https://github.com/scode/farhelm/pull/5797/changes)), which this plan did not touch. It was the only failure
  in the desktop app's full library suite here. The landing monitor left it to that existing entry because fixing it is
  outside this plan's changes.
- **Bulk Stop and suspend on an offline host.** On a single session, Stop and suspend is disabled while its host is
  offline. In the marked bar it stays offered, and the helm refuses it for that host with an error on its rows; nothing
  on that host is stopped or suspended. One of the landing's spec reviewers noted this and judged it consistent with how
  bulk plain Stop already behaves and with the plan's rules. The landing monitor left it as it is, because changing it
  would be a product choice beyond this plan's decisions.

#### Checks

Checks run now, on the stack rebased onto the latest main. These passed on the final revision, after the landing's
fixes:

- `python3 -B scripts/spec-for check` (0 errors)
- `cargo fmt --all -- --check`
- `dprint check` on the 16 added or changed Markdown files
- `python3 releasing/check-changelog.py format`
- `python3 -B scripts/todo-picker.py check`
- `python3 scripts/check-agents-md.py` (no errors; its one warning is about an archived triage record this plan does not
  touch)
- `python -B scripts/check-test-sleeps.py` (no unexplained delays)
- `git diff --check` on the stack's changes

On the rebased stack before the landing's fixes, which changed only rule text and routing metadata:

- On an arm64 Linux test machine,
  `cargo clippy -p farhelm-gui -p farhelm-helm -p farhelm-proto -p farhelm-desktop --all-targets -- -D warnings` passed
  (not run through the recorder).
- On the same machine, the whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, ran 4,559
  tests: 4,558 passed and 1 failed (`56d66127-6c4b-4881-93d4-b9cd35bec334`). The failure is the launcher test under
  "Left over", already filed in TODO.md. The executor's own run was filtered to the session list, session pane,
  operations and Settings, so this was the first run of the whole suite with this plan.
- On the same machine, the whole helm and protocol library suites,
  `cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib`, passed 2,650 tests
  (`3b01284c-7ebb-4dad-bd74-ada8cfaa6d0c`).
- On the landing machine, the full Linux GUI screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed
  (`f4a3d445-f5e6-460e-a55b-9c1326584aaf`).

After the merge, the landing confirmed that main matches the tested tree outside the plan queue's own files.

Reused: none of the executor's runs were needed, since the runs above cover the same suites in full.

Skipped: end-to-end and browser suites. The executor judged them unrelated to this change, and since main gained no code
and the rebase left the plan's changes as they were, nothing gives a new reason to run them. Live provider calls, which
cost money, were also skipped; the helm and desktop tests already use controlled replies to cover partial failures and
timeouts. On-demand CI was skipped because landing does not require it.
