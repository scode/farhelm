// Modified for Farhelm: added by the right-to-left-wrap patch layer.
//! How wrapped rows are put together for text whose glyphs are not drawn in the order it is read.

use std::{borrow::Cow, sync::Arc};

use gpui::{
    Bounds, DevicePixels, Empty, Font, FontId, FontMetrics, FontRun, GlyphId, LineLayout,
    NoopTextSystem, Pixels, PlatformTextSystem, RenderGlyphParams, Result, ShapedGlyph,
    ShapedGlyphs, ShapedRun, SharedString, Size, TestAppContext, TestDispatcher, TextRenderingMode,
    TextRun, WrapBoundary, WrappedLine, font, point, px,
};

/// Every character but a mark and an isolate control is as wide as the font size, which is this but in
/// `a_line_is_not_wrapped_at_its_own_width`.
const ADVANCE: f32 = 10.;
/// How far right of its letter's left edge a mark is drawn.
const MARK_OFFSET: f32 = 3.;
const LETTER: GlyphId = GlyphId(1);
const MARK: GlyphId = GlyphId(2);

/// A text system with a toy bidirectional algorithm. Capitals stand for right-to-left letters, and a `*` for a mark on
/// the letter before it. A text that starts with a capital is a right-to-left paragraph, and its glyphs are listed from
/// the right edge with falling positions, as the Linux engine lists them. Any other text is listed from the left.
struct CapitalsRunLeft(NoopTextSystem);

/// Reverses each stretch that begins and ends with a character of `kind` and holds only those and neutral ones.
fn reverse_stretches(clusters: &mut [(usize, Vec<char>)], kind: fn(&char) -> bool) {
    let mut at = 0;
    while at < clusters.len() {
        let mut end = at;
        for (ix, (_, chars)) in clusters.iter().enumerate().skip(at) {
            if kind(&chars[0]) {
                end = ix + 1;
            } else if ix == at || chars[0].is_alphabetic() {
                break;
            }
        }
        clusters[at..end].reverse();
        at = end.max(at + 1);
    }
}

impl PlatformTextSystem for CapitalsRunLeft {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        self.0.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        vec!["Words".into(), "Code".into()]
    }
    fn font_id(&self, font: &Font) -> Result<FontId> {
        Ok(FontId(if font.family == "Code" { 2 } else { 1 }))
    }
    fn font_metrics(&self, font: FontId) -> FontMetrics {
        self.0.font_metrics(font)
    }
    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> Result<Bounds<f32>> {
        self.0.typographic_bounds(font, glyph)
    }
    fn advance(&self, font: FontId, glyph: GlyphId) -> Result<Size<f32>> {
        self.0.advance(font, glyph)
    }
    fn glyph_for_char(&self, font: FontId, character: char) -> Option<GlyphId> {
        self.0.glyph_for_char(font, character)
    }
    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        self.0.glyph_raster_bounds(params)
    }
    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        self.0.rasterize_glyph(params, bounds)
    }
    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        let mut clusters: Vec<(usize, Vec<char>)> = Vec::new();
        for (index, char) in text.char_indices() {
            match clusters.last_mut() {
                Some((_, letter)) if char == '*' => letter.push(char),
                _ => clusters.push((index, vec![char])),
            }
        }
        let from_right = text.starts_with(|char: char| char.is_uppercase());
        if from_right {
            clusters.reverse();
            reverse_stretches(&mut clusters, char::is_ascii_lowercase);
        } else {
            reverse_stretches(&mut clusters, char::is_ascii_uppercase);
        }

        let mut layout = self.0.layout_line(text, font_size, runs);
        layout.runs.clear();
        let mut x = 0.;
        let mut glyphs = Vec::new();
        for (index, chars) in clusters {
            // The mark comes first, as in real right-to-left text.
            for char in chars.iter().rev() {
                let mark = *char == '*';
                glyphs.push(ShapedGlyph {
                    id: if mark { MARK } else { LETTER },
                    position: point(px(x + if mark { MARK_OFFSET } else { 0. }), px(0.)),
                    index,
                    is_emoji: false,
                });
            }
            if !matches!(chars[0], '\u{2066}'..='\u{2069}') {
                x += f32::from(font_size);
            }
        }
        if from_right {
            glyphs.reverse();
        }
        for glyph in glyphs {
            let mut end = 0;
            let font_id = runs
                .iter()
                .find(|run| {
                    end += run.len;
                    glyph.index < end
                })
                .unwrap()
                .font_id;
            match layout.runs.last_mut() {
                Some(run) if run.font_id == font_id => run.glyphs.push(glyph),
                _ => layout.runs.push(ShapedRun {
                    font_id,
                    glyphs: ShapedGlyphs::from_vec(vec![glyph]),
                }),
            }
        }
        layout.width = px(x);
        layout
    }
    fn recommended_rendering_mode(&self, font: FontId, size: Pixels) -> TextRenderingMode {
        self.0.recommended_rendering_mode(font, size)
    }
}

/// `text` wrapped after `columns` characters, on at most `max_lines` rows. The bytes in `code` are in a second font.
fn wrapped(
    text: &str,
    columns: usize,
    max_lines: Option<usize>,
    code: std::ops::Range<usize>,
) -> WrappedLine {
    let width = px(columns as f32 * ADVANCE);
    wrapped_at(text, ADVANCE, width, max_lines, code)
}

/// `text` wrapped at `width`, with characters that are `advance` wide.
fn wrapped_at(
    text: &str,
    advance: f32,
    width: Pixels,
    max_lines: Option<usize>,
    code: std::ops::Range<usize>,
) -> WrappedLine {
    let mut cx = TestAppContext::build_with_text_system(
        TestDispatcher::new(0),
        None,
        Arc::new(CapitalsRunLeft(NoopTextSystem)),
    );
    let (_, cx) = cx.add_window_view(|_, _| Empty);
    let run = |len, family: &'static str| TextRun {
        len,
        font: font(family),
        ..Default::default()
    };
    let runs = [
        run(code.start, "Words"),
        run(code.len(), "Code"),
        run(text.len() - code.end, "Words"),
    ];
    let mut lines = cx.update(|window, _| {
        window
            .text_system()
            .shape_text(
                SharedString::from(text.to_owned()),
                px(advance),
                &runs,
                Some(width),
                max_lines,
            )
            .unwrap()
    });
    assert_eq!(lines.len(), 1, "one paragraph");
    lines.remove(0)
}

/// What each row of `line` shows from left to right, without isolate controls. Checks that every glyph stands where
/// GPUI's painting expects it: a row starts at the glyph it breaks at, and the letters follow without gaps.
fn rows(line: &WrappedLine) -> Vec<String> {
    let mut rows = vec![String::new()];
    let (mut start, mut column) = (px(0.), 0);
    for (run_ix, run) in line.runs().iter().enumerate() {
        for (glyph_ix, glyph) in run.glyphs.iter().enumerate() {
            if line
                .wrap_boundaries()
                .contains(&WrapBoundary { run_ix, glyph_ix })
            {
                rows.push(String::new());
                (start, column) = (glyph.position.x, 0);
            }
            let row = rows.last_mut().unwrap();
            let x = f32::from(glyph.position.x - start);
            if glyph.id == MARK {
                assert_eq!(
                    x,
                    (column - 1) as f32 * ADVANCE + MARK_OFFSET,
                    "a mark in {row:?}"
                );
                row.push('*');
                continue;
            }
            assert_eq!(x, column as f32 * ADVANCE, "after {row:?}");
            let char = line.text[glyph.index..].chars().next().unwrap();
            if !matches!(char, '\u{2066}'..='\u{2069}') {
                row.push(char);
                column += 1;
            }
        }
    }
    rows
}

/// Why: GPUI shaped such a paragraph as one line and cut it from the left. The first row then held the last words, and
/// where the engine lists the glyphs from the right, most of the text was drawn outside its box.
///
/// Specified: each row holds the words read next, as many as fit, and only within a row do capitals run from right to
/// left. The blanks a row ends with stand at its right end, also with an isolate's end after them. This holds in a
/// right-to-left paragraph and in a left-to-right one, and a mark stays on its letter.
#[test]
fn rows_hold_the_words_in_the_order_they_are_read() {
    for (text, expected) in [
        ("ONE TWO SIX", vec!["OWT ENO ", "XIS"]),
        ("ONE of TWO SIX", vec!["of ENO ", "XIS OWT"]),
        ("say ONE TWO now SIX", vec!["say ENO ", "OWT now ", "XIS"]),
        ("say ONE TWO* now", vec!["say ENO ", "O*WT now"]),
        ("ONE TWO* SIX", vec!["O*WT ENO ", "XIS"]),
        ("ONE TWO SIX \u{2069}", vec!["OWT ENO ", "XIS "]),
        ("ONETWOSIXTEN", vec!["ISOWTENO", "NETX"]),
    ] {
        assert_eq!(rows(&wrapped(text, 8, None, 0..0)), expected, "{text:?}");
    }
}

/// Text that already runs from left to right is wrapped as upstream does, on the very line the engine shaped. So is a
/// line that fits on one row: its glyphs are painted by their positions, whatever order they are listed in.
#[test]
fn other_lines_stay_as_they_were_shaped() {
    let line = wrapped("one two six", 8, None, 0..0);
    assert_eq!(rows(&line), ["one two ", "six"]);
    assert_eq!(
        line.wrap_boundaries(),
        [WrapBoundary {
            run_ix: 0,
            glyph_ix: 8
        }]
    );
    let line = wrapped("ONE TWO", 8, None, 0..0);
    let positions = line.runs()[0]
        .glyphs
        .iter()
        .map(|glyph| f32::from(glyph.position.x));
    assert_eq!(
        positions.collect::<Vec<_>>(),
        [60., 50., 40., 30., 20., 10., 0.],
        "listed from the right edge, as the engine did"
    );
}

/// Why: an element sized to its text wraps it at the width the shaper reported, rounded up to a whole pixel, which can
/// add nothing. Widths that are added up again in another order can come out a little larger, and a Hebrew label would
/// then lose its last letter to a second row.
///
/// Specified: a line of any length wrapped at its own width stays on one row. The premise is that for some of these
/// lengths, adding up the letters' widths from the other end gives more than the line's width.
#[test]
fn a_line_is_not_wrapped_at_its_own_width() {
    let advance = 7.8_f32;
    let mut inexact = 0;
    for letters in 2..40 {
        let mut edges = vec![0.];
        for _ in 0..letters {
            edges.push(edges.last().unwrap() + advance);
        }
        let width: f32 = *edges.last().unwrap();
        let added_up = edges
            .windows(2)
            .rev()
            .fold(0., |sum, edge| sum + (edge[1] - edge[0]));
        inexact += usize::from(added_up > width);
        let line = wrapped_at(&"A".repeat(letters), advance, px(width), None, 0..0);
        assert_eq!(line.unwrapped_layout.width, px(width), "the premise");
        assert!(line.wrap_boundaries().is_empty(), "{letters} letters");
    }
    assert!(inexact > 0, "the premise: some widths don't add up");
}

/// Specified: a limit on the rows leaves the rows it shows as they are without one. The last of them starts with the
/// same words and runs on to its right, where the box clips it.
#[test]
fn a_row_limit_cuts_off_the_words_read_last() {
    let text = "say ONE TWO now SIX";
    for (max_lines, expected) in [
        (3, vec!["say ENO ", "OWT now ", "XIS"]),
        (2, vec!["say ENO ", "OWT now XIS"]),
        (1, vec!["say ENO OWT now XIS"]),
    ] {
        assert_eq!(rows(&wrapped(text, 8, Some(max_lines), 0..0)), expected);
    }
}

/// Specified: a word keeps its font when its row is put together, and the text under a point in the second row is the
/// text drawn there.
#[test]
fn rebuilt_rows_keep_fonts_and_answer_for_points() {
    let text = "say ONE TWO now";
    let two = text.find("TWO").unwrap()..text.find(" now").unwrap();
    let line = wrapped(text, 8, None, two.clone());
    assert_eq!(rows(&line), ["say ENO ", "OWT now"]);
    for run in line.runs() {
        for glyph in &run.glyphs {
            assert_eq!(run.font_id == FontId(2), two.contains(&glyph.index));
        }
    }
    let under = |column: f32| {
        line.index_for_position(point(px((column + 0.5) * ADVANCE), px(30.)), px(20.))
    };
    let shown: Vec<_> = (0..7).map(|column| under(column as f32)).collect();
    let expected = [10, 9, 8, 11, 12, 13, 14].map(Ok);
    assert_eq!(shown, expected);
    assert!(under(7.).is_err(), "past the end of the row");
}
