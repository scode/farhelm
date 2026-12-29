## What this was about

In a built-in chat, you can send a voice recording and start editing an earlier prompt before the upload finishes.
Farhelm used to put the audio only in prompt history and delete the local copy. Quit could forget the link without
warning. Replacing the session could delete the host file too.

## Things you should know

The maintainer agreed with the
[council’s recommendation](https://github.com/scode/farhelm/blob/main/product-council/decisions/2026-12-28-voice-upload-in-prompt-history.md)
to keep the recording on its bar until it reaches the active draft or you discard it. The council was confident that
keeping the local copy was worth an extra Send. The bar explains why the recording is still there.

A history entry alone still triggers no Quit warning and does not override Skip session confirmations for Replace. After
Quit, Farhelm offers the saved recording again on the session’s bar or in a window notice. Once Replace removes the
original session, the notice offers to send the recording to the open session. That Send uploads the local audio, so it
works even if Replace deleted the old host file.

- If the original draft has moved into history, simply viewing it with Up leaves the recording on its bar. Send reuses
  the host file in the same session unless you added audio. Sending to another session uploads the local audio again.
- If you bring that draft back by editing it before upload finishes, the audio joins it. If you submit it first, the
  recording goes into the next draft. Neither case sends a prompt automatically.
- Your active draft can still receive a recording while you browse older prompts. Ordinary files still follow their
  draft into history.

## Open questions and possible follow-ups

The next docs refresh should update “Dictate a prompt” in “Work in a session” to cover a draft that moved to history,
even when Up displays it. The repository reserves guide edits for docs sessions.

## PRs

- Keep displaced recordings on the saved-recording bar [#7279](https://github.com/scode/farhelm/pull/7279/changes)

## Checks

- On the Linux worker, `python3 scripts/record-test-run.py` wrapped
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::tests::undelivered::|voice::tests::|voice_preserves_the_draft_set_aside_during_a_walk/)'`.
  Run `d185ad8b-409f-42b1-8230-fcd879f63d3d` exposed a test that counted a transcript entry in local history. The
  corrected test passed alone with `-E 'test(/a_late_recording_preserves_a_command_fill/)'` in
  `cf7b4b4f-5017-45fe-9c12-ccd535d53af8`. All 57 selected tests passed in `fc0a3844-61a9-4a1e-9107-5ddc8a3a73ea`. The
  test reopens the recording folder and checks the exact audio sent to a second session. It checks the conditions for
  skipping Quit and Replace confirmations without driving those dialogs.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` failed on the base and the change at the same existing
  warning about the size of `DirectAgentOutput` variants. Without treating warnings as errors, Clippy passed all GUI
  targets and reported no warnings on changed paths.
- `cargo fmt --check`, `python -B scripts/check-test-sleeps.py`, `python3 scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format` and `git diff --check <base> HEAD` passed. I ran `dprint check` on the
  changed Markdown, checking only the new archive entry because older entries have formatting differences.
- `python3 -B scripts/spec-for check` and `python3 scripts/check-agents-md.py` found no errors. Existing warnings
  include history wording, vendor references and two unrelated heading references.

I reused the 57-test run and Clippy from `8ff0d2ac` because only comments and the archive link changed afterward. I
skipped the full suite because the change is confined to desktop chat and saved recordings.

## Review gate

Opus high caught the history assertion and two obsolete comments. I fixed those and added a check for Replace. The
two-part spec review found no behavior issues. I corrected comments locally to explain why the session matters and which
drafts Quit and Replace check. The Gemini 4 Neon high wording review passed.
