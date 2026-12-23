//! Tests of the destination display's window-fit rule ([`super::fits`]) and of when it counts as seen
//! ([`super::witnessed`]); visibility in a terminal is tested with its owner (`attached/tests.rs`, `files/tests.rs`).

use gpui::{TestAppContext, VisualTestContext, point, size};

use super::*;
use crate::layers;
use crate::test_support::{self, redraw, settle, show_next_frame};

/// Why: R-7RPY1 lets a click open a link only while its display is wholly inside the page, and on Linux, when the
/// window draws its own frame, the page (the content area) is inset from the window by GPUI Kit's frame and the
/// title bar. A display that runs into them lies inside the window but not the page; checking against the whole
/// window, as this did before, let a click on it through.
/// Spec: with a content area inset at its top left, a display inside it, touching any of its edges included, is
/// fully within the area. Crossing any edge by a pixel or having no width or height fails the fit check.
#[test]
fn a_display_reaching_past_the_content_area_is_not_fully_visible() {
    let area = Bounds::new(point(px(20.), px(52.)), size(px(600.), px(400.)));
    let display = size(px(200.), px(80.));

    // The area's corners are 20 and 52 at the top left, 620 and 452 at the bottom right.
    for (label, origin) in [
        ("inside", point(px(100.), px(100.))),
        ("at the top left corner", point(px(20.), px(52.))),
        ("at the bottom right corner", point(px(420.), px(372.))),
    ] {
        assert!(
            fits(Bounds::new(origin, display), area),
            "a display {label} fits"
        );
    }
    for (label, origin) in [
        ("left", point(px(19.), px(100.))),
        ("top", point(px(100.), px(51.))),
        ("right", point(px(421.), px(100.))),
        ("bottom", point(px(100.), px(373.))),
    ] {
        assert!(
            !fits(Bounds::new(origin, display), area),
            "a display one pixel past the area's {label} edge is not fully visible"
        );
    }

    assert!(
        !fits(
            Bounds::new(point(px(100.), px(100.)), size(px(0.), px(80.))),
            area
        ),
        "a display with no width is not visible"
    );
    assert!(
        !fits(
            Bounds::new(point(px(100.), px(100.)), size(px(200.), px(0.))),
            area
        ),
        "a display with no height is not visible"
    );
}

/// What can hide a panel that is still open.
#[derive(Clone, Copy, Debug)]
enum Hiding {
    /// A surface above it that takes the pointer, as an approval card does.
    Card,
    /// A surface above it that takes no pointer input, which the cover check learns of another way (R-PKRA3).
    Tooltip,
    /// The window's edge.
    Clipped,
}

/// A window drawing one [`witnessed`] panel, 200 by 80 at (40, 40), which a test can hide and bring back without
/// closing it, as a surface or a window resize does to a real one.
struct Scene<'a> {
    cx: &'a mut VisualTestContext,
    drawn: Drawn,
    card: Rc<Cell<bool>>,
    /// Keeps the tooltip's owner alive while the tooltip is up; its release takes the tooltip down.
    tooltip: Option<gpui::Entity<layers::TooltipOwner>>,
}

impl<'a> Scene<'a> {
    fn open(cx: &'a mut TestAppContext) -> Self {
        let (drawn, card) = (Drawn::default(), Rc::new(Cell::new(false)));
        let (panel, over) = (drawn.clone(), card.clone());
        let cx = test_support::open(cx, move |_, _| {
            div()
                .size_full()
                .relative()
                .child(
                    div()
                        .absolute()
                        .left(px(40.))
                        .top(px(40.))
                        .child(witnessed(div().w(px(200.)).h(px(80.)), panel.clone())),
                )
                .when(over.get(), |page| {
                    page.child(
                        div()
                            .absolute()
                            .left(px(200.))
                            .top(px(100.))
                            .size(px(100.))
                            .occlude(),
                    )
                })
                .into_any_element()
        });
        Self {
            cx,
            drawn,
            card,
            tooltip: None,
        }
    }

    /// Hide part of the panel and draw that, without showing the frame.
    fn hide(&mut self, how: Hiding) {
        match how {
            Hiding::Card => {
                self.card.set(true);
                redraw(self.cx);
            }
            Hiding::Tooltip => {
                let owner = self
                    .cx
                    .update(|_, cx| cx.new(|_| layers::TooltipOwner::default()));
                self.cx.update(|window, cx| {
                    let at = point(px(100.), px(80.));
                    layers::show_tooltip_at(&owner, "help".into(), at, window, cx);
                });
                self.tooltip = Some(owner);
                settle(self.cx);
            }
            Hiding::Clipped => {
                self.cx.simulate_resize(size(px(160.), px(400.)));
                settle(self.cx);
            }
        }
        let hidden = match how {
            Hiding::Card | Hiding::Tooltip => Hidden::Covered,
            Hiding::Clipped => Hidden::NotVisible,
        };
        assert_eq!(
            self.visibility(),
            Err(hidden),
            "the premise: {how:?} hides part of the panel"
        );
    }

    /// Bring the whole panel back into view and draw that without showing the frame: what GPUI does when a key arrives
    /// while the window is dirty.
    fn reveal(&mut self) {
        self.card.set(false);
        self.tooltip = None;
        self.cx.simulate_resize(size(px(800.), px(600.)));
        redraw(self.cx);
    }

    /// What a press now would find.
    fn visibility(&mut self) -> Result<(), Hidden> {
        let drawn = self.drawn.clone();
        self.cx.update(|window, cx| visibility(&drawn, window, cx))
    }
}

/// Why: the panel is the only place a link says where it goes, and a click counts only once the user could read it
/// (R-7RPY1, R-E8249). A panel that was on screen only under an approval card or past the window's edge has not been
/// read, yet it used to count as seen from then on: when the card went away in a frame GPUI drew for a key and had yet
/// to show, a click opened a link whose destination had never been visible.
///
/// Spec: for a panel first shown partly covered by a surface that takes the pointer, by a tooltip, or clipped by the
/// window, the frame that brings it into full view admits no click until that frame has been shown.
#[gpui::test]
fn a_panel_first_shown_hidden_waits_for_a_clear_frame(cx: &mut TestAppContext) {
    for how in [Hiding::Card, Hiding::Tooltip, Hiding::Clipped] {
        let mut app = cx.new_app();
        let mut scene = Scene::open(&mut app);
        scene.reveal();
        assert_eq!(
            scene.visibility(),
            Err(Hidden::Unpresented),
            "the premise: the panel is drawn and no frame has been shown"
        );
        scene.hide(how);
        show_next_frame(scene.cx);
        scene.reveal();
        assert_eq!(scene.visibility(), Err(Hidden::Unpresented), "{how:?}");
        show_next_frame(scene.cx);
        assert_eq!(scene.visibility(), Ok(()), "{how:?}: once shown whole");
        app.quit();
    }
}

/// Why: a panel the user has read can be hidden and brought back while it stays open, and what is on screen in between
/// is the hidden one. A click aimed at that screen must not count just because the next frame is already drawn
/// (R-E8249). The hidden frame can also be replaced before the callback that would have judged it runs, so the frame
/// that replaces it has to notice by itself.
///
/// Spec: a panel shown whole admits a click. Hidden for a single frame, by any of the three, and drawn whole again
/// with no frame callback in between, it admits none until the new frame has been shown.
#[gpui::test]
fn a_panel_hidden_for_one_frame_waits_again(cx: &mut TestAppContext) {
    for how in [Hiding::Card, Hiding::Tooltip, Hiding::Clipped] {
        let mut app = cx.new_app();
        let mut scene = Scene::open(&mut app);
        scene.reveal();
        show_next_frame(scene.cx);
        assert_eq!(
            scene.visibility(),
            Ok(()),
            "the premise: the panel was shown whole"
        );
        redraw(scene.cx);
        assert_eq!(
            scene.visibility(),
            Ok(()),
            "{how:?}: a redraw that hides nothing starts no wait"
        );
        scene.hide(how);
        scene.reveal();
        assert_eq!(scene.visibility(), Err(Hidden::Unpresented), "{how:?}");
        show_next_frame(scene.cx);
        assert_eq!(scene.visibility(), Ok(()), "{how:?}: once shown whole");
        app.quit();
    }
}
