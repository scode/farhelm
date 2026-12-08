---
kind: fixed
---

On the Mac, closing a dialog or menu you opened with a click now returns keyboard focus to where it was before, such as
the session's terminal, instead of to the button you clicked. Settings, Help and its dialogs, the host and session
menus, the tunnel list, the notifications bell and the other button-opened dialogs and menus all follow this. When the
button already had focus (you reached it with Tab), focus still goes back to it. A menu opened with a right-click, such
as a host's menu on its avatar in the rail, and the dialogs it opens now return focus to where it was on Linux too,
because a right-click never focuses the button. Otherwise nothing changes on Linux, where a click puts focus on the
button.

Context for curation: a click on a button does not focus it on the Mac, so focus was moving to a button the user never
put it on: after closing Settings, say, keys went to the gear rather than back to the terminal. The spec now says
closing returns focus to where it was before the opening on every platform. The bulk Stop and Delete question still
returns focus to the marked bar's menu as before.
