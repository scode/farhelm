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

### Landing

If your draft is in prompt history when a voice recording finishes uploading, Farhelm now keeps the recording on its bar
until you send it again or discard it. It no longer disappears into prompt history.

This landed in the same round as idle-chat-stop-reject-message and ime-cancel-upload-returned-clear. The last one
changes what happens to a draft when an upload finishes while you're composing text with an input method. A recording
kept on the bar never touches the draft, so the two don't affect each other. Since the work began, main had also gained
the eleven plans from the last two rounds. One of them, replace-readonly-prompt-box, also keeps recordings on the bar
while Replace is waiting, and it changed the same code and the same parts of the specification. I combined them by hand.
If both apply, the bar gives Replace as the reason.

Two independent reviewers checked the whole change again because of that repair. Another reviewer compared it with the
other plans and everything main had gained, and found no conflict. One asked for a change to the text on the bar. It
said "the draft moved to prompt history", which is wrong if you dictated into an empty prompt box, because then nothing
goes into history. It now says "Not sent to the agent because you switched to an earlier prompt." The first wording I
tried was "you moved on to another draft". A separate wording review found it unclear when the prompt box was empty, and
suggested the final text. I also corrected the description of a test helper, and checked both changes myself.

**A test I corrected.** One existing test still expected a recording to join an earlier draft while you view it with Up.
The plan changed that on purpose. The council expected it, but your review noted that your earlier choice didn't cover
merely viewing a draft, so the planner decided it. The recording stays on the bar and you press Send there. The
executor's selection of tests didn't include this one, so it only failed at landing. It now checks that the recording
stays on the bar, that the text and selection don't change, and that Down still brings your current draft back. Because
this changed what the test expects, a new reviewer checked it. The reviewer asked for two corrections, which I made and
checked myself. One was to the test's comments. The other was to an earlier release note, which still said that a
recording joins a recalled prompt.

One limit follows from the plan. If you go back to an older version of the app, it doesn't show a recording kept for
this reason. The recording stays on disk and appears again once you update. I left this alone because the plan chose it.

The report's suggestion to update "Dictate a prompt" in the user guide still stands. I left it because only
documentation sessions edit the guide.

**Run at landing.** I ran the tests and the lint on all three plans together, on Linux cloud machines because the test
worker couldn't be reached.

- In the desktop app's unit tests, 7,774 passed and one failed (`31a692d8-5d3f-4e4b-b35e-775be448e6d7`). Another 28
  aren't part of a normal run and were left out. The failure was the outdated test in voice-upload-in-prompt-history.
  After I corrected it, all 1,606 tests for chat, drafts and recordings passed (`37a7a721-4e87-4cbe-b0bc-a0ab7389b043`).
  Nothing outside that test changed between the two runs, and only comments in the test and one release note changed
  afterwards.
- In the supervisor's unit tests, 3,101 passed and one failed (`97daa12f-9781-4241-9aef-7f5e6178259c`), with 12 left out
  of a normal run. The one that failed creates a session in a GitHub checkout when the agent's terminal can't start. It
  is a known unreliable test that these plans don't touch, and it failed with exactly the message already on record. I
  ran it five more times on its own. It passed twice (`492b8b4d-bd7a-4c7f-85a3-4e9b54ab7101` and
  `4cb83d6f-7491-416c-8677-1ea738efc0f5`) and failed three times with the same message
  (`0b8ef1bf-4a39-43a4-8aea-c36448b8da2f`, `1239d1b9-99cc-49d6-92d3-deb58198f55f` and
  `ac017501-f002-41e7-abde-8b434fed1531`). The record shows it failing in 164 of 400 tries before these plans. Its fix
  is already on the to-do list. This ran before I corrected a comment in idle-chat-stop-reject-message, which can't
  change the result.
- All 97 end-to-end tests about chats and Stop passed (`96c5cbfb-dbf3-4e10-9c94-c715b9092db3`). They use a real helm and
  supervisor with stand-in agents. This ran before I corrected the test above.
- The full screenshot comparison matched (`3a47e3d6-6707-41f3-8e81-bdc53191b23c`). It ran before I changed the text on
  the recording bar in voice-upload-in-prompt-history. No screenshot shows that text.
- The lint passed for the desktop app, the supervisor and the `farhelm` command, and again for the desktop app after I
  corrected the test. I allowed three kinds of warning that main already had, because fixing them means changing code
  these plans don't touch.
- The specification, changelog, instruction, test delay, formatting and whitespace checks passed on the final version.
  The Markdown formatter complains only about older entries in the archive of triage outcomes, which must stay as they
  are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::|voice|drafts::/)'
cargo nextest run --locked -p farhelm-supervisor --lib
cargo nextest run --locked -p farhelm-supervisor --lib -E '<the unreliable checkout test>'
cargo nextest run --locked -p farhelm --test e2e -E 'test(/direct_agents/) | test(/stop/)'
python3 scripts/check-gui-goldens.py
cargo clippy --locked -p farhelm-gui -p farhelm-supervisor -p farhelm --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** Nothing. The executor's tests ran again as part of the desktop app's unit tests.

**Skipped.** I ran nothing on a Mac. This change is in the shared chat view and has no Mac-specific part.
