//! Saves into Downloads outlive the terminal or chat that started them (R-9XT34). Each save owns a transfer
//! independently, even when several clicks asked for the same file. The helm stages and publishes it (R-ESSR9).
//! A reset ends the running saves. Only finished results the user may have missed survive it (R-TQH4R).

use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use farhelm_helm_client::{DownloadProgressUpdates, SavedDownload, Transfer, TransferError};
use gpui::{App, Context, Entity, Global, Task};

use crate::bootstrap::installed;
use crate::host_text::HostText;
use crate::notices::{DownloadEnd, EndedDownload};
use crate::ticker;

/// The panel and the rail share this entity across connections to the helm. Only the bootstrap installs it.
struct WaitingGlobal(Entity<Waiting>);

impl Global for WaitingGlobal {}

/// Create the list once per app launch. Creating it with the UI session would lose results on reconnect.
pub(crate) fn install(cx: &mut App) {
    use gpui::AppContext as _;

    let waiting = cx.new(|_| Waiting::default());
    cx.set_global(WaitingGlobal(waiting));
}

/// The same waiting results before and after a reset, even while the window is inert.
pub(crate) fn waiting(cx: &App) -> Option<Entity<Waiting>> {
    installed::<WaitingGlobal>(cx).map(|global| global.0.clone())
}

/// Only finished data lives here. The result's key identifies the same occurrence on the status line,
/// in this list and in a possible later notice. Two clicks on the same file have distinct results.
#[derive(Default)]
pub(crate) struct Waiting {
    results: BTreeMap<u64, Rc<EndedDownload>>,
}

impl Waiting {
    /// Order by completion, even when one result only joins the list after another replaces it on the line.
    pub(crate) fn rows(&self) -> Vec<Rc<EndedDownload>> {
        self.results.values().cloned().collect()
    }

    /// Saved and failed, respectively. A file that couldn't be opened is still in Downloads.
    pub(crate) fn counts(&self) -> (usize, usize) {
        let failed = self
            .results
            .values()
            .filter(|result| matches!(result.end(), DownloadEnd::Failed(_)))
            .count();
        (self.results.len() - failed, failed)
    }

    /// File links offer a result at most once. Otherwise a later replacement of its status line could
    /// put it back here after the user had read it.
    pub(crate) fn keep(&mut self, result: Rc<EndedDownload>, cx: &mut Context<Self>) {
        self.results.insert(result.key(), result);
        cx.notify();
    }

    /// Remove only the results that came into view or moved to notices. A row seen by the panel
    /// can already have left for a notice by the time the panel closes.
    pub(crate) fn seen(&mut self, ids: &HashSet<u64>, cx: &mut Context<Self>) {
        let before = self.results.len();
        for id in ids {
            self.results.remove(id);
        }
        if before != self.results.len() {
            cx.notify();
        }
    }
}

/// A press names one save, even if a reset changed the store or another row has taken its place.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct DownloadId(pub(crate) u64);

/// What the panel can show about one save. File and session names are the ones from the click, since the
/// session can be renamed or disappear. Only the helm can say when the whole file has arrived.
#[derive(Clone)]
pub(crate) struct Running {
    pub(crate) id: DownloadId,
    pub(crate) file: HostText,
    pub(crate) title: Option<HostText>,
    pub(crate) received: u64,
    pub(crate) total: Option<u64>,
    pub(crate) publishing: bool,
}

/// Cancel has no outcome to report, but the originating status line still needs to forget the save.
type Completion = Box<dyn FnOnce(Running, Option<Result<SavedDownload, TransferError>>, &mut App)>;

/// Dropping this entry drops the task waiting on the transfer, which in turn abandons the request.
struct Entry {
    row: Running,
    updates: DownloadProgressUpdates,
    task: Task<()>,
    complete: Completion,
}

/// One UI session's running saves. The rail reads the count through a separate entity so progress notifications
/// don't invalidate a window that drew only the count. Only changes in membership update both.
pub(crate) struct Downloads {
    running: BTreeMap<DownloadId, Entry>,
    count: Entity<usize>,
    sample: Option<ticker::Deadline>,
    retired: bool,
}

impl Downloads {
    /// The UI session gives the rail a handle on the same count, initially zero.
    pub(crate) fn new(count: Entity<usize>) -> Self {
        Self {
            running: BTreeMap::new(),
            count,
            sample: None,
            retired: false,
        }
    }

    /// Keep rows in click order. A progress change never moves a Cancel button.
    pub(crate) fn rows(&self) -> Vec<Running> {
        self.running
            .values()
            .map(|entry| entry.row.clone())
            .collect()
    }

    /// Includes a save whose bytes have all arrived but whose final name isn't known yet.
    pub(crate) fn count(&self) -> usize {
        self.running.len()
    }

    /// Start one save unless a reset has already retired this store. The completion gets the answer, or
    /// `None` on Cancel. A reset drops the completion altogether, since it has its own notice.
    /// The callback runs inside the store update and may not borrow the store again.
    pub(crate) fn start(
        &mut self,
        file: HostText,
        title: Option<HostText>,
        request: impl FnOnce() -> (Transfer<SavedDownload>, DownloadProgressUpdates),
        complete: impl FnOnce(Running, Option<Result<SavedDownload, TransferError>>, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) -> Option<DownloadId> {
        if self.retired {
            return None;
        }
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = DownloadId(NEXT.fetch_add(1, Ordering::Relaxed));
        let (transfer, updates) = request();
        let task = cx.spawn(async move |downloads, cx| {
            let result = transfer.await;
            let _ = downloads.update(cx, |downloads, cx| downloads.finish(id, Some(result), cx));
        });
        let progress = updates.latest();
        let row = Running {
            id,
            file,
            title: title.filter(|name| !name.raw().is_empty()),
            received: progress.received,
            total: progress.total,
            publishing: progress.publishing,
        };
        self.running.insert(
            id,
            Entry {
                row,
                updates,
                task,
                complete: Box::new(complete),
            },
        );
        self.membership_changed(cx);
        Some(id)
    }

    /// Recheck the live publication flag, since the panel may be a sample behind. The advertised total can be
    /// wrong in either direction. Once the helm starts publishing, even dropping the request won't stop it (R-ESSR9).
    pub(crate) fn cancel(&mut self, id: DownloadId, cx: &mut Context<Self>) {
        if self
            .running
            .get(&id)
            .is_some_and(|entry| !entry.updates.latest().publishing)
        {
            self.finish(id, None, cx);
        }
    }

    /// Only the first of Cancel and the answer gets to report back. Dropping the task from inside its own
    /// completion is safe because it can only cancel a later poll.
    fn finish(
        &mut self,
        id: DownloadId,
        result: Option<Result<SavedDownload, TransferError>>,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self.running.remove(&id) else {
            return;
        };
        drop(entry.task);
        self.membership_changed(cx);
        (entry.complete)(entry.row, result, cx);
    }

    /// A reset has to stop the transfers even if a view still holds a handle to this store.
    pub(crate) fn retire(&mut self, cx: &mut Context<Self>) {
        self.retired = true;
        if !self.running.is_empty() {
            self.running.clear();
            self.membership_changed(cx);
        }
    }

    /// Adding another save must neither add a second timer nor postpone the next update for earlier saves.
    fn membership_changed(&mut self, cx: &mut Context<Self>) {
        self.count.update(cx, |count, cx| {
            *count = self.count();
            cx.notify();
        });
        if self.running.is_empty() {
            self.sample = None;
        } else if self.sample.is_none() {
            self.schedule(cx);
        }
        cx.notify();
    }

    /// Sample all the progress at once to cap redraws at ten a second across *all* saves. Progress is data,
    /// so it must keep arriving even with reduced motion. An idle transfer triggers no redraw.
    fn schedule(&mut self, cx: &mut Context<Self>) {
        let store = cx.weak_entity();
        self.sample = Some(ticker::after(ticker::TICK, cx, move |cx| {
            let _ = store.update(cx, |store, cx| {
                let mut changed = false;
                for entry in store.running.values_mut() {
                    let progress = entry.updates.latest();
                    let row = &mut entry.row;
                    if (row.received, row.total, row.publishing)
                        != (progress.received, progress.total, progress.publishing)
                    {
                        row.received = progress.received;
                        row.total = progress.total;
                        row.publishing = progress.publishing;
                        changed = true;
                    }
                }
                if changed {
                    cx.notify();
                }
                store.schedule(cx);
            });
        }));
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Duration;

    use farhelm_helm_client::OpenOutcome;
    use farhelm_helm_client::fake::transfers::{FakeTransfer, FakeTransfers};
    use gpui::{AppContext as _, TestAppContext};

    use super::*;

    /// A file can outgrow its advertised size. A Cancel from a stale panel must drop the transfer even
    /// above that size, but never after the helm has reported publication, even between progress samples.
    #[gpui::test]
    fn cancel_rechecks_publication_before_the_next_progress_sample(cx: &mut TestAppContext) {
        let (mut fake, transfers) = FakeTransfers::new();
        let count = cx.new(|_| 0);
        let store = cx.new(|_| Downloads::new(count.clone()));
        let saved = Rc::new(Cell::new(false));
        let mut start = || {
            let saved = saved.clone();
            store.update(cx, |store, cx| {
                store
                    .start(
                        HostText::from_host("notes.txt"),
                        Some(HostText::from_host("")),
                        || transfers.download("s1", "/notes.txt", false),
                        move |_, result, _| saved.set(matches!(result, Some(Ok(_)))),
                        cx,
                    )
                    .unwrap()
            })
        };
        let first = start();
        let second = start();
        cx.run_until_parked();
        let mut requests = fake.take().into_iter();
        let mut next = || match requests.next() {
            Some(FakeTransfer::Download {
                progress, answer, ..
            }) => (progress, answer),
            _ => panic!("both clicks must start their own request"),
        };
        let (a, first_answer) = next();
        let (b, second_answer) = next();
        assert!(requests.next().is_none());
        assert!(!first_answer.abandoned() && !second_answer.abandoned());
        assert_eq!(cx.update(|cx| *count.read(cx)), 2);
        let initial = cx.update(|cx| store.read(cx).rows());
        assert!(
            initial
                .iter()
                .all(|row| row.total.is_none() && row.title.is_none())
        );
        // Both responses arrive within one tick. A notification per response would redraw the panel
        // twice even though each transfer individually stayed below the limit.
        let changes = Rc::new(Cell::new(0));
        let observed = changes.clone();
        let _watch =
            cx.update(|cx| cx.observe(&store, move |_, _| observed.set(observed.get() + 1)));
        a.update(0, Some(0));
        b.update(1, None);
        cx.executor().advance_clock(Duration::from_millis(99));
        cx.run_until_parked();
        assert_eq!(changes.get(), 0);
        cx.executor().advance_clock(Duration::from_millis(1));
        cx.run_until_parked();
        let rows = cx.update(|cx| store.read(cx).rows());
        assert_eq!((rows[0].received, rows[0].total), (0, Some(0)));
        assert_eq!((rows[1].received, rows[1].total), (1, None));
        assert_eq!(changes.get(), 1, "one notification for both rows");

        a.update(9, Some(0));
        b.update(2, None);
        cx.executor().advance_clock(ticker::TICK);
        cx.run_until_parked();
        let rows = cx.update(|cx| store.read(cx).rows());
        assert_eq!((rows[0].received, rows[0].total), (9, Some(0)));
        assert!(!rows[0].publishing && !rows[1].publishing);
        // No scheduler step here. Both buttons are still drawn and the store must decide from the live reply.
        b.publishing();
        store.update(cx, |store, cx| {
            store.cancel(second, cx);
            store.cancel(first, cx);
        });
        cx.run_until_parked();
        assert!(first_answer.abandoned());
        assert!(!second_answer.abandoned());
        assert_eq!(cx.update(|cx| *count.read(cx)), 1);
        cx.executor().advance_clock(ticker::TICK);
        cx.run_until_parked();
        let row = cx.update(|cx| store.read(cx).rows().remove(0));
        assert_eq!(row.id, second);
        assert!(row.publishing);
        second_answer.answer(Ok(SavedDownload {
            path: "/downloads/notes.txt".into(),
            open: OpenOutcome::NotAsked,
        }));
        cx.run_until_parked();
        assert!(saved.get(), "the publishing save still reports its outcome");
        assert_eq!(cx.update(|cx| *count.read(cx)), 0);
    }
}
