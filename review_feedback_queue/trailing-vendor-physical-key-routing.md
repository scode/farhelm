# Two keyboard rules missing from vendor review

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

Reviews of keyboard support can still miss template and terminal-tab shortcuts on non-US layouts. No runtime failure was
established.

## Details

Partial later fix. The vendor manifest now pins R-93XYS for sequence input. R-1SFYJ and R-T9ZRX are still missing. No
rule accepts incomplete routing. See `vendor/CONTRACT.md` (Module manifest, implements_rules).

### Evidence at the reviewed revision

Partial later fix. The vendor manifest now pins R-93XYS for sequence input. R-1SFYJ and R-T9ZRX are still missing. No
rule accepts incomplete routing. See `vendor/CONTRACT.md` (Module manifest, implements_rules).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `patches-2/l3` at `vendor/CONTRACT.md:3-4`.

Commit `4807269dc35b24926d0978906709890a7981b099` ports these patches and expands the manifest but leaves an inherited
routing gap.

vendor/gpui_platform_macos/src/events.rs:145-155 and vendor/gpui_platform_linux/src/linux/wayland/client.rs:2211-2216
supply identity and Shift. crates/gui/farhelm-gui/src/actions.rs:1598-1603,1673-1694,1710-1735 uses these for digits and
brackets. Additional caller crates/gui/farhelm-gui/src/templates/armed.rs:131 uses bare physical digits, hence this
revision. Pin R-1SFYJ and R-93XYS (CONTRACT/templates-quick-launch.md:77,431-438) and R-T9ZRX
(CONTRACT/terminal-tabs.md:78) at vendor/CONTRACT.md:4. Verify scripts/spec-for --index
vendor/patches/gpui/native-key/gpui-0.3.0.patch includes all three.

Suggested bucket: other, review coverage only.

Confidence: confirmed by source and routing.

Possible cover: none.

Proposed drop: none.
