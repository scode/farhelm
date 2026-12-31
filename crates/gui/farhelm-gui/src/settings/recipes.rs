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
//! - **The account's keys are a separate prerequisite.** Credentials and Tensorlake share the opening's account
//!   ([`super::tensorlake_key::TensorlakeAccount`]). Build waits for the first successful read, and needs a saved API
//!   key and Farhelm's readable SSH key. A failed refresh shows its error but keeps the last answer. A pushed refusal
//!   can independently disable Build.
//! - **Retry loading is any command.** The GUI has no read of its own left to repeat, but the helm re-runs every pushed
//!   read after each command it answers, so Retry loading reads the Tensorlake account again, and the re-read after it
//!   either brings the catalog back or leaves it unavailable with the new reason.
//! - **What a row says.** The name, a one-line summary (size, base, package count, tunnel count), and the recipe's
//!   built snapshot: when it was built and with which agents, warnings when the base, the packages or a smaller disk
//!   have moved on since, a running build's step ("step 5 of 9") with the running pulse, a failed build's time, step and
//!   reason, an interrupted build, cleanup still pending, and a base the snapshot's provider cannot run
//!   ([`snapshot_status`]). The agents' versions and a failure's reason come from the build sandbox, and the base's
//!   image, snapshot ID and login user can come from an imported configuration, so all of them are drawn as host text
//!   inside a [`HostSentence`] (R-07RYQ, R-BHA03, R-N9C6S). The snapshot's lines and the prepared line report the
//!   Tensorlake account, so each block starts with that place's name ([`at_snapshot_place`]), as a container place's
//!   line starts with its host's.
//! - **Builds are accepted work, shared with the launcher.** [`build`] holds the button, status, request and refusal,
//!   which New sandbox in the launcher shows too. Build snapshot, Rebuild snapshot and Retry send one request, which
//!   starts a build or joins the running one, through the operation store under the recipe's key ([`OpKey::recipe`]).
//!   Only a recipe that shows a snapshot may have it replaced; otherwise the request says so (R-327ED). The helm
//!   answers 202 once the build runs on its own task, and pushes the recipe building before that reply. A refusal (no
//!   API key, no SSH key, a recipe being deleted) stays under the row, in the helm's words, until the next build of
//!   that recipe starts or the pushed state shows the recipe start building (the old row's rule,
//!   [`settle_refusals`]), so a build started elsewhere since does not bring an old refusal back once it ends. The
//!   row also drops old messages when an import may have replaced the recipe (see `recipe_work`). The request
//!   needs both keys, so without one the button is unavailable and the row says which.
//!   The work is [`Work::Save`]: the store treats it like an editor's save (busy only on its own key, never
//!   superseded), and a kind of its own would need an arm in other areas' exhaustive matches over work for no
//!   difference in behavior. The key is shared with the recipe's editor, whose own refusals it clears
//!   ([`OpKey::recipe`]). Delete shares that key too, but has its own kind (`Work::DeleteRecipe`) because an
//!   unanswered Delete blocks configuration import and a build does not (R-818J3).
//! - **One editor in place.** New recipe and a row's Edit replace the list with an [`Editor`] (its own module docs
//!   have its rules). Back, Cancel or a done save close it and return to the opener or its row. A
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

mod build;
pub(super) mod draft;
mod editor;
mod places;
pub(super) mod prepared;

pub(in crate::settings) use build::BuildAction;
pub(crate) use build::{
    ShownBuilds, SnapshotBuild, Surface, building_now, recipe_work, refusal_line, settle_refusals,
};
pub(in crate::settings) use editor::Host;
pub(crate) use editor::{Departed, Departure, Editor};
pub(crate) use places::{Places, places as pushed_places, snapshot_place};

use std::collections::HashSet;

use farhelm_proto::recipes::{BuildStep, BuildView, RecipeBase, RecipeView};
use farhelm_proto::ui_channel::{Availability, Collection};
use farhelm_proto::{Place, TensorlakeRecipeDetails};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Div, ElementId, Entity, EntityId,
    FocusHandle, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Role, ScrollHandle, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, div, px,
};

use super::tensorlake_key::TensorlakeAccount;
use super::{card, choices};
use crate::components::{Button, HoverHelp, Tier, pulse_opacity};
use crate::environment_ui::{AccountCheck, ProviderUi};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::layers;
use crate::local_time::{self, Zone};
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

/// A base change can leave an old snapshot on a recipe the provider can no
/// longer build. The history stays visible but no preparation is promised.
fn snapshot_place_runs(view: &RecipeView) -> bool {
    view.base.supports(ProviderUi::SNAPSHOTS.0)
}

// ---- What a row says -----------------------------------------------------------------------------------------------

/// [`summary_line`] as plain text, its host values unescaped, for Add host, which describes the same recipe and escapes
/// the whole text as one host value. Never draw it as it is.
pub(crate) fn summary(view: &RecipeView) -> String {
    summary_line(view).text()
}

/// A recipe's one-line summary. The base's image, snapshot ID and login user are host text even though they are the
/// recipe's own settings: an imported configuration can bring them, and a hidden character could make one image pass for
/// another. Only a container base's values can hold such characters today; the others are escaped too, so that this does
/// not depend on what a save accepts. A saved size only appears if it could apply to a new sandbox. In particular, Add
/// host can still have a recipe selected after its base has changed to a container image.
fn summary_line(view: &RecipeView) -> Line {
    let plural = |count: usize, one: &str, many: &str| {
        format!("{count} {}", if count == 1 { one } else { many })
    };
    let mut parts = Vec::new();
    if let Some(size) = view.applicable_size() {
        parts.extend([
            format!("{} CPU", size.cpus),
            format!("{} GB RAM", size.memory_gb),
            format!("{} GB disk", size.disk_gb),
        ]);
    }
    parts.push("Base: ".into());
    let mut line = Line::app("summary", Tone::Plain, parts.join(" · "));
    let app = |text: &str| Words::App(text.into());
    let host = |value: &String| Words::Host(HostText::from_host(value.as_str()));
    line.words.extend(match &view.base {
        RecipeBase::ManagedUbuntu => vec![app("Managed Ubuntu")],
        RecipeBase::TensorlakeImage { image } => vec![app("your image "), host(image)],
        RecipeBase::TensorlakeSnapshot { snapshot_id } => {
            vec![app("your snapshot "), host(snapshot_id)]
        }
        RecipeBase::ContainerImage { reference, user } => {
            vec![
                app("container image "),
                host(reference),
                app(" as "),
                host(user),
            ]
        }
    });
    let providers = crate::environment_ui::recipe_providers(&view.base);
    let packages = plural(view.packages.len(), "package", "packages");
    let tunnels = plural(view.tunnels.len(), "tunnel", "tunnels");
    line.words.push(Words::App(format!(
        " ({providers}) · {packages} · {tunnels}"
    )));
    line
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

/// One piece of a line's words: the app's own, or text that came from a build sandbox (an agent's version, a failure's
/// reason) or from the recipe's base, which reaches the screen only escaped.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Words {
    App(String),
    Host(HostText),
    /// A failure can include command output. Keep its lines without allowing a recipe value
    /// or agent version to start a line of its own (R-BHA03).
    Failure(HostText),
}

/// One line of a row's snapshot status, or its [`summary_line`]: its tone and its words, in order, and whether it is a
/// running build or preparation's line, which carries the running pulse's dot before its words.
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
    /// Build and preparation share the pulse and the wait note. Keep the
    /// note in the same line so its accessible name includes it too.
    fn progress(key: &'static str, mut text: String, wait_note: Option<&'static str>) -> Line {
        if let Some(note) = wait_note {
            text.push_str(" · ");
            text.push_str(note);
        }
        Line {
            running: true,
            ..Self::app(key, Tone::Plain, text)
        }
    }

    /// A line of the app's own words only.
    fn app(key: &'static str, tone: Tone, text: impl Into<String>) -> Line {
        Line {
            key,
            tone,
            words: vec![Words::App(text.into())],
            running: false,
        }
    }

    /// The line's text as written, host text unescaped: what tests compare, and what [`summary`] hands Add host. Not for
    /// drawing; that is [`Line::sentence`]'s.
    pub(super) fn text(&self) -> String {
        self.words
            .iter()
            .map(|words| match words {
                Words::App(text) => text.as_str(),
                Words::Host(text) | Words::Failure(text) => text.raw(),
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
                Words::Failure(text) => sentence.host_lines(text),
            },
        )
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
/// `tone` is the line's own, or the one a surface with other color rules gives it ([`build::Surface::tone`]).
fn status_line(line: &Line, tone: Tone, sentence: HostSentence, pulse: f32, cx: &App) -> Div {
    let palette = theme::palette(cx);
    div()
        .flex()
        .items_center()
        .gap(px(DOT_GAP))
        .min_w_0()
        .text_size(metrics::TEXT_SM)
        .text_color(tone.ink(palette))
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
/// no build, since the helm would refuse it. The warnings then leave out the advice to rebuild.
///
/// Date the snapshot and a later failed build separately, both to the minute in the viewer's local time.
/// New sandbox shares this status and doesn't hold an age clock.
pub(super) fn snapshot_status(
    view: &RecipeView,
    details: &TensorlakeRecipeDetails,
    cleanup_pending: bool,
    zone: Zone,
) -> SnapshotStatus {
    let mut lines = Vec::new();
    let rebuildable = snapshot_place_runs(view);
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
                if rebuildable {
                    "Base changed since this snapshot was built; rebuild it to apply the change"
                } else {
                    "Base changed since this snapshot was built"
                },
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
                if rebuildable {
                    "Packages changed since this snapshot was built; rebuild it to apply them"
                } else {
                    "Packages changed since this snapshot was built"
                },
            ));
        }
        if let Some(words) = view
            .disk_shortfall(snapshot)
            .and_then(|short| ProviderUi::SNAPSHOTS.disk_shortfall_words(short))
        {
            lines.push(Line::app("disk", Tone::Warning, words.row));
        }
    }
    let mut action = match &details.build {
        BuildView::Building { step, .. } => {
            lines.push(Line::progress(
                "build",
                format!("Building snapshot: {} ({})", step.label(), step_of(*step)),
                step.wait_note(),
            ));
            None
        }
        BuildView::Failed { step, message, at } => {
            lines.push(Line {
                key: "build",
                tone: Tone::Error,
                words: vec![
                    Words::App(format!(
                        "Snapshot build failed at {} while {} ({}): ",
                        local_time::minute(*at, zone),
                        step.label(),
                        step_of(*step)
                    )),
                    Words::Failure(HostText::from_host(message.clone())),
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
    if !rebuildable {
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

// ---- The section ---------------------------------------------------------------------------------------------------

/// Track starts independently even when several builds share one recipe key.
pub(crate) type Source = (String, Place);

/// The Recipes section, a view of its own that Settings makes the first time the section shows in an opening and keeps
/// until the dialog closes (see the module docs).
pub(super) struct Recipes {
    /// The leave question needs the live save state even when the Settings footer is behind the question.
    dialog: gpui::WeakEntity<super::SettingsDialog>,
    /// Settings shares this scroll position between the list and the editor that replaces it.
    page_scroll: ScrollHandle,
    /// The opening's Tensorlake account, shared with Credentials and Tensorlake, which says whether a key is saved
    /// ([`Recipes::account_check`]).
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
    /// The row to restore when its ephemeral Edit button disappears, and any surviving opener (R-DK175).
    edited: Option<String>,
    opener: Option<gpui::WeakFocusHandle>,
    focused_edit: super::editing::FocusedEdit,
    /// The fallback for a new recipe or an empty list.
    new_recipe: FocusHandle,
    /// A link or editor return needs just one row's Edit handle.
    linked: Option<(String, FocusHandle)>,
    /// The window the section is drawn in, for moving focus when a reply closes the editor: a reply has no window at
    /// hand.
    window: AnyWindowHandle,
}

impl Recipes {
    /// The section, reading whether a key is saved from the opening's `account`, and asking the helm to check every
    /// container host once.
    pub(super) fn new(
        dialog: gpui::WeakEntity<super::SettingsDialog>,
        account: Entity<TensorlakeAccount>,
        page_scroll: ScrollHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let recipes = Recipes {
            dialog,
            page_scroll,
            account,
            pulse: None,
            clock: None,
            building: HashSet::new(),
            _pushed: session::observe_current(cx, |recipes: &mut Recipes, cx| {
                settle_refusals(&mut recipes.building, cx)
            }),
            editor: None,
            new_recipe: cx.focus_handle().tab_stop(true),
            edited: None,
            opener: None,
            focused_edit: Default::default(),
            linked: None,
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

    /// What the opening's account read says a build still needs. Only a successful read can say that a key is missing.
    fn account_check(&self, cx: &App) -> AccountCheck {
        self.account
            .read(cx)
            .settings()
            .map_or(AccountCheck::Unread, AccountCheck::of)
    }

    /// Build, Rebuild or Retry for the recipe `name`. What the store and the account say as it is pressed can refuse it,
    /// but whether it may replace a snapshot also follows the pressed row: `shown_missing` is whether that row was shown
    /// with no snapshot ([`ShownBuilds::pressed`]).
    fn build(&mut self, name: &str, shown_missing: bool, cx: &mut Context<Self>) {
        let Some(recipe) = catalog(cx)
            .and_then(|catalog| catalog.rows.into_iter().find(|recipe| recipe.name == name))
        else {
            return;
        };
        let place = places::snapshot_place(name, cx);
        SnapshotBuild::new(
            &recipe,
            place.as_ref(),
            &self.account_check(cx),
            // The press discards the status text. Leave zone refresh to the draw (R-Z8AEY).
            local_time::Zone::UTC,
        )
        .start(shown_missing, cx);
        cx.notify();
    }

    /// Another section is shown in its place: let the running pulse and the clock go. The dialog keeps this view,
    /// undrawn, until it closes, and only drawing reconsiders them, so without this a row pushed as building would keep
    /// the ticker waking ten times a second for a section nobody sees. Showing the section again draws it, which takes
    /// them again if a row still needs them.
    pub(super) fn hidden(&mut self) {
        self.pulse = None;
        self.clock = None;
    }

    /// The section is shown after its first time: an open editor reads the credential catalog again, which is not pushed
    /// and may have changed on another page (R-C5M7F). Without an editor there is nothing to read, since an editor reads
    /// it as it opens.
    pub(super) fn shown_again(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.read_credentials(cx));
        }
    }

    /// The open editor, if any: what Settings asks to pin its answers ([`Editor::actions`]) while Recipes is shown.
    pub(super) fn editor(&self) -> Option<Entity<Editor>> {
        self.editor.clone()
    }

    /// Select the Edit button for an incoming link or a return from the editor.
    pub(super) fn link_to(&mut self, name: &str, cx: &mut Context<Self>) {
        self.linked = Some((name.to_owned(), cx.focus_handle().tab_stop(true)));
        cx.notify();
    }

    /// The linked recipe's Edit, while it is drawn: the pushed list still has the recipe and no editor replaces it.
    pub(super) fn linked_focus(&self, cx: &App) -> Option<FocusHandle> {
        let (name, focus) = self.linked.as_ref()?;
        let listed = catalog(cx)?.rows.iter().any(|recipe| recipe.name == *name);
        (self.editor.is_none() && listed).then(|| focus.clone())
    }

    /// Open the editor at its top. Revealing Name alone could leave Back above the fold after a scrolled list.
    /// The focus move waits for the editor to draw and yields to intervening input.
    pub(super) fn open_editor(
        &mut self,
        existing: Option<&RecipeView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mark = Mark::take(cx);
        let parent = cx.weak_entity();
        self.edited = existing.map(|row| row.name.clone());
        self.opener = super::editing::editor_opener(
            window,
            cx,
            self.edited.as_deref(),
            &mut self.linked,
            &mut self.focused_edit,
        );
        let editor = cx.new(|cx| Editor::new(Host::Recipes(parent), existing, window, cx));
        let target = editor.read(cx).start(cx);
        self.editor = Some(editor);
        self.page_scroll.set_offset(gpui::Point::default());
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

    /// Close only the editor that finished. Return to the opener or the nearest listed row unless the user
    /// moved on since the press. No read is needed here (R-6XCCZ).
    /// Only a direct press supplies `window`. For a reply, use the section's window.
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
        self.discard_editor(cx);
        let prior = self
            .opener
            .take()
            .and_then(|handle| handle.upgrade())
            .filter(|prior| {
                self.linked
                    .as_ref()
                    .is_none_or(|(_, handle)| handle != prior || self.linked_focus(cx).is_some())
            });
        let target = prior
            .or_else(|| {
                // A timed-out cleanup can still have a row. Trust the pushed list, not the command.
                let edited = self.edited.as_deref()?;
                let name = super::editing::return_row(
                    edited,
                    catalog(cx)?.rows.iter().map(|row| row.name.as_str()),
                )?;
                self.link_to(&name, cx);
                self.linked_focus(cx)
            })
            .unwrap_or_else(|| self.new_recipe.clone());
        focus::focus_after_editor_close(&target, mark, window, self.window, cx);
    }

    /// Drop the editor and its Delete question without focusing the list. Discard can leave Settings open on
    /// a refused checkout save. The close question calls this only for a listed draft (a pending Delete excludes it).
    pub(super) fn discard_editor(&mut self, cx: &mut Context<Self>) {
        self.editor = None;
        cx.notify();
    }

    /// Whether the section holds the running pulse and the ticker's clock now, for tests of when it lets them go: a
    /// held 30-second clock fires too rarely for a test to tell it from none by its ticks.
    #[cfg(test)]
    pub(super) fn holds_time(&self) -> (bool, bool) {
        (self.pulse.is_some(), self.clock.is_some())
    }

    /// One recipe's row (`.recipe-row`): its name, summary, per-place lines from the pushed `places`, snapshot status,
    /// prepared-snapshot line, the build it offers, and the helm's words for its last refused build or rebuild.
    /// `time` is the frame's clock and pulse, and `builds` its build buttons.
    fn row(
        &self,
        view: &RecipeView,
        edit_focus: FocusHandle,
        places: &places::Places,
        time: places::RowTime,
        builds: &ShownBuilds,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let palette = theme::palette(cx);
        let name = view.name.clone();
        let (in_flight, refusal) = recipe_work(&name, cx);
        // Besides build refusals, recipe_work can return a save or delete refusal that outlived the editor,
        // such as a delete whose cleanup carries on past the helm's bound (the editor's `leaving` module).
        let refused = refusal.map(|reason| refusal_line(Surface::Settings, &name, reason, cx));
        let edit = {
            let weak = cx.weak_entity();
            let editing = view.clone();
            let edit = Button::new(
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
            });
            edit.focus(&edit_focus)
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
                    // The label sits beside the name it describes and wraps under it when the row is narrow. It is its
                    // own label node: the row stays announced, and found, by the name alone.
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .gap_x(px(8.))
                            .child(
                                div()
                                    .min_w_0()
                                    .font_family(crate::assets::TERMINAL_FONT)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::color(palette.fg_0))
                                    .child(name.clone()),
                            )
                            .children(view.label.as_deref().map(|label| {
                                div()
                                    .min_w_0()
                                    .text_color(theme::color(palette.fg_0))
                                    .child(
                                        HostSentence::new(ElementId::Name(
                                            format!("recipe-label-{name}").into(),
                                        ))
                                        .host(&HostText::from_host(label)),
                                    )
                            })),
                    )
                    .child(
                        div()
                            .text_size(metrics::TEXT_SM)
                            .text_color(theme::color(palette.fg_1))
                            .child(summary_line(view).sentence(format!("recipe-{name}-summary"))),
                    )
                    .children(self.place_lines(view, places, in_flight, time, builds, cx))
                    .children(refused),
            )
            .child(edit)
    }

    /// The rows, the empty line or the loading line, whichever the pushed `catalog` calls for. A catalog the helm could
    /// not read with no rows to keep draws none of them: its reason, drawn below, is the whole story. `time` and `builds`
    /// are as for [`Recipes::row`].
    fn listing(
        &mut self,
        catalog: Option<&Catalog>,
        places: &places::Places,
        time: places::RowTime,
        builds: &ShownBuilds,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        const LOADING: &str = "Loading recipes…";
        match catalog {
            None => Some(
                card::rows(
                    [choices::help(LOADING, cx)
                        .id("recipes-loading")
                        .role(Role::Status)
                        .aria_label(LOADING)],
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
                        .map(|view| {
                            let handle = self.focused_edit.draw(
                                &view.name,
                                self.linked.as_ref(),
                                window,
                                cx,
                            );
                            self.row(view, handle, places, time, builds, cx)
                        })
                        .collect::<Vec<_>>(),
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
        // Before the rows, whose buttons' handlers carry it.
        let builds = self.shown_builds(shown, &places, zone, window, cx);
        let time = places::RowTime { pulse, now, zone };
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
            .children(self.listing(catalog.as_ref(), &places, time, &builds, window, cx))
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
