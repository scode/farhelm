# A failed tunnel shows only a bare reason, without the link or that Farhelm was opening one

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You Cmd-click a remote session's localhost link, move to another session, and come back later. A red strip above the
terminal says, for example, "the tunnel's host installation changed; close the tunnel and retry". It does not say which
link failed, or that Farhelm was trying to open one. With several tunnels open, you cannot tell which one to close. Some
of the sentences also use "helm", a word most users of the desktop app do not know.

## Details

`settled` in `crates/gui/farhelm-gui/src/terminal/tunnels.rs:665` stores the helm's words as they come, and
`notice_element` (line 1166) draws the lines with no heading and only a Dismiss button. A close failure is different:
`mapping_raw` puts ":54321 → build-box:5173" before the reason.

The words come from `open_from` in `crates/farhelm-helm/src/tunnels.rs:360-473`. Examples are "the tunnel's host is no
longer registered", "the helm is shutting down", "the default browser could not open the tunneled link", and any error
from routing the session.

The notice is kept per session, so it can first appear long after the click. The test
`a_tunnel_open_refused_while_another_session_is_open_shows_on_return` pins the bare text for that case.

A fix: keep the port or address with the open command and say "Couldn't open localhost:5173 on build-box: <reason>".
Leave out the query and any credentials in the URL, since the notice stays on screen. The plan
`host-commands-do-not-wait.md` (PR 2) adds another sentence from the same place, for a browser that does not start in
time, so the lead-in should fit that one too.

Confidence: confirmed from source. Suggested bucket: `other`, because a reason is shown and the action can be repeated.

Possible cover: R-14Z7Z requires the notice and says nothing of its wording. R-0GZCQ asks for a concrete, actionable
error.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
