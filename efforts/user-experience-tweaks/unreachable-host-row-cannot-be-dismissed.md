# The attention row of a host that is switched off cannot be dismissed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user shuts down their desktop for the week. The sidebar shows "1 host needs attention" with the desktop as
"Unreachable, retrying", above the session list, every day. They know why, but nothing lets them put the row away. Only
removing the host from Farhelm does. A new, real problem then only changes the number in a heading they have learned to
ignore.

## Details

`phase_problem` makes every unreachable host a problem row
(`crates/gui/farhelm-gui/src/session_list/attention.rs:334-337`). A dismissal hides only optional updates
(`crates/gui/farhelm-gui/src/session_list/attention.rs:255-257`), and the close control is drawn only while an optional
update is listed (`crates/gui/farhelm-gui/src/session_list/attention.rs:724-728`, 768). Pressing it leaves the
unreachable row. The helm keeps the state steadily through its background attempts, so the row does not come and go.

The host's icon already shows the state with a dimmed mark and a dot. Fix: let the user dismiss an ordinary unreachable
row until that host has been connected again, or collapse such rows into one line.

Bucket: `other`. It is a lasting annoyance in a common setup, but the information is true and nothing is lost.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-Y6P3D (`CONTRACT/hosts-ui.md`) says that problems cannot be dismissed. It gives no reason and does not
mention a host that is off on purpose.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
