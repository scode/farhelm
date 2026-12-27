### What this was about

Someone could send “use the other folder” and press Enter again while the message was still queued. After 400 ms that
second press could grant the very permission they were questioning. You chose to keep typing and Enter in chat separate
from permission decisions.

### Things you should know

In Antigravity (Farhelm) and Codex (Farhelm), Enter in chat never answers. Tab reaches the first answer without
selecting it. Use Up to select that first answer or Down to select the next, then Enter to confirm. A screen reader gets
the selection in the button name. Leaving the button, changing the draft, sending, losing sight of the request,
reconnecting or getting a different question clears the selection. That includes an upload finishing or a refused
message returning while the button still has focus.

The 400 ms pause still applies. Space activates a focused button directly. The answer letters and numbers work in the
answers, and Option or Alt plus a number still works from chat.

### Open questions and possible follow-ups

No decision needed. The website shortcut table still describes the empty editor as a way to answer. I left a pointer for
the next docs refresh because code plans leave those pages to that separate pass.

### PRs

- [#7023](https://github.com/scode/farhelm/pull/7023/changes) keeps Enter in chat from granting permission.

### Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui --lib` filtered to chat and permissions passed 1,199 tests at
  `13fa64bc` (run `98731c16-4929-4d71-abe5-45ad09145112`). After review I included session switches and focus handoffs.
  All 1,883 selected tests passed at `92308351` (run `0336a1e9-35b5-4831-8a09-792b8255f518`). This covers delayed Enter,
  Tab alone, explicit choices, repeats, reconnects and draft changes. The final edit only added the PR link, so that
  evidence still applies.
- The full Linux `check-gui-goldens.py --update` run at `41a1f303` covered 822 pictures (run
  `f716e268-e2b5-4673-b906-1d0c5e215717`). I inspected and published the four intended changes. The queued voice message
  now shows neutral answers and the chat shortcuts in both sizes and themes. The first transfer stopped before testing.
  No rendering code changed after the successful run.
- Spec checks found no errors and 376 warnings. Instruction links, changelog, Rust formatting, test delays and changed
  Markdown passed their checks. I checked the new archive entry separately to leave older formatting alone. I skipped
  unrelated suites, live agents and separate macOS validation because the change uses shared GUI key handling and the
  tests supply the agent requests.

### Review gate

Spec review deferred to landing (#6855). Opus High found stale session tests and screenshot expectations, a gap when
text returned to the draft, and a selection visible only by color. I addressed those and the smaller corrections. Gemini
4 Neon High reviewed the shortcut hints and spoken selection across the final change and found no wording issues.
