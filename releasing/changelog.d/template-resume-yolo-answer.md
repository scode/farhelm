---
kind: fixed
---

When an agent changes a launch template's resume command, it must now say whether the command bypasses safety checks,
as it already must for the launch command. Before, the template kept its old answer, so a command that skips those checks
could stay marked as one that doesn't.

Context: agents pass `--yolo` or `--no-yolo` beside `--resume-command`. An agent that learned the old form is refused
with a message that says what to add. Removing a resume command needs no answer, and the template editor is unchanged.
