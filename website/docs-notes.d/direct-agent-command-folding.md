# Completed commands fold in direct agent sessions

`website/src/content/docs/docs/agents/antigravity.md` says commands stay open by default and only those with confirmed
success fold. Now a command folds as soon as Antigravity reports that it completed. The row says `exit unknown`, since no
exit status is reported, so a folded command may have exited with an error. Commands that failed, were cancelled or were
rejected in the approval bar still start open. See R-F20D9 in
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`.
