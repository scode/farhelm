# Retrying a tab close can erase a cleanup warning before the retry has an outcome

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If the user retries and switches sessions before the retry finishes, a recent failure can disappear permanently even if
the retry never returns.

## Details

### Source from `tabs/l2`

Change under review: e7222e4fa21770259a1fbeb7ce503cb31f8ffde5

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:3234`

crates/gui/farhelm-gui/src/terminal/set.rs:3243-3269 holds the received non-404 refusal for a few seconds. Starting
another close immediately removes it at 3234 and clears its strip line via
crates/gui/farhelm-gui/src/operations.rs:1119,1159-1168. A switch, roster removal or reset now finds nothing at
set.rs:1305,1730,1839,3273-3279. Consider a failed sweep
(crates/farhelm-supervisor/src/service/core/host_tabs.rs:1145-1163), quick retry, then reset while retry pending. The
first refusal reached the window, so CONTRACT/terminal-tabs.md:204-211 R-W9PAV's lost-reply exception applies only to
the retry. The successful retry in set/tests.rs (a_refusal_is_forgotten_once_its_tab_goes_for_another_reason) does not
cover this. Keep the prior refusal through retry admission, retire it on confirmed success, and track expiry by
occurrence.

Suggested bucket: other, intermittent missing diagnosis, no loss of work established.

Confidence: confirmed by source.

Possible cover: spec-lore/HISTORY.md:2335-2343 excludes later unrelated exits, not this short interval.

Proposed drop: none
