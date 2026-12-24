# Closing a tab with a damaged record advises a Delete that is always refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

after a supervisor restart, a shell tab whose bookkeeping file is damaged stays in the strip and cannot be closed. The
refusal says 'deleting the session ends it'. Deleting the session is then refused too, every time, so the one remedy the
app offers does not work.

## Details

Bucket: `other`. No data or process is lost, since Delete fails safe. The harm is wrong advice in a state that should be
rare, plus a spec contradiction; how a record gets damaged in ordinary use was not established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-hosts-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Partly covered: `R-1P2ZG` accepts that such a session is undeletable ("a record that
cannot be read or decoded"), but not the message that says otherwise. The queue item
`trailing-hung-shell-tab-blocks-close-and-delete.md` is about the same Close message for a hung tab host, a different
cause with a different fix. The spec contradiction in `R-06A3M` is established whatever the route to a damaged record.

Location: `crates/farhelm-supervisor/src/service/core/host_tabs.rs:1018`.

At reload, `adopt_tab_hosts` turns a tab record that cannot be read into a placeholder whose reason is Unidentified('its
launch record cannot be read ...') (`core/host_tabs.rs:1457-1468`). The user's Close of that tab reaches
`close_host_tab_under_claim`, which refuses any unavailable tab with no earlier failed close and always ends the message
with 'so it is left as it is; deleting the session ends it' (`core/host_tabs.rs:1012-1022`). Delete, however, rereads
every launch record of the session and fails on one it cannot read (`session_hosts.rs:437-441`), before teardown and
whatever the guard (`teardown.rs:433-443`). R-M9NRD requires that refusal, and R-1P2ZG lists 'a record that cannot be
read or decoded' among the states that keep a session undeletable until a person acts. The placeholder made when the
socket serves another session's host gets the same advice, and Delete refuses that as well (classify in
`session_hosts.rs`, R-EEMBV).

Spec conflict: R-06A3M's detail (`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md:122-130`) says a
host that cannot be used, 'a tag naming anything else, or a record that cannot be read leaves the placeholder; the
session's Delete ends it.' That contradicts R-M9NRD, R-EEMBV and R-1P2ZG for the last two cases.

Route: Close on the tab (button or chord) after a supervisor restart with a damaged tab record. How a record gets
damaged in ordinary use was not established: records are written through `write_private_file`, and downgrades are
unsupported. So this is reachable but expected to be rare.

How to verify: read the two code paths above; a test with an undecodable tab record and a live host would show both
refusals.

Fix: word the refusal by reason, and for an unreadable record or another session's host name the record file or socket
that needs attention; correct R-06A3M's sentence to except those two cases.

Reviewer's suggested bucket: other. No data or process is lost, since Delete fails safe; the harm is wrong advice in a
rare state, plus a spec contradiction.

Confidence: confirmed from source; not executed.

Possible cover: R-1P2ZG accepts that such a session is undeletable, but not the message that says otherwise.
