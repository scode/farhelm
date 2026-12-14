//! Model-based property tests of the journal (CONTRACT.md, "Journal" and
//! "Reading").
//!
//! The model keeps every output byte forever, with the pipe it came from.
//! After every operation the journal must agree with it: what a read returns
//! is exactly the model's bytes after the read's offset, each tagged with
//! its pipe and no `Output` spanning a change of pipe, except where the
//! journal says a gap replaced them; and the journal retains exactly what the
//! model computes this build's accounting keeps (the latest bytes whose
//! cost, runs included, fits the cap, from the checkpoint on; INTERNALS.md,
//! R-1V0H3), no fewer and no more. The contract's own, looser promise is
//! checked apart from that, so a later build that trims elsewhere knows which
//! assertions are its to change: at least the floor stated at 64 bytes per
//! run, and never more output than the cap (CONTRACT.md, "Journal").
//!
//! Reads come from retained offsets, which continue where they are, and from
//! trimmed and past-the-end offsets and the checkpoint's own, which must
//! rebuild from the stored checkpoint. Checkpoints land anywhere from the
//! stored one's offset to the end, below the retained start too, and the
//! exit and the pipes' ends are journaled among the output. Random operation
//! sequences, many offsets per sequence and partial streams interleaved with
//! new output are what find the
//! off-by-ones a hand-written case list would miss. Some operations print
//! more than one 64 KiB output block, and some caps hold several blocks, so
//! reads, trims and checkpoints cross block boundaries all the time; others
//! alternate pipes byte by byte, so runs are short and their charge matters.

use agent_host::journal::{Cursor, Journal};
use agent_host::protocol::{
    CheckpointRejection, ChildExit, HostMessage, MAX_CHECKPOINT, MAX_OUTPUT_CHUNK, MIN_JOURNAL_CAP,
    Stream,
};
use agent_host::tunables::{RUN_CHARGE_LIMIT, RUN_COST};
use proptest::prelude::*;

/// Everything that was ever output, plus the checkpoint the journal should
/// hold. Offsets are indices into `bytes`.
#[derive(Debug, Clone)]
struct Model {
    bytes: Vec<u8>,
    streams: Vec<Stream>,
    /// `run_starts[i]` is how many runs start before offset `i`: a run starts
    /// at offset `k` when `k` is 0 or byte `k` came from the other pipe than
    /// byte `k - 1`. With it, what the bytes from any offset to the end cost
    /// is a subtraction.
    run_starts: Vec<u64>,
    cap: u64,
    /// The first offset the journal must still retain, as the model computes
    /// it: never before the checkpoint, and otherwise the earliest offset
    /// from which everything up to the end fits the cap. It only ever moves
    /// forward, as trimming does.
    retained: usize,
    /// The checkpoint's offset and blob.
    checkpoint: Option<(usize, Vec<u8>)>,
    initial_checkpoint: Option<Vec<u8>>,
    /// The stored checkpoint's sequence number: 1 for the initial one, one
    /// more for each acceptance, 0 while none is stored.
    seq: u64,
    /// The exit and the pipes' ends, at the offsets where they happened, in
    /// the order they did; each at most once.
    events: Vec<(usize, Event)>,
}

/// A record that is never trimmed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Exit(ChildExit),
    Closed(Stream),
}

impl Model {
    fn new(cap: u64, initial_checkpoint: Option<Vec<u8>>) -> Self {
        Self {
            bytes: Vec::new(),
            streams: Vec::new(),
            run_starts: vec![0],
            cap,
            retained: 0,
            checkpoint: None,
            seq: u64::from(initial_checkpoint.is_some()),
            initial_checkpoint,
            events: Vec::new(),
        }
    }

    /// Record an event at the end, unless one like it was recorded before:
    /// a child exits once, a pipe ends once.
    fn event(&mut self, event: Event) {
        let seen = self.events.iter().any(|(_, e)| match (e, &event) {
            (Event::Exit(_), Event::Exit(_)) => true,
            (Event::Closed(a), Event::Closed(b)) => a == b,
            _ => false,
        });
        if !seen {
            self.events.push((self.end(), event));
        }
    }

    /// The stored checkpoint's offset, 0 without one.
    fn checkpoint_offset(&self) -> usize {
        self.stored_checkpoint().map_or(0, |(at, _)| at)
    }

    fn end(&self) -> usize {
        self.bytes.len()
    }

    /// Record output. Call [`Model::trim`] after the operation's output.
    fn push(&mut self, stream: Stream, data: &[u8]) {
        for &byte in data {
            let starts = *self.run_starts.last().expect("starts with 0");
            let new_run = self.streams.last() != Some(&stream);
            self.bytes.push(byte);
            self.streams.push(stream);
            self.run_starts.push(starts + u64::from(new_run));
        }
    }

    /// What the journal costs when it retains the bytes from `from` on: one
    /// per byte, plus [`RUN_COST`] per run those bytes touch (the run that
    /// holds byte `from`, whether or not it starts there, and every run
    /// starting after it).
    fn cost_from(&self, from: usize) -> u64 {
        self.cost_from_with(from, RUN_COST)
    }

    /// [`Model::cost_from`] with `charge` per run in place of the host's
    /// [`RUN_COST`]: what the contract's retained-output promise is stated
    /// with, [`RUN_CHARGE_LIMIT`], or any other charge.
    fn cost_from_with(&self, from: usize, charge: u64) -> u64 {
        let end = self.end();
        if from >= end {
            return 0;
        }
        let runs = 1 + self.run_starts[end] - self.run_starts[from + 1];
        (end - from) as u64 + charge * runs
    }

    /// The latest the retained output may start by the contract's own
    /// words, whatever the host's run charge: the checkpoint's offset, or
    /// the earliest offset from which the rest costs at most the cap at
    /// [`RUN_CHARGE_LIMIT`] per run, whichever is later (CONTRACT.md,
    /// "Journal"). Kept apart from [`Model::trim`], which models this
    /// build's exact trimming: a later build may charge runs differently,
    /// and this is what it must still keep.
    fn promised_start(&self) -> usize {
        let (mut low, mut high) = (0, self.end());
        while low < high {
            let middle = low + (high - low) / 2;
            if self.cost_from_with(middle, RUN_CHARGE_LIMIT) > self.cap {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low.max(self.checkpoint_offset())
    }

    /// Move the retained start forward as far as the cap requires: to the
    /// earliest offset from which the rest fits, if that is past where it
    /// is. The cost only falls as the start moves on, so this is a binary
    /// search.
    fn trim(&mut self) {
        // The first offset in `low..=high` whose cost fits; the end always
        // does (it costs nothing).
        let (mut low, mut high) = (self.retained, self.end());
        while low < high {
            let middle = low + (high - low) / 2;
            if self.cost_from(middle) > self.cap {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        self.retained = low;
    }

    /// The checkpoint the journal holds per the model: its offset and blob.
    fn stored_checkpoint(&self) -> Option<(usize, Vec<u8>)> {
        self.checkpoint
            .clone()
            .or_else(|| self.initial_checkpoint.clone().map(|blob| (0, blob)))
    }

    /// Whether the journal must report a gap, per the model: something
    /// after the stored checkpoint (or after the start, without one) is not
    /// retained, because it was trimmed or the checkpoint was taken below
    /// the retained start. Kept independent of `Journal::has_gap`, so a
    /// stale gap fails the model test instead of agreeing with itself.
    fn has_gap(&self) -> bool {
        self.retained > self.checkpoint_offset()
    }
}

#[derive(Debug, Clone)]
enum Op {
    Output(Stream, Vec<u8>),
    /// Output of this many bytes on one pipe, from this seed: more than an
    /// output block holds. (A pattern rather than random bytes, which would
    /// make every case slow to generate and shrink.)
    BigOutput(Stream, usize, u8),
    /// This many single bytes alternating between the pipes, starting with
    /// stdout: one run per byte, the case the run charge exists for.
    Alternating(usize),
    /// Offer a checkpoint at the offset this far (as a fraction of 1000)
    /// between the stored checkpoint's offset and the end: below the
    /// retained start too, once something was trimmed.
    Checkpoint(u16, Vec<u8>),
    /// Offer a checkpoint at an arbitrary, probably invalid, offset.
    BadCheckpoint(u64),
    Exit(i32),
    /// The pipe ended.
    Closed(Stream),
    /// Advance the long-lived cursor by this many messages. Often only one
    /// or two, so that the stream stops between a checkpoint record and what
    /// follows it, where a newer checkpoint can overtake it.
    Stream(u8),
    /// Check a fresh read from the offset this far into the retained range.
    ReadFrom(u16),
    /// Check a fresh read from the offset this far (as a fraction of 1000)
    /// from the stored checkpoint (or the start) to the retained start: a
    /// client whose own state was trimmed or replaced by the checkpoint.
    ReadTrimmed(u16),
    /// Check a fresh read from an offset this far (as a fraction of 1000)
    /// across a little more than the offsets there are: sometimes past the
    /// end.
    ReadAnywhere(u16),
}

fn stream() -> impl Strategy<Value = Stream> {
    prop_oneof![Just(Stream::Stdout), Just(Stream::Stderr)]
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        6 => (stream(), proptest::collection::vec(any::<u8>(), 1..3000))
            .prop_map(|(stream, data)| Op::Output(stream, data)),
        1 => (stream(), MAX_OUTPUT_CHUNK / 2..2 * MAX_OUTPUT_CHUNK, any::<u8>())
            .prop_map(|(stream, len, seed)| Op::BigOutput(stream, len, seed)),
        2 => (1usize..2000).prop_map(Op::Alternating),
        2 => (0u16..=1000, proptest::collection::vec(any::<u8>(), 0..64))
            .prop_map(|(at, blob)| Op::Checkpoint(at, blob)),
        1 => (0u64..400_000).prop_map(Op::BadCheckpoint),
        1 => any::<i32>().prop_map(Op::Exit),
        1 => stream().prop_map(Op::Closed),
        3 => prop_oneof![1u8..3, any::<u8>()].prop_map(Op::Stream),
        2 => (0u16..=1000).prop_map(Op::ReadFrom),
        1 => (0u16..=1000).prop_map(Op::ReadTrimmed),
        1 => (0u16..=1000).prop_map(Op::ReadAnywhere),
    ]
}

/// What a client rebuilt from a stream: the output it learned, in order,
/// with gaps, the exit and the checkpoint it started from marked.
#[derive(Debug, Default)]
struct Received {
    /// The offset of the checkpoint record that was sent, if any, checked
    /// against the model when it arrived.
    checkpoint: Option<usize>,
    items: Vec<Item>,
    /// The offset the next record must be at, as a client tracks it: set by
    /// the read's own offset, a checkpoint record or a gap, and advanced by
    /// each output byte.
    offset: u64,
}

impl Received {
    /// A receiver for a read from `offset`.
    fn from(offset: u64) -> Self {
        Self {
            offset,
            ..Self::default()
        }
    }

    fn gaps(&self) -> usize {
        self.items
            .iter()
            .filter(|item| matches!(item, Item::Gap { .. }))
            .count()
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Item {
    /// One `Output`'s pipe and bytes, kept whole.
    Output(Stream, Vec<u8>),
    /// Output from one offset to another was trimmed.
    Gap { from: u64, to: u64 },
    /// An exit or stream-closed record, where it arrived among the output.
    Event(u64, Event),
}

/// Pull every message the cursor has now (or `limit` of them), checking each
/// one's own claims as it goes: every output is at the offset the receiver
/// has reached, and a gap starts there and ends exactly where the model says
/// retained output starts at that moment.
fn drain(
    journal: &Journal,
    model: &Model,
    cursor: &mut Cursor,
    limit: Option<usize>,
    out: &mut Received,
) {
    let mut taken = 0;
    while limit.is_none_or(|limit| taken < limit) {
        let Some(message) = journal.next(cursor) else {
            break;
        };
        taken += 1;
        match message {
            HostMessage::CheckpointRecord { seq, offset, blob } => {
                assert!(
                    out.items.is_empty() && out.checkpoint.is_none(),
                    "checkpoint first, once"
                );
                // A stream sends the checkpoint stored when it reaches that
                // step, which may be newer than when the read started.
                let (at, expected) = model
                    .stored_checkpoint()
                    .expect("a checkpoint record means the journal holds one");
                assert_eq!(
                    (seq, offset, blob),
                    (model.seq, at as u64, expected),
                    "the stored checkpoint"
                );
                out.checkpoint = Some(at);
                out.offset = offset;
            }
            HostMessage::Output {
                offset,
                stream,
                data,
            } => {
                assert!(!data.is_empty() && data.len() <= MAX_OUTPUT_CHUNK);
                assert_eq!(offset, out.offset, "output at the receiver's offset");
                assert_eq!(cursor.offset(), offset + data.len() as u64);
                out.offset += data.len() as u64;
                out.items.push(Item::Output(stream, data));
            }
            HostMessage::Gap { from, to } => {
                assert_eq!(from, out.offset, "a gap starts where the receiver is");
                assert_eq!(
                    to, model.retained as u64,
                    "a gap ends where retained output starts"
                );
                out.offset = to;
                out.items.push(Item::Gap { from, to });
            }
            HostMessage::Exited { offset, exit } => {
                assert!(offset <= out.offset, "the exit follows what came before it");
                out.items.push(Item::Event(offset, Event::Exit(exit)));
            }
            HostMessage::StreamClosed { offset, stream } => {
                assert!(offset <= out.offset, "an end follows what came before it");
                out.items.push(Item::Event(offset, Event::Closed(stream)));
            }
            other => panic!("unexpected stream message {other:?}"),
        }
    }
}

/// Check that what a client received from a read starting at `from` is the
/// model's output after it, each `Output` from one pipe and tagged with it,
/// with gaps standing in only for trimmed stretches, and every event (the
/// exit, the pipes' ends) once, in the order they happened, each exactly
/// between the output before its offset and that after.
fn check_received(model: &Model, from: usize, received: &Received) {
    let mut index = received.checkpoint.unwrap_or(from);
    // How many of the model's events have arrived: they come in order.
    let mut seen = 0;
    for item in &received.items {
        match item {
            Item::Output(stream, data) => {
                let end = index + data.len();
                assert!(
                    end <= model.end() && model.bytes[index..end] == data[..],
                    "output at {index}..{end} is not the model's bytes there"
                );
                assert!(
                    model.streams[index..end].iter().all(|s| s == stream),
                    "output at {index}..{end} is not all from {stream:?}"
                );
                for (number, (at, _)) in model.events.iter().enumerate() {
                    assert!(
                        if number < seen {
                            index >= *at
                        } else {
                            end <= *at
                        },
                        "output at {index}..{end} is on the wrong side of the event at {at}"
                    );
                }
                index = end;
            }
            Item::Event(offset, event) => {
                let (at, expected) = *model
                    .events
                    .get(seen)
                    .expect("an event record means it happened, and is sent once");
                assert!(index >= at, "an event comes after the output before it");
                assert_eq!((*offset, *event), (at as u64, expected), "events in order");
                seen += 1;
            }
            Item::Gap { to, .. } => {
                let to = *to as usize;
                assert!(to >= index, "a gap moves forward");
                index = to;
            }
        }
    }
    assert_eq!(index, model.end(), "the stream reaches the end");
    assert_eq!(
        seen,
        model.events.len(),
        "every event is sent once it happened"
    );
}

/// Check a fresh read from `offset` against CONTRACT.md, "Reading".
///
/// An offset the retained tail continues from (at or after the retained
/// start and at most the end, other than the stored checkpoint's own) gets
/// exactly the model's output after it, with no checkpoint record and no
/// gap. Every other offset gets a rebuild: the stored checkpoint record if
/// there is one, then a gap from the checkpoint's offset exactly when
/// something was trimmed, then everything after it.
fn check_read(journal: &Journal, model: &Model, offset: u64) -> Result<(), TestCaseError> {
    let stored = model.stored_checkpoint().map(|(at, _)| at);
    let continues = usize::try_from(offset)
        .ok()
        .filter(|&at| at >= model.retained && at <= model.end() && Some(at) != stored);
    let from = continues.unwrap_or(stored.unwrap_or(0));
    let mut cursor = journal.read(offset);
    let mut received = Received::from(from as u64);
    drain(journal, model, &mut cursor, None, &mut received);
    check_received(model, from, &received);
    if continues.is_some() {
        prop_assert!(
            received.checkpoint.is_none(),
            "no checkpoint resent from {}",
            offset
        );
        prop_assert_eq!(received.gaps(), 0, "nothing skipped from {}", offset);
    } else {
        prop_assert_eq!(
            received.checkpoint,
            stored,
            "a rebuild from {} starts with the stored checkpoint",
            offset
        );
        prop_assert_eq!(
            received.gaps(),
            usize::from(model.has_gap()),
            "a rebuild from {} gaps exactly when something was trimmed",
            offset
        );
        if let Some(Item::Gap { from: gap_from, .. }) = received.items.first() {
            prop_assert_eq!(
                *gap_from,
                from as u64,
                "a rebuild's gap starts at the checkpoint's offset"
            );
        }
    }
    Ok(())
}

/// The rejection reason CONTRACT.md's order of conditions gives for a
/// checkpoint at `offset` that the model knows to be invalid (its blob is
/// never too large here): before the current checkpoint, else after the
/// end.
fn expected_rejection(model: &Model, offset: u64) -> CheckpointRejection {
    if offset < model.checkpoint_offset() as u64 {
        CheckpointRejection::BeforeCurrent
    } else {
        CheckpointRejection::AfterEnd
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 400, ..ProptestConfig::default() })]

    /// The journal agrees with a model that keeps everything, under random
    /// sequences of output on both pipes, checkpoints, exits and reads, with
    /// a cap small enough to force trimming.
    ///
    /// Why: the journal is the part of the host a client's recovery rests
    /// on, and it outlives every client version. Spec: after every
    /// operation the journal retains exactly what the model computes this
    /// build keeps (from the checkpoint on, the latest output whose bytes
    /// and runs fit the cap) and its cost is theirs, never above the cap
    /// (INTERNALS.md, R-1V0H3); whatever that accounting, it keeps at least
    /// the contract's floor and at most the cap's worth of output
    /// (CONTRACT.md, "Journal"); a read from any
    /// retained offset, and from nothing, returns exactly the model's output
    /// after it, tagged with its pipes and never mixing them in one
    /// `Output`, with gaps only where output was trimmed; a long-lived
    /// stream interleaved with new output does the same; valid checkpoints
    /// (below the retained start too) are accepted with the next sequence
    /// number, and invalid ones rejected for the reason the order of
    /// CONTRACT.md's conditions gives, with nothing changed; a read from a
    /// trimmed offset, past the end, at the checkpoint, or from nothing
    /// rebuilds from the stored checkpoint record, with its sequence number;
    /// the exit and the pipes' ends are each sent exactly once per read, in
    /// the order they happened.
    #[test]
    fn the_journal_agrees_with_a_model_that_keeps_everything(
        cap_extra in prop_oneof![0u64..20_000, 60_000u64..200_000],
        initial in proptest::option::of(proptest::collection::vec(any::<u8>(), 0..32)),
        ops in proptest::collection::vec(op(), 1..60),
    ) {
        // Can be below the spawn minimum: more trimming.
        let cap = MIN_JOURNAL_CAP / 16 + cap_extra;
        let mut journal = Journal::new(cap, initial.clone());
        let mut model = Model::new(cap, initial);
        let mut stream = journal.read(0);
        let mut streamed = Received::default();

        for op in ops {
            match op {
                Op::Output(stream, data) => {
                    journal.push_output(stream, &data);
                    model.push(stream, &data);
                    model.trim();
                }
                Op::BigOutput(stream, len, seed) => {
                    let data: Vec<u8> = (0..len).map(|i| seed.wrapping_add(i as u8)).collect();
                    journal.push_output(stream, &data);
                    model.push(stream, &data);
                    model.trim();
                }
                Op::Alternating(count) => {
                    for i in 0..count {
                        let stream = if i % 2 == 0 { Stream::Stdout } else { Stream::Stderr };
                        journal.push_output(stream, &[i as u8]);
                        model.push(stream, &[i as u8]);
                    }
                    model.trim();
                }
                Op::Checkpoint(at, blob) => {
                    let first = model.checkpoint_offset();
                    let index = first + (model.end() - first) * at as usize / 1000;
                    let result = journal.accept_checkpoint(index as u64, blob.clone());
                    model.seq += 1;
                    prop_assert_eq!(
                        result,
                        Ok(model.seq),
                        "an offset from the checkpoint's to the end is accepted, numbered"
                    );
                    model.checkpoint = Some((index, blob));
                    // Accepting drops retained output before the offset; one
                    // below the retained start drops nothing and leaves a
                    // gap up to it.
                    model.retained = model.retained.max(index);
                }
                Op::BadCheckpoint(offset) => {
                    let valid = offset >= model.checkpoint_offset() as u64
                        && offset <= model.end() as u64;
                    if !valid {
                        let before = (
                            journal.checkpoint_offset(),
                            journal.checkpoint_seq(),
                            journal.tail_start(),
                            journal.cost(),
                        );
                        let result = journal.accept_checkpoint(offset, vec![1]);
                        prop_assert_eq!(result, Err(expected_rejection(&model, offset)), "{}", offset);
                        prop_assert_eq!(
                            before,
                            (
                                journal.checkpoint_offset(),
                                journal.checkpoint_seq(),
                                journal.tail_start(),
                                journal.cost(),
                            )
                        );
                    }
                }
                Op::Exit(code) => {
                    model.event(Event::Exit(ChildExit::Code(code)));
                    journal.push_exit(ChildExit::Code(code));
                }
                Op::Closed(stream) => {
                    model.event(Event::Closed(stream));
                    journal.push_stream_closed(stream);
                }
                Op::Stream(n) => drain(&journal, &model, &mut stream, Some(n as usize), &mut streamed),
                Op::ReadFrom(at) => {
                    let first = model.retained;
                    let index = first + (model.end() - first) * at as usize / 1000;
                    check_read(&journal, &model, index as u64)?;
                }
                Op::ReadTrimmed(at) => {
                    let base = model.checkpoint_offset();
                    let index = base + (model.retained - base) * at as usize / 1000;
                    check_read(&journal, &model, index as u64)?;
                }
                Op::ReadAnywhere(at) => {
                    let offset = (model.end() as u64 + 2) * u64::from(at) / 1000;
                    check_read(&journal, &model, offset)?;
                }
            }
            prop_assert_eq!(journal.end(), model.end() as u64);
            prop_assert_eq!(journal.checkpoint_seq(), model.seq);
            // This build's accounting (INTERNALS.md, R-1V0H3): exactly
            // where it trims, and what it charges. A later build may change
            // these three.
            prop_assert_eq!(
                journal.tail_start(),
                model.retained as u64,
                "the journal retains exactly what the cap and the checkpoint leave"
            );
            prop_assert_eq!(journal.cost(), model.cost_from(model.retained));
            prop_assert!(journal.cost() <= cap, "cost {} above cap {}", journal.cost(), cap);
            // The contract's promise (CONTRACT.md, "Journal"), which every
            // build keeps: at least the floor, at most the cap's worth of
            // output.
            prop_assert!(
                journal.tail_start() <= model.promised_start() as u64,
                "the journal keeps at least what the contract promises: from {} on, it starts at {}",
                model.promised_start(),
                journal.tail_start()
            );
            prop_assert!(
                journal.end() - journal.tail_start() <= cap,
                "the journal retains {} bytes of output, more than the cap {}",
                journal.end() - journal.tail_start(),
                cap
            );
            prop_assert_eq!(
                journal.has_gap(),
                model.has_gap(),
                "the journal reports a gap exactly when something after the checkpoint was trimmed"
            );
        }

        // A client with nothing rebuilds everything that is left: the stored
        // checkpoint, a gap exactly when something was trimmed, the rest, and
        // the exit once.
        check_read(&journal, &model, 0)?;

        // The long-lived stream, drained to the end, also agrees.
        drain(&journal, &model, &mut stream, None, &mut streamed);
        check_received(&model, 0, &streamed);
    }
}

/// Every message a cursor has now, in order.
fn all(journal: &Journal, cursor: &mut Cursor) -> Vec<HostMessage> {
    std::iter::from_fn(|| journal.next(cursor)).collect()
}

/// A fixed sequence checked by hand, so a failure of the model test has a
/// readable neighbor.
///
/// Why: the property test proves agreement, but a reader needs one example
/// of the stream's exact shape. Spec: "ab" on stdout, "c" on stderr, "d" on
/// stdout and an exit stream back as three `Output`s split where the pipe
/// changes, each tagged with its pipe, then the exit; one offset counts all
/// four bytes; a checkpoint at 3 drops everything before it, and a fresh
/// read then gets the checkpoint and only what follows; a read at 1, which
/// the checkpoint replaced, rebuilds the same way.
#[test]
fn a_small_journal_streams_and_checkpoints_exactly() {
    let mut journal = Journal::new(MIN_JOURNAL_CAP, None);
    journal.push_output(Stream::Stdout, b"ab");
    journal.push_output(Stream::Stderr, b"c");
    journal.push_output(Stream::Stdout, b"d");
    journal.push_exit(ChildExit::Signal(15));
    assert_eq!(journal.end(), 4);
    let output = |offset, stream, data: &[u8]| HostMessage::Output {
        offset,
        stream,
        data: data.to_vec(),
    };
    let exited = HostMessage::Exited {
        offset: 4,
        exit: ChildExit::Signal(15),
    };
    assert_eq!(
        all(&journal, &mut journal.read(0)),
        vec![
            output(0, Stream::Stdout, b"ab"),
            output(2, Stream::Stderr, b"c"),
            output(3, Stream::Stdout, b"d"),
            exited.clone(),
        ]
    );
    assert_eq!(journal.accept_checkpoint(3, b"state".to_vec()), Ok(1));
    assert_eq!(journal.tail_start(), 3);
    let rebuilt = vec![
        HostMessage::CheckpointRecord {
            seq: 1,
            offset: 3,
            blob: b"state".to_vec(),
        },
        output(3, Stream::Stdout, b"d"),
        exited,
    ];
    assert_eq!(all(&journal, &mut journal.read(0)), rebuilt);
    assert_eq!(all(&journal, &mut journal.read(1)), rebuilt);
}

/// A checkpoint over the size limit is rejected, and the reasons come in
/// CONTRACT.md's order.
///
/// Why: the size limit is a bound a hostile or confused client could
/// otherwise use to grow the host without limit, and a client acts on the
/// reason it is given. Spec: a blob of `MAX_CHECKPOINT + 1` bytes is rejected
/// as too large even at a valid offset, one of exactly `MAX_CHECKPOINT` is
/// accepted as number 1; after that, an offset before it is "before
/// current", and an offset past the end is "after the end"; a blob over the
/// limit is "too large" even when its offset also lies before the current
/// checkpoint or past the end, since size is the first condition checked;
/// nothing changes on a rejection; the end itself is accepted as number 2.
///
/// The combined cases are the only ones that pin the order: "before
/// current" and "after the end" cannot both hold (the current checkpoint
/// never lies past the end), so with each reason tested alone a journal
/// that checked the offsets before the size would still pass.
#[test]
fn checkpoint_rejections_come_in_order() {
    let mut journal = Journal::new(MIN_JOURNAL_CAP, None);
    journal.push_output(Stream::Stdout, &[b'x'; 100]);
    assert_eq!(
        journal.accept_checkpoint(50, vec![0; MAX_CHECKPOINT + 1]),
        Err(CheckpointRejection::TooLarge)
    );
    assert_eq!(journal.checkpoint_offset(), 0);
    assert_eq!(
        journal.accept_checkpoint(50, vec![0; MAX_CHECKPOINT]),
        Ok(1)
    );
    assert_eq!(
        journal.accept_checkpoint(10, vec![]),
        Err(CheckpointRejection::BeforeCurrent)
    );
    assert_eq!(
        journal.accept_checkpoint(101, vec![]),
        Err(CheckpointRejection::AfterEnd)
    );
    assert_eq!(
        journal.accept_checkpoint(10, vec![0; MAX_CHECKPOINT + 1]),
        Err(CheckpointRejection::TooLarge),
        "too large before the current checkpoint"
    );
    assert_eq!(
        journal.accept_checkpoint(101, vec![0; MAX_CHECKPOINT + 1]),
        Err(CheckpointRejection::TooLarge),
        "too large past the end"
    );
    assert_eq!(
        (
            journal.checkpoint_offset(),
            journal.checkpoint_seq(),
            journal.tail_start()
        ),
        (50, 1, 50)
    );
    assert_eq!(
        journal.accept_checkpoint(100, vec![]),
        Ok(2),
        "the end itself"
    );
}

/// A checkpoint below the start of retained output is accepted, and the
/// trimmed stretch between it and the tail becomes the gap.
///
/// Why: a client that checkpoints the state it rebuilt from an older
/// position, after the journal trimmed past it, still holds the best state
/// a later reader can start from; refusing it would leave the older
/// checkpoint, and so a longer gap, in place (CONTRACT.md, "Checkpoints").
/// Spec: with a 64 KiB cap and 200 KiB of output, a checkpoint at 10 is
/// accepted as number 1, retained output is unchanged, and a read from
/// nothing gets the checkpoint record at 10, a gap from 10 to the retained
/// start, then the retained output; an offset before 10 is then "before
/// current".
#[test]
fn a_checkpoint_below_the_retained_output_leaves_a_gap() {
    let mut journal = Journal::new(MIN_JOURNAL_CAP, None);
    journal.push_output(Stream::Stdout, &vec![b'x'; 200 * 1024]);
    let start = journal.tail_start();
    assert!(start > 10, "premise: output was trimmed");
    assert_eq!(journal.accept_checkpoint(10, b"state".to_vec()), Ok(1));
    assert_eq!(journal.tail_start(), start);
    assert!(journal.has_gap());
    let messages = all(&journal, &mut journal.read(0));
    assert_eq!(
        messages[..2],
        [
            HostMessage::CheckpointRecord {
                seq: 1,
                offset: 10,
                blob: b"state".to_vec()
            },
            HostMessage::Gap {
                from: 10,
                to: start
            }
        ]
    );
    assert!(matches!(messages[2], HostMessage::Output { offset, .. } if offset == start));
    assert_eq!(
        journal.accept_checkpoint(9, vec![]),
        Err(CheckpointRejection::BeforeCurrent)
    );
}

/// The pipes' ends are journaled once each and replayed like the exit: once
/// per read, in the order they happened, wherever the read starts.
///
/// Why: a client that reconnects must still learn that the program closed
/// its stdout, or it would wait for output that cannot come; and a pipe
/// ends once, so a second record would be a lie (CONTRACT.md, "Child exit
/// and end of output"). Spec: "a" on stdout, stdout's end, "b" on stderr,
/// the exit, stderr's end, and a second stdout end (ignored) stream back as
/// the output and the three records at their offsets in that order; a read
/// from the end gets the three records and nothing else.
#[test]
fn stream_ends_are_replayed_like_the_exit() {
    let mut journal = Journal::new(MIN_JOURNAL_CAP, None);
    journal.push_output(Stream::Stdout, b"a");
    journal.push_stream_closed(Stream::Stdout);
    journal.push_output(Stream::Stderr, b"b");
    journal.push_exit(ChildExit::Code(0));
    journal.push_stream_closed(Stream::Stderr);
    journal.push_stream_closed(Stream::Stdout);
    let records = vec![
        HostMessage::StreamClosed {
            offset: 1,
            stream: Stream::Stdout,
        },
        HostMessage::Exited {
            offset: 2,
            exit: ChildExit::Code(0),
        },
        HostMessage::StreamClosed {
            offset: 2,
            stream: Stream::Stderr,
        },
    ];
    let output = |offset, stream, data: &[u8]| HostMessage::Output {
        offset,
        stream,
        data: data.to_vec(),
    };
    assert_eq!(
        all(&journal, &mut journal.read(0)),
        vec![
            output(0, Stream::Stdout, b"a"),
            records[0].clone(),
            output(1, Stream::Stderr, b"b"),
            records[1].clone(),
            records[2].clone(),
        ]
    );
    assert_eq!(all(&journal, &mut journal.read(2)), records);
}

/// A cursor that falls behind the trimming jumps over what was lost with
/// one gap, and goes on in the right pipe.
///
/// Why: a slow client must learn exactly what it missed, and must not be
/// handed bytes from one pipe as the other's after the jump. Spec: with a
/// 64 KiB cap and a cursor that has read 10 bytes of stdout, 200 KiB more
/// on stderr then 10 bytes on stdout trim past the cursor; it gets a gap
/// from 10 to the retained start, then stderr output, then the stdout bytes
/// tagged stdout, then nothing.
#[test]
fn a_cursor_behind_the_trim_jumps_with_one_gap() {
    let mut journal = Journal::new(MIN_JOURNAL_CAP, None);
    journal.push_output(Stream::Stdout, &[b'o'; 10]);
    let mut cursor = journal.read(0);
    assert_eq!(all(&journal, &mut cursor).len(), 1);
    journal.push_output(Stream::Stderr, &vec![b'e'; 200 * 1024]);
    journal.push_output(Stream::Stdout, &[b'p'; 10]);
    let messages = all(&journal, &mut cursor);
    assert_eq!(
        messages[0],
        HostMessage::Gap {
            from: 10,
            to: journal.tail_start()
        }
    );
    let last = messages.last().expect("output after the gap");
    assert_eq!(
        *last,
        HostMessage::Output {
            offset: journal.end() - 10,
            stream: Stream::Stdout,
            data: vec![b'p'; 10]
        }
    );
    assert!(messages[1..messages.len() - 1].iter().all(|m| matches!(
        m,
        HostMessage::Output {
            stream: Stream::Stderr,
            ..
        }
    )));
    assert!(journal.has_gap());
}
