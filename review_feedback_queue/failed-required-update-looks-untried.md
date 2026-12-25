# A failed update of a host that must be updated looks as if nothing was tried

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host on an incompatible Farhelm version cannot be used until it is updated. If the update fails while the Hosts panel
is closed, the row above the session list goes on saying 'Update required' with an Update button, exactly as before the
attempt. The hover text does not mention the failure either. The user waits for an update that has already stopped, or
presses the button again without knowing why it did not work.

## Details

`crates/gui/farhelm-gui/src/session_list/attention.rs`, `classify` (about 215 to 275), picks a required update before it
looks at `problem()`. The failure warning only sets `row.warning` there. `identity_line` (1046 to 1112) never draws that
flag. The row's accessible name does include it (about 899 to 907), and the hover sentence is built without it, so a
sighted user gets no words for the failure.

For an optional update the same failure replaces the row with 'Setup or update needs attention' (`SETUP_WARNING`, 285 to
289). The more serious case therefore says less than the milder one.

Verify: give a host in the version-skew state a warning in `crates/gui/farhelm-gui/src/hosts/status.rs` and read what
`classify` and the row draw. Fix: keep the required row and its Update button, and add words such as 'Last update
failed' with a way to the reason in Hosts.

Suggested bucket: `high`, because the host is unusable until the update works, and automatic updates are on by default,
so the failure can happen without the user having started anything.

Confidence: Confirmed from source.

Possible cover: R-X9NQB says the required row stays and that the warning is kept in Hosts details, an amber edge and the
accessible status. It specifies this without calling the missing words accepted.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
