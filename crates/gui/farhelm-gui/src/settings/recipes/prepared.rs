//! A recipe row's prepared-snapshot line: whether the snapshot new hosts and sessions start from (the built snapshot
//! with Farhelm installed on top) is ready, being prepared, stale, failed or not made yet.
//!
//! R-P2A7C says what the line shows, R-VSMGA what it leaves out for a base Tensorlake cannot run, and R-B47CD why an
//! idle row qualifies readiness as "last checked". `crates/farhelm-helm/src/tensorlake/INTERNALS.md` (prepared
//! snapshots).
//! Ported from the old app's `prepared_status` and `preparation_age` (`tensorlake/recipes.rs` at reference commit
//! `24bc0580`), line for line.
//!
//! Preparation has no button: the first new host or session prepares, so the line only explains. Freshness is the
//! helm's to decide, on every use; the line shows only the stale reason the helm reported, and an age that the viewer's
//! clock moves on, never a staleness of its own reckoning. The age is display only, which is why the row qualifies
//! readiness as "when last checked".

use farhelm_proto::TensorlakeRecipeDetails;
use farhelm_proto::recipes::{PrepareStep, PrepareView, PreparedStaleReason, RecipeView};

use super::{Line, Tone, Words, snapshot_place_runs};
use crate::environment_ui::{DiskShortfallWords, ProviderUi};
use crate::local_time::{self, Zone};

/// "1 min", "41 s", "2 h": how long ago `at` was at `now`, both in seconds since the epoch. Display only, so it
/// tolerates a viewer's clock behind the helm's (an age never goes negative), and saturating arithmetic keeps extreme
/// times from overflowing. The old `preparation_age`.
pub(in crate::settings) fn age(now: i64, at: i64) -> String {
    let seconds = now.saturating_sub(at).max(0);
    if seconds < 60 {
        format!("{seconds} s")
    } else if seconds < 3600 {
        format!("{} min", seconds / 60)
    } else {
        format!("{} h", seconds / 3600)
    }
}

/// What to say when nothing new can start at this place because its snapshot is larger than the recipe's disk.
/// Preparation copies the snapshot, so it is refused too.
fn shortfall(view: &RecipeView, details: &TensorlakeRecipeDetails) -> Option<DiskShortfallWords> {
    ProviderUi::SNAPSHOTS.disk_shortfall_words(view.disk_shortfall(details.snapshot.as_ref()?)?)
}

/// "step 3 of 5".
fn step_of(step: PrepareStep) -> String {
    format!("step {} of {}", step.number(), PrepareStep::COUNT)
}

/// The prepared-snapshot line of `view`, with `now` the viewer's time in seconds since the epoch (`None` when the
/// viewer's clock cannot say, when ages are left out and readiness gives its time instead, to the minute in `zone`, the
/// viewer's local time).
///
/// A running, failed or interrupted preparation takes precedence over the prepared snapshot it may replace. Freshness is
/// the helm's to report: a client's clock decides nothing about reuse. A running preparation's line is the one that
/// pulses ([`Line::running`]).
///
/// A recipe whose base the snapshot's place cannot run promises nothing there, since no new host or session there can
/// start from it: an idle one, never prepared or prepared before a base change, says only "Not prepared", and a failed
/// or stopped preparation leaves out "The next new host or session tries again". The built-snapshot status beside it
/// already says the base cannot run there, so the line does not say why again. The old app drew the promises for every
/// recipe.
///
/// Nor does a snapshot larger than the recipe's disk promise anything, however fresh its prepared copy is: the next new
/// host or session is refused, not prepared for. The line then says what stops it. A preparation admitted before the
/// disk was made smaller still shows its progress.
pub(in crate::settings) fn prepared_status(
    view: &RecipeView,
    details: &TensorlakeRecipeDetails,
    now: Option<i64>,
    zone: Zone,
) -> Line {
    let runs = snapshot_place_runs(view);
    let shortfall = shortfall(view, details);
    let tries_again = match (runs, &shortfall) {
        (false, _) => "",
        (true, Some(short)) => short.after_failure,
        (true, None) => " The next new host or session tries again.",
    };
    match &details.preparation {
        PrepareView::Preparing { step, started_at } => {
            let elapsed = now
                .map(|now| format!(" · {}", age(now, *started_at)))
                .unwrap_or_default();
            Line {
                running: true,
                ..Line::app(
                    "prepared",
                    Tone::Plain,
                    format!(
                        "Preparing for new hosts and sessions: {} ({}){elapsed}",
                        step.label(),
                        step_of(*step)
                    ),
                )
            }
        }
        PrepareView::Failed { step, message, .. } => Line {
            key: "prepared",
            tone: Tone::Error,
            words: vec![
                Words::App(format!(
                    "Preparation failed while {} ({}): ",
                    step.label(),
                    step_of(*step)
                )),
                // The preparer's own words, from the sandbox.
                Words::Failure(crate::host_text::HostText::from_host(message.clone())),
                Words::App(format!(".{tries_again}")),
            ],
            running: false,
        },
        PrepareView::Interrupted { .. } => Line::app(
            "prepared",
            Tone::Warning,
            format!("Preparation stopped when the helm stopped.{tries_again}"),
        ),
        PrepareView::Idle if !runs => Line::app("prepared", Tone::Muted, "Not prepared"),
        PrepareView::Idle if let Some(short) = shortfall => {
            Line::app("prepared", Tone::Warning, short.not_ready)
        }
        PrepareView::Idle => match &details.prepared {
            None => Line::app(
                "prepared",
                Tone::Muted,
                "Not prepared yet. The first new host or session will prepare it (takes about a minute).",
            ),
            Some(prepared) => match prepared.stale_reason {
                Some(reason) => {
                    let reason = match reason {
                        PreparedStaleReason::Expired => "expired",
                        PreparedStaleReason::FarhelmUpdated => "Farhelm updated",
                        PreparedStaleReason::SnapshotRebuilt => "snapshot rebuilt",
                    };
                    Line::app(
                        "prepared",
                        Tone::Warning,
                        format!(
                            "Needs preparing again ({reason}). The next new host or session will prepare it (takes about a minute)."
                        ),
                    )
                }
                None => {
                    let when = now
                        .map(|now| format!("{} ago", age(now, prepared.prepared_at)))
                        .unwrap_or_else(|| local_time::minute(prepared.prepared_at, zone));
                    Line::app(
                        "prepared",
                        Tone::Positive,
                        format!(
                            "Ready for new hosts and sessions (last checked) · prepared {when} for Farhelm {} · \
                             expires after 24 h",
                            prepared.farhelm_version
                        ),
                    )
                }
            },
        },
    }
}

/// Whether `view`'s prepared-snapshot line shows an age that the clock moves on (a running preparation's elapsed time,
/// or a ready snapshot's age), so the section holds the ticker's 30-second clock only while one does.
pub(in crate::settings) fn shows_age(view: &RecipeView, details: &TensorlakeRecipeDetails) -> bool {
    match &details.preparation {
        PrepareView::Preparing { .. } => true,
        PrepareView::Failed { .. } | PrepareView::Interrupted { .. } => false,
        // A place that cannot run the base draws "Not prepared" for any idle state, and one whose snapshot is too large
        // draws the disk sizes. Neither shows an age.
        PrepareView::Idle => {
            snapshot_place_runs(view)
                && shortfall(view, details).is_none()
                && details
                    .prepared
                    .as_ref()
                    .is_some_and(|prepared| prepared.stale_reason.is_none())
        }
    }
}
