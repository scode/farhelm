//! The journal: the latest checkpoint plus the output after it, bounded by
//! the cap, and the reads that stream them to a client (CONTRACT.md,
//! "Journal" and "Reading").
//!
//! Pure and synchronous: the event loop feeds it output from either pipe and
//! the child's exit, and pulls one message at a time for the client as the
//! socket accepts it. Keeping it free of I/O is what lets the property tests
//! drive it through tens of thousands of random operations and compare it
//! with a model that keeps everything.
//!
//! The bytes of both pipes share one offset and one sequence of blocks, in
//! the order the host read them. Which pipe each byte came from is kept
//! apart, as a queue of runs: a run is a stretch of output from one pipe,
//! and a new one starts whenever the next read comes from the other pipe. A
//! read stops each `Output` at the end of its run, so an `Output` never
//! mixes the pipes. Runs are kept beside the blocks rather than as blocks of
//! their own because a block reserves [`MAX_OUTPUT_CHUNK`] bytes: one block
//! per run would let a program alternating single bytes between the pipes
//! hold tens of thousands of times its cap. A run's record costs
//! [`RUN_COST`] against the cap instead, so the records stay bounded too.
//!
//! The exit record and the two stream-closed records live outside the tail,
//! as a short list of events in the order they were journaled, because they
//! are never trimmed and each is sent exactly once per read wherever the
//! read starts.
//!
//! Output is stored in blocks of up to [`MAX_OUTPUT_CHUNK`] bytes that later
//! reads append to, not one allocation per pipe read: a program writing a
//! byte at a time would otherwise cost far more memory in bookkeeping than
//! in output. A block can therefore span a run boundary or the exit; reads
//! stop each `Output` at the next one.

use crate::protocol::{
    CheckpointRejection, ChildExit, HostMessage, MAX_CHECKPOINT, MAX_OUTPUT_CHUNK, Stream,
};
use crate::tunables::RUN_COST;
use std::collections::VecDeque;

/// One block of retained output: `data[skip..]` holds the bytes from
/// `offset` on. Trimming advances `skip` instead of moving the bytes, so
/// cutting a little off the front of a full block costs nothing; the skipped
/// bytes are freed with the block.
///
/// Every block reserves [`MAX_OUTPUT_CHUNK`] bytes when it is made. Only the
/// first can be partly trimmed and only the last partly filled, so the
/// blocks hold less than two blocks' worth beyond the retained output
/// (INTERNALS.md, R-WK4CM and R-1V0H3), whatever the cap and however the
/// program writes.
#[derive(Debug)]
struct Block {
    offset: u64,
    data: Vec<u8>,
    skip: usize,
}

impl Block {
    fn len(&self) -> usize {
        self.data.len() - self.skip
    }

    fn bytes(&self) -> &[u8] {
        &self.data[self.skip..]
    }

    fn end(&self) -> u64 {
        self.offset + self.len() as u64
    }

    /// Drop `n` bytes (at most `len()`) from the front.
    fn cut_front(&mut self, n: usize) {
        self.skip += n;
        self.offset += n as u64;
    }
}

/// Where a run of output from one pipe starts. The run ends where the next
/// run starts, or at the journal's end for the last one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Run {
    offset: u64,
    stream: Stream,
}

/// A journal record that is never trimmed: the child's exit, or the end of
/// one output pipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Exited(ChildExit),
    StreamClosed(Stream),
}

/// The journal of one program's output.
#[derive(Debug)]
pub struct Journal {
    cap: u64,
    /// The stored checkpoint's offset and blob; the offset is 0 and the blob
    /// `None` until one exists.
    checkpoint: u64,
    blob: Option<Vec<u8>>,
    /// The stored checkpoint's sequence number: 1 for the initial one, one
    /// more for each acceptance, 0 while none is stored.
    seq: u64,
    /// Retained output, contiguous and in order; the last block ends at
    /// `end`. No retained block is empty.
    output: VecDeque<Block>,
    /// The runs that retained output belongs to, in order: present exactly
    /// when output is retained, the first starting at or before `start`,
    /// each later one after the one before and before `end`, and no two
    /// neighbours from the same pipe.
    runs: VecDeque<Run>,
    /// The cost of what is retained: output bytes plus [`RUN_COST`] per
    /// retained run. Never above `cap` after an operation returns.
    cost: u64,
    /// Where retained output starts (`end` when none is retained). Never
    /// before the checkpoint's offset; after it exactly when the tail starts
    /// with a gap, because output was trimmed or the checkpoint was taken
    /// below what was retained.
    start: u64,
    /// The offset of the next output byte.
    end: u64,
    /// The exit and stream-closed records, each at the offset where it was
    /// journaled, in journal order (so offsets never decrease). At most
    /// three: one exit and one end per pipe.
    events: Vec<(u64, Event)>,
}

/// A client's progress through the journal.
#[derive(Debug, Clone)]
pub struct Cursor {
    state: CursorState,
    offset: u64,
    /// How many of the journal's events this cursor has sent: events go out
    /// in journal order, once each.
    events_sent: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CursorState {
    /// Rebuild from scratch: checkpoint record (if any), then gap (if any),
    /// then the tail.
    SendCheckpoint,
    SendGap,
    /// Stream the records after `offset`.
    Tail,
}

impl Cursor {
    /// The offset this cursor has sent up to.
    pub fn offset(&self) -> u64 {
        self.offset
    }
}

impl Journal {
    /// A journal with a tail budget of `cap`, and the initial checkpoint (at
    /// offset 0) if any.
    pub fn new(cap: u64, initial_checkpoint: Option<Vec<u8>>) -> Self {
        Self {
            cap,
            checkpoint: 0,
            seq: u64::from(initial_checkpoint.is_some()),
            blob: initial_checkpoint,
            output: VecDeque::new(),
            runs: VecDeque::new(),
            cost: 0,
            start: 0,
            end: 0,
            events: Vec::new(),
        }
    }

    /// The offset of the next output byte.
    pub fn end(&self) -> u64 {
        self.end
    }

    /// The stored checkpoint's offset (0 when there is none).
    pub fn checkpoint_offset(&self) -> u64 {
        self.checkpoint
    }

    /// The stored checkpoint's sequence number (0 when there is none).
    pub fn checkpoint_seq(&self) -> u64 {
        self.seq
    }

    /// Where retained output starts: the end, when none is retained. A read
    /// that continues the tail must be at or after it.
    pub fn tail_start(&self) -> u64 {
        self.start
    }

    /// Whether the tail starts with a gap: exactly when retained output
    /// starts after the checkpoint's offset.
    pub fn has_gap(&self) -> bool {
        self.start > self.checkpoint
    }

    /// The cost of what is retained, for tests of the bound.
    pub fn cost(&self) -> u64 {
        self.cost
    }

    /// Append output read from `stream`'s pipe, filling the last block
    /// before starting another, and starting a run when the last retained
    /// one came from the other pipe (or none is retained).
    pub fn push_output(&mut self, stream: Stream, mut data: &[u8]) {
        if data.is_empty() {
            return;
        }
        if self.runs.back().is_none_or(|run| run.stream != stream) {
            self.runs.push_back(Run {
                offset: self.end,
                stream,
            });
            self.cost += RUN_COST;
        }
        while !data.is_empty() {
            let room = self
                .output
                .back()
                .map_or(0, |block| MAX_OUTPUT_CHUNK - block.data.len());
            if room == 0 {
                self.output.push_back(Block {
                    offset: self.end,
                    data: Vec::with_capacity(MAX_OUTPUT_CHUNK),
                    skip: 0,
                });
                continue;
            }
            let take = data.len().min(room);
            let block = self.output.back_mut().expect("just ensured");
            block.data.extend_from_slice(&data[..take]);
            self.end += take as u64;
            self.cost += take as u64;
            data = &data[take..];
        }
        self.trim();
    }

    /// Record the child's exit at the current offset. Only the first call
    /// counts: a host reaps its one child once.
    pub fn push_exit(&mut self, exit: ChildExit) {
        if self.exit().is_none() {
            self.events.push((self.end, Event::Exited(exit)));
        }
    }

    /// The child's exit, if it was journaled.
    pub fn exit(&self) -> Option<ChildExit> {
        self.events.iter().find_map(|(_, event)| match event {
            Event::Exited(exit) => Some(*exit),
            Event::StreamClosed(_) => None,
        })
    }

    /// Record that `stream`'s pipe ended, at the current offset. Only the
    /// first call per pipe counts: a pipe ends once.
    pub fn push_stream_closed(&mut self, stream: Stream) {
        let event = Event::StreamClosed(stream);
        if !self.events.iter().any(|(_, e)| *e == event) {
            self.events.push((self.end, event));
        }
    }

    /// Accept a client's checkpoint at `offset` and return its sequence
    /// number, or say why not (CONTRACT.md, "Checkpoints"). On rejection
    /// nothing changes.
    ///
    /// An offset below the start of retained output is accepted: the
    /// client's state there is still worth more to a later reader than the
    /// older checkpoint, and the trimmed stretch between it and the tail
    /// becomes the gap.
    pub fn accept_checkpoint(
        &mut self,
        offset: u64,
        blob: Vec<u8>,
    ) -> Result<u64, CheckpointRejection> {
        if blob.len() > MAX_CHECKPOINT {
            return Err(CheckpointRejection::TooLarge);
        }
        if offset < self.checkpoint {
            return Err(CheckpointRejection::BeforeCurrent);
        }
        if offset > self.end {
            return Err(CheckpointRejection::AfterEnd);
        }
        self.drop_before(offset);
        self.checkpoint = offset;
        self.blob = Some(blob);
        self.seq += 1;
        Ok(self.seq)
    }

    /// Drop retained output before `offset` (at most `end`), and the runs
    /// that end at or before it.
    fn drop_before(&mut self, offset: u64) {
        while let Some(block) = self.output.front_mut() {
            if block.end() <= offset {
                self.cost -= block.len() as u64;
                self.output.pop_front();
            } else {
                let cut = offset.saturating_sub(block.offset) as usize;
                if cut > 0 {
                    block.cut_front(cut);
                    self.cost -= cut as u64;
                }
                break;
            }
        }
        self.start = self.output.front().map_or(self.end, |block| block.offset);
        self.drop_finished_runs();
    }

    /// Drop the runs that end at or before `start`: their bytes are gone,
    /// and so their records go too.
    fn drop_finished_runs(&mut self) {
        while !self.runs.is_empty() {
            let ends = self.runs.get(1).map_or(self.end, |next| next.offset);
            if ends > self.start {
                break;
            }
            self.runs.pop_front();
            self.cost -= RUN_COST;
        }
    }

    /// Start a read from `offset`, the point the client has processed
    /// (CONTRACT.md, "Reading").
    ///
    /// A read at exactly the stored checkpoint's offset is answered with the
    /// checkpoint: that is where a client with nothing starts, 0, when the
    /// host was spawned with an initial checkpoint, and for a client that
    /// does have the checkpoint, receiving it again is only redundant.
    pub fn read(&self, offset: u64) -> Cursor {
        let at_checkpoint = self.blob.is_some() && offset == self.checkpoint;
        let within = !at_checkpoint && offset >= self.start && offset <= self.end;
        if within {
            Cursor {
                state: CursorState::Tail,
                offset,
                events_sent: 0,
            }
        } else {
            Cursor {
                state: CursorState::SendCheckpoint,
                offset: self.checkpoint,
                events_sent: 0,
            }
        }
    }

    /// The next message for `cursor`, if there is one now. Call again after
    /// more is journaled to continue the stream.
    pub fn next(&self, cursor: &mut Cursor) -> Option<HostMessage> {
        loop {
            match cursor.state {
                CursorState::SendCheckpoint => {
                    cursor.state = CursorState::SendGap;
                    cursor.offset = self.checkpoint;
                    if let Some(blob) = &self.blob {
                        return Some(HostMessage::CheckpointRecord {
                            seq: self.seq,
                            offset: self.checkpoint,
                            blob: blob.clone(),
                        });
                    }
                }
                CursorState::SendGap => {
                    cursor.state = CursorState::Tail;
                    let from = cursor.offset;
                    // The tail does not start where the checkpoint this
                    // cursor sent ends when output was trimmed, when the
                    // checkpoint was taken below retained output, or when a
                    // newer checkpoint was accepted after this cursor sent
                    // its older one: either way what lies between is gone,
                    // and the client must be told rather than skipped past
                    // it.
                    cursor.offset = self.start;
                    if from != self.start {
                        return Some(HostMessage::Gap {
                            from,
                            to: self.start,
                        });
                    }
                }
                CursorState::Tail => return self.next_in_tail(cursor),
            }
        }
    }

    fn next_in_tail(&self, cursor: &mut Cursor) -> Option<HostMessage> {
        // A cursor whose next output was trimmed (or replaced by a
        // checkpoint) jumps over it with a gap.
        if cursor.offset < self.start {
            let from = cursor.offset;
            cursor.offset = self.start;
            return Some(HostMessage::Gap {
                from,
                to: self.start,
            });
        }
        // Events go out in journal order, each once the cursor has passed
        // its offset: one journaled where the cursor already is (or behind
        // it, for a read that started later) is due now.
        let next_event = self.events.get(cursor.events_sent).copied();
        if let Some((at, event)) = next_event
            && at <= cursor.offset
        {
            cursor.events_sent += 1;
            return Some(match event {
                Event::Exited(exit) => HostMessage::Exited { offset: at, exit },
                Event::StreamClosed(stream) => HostMessage::StreamClosed { offset: at, stream },
            });
        }
        if cursor.offset >= self.end {
            return None;
        }
        // The run holding the cursor's next byte. The check above put the
        // cursor at or after `start`, where the first run starts at or
        // before it, so there is one.
        let run = self
            .runs
            .partition_point(|run| run.offset <= cursor.offset)
            .checked_sub(1)
            .expect("a retained byte has a run");
        let stream = self.runs[run].stream;
        // Output stops at the end of its run and at the next event this
        // cursor has not sent yet, since a block can span either.
        let mut limit = self.runs.get(run + 1).map_or(self.end, |next| next.offset);
        if let Some((at, _)) = next_event {
            limit = limit.min(at);
        }
        let index = self
            .output
            .partition_point(|block| block.end() <= cursor.offset);
        let block = &self.output[index];
        let from = (cursor.offset - block.offset) as usize;
        let to = ((limit - block.offset) as usize).min(block.len());
        let data = block.bytes()[from..to].to_vec();
        let start = cursor.offset;
        cursor.offset += data.len() as u64;
        Some(HostMessage::Output {
            offset: start,
            stream,
            data,
        })
    }

    /// Drop the oldest output until the cost fits the cap, and no further.
    /// Output is cut from the front of its first block, never past the end
    /// of the first run in one step, so that a run's record goes exactly
    /// when its last byte does.
    ///
    /// "No further" is this build's accounting (INTERNALS.md, R-1V0H3); the
    /// contract asks only for its retention floor and the cap on output
    /// bytes (CONTRACT.md, "Journal"), which this meets because
    /// [`RUN_COST`] is at most the floor's 64 bytes per run.
    fn trim(&mut self) {
        while self.cost > self.cap {
            let excess = self.cost - self.cap;
            let run_end = self.runs.get(1).map_or(self.end, |next| next.offset);
            let block = self
                .output
                .front_mut()
                .expect("cost above the cap with no output retained");
            // Progress: `run_end` lies after `start`, which is this block's
            // offset, so every pass cuts at least one byte.
            let cut = excess.min(block.len() as u64).min(run_end - block.offset) as usize;
            block.cut_front(cut);
            self.cost -= cut as u64;
            if block.len() == 0 {
                self.output.pop_front();
            }
            self.start = self.output.front().map_or(self.end, |block| block.offset);
            self.drop_finished_runs();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program writing a byte at a time costs a few blocks, not one
    /// allocation per byte, whichever pipes it writes to.
    ///
    /// Why: per-read bookkeeping would let a journal well within its cap
    /// hold many times its cap in memory, for weeks (CONTRACT.md, "Resource
    /// bounds"). Spec: after a million one-byte appends to a 512 KiB journal
    /// (so trimming runs throughout), and to one whose cap is two bytes over
    /// one block (so a partly trimmed and a partly filled block sit on
    /// either side of a full one), from one pipe and alternating between
    /// both, the cost is the cap to within one run's charge, and the blocks
    /// reserve less than two blocks' worth beyond the retained output.
    #[test]
    fn single_byte_writes_are_packed_into_blocks() {
        for cap in [1 << 19, MAX_OUTPUT_CHUNK as u64 + 2] {
            for alternate in [false, true] {
                let mut journal = Journal::new(cap, None);
                for i in 0..1_000_000u32 {
                    let stream = if alternate && i % 2 == 1 {
                        Stream::Stderr
                    } else {
                        Stream::Stdout
                    };
                    journal.push_output(stream, &[i as u8]);
                }
                assert!(
                    journal.cost() <= cap && journal.cost() + RUN_COST >= cap,
                    "cost {} for cap {cap}",
                    journal.cost()
                );
                let retained: usize = journal.output.iter().map(Block::len).sum();
                let reserved: usize = journal.output.iter().map(|b| b.data.capacity()).sum();
                assert!(
                    reserved < retained + 2 * MAX_OUTPUT_CHUNK,
                    "{reserved} bytes reserved for {retained} retained"
                );
            }
        }
    }

    /// Alternating single bytes between the pipes keeps the run records
    /// within the cap.
    ///
    /// Why: this is the write pattern that makes one run per byte, the case
    /// `RUN_COST` exists for; without the charge the run queue would grow to
    /// sixteen times the cap. Spec: after a million one-byte appends
    /// alternating stdout and stderr to a 64 KiB journal, the retained runs
    /// times their charge plus the retained bytes is the cost, which is at
    /// most the cap.
    #[test]
    fn run_records_are_charged_against_the_cap() {
        let cap = 64 * 1024;
        let mut journal = Journal::new(cap, None);
        for i in 0..1_000_000u32 {
            let stream = if i % 2 == 0 {
                Stream::Stdout
            } else {
                Stream::Stderr
            };
            journal.push_output(stream, b"x");
        }
        let retained: u64 = journal.output.iter().map(|b| b.len() as u64).sum();
        assert_eq!(
            journal.cost(),
            retained + journal.runs.len() as u64 * RUN_COST
        );
        assert!(journal.cost() <= cap);
        assert_eq!(journal.runs.len() as u64, retained, "one run per byte");
    }
}
