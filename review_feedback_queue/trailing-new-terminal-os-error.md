# New terminal hides actionable OS errors when preparing the connection or saving the tab record

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A user whose new tab fails during setup can lose the reason for the failure and get no guidance on where to look.

## Details

Review report terminal-2/l2 on 7d76aaa10edd7d70cb24e85a3051b4cc81093e34

In crates/farhelm-supervisor/src/service/core/host_tabs.rs:891, free_host_name checks the directory and the socket name
(crates/farhelm-supervisor/src/hosts/spawn.rs:414-417,808-815). A directory I/O failure has no unsafe_folder explanation
(hosts/dir.rs:131-134,190), and a metadata error other than NotFound becomes Name. host_tabs.rs:1152-1159 now drops the
cause in both cases. Similarly, a record write failing because the supervisor cannot open another file falls through
:154-163 at :915-921. Only the generic context survives :1190. Before this change the reply included the cause chain.
The original is logged at :672, but these branches omit even the log pointer given at :1168-1175. handlers.rs:3035-3039
relays that message, and crates/gui/farhelm-gui/src/session_list/outcome.rs:91 adds only the operation. Apply the safe
OS reason mapping from :1160-1166 or name the supervisor log for unclassified failures. Compare the record error path
with the same descriptor exhaustion error handled for Start in the test at :2544.

Suggested bucket: other, diagnostic regression on uncommon setup failures

Confidence: confirmed by source inspection only.

Possible cover: R-0GZCQ. R-DCCV6 allows filesystem failures but this also covers resource limits on a healthy
filesystem.

Proposed drop: none
