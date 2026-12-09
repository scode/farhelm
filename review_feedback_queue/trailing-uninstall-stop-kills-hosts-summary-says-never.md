# R-VN3V4's summary says stopping the supervisor never kills terminal hosts; uninstall's stop does

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

The supervisor spec's summary line says that, because the unit uses `KillMode=process`, restarting or stopping the
supervisor never kills terminal hosts and their sessions. Uninstall's own stop ends them on purpose, which the rule's
detail and other rules say. A reader who builds or reviews a new stop path from the summary would believe sessions
survive it.

## Details

Bucket: `high`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The section
below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### KillMode=process summary states an absolute guarantee its own module breaks on uninstall.

Reviewer record `m06/f2` (finding); location: crates/farhelm-helm/src/provisioning/CONTRACT.md:347.

Under the charter a summary line must be true and conservative, and an exception that reverses a decision must be named
in the summary line. 'never' is false for uninstall's stop, and the reversal lives only in the R-VN3V4 detail and in
other rules. The guarantee concerns process and session loss: a reader skimming summaries could take 'stopping the
supervisor never kills terminal hosts' as a property of any `systemctl --user stop` of the unit. R-VFTYR shows that is
false whenever the unit file has been removed or changed and the manager reloaded before the stop, which is exactly the
sequence a future cleanup or migration step might reuse. The code matches the detail: units.rs:633 renders
KillMode=process, and the uninstall order relies on the reload. Nothing here suggests the behavior is wrong; the summary
is overstated.

Reviewer's suggested bucket: high. The topic is process and session loss, but the route to an actual loss needs a reader
to build a new stop path on the summary, which is not established, so not highest.

Confidence: confirmed (text of R-VN3V4 summary and detail, R-69HF6, R-VFTYR, R-W9YGA).

proposed_drop: no.

possible_cover: none known.

### Triage notes

Bucket `high`, as the reviewer suggested: the topic is process and session loss, but the route to a loss needs a reader
to build a new stop path on the summary's word. Moving it to highest would take such a route.
