# A search Browse this path press can read from a replacement connection unseen by the user

Reviewed commit: 24d45f23c5dc6b24461b1307176bb124ba702316

## TLDR

A search Browse this path press can read from a replacement connection unseen by the user

## Details

Review launch-13/l2 at 24d45f23c5dc6b24461b1307176bb124ba702316 already had this dispatch, reviewed in
e038d5218e76a37878124ad76a54b721d54a125c

Synthesis narrows this to a held primary click, with connection B presented before release, not ordinary Enter after a
background change. In the wide pane, folder: plus an absolute path keeps launcher-search-results
(launcher/view/search/start.rs:211-245) and the typed row before history matches (launcher/search.rs:886-905,1004). No
other action or blur is required. components/option_row.rs:184-190,208-222 prevents focus loss on down but installs a
click listener. With the same enabled row hovered across a supervisor reconnect, vendor/gpui/src/window.rs:8645-8656 and
elements/div.rs:2349-2364,3130-3156,3280-3308 preserve down and invoke the new listener. Neither presentation nor
focus.rs:429-439 automatically rejects this. No claim if the row vanishes, the helm resets, or release misses it.
R-2TZ5M requires the admitted snapshot. Connection change is established, a machine change is not necessary or assumed.
Revision after checking history and the helm: the held-click case spans even a fully presented redraw, outside R-WRWWN's
early-update exception. launcher/view/search.rs:1102-1107,1136,1363-1373 retains pending mouse-down by path.
crates/farhelm-helm/src/sessions.rs:367-395 accepts the fresh incarnation and may refine history. The gap predates #7164
and survives its new checks. In crates/gui/farhelm-gui/src/launcher/view/search.rs:158-186,403-405,425-427,1136 a typed
Browse row matches by path only, including after a host reconnect. Search.rs (launcher/search.rs:887-888) offers it
independently of connection. At view/search.rs:679-684 the pick commits Folder and calls browse, whose
view/browse.rs:141-150,163-182 reads the current host and incarnation and sends that as expected_incarnation. A
connection change between drawing the choice and dispatch therefore passes the helm guard. Compare the dedicated
opener's shown_before_press check in view/browse.rs:333-347. Include the host and connection in the search action's
presentation and dispatch checks before editing Folder, for clicks and Enter (R-DT3YT).

Suggested bucket: other because this is a read and draft edit with no launch. Confidence: confirmed by source

Possible coverage: R-EJQPF accepts unbound paths at launch, not a changed browse request. R-NX2GG may cover easily
undone edits but the read already went out.
