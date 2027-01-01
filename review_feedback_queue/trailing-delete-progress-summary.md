# Delete’s summary omits the required progress step for commands, tabs and ended sessions

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A client following the summary alone could say “Deleting…” throughout, leaving users unaware that their command is being
stopped.

## Details

Review report commands-2/f1 on ae010c88b28ad3f4e8b17ffe2cf39a664f9f1cb9

R-GDF5Z at CONTRACT/sessions-delete.md:25-26 requires “shows it as an expected wait on the row, the header and a scrim
over the terminal”. Its edited detail at :132-141 requires “It says it is stopping the agent, shell or command, stopping
its terminal tabs when only those are alive, or deleting if both have ended.” A spinner and neutral Deleting label on
all three surfaces while suppressing Detached would meet the summary and R-6PA0Z yet omit the required command step.
Compare crates/gui/farhelm-gui/src/session_list/delete.rs:805-815, which does distinguish these cases. Amend the summary
to require the matching progress step on all three surfaces. The gap predates this change for shells and agents, and
#7474 extends it to commands.

Suggested bucket: other, spec consistency only, current GUI distinguishes these steps. Confidence: confirmed by source
inspection.

Possible cover: none

Proposed drop: none
