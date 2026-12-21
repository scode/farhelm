# Re-folding an opened read/search item leaves a stale group choice that splits adjacent folded reads

Reviewed commit: de45d7d5d9c496da45d9d6d5f45d1ad11a817b89

## TLDR

In a direct-agent transcript, if you expand a grouped run of reads or searches, open one item's drawer, collapse the
remaining group, and then close that item's drawer, the re-folded item stays permanently split out as a lone row beside
the collapsed group instead of rejoining it. The split persists across reconnects, and the lone row has no group header
of its own to merge it back.

## Details

Bucket: `other`. From the trailing review of
`2f628b9662b79546d68a7dcb68b49fe98d8840f3..a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00` (run
`c892217e-7277-435f-8406-07b33623bd35`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Stale `self.groups` choice survives drawer open/close in `Transcript::toggle` and `Transcript::rebuild`

Reviewer record `direct-agent-turn-transcript/l1` (finding, log line 2; promoted from lead on log line 1); location:
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1185-1225`.

- Reviewed commit: `de45d7d5d9c496da45d9d6d5f45d1ad11a817b89`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1185-1225`, `Transcript::toggle` handles `FoldKey::Tool(id)`
by inserting `!drawn_open` into `self.tool_folds` (line 1218) without removing the toggled item's index from
`self.groups` when the drawer is opened (`!drawn_open == true`). Concrete sequence:

1. Three completed reads `[a, b, c]` in one turn form `3 reads`.
2. User clicks `3 reads` to expand the group: `self.groups` becomes `{0: true, 1: true, 2: true}`.
3. User clicks `a` (index 0) to open its individual drawer: `tool_folds["a"] = true`, so `member(0)` (lines 1072-1080)
   returns `None`, and `[b, c]` becomes an open `2 reads` group — while `self.groups[0]` stays `true`.
4. User clicks `2 reads` to collapse `[b, c]`: `self.groups` becomes `{0: true, 1: false, 2: false}`.
5. User clicks `a` to fold its drawer back (`tool_folds["a"] = false`): `member(0)` is `Some` again.
   `inherit_groups(0..3)` calls `stretch(0, 3)` (lines 1089-1102), which sees `self.groups[0] == true` and
   `self.groups[1] == false`, treats them as conflicting group choices, and splits them into singleton `[a]`
   (`groups[0] = true`) and collapsed group `[b, c]` (`groups[1..3] = false`).

Because `[a]` is a singleton, `layout()` draws no group header for it, so the user cannot reset `groups[0]` directly.
The split also survives snapshot rebuilds because `Transcript::rebuild` (lines 364-376) copies `self.groups` entries for
every `Item::Tool` rather than only current group members. Likewise, in
`a_late_finish_respects_conflicting_group_and_individual_folds` (`transcript.rs:2195`), folding `c` after closing both
`[a, b]` and `[d, e]` leaves `["2 reads", "read c", "2 reads"]` instead of `["5 reads"]`. This departs from `R-F20D9`
(`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: "Group two or more adjacent completed reads and searches in a
single turn under one folded count of reads and searches... Any intervening item, turn boundary, Restart, gap or
manually opened call breaks the group"), because no open drawer, open group, or intervening item separates the folded
reads.

How to verify: Add a unit test in `transcript.rs` running the 5-step sequence (`[a, b, c]` -> open group -> open `a` ->
close `[b, c]` -> fold `a`) and asserting `texts(&t.rows()) == ["3 reads"]`; currently it yields
`["read a", "2 reads"]`.

Fix: Remove matching item indices from `self.groups` whenever a drawer is manually opened (`FoldKey::Tool` with
`!drawn_open == true` in `toggle`, and similarly if `update_tool_at` turns a member into a non-member), and in `rebuild`
save `self.groups` entries only for items where `member(index).is_some()`. Re-folding `a` while `[b, c]` is still open
(`true`) still propagates `true` back to `a` through `inherit_groups`; if `[b, c]` was closed (`false`), `a` rejoins the
closed `3 reads` group cleanly.

### Provenance

Trailing code review of `2f628b9662b79546d68a7dcb68b49fe98d8840f3..a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00` (run
`c892217e-7277-435f-8406-07b33623bd35`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-turn-transcript/l1` (finding), group `direct-agent-turn-transcript`, findings log line 2
