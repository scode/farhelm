# A held Stop can acquire consent to close a late shell tab when the header redraws before release

Reviewed commit: e179f996bc75bf032d35717ae6348e4a2f56c9c3

## TLDR

With confirmations skipped, pressing Stop when no shell tab is listed and releasing after a late tab appears can stop
that shell too.

## Details

Review focus-2/l13 at e179f996bc75bf032d35717ae6348e4a2f56c9c3 (reviewed capture site, pre-existing release-time gap
retained, not first introduced here)

Under crates/gui/farhelm-gui/src, terminal/set.rs:3364-3396 allows a tab to appear after its request settles (R-Z6GFB).
On an ordinary available session the right-aligned Stop can stay under the pointer (session_pane/header/fit.rs:213-248).
header.rs:639-644 and session_list/menu.rs:890 correctly replace the snapshot when tab count changes. Once presented,
header.rs:1196-1209 takes the new snapshot on release without checking when the press began. Its button identity is
stable (header.rs:1084-1116, components/button.rs:1242). vendor/gpui/src/elements/div.rs:3130-3155,3280-3308 retains the
down event and runs the latest listener. session_list/menu.rs:937-954 allows the same plain Stop.
session_list/stop.rs:107-113,160-161,393-404 now sends without the no-tabs guard, so
crates/farhelm-supervisor/src/service/handlers.rs:866-878 no longer refuses open tabs. Compare the down mark with
presentation via prompt.rs:1494-1501 shown_before_press, as settings/containers/lingering.rs:202-209 does. Verify by
tracing down, roster change and presentation, then release. The original full equality comparison also permitted this
ordering. The narrower comparison keeps the newly armed action through further cosmetic redraws. Extension after tracing
the pending-work and supervisor checks: terminal/set/tests.rs:6239-6279 supplies the late-row ordering as test source.
operations.rs:1396-1412 removes settled work from the map checked by session_list/delete.rs:775-777 via
session_list/outcome.rs:692-696. A lingering opening notice is not an in-flight Stop blocker. For a successful ordinary
Stop of an idle agent, handlers.rs:992-1002 is a work check, then :1333-1336 explicitly calls close_tabs_for_stop.
R-9BG71 in CONTRACT/destructive-consent.md:159-166 retains the no-tabs condition even with confirmations skipped. The
delta specific to this commit is retaining presentation if, after the tab-count frame presents, a dirty redraw changes
only e.g. last_activity_at (menu.rs:845-856) and release reaches that handler before that further frame presents. Full
equality would have reset presentation at this last redraw. The underlying held-click weakness predates the change.

Suggested bucket: highest, a shell process can be stopped beyond the press-time guard. Confidence: likely, source only.
The interpretation at issue is whether consent starts on down or can expand at release despite R-DT3YT and R-5939G.

Possible coverage: R-7KJS4 covers tabs where others were already shown. R-9BG71 speaks of the click. Unlike hosts-9/l1
this is a destructive header action.
