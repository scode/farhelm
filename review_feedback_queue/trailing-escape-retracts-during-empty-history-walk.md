# Escape retracts a queued prompt during an active history walk over an empty attachment-only entry

Reviewed commit: e763e73314dfed3b34be1545661db6afd67e1127

## TLDR

If you sent an attachment-only prompt earlier, start typing a draft, and press Up into prompt history onto that empty
entry while a prompt is queued, pressing Escape still retracts the queued prompt — which then cannot return to the
editor beside your parked draft, sending it to prompt history and dropping its attachments.

## Details

Bucket: `other`. From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Rebase reconciliation: the `put_back()` half of `gui-direct-agent-view/f3` (clobbering the hidden draft and grafting
restored chips onto it) was fixed on `main` in `#5620` (`27185613b46b5f8f103e7b3a0de324135954d70e`), which added
`self.history.is_none()` to `DirectAgentView::put_back` and removed
`trailing-direct-restore-overwrites-history-browse-draft.md`. This file records the uncovered `DirectAgentView::escape`
remainder, confirmed still present on `main` after `#5620`.

### DirectAgentView::escape omits self.history.is_none() when retracting a queued prompt

Reviewer record `gui-direct-agent-view/f3` (finding, log line 8, `escape()` remainder); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:2597-2611` (lines `2660-2672` on `main` after `#5620`).

- Reviewed commit: `e763e73314dfed3b34be1545661db6afd67e1127` (present at `fd420b4433d26e7b688db05d842c1979532731c4` and
  still present after `#5620`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none` (`put_back` half fixed by `#5620`; `escape` half remains open)

`DirectAgentView::escape`'s own contract (and `R-ATSYP`/`R-DBDAA`) withholds Escape retraction whenever `put_back` would
treat the editor as occupied and send the returned prompt to prompt history (losing its attachments) instead of putting
it back into the editor: "Chips in the editor, or an upload under way that will become one, are a draft the retraction
would land beside, so they hold the retraction back, but not the interrupt: `Self::put_back` would send the prompt to
the prompt history beside them, files lost, rather than into the editor."

However, `TextInput::on_escape_when_empty` checks only the currently displayed editor text (`""`), and
`DirectAgentView::escape` checks only
`self.chips.is_empty() && self.attachments.read(cx).outstanding() == 0 && self.retracting.is_none() && !self.in_flight.iter().any(|in_flight| in_flight.queued)`
without checking `self.history.is_none()`. When a user who previously sent an attachment-only prompt (`""`) starts
typing a draft and presses Up onto that empty history entry while a prompt is queued, `state.text(cx)` is `""` while
`self.history` is `Some(Browse { draft, .. })`. Pressing Escape sends `RetractQueued` to the supervisor; when
confirmation arrives, `put_back` (which `#5620` updated to require `self.history.is_none()`) treats the editor as
occupied, leaves the walk in place, moves the retracted prompt's text into prompt history, and drops its attachments.

How to verify: inspect `DirectAgentView::escape` and `DirectAgentView::put_back` in
`crates/gui/farhelm-gui/src/direct_agent/view.rs`, or add a GPUI test that sends an attachment-only prompt, queues a
prompt with attachments, types a draft, presses Up onto the empty history entry, and presses Escape.

Fix: add `&& self.history.is_none()` to the `EscTarget::Held(shown)` guard in `DirectAgentView::escape`, matching
`DirectAgentView::put_back`, align `R-DBDAA`'s empty-editor wording in
`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` with `R-A70GF` and `R-1S9PD`, and add a regression test.

### Additional confirmation and spec-wording gap (`#5620`, `847c8a9b`)

Reviewer record `prompt-history-and-editor/f4` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:2760-2774` (at commit `27185613b46b5f8f103e7b3a0de324135954d70e` and
tip `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Confirmed `DirectAgentView::escape` (`view.rs:2766`) still omits `self.history.is_none()` after `#5620` tightened
  `DirectAgentView::put_back` (`view.rs:3762-3765`) and updated `R-A70GF` and `R-1S9PD` to define an empty editor as
  having no history walk under way.
- Additional substance: `R-DBDAA` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` still defines Escape's
  empty-editor check as "no text, no chips and no upload under way" without naming an active history walk, leaving it
  out of sync with `R-A70GF` and `R-1S9PD`.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`:

- `gui-direct-agent-view/f3` (finding, `escape()` remainder after `#5620`), group `gui-direct-agent-view`, findings log
  line 8

Extended by trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`
(run `e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`:

- `prompt-history-and-editor/f4` (finding), group `prompt-history-and-editor`, findings log line 4
