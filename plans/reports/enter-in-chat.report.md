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

### Landing

This was the only plan in the round. Since it started, main gained changes to session recovery, cleanup and messages
across the app. The closest overlap was the explanation of reconnects in chat. The independent interaction review and my
check found no change to keyboard handling or how a request survives a reconnect.

Two reviewers covered the full spec review deferred at delivery. I fixed and verified the findings locally. The spoken
name now combines the agent's label and “(selected)” through the same formatter as other agent text. It still reads the
same. I clarified two summaries to match the detailed rules. Hiding or covering the whole permission bar clears the
choice. Scrolling a button out of view inside the bar keeps the choice but requires revealing it before answering. The
physical key check for plain letters and numbers doesn't apply to Enter.

I expanded the executor’s docs refresh note to point to both the shortcut table and the permission instructions in “Work
in a session”. Both still describe answering from an empty editor. The executor left those pages for the separate docs
pass.

- On the rebased change at `884556f64e`, all 1,911 selected Linux tests passed in run
  `36c33722-097a-4d46-b68b-a3d28a01828d`. I ran
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::|terminal::set::|permission|handoff|session_switch|shortcut|focus/)'`
  to check how answers interact with shortcuts, focus and session changes.
- After the spoken label fix, the same 1,911 tests passed at `34055123` in run `416ee60b-856a-4c4a-9e48-96601344184a`.
  Only Markdown changed after that run.
- `python3 -B scripts/spec-for check` found no errors and 370 warnings. `check-agents-md.py`,
  `check-changelog.py format`, `check-test-sleeps.py`, `rustfmt --check` on the changed Rust files, `git diff --check`
  and `dprint check` on eligible changed Markdown outside the archive passed.
- I relied on the executor's Linux screenshot review at `41a1f303` (run `f716e268-e2b5-4673-b906-1d0c5e215717`) for the
  four queued voice images. The rebase preserved the patch and main changed other scenes. I skipped live sessions and a
  separate Mac run because the tests supply the requests and exercise the shared keyboard handler. Landing introduced no
  new wording to review.
