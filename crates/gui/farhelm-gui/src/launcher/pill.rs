//! The display-only reports a hidden launcher leaves at the bottom of the window. Preparation starts as the user
//! presses Launch on a resumable host. The ordinary progress pill takes over once the create has waited two seconds.
//! A launch that succeeded without opening its session leaves a brief "Started" report, including whether the
//! sidebar's filters hid the new session at completion (R-KYPFG).
//!
//! R-E733N: after about two seconds, a small pill at the bottom of the window shows a spinner, Launching (Restarting or
//! Replacing for those modes), the captured host's name, the session name when supplied, and elapsed seconds, announced
//! once rather than every second. Ported from the old app's `LaunchProgress` (`launch_progress.rs`) and its
//! `started_report` (`list/view.rs`) at reference commit `24bc0580`, with their `.launch-progress-pill` styles
//! (`app.css` around line 6548). Here's the TLDR:
//!
//! - **One slot.** Each goes through the layer manager's launch pill (`layers::show_launch_pill`), which places it centered
//!   20 pixels above the window's bottom edge, keeps it from taking focus or the pointer, and lets a later report
//!   replace an earlier one. [`super::launch`] decides when each shows and takes it down.
//! - **Captured words.** The progress pill names what the request names: the host and the name as they were at the
//!   press, never the draft's later edits or a host renamed meanwhile (old `PendingLaunch::new`: "Later form edits or
//!   host refreshes must not relabel an in-flight request").
//! - **Counting without announcing.** The pill is a status named by its words alone ("Launching “name” on host…").
//!   A live setting on the words, not the role, has a screen reader say them once when they appear; the seconds beside
//!   them change every second without changing them, as the old pill hid its ticking line from assistive technology.
//! - **Time from the ticker.** The seconds are worked out from the ticker's wall clock while the pill renders, and the
//!   pill holds the ticker's once-a-second clock to redraw, so tests move it with GPUI's simulated clock.
//! - **An environment create's steps.** Once the helm has accepted a create in a new environment and named the run it
//!   lands on (`launch::followed_run`), the pill names that run's running step instead ("Preparing <recipe> on
//!   <host>…", "Creating a <recipe> sandbox…"). Under it are the step's explanation, which says why there is another
//!   wait, and its message, which says what it is doing now. The seconds count from when the pill first saw the step
//!   (the first one it sees, from the press). All of it is read from the pushed host progress as the pill draws
//!   (R-XVXMX; the old `PendingLaunch::observe_stage`), which holds the run under its own host's id, so a sandbox with
//!   no host to name shows the same. The words are the helm's and can carry a recipe's name or a build tool's output,
//!   so they are drawn as host text.
//! - **The message is outside the status.** The step and its explanation are announced once each, as two labels, so
//!   that a new explanation does not repeat the step. The message can change many times a minute (a container build's
//!   output lines). It is a labelled line beside the status instead: there to read, never read out by itself.
//! - **Words wrap.** The explanation is a sentence or two, longer than the pill's width in most windows, and it is the
//!   part the user is waiting to read. Nothing here clips it, so the text column has a width limit and wraps. Only the
//!   message is limited, to [`MESSAGE_LINES`], since a build tool's line can be long and the next replaces it.

use std::time::{Duration, SystemTime};

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, accesskit::Live, div, px,
};

use farhelm_proto::provisioning::{ProvisioningView, StepStatus};
use farhelm_proto::ui_channel::HostView;

use crate::components::{Spinner, dialog_shadow, spinner_icon};
use crate::host_text::{self, HostSentence, HostText};
use crate::theme::{self, metrics};
use crate::{session, ticker};

/// How long a launch waits before its progress pill shows: the old `LaunchProgress`'s two whole seconds, so a quick
/// reply never flashes a spinner.
pub(super) const PROGRESS_SHOWS_AFTER: Duration = Duration::from_secs(2);

/// How long the "Started" report stays up: the old report's four seconds.
pub(super) const STARTED_SHOWS_FOR: Duration = Duration::from_secs(4);

/// `.launch-progress-pill .launch-progress`'s padding, vertical then horizontal.
const PAD: (f32, f32) = (10., 14.);
/// `.launch-progress-visible`'s gap between the spinner, the words and the seconds.
const GAP: f32 = 6.;
/// The old `.delete-spinner`'s size inside the pill.
const SPINNER: f32 = 12.;
/// The widest the progress pill's words go before they wrap: about 80 characters, so an explanation reads as a short
/// paragraph instead of one line across a wide window.
const WORDS_WIDTH: f32 = 480.;
/// The gap between a step's name, its explanation and its message.
const LINE_GAP: f32 = 2.;
/// How many lines of a step's message show before it ends in an ellipsis. Its accessible name has all of it.
const MESSAGE_LINES: usize = 2;
/// The capsule's corner radius. GPUI caps a radius at half the box's height, so a one-line report is still a capsule.
/// A taller one gets ordinary rounded corners, which keep clear of its text.
const RADIUS: f32 = 20.;

/// The progress pill of one pending launch: its captured words, when it was sent, and the spinner and clock that redraw
/// it.
pub(super) struct ProgressPill {
    /// "Launching" or "Replacing" (Restart with adds "Restarting"): the old `LaunchAction::present`.
    verb: &'static str,
    host: HostText,
    /// The session name the request carries; `None` for a request that leaves the name to the helm.
    title: Option<HostText>,
    sent: SystemTime,
    /// The run's step the pill names, and when it first saw that step running, which its seconds count from. Kept
    /// between steps, so the pill goes on naming the last one until the next starts, as the old pill did.
    stage: Option<(String, SystemTime)>,
    /// Held only while the window is active, as every spinner is (`components::Spinner`): a live spinner
    /// keeps the ticker's timer firing ten times a second, which a window behind others has no use for. The seconds
    /// clock below runs either way, since a wait is about the user's time.
    spinner: Option<Spinner>,
    _seconds: ticker::Clock,
}

/// What the pill shows of a run's running step, in the helm's words.
struct RunningStep {
    name: String,
    /// Why the step is needed, fixed while it runs.
    explanation: Option<HostText>,
    /// What the step is doing now.
    message: Option<HostText>,
}

impl ProgressPill {
    /// The pill for a launch doing `verb` on `host` named `title`, sent at `sent` (the ticker's wall clock when the
    /// request went out, so the seconds count from then rather than from when the pill first shows).
    pub(super) fn new(
        verb: &'static str,
        host: HostText,
        title: Option<String>,
        sent: SystemTime,
        cx: &mut Context<Self>,
    ) -> ProgressPill {
        ProgressPill {
            verb,
            host,
            title: title
                .filter(|title| !title.is_empty())
                .map(HostText::from_host),
            sent,
            stage: None,
            spinner: None,
            _seconds: ticker::every_second(cx),
        }
    }

    /// The running step of the run the launch waits on, if it is an accepted environment create
    /// (`launch::followed_run`), as the store shows it now.
    fn running_step(&self, cx: &gpui::App) -> Option<RunningStep> {
        let (host, run) = super::launch::followed_run(cx)?;
        let store = session::current_store(cx)?;
        let collections = store.read(cx).collections();
        let view = collections
            .get::<ProvisioningView>(&HostView::key(host))
            .filter(|view| view.run_id.as_deref() == Some(run.as_str()))?;
        let step = view
            .steps
            .iter()
            .find(|step| step.status == StepStatus::Running)?;
        Some(RunningStep {
            name: step.name.clone(),
            explanation: step.explanation.clone().map(HostText::from_host),
            message: step.message.clone().map(HostText::from_host),
        })
    }

    /// The pill's words without the seconds: "Launching “name” on host…" (or "Replacing ..."), or without the name when
    /// the request names none. The name is the user's typed text and the host the helm's, so both are drawn escaped as
    /// host values.
    fn words(&self) -> HostSentence {
        let mut words = HostSentence::new("launch-progress-label").text(self.verb);
        if let Some(title) = &self.title {
            words = words.text(" “").host(title).text("”");
        }
        words.text(" on ").host(&self.host).text("…")
    }
}

impl Render for ProgressPill {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::render_count::record("launch-progress", cx);
        let spins = ticker::is_active(window, cx);
        if spins != self.spinner.is_some() {
            self.spinner = spins.then(|| Spinner::start(window, cx));
        }
        let step = self.spinner.as_ref().map_or(0, |spinner| spinner.step(cx));
        let palette = theme::palette(cx);
        let now = ticker::wall_now(cx);
        // A step seen running for the first time starts the seconds over (the old `observe_stage`). Kept here, in the
        // pill's own state, because the helm publishes no step timestamps. The first step the pill sees counts from
        // the press instead: the run starts as the helm admits the launch, just after it, and the pill first draws two
        // seconds later. Strictly, the first step it sees may be a later one, if an earlier step ended before the pill
        // saw it running; that step is then counted from the press too, the earlier steps' time included.
        let running = self.running_step(cx);
        let (explanation, message) = match running {
            Some(step) => {
                if self
                    .stage
                    .as_ref()
                    .is_none_or(|(shown, _)| *shown != step.name)
                {
                    let seen = if self.stage.is_none() { self.sent } else { now };
                    self.stage = Some((step.name, seen));
                }
                (step.explanation, step.message)
            }
            None => (None, None),
        };
        let since = self.stage.as_ref().map_or(self.sent, |(_, seen)| *seen);
        let seconds = now
            .duration_since(since)
            .map_or(0, |waited| waited.as_secs());
        let words = match &self.stage {
            Some((name, _)) => {
                HostSentence::new("launch-progress-label").host(&HostText::from_host(name.as_str()))
            }
            None => self.words(),
        };
        let report = Report {
            words,
            explanation,
            message,
            seconds,
        };
        report.draw(step, palette)
    }
}

/// What the progress pill says at one moment, apart from where it read it, so the screenshot scenes can draw the pill
/// without a launch in flight.
pub(crate) struct Report {
    /// The running step, or the plain "Launching …" words before a run has one.
    pub(crate) words: HostSentence,
    pub(crate) explanation: Option<HostText>,
    pub(crate) message: Option<HostText>,
    pub(crate) seconds: u64,
}

impl Report {
    /// The pill, its spinner at `step`.
    pub(crate) fn draw(self, step: u8, palette: &theme::Palette) -> impl IntoElement + use<> {
        let explanation = self
            .explanation
            .as_ref()
            .map(|why| HostSentence::new("launch-progress-explanation").host(why));
        // The explanation is part of what the status says, as it is part of what it shows.
        let name = match &explanation {
            Some(why) => format!("{} {}", self.words.accessible_name(), why.accessible_name()),
            None => self.words.accessible_name().to_string(),
        };
        let quiet = theme::color(palette.fg_1);
        let status = div()
            .id("launch-progress")
            .debug_selector(|| "launch-progress".into())
            .role(Role::Status)
            .aria_label(SharedString::from(name))
            .flex()
            .flex_col()
            .gap(px(LINE_GAP))
            .min_w_0()
            .child(self.words.announced(Live::Polite))
            .children(
                explanation.map(|why| div().text_color(quiet).child(why.announced(Live::Polite))),
            );
        let message = self.message.as_ref().map(|now| {
            let spoken = HostSentence::new("launch-progress-message-words").host(now);
            div()
                .id("launch-progress-message")
                .debug_selector(|| "launch-progress-message".into())
                .role(Role::Label)
                .aria_label(spoken.accessible_name())
                .min_w_0()
                .text_color(quiet)
                .child(
                    // The clamp alone cuts the text without a sign that there was more.
                    host_text::element(now)
                        .line_clamp(MESSAGE_LINES)
                        .text_ellipsis(),
                )
        });
        capsule("launch-progress-pill", palette)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(GAP))
            .min_w_0()
            .child(div().flex_none().child(spinner_icon(
                step,
                px(SPINNER),
                theme::color(palette.fg_0),
            )))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(LINE_GAP))
                    .min_w_0()
                    .max_w(px(WORDS_WIDTH))
                    .child(status)
                    .children(message),
            )
            .child(div().flex_none().child(format!("{} s", self.seconds)))
    }
}

/// A report of the launch as it completed. Later filter changes don't rewrite it.
pub(super) struct StartedReport {
    title: HostText,
    hidden: bool,
}

impl StartedReport {
    pub(super) fn new(title: &str, hidden: bool) -> StartedReport {
        StartedReport {
            title: HostText::from_host(title),
            hidden,
        }
    }
}

impl Render for StartedReport {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let words = HostSentence::new("launch-started-label")
            .text("Started “")
            .host(&self.title)
            .text(if self.hidden {
                "” (hidden by current filter)"
            } else {
                "”"
            });
        capsule("launch-started-report", palette)
            .role(Role::Status)
            .aria_label(words.accessible_name())
            .min_w_0()
            .overflow_hidden()
            .child(words)
    }
}

/// The capsule each report is drawn in, under `id`: `.launch-progress-pill .launch-progress`'s border, fill, shadow
/// and padding, with the old 12-pixel text in `--fg-0`.
fn capsule(id: &'static str, palette: &theme::Palette) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(id))
        .debug_selector(move || id.to_owned())
        .py(px(PAD.0))
        .px(px(PAD.1))
        .border_1()
        .border_color(theme::color(palette.border_dialog))
        .rounded(px(RADIUS))
        .bg(theme::color(palette.bg_2))
        .shadow(dialog_shadow(palette))
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(palette.fg_0))
}
/// Preparation before the create travels to its host. This capsule never takes input or focus, so a switcher or a
/// different session can stay open while the destination wakes.
pub(super) struct WakePill {
    host: HostText,
    /// The verb ahead of the host's name, the provider's own ([`crate::environment_ui::WakeWords::status`]):
    /// "Resuming " for a sandbox or a paused container, "Starting " for a stopped one.
    status: &'static str,
    spinner: Option<Spinner>,
}

impl WakePill {
    pub(super) fn new(host: HostText, status: &'static str) -> Self {
        Self {
            host,
            status,
            spinner: None,
        }
    }
}

impl Render for WakePill {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let spins = ticker::is_active(window, cx);
        if spins != self.spinner.is_some() {
            self.spinner = spins.then(|| Spinner::start(window, cx));
        }
        let step = self.spinner.as_ref().map_or(0, |spinner| spinner.step(cx));
        let palette = theme::palette(cx);
        let words = HostSentence::new("launch-wake-label")
            .text(self.status)
            .host(&self.host)
            .text(" and connecting — your session will start once it's ready");
        capsule("launch-wake", palette)
            .role(Role::Status)
            .aria_label(words.accessible_name())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(GAP))
            .min_w_0()
            .child(spinner_icon(step, px(SPINNER), theme::color(palette.fg_0)))
            .child(div().min_w_0().overflow_hidden().child(words))
    }
}
