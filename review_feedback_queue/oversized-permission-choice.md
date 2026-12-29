# Enter silently keeps scrolling a permission choice that cannot fit in either menu

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

In a short pane a visible permission menu can keep ignoring Enter without telling the user to enlarge it.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review approval-ui/l3 at `crates/gui/farhelm-gui/src/direct_agent/slash.rs:2218`.

At 9fd2195358, crates/gui/farhelm-gui/src/direct_agent/slash.rs:125,1868,2479 admits a menu with 44 px available and 12
px padding per edge. The choice has a title and wrapped explanation plus scope (1335-1400, see
crates/farhelm-supervisor/src/direct_agent/codex/policy.rs:260-280). When taller than the viewport no scroll can satisfy
slash.rs:2299-2306. Lines 2204-2220 only request another scroll via 1787-1797. The strip similarly admits 64 px at
view/settings_menu.rs:88 and only scrolls at 603-632. R-QHC43 requires revealing the row or explaining why that cannot
happen. Compare the measured item and viewport heights and explain the need for more room in both menus while retaining
the full visibility check. The partial-row test at tests/slash_menu.rs:612 assumes the row fits after scrolling.
Synthesis revision: Resizing is not always enough. Both panels cap at 460 px (slash.rs:2486 and
view/settings_menu.rs:963), independent of the window minimum R-A373P. ACP accepts mode names up to 1024 bytes
(crates/farhelm-supervisor/src/direct_agent/acp.rs:490-492,7970-7975, transcript.rs:97 and antigravity.rs:119-134). At
17 px per line, even 28 wrapped lines exceed that cap. See slash.rs:1394-1430 for the narrow title beside the estimate,
and host_text.rs:470-475 for wrapping. Keep the R-P2EH0 guard and provide a visible explanation even when resizing
cannot help. No claim about the frequency of long native labels.

Reviewer priority — other, a size-dependent usability failure with a resize workaround. Confidence: confirmed by source,
no runtime observation.

Possible overlap — R-51AQN requires withholding activation but does not waive R-QHC43's explanation.

Review agy/f1 at `crates/gui/farhelm-gui/src/direct_agent/slash.rs:2304`.

Related commit `a54c031a3f46bf7c7c77df22d0ee308fd375c410`.

Extension of approval-ui/l3 introduced by #7232. crates/gui/farhelm-gui/src/direct_agent/slash.rs:491-498 uses Restore
for a changed mode. Lines 2713-2719,2803-2808 wrap its disclosure beside the origin pill. With room above the 44 px
minimum (125,1868) but insufficient for the wrapped text, 2299-2306 explicitly exclude Restore from oversized-row
activation. At 2191-2221 every Enter scrolls without explaining why the row cannot fit. Unlike choices there is no strip
alternative for /clear. Keep full visibility and explain the need to resize. Check an oversized restore row separately
from a partially scrolled row.

Reviewer priority — other, requires resizing. Confidence: confirmed by source inspection only.

Possible overlap — approval-ui/l3 shares the scroll path. Include Restore in that fix. R-QHC43 and R-51AQN require
disclosure.

Revision after comparing approval-ui/l3. Restore takes the command height cap (slash.rs:117,2440-2461,2486), not the 460
px choice cap. A long name at 2713-2719 can therefore exceed even the maximum available height. Offer a way to read the
whole disclosure and confirm it, since resizing alone may not help. Consolidate under approval-ui/l3.
