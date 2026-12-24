# A launch on a woken host that needs the user's decision only says to wait for it to reconnect

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Launching on a sleeping host wakes it. If the host then turns out to be managed by another Farhelm, to have a different
identity, or to be on a version that will not update by itself, the launch fails with 'This host is unavailable. Wait
for it to reconnect before launching.' Waiting does nothing; the user has to act in Hosts or update Farhelm.

## Details

Bucket: `other`. The launch fails safely, and Hosts shows the right advice.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-launch-2/f5`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: How often a resumed sandbox reaches these states was not established.

Location: `crates/gui/farhelm-gui/src/launcher/launch/wake_state.rs:237`

Watch::observe maps VersionSkew, SignInNeeded, IdentityMismatch, OwnedElsewhere, IdentityUnverified, Duplicate and
others to Unavailable (wake_state.rs:105-116), and ResumeWait::observe words them all alike at 237. The remaining cases:
OwnedElsewhere needs Take over; IdentityMismatch is frozen until the user decides (HostState::IdentityMismatch docs,
crates/farhelm-helm/src/manager.rs); VersionSkew does not clear by itself when the host is newer than this helm (R-39HEM
skips it; skew_remediation at manager.rs:7891 says to update this helm), when automatic updates are off, or after a
failed automatic attempt (R-ZXJSR). Hosts shows the right advice (crates/gui/farhelm-gui/src/hosts/identity/phase.rs
700-712). R-7H7DZ and R-0GZCQ ask for a clear, actionable error.

Route: a sandbox host suspended here and next connected to by a newer Farhelm or taken over from another one, then
Launch on it here. How often that happens was not established. No test under launcher/ covers these states in a wake.

Fix: use the host phase's advice for states that need the user, or point to Hosts.

Confidence: likely; the wording and mapping are confirmed from source, the unverified premise is that a resumed
environment host reaches one of these states in ordinary use.

Possible cover: none known.
