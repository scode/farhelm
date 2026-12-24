# No test checks that groups and mutes survive editing or taking over a host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The spec promises that a user's session groups and mutes stay when they edit a host or take over its new installation.
The test cited for that promise checks only read stamps, pins and notification marks. A change that wiped groups or
mutes at that moment would pass it.

## Details

Bucket: `other`. A test gap with no current misbehavior.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-store-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/store.rs:18399`

R-JM5AR (`CONTRACT/hosts-connection.md:51` and 339-345) names pins, group membership, seen stamps, mutes and
notification marks, says 'They survive editing, retargeting or adopting the entry', and gives
`viewer_state_is_paired_and_follows_only_the_entry_lifetime` as its only enforcement, without 'review'. That test (from
`store.rs:18399`) sets seen, pin and notification marks at the start and asserts those three after the retarget and
adoption (18486-18503) and after removal and re-add (18504-18535). It creates no group and no mute in the text read,
through line 18535. A search of crates/farhelm-helm for `create_session_group`, `set_session_group`, `mute_session` and
`session_mutes` calls found their tests in `store.rs` (16733-16811, 17181-17298), `sessions_tests.rs`, `session_mute.rs`
and `ui_channel_tests.rs`. None of those call sites is in a test shown to retarget, adopt or remove a host: the ones the
review read are `store.rs` 16745-16815 and 17170-17290, `sessions_tests.rs` 3020-3125, 3300-3345 and 5335-5400, and
`ui_channel_tests.rs` 2965-3015. The three in `session_mute.rs` and the test at `store.rs:17286` onward were not read in
full, but neither file position appears in the list of `adopt_identity` and `update_ssh_destination` callers.

Related gap: R-C17C9 (`CONTRACT/session-list.md:916`) says a group also disappears when its last membership goes with a
removed host entry. Its cited test (`sessions_tests.rs:3299`) moves a session between groups and removes no host; that
rule also lists 'review', so the gap there is declared.

The production code is right today: `adopt_identity` does not touch either table, both tables cascade from hosts, and
`remove_host_row` calls `prune_empty` (`store.rs:9968`).

Fix: in this test, put one session of the first host in a group and mute it; assert both after the retarget and
adoption, and assert the group and mute are gone after removal.

Confidence: confirmed by source reading; no test was run or mutated.

Possible cover: R-JM5AR and R-C17C9 state the behavior; neither accepts the gap.
