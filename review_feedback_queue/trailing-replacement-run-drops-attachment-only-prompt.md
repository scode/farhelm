# Replacement run silently drops attachment-only prompts or shows a blank unsent warning

Reviewed commit: 08eca3bd564a3171fe29d6ccd6769a0d15f648bb

## TLDR

If you submit a file-only prompt (no text) and the agent restarts into a replacement run before it goes out, Farhelm
either drops it silently with no warning (when the resumed conversation's last prompt was also file-only) or shows a
warning ending in a blank colon without naming the attachments (borderline `high`/`other`).

## Details

Bucket: `high`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Partial coverage: `review_feedback_queue/trailing-direct-agent-composer-attachments-and-refusals.md` (`g20/l3`),
`review_feedback_queue/trailing-blank-send-notes.md`, and unlanded `plans/queue/direct-agent-surface-and-composer.md` PR
06 & PR 08 cover reconnect put-back, `Sending`, `Unsent::Named`/`Dropped`, and `last_prompt()` text-only matching, but
predate commit `08eca3bd`'s `bind_run()` and `Unsent::Replaced` path recorded here.

### Attachment-only prompts silently vanish on replacement runs when a prior attachment-only prompt matches, or render a blank dangling Unsent::Replaced note

Reviewer record `queued-prompts/f4` (finding, log line 13); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:1449`.

Reviewed commit: 08eca3bd564a3171fe29d6ccd6769a0d15f648bb, 7ca575b0f704167b1767b12aaa90bb2aea24dbe8 Suggested bucket:
other (could be `high` for the silent replacement-run drop when a cut-off attachment-only prompt matches an earlier
attachment-only prompt, since the user receives no warning that their prompt never went; `other` overall because
`perm-ui-input/f1` already covers the root `reached_the_supervisor("")` match bug and reconnect put-back chip loss,
while the blank-label `Unsent::Replaced("")` formatting is minor) Confidence: confirmed proposed_drop: none
possible_cover: perm-ui-input/f1 covers `reached_the_supervisor(&sending.text)` matching `""` against any prior
attachment-only prompt and reconnect put-back losing chips; this finding records the concrete `08eca3bd` (`bind_run` /
`Unsent::Replaced`) and `7ca575b0` (`prompt_warnings`) consequences for attachment-only prompts Caveats:
`DirectAgentView::escape` (`6afce24c`) discarding a queued attachment-only prompt is consistent with `R-ATSYP` (it
discards queued text prompts too) and is not part of this defect. TLDR: If you submit a file-attachment-only prompt (no
text, allowed by R-P8XKC) and the agent restarts into a replacement run before it goes out, Farhelm either drops it with
no warning at all (if the resumed conversation's last prompt or another held prompt was also attachment-only) or shows a
truncated warning ending in a blank colon ("The agent restarted, so this wasn't sent to the new run: ") that does not
name the dropped attachments. Details: Under `R-P8XKC`, `DirectAgentView::send_prompt`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:1821-1824`) allows submitting an attachment-only prompt (`text == ""`,
non-empty `attachments`). Commit `08eca3bd564a3171fe29d6ccd6769a0d15f648bb` added `DirectAgentView::bind_run`
(`view.rs:1434-1458`) and `Unsent::Replaced(String)` (`view.rs:368-369,3870-3872`). Two defects arise for
attachment-only prompts:

1. Silent drop on replacement run (`view.rs:1446-1450`): `bind_run()` tests a cut-off `sending` prompt with
   `self.reached_the_supervisor(&sending.text)`. Because `Sending` stores only `text: String` (`""`), if the replacement
   run's snapshot has `last_prompt() == Some("")` (e.g., Restart resuming a conversation whose last user prompt was
   attachment-only) or a held attachment-only prompt, `reached_the_supervisor("")` returns `true`, so `bind_run()` drops
   `sending` without setting `Unsent::Replaced`, violating `R-A70GF` ("A prompt cut off by that reattach that the
   replacement's snapshot shows neither sent nor held goes with them and is named first").
2. Blank dangling replacement note (`view.rs:1451-1456,3870-3873`): Even with no cut-off send (e.g., an attachment-only
   prompt waiting in `self.queued` when Restart replaces the run), `bind_run()` stores
   `Unsent::Replaced(String::new())`, dropping the prompt's `attachments` paths/count. `prompt_warnings()`
   (`view.rs:3870-3873`, restructured in `7ca575b0`) renders `REPLACED_UNSENT_TEXT`
   (`"The agent restarted, so this wasn't sent to the new run: "`) followed by `HostText::from_host(first_line(""))`
   (empty), leaving a dangling colon with nothing naming what was unsent (the same empty-text formatting also affects
   `Unsent::Dropped`, `Unsent::Named`, and `uncertain_before_clear`). How to verify: Queue an attachment-only prompt
   (`text == ""`, one chip) while starting, attach a replacement run's snapshot (with a different `run` ID), and inspect
   `NOTE_ROW_ID`: it renders `"The agent restarted, so this wasn't sent to the new run: "` with no attachment
   name/count. If the prompt was in `sending` (cut off) and the replacement snapshot's last `UserPrompt` had
   `text == ""`, `NOTE_ROW_ID` is absent entirely. Fix: Carry attachment paths/names on `Sending` and `Unsent` (or a
   structured prompt summary), compare attachments alongside text in `reached_the_supervisor` (coordinating with
   `perm-ui-input/f1`), and fall back to a human-readable attachment summary (e.g. filename(s) or `"1 attachment"`) in
   `prompt_warnings()` whenever `first_line(text)` is empty.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `queued-prompts/f4` (finding), group `queued-prompts`, findings log line 13
