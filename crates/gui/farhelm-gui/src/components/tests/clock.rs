//! The running clock's width ([`clock_next_change`]). What the clock says is tested where it is drawn.

use std::time::Duration;

use crate::components::{clock_next_change, elapsed_clock};

/// Why: the transcript keeps the height of a row whose text wraps beside a running clock, and measures it again only
/// when [`clock_next_change`] says so. One edge missed and the row keeps the wrong height from then on.
///
/// Spec: from one second to the next, over eleven hours, and from one minute to the next, over a thousand hours, either
/// the clock keeps its number of characters and the named span stays the same, or the later one is the one that was
/// named.
#[test]
fn a_clock_keeps_its_width_until_it_is_said_to_change() {
    let width = |span| elapsed_clock(span).chars().count();
    let seconds = (0..11 * 3_600).map(|second| (second, second + 1));
    let minutes = (11 * 60..1_001 * 60).map(|minute| (minute * 60, (minute + 1) * 60));
    for (elapsed, later) in seconds.chain(minutes) {
        let (elapsed, later) = (Duration::from_secs(elapsed), Duration::from_secs(later));
        let next = clock_next_change(elapsed);
        if width(later) == width(elapsed) {
            assert_eq!(next, clock_next_change(later), "{elapsed:?}");
        } else {
            assert_eq!(next, later, "{elapsed:?}");
        }
    }
}
