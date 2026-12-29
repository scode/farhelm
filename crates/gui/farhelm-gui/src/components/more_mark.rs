//! The "N more" mark: how much text a scrolling box or line still holds past its visible edge.
//!
//! GPUI draws no scrollbar for a scrolling element, and a box whose edge falls between two lines looks like one that
//! ends there. On an approval card that let a user allow a command whose last lines they had never seen (R-NXJE0). The
//! mark is drawn beside the text it is about, and says in words how much is still below or to the right.
//!
//! The number is what is left from here on, not the length of the text, so it goes down as the user scrolls and the
//! mark is gone at the end. It answers "have I seen it all?", which a fixed total would keep denying.
//!
//! How much is hidden is known only after layout, from the scroll handle, so an owner draws the mark from the last
//! frame's extent and asks for one more frame when the new one says otherwise (the approval card's `LongText` and
//! `FactLine`). NOTE: that settles only if the mark can't change the extent it reports. An owner gives it room that is
//! there whether or not a mark is drawn in it.

use gpui::{
    App, IntoElement, ParentElement as _, Pixels, RenderOnce, Role, ScrollHandle, SharedString,
    Styled as _, Window, div, px,
};

use super::{HoverHelp, StatusMark};
use crate::theme::Token;

/// A line count for a scroller drawn before the mark. The caller supplies a fixed slot and alignment.
///
/// NOTE: Keep the slot even when the count is zero. If a blank line lets the scroller grow, a layout that
/// alternates between two sizes can keep asking for frames indefinitely. On an approval card the line also
/// counts towards the height at which the region takes the whole window (R-83KZX).
#[derive(IntoElement)]
pub(crate) struct MoreBelow {
    pub(crate) id: SharedString,
    /// App-supplied name of the region, for a screen reader encountering the count on its own.
    pub(crate) of: &'static str,
    pub(crate) scroll: ScrollHandle,
    /// Padding after the last line. Revealing that line can leave the padding offscreen.
    pub(crate) trailing: Pixels,
    /// One line of text. With mixed row heights the count is approximate.
    pub(crate) row: Pixels,
    pub(crate) ink: Token,
}

impl RenderOnce for MoreBelow {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let row = window.pixel_snap(self.row);
        let lines = move |scroll: &ScrollHandle| rows_below(scroll, self.trailing, row);
        let hidden = lines(&self.scroll);
        div()
            .flex()
            .flex_none()
            .children(more_mark(self.id, self.of, More::Lines(hidden), self.ink))
            // Laid out after the body, so its handle already holds this frame's extent here. The listener runs with
            // the line blank too, which is when it has to notice that there is something to say.
            .on_children_prepainted(move |_, window, cx| {
                if lines(&self.scroll) != hidden {
                    window.defer(cx, |window, _| window.refresh());
                }
            })
    }
}

/// How much text is out of view, in the unit the mark counts it in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum More {
    /// Drawn lines below the visible part. A wrapped line counts once per row, since rows are what the user scrolls by.
    Lines(usize),
    /// Characters right of the visible part of a one-line value.
    Characters(usize),
}

/// The mark for the text called `of`, or nothing when none of it is hidden.
///
/// `of` is the app's own name for the text (a box's label, a fact's), never a host value: it goes into the accessible
/// name, which a screen reader hears apart from the text itself. Characters are drawn short ("123 more"), because the
/// mark then shares a line with the value, and named in full. The hover help names the unit for those who only see it.
///
/// The role is a plain label, not a live status. The number changes with every line scrolled, and a screen reader that
/// read each one out would talk over the text the user is scrolling to.
pub(crate) fn more_mark(
    id: impl Into<SharedString>,
    of: &str,
    more: More,
    ink: Token,
) -> Option<StatusMark> {
    let (count, shown, words, help) = match more {
        More::Lines(count) => {
            let words = format!("{count} more {}", if count == 1 { "line" } else { "lines" });
            (
                count,
                words.clone(),
                words,
                "Scroll down to read the rest".to_owned(),
            )
        }
        More::Characters(count) => {
            let words = format!(
                "{count} more {}",
                if count == 1 {
                    "character"
                } else {
                    "characters"
                }
            );
            let help = format!("Scroll right to read {words}");
            (count, format!("{count} more"), words, help)
        }
    };
    (count > 0).then(|| {
        StatusMark::new(
            id,
            format!("{of}: {words}"),
            HoverHelp::tooltip(help),
            Role::Label,
            shown,
        )
        .ink(ink)
    })
}

/// How many rows of `row` height lie below the visible part of what `scroll` scrolls, a partly visible one included.
///
/// `trailing` is the padding under the last row: with only that out of view, nothing is hidden. Up to a pixel is
/// ignored, as layout rounding leaves that much at the end of a scroll.
pub(crate) fn rows_below(scroll: &ScrollHandle, trailing: Pixels, row: Pixels) -> usize {
    // The offset is negative, down to minus the largest one at the end. A wheel turned past the start leaves it positive
    // until the next layout corrects it, and that must not count as text below.
    let offset = scroll.offset().y.min(px(0.));
    units(scroll.max_offset().y + offset - trailing, row)
}

/// How many units of `unit` size it takes to cover `hidden`, ignoring its last pixel: a unit with just one pixel out of
/// view is a visible one.
pub(crate) fn units(hidden: Pixels, unit: Pixels) -> usize {
    ((hidden - px(1.)) / unit).ceil().max(0.) as usize
}

#[cfg(test)]
mod tests {
    use gpui::point;

    use super::*;

    /// R-NXJE0: turning the wheel past the start of a text must not raise the number for a frame, since a mark that
    /// flickers to a wrong count is one the user learns to ignore. GPUI adds the wheel's distance to the offset at once
    /// and corrects it in the next layout, after the mark was made. Specified: nothing is hidden below a text that fits,
    /// however far past its start it was scrolled.
    #[test]
    fn scrolling_past_the_start_hides_nothing_below() {
        let scroll = ScrollHandle::new();
        assert_eq!(scroll.max_offset().y, px(0.), "premise: the text fits");
        scroll.set_offset(point(px(0.), px(60.)));
        assert_eq!(
            scroll.offset().y,
            px(60.),
            "premise: scrolled past the start"
        );
        assert_eq!(rows_below(&scroll, px(0.), px(20.)), 0);
    }

    /// R-NXJE0: the number is only worth trusting when it is the number of rows the user will scroll past, also where a
    /// row's edge meets the box's. Layout works in whole screen pixels, so text ends exactly one pixel past the edge as
    /// often as anywhere else. Specified, for rows 25.5 high: up to one pixel out of view is no row, half a pixel more is
    /// one, and the same holds one and thirty-four rows further down.
    #[test]
    fn a_row_with_one_pixel_out_of_view_is_not_a_hidden_one() {
        let row = px(25.5);
        for rows in [0, 1, 34] {
            let edge = row * rows as f32;
            for (past, extra) in [(0., 0), (1., 0), (1.5, 1), (25.5, 1)] {
                assert_eq!(
                    units(edge + px(past), row),
                    rows + extra,
                    "{rows} rows and {past} pixels"
                );
            }
        }
    }
}
