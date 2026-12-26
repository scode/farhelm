## What this was about

Claude Code 2.1.358 silently used only the last `--settings` in the live check during planning. In one order Claude read
a file the user's deny rule should have protected. In the other, Farhelm lost the conversation it needed for Restart.

You chose to keep the user's settings. When a custom command declared as Claude or an older saved Claude session already
passes the flag where Farhelm can see it, Farhelm leaves out its tracking hooks. The command still runs. A session
notification explains why Restart can't resume that conversation and how to use Claude's own settings files to get
tracking back.

## Things you should know

- The check covers start and resume commands using `{farhelm_args}`. It sees literal `--settings` and `--settings=…`
  before the first bare `--`. In a saved agent launch it skips the separate wrapper prefix first. New Claude Custom
  permission flags still refuse the option. Plain Restart and Replace, `farhelm agent clone` and
  `farhelm spawn --inherit-agent` keep older settings. Running sessions and the oldest sessions saved before Farhelm
  distinguished launch types are unchanged.
- **A custom command can still lose deny rules.** In `env -- claude --settings strict.json {farhelm_args}`, the first
  `--` ends inspection. Farhelm can add its flag last and Claude can ignore `strict.json`. Variables and wrapper scripts
  can hide the flag too. Reversing the order can cost conversation tracking instead. Use Claude's settings files if you
  need both.
- Farhelm gives the skip notice even if you didn't supply a resume command. It suppresses it when tracking is disabled
  or the launch already has a saved conversation. If Farhelm expects a report and gets none, the Claude warning now
  mentions both the placeholder and the flag.
- The Command tab and template editor explain the risk when you select Claude. Farhelm still uses your “Runs in YOLO
  mode” answer to label the session. I updated the existing unreleased changelog fragment. You requested no separate
  release note.

## Open questions and possible follow-ups

- Detecting flags inside wrappers or beyond the first delimiter would require interpreting arbitrary commands. The
  agreed check deliberately stops there. I recommend keeping that limit and using Claude's settings files.
- The next docs refresh should qualify the hook guide's promise that the placeholder gets hooks and the agents
  overview's statement that Farhelm never inspects commands. Code plans leave those pages to docs work. I updated the
  mapping in `website/CONTRACT.md` and the guidance in `website/docs-notes.d/claude-settings-flag-refused.md`.

## The PRs

- [#6761](https://github.com/scode/farhelm/pull/6761/changes) preserves visible Claude settings and explains the loss of
  tracking.
- [#6764](https://github.com/scode/farhelm/pull/6764/changes) warns about the clash in the session launcher and template
  editor.

## Checks run, reused and skipped

Both selections ran on x86_64 Ubuntu 24.04 through
`python3 scripts/record-test-run.py --runner nextest --kind development` with four slots and zero retries. The final
working copy `701f39b8` matches the stack tip `b8542180` byte for byte. No runtime skips reported.

- `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/claude|hook|farhelm_args|settings|service::notifications::|agent_kind::|wrapper/)'`
  covered launch, wrapper, restart and notice behavior. All 291 passed before review fixes at `968e952e`
  (283c760f-efe9-436d-bab8-96333eefc847), at `f3454b31` (5cd9b603-5fac-406d-94cd-85d2c56646c2) and after the wording
  changes (a2594fae-fb69-4a08-aaab-542e5aa9db50).
- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/harness::|launcher::|templates::|command_hint|settings_flag/)'`
  covered both editors, agent changes and accessible labels. All 1,389 passed at `3cef6513`
  (a9461438-d06c-45db-9f8f-30ef788bde94) and after the wording changes (4025d150-3244-4aff-ba5f-da9e15fa53b9).
- Rustfmt, dprint on affected Markdown, spec checks and the test-delay check passed. The spec checker reported the same
  379 warnings as the base. Reused
  `cargo clippy --locked -p farhelm-supervisor -p farhelm-gui --all-targets -- -D warnings`, changelog format and
  instruction checks from `a1686cc6` (11 existing instruction warnings). Only summary prose, displayed strings and
  matching test strings changed afterwards.
- Skipped the full suite and screenshot comparisons. The affected decisions and both editors have targeted coverage and
  no golden scene identified renders the Claude command hint. The plan already verified both flag orders live, so I
  didn't run more Claude sessions for that check.

## Review gate

Opus High reviewed each PR. I added stored resume coverage and clarified guidance and the wrapper limitation. The first
PR's spec review led to a local correction about wrapper prefixes. The second reviewed clean at `a1686cc6`. The whole
stack was reviewed there, then corrected locally to make two summaries require the same Claude advice as their detailed
rules. Gemini 4 Neon High reviewed all in-app wording. I clarified the editor hint and both Claude notices, keeping
other agents' messages unchanged. No new rules came into scope.
