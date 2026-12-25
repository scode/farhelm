# Only the last 'checkout was not archived' notice survives; earlier left-behind paths are erased

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm deletes a session but cannot move its checkout to the trash, it must tell the user which folder was left
behind. The sidebar has room for one such message. Deleting several sessions, or deleting one more session afterwards,
replaces an unread message, so the user never learns that the earlier folders are still on disk and no longer managed.

## Details

Bucket: `high`. No file is deleted, so nothing is lost, but the only statement of where the user's working folder was
left is erased unread. The two reviewers split between high and other; the higher one is taken.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-actions-2/f1`, `gui-list-actions-3/f4`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-74JV4 is the rule broken and accepts no gap. The module NOTE in delete_notice.rs:57-62
calls the bulk case 'a known gap', but only in code, and it does not mention a 'stays' count erasing an unrelated
notice. (CONTRACT/sessions-delete.md R-74JV4)

Location: `crates/gui/farhelm-gui/src/session_list/delete_notice.rs:114`

`Shown::notice` (`crates/gui/farhelm-gui/src/session_list/delete_notice.rs:114-121`) replaces the whole band with each
new notice. `Shown::environment_delete` (`delete_notice.rs:131-142`) replaces the whole band, the earlier notice
included, whenever a session-lane environment Delete carries a remaining count, even when that reply's own notice is
None. publish (`delete_notice.rs:161-166`) is the only place a timely ordinary Delete's notice goes
(`crates/gui/farhelm-gui/src/session_list/delete.rs:422-428`). The helm records a notice in the bell only for a late
reply (`crates/farhelm-helm/src/sessions.rs:4288-4330`, `retain_late_checkout_notice`: 'A timely result carries its own
notice') or an agent-requested one, so a timely GUI Delete's notice exists nowhere else. R-74JV4
(`CONTRACT/sessions-delete.md`, 'An unarchived checkout is never silent') says such an outcome completes with a visible
notice naming the path, with no accepted gap. The module docs (`delete_notice.rs:57-62`) themselves say 'this is a known
gap', but only in code, not in the rule.

Route: mark several ended sessions whose checkouts cannot be archived (for example, an archive folder on a full or
read-only root makes every move fail), Delete marked; the host's queue sends them one after another and each reply
overwrites the last.

Verify: extend `delete_notice_tests.rs` `a_later_notice_replaces_the_band`..., which asserts today's loss (lines
172-179).

Fix: keep a list of undismissed notices (or name how many more there are), and have a count without a notice keep the
earlier notice; or have the helm put every not-archived notice in the bell.

Reviewer's suggested bucket: high. No files are deleted, so nothing is lost, but the only statement of where the user's
working folder was left is erased unread.

Confidence: confirmed (source).

Possible cover: R-74JV4 is the rule broken; the code comment at `delete_notice.rs:57-62` records the bulk case as a
known gap decided by the migration's orchestrator, and does not mention the 'stays' count erasing an unrelated ordinary
Delete's notice.

More on the 'stays' count: it is reached from `environment_delete.rs` settle (`Outcome::Done`, session lane) for every
reply carrying `environment_remaining`, that is for every Delete of a session that is not the environment's last. The
erased notice can come from an ordinary Delete, a Replace, or the previous Delete in the same container, since the helm
returns both the notice and `environment_remaining` (`crates/farhelm-helm/src/sessions/sandbox.rs`,
`SealOutcome::Deleted`). The same function keeps the notice when the reply has no count, and the module's own rule says
'A notice replaces the band; nothing to report leaves it' and that 'Dismiss is the only other way the band goes, short
of the "stays" count's retirement'. The function's doc says the count shows 'in place of whatever the band showed', with
no reason given beyond the port. `docs/gpui/parity/sidebar-and-session-view.md` (about line 1917) records the same bulk
gap as the code comment and does not mention this case either.

A timely Delete from the window is not put in the notices bell (R-CP3RF covers a timed-out one, R-3SVK0 an agent's).

Tests: `the_band_keeps_a_count_until_its_environment_moves_on` (`environment_delete_tests.rs:696`) covers a count
followed by a notice, and a count retired beside its own notice, never a notice followed by a count with none.

Second way to verify: on `Shown::default()`, call notice(Some("left at /x")) and then `environment_delete`(2,
Some("kept"), None). The notice is None. The narrow fix for this half is to keep the band's notice in the count branch
when the reply brings none.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this, from reading the source
only.

There is a third way to lose the notice, which keeping a list in the band does not fix. The band belongs to the window's
current connection to the helm. When that connection is reset, the window starts with no band (module docs of
`crates/gui/farhelm-gui/src/session_list/delete_notice.rs`, pinned by
`the_band_survives_switching_sessions_and_a_reset_drops_it` in `delete_notice_tests.rs`). A notice that arrived in time
is kept nowhere else, because `retain_late_checkout_notice` (`crates/farhelm-helm/src/sessions.rs:4299`) saves only the
notices of a late reply. A user who was away from the screen during a short disconnect, or an update of the helm,
therefore never learns which folders were left. The plan `deletes-finish-or-say-why` says that saving the band is not
built. Putting every such notice in the notices bell as well would cover this case together with the others.

The marked Restart/Replace reaches the same band. A Replace deletes the old session, and `replace.rs` (settle) publishes
that Delete's notice in the same way, so a batch of replacements can overwrite notices as a batch of Deletes does. A fix
or test for the bulk Delete should include it.

Several notices at once is the likely case, because the cause usually belongs to the host: a full or read-only trash
folder, a permission problem, or a file system that records no creation time for folders (R-WW17C). Every checkout
deleted in that batch is then left behind.
