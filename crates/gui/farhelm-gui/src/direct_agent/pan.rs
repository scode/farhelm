//! How far each wide table of the transcript is panned, and which wheel events pan it.
//!
//! The transcript scrolls up and down past its tables, and a table that doesn't fit pans sideways where it is. Both
//! come from the same wheel or trackpad, which is rarely exactly straight, so each event has to go to one of the two.
//! Going up and down is what a reader does nearly all the time. It must feel the same over a table as over prose, so
//! anything that isn't clearly sideways is the transcript's.
//!
//! A swipe arrives as many events, and the ones after the fingers have lifted keep coming while the rows move under the
//! pointer. [`Pans`] therefore remembers which table the current burst belongs to. What is left of the burst never pans
//! a second table and never turns into vertical scrolling, which is what GPUI makes of a sideways event over a region
//! that only scrolls vertically.
//!
//! NOTE: No platform reliably says where a gesture begins and ends, so a pause ends a burst. A sideways swipe that began
//! over prose is not told apart from a new one either: if a table scrolls under the pointer meanwhile, it pans.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::{Pixels, Point, px};

/// Events further apart than this belong to different gestures. Momentum events arrive with every frame or two.
const PAUSE: Duration = Duration::from_millis(200);

/// How many times further sideways than up or down an event has to go to pan a table.
const DELIBERATE: f32 = 1.5;

/// How far the input has to go sideways before it pans, and up or down before it stops panning. Less is the finger
/// drifting.
const TURN: Pixels = px(6.);

/// Which table of the transcript, for as long as its reply is held: the reply's occurrence and the byte in it that the
/// table starts at. A reply can hold the same table twice, so the text can't name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct TableId {
    pub(super) occurrence: u64,
    pub(super) at: usize,
}

/// What becomes of a wheel event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Wheel {
    /// It moves the view of the table under the pointer by this much, positive to the right.
    Pan(Pixels),
    /// It does nothing. It is the rest of a pan whose table is no longer under the pointer, or too little to pan yet. In
    /// GPUI's hands its sideways movement would scroll the transcript up or down.
    Drop,
    /// It scrolls the transcript, as if there were no table.
    Scroll,
}

/// Where the transcript's wide tables are panned to. A table that isn't in here is at its left edge.
#[derive(Default)]
pub(super) struct Pans {
    offsets: HashMap<TableId, Pixels>,
    burst: Option<Burst>,
    /// The last table panned by a key or an arrow click, and when. Neither starts a burst,
    /// so the next wheel event can scroll the transcript.
    stepped: Option<(TableId, Instant)>,
}

struct Burst {
    /// The table being panned, or `None` while the transcript scrolls.
    table: Option<TableId>,
    last: Instant,
    /// How far the input has gone the other way since it last went the burst's: sideways while the transcript scrolls,
    /// up or down while a table pans.
    drift: Pixels,
}

impl Pans {
    /// How far right the view of `table` is, given that it can go as far as `most`. A view that a wider pane pulled back
    /// stays there when the pane narrows again.
    pub(super) fn offset(&mut self, table: TableId, most: Pixels) -> Pixels {
        let Some(offset) = self.offsets.get_mut(&table) else {
            return px(0.);
        };
        *offset = (*offset).min(most).max(px(0.));
        *offset
    }

    /// Move the view of `table` to `offset`, or as far as it goes. Says whether that moved it.
    pub(super) fn set(&mut self, table: TableId, offset: Pixels, most: Pixels) -> bool {
        let offset = offset.clamp(px(0.), most.max(px(0.)));
        self.offsets.insert(table, offset).unwrap_or(px(0.)) != offset
    }

    /// Forget the tables the transcript no longer holds.
    pub(super) fn retain(&mut self, held: impl Fn(&TableId) -> bool) {
        self.offsets.retain(|table, _| held(table));
    }

    /// The pointer moved, so whatever it is over now is what the user means.
    pub(super) fn pointer_moved(&mut self) {
        self.burst = None;
    }

    /// Hold the column widths briefly after a key or arrow click pans `table`.
    pub(super) fn stepped(&mut self, table: TableId, now: Instant) {
        self.stepped = Some((table, now));
    }

    /// Whatever pan is under way is over.
    pub(super) fn let_go(&mut self) {
        self.burst = None;
        self.stepped = None;
    }

    /// For how much longer `table` counts as being panned, if nothing more comes. The end of a pan isn't reported, so
    /// a pause has to stand for it, as it does for a burst. A key that is held down repeats well within one.
    pub(super) fn panning(&self, table: TableId, now: Instant) -> Option<Duration> {
        let burst = self.burst.as_ref();
        let wheel = burst.and_then(|burst| Some((burst.table?, burst.last)));
        [wheel, self.stepped]
            .into_iter()
            .flatten()
            .filter(|(panned, _)| *panned == table)
            .filter_map(|(_, last)| PAUSE.checked_sub(now.saturating_duration_since(last)))
            .filter(|left| !left.is_zero())
            .max()
    }

    /// Decide about a wheel event that moves the content by `delta`, with `over` the table under the pointer if it can
    /// pan. `begins` marks the start of a gesture where the platform reports one.
    ///
    /// Shift makes a wheel go sideways. Some platforms have already turned the event by the time it gets here, which shows
    /// in its going mostly sideways.
    pub(super) fn wheel(
        &mut self,
        over: Option<TableId>,
        delta: Point<Pixels>,
        shift: bool,
        begins: bool,
        now: Instant,
    ) -> Wheel {
        if begins {
            // Said by an event that need not move anything yet.
            self.burst = None;
        }
        let (x, y) = if shift && delta.y.abs() > delta.x.abs() {
            (delta.y, px(0.))
        } else {
            (delta.x, delta.y)
        };
        if x == px(0.) && y == px(0.) {
            return Wheel::Scroll;
        }
        let burst = self
            .burst
            .take()
            .filter(|burst| now.saturating_duration_since(burst.last) <= PAUSE)
            .unwrap_or(Burst {
                table: None,
                last: now,
                drift: px(0.),
            });
        let mut keep = |table, drift| {
            self.burst = Some(Burst {
                table,
                last: now,
                drift,
            });
        };
        if let Some(table) = burst.table {
            // Once a pan is under way, a crooked event is still part of it.
            if x.abs() >= y.abs() {
                keep(Some(table), px(0.));
                return if over == Some(table) {
                    Wheel::Pan(-x)
                } else {
                    Wheel::Drop
                };
            }
            let drift = burst.drift + y;
            if drift.abs() < TURN {
                keep(Some(table), drift);
            } else {
                keep(None, px(0.));
            }
            return Wheel::Scroll;
        }
        let Some(table) = over.filter(|_| x.abs() > y.abs() * DELIBERATE) else {
            keep(None, px(0.));
            return Wheel::Scroll;
        };
        let drift = burst.drift + x;
        if drift.abs() < TURN {
            keep(None, drift);
            return if y == px(0.) {
                Wheel::Drop
            } else {
                Wheel::Scroll
            };
        }
        keep(Some(table), px(0.));
        // The whole way it came, so the table is where a slow finger has pulled it.
        Wheel::Pan(-drift)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, point};

    use super::*;

    const A: TableId = TableId {
        occurrence: 1,
        at: 0,
    };
    const B: TableId = TableId {
        occurrence: 1,
        at: 90,
    };

    /// A wheel on a clock of its own, each event a frame after the last.
    struct Hand {
        pans: Pans,
        now: Instant,
    }

    impl Hand {
        fn new(cx: &TestAppContext) -> Self {
            Hand {
                pans: Pans::default(),
                now: cx.executor().now(),
            }
        }

        fn turn(&mut self, over: Option<TableId>, x: f32, y: f32) -> Wheel {
            self.now += Duration::from_millis(16);
            self.pans
                .wheel(over, point(px(x), px(y)), false, false, self.now)
        }

        fn pause(&mut self) {
            self.now += PAUSE;
        }
    }

    /// A table's columns stay where they are while it is being panned, so a pan that never counted as over would keep
    /// them for good. Specified: after a sideways event only its table is being panned, for as long as an event would
    /// still belong to the same gesture, and as long after a key. Neither a vertical event, nor what is over, nor what
    /// was let go of counts.
    #[gpui::test]
    fn a_pan_lasts_until_a_pause(cx: &mut TestAppContext) {
        let mut hand = Hand::new(cx);
        hand.turn(Some(A), 0., -40.);
        assert_eq!(hand.pans.panning(A, hand.now), None);
        hand.pause();
        hand.pause();
        hand.turn(Some(A), -40., 0.);
        assert_eq!(hand.pans.panning(A, hand.now), Some(PAUSE));
        assert_eq!(hand.pans.panning(B, hand.now), None);
        let later = hand.now + PAUSE / 4;
        assert_eq!(hand.pans.panning(A, later), Some(PAUSE * 3 / 4));
        assert_eq!(hand.pans.panning(A, hand.now + PAUSE), None);
        hand.pans.stepped(B, later);
        assert_eq!(hand.pans.panning(B, later), Some(PAUSE));
        assert_eq!(hand.pans.panning(A, later), Some(PAUSE * 3 / 4));
        hand.pans.let_go();
        assert_eq!(hand.pans.panning(A, later), None);
        assert_eq!(hand.pans.panning(B, later), None);
    }

    /// Reading on must feel the same over a table as over prose, so nothing a finger does by accident on the way down
    /// may pan. Specified: a straight, slightly crooked or diagonal event scrolls the transcript. The few purely sideways
    /// pixels a vertical swipe can contain, its very first one included, do nothing, and hold no later event back.
    #[gpui::test]
    fn scrolling_past_a_table_never_pans_it(cx: &mut TestAppContext) {
        let swipes: [&[(f32, f32)]; 3] = [
            &[
                (0., -40.),
                (3., -30.),
                (-10., -10.),
                (14., -10.),
                (1., 0.),
                (1., 0.),
                (0., -9.),
                (5., 0.),
                (0., -9.),
                (3., 0.),
                (2., -1.),
                (0., 1.),
            ],
            &[(-1., 0.), (0., -9.), (0., -30.)],
            &[(-1., 0.), (-9., -9.), (-9., -9.)],
        ];
        for swipe in swipes {
            let mut hand = Hand::new(cx);
            for &(x, y) in swipe {
                let expected = if y == 0. { Wheel::Drop } else { Wheel::Scroll };
                assert_eq!(hand.turn(Some(A), x, y), expected, "{x} {y} of {swipe:?}");
            }
        }
    }

    /// Specified for a deliberate sideways gesture: it pans the table under the pointer as soon as it has gone further
    /// than a drift, by all of that, and keeps doing so through crooked events, dropping their vertical part. An event
    /// that goes mostly up or down scrolls. A stray one doesn't end the pan, a real turn does.
    #[gpui::test]
    fn a_sideways_gesture_pans_until_it_turns(cx: &mut TestAppContext) {
        let mut hand = Hand::new(cx);
        assert_eq!(hand.turn(Some(A), -8., 2.), Wheel::Pan(px(8.)));
        assert_eq!(hand.turn(Some(A), -5., 4.), Wheel::Pan(px(5.)));
        assert_eq!(hand.turn(Some(A), 3., 0.), Wheel::Pan(px(-3.)));
        assert_eq!(hand.turn(Some(A), 0., 1.), Wheel::Scroll);
        assert_eq!(hand.turn(Some(A), -2., 0.), Wheel::Pan(px(2.)));
        assert_eq!(hand.turn(Some(A), 1., -6.), Wheel::Scroll);
        assert_eq!(hand.turn(Some(A), -4., 0.), Wheel::Drop);
        assert_eq!(hand.turn(Some(A), -4., 0.), Wheel::Pan(px(8.)));
    }

    /// The rows can move under a resting pointer while the momentum of a pan is still arriving. Specified: the rest of
    /// that burst neither pans the table that is there now nor scrolls the transcript. It takes a pause, a new gesture
    /// (even if the event that begins it doesn't move yet) or a moved pointer to pan the other table, and vertical input
    /// is never held back.
    #[gpui::test]
    fn momentum_stays_with_its_table(cx: &mut TestAppContext) {
        type Break = fn(&mut Hand);
        let breaks: [Break; 2] = [Hand::pause, |hand| hand.pans.pointer_moved()];
        for next in breaks {
            let mut hand = Hand::new(cx);
            assert_eq!(hand.turn(Some(A), -30., 0.), Wheel::Pan(px(30.)));
            for over in [Some(B), None, Some(B)] {
                assert_eq!(hand.turn(over, -9., 1.), Wheel::Drop);
            }
            next(&mut hand);
            assert_eq!(hand.turn(Some(B), -9., 1.), Wheel::Pan(px(9.)));
            assert_eq!(hand.turn(None, 0., -9.), Wheel::Scroll);
        }
        for first in [-9., 0.] {
            let mut hand = Hand::new(cx);
            hand.turn(Some(A), -30., 0.);
            hand.pans
                .wheel(Some(B), point(px(first), px(0.)), false, true, hand.now);
            assert_eq!(hand.turn(Some(B), -9., 0.), Wheel::Pan(px(9.)));
        }
    }

    /// Without a table to pan nothing changes for anyone. Specified: with none under the pointer every event scrolls,
    /// sideways ones and a shifted wheel included, since that is what the transcript does with them.
    #[gpui::test]
    fn events_away_from_a_wide_table_are_left_alone(cx: &mut TestAppContext) {
        let mut hand = Hand::new(cx);
        for (x, y) in [(-30., 0.), (0., 30.), (12., 12.)] {
            assert_eq!(hand.turn(None, x, y), Wheel::Scroll);
        }
        let shifted = hand
            .pans
            .wheel(None, point(px(0.), px(60.)), true, false, hand.now);
        assert_eq!(shifted, Wheel::Scroll);
    }

    /// The platforms disagree about who turns a wheel sideways when Shift is held. Specified: a shifted event that is
    /// still mostly vertical pans by its vertical distance, and one that was already turned pans the same way, once.
    #[gpui::test]
    fn a_shifted_wheel_pans_whoever_turned_it(cx: &mut TestAppContext) {
        for delta in [(0., -60.), (1., -60.), (-60., 0.)] {
            let delta = point(px(delta.0), px(delta.1));
            let mut hand = Hand::new(cx);
            let panned = hand.pans.wheel(Some(A), delta, true, false, hand.now);
            assert_eq!(panned, Wheel::Pan(px(60.)));
        }
    }

    /// Each table keeps its own place, which has to stay valid as the pane changes. Specified: two tables pan
    /// separately, a view stops at both ends, a limit that shrinks takes the view along for good, and a table that is
    /// gone is forgotten.
    #[test]
    fn a_table_keeps_its_place_within_its_limits() {
        let mut pans = Pans::default();
        assert!(pans.set(A, px(80.), px(100.)));
        assert!(!pans.set(B, px(-5.), px(100.)), "already at the left");
        assert_eq!(pans.offset(A, px(100.)), px(80.));
        assert_eq!(pans.offset(B, px(100.)), px(0.));
        assert!(pans.set(A, px(500.), px(100.)));
        assert!(!pans.set(A, px(200.), px(100.)), "already at the right");
        assert_eq!(pans.offset(A, px(40.)), px(40.));
        assert_eq!(pans.offset(A, px(100.)), px(40.));
        assert_eq!(pans.offset(A, px(-20.)), px(0.), "no room to pan");
        assert!(pans.set(A, px(40.), px(100.)));
        pans.retain(|table| *table == B);
        assert_eq!(pans.offset(A, px(100.)), px(0.));
    }
}
