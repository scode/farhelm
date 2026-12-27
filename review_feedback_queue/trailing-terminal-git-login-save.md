# SSH GitHub settings omit that an open terminal keeps its previous Git login after Save

Reviewed commit: 16d9e3e3ab51dfd774ee9289cab660590de43167

## TLDR

Someone choosing a GitHub login for an open terminal can see a successful delivery, retry Git there and still get the
old behavior. The page gives no indication to open a new tab or restart the session.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/l17` at `crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:97`.

crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:97–99,949–953,1000–1001 describes Git in sessions and terminals
on this host without limiting it to new launches. Even after confirmed delivery a Git command started in an existing
shell inherits the shell's previous settings. CONTRACT/environments-credentials.md:265–275,339–344 (R-GGTZ5, R-JEW0T)
explicitly distinguishes this case. The lifecycle is visible at
crates/farhelm-supervisor/src/service/core/host_tabs.rs:654–663 and host_launch.rs:582–593. Qualify the new help as
applying to newly opened terminals and new or restarted sessions after delivery, like the adjacent agent help at lines
149 and 165. This concerns what the UI tells the user. No change to running processes is requested.

Suggested bucket: other, missing actionable guidance on a supported settings transition.

Confidence: confirmed by source for timing and missing qualification. User confusion is inferred.

Possible cover: R-JEW0T explicitly specifies unchanged running processes, not the help text.

Proposed drop: none
