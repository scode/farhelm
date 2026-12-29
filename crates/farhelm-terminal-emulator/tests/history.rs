//! The number of rows used to display a line must not decide whether its contents survive.
//! Exercise the host policy directly, including primary history behind the alternate screen.

mod common;

use common::{feed, resize};
use farhelm_terminal_emulator::alacritty_terminal::grid::{Dimensions, Grid};
use farhelm_terminal_emulator::alacritty_terminal::index::{Column, Line};
use farhelm_terminal_emulator::alacritty_terminal::term::cell::Cell;
use farhelm_terminal_emulator::{Emulator, Size};

/// Repeated prompts can have identical text. A viewer needs the same line number
/// after a rewrap and an exact cutoff when the prompt moves onto the live screen.
#[test]
fn history_position_follows_the_boundary_with_the_screen() {
    let mut em = Emulator::with_content_budget(
        Size {
            columns: 4,
            lines: 1,
        },
        1,
    );
    assert_eq!(em.term().grid().history_position(), Some((0, 0, 0)));
    assert_eq!(em.term().inactive_grid().history_position(), None);
    feed(&mut em, b"\r\nabc");
    assert_eq!(em.term().grid().history_position(), Some((0, 1, 0)));

    // The blank line falls off. Only three cells precede the wide character.
    feed(&mut em, "中xyq".as_bytes());
    assert_eq!(em.term().grid().history_size(), 2);
    assert_eq!(em.term().grid().history_position(), Some((1, 1, 7)));
    feed(&mut em, b"\r\n");
    assert_eq!(em.term().grid().history_position(), Some((1, 2, 0)));
    resize(&mut em, 4, 3);
    assert_eq!(em.term().grid().history_position(), Some((1, 1, 3)));
    resize(&mut em, 4, 4);
    assert_eq!(em.term().grid().history_position(), Some((1, 1, 0)));
    resize(&mut em, 8, 1);
    assert_eq!(em.term().grid().history_size(), 1);
    assert_eq!(em.term().grid().history_position(), Some((1, 2, 0)));
    feed(&mut em, b"\x1b[3J");
    assert_eq!(em.term().grid().history_position(), Some((0, 0, 0)));
}

/// A wrapped row wider than the entire budget disappears immediately. Even
/// empty history still belongs to that line until its hard break scrolls off.
#[test]
fn losing_every_wrapped_row_need_not_lose_a_whole_line() {
    let mut em = Emulator::with_content_budget(
        Size {
            columns: 201,
            lines: 1,
        },
        1,
    );
    feed(&mut em, &[b'x'; 202]);
    assert!(em.history_trimmed());
    assert_eq!(em.term().grid().history_size(), 0);
    assert_eq!(em.term().grid().history_position(), Some((0, 0, 0)));
    feed(&mut em, b"\r\n");
    assert_eq!(em.term().grid().history_position(), Some((0, 1, 0)));
    feed(&mut em, b"\r\n");
    assert_eq!(em.term().grid().history_position(), Some((1, 2, 0)));
}

/// The resize surplus has its own eviction point. Use a one-line surplus so
/// we can cross it with three blank lines and check the next output scroll too.
#[test]
fn resize_and_output_each_count_only_the_lines_they_displace() {
    let mut grid = Grid::<Cell>::new(3, 4, 1);
    grid.set_history_budget(200, 200, 0, 200, false);
    grid.scroll_up(&(Line(0)..Line(3)), 1);
    grid.cursor.point.line = Line(2);
    assert_eq!(grid.history_position(), Some((0, 1, 0)));
    grid.resize(true, 1, 4);
    assert_eq!(grid.history_size(), 2);
    assert_eq!(grid.history_position(), Some((1, 3, 0)));
    grid.scroll_up(&(Line(0)..Line(1)), 1);
    assert_eq!(grid.history_position(), Some((3, 4, 0)));
}

/// A full history wraps well past both the former 12,000-row grid and the 100,000-row
/// viewer ceiling. Check both ends and the style after rejoining, not just a row count.
#[test]
fn reflow_keeps_the_ordinary_line_floor() {
    let mut em = Emulator::with_content_budget(
        Size {
            columns: 200,
            lines: 1,
        },
        12_000,
    );
    let line = format!("\x1b[31mA{}Z\x1b[0m\r\n", "x".repeat(198));
    feed(&mut em, line.repeat(10_000).as_bytes());
    let grid = em.term().grid();
    assert_eq!(grid.history_size(), 10_000);
    let red = grid[Line(-10_000)][Column(0)].fg;
    assert_ne!(red, grid[Line(0)][Column(0)].fg);
    for width in [16, 80] {
        resize(&mut em, width, 1);
        assert!(em.term().grid().history_size() >= 10_000 * (200 / usize::from(width)));
        resize(&mut em, 200, 1);
        let grid = em.term().grid();
        assert_eq!(grid.history_size(), 10_000);
        for line in -10_000..0 {
            let row = &grid[Line(line)];
            assert_eq!((row[Column(0)].c, row[Column(199)].c), ('A', 'Z'));
            assert_eq!(row[Column(0)].fg, red);
        }
        assert!(!em.history_trimmed());
    }
}

/// One shrink must fit even when history is full and the largest supported screen
/// moves all but its last row into scrollback. The last-column marks charge each
/// line its full width and distinguish the original history from the former screen.
#[test]
fn a_full_maximum_screen_fits_above_a_full_history() {
    let mut em = Emulator::with_content_budget(
        Size {
            columns: 1000,
            lines: 1000,
        },
        5,
    );
    // Five ordinary lines buy one 1,000-cell history row.
    feed(&mut em, b"\x1b[1000GH\r\n");
    feed(&mut em, &b"\x1b[1000GS\r\n".repeat(999));
    feed(&mut em, b"\x1b[1000GZ");
    let grid = em.term().grid();
    assert_eq!(grid.history_size(), 1);
    assert_eq!(grid[Line(-1)][Column(999)].c, 'H');
    assert!(!em.history_trimmed());

    resize(&mut em, 1000, 1);
    let grid = em.term().grid();
    assert_eq!(grid.history_size(), 1000);
    assert_eq!(grid[Line(-1000)][Column(999)].c, 'H');
    for line in -999..0 {
        assert_eq!(grid[Line(line)][Column(999)].c, 'S');
    }
    assert_eq!(grid[Line(0)][Column(999)].c, 'Z');
    assert!(!em.history_trimmed());
}

/// Blank logical lines still cost space. Neither the reflow of a hidden primary screen nor
/// a return to it should count as a scroll, but the next real blank line must displace one.
#[test]
fn hidden_primary_keeps_blank_lines_until_output_scrolls() {
    let mut em = Emulator::with_content_budget(
        Size {
            columns: 12,
            lines: 1,
        },
        3,
    );
    feed(&mut em, b"abcdefghijkl\r\n\r\nlast\r\n");
    assert_eq!(em.term().grid().history_size(), 3);
    feed(&mut em, b"\x1b[?1049h");
    resize(&mut em, 3, 1);
    assert_eq!(em.term().inactive_grid().history_size(), 7);
    resize(&mut em, 12, 1);
    feed(&mut em, b"\x1b[?1049l");
    let grid = em.term().grid();
    assert_eq!(grid.history_size(), 3);
    assert_eq!(grid[Line(-3)][Column(0)].c, 'a');
    assert_eq!(grid[Line(-2)][Column(0)].c, ' ');
    assert!(!em.history_trimmed());
    feed(&mut em, b"\r\n");
    assert!(em.history_trimmed());
    assert_eq!(em.term().grid().history_size(), 3);
    feed(&mut em, b"\x1b[3J");
    assert!(!em.history_trimmed());
}

/// An unbroken line must not bypass the budget or disappear wholesale. Successive 100-column
/// fragments should displace the oldest fragment once the equivalent of two ordinary lines fits.
#[test]
fn a_single_long_line_retains_a_bounded_suffix() {
    let mut em = Emulator::with_content_budget(
        Size {
            columns: 100,
            lines: 1,
        },
        2,
    );
    for letter in b'A'..=b'E' {
        feed(&mut em, &[letter; 100]);
    }
    assert_eq!(em.term().grid().history_size(), 4);
    assert!(!em.history_trimmed());
    feed(&mut em, b"F");
    let grid = em.term().grid();
    assert_eq!(grid.history_size(), 4);
    assert_eq!(grid[Line(-4)][Column(0)].c, 'B');
    assert!(em.history_trimmed());
}

/// A wide character that doesn't fit leaves a spacer. Charging the spacer as output
/// would evict the first row even though the whole logical line fits exactly.
#[test]
fn wide_wrap_padding_does_not_spend_the_last_cell() {
    let mut em = Emulator::with_content_budget(
        Size {
            columns: 100,
            lines: 1,
        },
        1,
    );
    let text = format!("{}中{}\r\n", "a".repeat(99), "z".repeat(99));
    feed(&mut em, text.as_bytes());
    assert_eq!(em.term().grid().history_size(), 3);
    assert!(!em.history_trimmed());
    resize(&mut em, 200, 1);
    let grid = em.term().grid();
    assert_eq!(grid.history_size(), 1);
    assert_eq!(grid[Line(-1)][Column(99)].c, '中');
    assert_eq!(grid[Line(-1)][Column(199)].c, 'z');
}

/// History can omit only exact defaults. Check a linked space and the default cells
/// after it through restore, width changes and a return to the writable viewport.
#[test]
fn compact_rows_keep_links_and_expand_when_visible() {
    let mut em = Emulator::with_content_budget(
        Size {
            columns: 80,
            lines: 1,
        },
        3,
    );
    feed(
        &mut em,
        b"a\x1b]8;;https://example.com\x1b\\ \x1b]8;;\x1b\\\r\n",
    );
    let blob = em.snapshot(1 << 20).unwrap().blob;
    let mut em = Emulator::restore(&blob, 3).unwrap().emulator;
    resize(&mut em, 20, 1);
    resize(&mut em, 80, 1);
    let row = &em.term().grid()[Line(-1)];
    assert!(row[Column(1)].hyperlink().is_some());
    assert_eq!(row[Column(79)].c, ' ');
    resize(&mut em, 80, 2);
    feed(&mut em, b"\x1b[1;80HX");
    assert_eq!(em.term().grid()[Line(0)][Column(79)].c, 'X');
    feed(&mut em, b"\x1b[3J");
    feed(&mut em, &b"x\r\n".repeat(1100));
    feed(&mut em, b"\x1b[80GY");
    assert_eq!(em.term().grid()[Line(1)][Column(79)].c, 'Y');
}

/// Clearing a wide character on screen looks for a spacer on the previous row.
/// After a scroll that row belongs to history and may already be in a viewer.
#[test]
fn editing_a_wide_character_cannot_modify_the_row_already_sent() {
    let mut em = Emulator::with_content_budget(
        Size {
            columns: 20,
            lines: 1,
        },
        2,
    );
    feed(&mut em, "x\r\n中\rZ".as_bytes());
    assert_eq!(em.term().grid()[Line(-1)][Column(19)].c, ' ');
    feed(&mut em, format!("\r\n{}中\rZ", "b".repeat(19)).as_bytes());
    let last = &em.term().grid()[Line(-1)][Column(19)];
    assert!(last.flags.contains(
        farhelm_terminal_emulator::alacritty_terminal::term::cell::Flags::LEADING_WIDE_CHAR_SPACER
    ));
}
