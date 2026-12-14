# DirectAgentView::keep_place assumes prefix-only trims after trims began keeping startup notices at the top

Reviewed commit: a52d2192f8fd84035300b4e17a4d697f1ede2495

## TLDR

When scrolled up during a long conversation replay while a direct agent is starting, if a tool call folds or resizes in
the same frame that the transcript trims past its bound, the view shifts the scroll position as if the kept startup
notices at the top had been deleted, causing the viewport to jump even when reading those startup notices.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### DirectAgentView::keep_place assumes prefix-only trims after trims began keeping startup notices at the top

Reviewer record `direct-agent-startup-replay/f2` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:4365-4374`.

Reviewed commit: a52d2192f8fd84035300b4e17a4d697f1ede2495 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When scrolled up during a long conversation replay while a direct agent is starting, if
a tool call folds or resizes in the same frame that the transcript trims past its bound, the view shifts the scroll
position as if the kept startup notices at the top had been deleted, causing the viewport to jump even when reading
those startup notices. Details: At eb65f30ac97ace103892d916d4adaabb1ef9858b, commit
a52d2192f8fd84035300b4e17a4d697f1ede2495 changed GUI Transcript::trim()
(crates/gui/farhelm-gui/src/direct_agent/transcript.rs:359-409) so that while startup notices show (Starting or Failed),
trims keep up to KEPT_STARTUP_ITEMS (64) / KEPT_STARTUP_BYTES (128 KiB) of current-run CheckoutPrep notices at the front
and drop items after them instead of always dropping a 0..drop prefix. In DirectAgentView::sync_scroll
(crates/gui/farhelm-gui/src/direct_agent/view.rs:4365-4374), when self.transcript.gone_since_draw() is Some(gone), the
non-prefix check routes to keep_place_over(&gone, marker), which correctly walks the actual dropped indices. However,
when gone_since_draw() is None—which happens whenever a fold, a finishing read/search/fetch/think call folding, or a
non-newest tool call changing row count occurs in the same frame as the trim (transcript.rs:738-740)—view.rs:4373 falls
back to self.keep_place(trimmed, marker) (view.rs:4446-4471). keep_place() unconditionally shifts the scroll offset by
`bounds_for_item(first + dropped).top() - bounds_for_item(first).top() - added`, assuming the `dropped` rows were always
the top `0..dropped` rows. When startup notices were kept at index 0..K and replay rows at K..K+dropped were dropped:
(1) a reader scrolled up to the top reading the kept startup notices has their scroll offset shifted downward by
`dropped` rows' height even though nothing above their viewport was removed; (2) a reader scrolled up further down in
the replay gets shifted by the height of rows 0..dropped (including the kept startup notices) instead of the actual
dropped replay rows K..K+dropped. R-Q76YA (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:210-226) explicitly
accepts a scroll jump only when a fold/tool-growth coincides with the move to Ready hiding startup notices, not a
mismeasured shift from keep_place during a startup trim. How to verify: Inspect view.rs:4365-4374 and 4446-4471
alongside transcript.rs:359-409; or in a GUI test, scroll to top during a Starting replay with startup notices, deliver
a finishing Read tool call (clearing since_draw) and enough replay items to trigger trim() in the same frame, and
observe keep_place shifting the offset past the kept startup notices. Fix: Either skip keep_place when startup notices
are shown and kept (accepting the same jump as the Ready-hiding gap and documenting it in R-Q76YA), or track whether a
trim since last draw dropped strictly from the top vs after kept notices so keep_place only runs for true top-prefix
trims.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-startup-replay/f2` (finding), group `direct-agent-startup-replay`, findings log line 4
