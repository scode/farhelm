# The card for an agent's host removal doesn't use the Remove question's own words

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Removing a host asks in one set of words when the user starts it and in another when an agent does. The meaning is the
same, so nobody is misled today, but the two can drift apart unnoticed.

## Details

Bucket: `other`. A wording mismatch with a rule. Both texts say the same thing.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-1/f6`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/approvals/model.rs:1209`

notes() for HostRemove (approvals/model.rs, about line 1209) says 'Farhelm will forget this host. Its supervisor and
sessions keep running, and adding the host again reconnects to them.' The Remove question's EXPLANATION
(crates/gui/farhelm-gui/src/hosts/remove.rs:114) says 'Farhelm will remove this host from your list. Its supervisor and
sessions keep running, and you can add the host again anytime to reconnect.' R-H5QRN (CONTRACT/agent-cli-launch.md): 'A
host remove card repeats the GUI remove dialog's own words.' The two strings are separate literals, and the model test
checks only that the note starts with 'Farhelm will forget this host.', so it pins the different wording. Verify by
comparing the two literals. Fix: share one constant, or change the rule to ask for the same facts. Reviewer's bucket
suggestion: other. A wording mismatch with a rule, no wrong information. Confidence: confirmed from source. Possible
cover: R-H5QRN itself, which the code does not follow.
