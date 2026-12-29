# A queued focus request whose target vanished leaves Enter free to activate the retained answer

Reviewed commit: 4f428f245d3944d1f366d149d45a1f21e4c0213c

## TLDR

If the control a screen reader asked for disappears before the app handles the request, a racing Enter can still confirm
the question that kept focus.

## Details

Review focus-3/l2 at 4f428f245d3944d1f366d149d45a1f21e4c0213c

Static analysis. vendor/gpui/src/window.rs:2106-2129,2198-2202 queues requests asynchronously. A redraw removes vanished
nodes from the focus map (vendor/gpui/src/window/a11y.rs:234-235,285-290). For example a different session row can
disappear while a stable question has been shown and armed. window.rs:8345-8352 refuses that Focus without invoking the
filter. Thus crates/gui/farhelm-gui/src/focus.rs:912-926 never records the retained generation, and
focus.rs:479-481,525-531 and actions.rs:707-725 let Enter through. Compare layers_tests.rs:556 onward, whose helper
requires a live handle (window.rs:8328-8338). Verify by following a request queued before a row removal and delivered
after redraw, with Enter before the next settle. Pass unresolved targets to the filter as None, recording rejection when
a trap is active. R-XBPQ5 and R-2J825 require protecting the retained control. Additional source validation of the
consequence: crates/gui/farhelm-gui/src/session_list/row.rs:562-565,605-608 gives each drawn session its own tracked
list item, which vendor/gpui/src/elements/div.rs:3800-3802 exposes for Focus. That unrelated row can disappear while
Trash is open. CONTRACT/keyboard-focus.md:655-660 specifies fresh Enter confirms Delete all, and
crates/gui/farhelm-gui/src/trash/dialog/tests.rs:1638-1659,1694-1709 and 2244-2252 document the permanent action,
initial focus and dispatch. No change to the Trash targets is needed. The existing live-target test at
layers_tests.rs:581-611 explicitly arms the answer before racing Enter. Synthesis: retained highest because the shipped
Linux input paths are independent. Cargo.lock:16-17,54-55 pins accesskit_unix 0.22.1
(src/atspi/interfaces/component.rs:63-64 exposes GrabFocus) and accesskit_atspi_common 0.19.1 (src/node.rs:1098-1105
sends Focus for a currently valid node). vendor/gpui_platform_linux/src/linux/wayland/window.rs:2312-2325,2351-2354
forwards this into GPUI's queue. It need only be valid when sent. An already running UI draw can finish replacing the
map before the foreground task consumes that request. A separate ordinary fresh keyboard press comes via
vendor/gpui_platform_linux/src/linux/wayland/client.rs:2263-2284. No need for the accessibility adapter to generate
Enter or for the user to misread a stale warning. The armed confirmation is still valid and visible, so its frozen
target check does not prevent accidental activation. This is a gap in the promised guard, not evidence that IME text
reaches the removed row.

Suggested bucket: highest, an unintended confirmation could remove user work. Confidence: likely, depends on the
platform delivering Focus for a disappearing control around a redraw while a destructive question remains armed. The
asynchronous queue and missing guard are established in source.

Possible coverage: R-5NHH8, but R-YT23K preserves explicitly named guards.

Clarification: Conditional production path verified by source. This supersedes the uncertainty about whether the
platform can deliver the request. accesskit_unix 0.22.1 src/context.rs:55-68 runs the bus executor on its own thread.
vendor/gpui/src/window.rs:4519,4616-4640 begins rebuilding the map before publishing the replacement tree. During that
draw GrabFocus can therefore name a still-published row even as the foreground removes it (session.rs:349-362 and
session_list.rs:46-50,1086 onward synchronize listings independently of Trash). The foreground consumes the queued ID
after the draw. No stale-node support by the client is required. R-XBPQ5 explicitly covers the first intercepted key
after a rejection. trash/dialog.rs:211-235,278-306 binds confirmation to frozen batches and calls delete_batches on
acceptance. An unrelated row disappearing need not invalidate those batches. Highest remains a potential consequence
only. Actual timing, whether a particular screen reader issues that request, user intent for an independent fresh Enter
before settlement, and resulting loss were not observed.

### Additional evidence from navigation-4/c4

Duplicate in focus-3, outside navigation changes. Wayland window.rs:2312-2354 forwards AccessKit actions, client.rs:2263
supplies fresh keys independently. session_list/row.rs:605 and vendor/gpui/src/elements/div.rs:3800 expose Focus.
vendor/gpui/src/window.rs:2106-2134,2198-2202 queues it. window/a11y.rs:285 clears the map during redraw. window.rs:8350
then skips the filter entirely for a vanished row. focus.rs:912-926,525-531 and actions.rs:707-725 cannot suppress that
racing Enter. R-XBPQ5 expressly covers rejection even with retained visible focus. R-YNKQ8 and
trash/dialog/tests.rs:1638-1659 allow confirmation of Delete all, hence possible highest for permanent loss. R-4PAGG
instead starts bulk sandbox or container Delete and individual Trash row Delete on Cancel. Timing inferred from source,
no execution.
