# A host with failed tunnels or undelivered credentials reads just "Connected"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Agents on a host cannot reach their model because a tunnel failed. The user opens Hosts from the sidebar. The row says
"Connected" with an amber dot, and hovering over it says "Connected". Someone who cannot tell the colors apart, or uses
a screen reader, gets no sign of a problem. If the host answers but its session list cannot be refreshed, even the dot
is green.

## Details

`phase_status` (`crates/gui/farhelm-gui/src/hosts.rs:1393-1433`) takes the color from `phase::host_tone`, which turns
amber for undelivered credentials or failed tunnels (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:166-174`). It
takes the words and the hover from `phase::words` and `phase::hover`, which look only at the connection state
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:44-73`, 207-240). `host_tone` does not look at a failed session
refresh at all. That is told only in the unfolded details
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:537-539`).

The attention list does say "Credentials not delivered" and "Tunnels failed", but it is hidden while Hosts shows. Fix:
name the warning in the hover and the accessible name, and better in the visible words, in all three cases.

Bucket: `other`. The facts are one switch away, and the host works apart from this.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: None found that accepts it. The comment on `host_tone` only states that the words stay the phase's own.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
