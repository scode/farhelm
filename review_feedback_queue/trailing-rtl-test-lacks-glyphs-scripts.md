# RTL test lacks glyphs for both scripts, no demonstrated style-related line count difference

Reviewed commit: d4e290bc132d396432623bd84c0c436e2e8a7a11

## TLDR

The table test can catch changes to line breaks, but cannot check wrapping with actual Hebrew or Arabic letters.

## Details

Review terminal-5/f2 at d4e290bc132d396432623bd84c0c436e2e8a7a11

Narrowing after navigation-1’s revision. Matching terminal advances make the style change alone insufficient evidence of
an incorrect count. The independent missing script coverage is established by the fonts themselves.
columns.rs:717–746,1190–1202. host_text.rs:676–701 takes two raw scalars, not a start offset. The bold prefix is מח in
מחק and ير in يرجى, four UTF-8 bytes in each case, hence bytes 3..7 after the three-byte LRI (1005–1016). Neither sample
needs escaping there. The measured line uses styled runs (1085–1118). The expected line count shapes one regular run
across the entire string for widths 4–60 and 116–132, even though the intermediate shaped text had styles. Compare
equivalent runs after column breaks and check the same styled string with the production wrapper. The bundled-only
Cosmic harness (696–702) cannot demonstrate system fallback behavior. Extension after checking font metadata. The seven
bundled faces in assets.rs:123–154 all omit U+05DE, U+05D7, U+064A and U+0631. Static fc-query character sets jump from
052F to 0E3F in all three Inter faces and from 04F5 to 0AEA in all four JetBrains faces. Thus the harness can check bidi
ordering and breaks with missing glyphs but cannot measure the width of those letters or actual Arabic joining.
host_text.rs:3227–3276 checks consecutive source offset ranges across rows, and :3188–3224,3286–3312 infer horizontal
placement from glyph offsets within half a pixel. Neither supplies the missing typefaces to the columns test. Use test
fonts covering both scripts. No shaping or rendering run.

Suggested bucket: other, test oracle only. Confidence: confirmed fixture limitation only. No differing rendered line
count established.

Possible coverage: navigation-1 l5, same issue
