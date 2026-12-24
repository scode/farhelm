# Confirming a bulk Stop, Delete or Suspend silently skips sessions the question still lists

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user presses Delete, Stop or Suspend on marked sessions and confirms the question that lists them. A session that
stopped matching the list's filter meanwhile, or whose group was collapsed from another device, is still listed in the
question but is not acted on, and nothing says so. If the session list failed to load meanwhile, nothing at all happens
and the dialog closes as if it had worked.

## Details

Bucket: `high`. The omission is safe, but the user is led to believe that sessions were stopped or deleted, or that a
billed sandbox was suspended. The reviewers suggested other. The queue's item about the single-session Suspend that is
dropped silently is high for the same consequence, so the higher bucket is taken.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-bulk-1/f1`, `gui-list-bulk-2/f1`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-G7ACS accepts dropping hidden targets at Confirm and closing without sending when no
host remains. It does not accept saying nothing about it. (CONTRACT/destructive-consent.md R-G7ACS)

### Bulk Stop and Delete

Location: `crates/gui/farhelm-gui/src/session_list/bulk.rs:1153`

reconciled (`bulk.rs:851-877`) keeps a target whose row left the store unless `listing_proves_gone`
(`None => drawn.clone()`, line 866), and keeps any target whose row is still in the store, so the open question keeps
listing both kinds. `confirm_bulk` (`bulk.rs:1153-1168`) filters the targets by self.marking.shown() (`marking.rs:688`,
the last frame's projection) and by the marks, and passes only the survivors to `run_batch` (1176). A dropped target
gets no `leave_line`/`not_started` and no notice, and an empty list becomes an empty batch that finishes at once
(`accept_batch`). Routes: (1) with the Idle status filter, mark idle sessions with open tabs and press Stop; one agent
starts working, the helm pushes the filtered listing without it, confirm. (2) Collapse is shared by every client
(R-Q2579): `Collapse::shown` (`groups.rs:130`) follows the pushed value, and `Frame::new` (`groups.rs:822`) adds no rows
for a collapsed group, so the projection (`session_list.rs:953`) loses its marked members while their rows stay in the
store. (3) The projection is None whenever the listing is not Available (`session_list.rs:897-898`), so a failed listing
hides every target. Dropping is what R-G7ACS says ('On Confirm drop only hidden, unmarked or host-excluded targets'),
but host-excluded targets get a line on their rows and hidden ones get nothing, while the question on screen still
claims them. This contradicts R-97RYH (`CONTRACT/helm-connection.md`: An action the user started is never lost silently:
it completes and reports its outcome) and conflicts with R-0GZCQ's summary ('a dialog never closes as though a failed
operation succeeded'; its detail lists the exceptions and this is not one).

Tests: `a_changed_target_rewords_the_question_which_never_gains_one` (`bulk_tests.rs:1419`) pushes a filtered listing
without a while the question is open, asserts that the question still lists a, confirms, and asserts that only b's
Delete is sent. It pins the drop as intended and does not check whether the user is told, so a fix does not have to
break it. `a_batch_acts_only_on_the_marks_shown` (1498) hides b before the press. No test covers every target being
hidden, a failed listing, or a collapsed group during the question.

Verify: that test's sequence is the reproduction; after its Confirm, look for any line or notice about a.

Fix: say in the question that a target became hidden and will be skipped, or leave a window notice naming each target
Confirm dropped (a hidden row cannot show its own line), and say so when none is left. Source analysis only; not
executed.

Reviewer's suggested bucket: other. The omission is safe (nothing extra is ended) and the mark is kept, but the user is
led to believe it was done.

Confidence: confirmed from source.

Possible cover: R-G7ACS accepts the drop, not the silence.

### Bulk Suspend and Stop and suspend

Location: `crates/gui/farhelm-gui/src/session_list/bulk_environment.rs:607`

The open question and the send use different target sets. `AskedEnv::current` (`bulk_environment.rs:713-719`) rewords
from checked(`Stage::Question`) (244-272), which never looks at whether a row is displayed, so the question keeps naming
the hidden session. Confirm runs `send_environments` (600-647), whose recheck (607, 430-440) calls `still_shown`
(405-422). That retains only rows in the served order, in the last frame's projection and still marked. explain(None)
(608) then writes lines only for surviving rows.

What is lost: for Stop and suspend, a host with another target still shown is withheld and that sibling says the
selection changed (`require_complete_stops`, 281-302). A host whose targets are all hidden gets no request and no line.
For Suspend, a hidden target with a shown sibling is still suspended with its host, so only the host with no shown
target is skipped silently.

Routes: (1) status filter Running, mark one running session on a sandbox host, press Suspend, the question opens, the
agent goes idle and the filtered push drops the row, Confirm. (2) The marked session is in a group, and another client
collapses the group while the question is open. R-Q2579 makes collapse shared by every client, and `Frame::new`
(`groups.rs`, `if !collapsed`) adds no rows for the group, so the projection loses the mark although the row is still in
the served order. (3) The listing is not Available at Confirm: `still_shown` clears every row (411-413), so the whole
confirmed question closes with no request and no message.

Why wrong: R-08Z5Q (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`): 'Once a question is open, keep its own
guards and show a refusal if the operation cannot proceed (R-0GZCQ, R-M9ES0). Silently dropping the answer through
`allows_action` would look like success.' That rule is about single-session actions and leaves bulk eligibility to
`bulk_environment.rs`, but the harm it names is this one. R-97RYH (`CONTRACT/helm-connection.md`): 'An action the user
started is never lost silently: it completes and reports its outcome'. R-G7ACS accepts dropping hidden targets and
closing without sending; it does not accept silence. The marks are kept, but on rows the user cannot see.

Tests: `filtering_a_stop_target_withholds_its_host` (`bulk_environment_tests.rs:930`) covers only a host with a sibling
still shown. `a_host_that_loses_its_only_target_asks_nothing` (:1127) covers the loss before the question opens. None
covers this case.

Relation to the Stop and Delete path: it is the same defect in a second code path. `confirm_bulk` (`bulk.rs:1153`)
filters by marks and shown() on its own and never calls `still_shown` or recheck, so fixing one function does not fix
the other; a shared reporting step called from both `confirm_bulk` and `send_environments` would cover both. The plain
question skips each hidden target one by one, the environment question only a host with no target left. The drop itself
is accepted by R-G7ACS and is not disputed here.

Fix: report each target Confirm dropped. A row line alone (`bulk::leave_line`) is not enough, because the row is not
displayed; it needs a window notice, or a reword that shows the target as skipped before Confirm. A reword must react to
the projection as well as the store, since `reconcile_bulk_question` (`bulk.rs`) compares store contents only.

Established by source reading only; not run.

**Reviewer's suggested bucket**: other. The direction is safe (less is done than agreed) and the marks are kept; the
harm is a false impression that the sandbox was suspended.

Confidence: confirmed from source.

Possible cover: R-G7ACS (`CONTRACT/destructive-consent.md`: 'On Confirm drop only hidden, unmarked or host-excluded
targets', 'Close without sending when no host remains') and R-KS7NC (`CONTRACT/session-list.md`: 'Say that the selection
changed on each other target there that is still marked and displayed').
