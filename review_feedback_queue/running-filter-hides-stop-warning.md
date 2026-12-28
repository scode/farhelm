# A Running filter hides partial Stop warnings before the window can show them

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Stop a different running session while viewing Running and the row disappears even when a tab could not be closed. There
is no visible warning that part of the work is still running.

## Details

### Source from `transport/l14`

Change under review: 2688572d19c079424d9f015ffd1a82328eacd53c

Location: `crates/farhelm-helm/src/sessions.rs:3322`

crates/gui/farhelm-gui/src/session_list/menu.rs:630-647 allows stopping a row without selecting it. With another session
open, crates/farhelm-helm/src/sessions.rs:3322-3337 marks the target Exited even on a cleanup notice.
store.rs:2062-2065,2608-2617 removes it from Running and ui_channel.rs:669-681,1122-1136 carries only the selected row
and flushes changes before the reply. GUI session_list/stop.rs:331-348 only records the words on that key.
session_list/outcome.rs:13-25 shows them on the row or open header, neither available here. The notice survives until
the next operation or reset and can be recovered by changing filters, but the user sees no reason to do so. R-PHXYW
requires the client to show the notice. Keep the row note and surface a named window notice for a hidden source with no
open header. The unfiltered case does not test this ordering.

Suggested bucket: other, misleading apparent completion, partial result recoverable by clearing the filter. Confidence:
confirmed source path.

Possible cover: R-FYHV7 specifies row and reopened header retention, without an exception to R-PHXYW for a row hidden by
Stop itself.

Proposed drop: none
