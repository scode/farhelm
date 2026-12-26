# Clone's note about a host it could not keep points the wrong way and names no host or reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user clones a session whose host now answers as a different machine, for example after the machine was reinstalled.
The launcher opens on another host and says that it couldn't reuse the original session's host and that the user should
check the host selected below. The host field is above the note. The note doesn't say which host the session was on or
why it could not be used, so the user cannot tell whether the chosen host is a sensible replacement. The folder still
comes from the old machine.

## Details

`open_clone` (`crates/gui/farhelm-gui/src/launcher/entry.rs:226-243`) keeps the source's host only when `same_install`
(`entry.rs:676-680`) holds: the same row, the same recorded identity and no identity mismatch. Otherwise it takes the
open session's host or the helm's own and passes the fixed text `HOST_NOT_CARRIED` (`entry.rs:512`). The Destination
block draws the address row at `crates/gui/farhelm-gui/src/launcher/view.rs:3010` and the note after it at
`view.rs:3018`, so "below" is wrong in every case. The constant's own comment says that the words fit one of its cases
poorly.

`clone_falls_back_to_the_open_sessions_host` (`crates/gui/farhelm-gui/src/launcher/entry_tests.rs:795`) shows a second
confusion: the fallback can be the very row the source session is listed under, so the note says that the host could not
be reused while that host's name is selected.

To verify, open Clone on a cached session of a host in the identity-mismatch state. A fix names the original host and
the reason, and refers to the host and folder above, for example "build1 now connects to a different machine, so this
copy starts on laptop. Check the host and folder above."

Possible cover: R-4M5QD says that other clones keep the directory, which covers the kept folder and not the note.
`clone-and-browse-folders-not-tied-to-machine.md` is about which machine the folder belongs to at Launch.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
