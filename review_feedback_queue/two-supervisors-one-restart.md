# A late Mac refusal hides that two supervisors stopped and reopening once restores only one

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If uninstall stops supervisors for two data folders and then fails, the message tells the user to reopen the app once.
Sessions in the other folder remain without their supervisor.

## Details

### Source from `uninstall/l11`

Change under review: a5d5e4d298b57030f0c9e3330fd29fe95e7f1da6

Location: `crates/farhelm/src/uninstall.rs:633-635,670,690-692,749-771`

With distinct shell and default folders and a third program holding a version lock, both stops can succeed before the
version refusal (crates/farhelm/src/uninstall.rs:502-505,204-207,326-349). Only a failure during the second stop names
the first folder. On success stop_app_supervisors collapses the stopped folders to a boolean and both later error
builders use singular recovery instructions. Desktop startup selects one directory
(crates/farhelm-desktop/src/bundle.rs:6-10, lib.rs:598,636,682-709). Keep the actual stopped folder list for subsequent
errors and explain how to restore each. Extend uninstall.rs:1995-2025 with both stops succeeding before a held-version
refusal.

Suggested bucket: other, misleading recovery in a rare two-folder configuration. Confidence: confirmed by source, no
session loss alleged.

Possible cover: R-TN1R7, R-VNP95

Proposed drop: none
