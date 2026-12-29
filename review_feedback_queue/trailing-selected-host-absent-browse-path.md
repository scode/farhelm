# With the selected host absent, Browse this path changes Folder and closes search without browsing or explaining why

Reviewed commit: 24d45f23c5dc6b24461b1307176bb124ba702316

## TLDR

When the selected host is missing, search still offers to browse. Taking the offer silently acts like Use this path,
even replacing a managed checkout choice.

## Details

Review launch-13/l6 at 24d45f23c5dc6b24461b1307176bb124ba702316 introduced this dispatch. Pre-existing gap in the search
entry point changed by e038d5218e76a37878124ad76a54b721d54a125c.

Source only. Revision establishing a normal path without simultaneous edits: a refused New on an ordinary remote host
waits after the user moved on (launcher/launch.rs:1699-1721). Its slot clears and hosts.rs:1670-1689 excludes only
active launches from host removal. After removal, the notice restores that same launcher (launcher/launch.rs:1797-1825),
retaining its missing host until explicitly changed. Under crates/gui/farhelm-gui/src/launcher, view_tests.rs:5654-5687
shows a chosen host absent after a registry removal with the draft retained. With this state already presented,
search.rs:886-888 offers both typed actions. view/search.rs:495-557 and view.rs:2539-2555 do not refuse Browse for a
missing row. view/search.rs:480-490,679-684 clears the query and commits the path (draft.rs:1511-1524 clears checkout
and binding). view/browse.rs:141-150,163-167 then returns silently. The address Browse button already disables itself on
missing key at view/browse.rs:333-337. Check chosen_host before accepting the search action and give a pick-host reason,
keeping Use this path independent. This does not require a mid-press change or involve an offline but still listed host.

Suggested bucket: other, missed read and confusing draft change, no launch. Confidence: confirmed by source for an
absent registry row. Frequency of host disappearance in a live form is unknown.

Possible coverage: R-46T81 specifies existing hosts only and the search pick itself is intentional. It does not accept
silently offering unavailable browsing. R-0GZCQ calls for actionable failure feedback.
