# Add host does not say how to take over a host when the user pressed something during the check

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Adding a host that belongs to another Farhelm normally asks whether to take it over. If the user clicks or types
anything while the check runs, the question does not open and the dialog shows only 'Another Farhelm (ab12) manages this
host.' Nothing says it can be taken over or how, so it reads as a dead end.

## Details

Bucket: `other`. Missing words; pressing Add again works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/hosts/add.rs:1260`.

In `AddHostDialog::settled`, the `Reply::TakeOver` arm (`hosts/add.rs:1258-1261`) sets the error line to
`ownership_problem`(&owner) (`add.rs:593-598`) when `focus::has_moved_on`(&mark), and that text is the bare ownership
sentence. Any key press or click inside Farhelm counts as moving on (R-8E0C9), and the check can take many seconds, so
this is easy to reach. Withholding the question is right (R-V4P1S). The missing part is the remedy: the parallel setup
path in the same function says 'Press Add again to review the setup plan.' (`setup::MOVED_ON`, `hosts/setup.rs:106`),
and the helm's own refusals name the remedy ('Use Take over in Hosts first.', 'Add it yourself with Add host to take it
over.', `crates/farhelm-helm/src/provisioning/service.rs:556` and 1311). Violates R-0GZCQ (a concrete, actionable
error). A host not yet registered has no row, so Hosts offers no Take over either. `add/tests.rs:628` covers the
question, Cancel and Take over, but no test covers an ownership reply after the user moved on. The `from_agent` arm
(`add.rs:1255`) uses the same words, but the shipped helm refuses an agent's probe itself, so no route to it was found.
Verify by reading the arm, or in a test: press Add, press a key, reply owned-elsewhere, read the dialog's error line.
Fix: give the moved-on case its own words, such as 'Press Add again to take it over.', and test it.

Confidence: confirmed from source.
