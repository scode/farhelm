# Browse in the launcher looks dead because its progress and result are not shown near the button

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user opens New, wants a folder they do not remember exactly, and presses the folder button beside Folder. Nothing
changes on screen while the host is being asked, which can take up to 20 seconds on a slow link or a stalled network
disk. When the answer comes, the folder list is added at the very end of the form, below the agent, model, permission
and prompt fields. With an agent chosen that is usually out of sight, and the form does not scroll there. An error, such
as a mistyped path, lands in the same place. The button looks broken. Pressing it again throws away a list that had
arrived and asks the host again. Choosing "Browse this path" in the command box behaves the same way and also empties
the box.

## Details

`browse` (crates/gui/farhelm-gui/src/launcher/view/browse.rs:78-126) records the request, clears the previous answer
(lines 94-95) and redraws. `browse_listing` (line 179) returns nothing until an answer has arrived, and `browse_button`
(line 143) is disabled only when no host is chosen, so a request that is out is never drawn. The form body is built as
destination, choices and then the listing (crates/gui/farhelm-gui/src/launcher/view.rs:3084-3094). Neither the request,
the answer nor the listing scrolls the body or moves focus. The launcher's own browse tests have to scroll the body
before they can press a listed folder.

The helm limits the wait to 20 seconds (`HOST_REPLY_BOUND`, crates/farhelm-helm/src/sessions.rs:3961) and the supervisor
allows 30 seconds (crates/farhelm-supervisor/src/service/handlers.rs:67). R-K306Y records that a hung mount can stall
Browse as a known gap. It does not accept that the wait is silent. Repeated presses make that case worse, because each
stalled attempt occupies one of the few workers.

A fix draws the listing and the error directly under the Folder field, as the launcher already does for the recent
folders and the folder warning. While a request is out it shows a line such as "Reading folders on buildbox…" there. To
verify, hold back the fake answer in crates/gui/farhelm-gui/src/launcher/browse_tests.rs and check that the drawn form
says something, then check that the answer is visible without scrolling.

Confidence: confirmed from source for the missing progress, the placement and the missing scroll. That the list starts
out of view is likely; it depends on the window height and on which agent options are shown. Suggested bucket: high,
because a main control of the launcher appears not to work in ordinary use.

This entry came from the whole-product user-experience review.
