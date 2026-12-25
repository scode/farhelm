# Update installs on whatever machine now answers when no Farhelm is running there

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm remembers which installation belongs to each host. If the user presses Update while no Farhelm answers there,
that is not checked, so Farhelm and its service can be installed on a different machine that is now behind the same
address. The run then fails and explains that the identity is wrong, but the install has already happened.

## Details

Bucket: `high`. Farhelm and its service can be installed on a machine the user did not mean. Only Farhelm's own files
are written, SSH's host-key check normally stops an unknown machine, and the run ends with an explanation, so no data
loss or security harm is established. Taken above other because it changes the wrong machine.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-4/c4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Two rules to weigh. R-MXNY1 (CONTRACT/hosts-connection.md) says 'approvals, settings
changes and confirmed operations follow the entry when its destination or identity changes, with no installation check';
its detail is about operations still in flight at the change and doesn't list Update. R-0AYHN
(crates/farhelm-helm/src/provisioning/CONTRACT.md) accepts skipping the identity check for a supervisor that answers
with another protocol, which is not this case.

Location: `crates/farhelm-helm/src/provisioning/service.rs:2091` (planning),
`crates/farhelm-helm/src/provisioning/service.rs:3522` (confirmation)

When a supervisor answers, Update compares its identity with the recorded one and refuses a different or missing one,
both at planning and at confirmation. With `ProbeObservation::Absent` neither step compares anything. Planning goes on
with the original target, and confirmation only inspects the host's processor and folders again, which another machine
can share. The user is not told that the machine could not be recognized. If the destination now reaches such a machine
with no running Farhelm, that machine gets Farhelm's files and its service.

The run does not take the machine over silently. The final attach meets the new identity and fails the run with the
identity explanation. The 'mismatch' case of `a_refused_supervisor_fails_the_update_with_the_refusal`
(`crates/farhelm-helm/src/provisioning.rs:4864`) covers that ending. By then the install has been done.

What limits it:

- Setup and Update use the user's normal SSH host-key policy, so SSH normally refuses a different machine behind an
  unchanged name before anything is written. It gets through when the user edited the destination, when that machine
  presents a key SSH accepts, or when the user turned host-key checking off.
- If the user edited the destination, Update acts on the address they entered.
- The install adds or replaces only Farhelm's own files and service.
- A stopped supervisor can't report an identity, and refusing whenever none answers would block using Update to repair
  it.

Rules: R-0AYHN and R-DMXPN (`crates/farhelm-helm/src/provisioning/CONTRACT.md`) accept an unverified identity only for a
supervisor that speaks another protocol. R-0AYHN lists the bounds that make that acceptable, among them unweakened SSH
host-key checks and an attach that fails on a wrong identity. Both also hold here, but no rule says that this case is
accepted.

How to verify: register a host with a recorded identity, point its destination at a machine with no Farhelm running, and
follow Update through planning and confirmation. A test can script an absent supervisor and check that the plan and the
confirmation go through without mentioning identity.

Fix: say in the Update confirmation that nothing answered and that the machine could not be recognized as the recorded
host, so the user decides. Reading the stored identity from the host's state directory over SSH, where one exists, would
catch another installation that is only stopped. Or extend R-0AYHN to accept this case, with the reasons above.

Confidence: confirmed from source that no comparison is made; not executed.
