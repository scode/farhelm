//! How much work a long conversation makes of an update, and how long that takes.
//!
//! The tests go by the counts of [`crate::direct_agent::tally`], which say the same on every machine. They use the fake
//! text system, since none of them depends on where a line wraps.
//!
//! The benchmarks at the end measure CPU time with the real text system, on the conversations of [`Fixture`]. They are
//! ignored, because a debug build's times say nothing about the app (R-5P4TJ). `.agents/validation.md` has the command,
//! which gives each a process of its own so that the memory it reports is its own.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::super::columns::tests::WORKERS;
use super::super::grid::{MEASURED_ROWS, WEIGHED_TABLES};
use super::super::tally::{self, Stage, counting::Update};
use super::super::transcript::{MAX_ITEMS, RowText, TRIM_ITEMS, Timing};
use super::super::view::Rendering;
use super::*;
use crate::launcher::view_tests::with_text_system;

// ---- Conversations -------------------------------------------------------------------------------------------------

/// The conversations that are measured, each long in a way of its own.
#[derive(Clone, Copy, Debug)]
pub(super) enum Fixture {
    /// Prompts and one-line replies in turn, this many together. Every tenth has a link.
    Plain(usize),
    /// One reply of this many lines, some of them wrapping.
    LongReply(usize),
    /// One table with four columns and this many rows below its heading ([`four_columns`]).
    Table(usize),
    /// 512 columns, with 2,000 rows that only have the first.
    Sparse,
    /// 200 tables of three rows, prose between them.
    ManyTables,
    /// Two tables of 200 rows with ten lines of prose between them.
    TwoTables,
    /// A table with one cell of 100 KB.
    GiantCell,
    /// The table whose later rows need other columns than its first ones ([`WORKERS`]).
    Adaptive,
    /// Turns of a prompt, six finished calls that fold away together, and a reply, this many together.
    Work(usize),
    /// 200 rows, the last with a character two cells wide where every other row has narrow ones.
    LateWide,
}

impl Fixture {
    /// What a session with this conversation sends to a view that attaches to it.
    pub(super) fn transcript(self) -> Vec<DirectAgentOutput> {
        let table = |lines: Vec<String>| vec![reply(&lines.join("\n"))];
        match self {
            Self::Plain(entries) => (0..entries)
                .map(|entry| {
                    if entry % 2 == 0 {
                        user_prompt(&format!("Question {entry}, what about the parser?"))
                    } else {
                        let end = if entry % 10 == 1 {
                            format!("See https://example.com/answer/{entry}")
                        } else {
                            "The parser keeps its last line open.".into()
                        };
                        // The delivery steps append to the final answer through reply().
                        let answer = format!("Answer {entry}. {end}");
                        if entry + 1 == entries {
                            reply(&answer)
                        } else {
                            reply_with_id(&format!("reply-{entry}"), &answer)
                        }
                    }
                })
                .collect(),
            Self::LongReply(lines) => table(
                (0..lines)
                    .map(|line| match line % 5 {
                        0 => format!("## Part {line}"),
                        1 => format!("- item {line} with `some code` and **bold** words"),
                        2 => format!("Line {line}. {}", "The words go on and wrap. ".repeat(8)),
                        3 => format!("Line {line} is at https://example.com/line/{line}"),
                        _ => format!("Line {line} is an ordinary line of the reply."),
                    })
                    .collect(),
            ),
            Self::Table(rows) => table(four_columns(rows)),
            Self::Sparse => {
                let titles: Vec<String> = (0..512).map(|column| format!("T{column}")).collect();
                let mut lines = vec![
                    format!("| {} |", titles.join(" | ")),
                    format!("|{}", " --- |".repeat(512)),
                ];
                lines.extend((0..2000).map(|row| format!("| cell {row} |")));
                table(lines)
            }
            Self::ManyTables => {
                let mut lines = Vec::new();
                for part in 0..200 {
                    if part > 0 {
                        lines.push(String::new());
                    }
                    lines.push(format!("Part {part} in short:"));
                    lines.push(String::new());
                    lines.extend(four_columns(3));
                }
                table(lines)
            }
            Self::TwoTables => {
                let mut lines = four_columns(200);
                lines.push(String::new());
                lines.extend((0..10).map(|line| format!("Between the tables, line {line}.")));
                lines.push(String::new());
                lines.extend(four_columns(200));
                table(lines)
            }
            Self::GiantCell => table(vec![
                "| Name | Log |".into(),
                "| --- | --- |".into(),
                format!("| build | {} |", "a line of the log ".repeat(5_700)),
            ]),
            Self::Adaptive => {
                let line = |cells: &[&str; 4]| format!("| {} |", cells.join(" | "));
                let mut lines = vec![line(&WORKERS[0]), "| --- | --- | --- | --- |".into()];
                lines.extend(WORKERS[1..].iter().map(line));
                table(lines)
            }
            Self::Work(turns) => (0..turns).flat_map(work).collect(),
            Self::LateWide => {
                let mut lines = four_columns(200);
                lines.push("| 200 | 完了しました | wide | done |".into());
                table(lines)
            }
        }
    }
}

impl Fixture {
    /// Whether some of it has links. The benchmark hovers over one.
    fn has_links(self) -> bool {
        !matches!(
            self,
            Self::Sparse | Self::GiantCell | Self::Adaptive | Self::Work(_)
        )
    }

    /// What the agent writes next, for the `time`th time. A conversation that ends in a table gets a row that fits its
    /// columns.
    fn next(self, time: usize) -> String {
        match self {
            Self::Plain(_) | Self::LongReply(_) | Self::Work(_) => format!("\nand line {time}"),
            Self::Sparse | Self::GiantCell => format!("\n| more {time} |"),
            Self::Adaptive => format!("\n| w-{time} | more | 1 minute | Idle. |"),
            Self::Table(_) | Self::ManyTables | Self::TwoTables | Self::LateWide => {
                format!("\n| {time} | more | worker-1 | done |")
            }
        }
    }

    /// A row that needs a wider column than any before it, wider every `time`.
    fn next_wider(self, time: usize) -> Option<String> {
        let name = "w".repeat(24 + 4 * time);
        match self {
            Self::Plain(_) | Self::LongReply(_) | Self::Work(_) => None,
            Self::Sparse | Self::GiantCell => Some(format!("\n| {name} |")),
            Self::Adaptive => Some(format!("\n| {name} | more | 1 minute | Idle. |")),
            Self::Table(_) | Self::ManyTables | Self::TwoTables | Self::LateWide => {
                Some(format!("\n| {time} | more | {name} | done |"))
            }
        }
    }

    /// How many rows and columns each of its tables has.
    fn tables(self) -> Vec<(usize, usize)> {
        match self {
            Self::Plain(_) | Self::LongReply(_) | Self::Work(_) => Vec::new(),
            Self::Table(rows) => vec![(rows + 1, 4)],
            Self::Sparse => vec![(2001, 512)],
            Self::ManyTables => vec![(4, 4); 200],
            Self::TwoTables => vec![(201, 4); 2],
            Self::GiantCell => vec![(2, 2)],
            Self::Adaptive => vec![(WORKERS.len(), 4)],
            Self::LateWide => vec![(202, 4)],
        }
    }

    /// Check that a view that has attached to it draws the conversation that is meant to be measured.
    fn assert_drawn(self, h: &mut Harness) {
        let (rows, tables) = h.read(|view, _| {
            let layout = view.transcript().layout();
            let tables = layout.tables.iter();
            let tables = tables.map(|table| (table.rows.len(), table.columns.len()));
            (layout.rows, tables.collect::<Vec<_>>())
        });
        assert_eq!(tables, self.tables(), "the premise: its tables");
        let expected = match self {
            Self::Plain(rows) | Self::LongReply(rows) => rows,
            // A prompt, the work folded to one row and the reply.
            Self::Work(turns) => 3 * turns,
            Self::GiantCell => {
                let RowText::Cells { cells, .. } = &rows[1].text else {
                    panic!("the premise: a table row");
                };
                let size: usize = cells[1].iter().map(|span| span.text.len()).sum();
                assert!(size > 90_000, "the premise: {size} bytes in one cell");
                2
            }
            Self::Table(_)
            | Self::Sparse
            | Self::ManyTables
            | Self::TwoTables
            | Self::Adaptive
            | Self::LateWide => return,
        };
        assert_eq!(rows.len(), expected, "the premise: its rows");
    }
}

/// The lines of a table with four columns and `rows` rows below its heading. The last column wraps in some rows, and
/// every tenth row has a link.
pub(super) fn four_columns(rows: usize) -> Vec<String> {
    let mut lines = vec![
        "| # | Task | Owner | State |".into(),
        "| --- | --- | --- | --- |".into(),
    ];
    lines.extend((0..rows).map(|row| {
        let state = if row % 9 < 5 {
            "done".into()
        } else {
            format!("waiting: {}", "for the test hosts to come back ".repeat(4))
        };
        let task = if row % 10 == 1 {
            format!("https://example.com/{row}")
        } else {
            format!("task number {row}")
        };
        format!("| {row} | {task} | worker-{} | {state} |", row % 7)
    }));
    lines
}

/// Turn `turn` of [`Fixture::Work`].
pub(super) fn work(turn: usize) -> Vec<DirectAgentOutput> {
    let mut events = vec![user_prompt(&format!("Step {turn}, please."))];
    for call in 0..6 {
        let id = format!("{turn}-{call}");
        events.push(DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            id: id.clone(),
            started_at_ms: Some(0),
            kind: ToolKind::Read,
            title: format!("notes/part-{call}.md"),
            locations: vec![],
            body: vec![],
        });
        events.push(DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            id,
            finished_at_ms: Some(1000),
            outcome: ToolOutcome::Completed,
            body: Some(vec![ToolBody::Text {
                text: "first line\nsecond line\nthird line".into(),
            }]),
        });
    }
    events.push(reply_with_id(
        &format!("reply-{turn}"),
        &format!("Step {turn} is done."),
    ));
    events
}

/// `text` as the agent writes it, with a time as a host sends it.
pub(super) fn reply(text: &str) -> DirectAgentOutput {
    reply_with_id("reply", text)
}

/// A multi-turn history has one stream per answer. Only the final one grows.
pub(super) fn reply_with_id(id: &str, text: &str) -> DirectAgentOutput {
    DirectAgentOutput::AssistantTextDelta {
        item_id: id.into(),
        revision: crate::direct_agent::tests::next_revision(),
        replace: false,
        observed_at_ms: Some(1000),
        text: text.into(),
    }
}

// ---- Updates -------------------------------------------------------------------------------------------------------

/// Work that only a changed transcript needs.
const READING: [Stage; 5] = [
    Stage::ItemsRead,
    Stage::ReplyBytesParsed,
    Stage::RowsCompared,
    Stage::SentencesMade,
    Stage::ItemsMatched,
];

/// Work that a frame does for every row it draws.
const DRAWING: [Stage; 6] = [
    Stage::RowsVisited,
    Stage::RowsBuilt,
    Stage::RowsLaidOut,
    Stage::PlacesRead,
    Stage::RowsPrepainted,
    Stage::RowsPainted,
];

/// Where the pointer rests: over the transcript in any pane of these tests, and right of what most lines say.
const REST: gpui::Point<gpui::Pixels> = gpui::point(px(600.), px(150.));

impl Harness<'_> {
    /// The work `step` caused, with every frame it took. Nothing here draws a frame of its own.
    pub(super) fn work_of(&mut self, step: impl FnOnce(&mut Self)) -> Update {
        self.cx.run_until_parked();
        tally::take();
        step(self);
        self.cx.run_until_parked();
        tally::take()
    }

    /// The next step of the pinned line's dots, which is all that moves while an agent works in silence. It comes after
    /// two or three ticks ([`crate::ticker::PULSE_CYCLE_TICKS`]).
    pub(super) fn pulse(&mut self) {
        let drawn = |h: &mut Self| h.read(|_, cx| crate::render_count::count("direct-agent", cx));
        let before = drawn(self);
        for _ in 0..3 {
            self.cx.executor().advance_clock(crate::ticker::TICK);
            self.cx.run_until_parked();
            if drawn(self) > before {
                return;
            }
        }
        panic!("the premise: the dots move");
    }

    /// Something else in the window changed, as when a session in the sidebar does. GPUI then draws all of the window.
    pub(super) fn sidebar(&mut self) {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| pane.update(cx, |_, cx| cx.notify()));
        self.cx.run_until_parked();
    }

    /// Leave the pointer over the transcript, as a reader does.
    pub(super) fn rest_pointer(&mut self) {
        self.cx.simulate_mouse_move(REST, None, Modifiers::none());
    }

    /// Turn the wheel over the transcript. Not by the transcript's drawn bounds, which an optimized build doesn't keep.
    pub(super) fn turn_wheel(&mut self, dy: f32) {
        self.cx.simulate_event(wheel_at(REST, dy));
    }
}

/// Why: a spinner's tick, a change in the sidebar and a turn of the wheel all draw the transcript again, several times
/// a second. None of them changes what it says, so reading it again would be work for nothing, and with a long reply a
/// lot of it (R-9AFFA).
///
/// Spec: with every row drawn, as for a screen reader, a reply that holds two tables and prose, and the pointer resting
/// on no link, each of the three is one pass that reads no item, parses no reply text, compares no row and makes no
/// sentence. The pass takes every row once through every stage of drawing. Only the forty rows with a link make a probe
/// for it, and only they are searched for one under the pointer (R-NFHM0).
#[gpui::test]
fn drawing_an_unchanged_transcript_reads_none_of_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Fixture::TwoTables.transcript(),
        turn_one(),
        Vec::new(),
    ));
    let rows = h.rows().len();
    assert_eq!(rows, 2 * 201 + 12, "the premise: two tables and prose");
    h.draw(Rendering::Whole);
    h.rest_pointer();
    let steps: [(_, fn(&mut Harness)); 3] = [
        ("a pulse", |h| h.pulse()),
        ("the sidebar", |h| h.sidebar()),
        ("the wheel", |h| h.turn_wheel(40.)),
    ];
    for (what, step) in steps {
        let work = h.work_of(step);
        assert_eq!(work.passes.len(), 1, "{what}: {work:?}");
        for stage in READING {
            assert_eq!(work.total(stage), 0, "{what}: {stage:?}");
        }
        for stage in DRAWING {
            assert_eq!(work.total(stage), rows, "{what}: {stage:?}");
        }
        assert_eq!(work.total(Stage::TablesVisited), 2, "{what}");
        assert_eq!(work.total(Stage::BodyRowsBuilt), 400, "{what}");
        assert_eq!(work.total(Stage::CellsBuilt), 2 * 201 * 4, "{what}");
        assert_eq!(work.total(Stage::ProbesMade), 2 * 20, "{what}");
        assert_eq!(work.total(Stage::LinkRowsScanned), 2 * 20, "{what}");
    }
}

/// Why: every reply of a long conversation shows how old it is, so a frame that draws all of them, as it does for a
/// screen reader, has a time to work out for each, also while the seconds of the agent's work go by (R-3WY57).
///
/// Spec: with twenty prompts and replies, every row drawn and the agent at work, a pulse works out the time of every
/// reply including the one still arriving. Following the newest rows sets the scroll position once.
#[gpui::test]
fn a_pulse_works_out_every_replys_age(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let transcript = Fixture::Plain(40).transcript();
    h.attach(snapshot(transcript, turn_one(), Vec::new()));
    h.draw(Rendering::Whole);
    let work = h.work_of(|h| h.pulse());
    assert_eq!(work.passes.len(), 1, "{work:?}");
    assert_eq!(work.total(Stage::TimesShown), 20);
    assert_eq!(work.total(Stage::ScrollsSet), 1);
}

/// Why: the counts for new output have to be told apart from those for drawing, or a cheaper redraw could hide that an
/// append got more expensive.
///
/// Spec: a row added to a growing table parses the whole reply and compares every row once, since a reply is read as
/// one piece, but only the new row needs a sentence.
#[gpui::test]
fn an_appended_row_makes_one_sentence(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let lines = four_columns(40).join("\n") + "\n";
    h.attach(snapshot(vec![reply(&lines)], turn_one(), Vec::new()));
    let rows = h.rows().len();
    let row = "| 40 | task number 40 | worker-5 | done |\n";
    let work = h.work_of(|h| h.send(reply(row)));
    assert_eq!(h.rows().len(), rows + 1, "the premise: one more row");
    assert_eq!(work.passes.len(), 1, "{work:?}");
    assert_eq!(work.total(Stage::SentencesMade), 1);
    assert_eq!(work.total(Stage::RowsCompared), rows + 1);
    assert!(work.total(Stage::ReplyBytesParsed) >= lines.len() + row.len());
}

/// Why: a session behind another tab goes on receiving output, for hours maybe. Drawing it there would cost as much as
/// in front.
///
/// Spec: output for a view that isn't drawn takes no pass and goes through no stage of drawing. Shown again, the view
/// draws all of it.
#[gpui::test]
fn output_for_a_hidden_transcript_draws_nothing(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        Fixture::Table(40).transcript(),
        turn_one(),
        Vec::new(),
    ));
    h.show(false);
    let work = h.work_of(|h| {
        for line in 0..10 {
            h.send(reply(&format!("\nline {line}")));
        }
    });
    assert!(work.passes.is_empty(), "{work:?}");
    for stage in DRAWING {
        assert_eq!(work.total(stage), 0, "{stage:?}");
    }
    let work = h.work_of(|h| h.show(true));
    assert_eq!(work.most(Stage::RowsPainted), 41 + 10);
}

// ---- Benchmarks ----------------------------------------------------------------------------------------------------

/// The real text system, counting the lines it is asked to shape. GPUI asks only for a line it didn't draw in the last
/// frame, so this is what its own cache doesn't save.
struct CountingText {
    real: gpui_wgpu::CosmicTextSystem,
    shaped: Arc<AtomicUsize>,
}

impl gpui::PlatformTextSystem for CountingText {
    fn add_fonts(&self, fonts: Vec<std::borrow::Cow<'static, [u8]>>) -> anyhow::Result<()> {
        self.real.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        self.real.all_font_names()
    }
    fn font_id(&self, descriptor: &gpui::Font) -> anyhow::Result<gpui::FontId> {
        self.real.font_id(descriptor)
    }
    fn font_metrics(&self, font_id: gpui::FontId) -> gpui::FontMetrics {
        self.real.font_metrics(font_id)
    }
    fn typographic_bounds(
        &self,
        font_id: gpui::FontId,
        glyph_id: gpui::GlyphId,
    ) -> anyhow::Result<gpui::Bounds<f32>> {
        self.real.typographic_bounds(font_id, glyph_id)
    }
    fn advance(
        &self,
        font_id: gpui::FontId,
        glyph_id: gpui::GlyphId,
    ) -> anyhow::Result<gpui::Size<f32>> {
        self.real.advance(font_id, glyph_id)
    }
    fn glyph_for_char(&self, font_id: gpui::FontId, ch: char) -> Option<gpui::GlyphId> {
        self.real.glyph_for_char(font_id, ch)
    }
    fn glyph_raster_bounds(
        &self,
        params: &gpui::RenderGlyphParams,
    ) -> anyhow::Result<gpui::Bounds<gpui::DevicePixels>> {
        self.real.glyph_raster_bounds(params)
    }
    fn rasterize_glyph(
        &self,
        params: &gpui::RenderGlyphParams,
        raster_bounds: gpui::Bounds<gpui::DevicePixels>,
    ) -> anyhow::Result<(gpui::Size<gpui::DevicePixels>, Vec<u8>)> {
        self.real.rasterize_glyph(params, raster_bounds)
    }
    fn layout_line(
        &self,
        text: &str,
        font_size: gpui::Pixels,
        runs: &[gpui::FontRun],
    ) -> gpui::LineLayout {
        self.shaped.fetch_add(1, Ordering::Relaxed);
        self.real.layout_line(text, font_size, runs)
    }
    fn recommended_rendering_mode(
        &self,
        font_id: gpui::FontId,
        font_size: gpui::Pixels,
    ) -> gpui::TextRenderingMode {
        self.real.recommended_rendering_mode(font_id, font_size)
    }
}

/// The CPU time this thread has used. A test window has no other thread and never waits, so an update takes this long
/// on a machine that has nothing else to do.
fn cpu_time() -> Duration {
    let time = rustix::time::clock_gettime(rustix::time::ClockId::ThreadCPUTime);
    Duration::new(
        u64::try_from(time.tv_sec).unwrap(),
        u32::try_from(time.tv_nsec).unwrap(),
    )
}

/// The most memory this process has had resident, in MB. Only Linux says.
fn peak_memory() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))?;
    let kb: u64 = line.trim().strip_suffix(" kB")?.parse().ok()?;
    Some(kb / 1024)
}

impl Harness<'_> {
    /// Where a link is that can be seen now.
    pub(super) fn visible_link(&mut self) -> Option<gpui::Point<gpui::Pixels>> {
        let rows = self.rows().len();
        self.read(|view, _| {
            let seen = view.scroll_view();
            (0..rows)
                .filter_map(|row| view.links.link_point(row, 0))
                .find(|at| seen.contains(at))
        })
    }
}

/// Runs the steps of a benchmark and prints a line of a Markdown table for each.
struct Bench<'a, 'b> {
    h: &'a mut Harness<'b>,
    fixture: Fixture,
    shaped: Arc<AtomicUsize>,
}

impl Bench<'_, '_> {
    /// Repeat `step` `times` times and print what one took: the median and the 95th percentile, and the counts of the
    /// last one, which it also returns. `step` is told how often it ran before.
    fn step(&mut self, name: &str, times: usize, step: impl FnMut(&mut Harness, usize)) -> Update {
        self.step_after(name, times, |_| {}, step)
    }

    /// [`Self::step`] with something to do before each `step` that isn't measured.
    fn step_after(
        &mut self,
        name: &str,
        times: usize,
        mut prepare: impl FnMut(&mut Harness),
        mut step: impl FnMut(&mut Harness, usize),
    ) -> Update {
        let mut took = Vec::with_capacity(times);
        let mut work = Update::default();
        let mut shaped = 0;
        for time in 0..times {
            prepare(self.h);
            self.h.cx.run_until_parked();
            tally::take();
            self.h.cx.update(|_, cx| crate::render_count::reset(cx));
            let before = self.shaped.load(Ordering::Relaxed);
            let start = cpu_time();
            step(self.h, time);
            self.h.cx.run_until_parked();
            took.push(cpu_time() - start);
            work = tally::take();
            shaped = self.shaped.load(Ordering::Relaxed) - before;
        }
        took.sort();
        let at = |part: usize| took[(took.len() * part).div_ceil(100) - 1].as_secs_f64() * 1e3;
        let sized = [MEASURED_ROWS, WEIGHED_TABLES]
            .map(|name| self.h.read(|_, cx| crate::render_count::count(name, cx)));
        let counts = [
            Stage::ReplyBytesParsed,
            Stage::RowsCompared,
            Stage::SentencesMade,
            Stage::RowsVisited,
            Stage::TimesShown,
            Stage::RowsBuilt,
            Stage::BodyRowsBuilt,
            Stage::CellsBuilt,
            Stage::ProbesMade,
            Stage::RowsLaidOut,
            Stage::RowsPainted,
            Stage::LinkRowsScanned,
        ]
        .map(|stage| work.total(stage).to_string());
        println!(
            "| {:?} | {name} | {times} | {:.2} | {:.2} | {} | {shaped} | {} | {} | {} |",
            self.fixture,
            at(50),
            at(95),
            work.passes.len(),
            sized[0],
            sized[1],
            counts.join(" | "),
        );
        work
    }
}

/// Measure everything a user does to a conversation of `fixture`, and everything that happens to it by itself.
fn benchmark(fixture: Fixture) {
    if cfg!(debug_assertions) {
        println!("NOTE: this is not an optimized build, so the times say nothing about the app");
    }
    println!(
        "| conversation | step | times | median ms | p95 ms | passes | lines shaped | table rows measured | \
         tables weighed | reply bytes | rows compared | sentences | rows visited | times | rows built | body rows | \
         cells | probes | rows laid out | rows painted | link rows |"
    );
    println!("|{}", " --- |".repeat(21));
    let shaped = Arc::new(AtomicUsize::new(0));
    let text = CountingText {
        real: gpui_wgpu::CosmicTextSystem::new_without_system_fonts(crate::assets::UI_FONT),
        shaped: shaped.clone(),
    };
    with_text_system(Arc::new(text), |cx| {
        let mut h = harness(cx);
        let mut bench = Bench {
            h: &mut h,
            fixture,
            shaped,
        };
        let attach = |h: &mut Harness, transcript| {
            h.fake().attach();
            deliver(&mut h.fake(), snapshot(transcript, turn_one(), Vec::new()));
            h.fake().replay_complete();
        };
        bench.h.rest_pointer();
        bench.step("first attach", 1, |h, _| attach(h, fixture.transcript()));
        fixture.assert_drawn(bench.h);
        bench.step("pulse at the end", 40, |h, _| h.pulse());
        let drop_link = |h: &mut Harness| h.fake().drop_proven_link();
        bench.step_after("reconnect", 5, drop_link, |h, _| {
            attach(h, fixture.transcript());
        });
        let (_, max) = bench.h.scroll();
        if max > px(200.) {
            // Two turns, since the first alone leaves the end by too little to stop following.
            bench.h.turn_wheel(60.);
            bench.h.turn_wheel(f32::from(max) / 2. - 60.);
            bench.h.cx.run_until_parked();
            let (offset, max) = bench.h.scroll();
            assert!(
                -max < offset && offset < px(0.),
                "the premise: {offset:?} of {max:?} is in the middle"
            );
            bench.step("pulse in the middle", 40, |h, _| h.pulse());
        }
        bench.step("sidebar", 40, |h, _| h.sidebar());
        bench.step("wheel", 40, |h, time| {
            h.turn_wheel(if time / 10 % 2 == 0 { 40. } else { -40. });
        });
        bench.step("to an end", 10, |h, time| {
            h.turn_wheel(if time % 2 == 0 { 1e7 } else { -1e7 });
        });
        if fixture.has_links() {
            let link = bench.h.visible_link().expect("the premise: a link in view");
            let hovered = bench.step("hover on and off a link", 20, |h, time| {
                let at = if time % 2 == 0 { link } else { REST };
                h.cx.simulate_mouse_move(at, None, Modifiers::none());
            });
            assert!(!hovered.passes.is_empty(), "the premise: it was hovered");
        }
        bench.h.choose();
        bench.step("typing", 20, |h, _| h.cx.simulate_input("a"));
        assert_eq!(
            bench.h.read(|view, cx| view.draft(cx)),
            Some("a".repeat(20)),
            "the premise: the editor took it"
        );
        bench.step("hover", 20, |h, time| {
            let at = gpui::point(px(120. + time as f32), px(150.));
            h.cx.simulate_mouse_move(at, None, Modifiers::none());
        });
        let drawer = bench.h.rows().into_iter().find_map(|row| row.drawer);
        if let Some(head) = drawer {
            let view = bench.h.view.clone();
            bench.step("fold", 10, |h, time| {
                let open = head.open != (time % 2 == 1);
                let head = DrawerHead {
                    open,
                    ..head.clone()
                };
                h.cx.update(|_, cx| view.update(cx, |view, cx| view.toggle_drawer(&head, cx)));
            });
        }
        bench.step("resize", 10, |h, time| {
            h.pane_width(if time % 2 == 0 { 700. } else { PANE.0 })
        });
        let rows = bench.h.rows().len();
        bench.step("append", 20, |h, time| {
            h.fake().output(reply(&fixture.next(time)));
        });
        assert_eq!(bench.h.rows().len(), rows + 20, "the premise: a row each");

        if let Fixture::Plain(_) = fixture {
            // Time input and one four-byte reply delta together, including all the frames they cause. The desktop may
            // receive several deltas in a burst. This measures the work per pair, without assuming a delivery rate.
            // The last reply is still open. A new row every tenth delta makes a dropped stream visible to the test.
            let chunk = |time: usize| reply(if time % 10 == 9 { "\nend" } else { "word" });
            bench.h.choose();
            assert!(bench.h.editor_focused());
            bench.step("typing with output", 60, |h, time| {
                h.fake().output(chunk(time));
                h.cx.simulate_input("b");
            });
            assert_eq!(
                bench.h.read(|view, cx| view.draft(cx)),
                Some("a".repeat(20) + &"b".repeat(60)),
            );
            assert_eq!(bench.h.rows().len(), rows + 26);

            bench.h.rest_pointer();
            bench.h.turn_wheel(60.);
            let (before, _) = bench.h.scroll();
            assert!(before < px(-2400.), "the premise: room to scroll up");
            bench.step("wheel with output", 60, |h, time| {
                h.fake().output(chunk(time));
                h.turn_wheel(40.);
            });
            assert!(bench.h.scroll().0 > before, "the transcript scrolled up");
            assert_eq!(bench.h.rows().len(), rows + 32);
        }
        if fixture.next_wider(0).is_some() {
            bench.step("append a wider row", 5, |h, time| {
                h.fake().output(reply(&fixture.next_wider(time).unwrap()));
            });
            // The columns of a growing table settle when its turn ends, so it must not have ended before.
            let growing = bench.h.read(|view, _| {
                let layout = view.transcript().layout();
                let table = layout.tables.last().unwrap();
                (table.growing, table.rows.end == layout.rows.len())
            });
            assert_eq!(growing, (true, true), "the premise: the table goes on");
        }
        bench.step("the turn ends", 1, |h, _| h.fake().output(turn_one_done()));
        let items = bench.h.read(|view, _| view.transcript().items().len());
        if items > TRIM_ITEMS {
            for prompt in items..MAX_ITEMS {
                let prompt = user_prompt(&format!("prompt {prompt}"));
                bench.h.fake().output(prompt);
            }
            settle(bench.h.cx);
            bench.step("trim", 1, |h, _| h.fake().output(user_prompt("one more")));
            let left = bench.h.read(|view, _| view.transcript().items().len());
            assert!(left <= TRIM_ITEMS, "the premise: a trim, {left} left");
        }
        let dated =
            |row: &super::super::transcript::Row| matches!(row.timing, Some(Timing::Reply(_)));
        if bench.h.rows().iter().filter(|row| dated(row)).count() > 1 {
            let age = Duration::from_secs(600) - Duration::from_millis(100);
            let nine_minutes_old = |h: &mut Harness| {
                let now = h.pin_timing();
                let mut transcript = fixture.transcript();
                for event in &mut transcript {
                    if let DirectAgentOutput::AssistantTextDelta { observed_at_ms, .. } = event {
                        *observed_at_ms = Some(now - u64::try_from(age.as_millis()).unwrap());
                    }
                }
                h.fake().drop_proven_link();
                attach(h, transcript);
            };
            bench.step_after("every age gets a digit", 3, nine_minutes_old, |h, _| {
                h.pulse();
            });
        }
        bench.h.send(DirectAgentOutput::TurnStarted {
            turn: 2,
            started_at_ms: 0,
        });
        // The conversation as before, scrolled out of view by what came after it.
        let (_, before) = bench.h.scroll();
        bench.h.send(DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: (0..120).map(|line| format!("note {line}\n")).collect(),
        });
        bench.h.turn_wheel(-1e7);
        let (offset, now) = bench.h.scroll();
        assert_eq!(offset, -now, "the premise: at the end");
        let view = bench.h.read(|view, _| view.scroll_view().size.height);
        assert!(now - before >= view * 2., "the premise: it left reach");
        bench.step("pulse with it out of view", 40, |h, _| h.pulse());
        bench.h.cx.simulate_accessibility_activation();
        bench.step("pulse with a screen reader", 20, |h, _| h.pulse());
        if let Some(peak) = peak_memory() {
            println!("\n{fixture:?}: at most {peak} MB resident\n");
        }
    });
}

// One test for each conversation, so that each can run in a process of its own. A name ends in how many entries or rows
// the conversation has where there is more than one of its kind.

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_plain_400() {
    benchmark(Fixture::Plain(400));
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_plain_8000() {
    benchmark(Fixture::Plain(8000));
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_long_reply() {
    benchmark(Fixture::LongReply(4000));
}

/// The size most replies have, which must not pay for what long ones save.
#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_short_reply() {
    benchmark(Fixture::LongReply(12));
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_table_40() {
    benchmark(Fixture::Table(40));
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_table_200() {
    benchmark(Fixture::Table(200));
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_table_2000() {
    benchmark(Fixture::Table(2000));
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_sparse_table() {
    benchmark(Fixture::Sparse);
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_many_tables() {
    benchmark(Fixture::ManyTables);
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_two_tables() {
    benchmark(Fixture::TwoTables);
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_giant_cell() {
    benchmark(Fixture::GiantCell);
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_adaptive_table() {
    benchmark(Fixture::Adaptive);
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_folded_work() {
    benchmark(Fixture::Work(200));
}

#[test]
#[ignore = "a benchmark; run it on an optimized build, as the module docs say"]
fn benchmark_late_wide_character() {
    benchmark(Fixture::LateWide);
}
