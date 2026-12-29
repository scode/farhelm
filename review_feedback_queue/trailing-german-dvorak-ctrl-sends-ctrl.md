# German Dvorak Ctrl+? sends the Ctrl+/ byte to a live Wayland terminal

Reviewed commit: 0adc114365dbbf98cab8f13c6d64eb3bcda08fd5

## TLDR

On German Dvorak, Ctrl+? can now undo input in a shell or editor that uses Ctrl+/ for Undo.

## Details

Review terminal-1/l1 at 0adc114365dbbf98cab8f13c6d64eb3bcda08fd5

Upgraded from likely because the installed XKB source establishes a production layout. The earlier French AZERTY example
remains withdrawn. XKB symbols/de:309–336 defines de(dvorak) with question on unshifted AD11 and slash separately on
AD12. keycodes/evdev:33 maps AD11 to 34. types/basic:14–19 selects level two with Shift, not Control. In a focused live
terminal with no active composition, capture or overriding voice shortcut,
vendor/gpui_platform_linux/src/linux/wayland/client.rs:2214–2222,2263–2269 passes native Shift false and the XKB label.
vendor/gpui_platform_linux/src/linux/platform.rs:1530 uses Keysym::question directly, independent of printable key_char.
crates/gui/farhelm-gui/src/actions.rs:1849 needs Ctrl+Shift for AD11 and physical Help needs Shift on a different
position. No Ctrl+? terminal binding at :1445. terminal/attached.rs:1512–1516,2493–2502 routes this as program input.
crates/gui/farhelm-input-mapping/src/keys.rs:424 maps both / and ? to 191. Native handling at :184 clears inferred
Shift. The slash-specific branch at :193 cannot distinguish them downstream. Lines 519–520 and
crates/farhelm-supervisor/src/grid_input.rs:485–494 now send 0x1f where 191 previously sent nothing. Compare AD11 and
AD12 with crates/gui/farhelm-input-mapping/src/tests.rs:1035–1036, which only cover shifted US ?. Preserve inferred
Shift for Ctrl+? or gate 191 on logical slash. R-CAP7W, R-PT2FR. Independent of GUI Undo and Launch.

Suggested bucket: other, uncommon layout-specific chord. Confidence: confirmed conditional production route by source
only. No runtime observation. The receiving program decides whether 0x1f undoes input. No established loss of work.

Possible coverage: none
