# The setup question for an existing host stays open after that host is removed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While the 'Set up host' (or sandbox rerun) question for an existing host is open, the user can allow an agent's request
to remove that same host. The question stays, still offering to set up a host that is gone. Pressing Set up closes it as
though setup had started, nothing happens, and no message appears anywhere, Hosts included.

## Details

Bucket: `other`. It needs a removal while the question is up, and the helm refuses before any remote or billed work.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/hosts/setup.rs:341`.

Confirm and `confirm_creation` pass None as the question's subject (`setup.rs:341` and :421) even when the target is
`Target::Registered`. The sibling host questions pass `Subject::when`(gone(..)) and so close with the host:
`uninstall.rs:330-333`, `remove.rs:320-323`, `lifecycle.rs:214-217`. Approval cards stay usable over a modal (R-1Q5TH)
and an agent's host remove is carried out on the user's Allow (`CONTRACT/agent-cli-approvals.md`, R-M5KBT), which is the
route. The helm refuses the stale confirmation, so nothing is installed: UnknownPlan after Remove purges the kept plan,
or HostNotFound (`provisioning.rs` test `remove_host_rejects_stale_install_confirmations`), and 'this Tensorlake host
was removed or changed; probe again' for a sandbox (`provisioning/tensorlake_add.rs:1141`). `submit_plan` then leaves
the refusal as the operation store's record under the host's key, which only that host's row draws, and calls
`status::failed` for a host the registry no longer lists (`setup.rs:571-585`), so the words show nowhere. Conflicts with
R-2805S (a confirmation goes away when the thing it is about is gone) and R-0GZCQ. Verify: rerun a failed setup, get the
question, push a hosts change without the host, and see the question still open. Fix: give registered targets the same
subject the uninstall question has.

Confidence: confirmed by source, not run.

The helm side for a sandbox: `start_tensorlake_add` re-reads the row under the host's lock and requires the whole saved
binding to match the plan (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1035-1200`), so nothing billed or
remote starts. No test covers the question when its registered host disappears.
