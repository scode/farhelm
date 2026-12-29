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
