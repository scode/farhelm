# A compact row still says 'Host being deleted' after its sandbox or container failed to delete

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With compact rows on, when deleting a session's sandbox or container fails and waits for the user to retry, the
session's row keeps saying the host is being deleted. The normal row says 'Delete failed' and tells the user to retry in
Hosts. The compact row says neither.

## Details

Bucket: `other`. A misleading label. The attention list still shows the failure with its reason and Details.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-core-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-HH78C's summary says a sealed container whose destruction failed 'shows as being deleted
with Retry', which could be read as covering the wording. Its detail does not accept it.
(CONTRACT/environments-containers.md R-HH78C)

Location: `crates/gui/farhelm-gui/src/session_list/row.rs:505`

`row.rs:310` computes `deleting`, but only the noncompact branch draws it (`row.rs:505-512`). The compact branch draws
`stale_mark` with the generic cause (`row.rs:488-492`), and `status.rs` `cause` maps `HostStateView::Deleting` { .. } to
"Host being deleted" whether or not `failure` is set. `compact_help` (`row.rs:903-905`) puts the same words in the
accessible description. `Environment::deleting` (`environment.rs`) tells the two apart: "Delete failed" with
`ProviderUi::session_deleting_help`(true), "Open Hosts to retry deleting it." The helm marks every listed row stale
unless its host is Connected (`crates/farhelm-helm/src/aggregate.rs:220`, `manager.rs:726`), so a deleting environment's
row always has the clock; a row with no mark at all does not occur.

Contract: R-4S0RT, "its sessions show as being deleted with their actions unavailable". It covers deletion while it runs
and does not name the row's wording after a failure, so the clear defect is the untrue present-tense claim after a
failure, and the missing reason. The `row.rs` module docs say compact keeps the clock because the old app had no such
mark there; that is a porting note, not an accepted gap in a rule.

Tests: `environment_tests.rs` `a_row_being_deleted_shows_the_phase_in_place_of_its_cause` covers the noncompact row
only; `compact_tests.rs` has no deleting case.

Verify: compact preference on, stale session on an environment host in Deleting with a failure; read the cause mark's
label.

Fix: in compact mode draw the clock (or a mark) named and helped by `deleting` when it is set, and use its words in
`compact_help`.

Reviewer's suggested bucket: other. The sidebar attention list still shows the failure, its reason and Details.

Confidence: confirmed from source.

Possible cover: R-HH78C's summary says a sealed container whose destruction failed "shows as being deleted with Retry",
which could be read as covering the wording.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds two more places with the same
untrue words, both outside compact rows. It rests on reading the source; nothing was run.

First, normal rows on a standalone sandbox host. A normal row shows "Delete failed" only when `Environment::of_host`
finds an environment, and that function covers only hosts that belong to one session
(`crates/gui/farhelm-gui/src/session_list/environment.rs:178-188`). A session on a sandbox host that the user added as a
host of its own falls back to the generic cause, which `status::cause` words as "Host being deleted" whether or not the
deletion failed (`crates/gui/farhelm-gui/src/session_list/status.rs:538`).

Second, the card over the open session. Its heading is built from the same cause
(`crates/gui/farhelm-gui/src/session_pane/unavailable.rs:209`), so after a failed delete it still says "host being
deleted" above text telling the user to choose Retry. `environment_notice` (unavailable.rs:338-375) handles only a
deletion without a failure, and changes only the explanation.

A fix in `status::cause` itself, returning words such as "Host delete failed" when the state carries a failure, would
correct the compact row, the standalone host's rows and the card together.
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:70-71` already tells the two apart as "Deleting…" and "Delete
failed". A fix made only in the compact row would leave these two places wrong. The suggested bucket stays `other`,
because the attention list shows the failure with its reason.
