# Confirming a Stop does nothing, silently, when the session left the filtered list meanwhile

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With the session list filtered by status, a Stop question can stay on screen after its session stops matching the
filter. Confirming then closes the question as if it had worked. No Stop is sent, nothing says so, and the session keeps
running.

## Details

Bucket: `other`. A confirmed Stop is silently not sent, by a rare route (a centered question over a filtered list).
Nothing is lost and Stop can be pressed again.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-actions-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/session_list/stop.rs:275`

`stop::confirm` (`stop.rs:255`) calls send (`stop.rs:261`), whose `plain_allowed` (`stop.rs:273-303`) returns false at
`stop.rs:278-280` when the store holds no row for the key, without noting any refusal (the other two refusals do write
operations.note). The store holds only the sessions the current query returned plus the open session. The question's
subject is `Subject::session`, which closes only when `listing_proves_gone`, and a filtered listing proves nothing
(`selection.rs` module docs; `absent_while_named` docs state layers keep the complete-listing rule), so a centered
question outlives the row leaving the filter. An anchored question closes when its anchor goes, so the reachable form is
the centered one: `menu::ask_about_row` (`menu.rs:648-697`) centers it when the row is not in the list's view (menu
button pressed by keyboard after the list scrolled). Session with a tab, filter Running (or Waiting), status changes,
row leaves, Confirm: silent no-op. R-08Z5Q: 'Once a question is open, keep its own guards and show a refusal if the
operation cannot proceed ... Silently dropping the answer ... would look like success', also R-0GZCQ and R-M9ES0
('Recheck before sending ... explain why'). Delete and Replace do not need the row and would send. Bulk Stop handles the
same case by the captured host id (R-M9ES0 'even if a filter has hidden the session since acceptance'), single Stop does
not. Verify by reading the lines.

Fix: freeze the row's host id in `stop::Frozen` and check `stop_disposition` for that host, as bulk does, and note a
refusal otherwise (a note on a hidden row is seen once it is shown again).

The status change needs nothing unusual. R-0BYNZ ('Ended sessions appear only under the All status filter') and R-13BRV
drop a row from a Running, Waiting or Idle list as soon as its status changes, for example an agent that ends while its
tabs stay open, or goes from Running to Idle. The open session is not affected, because the helm carries it whatever the
filter. Single-session Suspend has the same kind of defect (a refusal that writes no operations.note) at a different
place in the code; `trailing-single-stop-suspend-moved-on-silent-drop.md` in the queue covers that one.

Reviewer's suggested bucket: other (a rare silent no-op; nothing is lost and Stop can be pressed again).

Confidence: confirmed for the silent drop; likely for the route, premise: that the off-view row's question is centered
as `menu.rs:660-664` says and that the filter then drops the row while it is open.

Possible cover: none.
