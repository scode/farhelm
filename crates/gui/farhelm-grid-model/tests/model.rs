//! State-transition tests that complement individual protocol fixtures.
//!
//! These encode semantic test messages through the real encoder. No test sends
//! JSON rows as wire data, or relies on a terminal emulator or a UI runtime.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test-only crate; crates/gui/clippy.toml's test allowance covers #[test] functions but not these helpers"
)]
mod common;

use std::sync::Arc;

use farhelm_grid_model::{
    ClipboardTarget, Color, GridModel, GridOutput, HistoryOrigin, Link, Position, ReadingPlace,
    Selection, SelectionMode, ViewRow, Viewport, display_text, position_of,
};
use farhelm_proto::grid::{
    Cursor, CursorShape, ExitState, GRID_MAX_LINE_NUMBER, MouseMode, Row, Run, ScreenRow, Style,
    TerminalState,
};

/// Build a row with explicit cell widths; a test never guesses Unicode width.
fn row(wraps: bool, runs: &[(u16, u16, &str)]) -> Row {
    Row {
        wraps,
        wide_wrap_padding: false,
        runs: runs
            .iter()
            .map(|&(col, width, text)| Run {
                col,
                width,
                text: text.into(),
                style: Style::PLAIN,
                link: None,
            })
            .collect(),
    }
}

/// Mark the last column as padding explicitly, whether or not a run paints it.
fn padded_row(runs: &[(u16, u16, &str)]) -> Row {
    Row {
        wide_wrap_padding: true,
        ..row(true, runs)
    }
}

/// Use the same binary encoding as production before reaching the model.
/// Screen/history tests deliberately discard effects; clipboard tests inspect
/// the returned write directly rather than using this helper.
fn send(model: &mut GridModel, message: GridOutput) {
    let _ = model.apply(&message.encode().unwrap()).unwrap();
}

/// Project real accumulated damage instead of manufacturing reset flags in tests.
fn sync_view(view: &mut Viewport, model: &mut GridModel) -> bool {
    let damage = model.take_damage();
    view.synchronize(model, &damage)
}

/// The number of the line at a scrolled view's top; a test that expects the notice line there asserts it directly.
fn top_line(view: &Viewport, model: &GridModel) -> u64 {
    match view.row_at(model, view.top(model)) {
        ViewRow::Line(number) => number,
        ViewRow::Notice | ViewRow::Blank => panic!("the view's top has no retained line"),
    }
}

/// Use one uninterrupted history unless a test explicitly clears or rebuilds it.
fn origin(dropped: u64, end_line: u64, end_offset: u64) -> HistoryOrigin {
    HistoryOrigin {
        generation: [1; 16],
        clears: 0,
        dropped,
        end_line,
        end_offset,
    }
}

/// Establish the mandatory hello/state prefix without completing replay.
/// The initial snapshot is empty. Tests append live output or start a resend.
fn opened(cols: u16, rows: u16, history_cap: u32) -> GridModel {
    opened_at(cols, rows, history_cap, origin(0, 0, 0))
}

/// Set the cutoff independently of what arrives before replay completes.
/// The sender can deliver both old and new rows in that time.
fn opened_at(cols: u16, rows: u16, history_cap: u32, snapshot: HistoryOrigin) -> GridModel {
    let mut model = GridModel::new(common::palette());
    send(
        &mut model,
        GridOutput::Hello {
            agent_generation: None,
            origin: Some(snapshot),
            cols,
            rows,
            history_cap,
        },
    );
    send(
        &mut model,
        GridOutput::State(TerminalState {
            mouse: MouseMode::Off,
            focus: false,
            alt_screen: false,
            default_fg: None,
            default_bg: None,
            history_trimmed: false,
            history_limited: false,
            exit: None,
        }),
    );
    model
}

/// On a one-row terminal the notice would hide all remaining text. Evicting
/// A must show B, even though the notice now occupies A's old position.
/// Scrolling back one more row deliberately selects that notice.
#[test]
fn eviction_leaves_the_oldest_text_visible_above_the_screen() {
    let mut model = opened(4, 1, 2);
    send(&mut model, frame(1, 4, 1, 0));
    send(
        &mut model,
        history(
            0,
            4,
            vec![row(false, &[(0, 1, "A")]), row(false, &[(0, 1, "B")])],
        ),
    );
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -2));
    assert_eq!(top_line(&view, &model), 0);

    let mut state = model.state().unwrap();
    state.history_trimmed = true;
    send(&mut model, GridOutput::State(state));
    send(
        &mut model,
        GridOutput::History {
            oldest: 1,
            first: 2,
            cols: 4,
            rows: vec![row(false, &[(0, 1, "C")])],
            links: Vec::new(),
        },
    );
    sync_view(&mut view, &mut model);
    assert_eq!(top_line(&view, &model), 1);
    assert!(view.scroll_lines(&model, -1));
    assert_eq!(view.row_at(&model, view.top(&model)), ViewRow::Notice);
    assert!(ReadingPlace::capture(&model, &view).is_some());
}

/// Output changes history indices, but a scrolled view must keep its numbered
/// line until eviction forces it forward. Explicit bottom navigation follows again.
#[test]
fn viewport_anchors_survive_output_and_clamp_after_eviction() {
    let mut model = opened(8, 3, 4);
    send(&mut model, frame(1, 8, 3, 0));
    send(
        &mut model,
        history(
            100,
            8,
            vec![
                row(false, &[(0, 1, "A")]),
                row(false, &[(0, 1, "B")]),
                row(false, &[(0, 1, "C")]),
            ],
        ),
    );
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.is_following());
    assert!(view.scroll_lines(&model, -2));
    assert_eq!(view.top(&model), position_of(101));
    send(
        &mut model,
        history(103, 8, vec![row(false, &[(0, 1, "D")])]),
    );
    sync_view(&mut view, &mut model);
    assert_eq!(view.top(&model), position_of(101));
    assert_eq!(
        model.line(top_line(&view, &model)).unwrap().1.text(0, 1),
        "B"
    );
    send(
        &mut model,
        history(
            104,
            8,
            vec![row(false, &[(0, 1, "E")]), row(false, &[(0, 1, "F")])],
        ),
    );
    sync_view(&mut view, &mut model);
    assert_eq!(view.top(&model), position_of(102));
    assert!(!view.is_following());
    assert!(!view.scroll_lines(&model, 0));
    assert_eq!(
        model.line(top_line(&view, &model)).unwrap().1.text(0, 1),
        "C"
    );
    assert!(view.scroll_lines(&model, i64::MAX));
    assert!(view.is_following());
    assert_eq!(view.top(&model), position_of(model.screen_base()));
    assert!(view.scroll_lines(&model, i64::MIN));
    assert_eq!(view.top(&model), view.first(&model));
    assert!(view.follow());
    assert!(!view.follow());
}

/// The host keeps the old history during a resize drag. Only a reset or
/// screen switch invalidates its numbers. A live alternate screen hides it.
#[test]
fn viewport_keeps_history_on_relayout_and_hides_it_on_alt_screen() {
    let mut model = opened(8, 3, 4);
    send(&mut model, frame(1, 8, 3, 0));
    send(
        &mut model,
        history(
            100,
            8,
            vec![
                row(false, &[(0, 1, "A")]),
                row(false, &[(0, 1, "B")]),
                row(false, &[(0, 1, "C")]),
            ],
        ),
    );
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    view.scroll_lines(&model, -2);
    send(&mut model, GridOutput::HistoryReset { origin: None });
    assert!(sync_view(&mut view, &mut model));
    assert!(view.is_following());
    send(
        &mut model,
        history(
            900,
            8,
            vec![
                row(false, &[(0, 1, "X")]),
                row(false, &[(0, 1, "Y")]),
                row(false, &[(0, 1, "Z")]),
            ],
        ),
    );
    sync_view(&mut view, &mut model);
    view.scroll_to(&model, position_of(901));
    let mut state = model.state().unwrap();
    state.alt_screen = true;
    send(&mut model, GridOutput::State(state));
    assert!(sync_view(&mut view, &mut model));
    assert!(view.is_following());
    assert_eq!(view.first(&model), view.bottom(&model));
    assert!(!view.scroll_lines(&model, -1));
    state.alt_screen = false;
    send(&mut model, GridOutput::State(state));
    sync_view(&mut view, &mut model);
    view.scroll_lines(&model, -1);
    assert_eq!(top_line(&view, &model), 902);
    for next in [frame(2, 8, 4, 0), frame(3, 9, 4, 0)] {
        send(&mut model, next);
        assert!(!sync_view(&mut view, &mut model));
        assert_eq!(top_line(&view, &model), 902);
    }
}

/// A wide wrap leaves an unused column. Counting it would put the
/// restored row one cell too far along the rewrapped line (R-ZNM9G).
#[test]
fn a_reading_place_counts_cells_across_a_rewrap() {
    let mut model = opened(4, 2, 10);
    send(&mut model, frame(1, 4, 2, 0));
    send(
        &mut model,
        history(
            0,
            4,
            vec![
                padded_row(&[(0, 3, "abc")]),
                row(true, &[(0, 2, "界"), (2, 2, "de")]),
                row(false, &[(0, 2, "fg")]),
            ],
        ),
    );
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -1));
    let place = ReadingPlace::capture(&model, &view).unwrap();
    send(&mut model, frame(2, 8, 2, 0));
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(0, 1, 0)),
        },
    );
    send(
        &mut model,
        history(
            40,
            8,
            vec![
                row(true, &[(0, 3, "abc"), (3, 2, "界"), (5, 3, "def")]),
                row(false, &[(0, 1, "g")]),
            ],
        ),
    );
    sync_view(&mut view, &mut model);
    assert!(place.restore(&model, &mut view));
    assert_eq!(top_line(&view, &model), 40);
}

/// A narrower pane can wrap one logical line past the triple-click
/// search cap. Preserve the full offset without retaining the line.
#[test]
fn a_long_line_keeps_a_fixed_size_reading_place() {
    assert!(size_of::<ReadingPlace>() <= 64);
    let mut model = opened(2, 2, 5000);
    send(&mut model, frame(1, 2, 2, 0));
    let mut rows = vec![row(true, &[(0, 2, "ab")]); 2100];
    rows.push(row(false, &[(0, 1, "z")]));
    send(&mut model, history(0, 2, rows));
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -1));
    let place = ReadingPlace::capture(&model, &view).unwrap();
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(0, 1, 0)),
        },
    );
    let mut rows = vec![row(true, &[(0, 4, "abab")]); 1050];
    rows.push(row(false, &[(0, 1, "z")]));
    send(&mut model, history(0, 4, rows));
    sync_view(&mut view, &mut model);
    assert!(place.restore(&model, &mut view));
    assert_eq!(top_line(&view, &model), 1050);
}

/// With identical neighbors throughout, even a search by context would
/// pick the wrong prompt. The third surviving prompt is the fifth original.
#[test]
fn a_reading_place_distinguishes_repeated_lines_after_eviction() {
    let mut model = opened(8, 2, 20);
    send(&mut model, frame(1, 8, 2, 0));
    let lines = |s: &str| {
        s.chars()
            .map(|c| row(false, &[(0, 1, &c.to_string())]))
            .collect()
    };
    send(&mut model, history(0, 8, lines("PPPPPPPPPP")));
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -6));
    assert_eq!(top_line(&view, &model), 4);
    let place = ReadingPlace::capture(&model, &view).unwrap();
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(2, 10, 0)),
        },
    );
    send(&mut model, history(20, 8, lines("PP")));
    sync_view(&mut view, &mut model);
    assert!(!place.restore(&model, &mut view));
    assert!(view.is_following());
    send(&mut model, history(22, 8, lines("PPPPPP")));
    sync_view(&mut view, &mut model);
    assert!(place.restore(&model, &mut view));
    assert_eq!(top_line(&view, &model), 22);
}

/// A resize can deliver the new screen first. While the old history is
/// still visible, the offset depends on its original width.
#[test]
fn a_reading_place_ignores_a_rewrapped_screen_during_capture() {
    let mut model = opened(4, 2, 20);
    send(&mut model, frame(1, 4, 2, 0));
    send(
        &mut model,
        history(
            0,
            4,
            vec![row(true, &[(0, 4, "abcd")]), row(true, &[(0, 4, "efgh")])],
        ),
    );
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -1));
    send(&mut model, rows(vec![(0, row(false, &[(0, 1, "j")]))]));
    send(&mut model, frame(2, 3, 2, 0));
    sync_view(&mut view, &mut model);
    let place = ReadingPlace::capture(&model, &view).unwrap();
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(0, 0, 9)),
        },
    );
    send(
        &mut model,
        history(
            0,
            3,
            ["abc", "def", "ghi"]
                .into_iter()
                .map(|text| row(true, &[(0, 3, text)]))
                .collect(),
        ),
    );
    sync_view(&mut view, &mut model);
    assert!(place.restore(&model, &mut view));
    assert_eq!(top_line(&view, &model), 1);
}

/// A taller pane can reclaim the following lines. The last history row
/// should stay anchored, but a row now on screen mustn't pull the view
/// back into history when output next scrolls.
#[test]
fn growing_the_pane_moves_reading_place_context_onto_the_screen() {
    let mut model = opened(4, 2, 20);
    let line = |text: &str| row(false, &[(0, 1, text)]);
    send(&mut model, frame(1, 4, 2, 0));
    send(
        &mut model,
        history(0, 4, vec![line("a"), line("b"), line("c")]),
    );
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -3));
    let above = ReadingPlace::capture(&model, &view).unwrap();
    assert!(view.scroll_lines(&model, 1));
    let on_screen = ReadingPlace::capture(&model, &view).unwrap();
    send(&mut model, rows(vec![(0, line("b")), (1, line("c"))]));
    send(&mut model, frame(2, 4, 4, 0));
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(0, 1, 0)),
        },
    );
    send(&mut model, history(0, 4, vec![line("a")]));
    sync_view(&mut view, &mut model);
    assert!(above.restore(&model, &mut view));
    assert_eq!(top_line(&view, &model), 0);
    view.follow();
    assert!(on_screen.restore(&model, &mut view));
    assert!(view.is_following());
    send(&mut model, history(1, 4, vec![line("b")]));
    send(&mut model, frame(3, 4, 4, 1));
    sync_view(&mut view, &mut model);
    assert!(on_screen.restore(&model, &mut view));
    assert!(view.is_following());
}

/// A palette resend can pause just before the last prompt. The identical
/// prompt on the screen must not consume the place, even on an idle replay.
#[test]
fn a_prompt_on_the_unchanged_screen_cannot_consume_a_partial_resend() {
    // Widening without reflow leaves the same two lines on screen.
    // A width change alone is no evidence that a prompt moved.
    for cols in [4, 5] {
        let mut model = opened(4, 2, 20);
        let line = |text: &str| row(false, &[(0, 1, text)]);
        send(&mut model, rows(vec![(0, line(">"))]));
        send(&mut model, frame(1, 4, 2, 0));
        send(
            &mut model,
            history(0, 4, vec![line("a"), line("b"), line(">")]),
        );
        let mut view = Viewport::default();
        sync_view(&mut view, &mut model);
        assert!(view.scroll_lines(&model, -1));
        assert_eq!(top_line(&view, &model), 2);
        send(&mut model, rows(vec![(0, line(">"))]));
        send(&mut model, frame(2, cols, 2, 0));
        sync_view(&mut view, &mut model);
        let place = ReadingPlace::capture(&model, &view).unwrap();
        send(
            &mut model,
            GridOutput::HistoryReset {
                origin: Some(origin(0, 3, 0)),
            },
        );
        send(&mut model, history(0, cols, vec![line("a"), line("b")]));
        sync_view(&mut view, &mut model);
        model.reveal();
        assert!(!place.restore(&model, &mut view));
        send(&mut model, history(2, cols, vec![line(">")]));
        sync_view(&mut view, &mut model);
        assert!(place.restore(&model, &mut view));
        assert_eq!(top_line(&view, &model), 2);
    }
}

/// The first live row can complete a wrapped prefix by coincidence.
/// A palette reset cannot have pulled the missing row onto the screen.
#[test]
fn a_screen_duplicate_cannot_supply_a_wrapped_offset_between_chunks() {
    let mut model = opened(4, 2, 20);
    let part = |text: &str| row(true, &[(0, 4, text)]);
    send(&mut model, rows(vec![(0, row(false, &[(0, 4, "zzzz")]))]));
    send(&mut model, frame(1, 4, 2, 0));
    send(&mut model, history(0, 4, vec![part("abcd"), part("zzzz")]));
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -1));
    assert_eq!(top_line(&view, &model), 1);
    let place = ReadingPlace::capture(&model, &view).unwrap();
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(0, 0, 8)),
        },
    );
    assert!(!place.in_history(Some(origin(0, 0, 4))));
    send(&mut model, history(0, 4, vec![part("abcd")]));
    sync_view(&mut view, &mut model);
    assert!(!place.restore(&model, &mut view));
    send(&mut model, history(1, 4, vec![part("zzzz")]));
    sync_view(&mut view, &mut model);
    assert!(place.restore(&model, &mut view));
    assert_eq!(top_line(&view, &model), 1);
}

/// Both replays deliver exactly the same prompts. Only the boundary at
/// attach says whether the second prompt scrolled off after the snapshot.
#[test]
fn identical_prompts_use_the_cutoff_even_after_a_late_append() {
    let mut model = opened(4, 2, 20);
    let prompts = || vec![row(false, &[(0, 1, ">")]); 2];
    send(&mut model, frame(1, 4, 2, 0));
    send(&mut model, history(0, 4, prompts()));
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -1));
    let place = ReadingPlace::capture(&model, &view).unwrap();
    for end in [1, 2] {
        let mut model = opened_at(4, 2, 20, origin(0, end, 0));
        let mut view = Viewport::default();
        send(&mut model, frame(1, 4, 2, 0));
        send(&mut model, history(100, 4, prompts()));
        sync_view(&mut view, &mut model);
        assert!(place.restore(&model, &mut view));
        assert_eq!(view.is_following(), end == 1);
        assert_eq!(top_line(&view, &model), if end == 1 { 102 } else { 101 });
    }
}

/// Clearing scrollback and rebuilding the terminal both allow reuse of
/// line zero. An older sender can't rule out either one.
#[test]
fn a_reading_place_follows_after_a_clear_or_reconstruction_or_missing_origin() {
    let mut model = opened(4, 2, 20);
    send(&mut model, frame(1, 4, 2, 0));
    send(&mut model, history(0, 4, vec![row(false, &[])]));
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -1));
    let place = ReadingPlace::capture(&model, &view).unwrap();
    for replacement in [
        Some(HistoryOrigin {
            clears: 1,
            ..origin(0, 1, 0)
        }),
        Some(HistoryOrigin {
            generation: [2; 16],
            ..origin(0, 1, 0)
        }),
        None,
    ] {
        send(
            &mut model,
            GridOutput::HistoryReset {
                origin: replacement,
            },
        );
        send(&mut model, history(0, 4, vec![row(false, &[])]));
        sync_view(&mut view, &mut model);
        assert!(view.scroll_lines(&model, -1));
        assert_eq!(
            ReadingPlace::capture(&model, &view).is_some(),
            replacement.is_some()
        );
        assert!(place.restore(&model, &mut view));
        assert!(view.is_following());
    }
}

/// The first append skips a whole blank line and part of the next.
/// Another append evicts the rest of that line. Counting physical rows
/// or ignoring the skipped prefix would both lose the third line.
#[test]
fn a_reading_place_counts_skipped_and_evicted_rows() {
    let mut model = opened(4, 2, 2);
    send(&mut model, frame(1, 4, 2, 0));
    let blank = || row(false, &[]);
    send(
        &mut model,
        history(10, 4, vec![blank(), row(true, &[]), blank(), blank()]),
    );
    send(&mut model, history(14, 4, vec![blank()]));
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -2));
    assert_eq!(top_line(&view, &model), 13);
    let place = ReadingPlace::capture(&model, &view).unwrap();
    assert!(!place.in_history(Some(origin(0, 2, 0))));
    assert!(place.in_history(Some(origin(0, 3, 0))));
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(0, 4, 0)),
        },
    );
    send(&mut model, history(20, 4, vec![blank(); 4]));
    sync_view(&mut view, &mut model);
    assert!(place.restore(&model, &mut view));
    assert_eq!(top_line(&view, &model), 22);
}

/// The host can trim the front of a long wrapped line without ever
/// dropping a whole line. Its next snapshot starts at the retained cell.
#[test]
fn a_trimmed_first_line_starts_at_the_first_retained_cell() {
    let mut model = opened(4, 2, 20);
    send(&mut model, frame(1, 4, 2, 0));
    let wrap = || row(true, &[]);
    send(&mut model, history(0, 4, vec![wrap(); 3]));
    let mut append = history(3, 4, vec![wrap()]);
    if let GridOutput::History { oldest, .. } = &mut append {
        *oldest = 2;
    }
    send(&mut model, append);
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert_eq!(model.history().front().unwrap().number, 2);
    assert!(view.scroll_lines(&model, -1));
    let place = ReadingPlace::capture(&model, &view).unwrap();
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(0, 0, 8)),
        },
    );
    send(&mut model, history(0, 4, vec![wrap(); 2]));
    sync_view(&mut view, &mut model);
    assert!(place.restore(&model, &mut view));
    assert_eq!(top_line(&view, &model), 1);
}

/// An evicted line still has a valid generation. Wait for the first row
/// and show that row even when a loss notice sits above it.
#[test]
fn an_evicted_place_clamps_to_the_oldest_retained_row() {
    let mut model = opened(4, 2, 20);
    send(&mut model, frame(1, 4, 2, 0));
    send(&mut model, history(0, 4, vec![row(false, &[]); 3]));
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -2));
    let place = ReadingPlace::capture(&model, &view).unwrap();
    let mut state = model.state().unwrap();
    state.history_trimmed = true;
    send(&mut model, GridOutput::State(state));
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(2, 4, 0)),
        },
    );
    sync_view(&mut view, &mut model);
    assert!(!place.restore(&model, &mut view));
    send(&mut model, history(8, 4, vec![row(false, &[]); 2]));
    sync_view(&mut view, &mut model);
    assert!(place.restore(&model, &mut view));
    assert_eq!(top_line(&view, &model), 8);
}

/// Cell ten falls in the second row at width seven. Recapturing that
/// row's first cell would drift to row zero when the pane widens again.
#[test]
fn repeated_rewraps_keep_the_cell_within_the_row() {
    let mut model = opened(10, 2, 20);
    send(&mut model, frame(1, 10, 2, 0));
    send(
        &mut model,
        history(0, 10, vec![row(true, &[]), row(false, &[])]),
    );
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -1));
    for (rev, cols) in [(2, 7), (3, 10)] {
        let place = ReadingPlace::capture(&model, &view).unwrap();
        send(&mut model, frame(rev, cols, 2, 0));
        send(
            &mut model,
            GridOutput::HistoryReset {
                origin: Some(origin(0, 1, 0)),
            },
        );
        send(
            &mut model,
            history(0, cols, vec![row(true, &[]), row(false, &[])]),
        );
        sync_view(&mut view, &mut model);
        assert!(place.restore(&model, &mut view));
        assert_eq!(top_line(&view, &model), 1);
    }
}

/// A repeated prompt in history must not win over the prompt that moved
/// onto the screen. A complete repaint can leave the shift count at zero,
/// so the restore has to settle before the next append.
#[test]
fn a_prompt_now_on_screen_wins_over_an_earlier_copy() {
    let mut model = opened(4, 2, 20);
    let prompt = || row(false, &[(0, 1, ">")]);
    send(&mut model, frame(1, 4, 2, 0));
    send(&mut model, history(0, 4, vec![prompt(), prompt()]));
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert!(view.scroll_lines(&model, -1));
    assert_eq!(top_line(&view, &model), 1);
    let place = ReadingPlace::capture(&model, &view).unwrap();
    send(&mut model, rows(vec![(0, prompt()), (1, prompt())]));
    send(&mut model, frame(2, 4, 3, 0));
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(0, 1, 0)),
        },
    );
    sync_view(&mut view, &mut model);
    // The cutoff alone settles this before any rows arrive.
    assert!(place.restore(&model, &mut view));
    assert!(view.is_following());
    send(&mut model, history(0, 4, vec![prompt()]));
    sync_view(&mut view, &mut model);
    assert!(place.restore(&model, &mut view));
    assert!(view.is_following());
    send(&mut model, history(1, 4, vec![prompt()]));
    send(&mut model, frame(3, 4, 3, 0));
    sync_view(&mut view, &mut model);
    assert!(view.is_following());
}

/// After a recovery the supervisor numbers the rebuilt history from line 0 and marks it trimmed. The notice line
/// saying earlier output was lost must sit above line 0 rather than on it: numbered as a line, it once took line 0's
/// place and hid the oldest recovered line for good. R-RVW58 asks for the notice above the scrollback.
#[test]
fn the_notice_line_sits_above_history_that_starts_at_line_zero() {
    let mut model = opened(8, 3, 4);
    send(&mut model, frame(1, 8, 3, 0));
    let mut state = model.state().unwrap();
    state.history_trimmed = true;
    send(&mut model, GridOutput::State(state));
    let replay = || {
        history(
            0,
            8,
            vec![row(false, &[(0, 1, "A")]), row(false, &[(0, 1, "B")])],
        )
    };
    send(&mut model, replay());
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert_eq!(view.notice(&model), Some(view.first(&model)));
    assert!(view.scroll_lines(&model, i64::MIN));
    assert_eq!(view.row_at(&model, view.top(&model)), ViewRow::Notice);
    assert_eq!(view.row_at(&model, view.top(&model) + 1), ViewRow::Line(0));
    assert_eq!(view.row_at(&model, view.top(&model) + 2), ViewRow::Line(1));
    assert_eq!(view.top(&model) + 3, view.bottom(&model));
    // The notice precedes logical line zero. A reset reusing zero must
    // leave the notice in view when that's where the user stopped.
    let place = ReadingPlace::capture(&model, &view).unwrap();
    send(
        &mut model,
        GridOutput::HistoryReset {
            origin: Some(origin(0, 2, 0)),
        },
    );
    send(&mut model, replay());
    assert!(sync_view(&mut view, &mut model));
    assert!(place.restore(&model, &mut view));
    assert_eq!(view.row_at(&model, view.top(&model)), ViewRow::Notice);
    assert!(view.scroll_lines(&model, 1));
    assert_eq!(top_line(&view, &model), 0);
    assert_eq!(model.line(0).unwrap().1.text(0, 1), "A");
    // A live alternate screen hides history and its notice. A final frame on that same screen is part of the log.
    state.alt_screen = true;
    send(&mut model, GridOutput::State(state));
    sync_view(&mut view, &mut model);
    assert_eq!(view.notice(&model), None);
    assert_eq!(view.first(&model), view.bottom(&model));
    state.exit = Some(ExitState::Signal(15));
    send(&mut model, GridOutput::State(state));
    sync_view(&mut view, &mut model);
    assert_eq!(view.top(&model), view.bottom(&model));
    assert_eq!(view.notice(&model), Some(view.first(&model)));
    assert!(view.scroll_lines(&model, i64::MIN));
    assert_eq!(view.row_at(&model, view.top(&model)), ViewRow::Notice);
    assert_eq!(view.row_at(&model, view.top(&model) + 1), ViewRow::Line(0));
}

/// A recovery that kept no history at all still has its notice, one row above the screen's first line (numbered 0),
/// which a notice numbered as a line would have landed on, losing the notice behind the screen row.
#[test]
fn the_notice_line_sits_above_a_screen_with_no_history() {
    let mut model = opened(8, 3, 4);
    send(&mut model, frame(1, 8, 3, 0));
    let mut state = model.state().unwrap();
    state.history_trimmed = true;
    send(&mut model, GridOutput::State(state));
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    assert_eq!(model.screen_base(), 0);
    assert!(view.scroll_lines(&model, -1));
    assert_eq!(view.row_at(&model, view.top(&model)), ViewRow::Notice);
    assert_eq!(view.top(&model) + 1, view.bottom(&model));
    assert!(!view.scroll_lines(&model, -1));
}

/// Layout can measure the exit banner on either side of replay. The same
/// line must stay readable, and scrolling within the final frame alone
/// must never save the last unrelated line of history.
#[test]
fn the_reading_place_excludes_rows_clipped_by_the_pane() {
    let mut model = opened_at(4, 3, 20, origin(0, 3, 0));
    send(&mut model, frame(1, 4, 3, 0));
    let line = |text: &str| row(false, &[(0, 1, text)]);
    send(
        &mut model,
        history(0, 4, vec![line("a"), line("b"), line("c")]),
    );
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    view.set_top_padding(1);
    view.scroll_lines(&model, -1);
    assert!(ReadingPlace::capture(&model, &view).is_none());
    view.scroll_lines(&model, -2);
    let place = ReadingPlace::capture(&model, &view).unwrap();
    view.follow();
    assert!(place.restore(&model, &mut view));
    assert_eq!(top_line(&view, &model), 0);
    view.set_top_padding(0);
    assert_eq!(top_line(&view, &model), 1);
}

/// The full lift can use blank positions before line zero, even when a recovery notice is also present.
#[test]
fn lifted_rows_leave_the_oldest_line_and_notice_reachable() {
    let mut model = opened(8, 3, 4);
    send(&mut model, frame(1, 8, 3, 0));
    let mut state = model.state().unwrap();
    let mut view = Viewport::default();
    for trimmed in [false, true] {
        state.history_trimmed = trimmed;
        send(&mut model, GridOutput::State(state));
        sync_view(&mut view, &mut model);
        view.set_top_padding(u16::MAX);
        let first_line = position_of(0);
        let first_content = first_line - u64::from(trimmed);
        let padding = u64::from(farhelm_proto::grid::GRID_MAX_DIMENSION);
        assert_eq!(view.first(&model), first_content - padding);
        assert_eq!(view.notice(&model), trimmed.then_some(first_line - 1));
        view.scroll_lines(&model, i64::MIN);
        assert_eq!(view.top(&model), view.first(&model));
        assert_eq!(view.row_at(&model, first_content - 1), ViewRow::Blank);
        if trimmed {
            assert_eq!(view.row_at(&model, first_content), ViewRow::Notice);
        }
        assert_eq!(view.row_at(&model, first_line), ViewRow::Line(0));
        view.set_top_padding(0);
        assert_eq!(view.top(&model), first_content);
    }
}

/// Wire history uses safe-integer line numbers. Navigation must saturate rather than wrap to
/// unrelated retained text, even for deltas larger than the entire buffer.
#[test]
fn viewport_navigation_saturates_at_large_absolute_line_numbers() {
    let mut model = opened(8, 2, 4);
    send(&mut model, frame(1, 8, 2, 0));
    send(
        &mut model,
        history(
            GRID_MAX_LINE_NUMBER - 2,
            8,
            vec![row(false, &[(0, 1, "A")]), row(false, &[(0, 1, "B")])],
        ),
    );
    let mut view = Viewport::default();
    sync_view(&mut view, &mut model);
    view.scroll_lines(&model, i64::MIN);
    assert_eq!(view.top(&model), position_of(GRID_MAX_LINE_NUMBER - 2));
    view.scroll_lines(&model, i64::MAX);
    assert!(view.is_following());
    assert_eq!(view.top(&model), position_of(GRID_MAX_LINE_NUMBER));
}

/// Commit a frame with a visible cursor safely inside every test's size.
fn frame(rev: u64, cols: u16, rows: u16, shift: u16) -> GridOutput {
    GridOutput::Frame {
        rev,
        cols,
        rows,
        shift,
        cursor: Cursor {
            x: 0,
            y: 0,
            visible: true,
            shape: CursorShape::Block,
            blink: true,
        },
    }
}

/// Stage a whole update; the final occurrence of a row index must win.
fn rows(entries: Vec<(u16, Row)>) -> GridOutput {
    GridOutput::Rows {
        rows: entries
            .into_iter()
            .map(|(y, row)| ScreenRow { y, row })
            .collect(),
        links: Vec::new(),
    }
}

/// Append history at its own width, independently of the current screen.
fn history(first: u64, cols: u16, rows: Vec<Row>) -> GridOutput {
    GridOutput::History {
        oldest: 0,
        first,
        cols,
        rows,
        links: Vec::new(),
    }
}

/// Catch-up is hidden until both the first screen and the separate relay
/// completion notice arrive. Even an empty rows message opens an update, so a
/// completion notice between it and its frame cannot release the placeholder.
#[test]
fn replay_visibility_and_atomic_screen_commits() {
    let mut model = GridModel::new(common::palette());
    assert!(model.mark_replay_complete().is_err());
    model = opened(4, 2, 10);
    send(&mut model, rows(vec![(0, row(false, &[(0, 3, "old")]))]));
    assert_eq!(model.terminal_text(), "\n");
    assert!(model.mark_replay_complete().is_err());
    send(&mut model, rows(vec![(0, row(false, &[(0, 3, "new")]))]));
    send(&mut model, frame(1, 4, 2, 0));
    assert_eq!(model.terminal_text(), "new\n");
    assert!(!model.is_visible());
    model.mark_replay_complete().unwrap();
    assert!(model.is_visible());
    assert!(model.take_damage().visibility);
    send(&mut model, rows(Vec::new()));
    assert!(model.mark_replay_complete().is_err());
}

/// Context-free fixtures cannot prove cross-message ordering. The shared
/// checker must reject a missing prefix, repeated hello, missing initial state,
/// and a state update inserted between staged rows and their frame.
#[test]
fn stream_ordering_is_enforced_before_model_mutation() {
    let hello = || GridOutput::Hello {
        agent_generation: None,
        origin: None,
        cols: 4,
        rows: 2,
        history_cap: 10,
    };
    let mut model = GridModel::new(common::palette());
    assert!(model.apply(&frame(1, 4, 2, 0).encode().unwrap()).is_err());
    send(&mut model, hello());
    assert!(model.apply(&frame(1, 4, 2, 0).encode().unwrap()).is_err());
    assert!(model.apply(&hello().encode().unwrap()).is_err());

    let mut model = opened(4, 2, 10);
    let old_state = model.state().unwrap();
    send(&mut model, rows(vec![(0, row(false, &[(0, 3, "new")]))]));
    let mut new_state = old_state;
    new_state.focus = true;
    assert!(
        model
            .apply(&GridOutput::State(new_state).encode().unwrap())
            .is_err()
    );
    assert_eq!(model.state(), Some(old_state));
    assert_eq!(model.revision(), None);
}

/// The GPUI app's helm client hands the model messages it already decoded, so `apply_output` is the path the app uses.
/// It must refuse exactly what `apply` refuses: skipping the ordering checker because decoding happened elsewhere would
/// let a misordered stream mutate the screen. Spec: a frame before the hello, and a second hello, are refused without
/// mutation; in-order decoded messages build the same screen as encoded ones.
#[test]
fn already_decoded_output_gets_the_same_ordering_checks() {
    let hello = || GridOutput::Hello {
        agent_generation: None,
        origin: None,
        cols: 4,
        rows: 2,
        history_cap: 10,
    };
    let mut model = GridModel::new(common::palette());
    assert!(model.apply_output(frame(1, 4, 2, 0)).is_err());
    let _ = model.apply_output(hello()).unwrap();
    assert!(model.apply_output(hello()).is_err());

    let mut decoded = opened(4, 2, 10);
    let mut encoded = opened(4, 2, 10);
    let update = || rows(vec![(0, row(false, &[(0, 3, "new")]))]);
    let _ = decoded.apply_output(update()).unwrap();
    let _ = decoded.apply_output(frame(1, 4, 2, 0)).unwrap();
    send(&mut encoded, update());
    send(&mut encoded, frame(1, 4, 2, 0));
    assert_eq!(decoded.screen(), encoded.screen());
    assert_eq!(decoded.revision(), Some(1));
}

/// A refused frame cannot expose buffered rows or change the committed size,
/// cursor, revision, or repaint record. The upstream checker also retains its
/// pending bounds until a valid committing frame arrives.
#[test]
fn invalid_frame_leaves_committed_and_pending_state_unchanged() {
    let mut model = opened(4, 2, 10);
    send(&mut model, frame(1, 4, 2, 0));
    model.take_damage();
    send(&mut model, rows(vec![(1, row(false, &[(0, 4, "next")]))]));
    let bad = frame(2, 3, 2, 0).encode().unwrap();
    assert!(model.apply(&bad).is_err());
    assert_eq!(model.size(), (4, 2));
    assert_eq!(model.revision(), Some(1));
    assert_eq!(model.terminal_text(), "\n");
    assert_eq!(model.take_damage(), Default::default());
    send(&mut model, frame(2, 4, 2, 0));
    assert_eq!(model.terminal_text(), "\nnext");
    assert!(model.apply(&frame(2, 4, 2, 0).encode().unwrap()).is_err());
}

/// A scroll commits by moving old rows before replacing new rows. Damage from
/// several unpainted frames must move with those rows; resize clears every old
/// row rather than letting stale cells survive at the new dimensions.
#[test]
fn shifts_resize_and_coalesced_damage() {
    let mut model = opened(4, 3, 10);
    send(
        &mut model,
        rows(vec![
            (0, row(false, &[(0, 1, "a")])),
            (1, row(false, &[(0, 1, "b")])),
            (2, row(false, &[(0, 1, "c")])),
        ]),
    );
    send(&mut model, frame(1, 4, 3, 0));
    model.take_damage();
    send(&mut model, rows(vec![(0, row(false, &[(0, 1, "x")]))]));
    send(&mut model, frame(2, 4, 3, 0));
    send(&mut model, history(0, 4, vec![row(false, &[(0, 1, "x")])]));
    send(&mut model, frame(3, 4, 3, 1));
    send(&mut model, history(1, 4, vec![row(false, &[(0, 1, "b")])]));
    send(&mut model, frame(4, 4, 3, 1));
    assert_eq!(model.terminal_text(), "c\n\n");
    let damage = model.take_damage();
    assert_eq!(damage.shift, 2);
    assert_eq!(damage.rows.into_iter().collect::<Vec<_>>(), [1, 2]);
    assert_eq!(model.line(1).unwrap().1.text(0, 4), "b   ");
    send(&mut model, rows(vec![(1, row(false, &[(0, 2, "ok")]))]));
    send(&mut model, frame(5, 2, 2, 1));
    assert_eq!(model.terminal_text(), "\nok");
    let damage = model.take_damage();
    assert!(damage.size && damage.all);
}

/// Absolute line numbers and original history widths survive cap eviction;
/// reset deliberately invalidates them and permits rebuilding at a new base.
/// Empty appends and cap-zero attachments still establish screen numbering.
#[test]
fn history_anchors_caps_empty_appends_and_reset() {
    let mut model = opened(4, 2, 2);
    send(
        &mut model,
        history(
            40,
            8,
            vec![
                row(false, &[(0, 5, "first")]),
                row(false, &[(0, 4, "kept")]),
            ],
        ),
    );
    send(
        &mut model,
        history(42, 3, vec![row(false, &[(0, 3, "new")])]),
    );
    assert!(model.line(40).is_none());
    assert_eq!(model.line(41).unwrap().0, 8);
    assert_eq!(model.line(41).unwrap().1.text(0, 8), "kept    ");
    assert_eq!(model.screen_base(), 43);
    assert!(
        model
            .apply(&history(99, 4, Vec::new()).encode().unwrap())
            .is_err()
    );
    assert_eq!(model.screen_base(), 43);
    model.take_damage();
    send(&mut model, GridOutput::HistoryReset { origin: None });
    assert!(model.take_damage().history_reset);
    assert!(model.history().is_empty());
    send(&mut model, history(7, 9, Vec::new()));
    assert_eq!(model.screen_base(), 7);
    assert!(model.line(41).is_none());

    let mut zero = opened(1, 1, 0);
    send(&mut zero, history(100, 1, vec![row(false, &[]); 3]));
    assert!(zero.history().is_empty());
    assert_eq!(zero.screen_base(), 103);
}

/// A single new row can displace several retained rows. Keep selections
/// on the surviving suffix and change the screen base only by the append.
#[test]
fn the_sender_can_evict_multiple_rows_without_resetting_selection() {
    let mut model = opened(4, 2, farhelm_proto::grid::GRID_MAX_HISTORY_CAP);
    send(
        &mut model,
        history(
            40,
            4,
            vec![
                row(false, &[(0, 4, "old1")]),
                row(false, &[(0, 4, "old2")]),
                row(false, &[(0, 4, "kept")]),
            ],
        ),
    );
    assert_eq!(model.history().len(), 3);
    model.take_damage();
    send(
        &mut model,
        GridOutput::History {
            first: 43,
            oldest: 42,
            cols: 4,
            rows: vec![row(false, &[(0, 3, "new")])],
            links: Vec::new(),
        },
    );
    assert!(model.line(41).is_none());
    assert_eq!(model.screen_base(), 44);
    assert_eq!(model.history().len(), 2);
    assert_eq!(
        model.selection_text(
            Position { line: 42, col: 0 },
            Position { line: 42, col: 4 },
            SelectionMode::Linear
        ),
        "kept"
    );
    let damage = model.take_damage();
    assert!(damage.history && !damage.history_reset);
}

/// A peer announcing the largest cap can send over 100,000 narrow rows
/// after a reflow. That allowance must shrink again for wide history.
#[test]
fn the_viewer_bounds_retained_rows_at_the_history_width() {
    let mut model = opened(2, 2, farhelm_proto::grid::GRID_MAX_HISTORY_CAP);
    send(&mut model, history(0, 2, vec![row(false, &[]); 100_001]));
    assert_eq!(model.history().len(), 100_001);
    send(&mut model, GridOutput::HistoryReset { origin: None });
    send(&mut model, history(0, 1000, vec![row(false, &[]); 100_001]));
    assert_eq!(
        model.history().len(),
        farhelm_proto::grid::history_row_limit(1000)
    );
    assert!(model.history().len() < 25_000);
    assert_eq!(model.screen_base(), 100_001);
}

/// History row counts are bounded by encoded bytes, not by an invented cap
/// per message. A valid append larger than the retention cap is accepted and
/// retains precisely its newest lines, including every line number.
#[test]
fn large_valid_history_append_is_not_rejected_by_a_client_only_count_limit() {
    let mut model = opened(1, 1, 2);
    send(&mut model, history(500, 1, vec![row(false, &[]); 100_001]));
    assert_eq!(
        model
            .history()
            .iter()
            .map(|line| line.number)
            .collect::<Vec<_>>(),
        [100_499, 100_500]
    );
    assert_eq!(model.screen_base(), 100_501);
}

/// Long OSC 8 targets must be allocated once per message table entry rather
/// than once per cell. Sharing survives across rows and history cap eviction;
/// unused or skipped rows must not keep extra references to the shared target.
#[test]
fn osc8_targets_are_shared_across_runs_and_rows() {
    let mut model = opened(10, 3, 2);
    let mut linked = row(false, &[]);
    linked.runs = (0..10)
        .map(|col| Run {
            col,
            width: 1,
            text: "x".into(),
            style: Style::PLAIN,
            link: Some(0),
        })
        .collect();
    let target = Link {
        id: "i".repeat(250),
        uri: format!("https://example.test/{}", "x".repeat(2000)),
    };
    send(
        &mut model,
        GridOutput::Rows {
            rows: (0..3)
                .map(|y| ScreenRow {
                    y,
                    row: linked.clone(),
                })
                .collect(),
            links: vec![target.clone()],
        },
    );
    send(&mut model, frame(1, 10, 3, 0));
    let first = model.screen()[0].runs[0].link.as_ref().unwrap();
    for row in model.screen() {
        for run in &row.runs {
            assert!(Arc::ptr_eq(first, run.link.as_ref().unwrap()));
        }
    }
    assert_eq!(Arc::strong_count(first), 30);
    assert_eq!(first.as_ref(), &target);

    send(
        &mut model,
        GridOutput::History {
            oldest: 0,
            first: 40,
            cols: 10,
            rows: vec![linked; 3],
            links: vec![target.clone()],
        },
    );
    let first = model.history()[0].row.runs[0].link.as_ref().unwrap();
    for line in model.history() {
        for run in &line.row.runs {
            assert!(Arc::ptr_eq(first, run.link.as_ref().unwrap()));
        }
    }
    assert_eq!(Arc::strong_count(first), 20);
    assert_eq!(first.as_ref(), &target);
    assert!(!Arc::ptr_eq(
        first,
        model.screen()[0].runs[0].link.as_ref().unwrap()
    ));
}

/// Selection endpoints may lie anywhere in u64, while valid retained lines
/// can start at the protocol's last history number and screen rows follow it.
/// Clamping must neither underflow on an unopened model nor loop over a huge
/// absent prefix/suffix, and screen numbering must agree with `line()`.
#[test]
fn selection_clamps_to_retained_lines_at_numeric_boundaries() {
    let pos = |line, col| Position { line, col };
    assert_eq!(
        GridModel::new(common::palette()).selection_text(
            pos(0, 0),
            pos(u64::MAX, 1),
            SelectionMode::Linear
        ),
        ""
    );
    let mut model = opened(1, 2, 1);
    let last_history = farhelm_proto::grid::GRID_MAX_LINE_NUMBER;
    send(
        &mut model,
        history(last_history, 1, vec![row(false, &[(0, 1, "h")])]),
    );
    send(
        &mut model,
        rows(vec![
            (0, row(false, &[(0, 1, "a")])),
            (1, row(false, &[(0, 1, "b")])),
        ]),
    );
    send(&mut model, frame(1, 1, 2, 0));
    assert_eq!(model.screen_base(), last_history + 1);
    assert_eq!(model.line(last_history + 2).unwrap().1.text(0, 1), "b");
    assert_eq!(
        model.selection_text(pos(0, 0), pos(u64::MAX, 1), SelectionMode::Linear),
        "h\na\nb"
    );
    assert_eq!(
        model.selection_text(
            pos(last_history + 1, 0),
            pos(last_history + 1, 1),
            SelectionMode::Linear
        ),
        "a"
    );
    assert_eq!(
        model.selection_text(pos(u64::MAX, 0), pos(u64::MAX, 1), SelectionMode::Linear),
        ""
    );
}

/// OSC 52 effects are delivered only when complete, without retaining a queue
/// of completed writes. A primary-selection write must never overwrite the
/// user's clipboard, but its completed-write effect suppresses misleading copy
/// guidance. Interrupted writes fail the same checker as screen data.
#[test]
fn clipboard_parts_are_atomic_and_primary_is_ignored() {
    let mut model = opened(1, 1, 0);
    let part = |target, text: &str, last| {
        GridOutput::Clipboard {
            target,
            text: text.into(),
            last,
        }
        .encode()
        .unwrap()
    };
    let partial = model
        .apply(&part(ClipboardTarget::Clipboard, "one ", false))
        .unwrap();
    assert_eq!(partial.clipboard_text, None);
    assert!(!partial.clipboard_written);
    assert!(model.apply(&frame(1, 1, 1, 0).encode().unwrap()).is_err());
    assert_eq!(
        model
            .apply(&part(ClipboardTarget::Clipboard, "中", true))
            .unwrap()
            .clipboard_text
            .as_deref(),
        Some("one 中")
    );
    let primary = model
        .apply(&part(ClipboardTarget::Primary, "ignored", true))
        .unwrap();
    assert_eq!(primary.clipboard_text, None);
    assert!(primary.clipboard_written);
    assert_eq!(
        model
            .apply(&part(ClipboardTarget::Clipboard, "next", true))
            .unwrap()
            .clipboard_text
            .as_deref(),
        Some("next")
    );
}

/// Copying joins soft wraps at each line's original width and skips the unused
/// cell before a wide wrap even when its background is painted. It keeps combining
/// marks and excludes a wide glyph whose first cell lies before the selection.
/// Rectangles never join wraps.
#[test]
fn selection_uses_cells_original_widths_and_farhelm_trimming() {
    let mut model = opened(4, 2, 10);
    let mut history_head = padded_row(&[(0, 4, "abcd"), (4, 1, " ")]);
    history_head.runs[1].style.bg = Color::Palette(2);
    send(
        &mut model,
        history(
            40,
            5,
            vec![
                history_head,
                row(false, &[(0, 2, "中"), (2, 1, "e\u{301}")]),
            ],
        ),
    );
    send(
        &mut model,
        rows(vec![
            (0, row(true, &[(0, 1, "a"), (2, 1, "b")])),
            (1, row(false, &[(0, 1, "c"), (1, 1, "\u{a0}"), (2, 1, "d")])),
        ]),
    );
    send(&mut model, frame(1, 4, 2, 0));
    let pos = |line, col| Position { line, col };
    assert_eq!(
        model.selection_text(pos(40, 0), pos(41, 5), SelectionMode::Linear),
        "abcd中e\u{301}"
    );
    assert_eq!(
        model.selection_text(pos(41, 1), pos(41, 3), SelectionMode::Linear),
        "e\u{301}"
    );
    assert_eq!(
        model.selection_text(pos(41, 0), pos(41, 1), SelectionMode::Linear),
        "中"
    );
    assert_eq!(
        model.selection_text(pos(42, 0), pos(43, 4), SelectionMode::Linear),
        "a b c d"
    );
    assert_eq!(
        model.selection_text(pos(43, 4), pos(42, 0), SelectionMode::Linear),
        "a b c d"
    );
    assert_eq!(
        model.selection_text(pos(42, 0), pos(43, 3), SelectionMode::Column),
        "a b\nc d"
    );
    assert_eq!(
        model.selection_text(pos(0, 0), pos(u64::MAX, 4), SelectionMode::Column),
        "abcd\n中e\u{301}\na b\nc d"
    );
}

/// Double/triple-click ranges follow cells across soft wraps, including the
/// unusual clicked-separator rule and the padding before a wrapped wide glyph.
#[test]
fn selection_word_and_line_ranges_match_cell_owned_text() {
    let mut model = opened(8, 2, 10);
    send(&mut model, frame(1, 8, 2, 0));
    send(
        &mut model,
        history(
            100,
            8,
            vec![
                row(true, &[(0, 8, "(foo)  x")]),
                row(false, &[(0, 4, "yz a")]),
                padded_row(&[(0, 7, "abcdefg")]),
                row(false, &[(0, 2, "中"), (2, 1, "z")]),
            ],
        ),
    );
    let pos = |line, col| Position { line, col };
    for (at, start, end, text) in [
        (pos(100, 0), pos(100, 0), pos(100, 4), "(foo"),
        (pos(100, 2), pos(100, 1), pos(100, 4), "foo"),
        (pos(100, 5), pos(100, 5), pos(100, 7), ""),
        (pos(100, 7), pos(100, 7), pos(101, 2), "xyz"),
        (pos(103, 1), pos(102, 0), pos(103, 3), "abcdefg中z"),
    ] {
        let range = model.word_range(at).unwrap();
        assert_eq!(range, Selection::new(start, end, SelectionMode::Linear));
        assert_eq!(
            model.selection_text(range.start, range.end, range.mode),
            text
        );
    }
    assert_eq!(
        model.line_range(pos(100, 3)),
        Some(Selection::new(
            pos(100, 0),
            pos(101, 8),
            SelectionMode::Linear
        ))
    );
    assert!(model.word_range(pos(99, 0)).is_none());
    let rectangle = Selection::new(pos(102, 6), pos(100, 2), SelectionMode::Column);
    assert_eq!(rectangle.columns(101, 8), 2..6);
    assert_eq!(rectangle.trim_before(101).unwrap().columns(101, 8), 2..6);
    let linear = Selection::new(pos(100, 6), pos(102, 2), SelectionMode::Linear);
    assert_eq!(linear.trim_before(101).unwrap().start, pos(101, 0));
    assert!(linear.trim_before(103).is_none());

    // The JS space search stops at the combining mark inside the next cell,
    // while its returned range still includes that whole cell. Treating a
    // whole fragment as merely "space" would incorrectly include column two.
    let mut marked = opened(4, 1, 0);
    send(
        &mut marked,
        rows(vec![(
            0,
            row(
                false,
                &[(0, 1, " "), (1, 1, " \u{301}"), (2, 1, " "), (3, 1, "x")],
            ),
        )]),
    );
    send(&mut marked, frame(1, 4, 1, 0));
    assert_eq!(
        marked.word_range(pos(0, 0)),
        Some(Selection::new(pos(0, 0), pos(0, 2), SelectionMode::Linear))
    );
}

/// A row can end in a real space followed by a wide glyph on the next row. The explicit padding bit is the only
/// reason to omit that last column from copying and word selection, even when the column has a colored run.
#[test]
fn copy_and_word_selection_respect_the_padding_bit() {
    let pos = |line, col| Position { line, col };
    for padding in [false, true] {
        for styled in [false, true] {
            let mut model = opened(4, 2, 10);
            let mut first = row(true, &[(0, 3, "abc")]);
            first.wide_wrap_padding = padding;
            if styled {
                first.runs.push(Run {
                    col: 3,
                    width: 1,
                    text: " ".into(),
                    style: Style {
                        bg: Color::Palette(2),
                        ..Style::PLAIN
                    },
                    link: None,
                });
            }
            send(
                &mut model,
                rows(vec![(0, first), (1, row(false, &[(0, 2, "界")]))]),
            );
            send(&mut model, frame(1, 4, 2, 0));
            assert_eq!(
                model.selection_text(pos(0, 0), pos(1, 2), SelectionMode::Linear),
                if padding { "abc界" } else { "abc 界" }
            );
            let word = model.word_range(pos(1, 0)).unwrap();
            assert_eq!(word.start, if padding { pos(0, 0) } else { pos(1, 0) });
            assert_eq!(word.end, pos(1, 2));
            assert_eq!(model.word_range(pos(0, 3)).is_none(), padding);
        }
    }
}

/// A single soft-wrapped program line can fill the history cap. Word lookup
/// must retain its cell budget, and logical-line lookup its independent row cap;
/// live alternate-screen lookup must not wander into the retained primary buffer.
#[test]
fn selection_searches_bound_long_wraps_and_hide_primary_history_on_alt() {
    let mut model = opened(8, 2, 4000);
    send(&mut model, frame(1, 8, 2, 0));
    for chunk in 0..12 {
        send(
            &mut model,
            history(
                100 + chunk * 250,
                8,
                vec![row(true, &[(0, 8, "abcdefgh")]); 250],
            ),
        );
    }
    let pos = |line, col| Position { line, col };
    assert_eq!(
        model.word_range(pos(1600, 3)),
        Some(Selection::new(
            pos(1344, 0),
            pos(1856, 8),
            SelectionMode::Linear
        ))
    );
    assert_eq!(
        model.line_range(pos(1600, 3)),
        Some(Selection::new(
            pos(600, 0),
            pos(2600, 8),
            SelectionMode::Linear
        ))
    );
    let mut state = model.state().unwrap();
    state.alt_screen = true;
    send(&mut model, GridOutput::State(state));
    assert!(model.word_range(pos(1600, 3)).is_none());
    assert_eq!(
        model
            .line_range(pos(model.screen_base(), 0))
            .unwrap()
            .start
            .line,
        model.screen_base()
    );
}

/// Primary history uses its own wrap markers. Revealing it after an alternate-screen
/// exit enables selection and links without joining the history to the final frame.
#[test]
fn exited_alternate_history_keeps_its_links_and_ends_at_the_screen_break() {
    let mut model = opened(20, 2, 4);
    send(
        &mut model,
        rows(vec![(0, row(false, &[(0, 9, "evil.test")]))]),
    );
    send(&mut model, frame(1, 20, 2, 0));
    send(
        &mut model,
        history(
            0,
            20,
            vec![
                row(true, &[(0, 20, "12345678901234567890")]),
                row(false, &[(0, 8, "finished")]),
                row(true, &[(0, 20, "https://example.test")]),
            ],
        ),
    );
    assert_eq!(model.screen_base(), 3);
    let pos = |line, col| Position { line, col };
    let mut state = model.state().unwrap();
    state.alt_screen = true;
    send(&mut model, GridOutput::State(state));
    assert!(model.link_at(pos(2, 1)).is_none());
    assert!(model.line_range(pos(2, 1)).is_none());

    state.exit = Some(ExitState::Code(0));
    send(&mut model, GridOutput::State(state));
    assert_eq!(
        model.link_at(pos(2, 1)).unwrap().uri,
        "https://example.test"
    );
    assert!(model.link_at(pos(3, 1)).is_none());
    let range = model.line_range(pos(2, 1)).unwrap();
    assert_eq!((range.start.line, range.end.line), (2, 2));
    let range = model.line_range(pos(3, 1)).unwrap();
    assert_eq!((range.start.line, range.end.line), (3, 3));
    assert_eq!(
        model.selection_text(pos(0, 0), pos(3, 9), SelectionMode::Linear),
        "12345678901234567890finished\nhttps://example.test\nevil.test"
    );
}

/// Style/default-color state remains typed and lossless; only drawing strips
/// bidi controls. Copying preserves received text, since display sanitization
/// must not silently change the model's evidence for a link or selection.
#[test]
fn display_sanitization_does_not_mutate_received_text() {
    let mut model = opened(3, 1, 0);
    send(
        &mut model,
        rows(vec![(0, row(false, &[(0, 1, "x\u{202e}"), (1, 1, "y")]))]),
    );
    send(&mut model, frame(1, 3, 1, 0));
    assert_eq!(display_text(&model.screen()[0].runs[0].text), "x");
    assert_eq!(model.terminal_text(), "x\u{202e}y");
    let mut state = model.state().unwrap();
    state.default_fg = Some(Color::Rgb { r: 1, g: 2, b: 3 });
    state.focus = true;
    state.mouse = MouseMode::Motion;
    send(&mut model, GridOutput::State(state));
    assert_eq!(model.state(), Some(state));
}
