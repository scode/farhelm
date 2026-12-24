# Rules disagree on whether renaming a host cancels an agent's waiting request to remove it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent asks to remove a host and the user renames that host while the request waits, Farhelm still removes it on
Allow. Some rules say that is intended and others say it must be refused, so a reviewer or a later change cannot tell
which holds.

## Details

Bucket: `other`. Only the rule text is wrong. The destination, which identifies the machine, is compared under the lock.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-hosts-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-4H358's detail ('a remove still goes ahead after a rename') accepts the behavior;
nothing covers the contradiction in the rule texts. (CONTRACT/agent-cli-launch.md R-4H358)

Location: `crates/farhelm-helm/src/manager/CONTRACT.md:360`.

R-ZC715 (`crates/farhelm-helm/src/manager/CONTRACT.md:360-366`) says `hosts::edit_identity_checked` and
`hosts::remove_host_checked` 'refuse if the destination, or a field the card showed, changed during the wait'. R-4H358's
summary (`CONTRACT/agent-cli-launch.md:164`) says the same of 'a host edit or remove'. The remove card shows the host's
name and its destination (`crates/gui/farhelm-gui/src/approvals/model.rs:720-726`), so read literally a rename must
refuse. R-4H358's detail (`CONTRACT/agent-cli-launch.md:671-672`) says 'a remove still goes ahead after a rename', and
R-N4JZD (`CONTRACT/hosts-connection.md:473`) pins the destination only. The code follows those two: the remove check
compares only the destination (`crates/farhelm-helm/src/agent_requests.rs:3946-3952`), and the edit check ignores a
rename unless the edit changes the alias itself (`agent_requests.rs:3865-3876`).

Verify: read the three rules beside the two checks.

Fix: in R-ZC715 and R-4H358's summary, except the host's name where it only labels the card.

Confidence: confirmed by source reading.

Possible cover: R-4H358's detail accepts the behavior; nothing found covers the contradiction in the text.
