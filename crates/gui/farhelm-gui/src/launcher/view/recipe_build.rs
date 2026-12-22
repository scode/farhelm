//! Snapshot builds in the launcher's New sandbox: Build snapshot or Retry for every recipe that could run there but has
//! no snapshot yet. R-X40DV, R-B0KFE and R-BVTTT.
//!
//! Such a recipe is disabled in Recipe ("No snapshot yet"), so without this the user had to know to leave for Settings.
//! The build itself is Settings' ([`crate::settings::SnapshotBuild`]): the same request, prerequisites, status, refusal
//! and operation key, so a build started in either place is busy in both. What the launcher adds:
//!
//! - **Separate from the launch.** Only a press of a row's own button builds. Launch, Enter in a field, templates, Clone
//!   and quick launch never do (R-8N38Y). A build never edits the draft, chooses its recipe or launches.
//! - **Build, never Rebuild.** A row is drawn only while the recipe shows no snapshot, and its request says so. If
//!   Settings finishes first, a stale press gets the finished snapshot rather than a second bill (R-327ED).
//! - **Readiness follows the push.** The finished recipe becomes choosable in Recipe because the catalog says it has a
//!   snapshot. The draft is left as it is, and a line tells the user where to choose the recipe.
//! - **Leaving cancels nothing.** The work is the operation store's and the helm's.
//! - **A way to fix what blocks a build.** Settings opens over the launcher, which keeps its draft. When Settings closes,
//!   the launcher reads the account again ([`super::placement::reread_account`]), so a key the user just made counts.

use std::collections::{BTreeSet, HashSet};

use farhelm_proto::RecipePlaceView;
use farhelm_proto::recipes::RecipeView;
use gpui::{
    AnyElement, App, Context, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, Window, div, px,
};

use super::{Launcher, placement};
use crate::components::{Button, HoverHelp, Tier, pulse_opacity};
use crate::environment_ui::{AccountCheck, ProviderUi};
use crate::focus::Mark;
use crate::host_text::HostSentence;
use crate::launcher::request::{Account, Recipes};
use crate::settings::{self, BuildSource, BuildSurface, RecipePlaces, Section, SnapshotBuild};
use crate::theme::{self, metrics};
use crate::{local_time, session, ticker};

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
    /// The Settings button's focus, where closing Settings returns.
    open_settings: FocusHandle,
    _pushed: session::ObservingCurrent,
    _settings_closed: Subscription,
}

impl RecipeBuilds {
    /// Nothing followed yet. From here on the launcher settles refusals whenever it sees a build start, and reads the
    /// account again whenever Settings closes.
    pub(super) fn new(cx: &mut Context<Launcher>) -> Self {
        RecipeBuilds {
            pulse: None,
            building: settings::recipes_building_now(cx),
            followed: BTreeSet::new(),
            open_settings: cx.focus_handle().tab_stop(true),
            _pushed: session::observe_current(cx, |launcher: &mut Launcher, cx| {
                settings::settle_recipe_refusals(&mut launcher.recipe_builds.building, cx)
            }),
            _settings_closed: cx.observe_global::<settings::Closings>(|_, cx| {
                placement::reread_account(cx.weak_entity(), cx)
            }),
        }
    }
}

impl Launcher {
    /// What the launcher's copy of the account says a build still needs. An unreadable account blocks a build with the
    /// read's own words, as it blocks a launch.
    pub(super) fn build_account(&self) -> AccountCheck {
        match &self.account {
            Account::Reading => AccountCheck::Unread,
            Account::Unreadable { reason, .. } => AccountCheck::Refused(reason.clone()),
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

    /// Build snapshot or Retry was pressed for the recipe `name`. The offer is worked out again from the current state,
    /// so a press on an outdated row cannot start what the launcher no longer offers. Every row here is for a recipe with
    /// no snapshot, so the request never replaces one.
    fn build_recipe(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(recipe) = self
            .recipes_to_build(cx)
            .into_iter()
            .find(|recipe| recipe.name == name)
        else {
            return;
        };
        let place = settings::snapshot_place(name, cx);
        if let Some(build) = self.missing_build(&recipe, place.as_ref(), cx) {
            build.start(true, cx);
        }
        cx.notify();
    }

    /// The builds New sandbox offers, under its environment notice, and a line for each build that finished while the
    /// launcher showed it. `None` when there is nothing to build and nothing finished. Call it in every frame, so the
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
        // Before the first push of the places nothing is known about any build, so no row is drawn.
        let recipes = match &places {
            RecipePlaces::Unknown => Vec::new(),
            RecipePlaces::Unreadable(..) | RecipePlaces::Listed(_) => self.recipes_to_build(cx),
        };
        let builds: Vec<(String, SnapshotBuild)> = recipes
            .iter()
            .filter_map(|recipe| {
                let place = settings::snapshot_place(&recipe.name, cx);
                let build = self.missing_build(recipe, place.as_ref(), cx)?;
                Some((recipe.name.clone(), build))
            })
            .collect();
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
        if builds.is_empty() && finished.is_empty() {
            return None;
        }
        let pulse = pulse_opacity(
            self.recipe_builds
                .pulse
                .as_ref()
                .map_or(0, |pulse| pulse.step(cx)),
            palette.status_pulse_min,
        );
        let rows: Vec<AnyElement> = builds
            .iter()
            .map(|(name, build)| self.build_row(name, build, pulse, palette, cx))
            .collect();
        let offers = (!rows.is_empty()).then(|| {
            let opener = self.recipe_builds.open_settings.clone();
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
                .child(
                    div().flex().child(
                        Button::new(
                            "launcher-open-recipes",
                            "Open Settings → Recipes",
                            HoverHelp::tooltip(
                                "Edit recipes and manage their snapshots. Your draft stays here.",
                            ),
                            Role::Button,
                        )
                        .tier(Tier::Neutral)
                        .focus(&opener)
                        .on_click(move |_, window, cx| {
                            let mark = Mark::take(cx);
                            let _ = settings::open_at(Section::Recipes, &opener, &mark, window, cx);
                        }),
                    ),
                )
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
    /// see [`settings::settle_recipe_refusals`].
    fn build_row(
        &self,
        name: &str,
        build: &SnapshotBuild,
        pulse: f32,
        palette: &'static theme::Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        let (in_flight, refusal) = settings::recipe_work(name, cx);
        let weak = cx.weak_entity();
        let pressed = name.to_owned();
        let button = build.button(BuildSurface::Launcher, in_flight, move |_, cx| {
            let _ = weak.update(cx, |launcher, cx| launcher.build_recipe(&pressed, cx));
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
                        settings::recipe_refusal_line(BuildSurface::Launcher, name, &reason, cx)
                    })),
            )
            .children(button.map(|button| div().flex_none().child(button)))
            .into_any_element()
    }
}
