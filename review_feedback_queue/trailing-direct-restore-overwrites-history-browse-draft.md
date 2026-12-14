# Reattach settling self.restore while mid-history-walk on an empty attachment-only prompt overwrites the kept draft and leaves self.history active

Reviewed commit: eb65f30ac97ace103892d916d4adaabb1ef9858b

## TLDR

If a reconnect puts an unsent prompt back into the editor while you are browsing prompt history and stopped on an
earlier attachment-only prompt, Farhelm overwrites your saved draft with the restored prompt while leaving history
browsing active, so pressing Down replaces the restored prompt with your old draft and drops it.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Related / `possible_cover`: `plans/queue/prompt-history-drafts.md` (PR 03/04) and
`plans/queue/direct-agent-surface-and-composer.md` (PR 05, `trailing-direct-agent-composer-attachments-and-refusals.md`)
touch `composer()` restore and history-walk draft preservation, but neither checks `self.history` in `composer()` when
`self.restore` fires over an empty attachment-only history entry.

### Reattach settling self.restore while mid-history-walk on an empty attachment-only prompt overwrites the kept draft and leaves self.history active

Reviewer record `direct-agent-startup-replay/f4` (finding, log line 11); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3896-3910`.

Reviewed commit: eb65f30ac97ace103892d916d4adaabb1ef9858b (cross-group interaction with transcript.prompts() at
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:842-847, surfaced by slash-command-submission) Suggested bucket:
other Confidence: confirmed proposed_drop: none possible_cover: may overlap slash-command-submission TLDR: If a
reconnect puts an unsent prompt back into the editor while you are browsing prompt history and stopped on an earlier
attachment-only prompt, Farhelm overwrites your saved draft with the restored prompt while leaving history browsing
active, so pressing Down replaces the restored prompt with your old draft and drops it. Details: At
eb65f30ac97ace103892d916d4adaabb1ef9858b, Transcript::prompts()
(crates/gui/farhelm-gui/src/direct_agent/transcript.rs:842-847) yields `text.as_str()` for every `Item::Prompt`,
including `""` for attachment-only prompts, so `DirectAgentView::history_entries()`
(crates/gui/farhelm-gui/src/direct_agent/view.rs:2426-2455) includes `("", None)`. When the user presses Up from a
non-empty draft and lands on that empty entry in `browse()` (view.rs:2459-2518), the editor text becomes `""` while the
user's real unsaved draft is held in `self.history = Some(Browse { draft, .. })`. If a reconnect/reattach settles an
in-flight prompt into `self.restore` and `composer()` renders (view.rs:3896-3910), it checks only
`if state.text(cx).is_empty()` without checking or clearing `self.history`: it puts `self.restore` into the editor
(`state.set_text`), overwrites the persisted draft store via `self.keep_draft(cx)`, sets
`self.unsent = Some(Unsent::Restored)`, and leaves `self.history` set to `Some(Browse { .. })`. Pressing Down past the
end of history then restores `browse.draft` into the editor (view.rs:2505-2511), silently discarding the put-back prompt
while `Unsent::Restored` still claims it was put back; alternatively, switching away before pressing Down loses
`browse.draft` from the draft store. (Bucket is `other` rather than `highest` per Priority buckets: losing unsaved
form/prompt text is explicitly not `highest`.) How to verify: Inspect transcript.rs:842-847 and
view.rs:2426-2518,3896-3910; or in a GUI test, send an attachment-only prompt, type a draft, press Up onto the empty
attachment-only entry while an earlier prompt is in flight, reconnect so `self.restore` fires, and observe
`self.history.is_some()` and `keep_draft` overwritten. Fix: Treat
`self.history.as_ref().is_some_and(|h| !h.draft.is_empty())` as having a draft (setting `Unsent::Named(text)` instead of
clobbering), or if `self.restore` is placed into the editor, clear `self.history = None` (and consider excluding empty
attachment-only prompts from `history_entries()`).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-startup-replay/f4` (finding), group `direct-agent-startup-replay`, findings log line 11
