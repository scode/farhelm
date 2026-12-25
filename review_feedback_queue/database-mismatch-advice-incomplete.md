# The 'databases don't match' alert helps only users with a backup and hides running agents

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

If one of Farhelm's two databases was restored, replaced or deleted without the other, Farhelm refuses to open and says
to restore both from the same backup. A user without a backup is told nothing else and stays locked out. A user who does
restore yesterday's backup sees yesterday's list. Sessions started since are missing from it, but their agents keep
running, may change files and cost money, and nothing in Farhelm shows or stops them. The alert does not mention that.

## Details

The text is at `crates/farhelm-desktop/src/lib.rs:1649-1665`. It names deleting `supervisor.db` as a possible cause and
then offers only the restore. It warns about leftover journal files and not about running agents.

The agents are left running on purpose. The background service finds them by their launch records and writes a warning
to its log only (module docs of `crates/farhelm-supervisor/src/service/core/host_reclaim.rs`).

The comment above `local_supervisor_refusal` says that the maintainer chose a clear message over more machinery for a
state that takes manual file surgery to reach. This entry asks for words only.

To verify, read the message and that module's docs.

Fix: add that sessions started after the backup disappear from Farhelm while their agents keep running, so note or stop
them first. Add what to do without a backup: which file to move aside, and what that costs. Which file is safe to move
was not established and has to be worked out first.

Confidence: confirmed for the text and for what happens to the agents. A safe way without a backup was not established.

Suggested bucket: `other`. It is reached only after the user has changed Farhelm's files. The alternative is `highest`,
since agents can run on unseen after the user follows the alert. The rule below accepts that they are left running.

Possible cover: R-QGMNC and R-ZS4XF accept that such agents are left running and that nothing lists them. Neither covers
an alert that sends users there without saying so. R-0GZCQ asks for an actionable error.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
