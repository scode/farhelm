# Three more places show a sandbox's internal resource name instead of its label

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In the sidebar a session in its own sandbox reads 'dev sandbox'. The card for a session whose host is unavailable, the
"From host" heading of a waiting approval request and the card that appears when the pointer rests on a session's row
show the machine-made name of that sandbox or container instead (or the alias the user gave it).

## Details

Bucket: `other`. Wrong labels; the title and folder still identify the session.

This is what remains of a finding whose other three places, the quick switcher, Rename and the line that waits for a
Restart or Replace, were triaged and fixed. They now ask one helper, `environment::host_name`
(`crates/gui/farhelm-gui/src/session_list/environment.rs`), which gives an environment's label and otherwise the helm's
name. The places below come from the whole-product user-experience review at the commit above and were never triaged.
Confidence: confirmed from source, not run.

Rules: R-9V9W1 (`CONTRACT/environments-sandbox-sessions.md`) 'A sandbox session's host label is `<recipe> sandbox`';
R-G5AX6 (`CONTRACT/environments-containers.md`) 'Container session metadata reads "\<recipe> container on \<host>"'.
R-3YMM2 (`CONTRACT/hosts-ui.md`) keeps exact resource names where they identify the resource. The unavailable card and
the hover card identify a session.

For a sandbox or container without an alias, the helm's name is the resource's own name
(`crates/farhelm-helm/src/aggregate.rs`, `host_display_name` and `environment_name`), which reads farhelm-sess-... and
which the user has no reason to know.

### The card for an unavailable host

Location: `crates/gui/farhelm-gui/src/session_pane/unavailable.rs`, `Notice::of`

`Notice::of` passes `row.host_name` to `notice` as the helm sent it. The generated name then stands in the explanation
and in the evidence line, while the bar below the card and the sidebar say "dev sandbox". `environment_notice` replaces
the words only while the environment is suspended, starting or being deleted. A user who picks "dev sandbox" in the
quick switcher lands on a card that names something else.

PR 9 of `plans/queue/launcher-environments-explain.md` corrects only the local host's name on this card and leaves
generated names as they are. The card's sentence is also being rewritten under
`unavailable-card-claims-session-running.md`, so coordinate the two.

### A waiting approval request

Location: `crates/gui/farhelm-gui/src/approvals/region.rs`, `waiting_header`

The helm fills the request's host with `row.display_name()` (`crates/farhelm-helm/src/approvals.rs`), which is the
resource's own generated name for a sandbox or container without an alias, and `waiting_header` draws it unchanged after
"From host". The tunnel note on the opened card (`approvals/model.rs`, `LeadNote::Tunnel`) names the host from the same
value. The same heading's name for the local host is a separate item, `approval-cards-name-local-host-differently.md`.

An approval may have reason to keep the exact name, since it tells the user which machine asks. In that case it should
show the sidebar's label and the exact name together.

### The hover card

Location: `crates/gui/farhelm-gui/src/session_list/summary.rs`, `Summary::of`

`Summary::of` takes the host's mark from `HostMark::of` and its name from `row.host_name`. The row beside the card says
"dev sandbox". For a container the card does not name the machine the container runs on. In compact view the row's place
line is hidden, so the card is where the user looks for the host.

`crates/gui/farhelm-gui/src/session_list/summary_tests.rs` has no environment case, so add one.

### Fix

Use `environment::host_name` for the unavailable card and the hover card. Decide what an approval should show. The
questions before a bulk action (`session_list/bulk.rs`, `host_name`) and Replace's YOLO question
(`session_list/replace_yolo.rs`, `host_name`) also name such a host without the sidebar's label. R-MVW5B asks the bulk
question for the full host, so decide on those two with the approval.

## Follow-up

Use the sidebar label for the hover card and the unavailable card's explanation. Keep the exact name on its
troubleshooting line. Show both the friendly label and the exact resource name or alias in approvals, bulk questions,
Replace's skip-permissions question and Notifications (`rail_notices.rs`). Two sandboxes can have the same recipe label.
Never replace the full target in a confirmation with that label alone (R-MVW5B).
