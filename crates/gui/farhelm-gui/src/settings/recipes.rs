//! Settings → Recipes. Each catalog row shows a recipe definition and the
//! places where it can run or has history. New recipe and Edit replace
//! the list with the recipe editor.
//!
//! R-7Y32C, R-VBYPY and R-S2K5X (the recipe list: "The list shows each recipe's name, supported providers, base,
//! package count, tunnel count and build status", "Saving a recipe never builds one, because a build bills", "A list
//! refresh that fails keeps the rows shown, says they may be out of date, and offers **Retry loading**");
//! `crates/farhelm-helm/src/environment/CONTRACT.md`, `crates/farhelm-helm/src/tensorlake/CONTRACT.md` and R-SHJD9
//! (what is pushed). Ported from the old app's `RecipeList` and its status lines (`tensorlake/recipes.rs`) and
//! `RecipesSettings` (`tensorlake_settings.rs`), with their words and the `.recipe-*` rules in `app.css`, all at
//! reference commit `24bc0580`. Here's the TLDR of its rules:
//!
//! - **Two pushed collections.** The catalog supplies the recipe definitions and their order. Its compatibility
//!   fields duplicate snapshot status for other clients. The place rows, their actions, and even the decision to
//!   clear an earlier refusal all use the pushed places instead ([`places`]). Until the first catalog push the list
//!   says "Loading recipes…". A failed refresh keeps the previous rows with a warning that they may be out of
//!   date and offers Retry loading. With no previous rows it shows the reason alone.
//! - **A saved key is a separate prerequisite.** Credentials and Tensorlake share the opening's account
//!   ([`super::tensorlake_key::TensorlakeAccount`]). Build waits for the first successful read. A failed refresh
//!   shows its error but keeps the last key status. A pushed refusal can independently disable Build.
//! - **Retry loading is any command.** The GUI has no read of its own left to repeat, but the helm re-runs every pushed
//!   read after each command it answers, so Retry loading reads the Tensorlake account again, and the re-read after it
//!   either brings the catalog back or leaves it unavailable with the new reason.
//! - **What a row says.** The name, a one-line summary (size, base, package count, tunnel count), and the recipe's
//!   built snapshot: when it was built and with which agents, warnings when the base, the packages or a smaller disk
//!   have moved on since, a running build's step ("step 5 of 9") with the running pulse, a failed build's step and
//!   reason, an interrupted build, cleanup still pending, and a base the snapshot's provider cannot run
//!   ([`snapshot_status`]). The agents' versions and a failure's reason come from the build sandbox, so they are drawn
//!   as host text; the rest is the user's own recipe or the app's words. Those lines and the prepared line report the
//!   Tensorlake account, so each block starts with that place's name ([`at_snapshot_place`]), as a container place's
//!   line starts with its host's.
//! - **Builds are accepted work.** Build snapshot, Rebuild snapshot and Retry send the same request, which starts a
//!   build or joins the running one, through the operation store under the recipe's key ([`OpKey::recipe`]). The helm
//!   answers 202 once the build runs on its own task, and pushes the recipe building before that reply. A refusal (no
//!   API key, no SSH key, a recipe being deleted) stays under the row, in the helm's words, until the next build of
//!   that recipe starts or the pushed state shows the recipe start building (the old row's rule,
//!   [`settle_refusals`]), so a build started elsewhere since does not bring an old refusal back once it ends. The
//!   request needs a saved API key, so without one the button is unavailable and the row says so, as the old one did.
//!   The work is [`Work::Save`]: the store treats it like an editor's save (busy only on its own key, never
//!   superseded), and a kind of its own would need an arm in other areas' exhaustive matches over work for no
//!   difference in behavior. The key is shared with the recipe's editor, whose own refusals it clears
//!   ([`OpKey::recipe`]).
//! - **One editor in place.** New recipe and a row's Edit replace the list with an [`Editor`] (its own module docs
//!   have its rules), with focus on its Back; Back, Cancel or a done save close it and put focus on New recipe. A
//!   created or changed recipe needs no read: the helm pushes the catalog's change before it answers the save. A reply
//!   closes only the editor that sent it, never one opened since. The editor's answers are drawn by the dialog, pinned
//!   with its footer ([`Editor::actions`]).
//! - **The pulse and the clock only while shown.** The running pulse is held only while a row shows a running build or
//!   preparation, the window is active and the section is the one shown; the ticker's 30-second clock, which moves the
//!   prepared line's ages on, only while a row shows one and the section is shown. The dialog keeps the section's state
//!   while another section shows, and tells it to let both go then ([`Recipes::hidden`]), since a held handle keeps the
//!   ticker waking for nothing.
//!
//! The clock advances the displayed age only. Keep "when last checked" until a places push changes readiness.

pub(super) mod draft;
mod editor;
mod places;
pub(super) mod prepared;

pub(in crate::settings) use editor::Host;
pub(crate) use editor::{Departed, Departure, Editor};

use std::collections::HashSet;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::recipes::{BuildStep, BuildView, RecipeBase, RecipeView};
use farhelm_proto::ui_channel::{Availability, Collection};
use farhelm_proto::{Place, TensorlakeRecipeDetails};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Div, ElementId, Entity, EntityId,
    FocusHandle, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window,
    div, px,
};

use super::tensorlake_key::TensorlakeAccount;
use super::{card, choices};
use crate::components::{Button, HoverHelp, Tier, pulse_opacity};
use crate::environment_ui::ProviderUi;
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::layers;
use crate::local_time::{self, Zone};
use crate::operations::{Command, OpKey, Work};
use crate::session;
use crate::session_list::age;
use crate::theme::{self, Palette, metrics};
use crate::ticker;

/// `.tensorlake-recipes`' gap between the section's parts.
const PART_GAP: f32 = 8.;
/// The gap between row status and its Edit control.
const ROW_INNER_GAP: f32 = 10.;
/// `.recipe-row-main`'s and `.recipe-row-snapshot`'s gap between lines.
const LINE_GAP: f32 = 2.;
/// `.recipe-row-status`'s gap between the running dot and its words.
const DOT_GAP: f32 = 6.;
/// `.delete-progress-dot`'s size.
const DOT: f32 = 6.;
/// `.recipe-row-actions`' gap between controls and its margin above.
const ACTIONS_GAP: f32 = 8.;
const ACTIONS_MARGIN: f32 = 4.;

/// The section's help, the old words.
pub(super) const HELP: &str = "A recipe defines the software, credentials, and tunnels for new sandbox or container \
                    sessions. Its base image determines whether it runs on Tensorlake, Podman, or both. Size only \
                    applies to Tensorlake sandboxes.";

/// The note beside an unavailable build button. The old app's said "Save an API key above to build snapshots.", which
/// was already inaccurate there: its key forms were in Tensorlake and Credentials, both listed below Recipes. Here the
/// key form is in Credentials, so the note names that section instead (`docs/gpui/parity/settings-and-hosts.md`,
/// "Deviations").
const NO_KEY: &str = "Save a Tensorlake API key in Settings → Credentials to build snapshots.";

/// A base change can leave an old snapshot on a recipe the provider can no
/// longer build. The history stays visible but no preparation is promised.
fn snapshot_place_runs(view: &RecipeView) -> bool {
    view.base.supports(ProviderUi::SNAPSHOTS.0)
}

/// `POST /api/tensorlake/recipes/<name>/build`: start the recipe's snapshot build or join the one running, what Build,
/// Rebuild and Retry all send. Named in a wordless refusal by its method and route: a recipe's name is the user's own,
/// not an internal id, so it is shown.
fn build_command(name: &str) -> Result<Command, PathError> {
    let path = ApiPath::api(&["tensorlake", "recipes", name, "build"])?;
    let shown = format!("POST {}", path.as_str());
    Ok(Command::new(Work::Save, Method::Post, path, None, shown))
}

// ---- What a row says -----------------------------------------------------------------------------------------------

/// The one-line summary under a recipe's name: size, base, package count, then the tunnel count only when there are
/// tunnels, so choosing a recipe shows what its next build will contain. The old `recipe_summary`'s words, except that
/// the managed base is "Managed Ubuntu", as the editor's card and R-Q2B1R name it: the old "Tensorlake Ubuntu" dated
/// from before the base ran on Podman too, and read as Tensorlake-only on a recipe used for containers.
pub(crate) fn summary(view: &RecipeView) -> String {
    let plural = |count: usize, one: &str, many: &str| {
        format!("{count} {}", if count == 1 { one } else { many })
    };
    let mut parts = vec![
        format!("{} CPU", view.size.cpus),
        format!("{} GB RAM", view.size.memory_gb),
        format!("{} GB disk", view.size.disk_gb),
    ];
    parts.push(match &view.base {
        RecipeBase::ManagedUbuntu => "base: Managed Ubuntu".into(),
        RecipeBase::TensorlakeImage { image } => format!("base: your image {image}"),
        RecipeBase::TensorlakeSnapshot { snapshot_id } => {
            format!("base: your snapshot {snapshot_id}")
        }
        RecipeBase::ContainerImage { reference, user } => {
            format!("base: container image {reference} as {user} (Podman only)")
        }
    });
    parts.push(plural(view.packages.len(), "package", "packages"));
    if !view.tunnels.is_empty() {
        parts.push(plural(view.tunnels.len(), "tunnel", "tunnels"));
    }
    parts.join(" · ")
}

/// A status line's tone, the old `.recipe-row-status-*` classes: what color its words take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tone {
    /// The ordinary quiet line (`fg-1`).
    Plain,
    /// A prepared snapshot the helm found fresh at its last read (`ok`).
    Positive,
    /// Something the user may want to act on, such as a stale snapshot (`warn-bright`).
    Warning,
    /// A failed build (`danger`).
    Error,
    /// Background housekeeping the user need not act on (`fg-2`).
    Muted,
}

impl Tone {
    /// The ink this tone draws its words in.
    fn ink(self, palette: &Palette) -> Hsla {
        theme::color(match self {
            Tone::Plain => palette.fg_1,
            Tone::Positive => palette.ok,
            Tone::Warning => palette.warn_bright,
            Tone::Error => palette.danger,
            Tone::Muted => palette.fg_2,
        })
    }
}

/// One piece of a status line's words: the app's own, or text that came from a build sandbox (an agent's version, a
/// failure's reason), which reaches the screen only escaped.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Words {
    App(String),
    Host(HostText),
}

/// One line of a row's snapshot status: its tone and its words, in order, and whether it is a running build's line,
/// which carries the running pulse's dot before its words.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line {
    /// A warning can appear or disappear independently of its neighbors.
    /// Give each line a stable identity within its recipe.
    key: &'static str,
    pub(super) tone: Tone,
    pub(super) words: Vec<Words>,
    pub(super) running: bool,
}

impl Line {
    /// A line of the app's own words only.
    fn app(key: &'static str, tone: Tone, text: impl Into<String>) -> Line {
        Line {
            key,
            tone,
            words: vec![Words::App(text.into())],
            running: false,
        }
    }

    /// The line's text as written, host text unescaped: what tests compare.
    #[cfg(test)]
    pub(super) fn text(&self) -> String {
        self.words
            .iter()
            .map(|words| match words {
                Words::App(text) => text.as_str(),
                Words::Host(text) => text.raw(),
            })
            .collect()
    }

    /// The line as a sentence under `id`, its host pieces escaped.
    fn sentence(&self, id: String) -> HostSentence {
        self.words.iter().fold(
            HostSentence::new(ElementId::Name(id.into())),
            |sentence, words| match words {
                Words::App(text) => sentence.text(text.clone()),
                Words::Host(text) => sentence.host(text),
            },
        )
    }
}

/// The build a row offers. All three send the same request ([`build_command`]); the name says which state the user
/// is recovering from or building on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BuildAction {
    Build,
    Rebuild,
    Retry,
}

impl BuildAction {
    /// The button's words.
    fn label(self) -> &'static str {
        match self {
            BuildAction::Build => "Build snapshot",
            BuildAction::Rebuild => "Rebuild snapshot",
            BuildAction::Retry => "Retry",
        }
    }

    /// The button's hover help, the old words: it says before a click that a build bills and that a rebuild replaces
    /// the snapshot.
    fn help(self) -> &'static str {
        match self {
            BuildAction::Build => {
                "Build this recipe's snapshot in a temporary Tensorlake sandbox, which bills while it runs"
            }
            BuildAction::Rebuild => {
                "Build a fresh snapshot and delete the old one. Existing sandboxes keep running."
            }
            BuildAction::Retry => "Start the snapshot build again",
        }
    }
}

/// What a row says about its recipe's built snapshot, and what it offers.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SnapshotStatus {
    /// The lines in order; a running build's line pulses ([`Line::running`]), and then the row offers no build.
    pub(super) lines: Vec<Line>,
    pub(super) action: Option<BuildAction>,
}

impl SnapshotStatus {
    /// Whether a line is a running build's, what tests ask instead of reading the lines' flags one by one.
    #[cfg(test)]
    pub(super) fn running(&self) -> bool {
        self.lines.iter().any(|line| line.running)
    }
}

/// One status line of a row, `line` drawn as `sentence` in its tone's ink at the rows' 12 pixels, with the running
/// pulse's dot at opacity `pulse` before its words when it is a running build's or preparation's line.
fn status_line(line: &Line, sentence: HostSentence, pulse: f32, cx: &App) -> Div {
    let palette = theme::palette(cx);
    div()
        .flex()
        .items_center()
        .gap(px(DOT_GAP))
        .min_w_0()
        .text_size(metrics::TEXT_SM)
        .text_color(line.tone.ink(palette))
        .children(line.running.then(|| {
            div()
                .flex_none()
                .size(px(DOT))
                .rounded_full()
                .bg(theme::color(palette.accent))
                .opacity(pulse)
        }))
        .child(sentence)
}

/// Start `line` with the name of the place its words report ("Tensorlake · No snapshot yet"), as
/// every container place's line starts with its host's name. Applied as the row draws, to the first line of the
/// built-snapshot status and to the prepared line, each the start of its own status region; the lines' own rules
/// ([`snapshot_status`], [`prepared::prepared_status`]) stay the old ones, and their tests read them without it.
fn at_snapshot_place(line: &mut Line) {
    if let Some(place) = ProviderUi::SNAPSHOTS.account_place() {
        line.words.insert(0, Words::App(format!("{place} · ")));
    }
}

/// "step 5 of 9".
fn step_of(step: BuildStep) -> String {
    format!("step {} of {}", step.number(), BuildStep::COUNT)
}

/// The status of a recipe's built snapshot, from this place's history and the current recipe definition.
///
/// A built snapshot stays listed while a rebuild runs or after one failed, because hosts keep starting from it until a
/// new one replaces it. A running or interrupted build, and anything that still awaits deletion, show even after a base
/// change. A save never replaces the current snapshot, so a changed base or package list warns until a successful build
/// records it; packages count as unchanged in any order. A base the snapshot's provider cannot run says so and offers
/// no build, since the helm would refuse it. When the snapshot was built is written to the minute in `zone`, the
/// viewer's local time, as the old row wrote it in UTC.
pub(super) fn snapshot_status(
    view: &RecipeView,
    details: &TensorlakeRecipeDetails,
    cleanup_pending: bool,
    zone: Zone,
) -> SnapshotStatus {
    let mut lines = Vec::new();
    if let Some(snapshot) = &details.snapshot {
        let mut built = vec![Words::App(format!(
            "Snapshot built {}",
            local_time::minute(snapshot.built_at, zone)
        ))];
        for version in [&snapshot.claude_version, &snapshot.codex_version]
            .into_iter()
            .flatten()
        {
            built.push(Words::App(" · ".into()));
            built.push(Words::Host(HostText::from_host(version.clone())));
        }
        lines.push(Line {
            key: "built",
            tone: Tone::Plain,
            words: built,
            running: false,
        });
        if view.base != snapshot.base {
            lines.push(Line::app(
                "base",
                Tone::Warning,
                "Base changed since this snapshot was built; rebuild it to apply the change",
            ));
        }
        let mut wanted = view.packages.clone();
        let mut had = snapshot.packages.clone();
        wanted.sort();
        had.sort();
        if wanted != had {
            lines.push(Line::app(
                "packages",
                Tone::Warning,
                "Packages changed since this snapshot was built; rebuild it to apply them",
            ));
        }
        if view.size.disk_gb < snapshot.disk_gb {
            lines.push(Line::app("disk",
                Tone::Warning,
                format!(
                    "Disk size is now smaller than this snapshot's {} GB. Rebuild before starting new sandboxes.",
                    snapshot.disk_gb
                ),
            ));
        }
    }
    let mut action = match &details.build {
        BuildView::Building { step, .. } => {
            lines.push(Line {
                running: true,
                ..Line::app(
                    "build",
                    Tone::Plain,
                    format!("Building snapshot: {} ({})", step.label(), step_of(*step)),
                )
            });
            None
        }
        BuildView::Failed { step, message, .. } => {
            lines.push(Line {
                key: "build",
                tone: Tone::Error,
                words: vec![
                    Words::App(format!(
                        "Snapshot build failed while {} ({}): ",
                        step.label(),
                        step_of(*step)
                    )),
                    Words::Host(HostText::from_host(message.clone())),
                ],
                running: false,
            });
            Some(BuildAction::Retry)
        }
        BuildView::Interrupted { .. } => {
            lines.push(Line::app(
                "build",
                Tone::Warning,
                "The last snapshot build stopped when the helm stopped",
            ));
            Some(BuildAction::Retry)
        }
        BuildView::Idle if details.snapshot.is_some() => Some(BuildAction::Rebuild),
        BuildView::Idle => {
            lines.push(Line::app("build", Tone::Plain, "No snapshot yet"));
            Some(BuildAction::Build)
        }
    };
    if cleanup_pending {
        lines.push(Line::app("cleanup",
            Tone::Muted,
            "Couldn't delete an old temporary sandbox or snapshot yet. Farhelm will try again on the next build or \
             when you delete the recipe.",
        ));
    }
    if !snapshot_place_runs(view) {
        lines.push(Line::app(
            "unsupported",
            Tone::Warning,
            ProviderUi::SNAPSHOTS.recipe_base_unsupported(),
        ));
        action = None;
    }
    SnapshotStatus { lines, action }
}

// ---- The pushed catalog --------------------------------------------------------------------------------------------

/// The recipe catalog as the store holds it now, including rows kept across a failed refresh.
struct Catalog {
    /// The recipes in the helm's order: the last ones pushed, kept while the helm cannot read the catalog.
    rows: Vec<RecipeView>,
    /// The helm's reason, while its last read of the catalog failed (`Availability::Unavailable`).
    unavailable: Option<HostText>,
}

/// The pushed catalog, or `None` before a snapshot installed it (and while the window is inert, with no store).
fn catalog(cx: &App) -> Option<Catalog> {
    let store = session::current_store(cx)?;
    let collections = store.read(cx).collections();
    let meta = collections.meta(Collection::Recipes)?;
    Some(Catalog {
        rows: collections
            .ordered::<RecipeView>()
            .into_iter()
            .cloned()
            .collect(),
        unavailable: match &meta.availability {
            Availability::Available => None,
            Availability::Unavailable { error } => Some(HostText::from_host(error.as_str())),
        },
    })
}

/// Forget a refusal when any place starts a new build of the same recipe.
/// A refusal on one place can arrive while another is building. A progress
/// update from that other place must leave the refusal on screen, so track
/// starts by place even though requests share one operation key. An
/// unreadable push leaves the last set intact, or the next successful read
/// could mistake ongoing work for a start.
///
/// The section calls it whenever the pushed state changes, and once as it is made with nothing seen yet
/// ([`session::observe_current`]), so reopening Settings drops a refusal whose recipe started building while the
/// dialog was closed. This is not the refusal's own completion, which is where `forget` is usually called. It is safe
/// because the helm pushes the changes a command causes before that command's reply: a press whose request is still
/// out has nothing on its key to drop (`forget` leaves work in flight alone), even when the push showing its own build
/// arrives first, and a refusal it settles with lands after that push and stays until the recipe next starts to build.
/// A reset retires the old store with its records, and the observation moves to the new store.
fn settle_refusals(seen: &mut HashSet<Source>, cx: &mut App) {
    let (Some(building), Some(operations)) =
        (places::building_places(cx), session::current_operations(cx))
    else {
        return;
    };
    let started: HashSet<OpKey> = building
        .difference(seen)
        .map(|(name, _)| OpKey::recipe(name))
        .collect();
    *seen = building;
    operations.update(cx, |operations, cx| {
        for key in &started {
            operations.forget(key, cx);
        }
    });
}

// ---- The section ---------------------------------------------------------------------------------------------------

/// Track starts independently even when several builds share one recipe key.
type Source = (String, Place);

/// The Recipes section, a view of its own that Settings makes the first time the section shows in an opening and keeps
/// until the dialog closes (see the module docs).
pub(super) struct Recipes {
    /// The opening's Tensorlake account, shared with Credentials and Tensorlake, which says whether a key is saved
    /// ([`Recipes::api_key_set`]).
    account: Entity<TensorlakeAccount>,
    /// The running pulse, held while the section is shown, the window is active and a row shows a build or a
    /// preparation running; let go while another section shows ([`Recipes::hidden`]).
    pulse: Option<ticker::Pulsing>,
    /// The ticker's 30-second clock, held while the section is shown and a row's prepared line shows an age
    /// ([`prepared::shows_age`]); let go while another section shows.
    clock: Option<ticker::Clock>,
    /// The sources the pushed state showed building when refusals were last settled, so only a source that starts to
    /// build settles its recipe's refusal ([`settle_refusals`]). A change-detection memo, never drawn; empty until the
    /// first settling.
    building: HashSet<Source>,
    /// The subscription that settles refusals whenever the pushed state changes ([`settle_refusals`]). Drawing needs
    /// none: the rows read the store while they draw, so GPUI redraws them on every push.
    _pushed: session::ObservingCurrent,
    /// The open editor, drawn in place of the list.
    editor: Option<Entity<Editor>>,
    /// New recipe's focus handle, where focus goes when an editor closes.
    new_recipe: FocusHandle,
    /// The window the section is drawn in, for moving focus when a reply closes the editor: a reply has no window at
    /// hand.
    window: AnyWindowHandle,
}

impl Recipes {
    /// The section, reading whether a key is saved from the opening's `account`, and asking the helm to check every
    /// container host once.
    pub(super) fn new(
        account: Entity<TensorlakeAccount>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let recipes = Recipes {
            account,
            pulse: None,
            clock: None,
            building: HashSet::new(),
            _pushed: session::observe_current(cx, |recipes: &mut Recipes, cx| {
                settle_refusals(&mut recipes.building, cx)
            }),
            editor: None,
            new_recipe: cx.focus_handle().tab_stop(true),
            window: window.window_handle(),
        };
        // Once per opening, as the old section did when Settings opened, check every host that can hold containers;
        // the outcomes reach the places through the push (the places module docs). A refusal changes nothing shown
        // here: the place keeps the reason of its last check, which says what is wrong.
        let hosts = super::containers::container_host_ids(cx);
        super::check_container_hosts(hosts, cx, |host, reason, _| {
            tracing::debug!(host, ?reason, "a Podman check was not asked");
        });
        recipes
    }

    /// Only a successful account read establishes whether the key is missing.
    fn api_key_set(&self, cx: &App) -> Option<bool> {
        self.account.read(cx).key_set()
    }

    /// Another section is shown in its place: let the running pulse and the clock go. The dialog keeps this view,
    /// undrawn, until it closes, and only drawing reconsiders them, so without this a row pushed as building would keep
    /// the ticker waking ten times a second for a section nobody sees. Showing the section again draws it, which takes
    /// them again if a row still needs them.
    pub(super) fn hidden(&mut self) {
        self.pulse = None;
        self.clock = None;
    }

    /// The open editor, if any: what Settings asks to pin its answers ([`Editor::actions`]) while Recipes is shown.
    pub(super) fn editor(&self) -> Option<Entity<Editor>> {
        self.editor.clone()
    }

    /// Open an editor in place of the list, for `existing` or a new recipe, with focus on its Back once it is drawn,
    /// unless the user moves on before. New recipe and a row's Edit call it, and so does the editor's golden scene.
    pub(super) fn open_editor(
        &mut self,
        existing: Option<&RecipeView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mark = Mark::take(cx);
        let parent = cx.weak_entity();
        let editor = cx.new(|cx| Editor::new(Host::Recipes(parent), existing, window, cx));
        let target = editor.read(cx).start(cx);
        self.editor = Some(editor);
        focus::focus_in_layer(&target, &mark, window, cx);
        cx.notify();
    }

    /// The editor `editor` (by its entity id) is leaving for `departure`: back to the list ([`Recipes::close_editor`]).
    /// Nothing if `editor` is no longer the open editor, so a late reply never moves an editor opened since. `window` is
    /// as [`Recipes::close_editor`] takes it.
    pub(super) fn depart(
        &mut self,
        editor: EntityId,
        departure: Departure,
        mark: &Mark,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        match departure {
            Departure::Back => self.close_editor(editor, mark, window, cx),
            // Only Add host's dismissal hook asks the editor about a close ([`Editor::dismissal`]); Settings asks one
            // question about every draft itself (`settings/editing.rs`), so no departure here leaves the dialog.
            Departure::Close => {}
        }
    }

    /// The editor `editor` (by its entity id) is done: Back or Cancel with nothing unsaved, Discard, or a done save or
    /// delete. If `editor` is still the open editor it closes, with focus on New recipe unless the user moved on since
    /// `mark`, the press that closed it or started the work. Nothing is read: a done save's or delete's change reached
    /// the store, pushed, before its answer. `window` is the window when the press itself closes the editor; a reply has
    /// none at hand, and then the window the section is drawn in is updated for the move.
    fn close_editor(
        &mut self,
        editor: EntityId,
        mark: &Mark,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        if self.editor.as_ref().map(Entity::entity_id) != Some(editor) {
            return;
        }
        self.editor = None;
        focus::focus_after_editor_close(&self.new_recipe, mark, window, self.window, cx);
        cx.notify();
    }

    /// Whether the section holds the running pulse and the ticker's clock now, for tests of when it lets them go: a
    /// held 30-second clock fires too rarely for a test to tell it from none by its ticks.
    #[cfg(test)]
    pub(super) fn holds_time(&self) -> (bool, bool) {
        (self.pulse.is_some(), self.clock.is_some())
    }

    /// Build, Rebuild or Retry for the recipe `name`: start or join its snapshot build under the recipe's key. Does
    /// nothing unless an API key is known to be saved, or while the recipe already has work in flight, when the button
    /// is drawn unavailable or busy. An accepted build needs nothing more here: the helm has pushed the recipe building
    /// by the time it replies. A refusal is the store's to keep on the key, where the row shows it.
    fn build(&mut self, name: &str, cx: &mut Context<Self>) {
        if self.api_key_set(cx) != Some(true) {
            return;
        }
        let Some(operations) = session::current_operations(cx) else {
            return;
        };
        let command = match build_command(name) {
            Ok(command) => command,
            Err(error) => {
                tracing::debug!(?error, "recipe build not built");
                return;
            }
        };
        let started = operations.update(cx, |operations, cx| {
            operations.start(&OpKey::recipe(name), command, cx, |_, _| {})
        });
        if let Err(not_started) = started {
            tracing::debug!(name, ?not_started, "recipe build not started");
        }
        cx.notify();
    }

    /// One recipe's row (`.recipe-row`): its name, summary, per-place lines from the pushed `places`, snapshot status,
    /// prepared-snapshot line, the build it offers, and the helm's words for its last refused build or rebuild.
    /// `pulse` is the running pulse's opacity now, `now` the viewer's time in seconds since the epoch, for the prepared
    /// line's ages, and `zone` the viewer's, for the times it gives.
    fn row(
        &self,
        view: &RecipeView,
        places: &places::Places,
        pulse: f32,
        now: Option<i64>,
        zone: Zone,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let palette = theme::palette(cx);
        let name = view.name.clone();
        let key = OpKey::recipe(&name);
        let (in_flight, refusal) = session::current_operations(cx)
            .map(|operations| {
                let operations = operations.read(cx);
                (
                    operations.in_flight(&key).is_some(),
                    operations
                        .failure(&key)
                        .map(|failure| failure.message.clone()),
                )
            })
            .unwrap_or_default();
        // The refusal of the last build or rebuild of this recipe, until its next one starts or the pushed state shows
        // it start building ([`settle_refusals`]); also a refusal of its save or delete that the editor did not show
        // itself, such as a delete whose cleanup carries on past the helm's bound (the editor's `leaving` module).
        let refused = refusal.map(|reason| {
            choices::failure_outcome(format!("recipe-{name}-build-error"), &reason, cx)
        });
        let edit = {
            let weak = cx.weak_entity();
            let editing = view.clone();
            Button::new(
                format!("recipe-edit-{name}"),
                "Edit",
                HoverHelp::tooltip("Edit this recipe").beside_list(false),
                Role::Button,
            )
            .accessible_name(format!("Edit {name}"))
            .tier(Tier::Neutral)
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |section, cx| {
                    section.open_editor(Some(&editing), window, cx)
                });
            })
        };
        div()
            .id(ElementId::Name(format!("recipe-{name}").into()))
            .role(Role::ListItem)
            .aria_label(SharedString::from(name.clone()))
            .flex()
            .items_start()
            .gap(px(ROW_INNER_GAP))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(LINE_GAP))
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .font_family(crate::assets::TERMINAL_FONT)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::color(palette.fg_0))
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .text_size(metrics::TEXT_SM)
                            .text_color(theme::color(palette.fg_1))
                            .child(summary(view)),
                    )
                    .children(self.place_lines(
                        view,
                        places,
                        in_flight,
                        places::RowTime { pulse, now, zone },
                        cx,
                    ))
                    .children(refused),
            )
            .child(edit)
    }

    /// The rows, the empty line or the loading line, whichever the pushed `catalog` calls for. A catalog the helm could
    /// not read with no rows to keep draws none of them: its reason, drawn below, is the whole story. `zone` is the
    /// viewer's, read once for the draw.
    fn listing(
        &self,
        catalog: Option<&Catalog>,
        places: &places::Places,
        pulse: f32,
        now: Option<i64>,
        zone: Zone,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        match catalog {
            None => Some(
                card::rows(
                    [choices::help("Loading recipes…", cx)
                        .id("recipes-loading")
                        .role(Role::Status)],
                    cx,
                )
                .into_any_element(),
            ),
            Some(catalog) if catalog.rows.is_empty() && catalog.unavailable.is_some() => None,
            Some(catalog) if catalog.rows.is_empty() => Some(
                card::rows(
                    [choices::help("No recipes yet.", cx).id("recipes-empty")],
                    cx,
                )
                .into_any_element(),
            ),
            Some(catalog) => Some(
                card::rows(
                    catalog
                        .rows
                        .iter()
                        .map(|view| self.row(view, places, pulse, now, zone, cx)),
                    cx,
                )
                .id("recipes-list")
                .role(Role::List)
                .aria_label("Recipes")
                .into_any_element(),
            ),
        }
    }

    /// One retry refreshes the account and both collections. The separate
    /// account read can fail even when every pushed place is available.
    fn read_failure(
        &self,
        catalog: Option<&Catalog>,
        places: &places::Places,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let mut messages = Vec::new();
        if let Some(reason) = self.account.read(cx).unreadable() {
            messages.push(
                choices::failure_outcome("recipes-account-error".to_string(), reason, cx)
                    .into_any_element(),
            );
        }
        let account = self.account.clone();
        let retry = || {
            choices::retry_loading(
                "recipes-retry",
                "Retry loading",
                "Try loading recipes again",
                move |cx| account.update(cx, |account, cx| account.read_again(cx)),
            )
        };
        let Some((reason, kept)) = catalog
            .and_then(|catalog| Some((catalog.unavailable.as_ref()?, !catalog.rows.is_empty())))
        else {
            if matches!(places, places::Places::Unreadable(..))
                && catalog.is_some_and(|catalog| !catalog.rows.is_empty())
            {
                let warning = choices::failure_line(
                    "recipes-places-stale".into(),
                    "Recipe status may be out of date.",
                    cx,
                );
                messages.push(warning.into_any_element());
            }
            if !messages.is_empty() {
                messages.push(div().flex().child(retry()).into_any_element());
            }
            return messages;
        };
        let sentence = HostSentence::new("recipes-load-error");
        let sentence = if kept {
            sentence
                .text("Could not refresh the recipes, so this list may be out of date: ")
                .host(reason)
        } else {
            sentence.host(reason)
        };
        let line = choices::outcome_line(
            "recipes-load-error",
            Role::Alert,
            theme::color(theme::palette(cx).danger),
        )
        .aria_label(sentence.accessible_name())
        .child(sentence);
        messages.extend(choices::failure_with_retry(line, retry()));
        messages
    }
}

impl Render for Recipes {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        // Read from the store while drawing, so every push that changes the catalog or the places redraws the rows.
        let catalog = catalog(cx);
        let places = places::places(cx);
        // Hold the pulse only while a row shows a running build or preparation and someone can see the window: the
        // ticker's rule, which keeps the tick loop from firing for a window nobody looks at. Hold the clock while a
        // row shows an age, whatever the window's activity, as every age's view does. Drawing means the section is
        // shown; the dialog lets both go when it is not ([`Recipes::hidden`]).
        // The open editor replaces the rows, so then no row is shown to pulse or age.
        let shown = if self.editor.is_none() {
            catalog
                .as_ref()
                .map_or(&[][..], |catalog| &catalog.rows[..])
        } else {
            &[]
        };
        let (running, ages) = places.timing(shown);
        let pulses = running && ticker::is_active(window, cx);
        if pulses != self.pulse.is_some() {
            self.pulse = pulses.then(|| ticker::pulse(window, cx));
        }
        if ages != self.clock.is_some() {
            self.clock = ages.then(|| ticker::clock(cx));
        }
        let now = age::seconds(ticker::wall_now(cx));
        let zone = local_time::zone(cx);
        let pulse = pulse_opacity(
            self.pulse.as_ref().map_or(0, |pulse| pulse.step(cx)),
            palette.status_pulse_min,
        );
        let section = div()
            .id("recipes")
            .role(Role::Region)
            .aria_label("Recipes")
            .flex()
            .flex_col()
            .gap(px(PART_GAP))
            .w_full()
            .min_w_0();
        if let Some(editor) = &self.editor {
            return section.child(editor.clone());
        }
        let weak = cx.weak_entity();
        let new_recipe = Button::new(
            "recipe-new",
            "New recipe",
            HoverHelp::tooltip("Write a new recipe"),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .focus(&self.new_recipe)
        .on_click(move |_, window, cx| {
            let _ = weak.update(cx, |section, cx| section.open_editor(None, window, cx));
        });
        // The section and its list share a right edge. Register it only while the overview is drawn.
        section
            .relative()
            .child(layers::beside_edge("recipes-help-edge", window, cx))
            .child(choices::help(HELP, cx))
            .child(card::heading(
                "Recipes",
                None,
                Some(new_recipe.into_any_element()),
                cx,
            ))
            .children(self.listing(catalog.as_ref(), &places, pulse, now, zone, cx))
            .children(self.read_failure(catalog.as_ref(), &places, cx))
    }
}

/// Bridge between the module's pure status and the tests that check it without a window.
#[cfg(test)]
pub(super) fn line_texts(status: &SnapshotStatus) -> Vec<(Tone, String)> {
    status
        .lines
        .iter()
        .map(|line| (line.tone, line.text()))
        .collect()
}
