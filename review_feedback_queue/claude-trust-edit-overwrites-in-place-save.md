# Marking a folder trusted can overwrite another program's in-place save of Claude's config

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While Farhelm marks a folder trusted in Claude's settings file, a change another program writes into that same file
without taking Claude's lock can be lost. The window is at most a few seconds. Farhelm already accepts this for Claude's
own save on exit, but not for other programs such as an editor.

## Details

Bucket: `other`. The file holds the user's Claude settings, so a shown in-place writer other than Claude would make this
`highest`. None was shown, so it is placed by the established-route rule.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-agent-kind-2/c4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-RBSN0 (CONTRACT/harness-claude.md) accepts part of this: 'Those are accepted limits of
the edit: Claude's own unlocked exit save can race it and lose an update'. It names Claude's own save only. What it does
not cover is another program, such as an editor, that rewrites the file in place. FILTER.md's filter for an
unestablished route may cover that remainder.

Location: `crates/farhelm-supervisor/src/agent_kind/claude/trust.rs:333`.

Before publishing, the edit compares only device and inode of the config with the file it read (trust.rs:332-336), not
size or modification time. A writer that ignores the lock and rewrites the file in place keeps the inode, so its update
is lost when Farhelm renames its copy over it. A writer that replaces the file by rename is caught, except between the
check and the rename. The interval runs from the read to the rename, at most four seconds (ConfigLock::check).

Verify by reading edit_with_retry. A fix would also compare size and modification time, which narrows the race without
closing it.

Suggested bucket: highest only if an unlocked in-place writer is shown, because the file holds the user's Claude
settings; other as established, since the reviewer found no shipped control or observed program that does this.
Confidence: the check's limit is confirmed from source; the in-place writer is the unverified premise.

possible_cover: R-RBSN0 (CONTRACT/harness-claude.md:177); R-WST2G (agent_kind/INTERNALS.md), which promises refusal only
'when the target or lock was replaced'.

The reviewer proposed dropping it as accepted by R-RBSN0: 'Those are accepted limits of the edit: Claude's own unlocked
exit save can race it and lose an update, and future vendor format or locking changes can break the integration'. The
rule names Claude's writer; a user's editor in the same interval is not named, but it is the same race.
