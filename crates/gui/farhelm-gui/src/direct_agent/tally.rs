//! How much work each stage of a transcript update does, counted in test builds only.
//!
//! How long a frame takes depends on the machine, so no test can hold the transcript to a time. What it can hold it to
//! is how many rows a frame parsed, built or painted. That is what goes wrong with a long conversation: a spinner's tick
//! that walks thousands of rows nobody can see.
//!
//! [`crate::render_count`] counts renders the same way, but through the app's globals. Several of the stages here have no
//! app in reach (the transcript model knows nothing of GPUI), and handing them one just to be counted would be plumbing
//! the shipped app carries for nothing. So the counts are the test thread's own.
//!
//! In a shipped build all of this compiles to nothing.

/// A stage of the work, named for what is counted in it.
///
/// The first group is work for a transcript that changed, which a frame of an unchanged one must do without. The second
/// is work for drawing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Stage {
    /// Items of the transcript gone through to lay its rows out.
    ItemsRead,
    /// Bytes of reply text parsed into rows, also when the rows are only counted.
    ReplyBytesParsed,
    /// Rows compared with the ones laid out before.
    RowsCompared,
    /// Rows that needed a new sentence, which escapes their text and finds the links in it.
    SentencesMade,
    /// Items gone through to find the reader's place again after a change.
    ItemsMatched,

    /// Rows gone through while drawing, whether anything was made for them or not.
    RowsVisited,
    /// Times worked out and formatted, to draw beside a row or to know how wide they are.
    TimesShown,
    /// Tables whose widths were brought up to date.
    TablesVisited,
    /// Rows made into elements, a table's included.
    RowsBuilt,
    /// Those of them that are a table's rows below its heading.
    BodyRowsBuilt,
    /// Table cells made into elements.
    CellsBuilt,
    /// Probes made to find the links in a text under the pointer.
    ProbesMade,
    RowsLaidOut,
    /// Rows whose place in the content was read back from the layout.
    PlacesRead,
    /// Rows whose height wasn't known before ([`super::geometry`]).
    HeightsLearned,
    /// Rows whose place was worked out from the heights above them.
    RowsPlaced,
    RowsPrepainted,
    RowsPainted,
    /// Blank spaces for rows left out that were in view, which there must be none of ([`super::geometry`]).
    GapsSeen,
    /// Rows searched for a link under a resting pointer.
    LinkRowsScanned,
    /// Times the view set where the transcript is scrolled to.
    ScrollsSet,
}

/// Count `amount` more in `stage`.
#[inline]
pub(super) fn count(stage: Stage, amount: usize) {
    #[cfg(test)]
    counting::count(stage, amount);
    #[cfg(not(test))]
    let _ = (stage, amount);
}

/// A pass begins: the view is rendering. What is counted from here on is this pass's, its layout and painting too.
/// One change can take several passes to settle.
#[inline]
pub(super) fn begin_pass() {
    #[cfg(test)]
    counting::begin_pass();
}

/// What was counted since this was last called.
///
/// Take it before looking at a frame through [`crate::test_support::frame`], which draws one of its own.
#[cfg(test)]
pub(super) fn take() -> counting::Update {
    counting::take()
}

/// The counts themselves. Kept last, as in [`crate::render_count`].
#[cfg(test)]
pub(super) mod counting {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use super::Stage;

    /// The work of one update, from what caused it to the last pass it took.
    #[derive(Clone, Debug, Default)]
    pub(in crate::direct_agent) struct Update {
        /// Before the first pass, while an event was taken in.
        pub(in crate::direct_agent) outside: BTreeMap<Stage, usize>,
        pub(in crate::direct_agent) passes: Vec<BTreeMap<Stage, usize>>,
    }

    impl Update {
        /// How much was done in `stage`, over all passes.
        pub(in crate::direct_agent) fn total(&self, stage: Stage) -> usize {
            std::iter::once(&self.outside)
                .chain(&self.passes)
                .filter_map(|counts| counts.get(&stage))
                .sum()
        }

        /// The most any one pass did in `stage`.
        pub(in crate::direct_agent) fn most(&self, stage: Stage) -> usize {
            let passes = self.passes.iter();
            passes
                .filter_map(|counts| counts.get(&stage).copied())
                .max()
                .unwrap_or(0)
        }
    }

    thread_local! {
        static UPDATE: RefCell<Update> = RefCell::default();
    }

    pub(super) fn count(stage: Stage, amount: usize) {
        UPDATE.with_borrow_mut(|update| {
            let Update { outside, passes } = update;
            *passes
                .last_mut()
                .unwrap_or(outside)
                .entry(stage)
                .or_default() += amount;
        });
    }

    pub(super) fn begin_pass() {
        UPDATE.with_borrow_mut(|update| update.passes.push(BTreeMap::new()));
    }

    pub(super) fn take() -> Update {
        UPDATE.take()
    }
}
