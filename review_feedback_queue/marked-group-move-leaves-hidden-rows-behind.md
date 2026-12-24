# Moving marked sessions to a group silently leaves behind any that a filter hides before their turn

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user marks several sessions and moves them to a group. The moves are sent one after another. If a waiting session
stops matching the list's filter meanwhile, or the user changes the filter, that session is not moved. Nothing says so,
and after a move from the menu the marks are already gone.

## Details

Bucket: `other`. An organizing action is partly lost without a message. No session or data is lost and the move can be
repeated.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-bulk-1/f3`, `gui-list-core-2/f1`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-TFVJE says a drop 'skips sessions already there', which does not cover hidden ones.

Location: `crates/gui/farhelm-gui/src/session_list/groups.rs:582`

This is reached from `marking.rs:1259-1300` (`apply_metadata`, `Choice::Group`), which hands the admitted keys to
`groups::move_marked` and clears the marks at once. `move_marked` (`groups.rs:506-560`) holds every row and
`MarkedMoves::advance` (`groups.rs:572-617`) sends one membership write per reply. At each turn advance releases the
hold and calls `eligible_member` (`groups.rs:623-634`), which looks the row up in the store's current listing and
returns false when it is absent; advance then `continue`s with no line. The store holds only rows of the current
filtered listing: a filtered push removes the rows that no longer match (the shape tests push at `bulk_tests.rs:1510`
and `marking_tests.rs:605`). So hidden is treated the same as 'already there' or 'retired'. R-7VQSH says 'filtering or a
listing failure neither cancels accepted work nor adds targets', and R-97RYH (`CONTRACT/helm-connection.md`) says an
action the user started is never lost silently. The bulk lifecycle queue handles exactly this case by sending the row
anyway (`Queued::changed_since_press`, `bulk.rs:772-792`, whose comment cites R-7VQSH). A multi-session drop on a group
uses the same queue (`pin_drag.rs:1331`). No test covers a row hidden while queued.

Verify: mark a and b, choose an existing group, and before replying to a's write push a filtered listing without b, then
reply; no request is sent for b.

Fix: at a queued turn, skip only when the row is present and already in the target or retired; otherwise send with the
original key. Source analysis only; not executed.

Reviewer's suggested bucket: other. An organizing action is partly lost without a message, no user data is lost.

Confidence: confirmed from source.

Possible cover: R-TFVJE says a drop 'skips sessions already there', which does not cover hidden ones; none known
otherwise.

Triggers: a filter change answered during the batch, a status change under a status filter, or a row pushed past the
listing cap. Two things are not triggers. After a failed listing the helm's diff keeps the previous entries
(`crates/farhelm-helm/src/ui_channel.rs`, diff, Err arm), and the helm carries the open session even when it is filtered
out (R-4J40Y).

The helm would accept the move: `set_group` resolves the session through `viewer_session`, which knows nothing of the
window's filter (`crates/farhelm-helm/src/sessions/groups.rs`).

Test gap: the only test found that paces a marked move, `pin_drag_tests.rs`
`a_marked_drag_moves_a_mixed_set_without_reordering_pins`, keeps every row listed throughout.

Keep the strict check at acceptance (`groups.rs:522`), and let the helm refuse a session that is really gone.
