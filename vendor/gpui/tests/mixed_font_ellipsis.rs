// Modified for Farhelm: added by the mixed-font-ellipsis patch layer.
//! Where a one-line text drawn in two font families is cut for its end ellipsis.

use std::{borrow::Cow, sync::Arc};

use gpui::{
    Bounds, Context, DevicePixels, Font, FontId, FontMetrics, FontRun, GlyphId, IntoElement,
    LineLayout, NoopTextSystem, ParentElement as _, Pixels, PlatformTextSystem, Render,
    RenderGlyphParams, Result, ShapedGlyph, ShapedGlyphs, ShapedRun, SharedString, Size,
    Styled as _, StyledText, TestAppContext, TestDispatcher, TextRenderingMode, Window, div, font,
    point, px,
};

const NARROW: FontId = FontId(1);
const WIDE: FontId = FontId(2);
/// Every character is a quarter of the font size wide in the narrow family and the whole font size in the wide one.
fn em_fraction(font: FontId) -> f32 {
    if font == WIDE { 1.0 } else { 0.25 }
}

/// Two families with very different widths, so that measuring a line in the wrong one gives a visibly wrong cut. The
/// test platform's own text system gives every font the same width and could not tell.
struct TwoWidths(NoopTextSystem);

impl PlatformTextSystem for TwoWidths {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        self.0.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        vec!["Narrow".into(), "Wide".into()]
    }
    fn font_id(&self, font: &Font) -> Result<FontId> {
        Ok(if font.family == "Wide" { WIDE } else { NARROW })
    }
    fn font_metrics(&self, font: FontId) -> FontMetrics {
        self.0.font_metrics(font)
    }
    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> Result<Bounds<f32>> {
        self.0.typographic_bounds(font, glyph)
    }
    fn advance(&self, font: FontId, _: GlyphId) -> Result<Size<f32>> {
        let units = self.0.font_metrics(font).units_per_em as f32;
        Ok(gpui::size(units * em_fraction(font), 0.))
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
        let mut layout = self.0.layout_line(text, font_size, runs);
        let (mut x, mut start) = (px(0.), 0);
        layout.runs.clear();
        for run in runs {
            let mut glyphs = ShapedGlyphs::default();
            for (offset, _) in text[start..start + run.len].char_indices() {
                glyphs.push(ShapedGlyph {
                    id: GlyphId(1),
                    position: point(x, px(0.)),
                    index: start + offset,
                    is_emoji: false,
                });
                x += font_size * em_fraction(run.font_id);
            }
            layout.runs.push(ShapedRun {
                font_id: run.font_id,
                glyphs,
            });
            start += run.len;
        }
        layout.width = x;
        layout
    }
    fn recommended_rendering_mode(&self, font: FontId, size: Pixels) -> TextRenderingMode {
        self.0.recommended_rendering_mode(font, size)
    }
}

/// "Flags " in the narrow family, which the line inherits, then a value in the wide one, in 100 px at 10 px text.
struct Summary(&'static str);

impl Render for Summary {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut style = window.text_style();
        style.font_family = "Narrow".into();
        let words = style.to_run("Flags ".len());
        let mut value = style.to_run(self.0.len());
        value.font = font("Wide");
        div()
            .w(px(100.))
            .font_family("Narrow")
            .text_size(px(10.))
            .truncate()
            .child(
                StyledText::new(SharedString::from(format!("Flags {}", self.0)))
                    .with_runs(vec![words, value]),
            )
    }
}

/// The one line [`Summary`] painted for `value`, with its painted width.
fn painted(value: &'static str) -> (SharedString, Pixels) {
    let mut cx = TestAppContext::build_with_text_system(
        TestDispatcher::new(0),
        None,
        Arc::new(TwoWidths(NoopTextSystem)),
    );
    let (_, cx) = cx.add_window_view(|_, _| Summary(value));
    cx.update(|window, _| window.set_driver_enabled(true));
    cx.run_until_parked();
    let texts: Vec<_> = cx.update(|window, _| {
        window
            .driver_nodes()
            .iter()
            .flat_map(|node| node.texts.clone())
            .collect()
    });
    assert_eq!(texts.len(), 1, "one painted line: {texts:?}");
    (texts[0].text.clone(), texts[0].bounds.size.width)
}

/// Why: a template summary mixes interface words with monospace flags. Measured in the inherited narrow font, the cut
/// lands far too late and the ellipsis is painted outside the clip, so the text looks complete when it is not.
///
/// Specified: the cut is the longest prefix whose line, drawn in its real fonts with the ellipsis, fits. "Flags " is
/// 15 px and each wide character and the ellipsis 10 px, so seven fit in 100 px. When seven characters end inside a
/// grapheme cluster, the whole cluster goes.
#[test]
fn a_two_family_line_is_cut_where_its_own_fonts_fit() {
    assert_eq!(
        painted("wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww"),
        ("Flags wwwwwww…".into(), px(95.))
    );
    let accented =
        "e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}e\u{301}";
    assert_eq!(
        painted(accented),
        ("Flags e\u{301}e\u{301}e\u{301}…".into(), px(85.))
    );
}
