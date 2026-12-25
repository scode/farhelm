//! Output lost in the middle of a control sequence or character
//! (`Emulator::skip_lost_output`): the text after the loss is output, not the
//! rest of what the loss cut short, and nothing else about the terminal
//! changes.

mod common;

use common::{emulator, feed};
use farhelm_terminal_emulator::{Collected, Emulator, FeedMode};

/// Lose output, and collect what the emulator answers or reports as it
/// moves on.
fn lose(emulator: &mut Emulator) -> Collected {
    let mut effects = Collected::default();
    emulator.skip_lost_output(FeedMode::Live, &mut effects);
    effects
}

/// Why: a parser left inside a sequence takes the text after the loss for the
/// rest of it, and some sequences (a title, a DCS) go on until an end marker
/// that may never come, so the terminal would stay blank. Acting on the
/// half that arrived is no better: a title would be cut.
///
/// Specified: for a title, a CSI, a DCS and a character of several bytes, each
/// cut short, the emulator is clean right after the loss, nothing is reported,
/// and `after` shows directly behind `before`, with the earlier title still
/// set.
#[test]
fn a_sequence_cut_by_a_loss_does_not_swallow_what_follows() {
    for (what, cut) in [
        ("a title", &b"\x1b]2;half a ti"[..]),
        ("a CSI", b"\x1b[38;5;1"),
        ("a DCS", b"\x1bP$qm and mo"),
        ("a character", &"\u{1f600}".as_bytes()[..2]),
    ] {
        let mut emulator = emulator(40, 3);
        feed(&mut emulator, b"\x1b]2;title\x07before");
        feed(&mut emulator, cut);
        assert!(!emulator.is_clean(), "premise: {what} is cut short");

        assert_eq!(lose(&mut emulator), Collected::default(), "{what}");
        assert!(emulator.is_clean(), "{what}");
        feed(&mut emulator, b"after");
        assert_eq!(emulator.screen_tail(100), "beforeafter", "{what}");
        assert_eq!(emulator.title(), "title", "{what}");
    }
}

/// Why: the bytes an open synchronized update holds arrived before the loss,
/// so they belong on the screen, and they can themselves end in the middle of
/// a sequence, which only shows once they are read.
///
/// Specified: an update held open with a frame, a query and the beginning of
/// a title is drawn at the loss and its query answered. The cut title sets
/// nothing, no update stays open, and the output after the loss shows.
#[test]
fn an_open_update_is_drawn_at_a_loss_and_its_cut_sequence_dropped() {
    let mut emulator = emulator(40, 3);
    feed(&mut emulator, b"\x1b[?2026hframe\x1b[c\x1b]2;half a ti");
    assert_eq!(emulator.screen_tail(100), "", "premise: the frame is held");

    let effects = lose(&mut emulator);
    assert_eq!(emulator.screen_tail(100), "frame");
    assert_eq!(effects.replies, b"\x1b[?1;2c");
    assert_eq!(emulator.sync_deadline(), None);
    assert!(emulator.is_clean());
    feed(&mut emulator, b" after");
    assert_eq!(emulator.screen_tail(100), "frame after");
    assert_eq!(emulator.title(), "");
}

/// Why: only the unfinished part is lost. A program that set a color or a
/// mode, or that relies on repeating its last character (REP), goes on as if
/// nothing had happened, and a reset would show a wrong screen until it
/// redraws.
///
/// Specified: after a loss, text still comes out in the bold the program had
/// set, bracketed paste is still on, and `CSI 2 b` repeats the last character
/// from before the loss twice.
#[test]
fn a_loss_keeps_colors_modes_and_the_repeated_character() {
    use farhelm_terminal_emulator::alacritty_terminal::index::{Column, Line};
    use farhelm_terminal_emulator::alacritty_terminal::term::cell::Flags;

    let mut emulator = emulator(40, 3);
    feed(&mut emulator, b"\x1b[?2004h\x1b[1mx\x1b[3");
    let modes = emulator.modes();
    lose(&mut emulator);
    assert_eq!(emulator.modes(), modes);
    feed(&mut emulator, b"\x1b[2by");
    assert_eq!(emulator.screen_tail(100), "xxxy");
    let last = &emulator.term().grid()[Line(0)][Column(3)];
    assert!(last.flags.contains(Flags::BOLD), "{last:?}");
}
