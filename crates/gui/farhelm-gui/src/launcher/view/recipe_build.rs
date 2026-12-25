//! Snapshot builds in the launcher's New sandbox: Build snapshot or Retry for every recipe that could run there but has
//! no snapshot yet. R-X40DV, R-B0KFE and R-BVTTT.
//!
//! Such a recipe is disabled in Recipe ("No snapshot yet"), so without this the user had to know to leave for Settings.
//! The build itself is Settings' ([`crate::settings::SnapshotBuild`]): the same request, prerequisites, status, refusal
//! and operation key, so a build started in either place is busy in both. What the launcher adds:
//!
//! - **Separate from the launch.** Only a press of a row's own button builds. Launch, Enter in a field, templates, Clone
//!   and quick launch never do (R-8N38Y). A build never edits the draft, chooses its recipe or launches. The press
//!   counts only if the button was on screen when it began ([`ShownBuilds`]): a build that fails turns its button into
//!   Retry, and one that finishes moves the next recipe's button up, and neither may take a press meant for what was
//!   there before.
//! - **Build, never Rebuild.** A row is drawn only while the recipe shows no snapshot, and its request says so. If
//!   Settings finishes first, a stale press gets the finished snapshot rather than a second bill (R-327ED).
//! - **Readiness follows the push.** The finished recipe becomes choosable in Recipe because the catalog says it has a
//!   snapshot. The draft is left as it is, and a line tells the user where to choose the recipe.
//! - **A finished build leaves focus somewhere safe.** Its button goes, perhaps with focus on it, and the closest
//!   control can be Launch or a field whose Enter launches, where pressing Enter once more would start a sandbox. Focus
//!   goes to the Settings button instead, which stays from then on ([`Launcher::a_build_row_went`]).
//! - **Leaving cancels nothing.** The work is the operation store's and the helm's.
//! - **A way to fix what blocks a build.** Settings opens over the launcher, which keeps its draft. When Settings closes,
//!   the launcher reads the account again ([`Launcher::settings_closed`]), so a key the user just made counts.

use std::collections::{BTreeSet, HashSet};

use farhelm_proto::RecipePlaceView;
use farhelm_proto::recipes::RecipeView;
use gpui::{
    AnyElement, AnyWindowHandle, App, Context, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Subscription, Window, div, px,
};

use super::Launcher;
use crate::components::{Button, HoverHelp, Tier, pulse_opacity};
use crate::environment_ui::{AccountCheck, ProviderUi};
use crate::focus::{self, Mark};
use crate::host_text::HostSentence;
use crate::launcher::request::{Account, Recipes};
use crate::settings::{
    self, BuildSource, BuildSurface, RecipePlaces, Section, ShownBuilds, SnapshotBuild,
};
use crate::theme::{self, metrics};
use crate::{layers, local_time, session, ticker};

/// The gap between the rows, the notice and the Settings button.
const PART_GAP: f32 = 8.;
/// The gap between a row's name, status and remedy.
const LINE_GAP: f32 = 2.;

/// What the launcher keeps for its snapshot builds. Everything it shows about a build is read from the store as it draws.
pub(super) struct RecipeBuilds {
    /// The running dot's pulse, held only while a drawn row is building in an active window.
    pulse: Option<ticker::Pulsing>,
    /// The places the pushed state showed building when refusals were last settled
    /// ([`settings::settle_recipe_refusals`]).
    building: HashSet<BuildSource>,
    /// The recipes whose build this launcher showed running. Their rows go when they finish, so this is how the
    /// launcher still says that one did.
    followed: BTreeSet<String>,
    /// The recipes whose rows the last frame drew and no push has taken away since, so a push can tell that one of them
    /// is about to go.
    drawn: Vec<String>,
    /// Whether a drawn row has gone since the launcher opened. The Settings button then stays without any row, because
    /// it is where focus goes when a row takes it along.
    row_went: bool,
    /// The Settings button's focus, where closing Settings returns.
    open_settings: FocusHandle,
    _pushed: session::ObservingCurrent,
    _settings_closed: Subscription,
}

impl RecipeBuilds {
    /// The launcher is no longer drawn, so let the running pulse go: only drawing reconsiders it.
    pub(super) fn hidden(&mut self) {
        self.pulse = None;
    }

    /// Nothing followed yet. From here on the launcher settles refusals whenever it sees a build start (and a container
    /// host's refused lingering once that host stops warning), and catches up whenever Settings closes
    /// ([`Launcher::settings_closed`]).
    pub(super) fn new(window: &Window, cx: &mut Context<Launcher>) -> Self {
        let window = window.window_handle();
        RecipeBuilds {
            pulse: None,
            building: settings::recipes_building_now(cx),
            followed: BTreeSet::new(),
            drawn: Vec::new(),
            row_went: false,
            open_settings: cx.focus_handle().tab_stop(true),
            _pushed: session::observe_current(cx, move |launcher: &mut Launcher, cx| {
                settings::settle_recipe_refusals(&mut launcher.recipe_builds.building, cx);
                settings::lingering::settle_refusals(cx);
                launcher.a_build_row_went(window, cx);
            }),
            _settings_closed: cx
                .observe_global::<settings::Closings>(|launcher, cx| launcher.settings_closed(cx)),
        }
    }
}

impl Launcher {
    /// What the launcher's copy of the account says a build still needs. An unreadable account blocks a build with the
    /// read's own words, as it blocks a launch.
    pub(super) fn build_account(&self) -> AccountCheck {
        match &self.account {
            Account::Reading => AccountCheck::Unread,
            Account::Unreadable(reason) => AccountCheck::Refused(reason.clone()),
            Account::Read(account) => account.check(),
        }
    }

    /// The build of `recipe` with its pushed row `place`, or `None` when the account already holds a snapshot. The
    /// catalog and the places are pushed separately, and a row must not offer to replace a snapshot in between.
    fn missing_build(
        &self,
        recipe: &RecipeView,
        place: Option<&RecipePlaceView>,
        cx: &App,
    ) -> Option<SnapshotBuild> {
        let build = SnapshotBuild::new(recipe, place, &self.build_account(), local_time::zone(cx));
        build.missing().then_some(build)
    }

    /// The recipes the draft's new environment could use once they are built, in the catalog's order. None on an
    /// existing host.
    fn recipes_to_build(&self, cx: &App) -> Vec<RecipeView> {
        let Some(target) = &self.draft.target else {
            return Vec::new();
        };
        let provider = ProviderUi(target.provider());
        match Recipes::of(self.store.read(cx).collections()) {
            Recipes::Listed(recipes) => recipes
                .into_iter()
                .filter(|recipe| provider.needs_snapshot(recipe))
                .collect(),
            Recipes::Loading | Recipes::Unreadable(_) => Vec::new(),
        }
    }

    /// The builds on offer now, by recipe. None before the first push of the places, when nothing is known about any.
    fn missing_builds(&self, cx: &App) -> Vec<(String, SnapshotBuild)> {
        let recipes = match settings::recipe_places(cx) {
            RecipePlaces::Unknown => Vec::new(),
            RecipePlaces::Unreadable(..) | RecipePlaces::Listed(_) => self.recipes_to_build(cx),
        };
        recipes
            .into_iter()
            .filter_map(|recipe| {
                let place = settings::snapshot_place(&recipe.name, cx);
                let build = self.missing_build(&recipe, place.as_ref(), cx)?;
                Some((recipe.name, build))
            })
            .collect()
    }

    /// After a push: if it takes away a row that is on screen, as a finished build does, name the Settings button as
    /// where focus goes should it have been on that row (R-KR9GC, R-RW94D). A user who built with Enter has their
    /// finger on the key that launches from almost everything near the row, and a build must never lead to a launch
    /// (R-X40DV).
    ///
    /// The mark is taken now, not when the user pressed Build, minutes ago. This never takes focus from a control that
    /// is still there, so whatever they did since cannot make it wrong, and the coordinator drops it after one frame.
    ///
    /// The window holds one such preference and a newer one replaces it, so this speaks up once per row and asks for it
    /// only while this launcher is the layer in front. A covered launcher still gets every push, and must not replace
    /// what the dialog in front asked for. It asks instead that closing the dialog or menu over it not leave focus to
    /// chance if the row is where focus came from ([`layers::return_instead_to`]): Settings opened while a build runs is
    /// the likely case. A launcher hidden for its launch has no open layer, and asks for nothing.
    fn a_build_row_went(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        if self.recipe_builds.drawn.is_empty() {
            return;
        }
        let offered = self.missing_builds(cx);
        let before = self.recipe_builds.drawn.len();
        self.recipe_builds
            .drawn
            .retain(|drawn| offered.iter().any(|(name, _)| name == drawn));
        if self.recipe_builds.drawn.len() == before {
            return;
        }
        self.recipe_builds.row_went = true;
        cx.notify();
        let Some(layer) = self.layer else {
            return;
        };
        let (settings, now) = (self.recipe_builds.open_settings.clone(), Mark::take(cx));
        let _ = window.update(cx, |_, window, cx| {
            if layers::top_layer(window, cx) == Some(layer) {
                focus::recover_in_layer_to(&settings, &now, window, cx);
            } else {
                layers::return_instead_to(layer, &settings, window, cx);
            }
        });
    }

    /// Build snapshot or Retry was pressed for the recipe `name`, on a button that was on screen. The offer is worked out
    /// again from the current state, so a press on an outdated row cannot start what the launcher no longer offers. Every
    /// row here is for a recipe with no snapshot, which is what `shown_missing` says, so the request never replaces one.
    fn build_recipe(&mut self, name: &str, shown_missing: bool, cx: &mut Context<Self>) {
        let Some(recipe) = self
            .recipes_to_build(cx)
            .into_iter()
            .find(|recipe| recipe.name == name)
        else {
            return;
        };
        let place = settings::snapshot_place(name, cx);
        if let Some(build) = self.missing_build(&recipe, place.as_ref(), cx) {
            build.start(shown_missing, cx);
        }
        cx.notify();
    }

    /// The builds New sandbox offers, under its environment notice, and a line for each build that finished while the
    /// launcher showed it. `None` when there is nothing to build and no row has gone. Call it in every frame, so the
    /// pulse goes when the rows do.
    pub(super) fn recipe_builds(
        &mut self,
        palette: &'static theme::Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let places = settings::recipe_places(cx);
        let unreadable = match &places {
            RecipePlaces::Unreadable(reason, _) => Some(reason),
            RecipePlaces::Unknown | RecipePlaces::Listed(_) => None,
        };
        let builds = self.missing_builds(cx);
        self.recipe_builds.drawn = builds.iter().map(|(name, _)| name.clone()).collect();
        let running = builds.iter().any(|(_, build)| build.building());
        let pulses = running && ticker::is_active(window, cx);
        if pulses != self.recipe_builds.pulse.is_some() {
            self.recipe_builds.pulse = pulses.then(|| ticker::pulse(window, cx));
        }
        self.recipe_builds.followed.extend(
            builds
                .iter()
                .filter(|(_, build)| build.building())
                .map(|(name, _)| name.clone()),
        );
        let target = self.draft.target.as_ref()?;
        let notice = ProviderUi(target.provider()).build_notice()?;
        let finished = self.finished_builds(cx);
        if builds.is_empty() && finished.is_empty() && !self.recipe_builds.row_went {
            return None;
        }
        let pulse = pulse_opacity(
            self.recipe_builds
                .pulse
                .as_ref()
                .map_or(0, |pulse| pulse.step(cx)),
            palette.status_pulse_min,
        );
        let shown = ShownBuilds::capture(
            BuildSurface::Launcher,
            builds
                .iter()
                .map(|(name, build)| {
                    build.drawn(BuildSurface::Launcher, settings::recipe_work(name, cx).0)
                })
                .collect(),
            window,
            cx,
        );
        let rows: Vec<AnyElement> = builds
            .iter()
            .map(|(name, build)| self.build_row(name, build, &shown, pulse, palette, cx))
            .collect();
        let opener = self.recipe_builds.open_settings.clone();
        let offers = (!rows.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(PART_GAP))
                .children(unreadable.map(|reason| {
                    super::choices::status_line(
                        "launcher-recipe-builds-stale",
                        HostSentence::new("launcher-recipe-builds-stale-words")
                            .text("Couldn't refresh recipe build status, so this may be out of date: ")
                            .host(reason),
                        palette,
                    )
                }))
                .child(
                    div()
                        .id("launcher-recipe-builds")
                        .role(Role::List)
                        .aria_label("Recipes without a snapshot")
                        .flex()
                        .flex_col()
                        .gap(px(PART_GAP))
                        .children(rows),
                )
                .child(
                    div()
                        .id("launcher-recipe-build-notice")
                        .role(Role::Label)
                        .aria_label(notice)
                        .text_size(metrics::TEXT_SM)
                        .text_color(theme::color(palette.fg_2))
                        .child(notice),
                )
        });
        let open_settings = Button::new(
            "launcher-open-recipes",
            "Open Settings → Recipes",
            HoverHelp::tooltip("Edit recipes and manage their snapshots. Your draft stays here."),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .focus(&opener)
        .on_click(move |_, window, cx| {
            let mark = Mark::take(cx);
            let _ = settings::open_at(Section::Recipes, &opener, &mark, window, cx);
        });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(PART_GAP))
                .children(finished.into_iter().map(|name| {
                    let words = SharedString::from(format!(
                        "Snapshot built for {name}. Choose it in Recipe."
                    ));
                    div()
                        .id(SharedString::from(format!("launcher-recipe-{name}-built")))
                        .role(Role::Status)
                        .aria_label(words.clone())
                        .text_size(metrics::TEXT_SM)
                        .text_color(theme::color(palette.fg_1))
                        .child(words)
                }))
                .children(offers)
                .child(div().flex().child(open_settings))
                .into_any_element(),
        )
    }

    /// The recipes whose build finished while this launcher showed it, that the user could choose now and has not.
    fn finished_builds(&self, cx: &App) -> Vec<String> {
        let (Some(target), Recipes::Listed(recipes)) = (
            &self.draft.target,
            Recipes::of(self.store.read(cx).collections()),
        ) else {
            return Vec::new();
        };
        let provider = ProviderUi(target.provider());
        recipes
            .into_iter()
            .filter(|recipe| {
                self.recipe_builds.followed.contains(&recipe.name)
                    && recipe.name != target.recipe()
                    && provider.recipe_pickable(recipe)
            })
            .map(|recipe| recipe.name)
            .collect()
    }

    /// One recipe: its name, its build's status with any remedy and refusal, and the button. A refusal shows until a
    /// build of the recipe is seen to start, as in a Settings that is already open (R-KJ5VF). Opening Settings differs:
    /// see [`settings::settle_recipe_refusals`]. `shown` holds the frame's build buttons, which decide whether a press
    /// counts.
    fn build_row(
        &self,
        name: &str,
        build: &SnapshotBuild,
        shown: &ShownBuilds,
        pulse: f32,
        palette: &'static theme::Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        let (in_flight, refusal) = settings::recipe_work(name, cx);
        let weak = cx.weak_entity();
        let (pressed, shown) = (name.to_owned(), shown.clone());
        let button = build.button(BuildSurface::Launcher, in_flight, move |_, cx| {
            let Some(shown_missing) = shown.pressed(&pressed, cx) else {
                return;
            };
            let _ = weak.update(cx, |launcher, cx| {
                launcher.build_recipe(&pressed, shown_missing, cx)
            });
        });
        div()
            .id(SharedString::from(format!("launcher-recipe-{name}")))
            .role(Role::ListItem)
            .aria_label(SharedString::from(name.to_owned()))
            .flex()
            .items_start()
            .gap(px(PART_GAP))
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
                            .text_size(metrics::TEXT_SM)
                            .text_color(theme::color(palette.fg_0))
                            .child(name.to_owned()),
                    )
                    .child(build.region(BuildSurface::Launcher, pulse, cx))
                    .children(build.hint(BuildSurface::Launcher, cx))
                    .children(refusal.map(|reason| {
                        settings::recipe_refusal_line(BuildSurface::Launcher, name, reason, cx)
                    })),
            )
            .children(button.map(|button| div().flex_none().child(button)))
            .into_any_element()
    }
}
