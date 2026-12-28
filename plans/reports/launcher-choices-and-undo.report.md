### What this was about

A template could leave keyboard focus on the tab it hid. Pressing Enter could then start an unseen agent in YOLO mode.
As requested, Enter on the inactive Agent or Command tab now shows that tab first. Launch needs a fresh press after it
appears, even for a safe command. An already selected tab and the agent buttons keep their usual behavior.

### Things you should know

- Typing `farhelm` could select yesterday’s unrelated project solely because its agent name ended in “(Farhelm)”. In
  that contest, recent setups now outrank agents only when a usable setup matches elsewhere too. History stays in order
  and the first such setup is highlighted. A real folder match can still change the destination. Explicit searches such
  as `recent:` still work as before. Replace with… still holds the destination and refuses recent setups.
- The warning below the buttons in Replace with… now says it deletes this session and takes away its Restart action.
  Launch confirms deletion as part of replacing the session. The warning adds no separate confirmation. It no longer
  implies the conversation itself is lost. The warning stays even if you supply a conversation ID. As agreed, it appears
  only when nothing is running and ordinary Restart is available. If only Restart with… could reopen the chat, there’s
  no warning and you may need to find the ID yourself.
- When an agent change raises permissions, the warning offers Undo. It used to restore Grok or Antigravity (TUI) without
  an unanswered Restart setup question. The launcher now checks the setting again when that choice is visible, including
  when the old check was still pending. The check can take a moment. It restores neither an earlier launch press nor a
  settings write.
- Set up and launch enables automatic Restart setup for that agent on all hosts. Farhelm installs hooks where you start
  the agent so it can learn which conversation to reopen. Launch without skips setup this time. If Farhelm never learns
  the conversation ID, you may have to find it yourself. Don’t ask again hides the offer and hint until you turn them
  back on in Settings.
- Review found that you can change the Command agent again while Undo is available. Undo still restores the whole
  earlier form, including discarding later edits, but respects a later answer or cancellation. A template or recent
  setup can also bring a hidden choice back. Enter on a matching recent setup then waits for the check before launching.

### Open questions and possible follow-ups

One pre-existing issue merits a separate fix. If you switch agents while Restart setup is saving, the question
disappears. You can then dismiss the launcher or use Undo before the save finishes, and a failure may go unseen. This
plan preserves the existing save behavior because it covers unanswered questions. A follow-up should keep the result
visible until the save finishes.

No decision needed for this plan. The maintainer chose to keep the existing keyboard behavior for unavailable results,
so you may still need an arrow key to skip one.

### PRs

- [#7153](https://github.com/scode/farhelm/pull/7153/changes) Clarify what replacing a session deletes.
- [#7154](https://github.com/scode/farhelm/pull/7154/changes) Prefer genuine launcher matches.
- [#7155](https://github.com/scode/farhelm/pull/7155/changes) Require another press after Enter changes tabs.
- [#7156](https://github.com/scode/farhelm/pull/7156/changes) Recheck unanswered setup questions after Undo.

### Checks run, reused and skipped

- On Linux x86-64, the recorded `cargo nextest run --locked -p farhelm-gui --lib` selection for the launcher, tab strip
  and session-list replacement passed all 1,085 tests with four slots and no retries (run
  `2d26b12f-9910-4070-8532-b2b0df695226`). Two earlier test fixtures missed a scrolled control and answered requests out
  of order. The scrolling case failed in `8bf88bff-ac15-48af-b0c4-4a127eb97dfa` and passed in
  `79d67f8f-d5a4-4c3a-8d00-d07153b4515b`. The reply order case failed in `8c1e03e7-766c-4c49-a572-6d150c1c84ed` and
  passed in `7f7a6745-c841-4ec4-b9f5-b821be727b7f`. Both passed again in the combined run.
- The launcher sees the offer to resume but cannot see the original conversation ID. The test uses a stand-in ID and
  verifies both the warning and the ID sent with the replacement.
- Checked the diff, Rust and Markdown formatting, changelog fragments, spec structure and test delays. No spec errors,
  369 warnings. No earlier test pass substituted for the final run. Skipped broader platform and installer tests because
  the changes are confined to the launcher. No screenshot fixture covers the changed sentence.

### Review gate

Independent Opus High review covered each PR. The fixes above include the later Command edits, checks for hidden choices
and coverage for a delayed template preserving keyboard focus. The full spec review led to a narrower test of Undo after
a save and corrected dependency records for recent setups. Independent follow-up review verified both corrections. The
user-facing text review found no wording issues.
