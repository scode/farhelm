# Claude models in the session launcher

## What this was about

The only Claude suggestion was Fable 5. To use Opus or Sonnet you had to know what to type. The launcher and template
editor now offer Opus 5.6, Sonnet 5.6 and Fable 5.2 with all five effort levels. As requested, Fable 5 stays under Older
models and Haiku stays out. Leaving the model blank still lets Claude Code choose.

## Things you should know

With Claude selected, typing `opus` or `sonnet` in the Model field now picks the full 5.6 ID. Enter waits for the list
if necessary. Templates, saved launches and `--model` keep those words literal. A full listed ID alone selects Claude in
`farhelm agent` and `farhelm spawn`.

Launcher search could switch away from Claude if you had a custom agent with ID `opus`. Now a matching registration ID
wins only when no agent is selected. Once one is selected, use `harness:opus` to switch. This applies to all model
families. Display names remain searchable without getting the ID's priority.

Other built-in agents can refuse a saved template using one of the three new bare IDs. A provider prefix works where
supported. OpenCode supplies its own prefix and custom agents keep literal IDs. Claude Code before 2.1.354 may refuse
the 5.6 models, and before 2.1.321 it may refuse Fable 5.2. Farhelm does not check the installed version.

## Open questions and possible follow-ups

None.

## PRs

- [#5886](https://github.com/scode/farhelm/pull/5886/changes) offers the Claude models and resolves matching agent IDs
  in search.

## Checks run, reused and skipped

Three recorded `cargo nextest run` selections passed. All three records were available.

- Helm, protocol and GUI launch, model, catalog and template tests passed (1,232,
  `c789a72b-6d6f-4aa8-a0a0-1a0bb64b2f04`). Started on the working copy over `c7c7017f` (source fingerprint
  `b4ea77de49ae`). GUI tests were added during compilation and the run includes the new early Enter test. Reused for
  unchanged behavior only. Search and the revised catalog assertion were retested below.
  `-p farhelm-helm -p farhelm-proto -p farhelm-gui --lib -E 'test(launches::) | test(launcher::) | test(templates::) | test(catalog) | test(model)'`
- Structured launches, restart with resume and offline drift helpers passed (168,
  `0a6d7456-3d9d-4984-a447-c88bf691208f`). Working copy over `c7c7017f` (source fingerprint `97f1dee2f80b`). Reused for
  older IDs, dotted model versions and the Opus fallback notice. The search fix doesn't touch those paths.
  `-p farhelm --test e2e -E 'test(structured_launches::) | test(restart_with_resume::) | test(/^real_agent_capture::drift::/)'`
- Launcher search, Claude catalog and early Enter tests passed after the fix (42,
  `ccf64f67-d583-499d-ba7b-cc17c7e02f38`). Working copy over `b238bb36` (source fingerprint `0fd63b5b6e1c`). The final
  edits after `4b91af21` were spec and changelog text only.
  `-p farhelm-gui -p farhelm-helm --lib -E 'test(launcher::search_tests::) | test(claude_catalog_matches) | test(claude_family_words)'`
- Rust formatting, Markdown formatting on covered files, test delay, TODO, changelog and instruction checks passed. The
  instruction checker reported three unrelated heading warnings. The spec check passed with 378 warnings after
  shortening the Claude summary to fit the limit.
- Skipped paid vendor drift tests as requested. No live Claude launch was verified. Screenshot fixtures use fixed lists
  and no drawing code changed. The focused checks cover the affected paths, so no full battery ran.

## Review gate

Opus 5.6 High found no blocking defects. Its suggestions improved the test diagnostic and clarified search and release
wording. The three-part spec review caught the custom agent collision. A fresh delta review verified the fix at
`7306e7e9`. Gemini 4 Neon High found no wording issues.

### Landing

#### What else landed

This plan was the only one in its round. Since it branched, main gained only queue bookkeeping, so there was nothing on
main for it to interact with. The rebase applied without conflicts and left the plan's changes exactly as delivered.

#### The landing's spec review

It was skipped, as the landing rules allow when four things hold: the executor's final spec review of the whole change
was complete (it found one problem, a custom agent whose ID is `opus` taking over launcher search; the executor fixed it
and a fresh review of the fix found nothing more); this was the only plan in the round; main gained only queue
bookkeeping since the plan branched; and the rebase changed nothing in the plan's diff.

The landing monitor read the whole diff against the plan and found no defects. The launcher now lists Fable 5.2, Opus
5.6 and Sonnet 5.6 as current Claude models, each with all five effort levels, and moves Fable 5 to Older models.

#### Fixes the landing made

None.

#### Left for later

Nothing.

#### Checks

Checks run now, on the plan rebased onto the latest main, at 87fcd486. That is the code that landed.

- On an arm64 Linux test machine:
  - `cargo build --locked -p farhelm --bin farhelm` passed first. The helm's real SSH provisioning test installs that
    binary, and a library-only run does not rebuild it.
  - `cargo clippy --locked --workspace --all-targets -- -D warnings` and
    `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. The executor's report lists no clippy run. The
    first also compiles the end-to-end test helpers the plan changed.
  - The whole protocol, helm and desktop app library suites,
    `cargo nextest run --locked -p farhelm-proto -p farhelm-helm -p farhelm-gui --lib`: 7401 passed and 7 were skipped
    (run 3229fa55-86af-4036-8bdb-e6c7f38d49f4). They were run because the executor's broad desktop app selection came
    before its launcher search fix, and launcher search is shared by every launch. The 7 skipped tests are ignored by
    design: three run the screenshot comparison, which ran separately below, two write fixtures, and two are macOS-only
    provisioning cases. The run printed no runtime skip notice.
  - The executor's end-to-end selection for structured launches, restart with resume and the offline drift helpers,
    `cargo nextest run --locked -p farhelm --test e2e -E 'test(structured_launches::) | test(restart_with_resume::) | test(/^real_agent_capture::drift::/)'`,
    passed all 168 (run bcb2d3c5-ceed-412a-91ca-cf236c2f4802), with no runtime skip notice. It was run again because the
    executor's run came before its last changes.
- On the landing machine:
  - The full screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed (run
    8a4560c4-8730-45fb-b911-7ef3b29b9711). It was run because the launcher's screenshot scenes use `sonnet` as a model
    name, which the launcher now expands to the full Sonnet 5.6 ID.
  - `cargo fmt --all --check` and `python -B scripts/check-test-sleeps.py` with the isolated interpreter (319 delays,
    none without a reason) passed.
  - `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check` and
    `python3 -B scripts/spec-for check` (no errors) passed.
  - `dprint check` passed on the 5 changed Markdown files.

Reused: nothing. The executor's runs are listed in its report above.

Skipped:

- The rest of the workspace and end-to-end battery. The clippy build compiles every target, and the three library suites
  and the end-to-end selection above cover every module the plan changed.
- Paid live Claude launches. The plan's goal file skips them, and so did the executor.
- A macOS run. The change has no macOS-only code.
- On-demand CI. Landing does not require it.
