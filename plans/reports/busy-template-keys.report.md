## What this was about

If you pressed Cmd+X on Mac or Ctrl+Shift+X on Linux while Farhelm was busy launching a session or changing a host, the
template shortcut silently failed. The name you typed and Enter could reach the open terminal and even approve an
agent's permission request. You chose to keep those keys inside the shortcut until Enter or Escape.

## Things you should know

Farhelm now says why the launch sequence is unavailable, including while it prepares a quick launch. It discards what
you type while that message is up. Enter or Escape dismisses it without launching anything, even if the first launch
finished while you typed. Wait for the operation to finish and start the shortcut again.

Clicking, switching windows or opening a dialog still ends keyboard capture. If a failed New form is the only thing
waiting, the shortcut still brings back that form with its draft.

## Open questions and possible follow-ups

None for this refusal. Handling unexpected keys after a shortcut starts successfully is a separate scheduled plan,
`invalid-template-keys`.

## PRs

- [#6924](https://github.com/scode/farhelm/pull/6924/changes) keeps refused template shortcuts out of the terminal.

## Checks run, reused and skipped

- The Linux test recorder ran `cargo nextest run --locked -p farhelm-gui --lib` with filters for templates, launcher
  entry, keyboard actions, focus and the shortcut bar. In `f41d7371-e07d-4c5c-b8eb-c3b0167958d1` one new test expected
  an earlier keystroke to be counted twice. With the count corrected, it passed alone in
  `e6355511-d982-455b-958c-c23eb263c5a8`. All 648 tests passed in `80588df7-43e1-4ba3-8925-b31a109dac74`.
- After the label change, all 128 affected tests passed in `edb2c47d-3c57-4715-8758-1626038810a1`. Reused the other
  results from `41b70d04` because only that label, its assertion and an archive link changed. The tests cover a focused
  terminal, holding Enter or Escape, a launch finishing mid-name and a host change with a waiting form.
- Rust formatting, test delay checks, agent instructions, spec checks (383 warnings, no errors) and `git diff --check`
  passed. Reused Markdown and changelog checks for unchanged specs and fragment.
- Skipped a live agent and the full suite. The simulated terminal records exactly which keys reached it. The worker ran
  Linux, so the Mac shortcut was not exercised on macOS.

## Review gate

Opus High caught the input count mistake and suggested sharing the existing wait message, clarifying the rules and
covering host changes. All addressed. Gemini 4 Neon High recommended naming the unavailable launch sequence in the
message. Applied and tested. Spec review deferred to landing (#6855).
