# Update of a discovered host that uses XDG_STATE_HOME points its service at the wrong data folder

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a host's supervisor was not set up by the hosts panel and keeps its data in the folder XDG_STATE_HOME names, Add host
works, but Update sets up a service on the standard, different data folder. A supervisor started by hand then keeps
running un-updated beside a second, empty one. One under the same service name moves to the other folder, so the host
stops answering. Data is not deleted.

## Details

Bucket: `high`. Update can leave the user without access to the sessions on that host, or claim to have updated a
supervisor it did not touch. No panel-installed host reaches it and the data stays on disk. Reviewers ranged from
`other` to `highest`; `high` is taken for a rare but severe failure.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-4/f1`, `helm-provisioning-1/l1`, `helm-provisioning-2/l6`.
Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: `R-HNJRC` limits effort for hand-made setups and says 'refusing with a clear message is
enough'. Here the code neither refuses nor warns, and `R-PHV9M` promises that discovery records the folder and Update
starts from it.

Location: `crates/farhelm-helm/src/provisioning/service.rs:2037`

The probe runs `farhelm internal stdio` with `--state-dir` only if one was requested
(`crates/farhelm-helm/src/provisioning/backend.rs:1886-1902`), so the peer uses its own default, XDG_STATE_HOME/farhelm
when that is absolute (`crates/farhelm-common/src/lib.rs:60-83`). The observation returns the requested value
(`backend.rs`, probe's hello arms), so None for every Add, and register stores NULL. `plan_update_owned` copies the None
(`service.rs:2037-2039`, 2079-2080), and `plan_for_row` then falls back to reach.home/.local/state/farhelm
(`crates/farhelm-helm/src/provisioning/plan.rs:703-709`, 1136-1138), which goes into the service's `--state-dir`. When a
supervisor answers at confirmation, revalidation registers the discovered dial with no plan, so the row stays NULL and
still dials the XDG folder. Uninstall asks the host for its own default (R-BTC91); Update does not.

Spec: R-PHV9M promises that discovery records the resolved binary, state directory and identity together and that Update
starts from them. One of its enforcing tests, `probe_registers_an_answering_supervisor_as_is`
(`crates/farhelm-helm/src/provisioning.rs:2629`), cannot catch this: `FakeBackend::supervisor` always returns
`dial_state_dir` Some(home/state), which the real backend never does for a request without one. The other,
`update_plan_uses_registered_paths_without_mutation`, registers an explicit path.

Fix: report the default folder from the probe or the inspection and record it, or refuse Update when no folder is
recorded and the host's default is not the planned one. Make the fake backend echo the requested folder, and add an
Update test without one.

Confidence: confirmed for the plan, the stored row and the test gap; likely for the end state. Unverified premise:
`XDG_STATE_HOME` is set in the host's non-interactive SSH environment and for the supervisor.

Possible cover: R-HNJRC (`CONTRACT/hosts-supported-setup.md:210-219`) calls such setups best effort: "Do not spend
significant complexity making setup or Update detect, adapt to, coexist with, or preserve them; refusing with a clear
message is enough." It limits the effort of a fix but does not accept this outcome: the code neither refuses nor warns,
and R-PHV9M promises the recorded folder.

Further points from two other reviewers:

- If the old supervisor was started by hand, the end state is this: revalidation registers the discovered dial with no
  plan, so the row's folder stays unset and the reconnect reaches the old supervisor's socket. The update either looks
  finished although nothing in use was updated, or fails because the old supervisor is still too old to talk to. Only
  the arm where no supervisor answers records the plan's folder; there the host does move to the new, empty folder.
- Route: Add host for a destination where a supervisor already answers with `XDG_STATE_HOME` set for non-interactive ssh
  commands, then Update in the host menu, or an automatic update after a protocol change.
- `a_skewed_hello_is_a_positive_supervisor_observation` (`provisioning.rs:9784`) asserts that a remote probe returns no
  folder.
- How to verify: with the recorder backend, plan an Update for a row with no recorded folder and compare the plan's
  `state_dir` with what `inspect_uninstall` reports as `default_state_dir` when `XDG_STATE_HOME` is set.
- Not traced through the manager: that the reconnect runs in the same environment as the probe did.

Case for dropping: one reviewer read `R-HNJRC` as accepting this, since only a supervisor set up another way reaches it.
