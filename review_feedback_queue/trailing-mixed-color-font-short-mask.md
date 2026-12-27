# Linux can lose ordinary monochrome glyphs from mixed color fonts because the renderer uploads a short mask

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

On Linux, a symbol supplied by a color font can disappear even when that font has a valid ordinary outline for it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `dependencies-1/l6` at `vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs:504-511`.

Cargo.toml:294-297 picks the new renderer. vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs:584,805,1186-1191 marks
every glyph in a fallback face containing COLR, CBDT or sbix as emoji. The predecessor only recognized NotoColorEmoji.
For an outline-only glyph with nonzero bounds in such a mixed face, lines 536-557 fall through to Outline.
vendor/gpui/src/text_system/line.rs:739-740 and window.rs:5997-6010 force subpixel rendering off. Swash 0.2.10
src/scale/mod.rs:849-882 therefore returns an alpha mask. cosmic_text_system.rs:504-511 leaves it at one byte per pixel,
while vendor/gpui/src/platform.rs:1902-1907 chooses Polychrome and
vendor/gpui_renderer_wgpu/src/wgpu_atlas.rs:441-445,507-553,640-665 uploads with four bytes per pixel. Follow
crates/gui/farhelm-gui/src/terminal.rs:1375 through vendor/gpui/src/platform.rs:2037-2045 to wgpu-core 31.0.1
src/device/queue.rs:1169-1173, which validates the submitted data length. This further source check confirms the upload
error, not an app crash. Compare the buffer length and row stride for any nonempty monochrome outline in a mixed face.
Fixture review clarifies coverage. cosmic_text_system.rs:1230-1289 can, given the upstream test fonts missing here (l7),
catch the old name-based classifier and wrong bounds. vendor/gpui/test_fonts/make_test_color_font.py:28-36,67-68 maps A
to a layered COLRv0 glyph and m to an empty space. No mapped nonempty monochrome outline reaches the fallback, and the
test never checks upload bytes. Classify color per glyph or route fallback masks to the monochrome atlas with text
color, and assert the byte counts. Distinct from a missing COLRv1 paint implementation.

Suggested bucket: other, font-dependent display failure.

Confidence: confirmed source format mismatch, no execution or claim about prevalence.

Possible cover: Same issue as wgpu-1/l1, merge as one finding. This record adds the terminal caller, wgpu-core length
validation and the distinction from absent COLRv1 paint data. The commit mentions COLRv1 emoji, but this also affects
plain outlines on mixed faces.

Proposed drop: none.

### dependencies-1/l5 — Linux COLRv1 regression with a usable fallback outline overlaps l6. Paint-only limitation predates #6052

`vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs:536-557`

Commit `4807269dc35b24926d0978906709890a7981b099` explicitly calls failure with some COLRv1 emoji new.

A Linux user can lose an emoji that previously appeared in monochrome.

Comparing the parent vendor/gpui-pre-wgpu/src/cosmic_text_system.rs:533-554,810-821,1202-1205 with
vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs:536-557,805,1186-1195 narrows the introduction. A COLRv1 face other
than NotoColorEmoji used to take the ordinary bitmap or outline route. With a v1-only paint graph and a usable fallback
outline, Swash 0.2.10 src/scale/color.rs:24-50 cannot find a v0 layer record. The new color route falls through to that
outline but supplies its alpha mask to the color atlas (l6). This establishes a new regression class consistent with the
commit, without identifying the author's particular font. With neither bitmap nor usable outline, the old renderer
already lacked the v1 paint path and returned an error or empty image. Lines 465-476 now also convert no image to empty
bounds. The original claim of an independently new paint-only omission is withdrawn. Verify by comparing the same
glyph's source selection and atlas format. Preserve ordinary fallback painting or implement v1 paints. R-PT2FR does not
accept this divergence.

Suggested bucket: other, font-dependent.

Confidence: confirmed conditional source path, exact font in the commit unverified. No execution.

Possible cover: l6 and wgpu-1/l1 for the short upload. #6052 acknowledges COLRv1 loss and defers a fix. No explicit spec
exception.

Proposed drop: none. Merge overlapping evidence with l6.

### wgpu-1/l1 — Mixed color fonts can lose ordinary glyphs on Linux

`vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs:805`

Commit `4807269dc35b24926d0978906709890a7981b099`

A font with some color symbols can make its ordinary monochrome characters disappear.

cosmic_text_system.rs:795-806,1186-1196 flags every glyph of a COLR/CBDT/sbix face as emoji, expanding beyond
NotoColorEmoji. vendor/gpui/src/text_system/line.rs:739 and window.rs:5997-6019,1517-1526 select emoji with subpixel
off, hence Polychrome (platform.rs:1905-06). When a glyph only has an ordinary outline, cosmic_text_system.rs:536-554
falls back to Outline with Alpha. Swash scale/mod.rs:849-880 yields Mask, returned as one byte per pixel at :504-511.
wgpu_atlas.rs:520-550 uploads with four bytes per pixel, so the data is short. The new test at :1231 checks only bounds,
including an empty glyph. Verify with a mixed face with a nonempty monochrome outline and check uploaded length.
Classify by glyph and route plain outlines through normal foreground painting.

Synthesis: Both lockfiles select Swash 0.2.10. Its scale/color.rs:24-50 reads legacy base records only. Parent
vendor/gpui-pre-wgpu/src/cosmic_text_system.rs:533-554,810-821,1202-05 used regular outlines outside NotoColorEmoji.
Thus a v1-only paint graph with a drawable plain outline can now hit the short mask, while a paint-only glyph with no
bitmap or outline lacked a render path already. No claim about which specific font the commit observed.

Suggested bucket: other, limited to mixed faces and particular glyphs

Confidence: confirmed source mismatch for mixed faces, prevalence among installed fallback fonts unknown

Possible cover: dependencies-1/l6 duplicates this. Merge the drawable-outline subset of dependencies-1/l5 here too.
Commit #6052 acknowledges COLRv1 loss but no spec acceptance.

Proposed drop: none

### Related checks

linux-1/l8 (vendor/gpui_platform_linux/src/linux/platform.rs:129). No independent Linux platform defect or highest
impact. vendor/gpui_platform_linux/src/linux/text_system.rs:1 selects the renamed CosmicTextSystem. Both locks use
cosmic-text 0.19.0 and Swash 0.2.10. Compare 4807269dc^:vendor/gpui-pre-wgpu/src/cosmic_text_system.rs:466-559,810,1202
with vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs:465-476,504-557,805,1186-1191. For the same v1-only glyph with
neither bitmap nor ordinary outline, neither prior source list could render it. The old error becomes empty bounds. The
commit's report alone does not establish a new failure for that case. For mixed faces other than NotoColorEmoji the new
face-wide test changes an ordinary outline from normal rendering to the emoji atlas. That is a concrete introduction for
dependencies-1/l6 and can also explain a blank in a COLRv1 font with an ordinary fallback. Keep the two mechanisms
distinct.

drawing-2/c1 (vendor/gpui/src/window.rs:6008). Not highest. A separate scene regression is refuted by
window.rs:5997–6029. Empty bounds produce no sprite, and any upload happens before the scene receives a tile. Parent
vendor/gpui-pre-wgpu/src/cosmic_text_system.rs:533–554,1202–1205 already lacked a dedicated COLRv1 graph source. Commit
4807269dc newly sends non-Noto mixed fonts through the color route at
vendor/gpui_renderer_wgpu/src/cosmic_text_system.rs:805,1186–1195. Outline fallback at 536–557 with alpha output at
504–511 explains the short mask. Merge evidence with dependencies-1/l6 and wgpu-1/l1. The specific font behind the
commit note remains unidentified.
