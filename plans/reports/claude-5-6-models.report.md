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
