# Filtering out a session during its check can leave impossible Suspend retry advice on return

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A session can say to choose Suspend again even when its sandbox already suspended or is being deleted.

## Details

### Source from `bulk-actions/l5`

Change under review: 0334b0137ea0067bee5e0f6eaca1066f546fb3d3

Location: `crates/gui/farhelm-gui/src/session_list/environment.rs:817-823`

Confirmed the persistence path. Trace a non-selected row's menu action, move on and filter the row out before the
activity reply (R-4J40Y, R-3WZXD). In crates/gui/farhelm-gui/src/session_list/environment.rs:285-294,817-823 the missing
row defeats the host checks even if a host update already arrived. Compare :180,653-664 where the captured host is
sufficient. Under the same src directory operations.rs:1256-1284,1337-1362 keeps the failure by key,
session_list/environment.rs:889-920 only clears special tones and session_list/outcome.rs:130-153 displays it on return.
Check environment_tests.rs:1488-1528 with the session omitted during the reply. Use the captured host to suppress stale
retry advice even for absent rows.

Synthesis timing check: crates/farhelm-helm/src/ui_channel.rs:1080-1134 processes changes during unordered work and
before sending replies. A filter query and an already due idle suspension can both reach the store before the callback.
The suspended case suffices independently of concurrent deletion. session_list/menu.rs:667-694 falls back to a window
prompt, which moved focus still vetoes.

Suggested bucket: other, misleading recovery advice after concurrent changes. Confidence: confirmed by source, no
runtime observation.

Possible cover: none

Proposed drop: none
