### What this was about

When an agent refuses a message, Farhelm puts it back in the editor so you can resend it. Even if the message says
`/clear`, retrying it should send those words to the agent. If a file upload finished while you were composing text in
an agent chat, cancelling the edit could turn a returned `/clear` message into a command. Enter could then clear the
conversation and lose undelivered prompts from Up history.

### Things you should know

After cancellation, Enter sends the returned message with its file. Once you edit the first word and commit that edit,
Farhelm treats the result as newly typed text. A recognized slash command can then run. If the editor is recreated
during composition, it keeps the visible text and drops any command choice that no longer fits. Ctrl+C followed by Up
also recovers the visible text, including the unfinished part.

### Open questions and possible follow-ups

Review found a separate risk that predates this fix. If the input method cancels by sending an empty composition and you
then type a space after `/clear`, the editor can report that you replaced the entire message. Enter could then clear the
conversation. This came from reading the editor code. I haven’t reproduced it in a running app. I left it for separate
investigation because it can happen without an upload and involves how the editor reports the next edit, including
intentional replacements.

Strict Clippy stopped at an existing large enum variant in the protocol crate. I left that type alone because this fix
only changes how the editor saves drafts.

### PRs

- [#7280 — Preserve returned messages when uploads finish mid-edit](https://github.com/scode/farhelm/pull/7280/changes)

### Checks run, reused and skipped

Three tests reproduced the original bug at `81139de4` (66b97373-d0a3-4cff-8c2d-e19fe8fae7b3). A fourth caught the Ctrl+C
regression at `58535cb1` (cdc08d7b-1b58-4ffc-8622-320fe63d3e5e). All 1,802 selected Linux GUI tests passed at `7fed18df`
(fd2b7d96-3519-4cb4-bf45-5c77eeb886d5), including both voice recording checks. The recorder ran
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::tests::) | test(components::tests::) | test(terminal::set::tests::) | test(launcher::view_tests::)'`.
These tests exercise the editor’s input method handlers without a live operating system input method.

Formatting, test delay checks, changelog format, instruction checks and spec checks passed. The latter two reported two
unrelated citation warnings and 365 spec warnings. I checked the appended archive entry separately to preserve frozen
history. GUI-only Clippy with `--no-deps -- -W warnings` completed with warnings confined to unchanged files. I reused
the runtime and lint results because only the archived PR link changed after those checks. I skipped screenshot
comparisons because no drawing code changed.

### Review gate

Opus High caught the Ctrl+C regression and identified a missing cancellation case and two unnecessary draft copies on
caret movement. I fixed all three. Both parts of the whole-stack spec review were clean at `3aaaae65`, with the separate
input-method risk recorded above. I skipped the in-app wording review because no in-app text changed.

### Landing

If an agent returns a `/clear` message to you and a file upload finishes while you're composing text in it with an input
method, cancelling no longer turns the message into a command. Enter sends it as a message.

This landed in the same round as idle-chat-stop-reject-message and voice-upload-in-prompt-history. The recording plan
changed code right next to this one, and so did replace-readonly-prompt-box from last round. I combined them by hand.
While Replace makes the prompt box read-only, Enter still sends nothing, and text you were composing stays where it is.
Since the work began, main had also gained the eleven plans from the last two rounds. None of the others affects this
plan.

Two independent reviewers checked the whole change again because of that repair. Another reviewer compared it with the
other plans and everything main had gained, and found no conflict. None of them found anything that had to be fixed. I
made one code comment more exact.

The separate risk in the report still stands. An input method that cancels by sending empty text, followed by a space
after `/clear`, may still turn the message into a command, and Enter would then clear the conversation. This comes from
reading the code. Nobody has reproduced it. The executor left it because it can happen without an upload. I agree, and
nothing that landed since makes it more likely.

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

**Skipped.** I didn't try a real input method. The tests call the editor's input method functions directly, as the
report says. I ran nothing on a Mac because the change has no Mac-specific code. The cancellation test follows how input
methods cancel on Linux, so cancelling with a Mac input method is untested.
