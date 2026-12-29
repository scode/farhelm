# A fresh Escape after Close can dismiss Settings before the refused save appears

Reviewed commit: 1c94f4c3d55fb17e9caed970baa9dcf1af4a93a8

## TLDR

After a failed checkout save leaves no edit, pressing Close and then Escape quickly can close Settings without ever
showing why the save failed.

## Details

Review misc-1/l3 at 1c94f4c3d55fb17e9caed970baa9dcf1af4a93a8

At range end, take the clean off-page refusal used in crates/gui/farhelm-gui/src/settings/tests.rs:7328–7362. Close
selects Checkouts and stays open (settings/editing.rs:1734–1741). A fresh Escape before presentation makes
vendor/gpui/src/window.rs:7254–7257 draw the dirty window before dispatch. settings.rs:2323 calls
settings/editing.rs:1409–1410 and drops the refusal immediately. Escape invokes settings.rs:320–326 and now gets
Dismissal::Close with no edits. Drawing for dispatch does not present the frame (prompt.rs:1455–1474). The test sends
two mouse clicks before redraw, missing the key-triggered draw. Keep the refusal until presentation using a matching
page and refusal generation, and check this mixed input path. R-NS0X3 requires the page on screen. R-6EQWQ's draw
wording is weaker and should be reconciled.

Suggested bucket: other, rare missed error with no lost draft. Confidence: confirmed from source, no runtime
observation.

Possible coverage: R-6EQWQ describes draw but gives no acceptance of closing before presentation.

### Related report from settings-4/f3

Settings can close before the user sees why a checkout save failed.

Review settings-4/f3 at 1c94f4c3d55fb17e9caed970baa9dcf1af4a93a8 extended to closing Save by
15cb208d8d0a210010c1269da05a4d7abaabf75d.

The changed R-6EQWQ in crates/gui/farhelm-gui/src/settings/INTERNALS.md says drawing retires a refusal, weaker than
CONTRACT/settings-and-preferences.md:531-536 requiring it on screen. The same path as misc-1 l3 now covers closing
saves. Under crates/gui/farhelm-gui/src, settings/editing.rs:1262-1265 records the refusal. After matching reload,
1387-1405 and 1734-1741 hold the first Close. A fresh Escape can force a draw before dispatch
(vendor/gpui/src/window.rs:7254-7257), clearing the record in settings.rs:2323 and settings/editing.rs:1409-1410 before
presentation. Align R-6EQWQ with R-NS0X3 and retire only the corresponding refusal once the page has been shown per
prompt/CONTRACT.md:219-233. Trace Close then Escape before presentation as well as two mouse clicks.

Suggested bucket: other, rare hidden error with clean draft. Confidence: confirmed from source only.

Possible coverage: misc-1 l3 is the same defect. Consolidate there with the spec mismatch and closing Save case. This is
separate from f1.
