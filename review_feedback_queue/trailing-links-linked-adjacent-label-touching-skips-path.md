# Touching check in links::linked matches preceding adjacent Markdown label and skips shortening path in next label

Reviewed commit: bedf7a542fc04d4ab5edc25e1ea8564b9ce3a322

## TLDR

When two Markdown links with differing destinations appear back-to-back without separating prose and the first label
ends in a space or delimiter (for example `[see ](/a)[/workspace/inbox/recordings/voice-1.wav](/b)`), a long path at the
start of the second label is not shortened.

## Details

Bucket: `other` (narrow edge case: long path inside a Markdown label is not shortened when immediately preceded by an
adjacent Markdown label ending in a delimiter).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `links::linked` checks containment only against the first touching label

Reviewer record `direct-agent-readable-replies/f2` (finding, log line 12); location:
`crates/gui/farhelm-gui/src/direct_agent/links.rs:176-192`.

- Reviewed commit: `bedf7a542fc04d4ab5edc25e1ea8564b9ce3a322`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Affects only adjacent differing-target Markdown links where the first label ends in a path delimiter and the
  second begins with a long path.

In `direct_agent/links.rs:180-191`, `linked()` tests whether a recognized path or URL `range` touches any label using
`labels.iter().find(|label| label.start <= range.end && range.start <= label.end)`, and pushes `range` to `label_paths`
only if `label.start <= range.start && range.end <= label.end` holds on that first matched label.

With adjacent labels (such as `labels = [0..4, 4..44]` for `[see ](/a)[/workspace/inbox/recordings/voice-1.wav](/b)`),
`text_links` recognizes the path at `range = 4..44`. Because the touching predicate uses `<=`, `.find(...)` returns the
first label `0..4` (`0 <= 44 && 4 <= 4`), whose containment check `0 <= 4 && 44 <= 4` fails. `4..44` is therefore
skipped instead of being shortened inside label `4..44`.

Fix: Check whether any label contains `range`
(`labels.iter().any(|label| label.start <= range.start && range.end <= label.end)`) when deciding to push to
`label_paths`, while keeping the touching check
(`labels.iter().any(|label| label.start <= range.end && range.start <= label.end)`) to suppress live links.

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-readable-replies/f2` (finding), group `direct-agent-readable-replies`, findings log line 12
