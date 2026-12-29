//! Setting up a host: the confirmation that shows the helm's plan, and the submission that starts the run, for a new
//! SSH host or Tensorlake sandbox from Add host and for a registered host whose setup failed, from its row's menu
//! ([`rerun`]).
//!
//! R-KTTYS (remote provisioning: the helm states exactly what it will do before touching the host "and proceeds only
//! on confirmation"). Ported from the old app's `provisioning.rs` (`SetupPlanConfirmation`, `PlanStepList`) and the add
//! form's confirm and submit path in `hosts.rs` (`AddHostForm`'s `confirm`, `on_add_submit`), with the look of the
//! `.provisioning-plan*` rules in `app.css`, all at reference commit `24bc0580`. Here's the TLDR of its rules:
//!
//! - **Three ways on from a plan.** A probe's plan goes on in one of three ways ([`crate::hosts::add`]'s `settled`
//!   picks). A manual Add closes and submits at once when the pressed frame and the preference at settlement
//!   ([`asks_first`]) both allow setup without asking. An agent's Add always requires confirmation. If confirmation is
//!   required and the user has not moved on since Add, the confirmation replaces Add host as in the old dialog. If
//!   they have moved on, nothing opens (R-V4P1S: a result after the user moved on opens no dialog), and Add host,
//!   still open, says that Farhelm is not running there and that Add shows what setting it up changes ([`MOVED_ON`]).
//! - **The confirmation** is a question of the prompt ([`confirm`]), frozen on the [`Offer`] the probe returned:
//!   "Set up host · <destination>", the helm's numbered plan as its body (each step's name, path chips and explanation
//!   as host text, built once from the frozen steps), Copy plan, which copies the helm's own plan text, and the footer
//!   note naming the gear as the way to undo the permanent answer. Three answers in the old order: Cancel, where focus
//!   starts because the plan arrives later than the press (R-DJG9G, R-YNKQ8), "Set up, don't ask again" and Set up.
//!   "Set up, don't ask again" also turns the preference on, under the preference row's key, beside its submission.
//! - **The submission** ([`submit_plan`]) is `POST /api/hosts/provision` with the plan's id, as the operation store's work
//!   under the same host-add key the probe used. The helm answers 202 once it has registered the host and started the
//!   run, and the run's progress and outcome arrive in the pushed host progress, which the Hosts panel shows; the
//!   question has closed by then, and the submission goes on without any view.
//! - **A refusal** (a plan already used, a host added meanwhile) reopens Add host with the destination and alias as
//!   sent and the helm's reason, but not the consumed plan, if the user has not moved on since the action that sent it
//!   ([`Offer::mark`]: the answer they pressed, or Add itself when the plan went out without asking). If they have,
//!   nothing opens, and the refusal shows at the top of the Hosts panel instead ([`panel_lines`]): no row exists for a
//!   host the helm did not add. It shows there until Add host opens again or the next setup starts. While Hosts is
//!   closed a window notice leads the user to it ([`super::status::announce`]).
//! - **A refused permanent answer.** The setup goes ahead whether or not its preference save succeeds, and the dialog
//!   that asked has closed, so a refusal of that save shows on the same panel line, "Set up new hosts without asking:"
//!   and the helm's words, until Add host opens again, the next permanent answer goes out, the preference is on, or a
//!   reset. A save the operation store refuses because another preference save is in flight shows there too, in the
//!   words Settings uses for such a press ([`Refused::WORDS`]). While Hosts is closed a window notice says so as well
//!   and opens the setting ([`super::save_permanent_answer`]).
//! - **The rerun of a failed or unfinished setup** ([`rerun`], the host menu's Re-run) probes the host's registered destination again,
//!   with the install paths it recorded, under the host's own key, as the old app did ("failed ADD rerun probes the
//!   registered destination"). A supervisor that answers now is registered as it is and the row follows the pushed
//!   state; a plan opens the same confirmation, titled with the host's name and drawn with its mark, or goes out
//!   without asking under the same preference. The probe's refusal, why setup is manual, and a plan that arrived after
//!   the user moved on ([`RERUN_MOVED_ON`]) show under the row, the operation store's record under the host's key, as
//!   does a refused submission: the host already has a row, so nothing reopens. The refusal and the manual setup, and a
//!   refused submission, also warn the host's rail avatar while Hosts is closed ([`super::status::failed`]). The plan
//!   that waits for another Re-run gets a window notice instead, since nothing failed. A
//!   Tensorlake rerun asks the helm to recover the host by its registry ID. The helm decides whether it needs a new
//!   sandbox and supplies the stored ownership in either case. Re-run discloses possible key generation in the menu
//!   since even a skipped confirmation starts with that probe. The question has the row's name and mark and no Back.
//!   The setting that controls it is Tensorlake's own
//!   "Create Tensorlake sandboxes without asking". The account must allow skipping both at the press and when the
//!   plan arrives. A failed account read requires the question. A rerun's question closes when its host leaves the
//!   registry ([`Target::subject`]), since no row would be left to show what an answer led to.
//! - **During a launch.** A submission and a rerun refuse to start while a session launch is in flight
//!   ([`super::launch_in_flight`]), as Add does. A new host's Add host reopens saying so, as for a helm refusal, while
//!   the user has not moved on, and otherwise the Hosts panel's line says "Add host: not started, …", as it prefixes a
//!   helm refusal, with the same notice while Hosts is closed; a registered host's refusal is on that line naming the
//!   host, "Set up <host>: not started, …" or "Re-run <host>: not started, …", as Remove's line does for a Remove not
//!   started, with a notice of its own that names the host. "Set up, don't ask again" then leaves the preference off:
//!   it is saved only when no launch holds the setup back. The old app held all of this back behind its one page-wide
//!   token for launches and host registry changes; here each side refuses its own action (decided by the migration's
//!   orchestrator on 2026-11-14).
//! - **A Tensorlake sandbox's creation confirmation** ([`Target::Environment`]) is the same kind of question, asked by Add
//!   host's Tensorlake sandbox form when Continue's plan arrives ([`confirm`]): "Create Tensorlake sandbox · <name>",
//!   the confirmed size and the helm's plan with Copy plan. [`CreationPlanBody`] uses the same [`CreationSummary`]
//!   as New sandbox for the recipe, possible work, billing, suspension and deletion responsibility.
//!   Its answers are Cancel, where focus starts as in the setup confirmation, Back and Create sandbox. Back reopens Add
//!   host on the Tensorlake sandbox kind with the name and recipe as they were and
//!   focus in Name, and Continue then asks for a new plan: a plan is for the name and recipe it was made for. Create
//!   sandbox is submitted as Set up is ([`submit_plan`]), under Add host's key: it refuses while a session launch is in
//!   flight, and that refusal and the helm's reopen Add host with the name, the recipe and the words, or show on the
//!   Hosts panel's line once the user moved on. There is no permanent answer and no footer note: whether to ask is
//!   Tensorlake's own "Create Tensorlake sandboxes without asking". Both the form and the probe must agree.

#[cfg(test)]
pub(crate) mod tests;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::host_appearance::{HostColor, HostIcon};
use farhelm_proto::provisioning::{AddRequest, PlanSteps, SetupConsent};
use farhelm_proto::ui_channel::{HostView, PREFERENCES_KEY, Preferences};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Div, Entity, EntityId, FocusHandle,
    FontWeight, Global, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Subscription, Window,
    div, prelude::FluentBuilder as _, px,
};
use serde_json::json;

use super::add::{self, Reply};
use super::identity::{display_name, host_mark};
use super::offers::{HostKind, SetupRerun};
use super::setup_sign_in;
use super::status::{About, LineEvent, RefusalLine};
use crate::assets;
use crate::components::{Button, HoverHelp, Role, Tier, copy_button, with_hover_help};
use crate::environment_ui::{CreationSummary, StandaloneUi};
use crate::focus::{self, Mark};
use crate::host_text::{self, HostSentence, HostText};
use crate::layers::{self, Subject};
use crate::operations::{Command, OpKey, Outcome, Work};
use crate::prompt::{self, Answer, Question};
use crate::session;
use crate::settings::Refused;
use crate::theme::{self, metrics};

/// The old setup confirmation's width, the Add host dialog's.
const WIDTH: f32 = 560.;

/// What the Add host dialog says when a plan arrives after the user moved on, so the confirmation does not open.
pub(crate) const MOVED_ON: &str =
    "Farhelm isn't running on this host yet. Press Add again to review the setup plan.";

/// What a host's row says when the plan its rerun asked for arrives after the user moved on: [`MOVED_ON`] for the menu.
pub(crate) const RERUN_MOVED_ON: &str = "Setup plan is ready. Choose Re-run again to review it.";

/// The footer note of the host confirmations with a permanent answer (this one and the removal confirmation), the old
/// dialogs' words. R-Y3802 (on Settings' Hosts section): "each host dialog's permanent answer points to
/// the gear as the place to undo it".
pub(super) const UNDO_NOTE: &str = "Change \"don't ask again\" anytime in Settings (the gear at the bottom of the navigation rail).";

/// `.provisioning-plan`'s line height: 1.45 at its 12 pixels.
const PLAN_LINE: f32 = 17.4;

/// `.provisioning-plan-number`'s circle, and the rail column it sits in (`grid-template-columns: 24px ...`).
const NUMBER: f32 = 22.;
const RAIL: f32 = 24.;

/// The text size of the numbers, path chips and explanations.
const SMALL_TEXT: f32 = 11.;

/// A plan the helm offered to set up a host, as the confirmation shows it and the submission acts on it: the frozen
/// value of the question.
#[derive(Clone)]
pub(crate) struct Offer {
    /// The key the probe ran under, which the submission continues under: a new host's host-add key, or a registered
    /// host's own key for a rerun.
    pub(crate) key: OpKey,
    /// The helm keeps the definition under this one-use id. The submission never resends it.
    pub(crate) probe_id: String,
    /// The helm's plan as text, which Copy plan copies exactly.
    pub(crate) confirmation: String,
    /// The plan's steps, which the body shows.
    pub(crate) steps: PlanSteps,
    /// The host the plan is for, which decides the title, the tile and what a refusal does.
    pub(crate) target: Target,
    /// The mark of the user's action behind the offer: Add's (or Re-run's, or a sandbox's Continue's) while the
    /// confirmation is to open (it opens only through it), then the answer's, taken when Set up, the permanent answer or
    /// Create sandbox is pressed; Add's (or Continue's) still when the plan goes out without asking. A refusal reopens
    /// Add host only through it, so not once the user has moved on since. The operation store's own mark is no
    /// substitute: on the path without asking, it is taken when the probe's reply arrives, which says nothing about what
    /// the user did while the probe was out.
    pub(crate) mark: Mark,
}

/// Which host a plan sets up.
#[derive(Clone)]
pub(crate) enum Target {
    /// A host Add host is adding.
    New {
        /// The destination as the probe sent it: the title names it, and a refusal puts it back in Add host.
        destination: String,
        /// The alias as typed in Add host (blank for none); a refusal puts it back there. The probe already sent it as
        /// the new entry's alias, and the helm's kept plan carries it, so the submission does not send it again.
        alias: String,
        /// Preserve the exact mode if Add host reopens after a refusal.
        tailscale: bool,
        /// The control that opened Add host, which gets focus back.
        opener: FocusHandle,
        /// The add began as an agent's request: a refusal reopens Add host still marked so ([`add::Seed::from_agent`]),
        /// so its next plan still asks, and the confirmation belongs to the request's card ([`confirm`]).
        from_agent: bool,
    },
    /// A registered host whose failed or unfinished setup the user runs again from its row: the title names it as its
    /// row does, and the tile is its own mark. A refusal shows under its row ([`rerun`]) and, while Hosts is closed, warns its rail
    /// avatar ([`super::status::failed`]), which is what `host`, its registry id, is for.
    Registered {
        host: i64,
        name: HostText,
        icon: HostIcon,
        color: HostColor,
        /// A billed rerun uses the creation question, including when it can reuse a recorded machine.
        /// Ordinary SSH setup has no creation offer.
        creates: Option<Creation>,
    },
    /// A Tensorlake sandbox Add host is creating ([`confirm`]'s sandbox question): what Back and a refusal reopen Add
    /// host with.
    Environment(Environment),
}

impl Target {
    /// Add has already closed. Cancel drops the fields that Back or a
    /// refused setup could restore. A rerun has no draft to lose.
    fn cancel(&self, help: &'static str) -> Answer {
        let cancel = Answer::new("Cancel", HoverHelp::tooltip(help), Tier::Neutral);
        match self {
            Target::New { .. } | Target::Environment(_) => cancel.discard(),
            Target::Registered { .. } => cancel,
        }
    }

    /// [`Target::New`]'s `from_agent`: whether the add began as an agent's request. A registered host's rerun and a
    /// sandbox never do, since only the user starts them.
    fn is_from_agent(&self) -> bool {
        match self {
            Target::New { from_agent, .. } => *from_agent,
            Target::Registered { .. } | Target::Environment(_) => false,
        }
    }

    /// What the target's question is about, whose removal closes the question (R-2805S): a registered host's entry.
    /// Without it, an answer after the host was removed elsewhere would be refused under a row that no longer exists,
    /// so the user would see nothing. A host or sandbox being added has no entry yet, so nothing can take it away.
    fn subject(&self, cx: &App) -> Option<Subject> {
        let Target::Registered { host, .. } = self else {
            return None;
        };
        let (store, key) = (session::current_store(cx)?, HostView::key(*host));
        Some(Subject::when(store, move |store, _| {
            super::settings::gone(store, &key)
        }))
    }
}

/// A Tensorlake sandbox's creation, as its confirmation shows it and Back or a refusal reopens Add host with it.
#[derive(Clone)]
pub(crate) struct Environment {
    /// The control that opened Add host, which gets focus back.
    pub(crate) opener: FocusHandle,
    /// The host's name and the recipe's name, as Continue sent them.
    pub(crate) name: String,
    pub(crate) recipe: String,
    /// A reopened form must retain the skip decision from its first account read.
    pub(crate) skip_at_open: bool,
    /// What this particular Add may bill for, even if the catalog changes.
    pub(crate) creation: Creation,
}

/// The header and billing callout come from the same offer, even after a catalog refresh.
/// The step list alone can't tell us what may be billed if a snapshot expires.
#[derive(Clone)]
pub(crate) struct Creation {
    pub(crate) ui: StandaloneUi,
    pub(crate) summary: CreationSummary,
}

impl Environment {
    /// Add host's seed for this sandbox, with `problem` in its error line.
    fn seed(&self, problem: Option<HostSentence>) -> add::EnvironmentSeed {
        add::EnvironmentSeed {
            name: self.name.clone(),
            recipe: self.recipe.clone(),
            ui: self.creation.ui,
            skip_at_open: self.skip_at_open,
            problem,
        }
    }
}

/// Whether a probe that needs setup asks first: the shared "Set up new hosts without asking" preference is off or the
/// helm stored no choice.
pub(crate) fn asks_first(cx: &App) -> bool {
    let skips = session::current_store(cx).is_some_and(|store| {
        store
            .read(cx)
            .collections()
            .get::<Preferences>(PREFERENCES_KEY)
            .and_then(|preferences| preferences.skip_host_setup_confirmation)
            == Some(true)
    });
    !skips
}

/// Ask the setup confirmation for `offer` over everything else in `window`, unless the user moved on since its mark: a
/// Tensorlake sandbox's creation confirmation for [`Target::Environment`] and for a sandbox's rerun ([`confirm_creation`]),
/// the setup confirmation otherwise.
pub(crate) fn confirm(offer: Offer, window: &mut Window, cx: &mut App) {
    let mark = offer.mark;
    let from_agent = offer.target.is_from_agent();
    let subject = offer.target.subject(cx);
    let (name, (icon, color)) = match &offer.target {
        Target::Environment(sandbox) => {
            confirm_creation(
                HostText::from_host(sandbox.name.as_str()),
                sandbox.creation.clone(),
                (sandbox.creation.ui.icon(), HostColor::Default),
                offer,
                window,
                cx,
            );
            return;
        }
        Target::Registered {
            name,
            icon,
            color,
            creates: Some(creation),
            ..
        } => {
            confirm_creation(
                name.clone(),
                creation.clone(),
                (*icon, *color),
                offer,
                window,
                cx,
            );
            return;
        }
        Target::New { destination, .. } => (
            HostText::from_host(destination.as_str()),
            (HostIcon::Cloud, HostColor::Default),
        ),
        Target::Registered {
            name,
            icon,
            color,
            creates: None,
            ..
        } => (name.clone(), (*icon, *color)),
    };
    let title = HostSentence::new("setup-title")
        .text("Set up host · ")
        .host(&name);
    let set_up = Answer::new(
        "Set up",
        HoverHelp::tooltip("Run the setup steps shown above"),
        Tier::Primary,
    );
    let cancel = offer.target.cancel("Cancel: change nothing on this host");
    let question = Question::new(title, set_up, offer)
        .summary("Farhelm is not running there yet")
        .cancel_answer(cancel)
        .alternative(
            Answer::new(
                "Set up, don't ask again",
                HoverHelp::tooltip(
                    "Set up this host, and set up new hosts from now on without asking",
                ),
                Tier::PrimaryOutline,
            ),
            |offer, window, cx| {
                let offer = Offer {
                    mark: Mark::take(cx),
                    ..offer
                };
                // A setup refused before it is sent (a launch in flight) leaves the preference off, so the question
                // is asked again, as the old app, which held both back, did. Checked first, so that the preference
                // save, when it goes, goes ahead of the setup as it always has.
                if !super::launch_in_flight(cx) {
                    stop_asking(cx);
                }
                submit(offer, window.window_handle(), cx);
            },
        )
        .body(|offer: &Offer, _, cx| {
            let body = PlanBody::new(&offer.confirmation, &offer.steps);
            cx.new(|_| body)
        })
        .tile(move |_, cx| host_mark(icon, color, px(24.), theme::palette(cx)))
        .note(UNDO_NOTE)
        .width(px(WIDTH))
        .starts_on_cancel()
        // R-K8WN2: the dialogs that share the host and Settings installer keep focus on the
        // control in use when their empty space is clicked.
        .keeps_focus_on_empty_click();
    let asked = prompt::ask(
        question,
        subject,
        &mark,
        |offer, window, cx| {
            let offer = Offer {
                mark: Mark::take(cx),
                ..offer
            };
            submit(offer, window.window_handle(), cx);
        },
        window,
        cx,
    );
    // An agent's confirmation opens in the place of its Add host, which belongs to the request's card, so it does too
    // (`layers::opened_from_approval_card`). Even though Add host refuses to open over a dialog, the page may
    // still hold an inline question. Keep the safe return through setup and any reopened Add host (R-EN4P4).
    if from_agent && let Some(asked) = asked {
        layers::opened_from_approval_card(asked, window, cx);
    }
}

/// Add has closed by the time this centered prompt opens. Only Add can go
/// Back. A rerun takes its title from the existing row and its billing and
/// deletion rules from the helm's offer, including for a session-owned host.
fn confirm_creation(
    name: HostText,
    Creation { ui, summary }: Creation,
    (icon, color): (HostIcon, HostColor),
    offer: Offer,
    window: &mut Window,
    cx: &mut App,
) {
    let mark = offer.mark;
    let subject = offer.target.subject(cx);
    let back = matches!(offer.target, Target::Environment(_));
    let title = HostSentence::new("sandbox-title")
        .text(ui.create_title())
        .host(&name);
    let create = Answer::new(
        ui.create_label(),
        HoverHelp::tooltip(ui.create_help()),
        Tier::Primary,
    );
    let cancel = offer.target.cancel(ui.cancel_help());
    let question = Question::new(title, create, offer)
        .summary(summary.size.clone())
        .cancel_answer(cancel);
    let question = if back {
        question.alternative(
            Answer::new("Back", HoverHelp::tooltip(ui.back_help()), Tier::Neutral),
            |offer, window, cx| {
                // Back gives up the plan: Add host returns with the name and recipe, and Continue asks again.
                let Target::Environment(sandbox) = &offer.target else {
                    return;
                };
                let mark = Mark::take(cx);
                add::reopen_environment(&sandbox.opener, &mark, sandbox.seed(None), window, cx);
            },
        )
    } else {
        question
    };
    let question = question
        .body(move |offer: &Offer, _, cx| {
            let plan = PlanBody::new(&offer.confirmation, &offer.steps);
            let plan = cx.new(|_| plan);
            cx.new(|_| CreationPlanBody {
                plan,
                name,
                summary,
            })
        })
        .tile(move |_, cx| host_mark(icon, color, px(24.), theme::palette(cx)))
        .width(px(WIDTH))
        .starts_on_cancel()
        // As the setup confirmation: the host dialogs keep focus on the control in use on an empty-space click.
        .keeps_focus_on_empty_click();
    prompt::ask(
        question,
        subject,
        &mark,
        |offer, window, cx| {
            let offer = Offer {
                mark: Mark::take(cx),
                ..offer
            };
            submit_plan(
                offer,
                Some(SetupConsent::Answered),
                window.window_handle(),
                cx,
            );
        },
        window,
        cx,
    );
}

/// `.tensorlake-billing`'s line height: 1.6 at its 13 pixels.
const BILLING_LINE: f32 = 20.8;

/// The numbered plan and the single billing callout share one frozen offer.
/// Copy plan still copies the helm's original text, including its disclosures.
struct CreationPlanBody {
    name: HostText,
    summary: CreationSummary,
    plan: Entity<PlanBody>,
}

impl Render for CreationPlanBody {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        // Full-width paragraphs wrap even in a narrow window. A pricing link
        // in the same flex row would force the warning to its unwrapped width.
        let summary = &self.summary;
        let url = summary.link_url;
        let pricing = Button::new(
            "sandbox-pricing",
            summary.link_label,
            HoverHelp::tooltip(summary.link_help),
            Role::Link,
        )
        .tier(Tier::Link)
        .on_click(move |_, _, cx| cx.open_url(url));
        let billing = div()
            .debug_selector(|| "sandbox-billing".to_owned())
            .flex()
            .flex_col()
            .py(px(12.))
            .px(px(14.))
            .bg(theme::color(palette.warn_bg_dim))
            .border_l(px(3.))
            .border_color(theme::color(palette.warn))
            .rounded(metrics::RADIUS_SM)
            .text_size(metrics::TEXT_MD)
            .line_height(px(BILLING_LINE))
            .text_color(theme::color(palette.fg_0))
            .gap(px(4.))
            .child(
                HostSentence::new("sandbox-recipe")
                    .text("Recipe: ")
                    .host(&HostText::from_host(summary.recipe.as_str())),
            )
            .child(div().w_full().min_w_0().child(gpui::text!(
                id = "sandbox-creation-scope",
                summary.work.clone()
            )))
            .child(div().w_full().min_w_0().child(gpui::text!(
                id = "sandbox-usage-note",
                summary.consequence.clone()
            )))
            .child(div().flex().child(pricing));
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            // The title may be cut short. The full name must stay reachable.
            .child(
                HostSentence::new("setup-name")
                    .text("Host: ")
                    .host(&self.name),
            )
            .child(self.plan.clone())
            .child(billing)
    }
}

/// `POST /api/hosts/provision` naming the plan by `probe_id`: the helm consumes the plan it kept under that id, once,
/// and refuses any other.
fn provision_command(probe_id: &str, consent: Option<SetupConsent>) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Setup,
        Method::Post,
        ApiPath::api(&["hosts", "provision"])?,
        Some(json!(AddRequest {
            probe_id: probe_id.to_owned(),
            consent
        })),
        "POST /api/hosts/provision",
    ))
}

/// Ordinary SSH setup carries no billed creation answer, including setup requested by an agent.
pub(crate) fn submit(offer: Offer, window: AnyWindowHandle, cx: &mut App) {
    submit_plan(offer, None, window, cx);
}

/// A skipped submission must say so. Only pressing Create on the frozen offer sends an answer.
/// Keep the skip decision on the request for admission (R-2BNDN).
///
/// Submit `offer` under its key, as the operation store's work, so it goes on whatever view is open. An accepted
/// submission needs nothing more here: the run shows in the pushed host progress. A new host's refusal reopens Add host
/// through [`Offer::mark`], or shows on the Hosts panel's line if the user moved on since, with a window notice while
/// Hosts is closed; a registered host's shows under its row, where the operation store keeps it (the module docs).
/// Sends nothing while a session launch is in flight ([`refuse_during_launch`]).
pub(super) fn submit_plan(
    offer: Offer,
    consent: Option<SetupConsent>,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    let Some(operations) = session::current_operations(cx) else {
        return;
    };
    if super::launch_in_flight(cx) {
        refuse_during_launch(offer, window, cx);
        return;
    }
    let command = match provision_command(&offer.probe_id, consent) {
        Ok(command) => command,
        Err(error) => {
            tracing::debug!(?error, "host setup not built");
            return;
        }
    };
    let key = offer.key.clone();
    let new = match offer.target {
        Target::New { .. } | Target::Environment(_) => true,
        Target::Registered { .. } => false,
    };
    let adding_ssh_host = matches!(offer.target, Target::New { .. });
    let started = operations.update(cx, |operations, cx| {
        operations.start(&key, command, cx, move |settled, cx| {
            setup_sign_in::accepted(&settled.outcome, adding_ssh_host, offer.mark, window, cx);
            // A registered host's refusal is the store's record under the host's key, which its row shows; it also
            // warns the host's rail avatar while Hosts is closed, as any failed setup does.
            // A new host's falls back to the panel's line, which reads the same record under the add's key, which
            // nothing else starts work on.
            if let Outcome::Refused(refusal) = &settled.outcome
                && !reopen_new(
                    &offer,
                    super::diagnostic_lines(add::error_line(), refusal.words.raw()),
                    window,
                    cx,
                )
            {
                match &offer.target {
                    Target::New { .. } | Target::Environment(_) => {
                        show(cx, |lines| lines.setup = Some(offer.key.clone()));
                        super::status::announce(About::NewHost, cx);
                    }
                    Target::Registered { host, .. } => {
                        super::status::failed(*host, super::status::Action::Setup, cx);
                    }
                }
            }
        })
    });
    match started {
        // A refusal still shown from an earlier add belongs to that add; a new one replaces it, and a rerun leaves it.
        // A setup that was not started is over once one is.
        Ok(()) => {
            show(cx, |lines| {
                lines.not_started = None;
                if new {
                    lines.setup = None;
                }
            });
        }
        Err(not_started) => tracing::debug!(?not_started, "host setup not sent"),
    }
}

/// A new host's refused submission, `problem` its line in Add host: reopen Add host with what was sent (an SSH host's
/// destination and alias, a sandbox's name and recipe) and `problem` in its error line, if the user has not moved on since [`Offer::mark`]. Whether it reopened; never
/// for a registered host, whose refusals show elsewhere, nor once the user moved on or the window went inert, when the
/// caller shows the refusal on the Hosts panel's line instead.
fn reopen_new(offer: &Offer, problem: HostSentence, window: AnyWindowHandle, cx: &mut App) -> bool {
    if focus::has_moved_on(&offer.mark, cx) {
        return false;
    }
    match &offer.target {
        Target::New {
            destination,
            alias,
            tailscale,
            opener,
            from_agent,
        } => window
            .update(cx, |_, window, cx| {
                let seed = add::Seed {
                    destination: destination.clone(),
                    alias: alias.clone(),
                    tailscale: *tailscale,
                    problem,
                    from_agent: *from_agent,
                };
                add::reopen(opener, &offer.mark, Some(seed), window, cx).is_some()
            })
            .unwrap_or(false),
        // A sandbox's Add host reopens on the Tensorlake sandbox kind, with its name and recipe.
        Target::Environment(sandbox) => window
            .update(cx, |_, window, cx| {
                let seed = sandbox.seed(Some(problem));
                add::reopen_environment(&sandbox.opener, &offer.mark, seed, window, cx).is_some()
            })
            .unwrap_or(false),
        Target::Registered { .. } => false,
    }
}

/// Refuse `offer`'s submission because a session launch is in flight ([`super::launch_in_flight`]), sending nothing:
/// the plan stays unused, and the user can probe again once the launch is over. A new host's refusal reads "Add host:
/// not started, …", the words Add itself shows for the same refusal and the prefix the panel gives a helm refusal of a
/// new host's setup: in Add host reopened, or, if the user moved on, on the Hosts panel's line, with a window notice
/// while Hosts is closed. A registered host's refusal is on the panel's line, "Set up <host>: not started, …", naming
/// the host as Remove's line does ([`launch_refused`]).
///
/// Add host reopens on a later turn of the app, not now: a submission from the confirmation's answer runs while the
/// window is being updated, where updating it again would fail. Add host's own close of the dialog, on the path
/// without asking, is queued before this, so the reopened dialog is not closed with it.
fn refuse_during_launch(offer: Offer, window: AnyWindowHandle, cx: &mut App) {
    let Some(store) = super::current_operations_id(cx) else {
        return;
    };
    let (about, line) = match &offer.target {
        Target::New { .. } | Target::Environment(_) => {
            (About::NewHost, not_started_line().text("Add host"))
        }
        Target::Registered { host, name, .. } => (
            About::Host(*host),
            not_started_line().text("Set up ").host(name),
        ),
    };
    cx.defer(move |cx| {
        // Both reopening and the fallback belong to the session that refused this press.
        if super::current_operations_id(cx) != Some(store) {
            return;
        }
        let problem = add::error_line().text(format!("Add host: {}", super::LAUNCH_IN_FLIGHT));
        if !reopen_new(&offer, problem, window, cx) {
            launch_refused(about, line, cx);
        }
    });
}

/// Show `line` on the Hosts panel's line, saying the host menu's `action` on `host` was not started because a session
/// launch is in flight, in place of any earlier such line. It shows until that same action starts on any host
/// ([`forget_remedy_not_started`]), the other remedy is refused in its place, Add host opens or the UI session resets.
/// While Hosts is closed a window notice leads to it ([`super::status::announce`]).
pub(super) fn remedy_not_started(
    action: super::remedies::Action,
    host: i64,
    line: HostSentence,
    cx: &mut App,
) {
    let Some(store) = super::current_operations_id(cx) else {
        return;
    };
    show(cx, |lines| {
        lines.remedy_not_started = Some((store, action, host, line))
    });
    super::status::announce(About::Host(host), cx);
}

/// The host menu's `action` started, on any host: a line saying an `action` was not started is over, and one about the
/// other remedy stays.
pub(super) fn forget_remedy_not_started(action: super::remedies::Action, cx: &mut App) {
    show(cx, |lines| {
        if lines
            .remedy_not_started
            .as_ref()
            .is_some_and(|(_, shown, _, _)| *shown == action)
        {
            lines.remedy_not_started = None;
        }
    });
}

/// Clear the Hosts panel's line about work the app didn't start ([`not_started`]): work of the kind it was about
/// has started since.
pub(super) fn forget_not_started(cx: &mut App) {
    show(cx, |lines| lines.not_started = None);
}

/// The Hosts panel's line for a setup or a setup's rerun not started during a launch, empty: what [`launch_refused`]
/// shows. Update's line has its own id (`super::update`).
fn not_started_line() -> HostSentence {
    HostSentence::new("hosts-setup-not-started")
}

/// A changed address or an Uninstall refusal lasts until the next setup, rerun, Update or Uninstall
/// starts, another line replaces it, Add host opens or the UI session resets. The app refused
/// before sending anything to the helm, so there's no operation record to show on the row.
pub(super) fn not_started(about: About, line: HostSentence, cx: &mut App) {
    if let Some(line) = RefusalLine::new(about, line, false, cx) {
        show(cx, |lines| lines.not_started = Some(line));
    }
}

/// Setup and Update replace each other's line. Keep the action separate from the reason
/// so it can still identify the refused command once a launch no longer blocks it.
/// At that point a line already shown or dismissed goes away. Otherwise it stays
/// in past tense until the user dismisses its notice or leaves the next Hosts visit.
pub(super) fn launch_refused(about: About, action: HostSentence, cx: &mut App) {
    if let Some(line) = RefusalLine::new(about, action, true, cx) {
        show(cx, |lines| lines.not_started = Some(line));
    }
}

/// A launch ending has no bearing on the separate Retry and Adopt line.
pub(super) fn update_line(event: LineEvent, cx: &mut App) {
    if let Some(line) = cx
        .try_global::<PanelLines>()
        .and_then(|lines| lines.not_started.as_ref())
        && let Some(change) = line.change(event, cx)
    {
        show(cx, |lines| change(&mut lines.not_started));
    }
}

/// `POST /api/hosts/probe` for a registered host's setup rerun. SSH pins the entry and destination shown at the
/// click across sign-in and replay. Environment recovery uses the host's recorded binding.
pub(crate) fn rerun_command(host: &HostView, how: SetupRerun) -> Result<Command, PathError> {
    let body = match how {
        SetupRerun::Ssh => json!({
            "target": { "kind": "ssh-host", "host": host.id, "destination": host.destination },
            "remote_farhelm": host.remote_farhelm,
            "remote_state_dir": host.remote_state_dir,
        }),
        SetupRerun::Environment(ui) => ui.rerun_body(host.id),
    };
    Ok(Command::new(
        Work::Probe,
        Method::Post,
        ApiPath::api(&["hosts", "probe"])?,
        Some(body),
        "POST /api/hosts/probe",
    ))
}

/// Run `host`'s failed or unfinished setup again, the host menu's Re-run, with `mark` the [`Mark`] taken in its click
/// handler: probe the host under its own key as its kind says ([`HostKind::setup_rerun`]), and go on from the plan as
/// the module docs say. SSH asks if the choice in the pressed frame requires it or the user restores confirmation while
/// the probe is out. Tensorlake uses its own creation question ("Create Tensorlake sandbox · <name>", with no Back) and
/// requires an acknowledged skip preference both before the probe and when the plan arrives
/// ([`StandaloneUi::read_skip`]). Its first read goes out alone, with the host held as if the probe were out, and the
/// probe follows its answer. That read waits for the saves sent before it, and the probe itself waits for nothing, so
/// this is what makes the probe use a key or setting whose save was still out at the press. Sends nothing for a kind
/// with no rerun, an SSH host with no destination, or while work on the host is out. While a session launch is in
/// flight ([`super::launch_in_flight`]) it sends nothing either, and says so on the Hosts panel's line: "Re-run <host>:
/// not started, …" ([`launch_refused`]).
pub(crate) fn rerun(
    host: &HostView,
    asks_before_setup: bool,
    mark: Mark,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(how) = HostKind::of(host).setup_rerun() else {
        return;
    };
    if how == SetupRerun::Ssh && host.destination.is_none() {
        return;
    }
    super::status::command_chosen(host.id, cx);
    if super::launch_in_flight(cx) {
        let line = not_started_line().text("Re-run ").host(&display_name(host));
        launch_refused(About::Host(host.id), line, cx);
        return;
    }
    let command = match rerun_command(host, how) {
        Ok(command) => command,
        Err(error) => {
            tracing::debug!(?error, "setup rerun probe not built");
            return;
        }
    };
    let key = OpKey::host(&HostView::key(host.id));
    let (name, icon, color) = (display_name(host), host.icon, host.color);
    let handle = window.window_handle();
    let probed = key.clone();
    let id = host.id;
    let held = key.clone();
    // `skips_before` is the first account read's answer, always `false` for SSH, which has none.
    let probe = move |skips_before: bool, cx: &mut App| {
        let started = setup_sign_in::plan(
            key,
            command,
            mark,
            handle,
            cx,
            None,
            move |result, mark, cx| {
                let settled = match result {
                    Ok(settled) => settled,
                    Err(reason) => {
                        super::status::failed(id, super::status::Action::Setup, cx);
                        note_rerun(&probed, reason, cx);
                        return;
                    }
                };
                let target = |creates| Target::Registered {
                    host: id,
                    name: name.clone(),
                    icon,
                    color,
                    creates,
                };
                let offer = |probe_id, confirmation, steps, creates| Offer {
                    key: probed.clone(),
                    probe_id,
                    confirmation,
                    steps,
                    target: target(creates),
                    mark,
                };
                let plan = match how {
                    SetupRerun::Ssh => match add::read_reply(&settled.outcome) {
                        // The pushed hosts and host progress already show what the helm did.
                        Reply::Added { .. } => return,
                        Reply::Show(problem) => Err(problem),
                        Reply::TakeOver { owner, .. } => Err(add::ownership_problem(&owner)),
                        Reply::Setup {
                            probe_id,
                            confirmation,
                            steps,
                        } => Ok((
                            offer(probe_id, confirmation, steps, None),
                            asks_before_setup || asks_first(cx),
                        )),
                    },
                    SetupRerun::Environment(ui) => match ui.read_plan(&settled.outcome) {
                        Ok(plan) => {
                            let creates = Some(plan.creation);
                            let offer =
                                offer(plan.probe_id, plan.confirmation, plan.steps, creates);
                            ui.read_skip(cx, move |skips_now, cx| {
                                settle_creation_rerun(
                                    id,
                                    offer,
                                    skips_before && plan.skip_authorized && skips_now,
                                    handle,
                                    cx,
                                );
                            });
                            return;
                        }
                        Err(problem) => Err(problem),
                    },
                };
                let problem = match plan {
                    // A refusal or a manual setup is a failed attempt, which warns the rail while Hosts is closed; a
                    // plan that arrived after the user moved on is not, since nothing was refused and nothing ran.
                    Err(problem) => {
                        super::status::failed(id, super::status::Action::Setup, cx);
                        problem.text()
                    }
                    Ok((offer, false)) => {
                        submit(offer, handle, cx);
                        return;
                    }
                    Ok((offer, true)) => {
                        if !ask(offer, handle, cx) {
                            rerun_moved_on(id, &probed, cx);
                        }
                        return;
                    }
                };
                note_rerun(&probed, problem, cx);
            },
        );
        match started {
            Ok(()) => show(cx, |lines| lines.not_started = None),
            Err(not_started) => tracing::debug!(?not_started, "setup rerun probe not sent"),
        }
    };
    match how {
        SetupRerun::Ssh => probe(false, cx),
        SetupRerun::Environment(ui) => {
            let Some(operations) = session::current_operations(cx) else {
                return;
            };
            if let Err(not_held) =
                operations.update(cx, |operations, cx| operations.hold(&held, Work::Probe, cx))
            {
                tracing::debug!(?not_held, "setup rerun not started");
                return;
            }
            // A line about a Re-run not started belongs to that press; this one goes ahead.
            show(cx, |lines| lines.not_started = None);
            ui.read_skip(cx, move |skips, cx| {
                operations.update(cx, |operations, cx| operations.release(&held, cx));
                probe(skips, cx);
            });
        }
    }
}

/// Ask `offer`'s question in `window` unless the user has moved on since its mark. Whether it opened.
fn ask(offer: Offer, window: AnyWindowHandle, cx: &mut App) -> bool {
    !focus::has_moved_on(&offer.mark, cx)
        && window
            .update(cx, |_, window, cx| confirm(offer, window, cx))
            .is_ok()
}

/// Say why a rerun led nowhere under the host's row, where a refusal of its probe already shows: the operation store's
/// record under the host's key, `probed`.
fn note_rerun(probed: &OpKey, problem: HostText, cx: &mut App) {
    if let Some(operations) = session::current_operations(cx) {
        operations.update(cx, |operations, cx| {
            operations.note(probed, Work::Probe, problem, cx)
        });
    }
}

/// Say that the plan a Re-run of `host` asked for is ready, since the user moved on before its question could open:
/// under the host's row (`probed` is the host's key), and in a window notice while Hosts is closed. Nothing failed, so
/// the host's avatar shows no warning for it.
fn rerun_moved_on(host: i64, probed: &OpKey, cx: &mut App) {
    note_rerun(probed, HostText::from_host(RERUN_MOVED_ON), cx);
    super::status::announce(About::Host(host), cx);
}

/// The creation question still belongs to the Re-run press on `host`. If the user has moved on, [`rerun_moved_on`]
/// tells them to choose Re-run again.
fn settle_creation_rerun(
    host: i64,
    offer: Offer,
    skips: bool,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    if skips {
        submit_plan(offer, Some(SetupConsent::Skipped), window, cx);
        return;
    }
    let probed = offer.key.clone();
    if !ask(offer, window, cx) {
        rerun_moved_on(host, &probed, cx);
    }
}

/// Turn on "Set up new hosts without asking" for the permanent answer: only its field of the preference row, under the
/// row's key, as Settings' switch saves it. Not retried; a refusal shows on the Hosts panel's line, and in a window
/// notice while Hosts is closed (the module docs). While another preference save is in flight (from Settings, the
/// templates dialog or a tunnel consent) the store refuses this one, which sends nothing and says so in the same places,
/// so the user is not asked again later with no word why.
fn stop_asking(cx: &mut App) {
    use super::PermanentAnswer;

    super::save_permanent_answer(
        super::HostQuestion::Setup,
        |answer, cx| {
            let words = match answer {
                PermanentAnswer::Admitted => None,
                PermanentAnswer::Busy => Some(HostText::from_host(Refused::WORDS)),
                PermanentAnswer::Refused(words) => Some(words),
            };
            let store = super::current_operations_id(cx);
            show(cx, |lines| lines.stop_asking = store.zip(words));
        },
        cx,
    );
}

/// What the Hosts panel's line shows: a setup refused after the user moved on from it, by its host-add key (the words
/// are the operation store's record under that key, so a reset, which empties the store, takes them away), and a
/// refused permanent answer's words, copied, because Settings' saves share the preference row's key and its record
/// would show their refusals too, and a setup, rerun or Update the app didn't start. A launch can release a line
/// earlier ([`launch_refused`]). Otherwise each stays until Add host
/// opens again or later work replaces or clears it: the next setup clears a refused one, the next permanent answer a
/// refused one, and [`not_started`] and [`remedy_not_started`] say what clears theirs. The panel redraws when it changes
/// ([`observe_panel_lines`]), and the window notices that lead to them go with them ([`show`]). All hosts share these
/// lines, so each keeps what it is about, for its notice.
///
/// The copied words carry the entity id of the operation store they came from, and show only while that is the current
/// store: a reset drops everything that came from the helm (R-XC6EG), and a new
/// store has a new id.
#[derive(Default)]
struct PanelLines {
    setup: Option<OpKey>,
    stop_asking: Option<(EntityId, HostText)>,
    /// A setup, rerun, Update or Uninstall the app did not start ([`not_started`]), with the id of the store current
    /// then and what it was about.
    not_started: Option<RefusalLine>,
    /// The latest host menu remedy (Retry or Adopt) not started because a session launch was in flight, with the
    /// store's id, the remedy it names and its host's id: a slot of its own, so other host work starting leaves it
    /// standing. It ends when that remedy starts on any host, when the other remedy is refused in its place, when Add
    /// host opens, or on a reset ([`remedy_not_started`]).
    remedy_not_started: Option<(EntityId, super::remedies::Action, i64, HostSentence)>,
}

impl Global for PanelLines {}

/// Change the panel's lines with `change`, the only way they change, so that no window notice outlives the line it leads
/// to ([`super::status::settle_notices`]).
fn show(cx: &mut App, change: impl FnOnce(&mut PanelLines)) {
    change(cx.default_global::<PanelLines>());
    super::status::settle_notices(cx);
}

/// Redraw the Hosts panel whenever its lines change, for as long as it keeps the subscription: the global notifies no
/// view by itself.
pub(crate) fn observe_panel_lines(cx: &mut Context<super::HostsPanel>) -> Subscription {
    cx.observe_global::<PanelLines>(|_, cx| cx.notify())
}

/// Add host opened: what the panel's line said belongs to an earlier add, as the old panel's error did, so it goes, and
/// with it the notice that led there.
pub(crate) fn forget_panel_lines(cx: &mut App) {
    show(cx, |lines| {
        lines.setup = None;
        lines.stop_asking = None;
        lines.not_started = None;
        lines.remedy_not_started = None;
    });
}

/// The Hosts panel's line, as sentences under their own ids: a setup refused after the user moved on from it, a setup,
/// rerun or Update the app didn't start, a Retry or Adopt not started during a launch, and a refused permanent
/// answer, while it was refused by the current UI session's helm and the preference it tried to turn on is still off
/// (once on, the refusal no longer matters). Each of the last three only while it came from the current UI session's
/// store. Empty when there is none.
pub(crate) fn panel_lines(cx: &App) -> Vec<HostSentence> {
    let Some(lines) = cx.try_global::<PanelLines>() else {
        return Vec::new();
    };
    let setup = setup_refusal(lines, cx).map(|words| {
        super::diagnostic_lines(
            HostSentence::new("hosts-add-error").text("Add host: "),
            words.raw(),
        )
    });
    let current = super::current_operations_id(cx);
    let stop_asking = lines
        .stop_asking
        .as_ref()
        .filter(|(store, _)| Some(*store) == current && asks_first(cx))
        .map(|(_, reason)| {
            HostSentence::new("hosts-stop-asking-error")
                .text("Set up new hosts without asking: ")
                .host(reason)
        });
    let not_started = lines
        .not_started
        .as_ref()
        .filter(|line| line.current(cx))
        .map(RefusalLine::sentence);
    let remedy_not_started = lines
        .remedy_not_started
        .as_ref()
        .filter(|(store, _, _, _)| Some(*store) == current)
        .map(|(_, _, _, line)| line.clone());
    setup
        .into_iter()
        .chain(not_started)
        .chain(remedy_not_started)
        .chain(stop_asking)
        .collect()
}

/// The helm's words for the refused setup of a new host that `lines` holds, while the operation store still has them.
fn setup_refusal(lines: &PanelLines, cx: &App) -> Option<HostText> {
    let operations = session::current_operations(cx)?;
    let failure = operations.read(cx).failure(lines.setup.as_ref()?)?;
    (failure.work == Work::Setup).then(|| failure.message.clone())
}

/// Whether one of the panel's lines says that work on `about` didn't start: what a window notice leads to
/// ([`super::status::settle_notices`]). It judges the lines as [`panel_lines`] does, so a notice never leads to a line
/// the panel doesn't draw. The refused permanent answer isn't one of them: it has a notice of its own.
pub(super) fn has_line(about: About, cx: &App) -> bool {
    let Some(lines) = cx.try_global::<PanelLines>() else {
        return false;
    };
    let current = super::current_operations_id(cx);
    let not_started = lines
        .not_started
        .as_ref()
        .is_some_and(|line| line.current(cx) && line.about == about);
    let remedy = lines
        .remedy_not_started
        .as_ref()
        .is_some_and(|(store, _, host, _)| Some(*store) == current && About::Host(*host) == about);
    not_started || remedy || (about == About::NewHost && setup_refusal(lines, cx).is_some())
}

// ---- The plan -------------------------------------------------------------------------------------------------------

/// One step of the plan, as host text.
struct Step {
    /// The helm's id for the action, which the ids of the step's words and paths are made of.
    id: String,
    name: HostText,
    /// Each path's short spelling, shown, and its full one, the chip's hover.
    paths: Vec<(HostText, HostText)>,
    explanation: Option<HostText>,
}

/// A host confirmation's body: the helm's numbered plan, copied out of the question's frozen value when it opens, so it
/// shows that plan for as long as it is open (`Question::body`). The setup confirmation and the uninstall confirmation
/// ([`super::uninstall`]) both draw it, as the old app's two dialogs shared `PlanStepList`, so the two plans cannot
/// drift apart in how they show the helm's promises.
pub(super) struct PlanBody {
    lead: HostText,
    /// What confirming costs beyond the steps (`PlanSteps::warning`), in the helm's words: for an uninstall, that
    /// sessions on the host couldn't be checked and any still running will end. Drawn before the steps, since someone
    /// deciding must meet it before the plan's length pushes it out of view.
    warning: Option<HostText>,
    steps: Vec<Step>,
    /// What an uninstall keeps (`PlanSteps::kept`): the paths no step touches (R-D9RM5), in the helm's words. A
    /// setup's plan keeps nothing.
    kept: Option<HostText>,
    /// The helm's plan text, which Copy plan copies exactly, trailing newline included.
    confirmation: SharedString,
}

impl PlanBody {
    /// The body for the helm's plan `steps`, whose plan text `confirmation` is what Copy plan copies.
    pub(super) fn new(confirmation: &str, steps: &PlanSteps) -> Self {
        let text = |value: &str| HostText::from_host(value);
        PlanBody {
            lead: text(&steps.lead),
            warning: steps.warning.as_deref().map(text),
            kept: steps.kept.as_deref().map(text),
            steps: steps
                .steps
                .iter()
                .map(|step| Step {
                    id: step.id.clone(),
                    name: text(&step.name),
                    paths: step
                        .paths
                        .iter()
                        .map(|path| (text(&path.short), text(&path.full)))
                        .collect(),
                    explanation: step.explanation.as_deref().map(text),
                })
                .collect(),
            confirmation: SharedString::from(confirmation.to_owned()),
        }
    }
}

impl Render for PlanBody {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let confirmation = self.confirmation.clone();
        // `.provisioning-plan-heading`: the lead, and Copy plan at its right.
        let heading = div()
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(px(12.))
            .mb(px(14.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(prose("setup-plan-lead", &self.lead)),
            )
            .child(
                copy_button(
                    "setup-copy-plan",
                    "Copy plan",
                    HoverHelp::tooltip("Copy the complete host plan"),
                    confirmation,
                )
                .compact(),
            );
        let count = self.steps.len();
        let steps: Vec<AnyElement> = self
            .steps
            .iter()
            .enumerate()
            .map(|(index, step)| self.step(index, step, index + 1 == count, window, cx))
            .collect();
        div()
            .id("setup-plan")
            .flex()
            .flex_col()
            .mt(px(2.))
            .mb(px(6.))
            .py(px(7.))
            .px(px(9.))
            .bg(theme::color(palette.well))
            .border_1()
            .border_color(theme::color(palette.border_dim))
            .rounded(metrics::RADIUS_SM)
            .text_size(metrics::TEXT_SM)
            .line_height(px(PLAN_LINE))
            .text_color(theme::color(palette.fg_0))
            .child(heading)
            .children(
                self.warning.as_ref().map(|warning| {
                    note("plan-warning", "plan-warning-text", warning, cx).mb(px(14.))
                }),
            )
            .children(steps)
            // `.provisioning-plan-kept`: what an uninstall keeps, apart from the steps because no step touches it.
            .children(
                self.kept
                    .as_ref()
                    .map(|kept| note("plan-kept", "plan-kept-text", kept, cx).mt(px(14.))),
            )
    }
}

/// Words of the plan that the user reads for their meaning, as a sentence that a screen reader can read (R-R6TZG).
fn prose(id: impl Into<SharedString>, words: &HostText) -> HostSentence {
    HostSentence::new(id.into()).host(words)
}

/// A note of the plan that is no step of it, on an amber wash with an amber edge: the old `.provisioning-plan-kept`,
/// whose wash was `--warn` at 10%; the palette's nearest is the warning chip's 12%. The note carries the words as its
/// accessible name and its sentence doesn't repeat them, so a screen reader reads them once.
fn note(id: &'static str, text_id: &'static str, words: &HostText, cx: &App) -> Stateful<Div> {
    let palette = theme::palette(cx);
    let sentence = HostSentence::new(text_id).host(words);
    div()
        .id(id)
        .role(Role::Note)
        .aria_label(sentence.accessible_name())
        .py(px(7.))
        .px(px(9.))
        .border_l_2()
        .border_color(theme::color(palette.warn))
        .bg(theme::color(palette.warn_chip_bg))
        .child(sentence.named_by_parent())
}

impl PlanBody {
    /// One numbered step (`.provisioning-plan-step`): the number on the rail that joins it to the next, then the
    /// step's name, its path chips and its explanation.
    fn step(
        &self,
        index: usize,
        step: &Step,
        last: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let palette = theme::palette(cx);
        let rail = (!last).then(|| {
            div()
                .absolute()
                .top(px(RAIL))
                .bottom_0()
                .left(px(RAIL / 2. - 1.))
                .w(px(1.))
                .bg(theme::color(palette.accent_edge))
        });
        let number = div()
            .flex_none()
            .size(px(NUMBER))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(theme::color(palette.accent_edge))
            .bg(theme::color(palette.well))
            .text_size(px(SMALL_TEXT))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::color(palette.accent))
            .child((index + 1).to_string());
        let id = |part: &str| SharedString::from(format!("setup-plan-{part}-{}", step.id));
        let paths = step.paths.iter().map(|(short, full)| {
            let id = SharedString::from(format!("{}-{}", id("path"), full.raw()));
            let full = HostSentence::new(SharedString::from(format!("{id}-help"))).host(full);
            let help = HoverHelp::sentence(full.clone());
            let chip = div()
                .id(id.clone())
                .role(Role::Label)
                .aria_label(full.accessible_name())
                .max_w_full()
                .py(px(2.))
                .px(px(6.))
                .border_1()
                .border_color(theme::color(palette.border_dim))
                .rounded(metrics::RADIUS_SM)
                .bg(theme::color(palette.well))
                .text_color(theme::color(palette.fg_1))
                .text_size(px(SMALL_TEXT))
                .font_family(assets::TERMINAL_FONT)
                .child(host_text::element(short).min_w_0());
            with_hover_help(chip, &id, &help, false, None, window, cx).into_any_element()
        });
        let detail = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::color(palette.fg_0))
                    .child(prose(id("name"), &step.name)),
            )
            .when(!step.paths.is_empty(), |detail| {
                detail.child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(4.))
                        .mt(px(5.))
                        .children(paths),
                )
            })
            .children(step.explanation.as_ref().map(|explanation| {
                div()
                    .mt(px(5.))
                    .text_size(px(SMALL_TEXT))
                    .text_color(theme::color(palette.fg_dim))
                    .child(prose(id("explanation"), explanation))
            }));
        div()
            .relative()
            .flex()
            .flex_row()
            .gap(px(10.))
            .when(!last, |row| row.pb(px(14.)))
            .children(rail)
            .child(div().w(px(RAIL)).flex_none().child(number))
            .child(detail)
            .into_any_element()
    }
}
