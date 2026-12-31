//! The provisioning run a host row shows: the inline status in place of the phase words, the step list under the row,
//! and the two facts this UI keeps about each run (when it first saw the run, and whether the user folded it).
//!
//! R-0JGEP (the inline status's current step, completed-step count and client-measured elapsed time), R-R0M7T (the
//! step colors) and R-ZCG2R ("Confirming closes the dialog, and the running row expands once ..."; the user may fold
//! that run; success folds the row, while failure opens it for the reason). Ported from the old app's
//! `hosts.rs` (`UpdateProgressLabel`, `UpdateProgressDot`, `format_elapsed`) and `provisioning.rs`
//! (`summarize_running_view`, `confirmed_run_disclosure`, `progress_step_status`, `run_display_label`, the panel's
//! `.provisioning-run` block), with the look of the `.host-update-*` and `.provisioning-*` rules in `app.css`, all at
//! reference commit `24bc0580`. Here's the TLDR of its rules:
//!
//! - **Setup, Update and uninstall runs are drawn** ([`shown`], [`Run`]).
//! - **The inline status** ([`status`]): "Setting up" (or "Uninstalling"), the completed-step count over the step
//!   count, the current step (the first running one, by the helm's own name for it) and the elapsed time, beside a
//!   pulsing amber dot. An Update's says the same without the visible verb ("Updating" is read out, not drawn), as the
//!   old label kept Update's narrower. While a rerun's probe or its confirmed setup is out and no run shows yet,
//!   "Setting up…"; while an Update's plan or its confirming request is out, "Updating…" (R-0JGEP: "`Updating…` until
//!   a progress snapshot is available"); while an uninstall's plan or its confirming request is out, "Uninstalling…"
//!   (R-ZCG2R: "Setup and uninstall planning show in the folded row").
//! - **The step list** ([`run_section`]) shows under an open row for any retained run, running, failed or completed, as
//!   the old panel did: each step's number, check or cross on a rail, its name and its result word, the snapshot
//!   preparation step's explanation of how often that wait comes back ([`PREPARATION_STEP`]), and the step's and the
//!   run's messages. Copy takes the step error or, before the first step, the run error. A completed run's advice
//!   shows once, on the host itself or, if the helm couldn't save it there, on the step.
//! - **Disclosure** ([`opens_row`]): a running setup or uninstall opens its row by itself until the user folds that run
//!   with Collapse; success closes it again (a finished uninstall takes the row with it), and a failure keeps it open
//!   whatever the fold said (the Hosts panel's `disclosed` adds the failure rule for every kind of run). A running
//!   Update never opens its row (R-0JGEP: "A running update never opens its host row by itself"), so it offers no
//!   Collapse.
//! - **What the UI keeps** ([`Seen`]): per host, the run it last saw running, when it first saw it, and the fold. The
//!   helm's progress carries no timestamps, so the elapsed time counts from when this UI session first saw the run
//!   running, as the old app counted from its own first sight (a reload started it over; here a reset does). The
//!   settings-and-hosts goal (M2.9) caps what the UI holds about a run to the fold; the time it first saw a run is
//!   the one other fact, because R-0JGEP asks for an elapsed time measured by the client and nothing else can give one.
//! - **The progress card** ([`card`]): the hover card of a running run, which the Hosts row's inline status and the
//!   attention list's working rows share. It draws its steps with the step list's own rows.
//!
//! ## Where what the UI keeps lives
//!
//! The [`Seen`] records live in one app global for the current UI session ([`follow_current`], [`fold_current`],
//! [`seen_now`]), tagged with the entity id of the operation store they were made under, as [`super::status`] keeps
//! unseen failures, so a reset forgets them. A global rather than a field of the Hosts panel, because the attention list's
//! card counts the same run's elapsed time as the Hosts row does (R-CM77P: hovering the status "opens the same card as
//! a working host in the attention list"), and the attention list has no handle on the panel. The panel's store
//! subscription keeps it up to date on every change of the store, whether or not Hosts shows.
//!
//! Time comes from the ticker, shared by every row whatever its run. The running marker and the inline dot pulse on the
//! shared pulse ([`crate::ticker::pulse`]), which the panel holds only while its window is active and which stands
//! still under reduced motion. The elapsed time is read from [`crate::ticker::wall_now`] whenever the panel draws, and
//! the panel holds the ticker's one-second clock ([`crate::ticker::every_second`]) while a setup's or an Update's run
//! shows, because the clock must still count in an inactive window and under reduced motion, where the pulse redraws
//! nothing. That clock's beat is shared with every other count of seconds in the app rather than set by this run, so a
//! run first seen mid-second turns over up to a second after its own whole second, as the ticker allows for every
//! count.

pub(crate) mod card;
#[cfg(test)]
pub(crate) mod tests;

use std::collections::HashMap;
use std::time::{Duration, SystemTime};

use farhelm_proto::provisioning::{
    ProvisioningOperation, ProvisioningView, RunStatus, StepStatus, StepView,
};
use gpui::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, svg,
};

use crate::assets::{self, Icon};
use crate::components::{Button, HoverHelp, StatusMark, Tier, elapsed_clock as clock};
use crate::host_text::{self, HostSentence, HostText};
use crate::operations::Work;
use crate::session;
use crate::theme::{self, Palette, Token, metrics};
use crate::ticker;

/// `.host-update-dot`: the inline status's dot.
const DOT: f32 = 6.;

/// `.host-update-running`'s gap between the dot, the verb, the count, the step and the clock.
const STATUS_GAP: f32 = 4.;

/// `.provisioning-step-marker`: the circle holding a step's number, check or cross, and its column
/// (`grid-template-columns: 18px ...`) and the gap after it.
const MARKER: f32 = 17.;
const MARKER_COLUMN: f32 = 18.;
const STEP_GAP: f32 = 7.;

/// The line height of the step list's 12-pixel text: the old `normal` line height, as the panel's detail lines use.
const LINE: f32 = 15.;

// ---- What the UI keeps ----------------------------------------------------------------------------------------------

/// What this UI session keeps about one host's run: which run, when it first saw it running, and whether the user
/// folded it. Kept by host id in the current UI session's app global ([`follow_current`], [`seen_now`]), which a reset
/// starts over.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Seen {
    run_id: String,
    since: SystemTime,
    folded: bool,
}

/// Bring `seen` up to date with the host progress the helm pushes now (`runs`), at `now`. A running run not seen before
/// is recorded as first seen now, unfolded; a host whose retained run went or is another run forgets the old one, so a
/// new run starts open and with its own clock (the old rule: "the run id is the boundary: folding one run cannot hide
/// the next one").
pub(crate) fn follow<'a>(
    seen: &mut HashMap<i64, Seen>,
    runs: impl IntoIterator<Item = &'a ProvisioningView>,
    now: SystemTime,
) {
    let runs: HashMap<i64, &ProvisioningView> =
        runs.into_iter().map(|run| (run.host_id, run)).collect();
    seen.retain(|host, kept| {
        runs.get(host).and_then(|run| run.run_id.as_deref()) == Some(kept.run_id.as_str())
    });
    for (host, run) in runs {
        if let (RunStatus::Running, Some(id)) = (&run.status, &run.run_id) {
            seen.entry(host).or_insert_with(|| Seen {
                run_id: id.clone(),
                since: now,
                folded: false,
            });
        }
    }
}

/// Fold host `host`'s run `run_id`, as its Collapse does: only that run, and only while it is the one `seen` holds.
pub(crate) fn fold(seen: &mut HashMap<i64, Seen>, host: i64, run_id: &str) {
    if let Some(kept) = seen.get_mut(&host)
        && kept.run_id == run_id
    {
        kept.folded = true;
    }
}

/// The progress clock and fold state are kept together under one store's host IDs.
type Kept = super::SessionState<HashMap<i64, Seen>>;

/// The current UI session's records, by host id; empty while the window is inert, before the first follow, and right
/// after a reset, until the panel follows the new session's store.
pub(crate) fn seen_now(cx: &App) -> HashMap<i64, Seen> {
    Kept::read(cx).cloned().unwrap_or_default()
}

/// [`follow`] the current store's host progress into the current UI session's records, at the ticker's time of day.
/// The Hosts panel calls it on every change of the store, whether or not Hosts shows, so a run's clock starts when it
/// is first pushed.
pub(crate) fn follow_current(cx: &mut App) {
    let Some(store) = session::current_store(cx) else {
        return;
    };
    let now = ticker::wall_now(cx);
    let runs: Vec<ProvisioningView> = store
        .read(cx)
        .collections()
        .ordered::<ProvisioningView>()
        .into_iter()
        .cloned()
        .collect();
    Kept::change(cx, |seen| follow(seen, &runs, now));
}

/// [`fold`] host `host`'s run `run_id` in the current UI session's records, as its Collapse does.
pub(crate) fn fold_current(host: i64, run_id: &str, cx: &mut App) {
    Kept::change(cx, |seen| fold(seen, host, run_id));
}

// ---- Which runs show, and what they open ----------------------------------------------------------------------------

/// The kinds of run a row draws, which decide its words: the helm's setup (`add`), Update and uninstall operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Run {
    Setup,
    Update,
    Uninstall,
}

impl Run {
    /// The kind of a run of `operation`, or `None` for a run without one (the helm's idle view).
    fn of(operation: Option<ProvisioningOperation>) -> Option<Run> {
        match operation? {
            ProvisioningOperation::Add => Some(Run::Setup),
            ProvisioningOperation::Update => Some(Run::Update),
            ProvisioningOperation::Uninstall => Some(Run::Uninstall),
        }
    }

    /// The verb the inline status reads out ("Setting up: 1 of 3 steps done"), and the progress card's count starts
    /// with.
    fn verb(self) -> &'static str {
        match self {
            Run::Setup => "Setting up",
            Run::Update => "Updating",
            Run::Uninstall => "Uninstalling",
        }
    }

    /// Whether the inline status draws its verb before the count. The old label drew "Setting up" and "Uninstalling"
    /// but left Update's at the count (`.host-update-verb`), so an Update's status reads its verb out without drawing
    /// it.
    fn draws_verb(self) -> bool {
        match self {
            Run::Setup | Run::Uninstall => true,
            Run::Update => false,
        }
    }

    /// Whether a running run of this kind opens its row by itself until the user folds it: setup and uninstall, whose
    /// running row "expands once to show the helm's steps" (R-ZCG2R), never an Update, which cannot open its own row
    /// (R-0JGEP).
    fn opens_its_row(self) -> bool {
        match self {
            Run::Setup | Run::Uninstall => true,
            Run::Update => false,
        }
    }

    /// The step list's accessible name.
    fn steps(self) -> &'static str {
        match self {
            Run::Setup => "Setup steps",
            Run::Update => "Update steps",
            Run::Uninstall => "Uninstall steps",
        }
    }

    /// The step list's title (the old "<operation> provisioning").
    fn title(self) -> &'static str {
        match self {
            Run::Setup => "Host setup",
            Run::Update => "Host update",
            Run::Uninstall => "Host uninstall",
        }
    }
}

/// The host's retained run, if it is one a row draws: a run with a run id and an operation (the helm's idle view has
/// neither).
pub(crate) fn shown(run: Option<&ProvisioningView>) -> Option<&ProvisioningView> {
    run.filter(|run| run.run_id.is_some() && Run::of(run.operation).is_some())
}

/// Whether `run` is a setup or an uninstall going on now that the user has not folded (by `seen`): such a run opens
/// its row by itself. An Update never does (the module docs).
pub(crate) fn opens_row(run: Option<&ProvisioningView>, seen: Option<&Seen>) -> bool {
    shown(run).is_some_and(|run| {
        Run::of(run.operation).is_some_and(Run::opens_its_row)
            && run.status == RunStatus::Running
            && !folded(run, seen)
    })
}

/// Whether the user folded this very run.
fn folded(run: &ProvisioningView, seen: Option<&Seen>) -> bool {
    seen.is_some_and(|kept| kept.folded && run.run_id.as_deref() == Some(kept.run_id.as_str()))
}

// ---- The inline status ----------------------------------------------------------------------------------------------

/// What a row's inline status says, in place of its phase words.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Status {
    /// Work on the host is out (a rerun's probe or its confirmed setup, an Update's or an uninstall's plan or its
    /// confirming request, before the helm accepts it) and no run shows yet: "Setting up…", "Updating…" or
    /// "Uninstalling…" alone.
    Pending(Run),
    /// A sandbox's or container's lifecycle request is out under the host's key (the Hosts panel's Suspend or Resume,
    /// `super::lifecycle`; a session's runs on its own key and shows here only once the helm pushes the changing
    /// phase): "Suspending…" or "Resuming…" alone, until the helm answers. A 504 at the helm's bound ends it, and the
    /// row then shows the pushed phase's words, which say the same while the change runs (`super::lifecycle`).
    Lifecycle(super::offers::Lifecycle),
    /// A run shows: how many steps are done of how many, its current step, and how long since this UI first saw it
    /// running.
    Running {
        run: Run,
        done: usize,
        total: usize,
        current: Option<HostText>,
        elapsed: Duration,
    },
}

/// The inline status of a host whose retained run is `run`, with `seen` what the UI keeps about it and `in_flight` the
/// work out under the host's key, at `now`; `None` when the row shows its phase words. A step counts as done once it
/// completed, was unchanged, ended with a warning or failed; a status word this build does not know cannot reach here,
/// since the GUI decodes the helm's progress into a closed type.
pub(crate) fn status(
    run: Option<&ProvisioningView>,
    seen: Option<&Seen>,
    in_flight: Option<Work>,
    now: SystemTime,
) -> Option<Status> {
    if let Some((kind, run)) = shown(run)
        .filter(|run| run.status == RunStatus::Running)
        .and_then(|run| Some((Run::of(run.operation)?, run)))
    {
        let (done, current) = counts(run);
        let since = seen
            .filter(|kept| run.run_id.as_deref() == Some(kept.run_id.as_str()))
            .map_or(now, |kept| kept.since);
        return Some(Status::Running {
            run: kind,
            done,
            total: run.steps.len(),
            current,
            elapsed: now.duration_since(since).unwrap_or_default(),
        });
    }
    // Exhaustive, so a new kind of work decides here whether a row shows it as a run about to start. Only the requests
    // that lead to a setup, an Update or an uninstall run do; everything else (a host's Retry and Adopt, its removal, a
    // save, and the session, tab, tunnel, question, feedback and trash work) starts no run, so the row keeps its phase
    // words.
    match in_flight? {
        Work::Probe | Work::Setup => Some(Status::Pending(Run::Setup)),
        Work::UpdateHost => Some(Status::Pending(Run::Update)),
        Work::UninstallHost => Some(Status::Pending(Run::Uninstall)),
        Work::RetryHost
        | Work::AdoptHost
        | Work::TakeOverHost { .. }
        | Work::RemoveHost
        | Work::ForgetHost
        | Work::Save
        | Work::DeleteRecipe
        | Work::Rename
        | Work::Delete(_)
        | Work::Stop
        | Work::Replace
        | Work::Seen { .. }
        | Work::Restart
        | Work::TunnelOpen
        | Work::TunnelClose
        | Work::Launch
        | Work::Answer
        | Work::SendFeedback
        | Work::TrashDelete
        | Work::EnableLingering
        | Work::DismissHostWarning
        | Work::TabOpen
        | Work::TabClose
        | Work::Pin
        | Work::Mute
        | Work::MovePin
        | Work::SessionGroup
        | Work::StopAndSuspend
        | Work::EnvironmentDelete
        | Work::ImportConfig => None,
        // A host's Suspend and Resume run on its key (`super::lifecycle`), and start no run.
        Work::Suspend => Some(Status::Lifecycle(super::offers::Lifecycle::Suspend)),
        Work::Resume => Some(Status::Lifecycle(super::offers::Lifecycle::Resume)),
    }
}

/// How many of `run`'s steps are done, and its current step (the first running one, by the helm's own name for it). A
/// step counts as done once it completed, was unchanged, ended with a warning or failed. Shared by the row's inline
/// status and the rail's live work ([`super::status::live`]), so the two surfaces count a run alike.
pub(crate) fn counts(run: &ProvisioningView) -> (usize, Option<HostText>) {
    let done = run
        .steps
        .iter()
        .filter(|step| !matches!(step.status, StepStatus::Pending | StepStatus::Running))
        .count();
    let current = run
        .steps
        .iter()
        .find(|step| step.status == StepStatus::Running)
        .map(|step| HostText::from_host(step.name.as_str()));
    (done, current)
}

/// Host `id`'s inline status (`.host-update-running`): drawn under `host-status-<id>` like the phase words it replaces,
/// as a status named for its count and step (the step name is cut short on screen, as the old label's was). While a
/// run is going on, its hover is the progress card beside the sidebar ([`card_help`]), whose words, naming the host by
/// `name`, are also the status's accessible description; while only its requests are out ("Setting up…"), there are no
/// steps to show, and the hover is the words, as the old label had no card then. The dot is at `pulse`'s opacity. A
/// setup and an uninstall draw their verb before the count; an Update does not, though its name and hover still start
/// with it ([`Run::draws_verb`]).
pub(crate) fn status_mark(
    id: i64,
    name: &HostSentence,
    status: &Status,
    pulse: f32,
    palette: &Palette,
) -> AnyElement {
    let dot = div()
        .flex_none()
        .size(px(DOT))
        .rounded_full()
        .bg(theme::color(palette.warn))
        .when(pulse < 1., |dot| dot.opacity(pulse));
    let line = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(STATUS_GAP))
        .min_w_0()
        .whitespace_nowrap()
        .child(dot);
    let sentence = HostSentence::new(SharedString::from(format!("host-progress-{id}")));
    let (line, sentence, help) = match status {
        Status::Lifecycle(change) => {
            let words = change.pending_words();
            let sentence = sentence.text(words);
            (
                line.child(words),
                sentence.clone(),
                HoverHelp::sentence(sentence),
            )
        }
        Status::Pending(run) => {
            let words = format!("{}…", run.verb());
            let sentence = sentence.text(words.clone());
            (
                line.child(words),
                sentence.clone(),
                HoverHelp::sentence(sentence),
            )
        }
        Status::Running {
            run,
            done,
            total,
            current,
            elapsed,
        } => {
            let count = format!("{done}/{total}");
            let sentence = sentence.text(format!("{}: {done} of {total} steps done", run.verb()));
            let sentence = match current {
                Some(step) => sentence.text(", now ").host(step),
                None => sentence,
            };
            let verb = run
                .draws_verb()
                .then(|| div().flex_none().child(run.verb()));
            let line = line
                .children(verb)
                .child(div().flex_none().child(count))
                .children(
                    current
                        .as_ref()
                        .map(|step| host_text::element(step).min_w_0().truncate()),
                )
                .child(
                    div()
                        .flex_none()
                        .font_family(assets::TERMINAL_FONT)
                        .child(clock(*elapsed)),
                );
            (line, sentence, card_help(id, name))
        }
    };
    StatusMark::new(
        SharedString::from(format!("host-status-{id}")),
        sentence.accessible_name(),
        help.beside(),
        Role::Status,
        "",
    )
    .ink(palette.warn)
    .described(described(status))
    .truncate()
    .content(line)
    .into_any_element()
}

/// Whether `status`'s hover help is also its accessible description: a running status's is, since the card's words
/// ("Progress of the run on <host>") say what the hover holds, which the status's name does not; a pending status's
/// is not, since its help is its name again, which a screen reader would read twice.
pub(super) fn described(status: &Status) -> bool {
    match status {
        Status::Running { .. } => true,
        Status::Pending(_) | Status::Lifecycle(_) => false,
    }
}

/// The running status's hover (R-CM77P: "Hovering that status opens the same card as a working host in
/// the attention list"): host `id`'s progress card ([`card`]), made only while it shows (lazy card help, since the
/// card holds the ticker's clock and its running step's pulse) and placed beside the sidebar, as the old card was
/// (`data-tooltip-anchor="session-row"`). Its words, which name the host by `name`, are what the tooltip reports and
/// the status's accessible description ([`status_mark`] describes a running status by them).
///
/// It is the status's one help, and nothing inside the status has its own, so moving the pointer within the status
/// keeps the one card showing rather than making it again, which would restart its pulse. The help is made anew in
/// every render, as every control's is; the layer manager keeps a showing card's view and uses the latest builder
/// only for the next showing.
fn card_help(id: i64, name: &HostSentence) -> HoverHelp {
    let text = name
        .clone()
        .with_id(SharedString::from(format!("host-progress-card-help-{id}")))
        .prepend_text("Progress on ");
    HoverHelp::card_with(card::WIDTH, move |_, cx| card::view(id, cx).into(), text).beside()
}

// ---- The step list --------------------------------------------------------------------------------------------------

/// How one step looks for its status: its marker (a glyph, or its number when `None`), the marker's ring and ink, the
/// name's and the result word's inks, and the result word (the old `progress_step_status`, which says "Unchanged" and
/// "Warning" where the helm says skipped and degraded).
struct Look {
    glyph: Option<Glyph>,
    ring: Token,
    mark: Token,
    name: Token,
    result: Token,
    word: &'static str,
}

/// A step marker's glyph in place of its number.
#[derive(Clone, Copy)]
enum Glyph {
    Check,
    Text(&'static str),
}

/// The look of a step in `status` (the `.provisioning-step[data-status=...]` rules).
fn look(status: &StepStatus, palette: &Palette) -> Look {
    let quiet = |word| Look {
        glyph: None,
        ring: palette.border_dim,
        mark: palette.fg_dim,
        name: palette.fg_dim,
        result: palette.fg_1,
        word,
    };
    let toned = |glyph, tone: Token, name, word| Look {
        glyph,
        ring: tone,
        mark: tone,
        name,
        result: tone,
        word,
    };
    match status {
        StepStatus::Pending => quiet("Pending"),
        StepStatus::Running => toned(None, palette.warn, palette.warn, "Running"),
        StepStatus::Completed => toned(Some(Glyph::Check), palette.ok, palette.ok, "Completed"),
        StepStatus::Skipped => Look {
            glyph: Some(Glyph::Check),
            result: palette.fg_dim,
            ..quiet("Unchanged")
        },
        StepStatus::Degraded => toned(
            Some(Glyph::Text("!")),
            palette.warn,
            palette.fg_0,
            "Warning",
        ),
        StepStatus::Failed => toned(
            Some(Glyph::Text("×")),
            palette.danger_strong,
            palette.danger_strong,
            "Failed",
        ),
    }
}

/// Host `id`'s retained `run` under its open row (`.provisioning-run` inside `.provisioning-panel`): "Setup
/// provisioning" or "Update provisioning" and the run's state, Collapse at the right when `collapse` is given (the user
/// may fold a running run the row opened for), then the steps and any distinct run message. The running step's ring is at
/// `pulse`'s opacity.
///
/// Drawn under `host-run-<id>`; each step is a list item named "<step>: <result>" under `host-step-<id>-<n>`, the
/// snapshot preparation step's explanation under `host-step-<id>-<n>-explanation`, its message under
/// `host-step-<id>-<n>-message`, and the run's message under `host-run-message-<id>`, which is how the panel's tests
/// and the agent bridge read a run.
pub(crate) fn run_section(
    id: i64,
    name: &HostSentence,
    run: &ProvisioningView,
    stored_warnings: &[String],
    collapse: Option<Button>,
    pulse: f32,
    palette: &Palette,
) -> AnyElement {
    let (state, state_ink) = match run.status {
        RunStatus::Running => ("Running", palette.fg_1),
        RunStatus::Completed => ("Completed", palette.fg_1),
        RunStatus::Failed => ("Failed", palette.danger_strong),
    };
    // A run no row draws never gets here ([`shown`]); were one to, it would read as a setup rather than draw nothing.
    let kind = Run::of(run.operation).unwrap_or(Run::Setup);
    let title = kind.title();
    // Preserve the evidence from the recheck. The host may have reconnected
    // since this run ended, so a fresh lookup could name a different entry.
    let diagnostic = |id: SharedString, message: &str| match &run.duplicate_identity {
        Some(duplicate) => crate::host_text::duplicate_identity_sentence(id, duplicate),
        None => HostSentence::new(id).host_lines(&HostText::from_host(message)),
    };
    // Only the interactive Hosts panel offers Copy. Keep the same escaping
    // and line boundaries as the diagnostic. Before any step runs, the whole
    // run message is the diagnostic.
    let copy = (run.status == RunStatus::Failed)
        .then(|| {
            let words = match run
                .steps
                .iter()
                .find(|step| step.status == StepStatus::Failed)
                .and_then(|step| step.message.as_deref())
            {
                Some(reason) => HostSentence::new("host-run-diagnostic")
                    .host_lines(&HostText::from_host(reason)),
                None => diagnostic("host-run-diagnostic".into(), run.message.as_deref()?),
            };
            Some(
                crate::components::copy_button(
                    format!("host-copy-run-{id}"),
                    "Copy",
                    HoverHelp::sentence(
                        name.clone()
                            .with_id(SharedString::from(format!("host-copy-run-help-{id}")))
                            .prepend_text("Copy the error message for "),
                    )
                    .beside(),
                    words.accessible_name(),
                )
                .compact(),
            )
        })
        .flatten();
    let header = div()
        .id(SharedString::from(format!("host-run-title-{id}")))
        .role(Role::Heading)
        .aria_label(format!("{title} {state}"))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(STEP_GAP))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::color(palette.fg_0))
                .child(title),
        )
        .child(div().text_color(theme::color(state_ink)).child(state))
        .children(
            collapse
                .or(copy)
                .map(|button| div().ml_auto().child(button)),
        );
    let count = run.steps.len();
    let steps = run.steps.iter().enumerate().map(|(n, step)| {
        // The host owns the saved advice. Even if something else opens
        // the row, dismissed advice belongs under Details only. A step
        // keeps its own copy if saving the warning failed (R-ADE27).
        let redundant = run.status == RunStatus::Completed
            && step
                .message
                .as_ref()
                .is_some_and(|text| stored_warnings.contains(text));
        step_row(
            Surface::Panel { redundant },
            id,
            n,
            step,
            n + 1 == count,
            pulse,
            palette,
        )
    });
    let message = run
        .message
        .as_deref()
        // Saved warnings live on the host. If saving failed, the step
        // still carries each warning. A joined summary would repeat them.
        // Even after rediscovery, retained warnings take precedence.
        .filter(|message| match run.status {
            RunStatus::Running => true,
            RunStatus::Completed => !run
                .steps
                .iter()
                .any(|step| step.status == StepStatus::Degraded || step.message.is_some()),
            RunStatus::Failed => !run
                .steps
                .iter()
                .any(|step| step.message.as_deref() == Some(*message)),
        })
        .map(|message| {
            div()
                .pt(px(2.))
                .text_color(theme::color(palette.fg_dim))
                .child(diagnostic(
                    SharedString::from(format!("host-run-message-{id}")),
                    message,
                ))
        });
    div()
        .id(SharedString::from(format!("host-run-{id}")))
        .mt(px(5.))
        .mb(px(1.))
        .ml(px(10.))
        .py(px(3.))
        .px(px(10.))
        .border_l_2()
        .border_color(theme::color(palette.border_nested))
        .text_size(metrics::TEXT_SM)
        .line_height(px(LINE))
        .child(header)
        .child(
            div()
                .id(SharedString::from(format!("host-steps-{id}")))
                .role(Role::List)
                .aria_label(kind.steps())
                .flex()
                .flex_col()
                .mt(px(4.))
                .mb(px(2.))
                .children(steps),
        )
        .children(message)
        .into_any_element()
}

/// Where a step row is drawn, which decides what it shows under its name and the ids it is drawn under. The open row's
/// step list and the progress card draw one step the same way, marker, rail, name and result word; they differ only in
/// the lines under the name and in how the running step's name is set, as the old panel's `.provisioning-step` and the
/// old card's copy of it (`.host-progress-card .provisioning-step`) did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Surface {
    /// The open row's step list ([`run_section`]): the snapshot preparation step's explanation
    /// ([`PREPARATION_STEP`]), then its message unless the host has stored it.
    Panel { redundant: bool },
    /// The progress card ([`card`]) keeps explanations, live progress and
    /// reasons for warnings and failures (R-CM77P). Ids start `host-card-step-`.
    Card,
}

impl Surface {
    /// What a step row's ids start with on this surface: the two surfaces draw the same host's run in one window at
    /// once (the card beside the open row), and tests and the agent bridge tell them apart by these.
    fn step_ids(self) -> &'static str {
        match self {
            Surface::Panel { .. } => "host-step",
            Surface::Card => "host-card-step",
        }
    }

    /// The lines this surface draws under `step`'s name, in order, each with what it is (`"explanation"` or
    /// `"message"`, the end of the panel's ids for it): the step's explanation and its message.
    fn lines(self, step: &StepView) -> Vec<(&'static str, &str)> {
        let (explanation, message) = match self {
            Surface::Panel { redundant } => (
                step.explanation
                    .as_deref()
                    .filter(|_| step.step == PREPARATION_STEP),
                step.message.as_deref().filter(|_| !redundant),
            ),
            Surface::Card => (
                step.explanation.as_deref(),
                matches!(
                    step.status,
                    StepStatus::Running | StepStatus::Degraded | StepStatus::Failed
                )
                .then_some(step.message.as_deref())
                .flatten(),
            ),
        };
        let explanation = explanation.map(|line| ("explanation", line));
        explanation
            .into_iter()
            .chain(message.map(|line| ("message", line)))
            .collect()
    }
}

/// Only this step explains a recurring wait. The Hosts row leaves the other
/// steps' explanations out, since they would clutter every SSH setup there;
/// the progress hover card shows them all (R-38S1R).
const PREPARATION_STEP: &str = "prepare-snapshot";

/// Collapse hides the list but must leave the reason for the current wait
/// visible (R-B2292). Use the live step since the helm can insert preparation
/// after confirmation if the snapshot expired in the meantime.
pub(super) fn folded_wait(id: i64, run: Option<&ProvisioningView>) -> Option<HostSentence> {
    let run = shown(run).filter(|run| run.status == RunStatus::Running)?;
    let step = run
        .steps
        .iter()
        .find(|step| step.step == PREPARATION_STEP && step.status == StepStatus::Running)?;
    Some(
        HostSentence::new(SharedString::from(format!(
            "host-{id}-folded-prepare-explanation"
        )))
        .host(&HostText::from_host(step.explanation.as_deref()?)),
    )
}

/// Step `n` of host `id`'s run (`.provisioning-step`) on `surface`: its marker on the rail that runs down to the next
/// step unless it is the `last`, its name and its result word on one line, and the lines the surface shows under the
/// name ([`Surface::lines`]).
fn step_row(
    surface: Surface,
    id: i64,
    n: usize,
    step: &StepView,
    last: bool,
    pulse: f32,
    palette: &Palette,
) -> AnyElement {
    let look = look(&step.status, palette);
    let name = HostText::from_host(step.name.as_str());
    let running = step.status == StepStatus::Running;
    let ids = surface.step_ids();
    // The running step's ring pulses on its own, over a transparent edge, so its number stays solid.
    let ring = running.then(|| {
        div()
            .absolute()
            .top(px(-1.))
            .left(px(-1.))
            .size(px(MARKER))
            .rounded_full()
            .border_1()
            .border_color(theme::color(look.ring))
            .when(pulse < 1., |ring| ring.opacity(pulse))
    });
    let face = match look.glyph {
        Some(Glyph::Check) => svg()
            .path(Icon::Check.path())
            .size(px(9.))
            .text_color(theme::color(look.mark))
            .into_any_element(),
        Some(Glyph::Text(glyph)) => div().child(glyph).into_any_element(),
        None => div().child((n + 1).to_string()).into_any_element(),
    };
    let marker = div()
        .relative()
        .flex_none()
        .size(px(MARKER))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(theme::color(if running {
            theme::TRANSPARENT
        } else {
            look.ring
        }))
        .text_size(px(10.))
        .text_color(theme::color(look.mark))
        .child(face)
        .children(ring);
    let rail = (!last).then(|| {
        div()
            .absolute()
            .left(px(8.))
            .top(px(20.))
            .bottom_0()
            .w(px(1.))
            .bg(theme::color(palette.border_dim))
    });
    let ink = match step.status {
        StepStatus::Failed => palette.danger_strong,
        _ => palette.fg_dim,
    };
    // The panel's lines are named for what they are, `-explanation` and `-message`; the card's are numbered.
    let lines = surface.lines(step);
    let messages = lines.iter().enumerate().map(|(k, (what, line))| {
        let id = match surface {
            Surface::Panel { .. } => format!("{ids}-{id}-{n}-{what}"),
            Surface::Card => format!("{ids}-{id}-{n}-line-{k}"),
        };
        div()
            .pt(px(2.))
            .pl(px(MARKER_COLUMN + STEP_GAP))
            .text_color(theme::color(ink))
            .child(
                HostSentence::new(SharedString::from(id)).host_lines(&HostText::from_host(*line)),
            )
    });
    let label = HostSentence::new("host-step-label")
        .host(&name)
        .text(format!(": {}", look.word))
        .accessible_name();
    div()
        .id(SharedString::from(format!("{ids}-{id}-{n}")))
        .role(Role::ListItem)
        .aria_label(label)
        .relative()
        .pt(px(2.))
        .pb(px(9.))
        .children(rail)
        .child(
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(STEP_GAP))
                .child(div().w(px(MARKER_COLUMN)).flex_none().child(marker))
                .child(
                    host_text::element(&name)
                        .flex_1()
                        .min_w_0()
                        .text_color(theme::color(look.name))
                        .when(running && surface == Surface::Card, |name| {
                            name.font_weight(FontWeight::SEMIBOLD)
                        }),
                )
                .child(
                    div()
                        .flex_none()
                        .text_color(theme::color(look.result))
                        .child(look.word),
                ),
        )
        .children(messages)
        .into_any_element()
}

/// Collapse for host `id`'s running run (`.provisioning-run-fold`): `on_fold` folds that run.
pub(crate) fn collapse(id: i64, on_fold: impl Fn(&mut Window, &mut App) + 'static) -> Button {
    Button::new(
        format!("host-run-fold-{id}"),
        "Collapse",
        HoverHelp::tooltip("Collapse this run's steps").ring_radius(metrics::RADIUS_SM - px(1.)),
        Role::Button,
    )
    .tier(Tier::Neutral)
    .compact()
    .on_click(move |_, window, cx| on_fold(window, cx))
}
