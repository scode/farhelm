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
    self, BuildSource, BuildSurface, Link, RecipePlaces, ShownBuilds, SnapshotBuild,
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
    /// Groups the build buttons without adding a Tab stop. A push can complete a build in the same frame
    /// that a template removes an unrelated focused control.
    rows: FocusHandle,
    /// Keep a safe landing even with every snapshot ready, once a build row or a Settings button goes away.
    keep_open_settings: bool,
    /// The Settings button's focus, where closing Settings returns.
    pub(super) open_settings: FocusHandle,
    _pushed: session::ObservingCurrent,
    _settings_closed: Subscription,
}

impl RecipeBuilds {
    /// The launcher is no longer drawn, so let the running pulse go: only drawing reconsiders it.
    pub(super) fn hidden(&mut self) {
        self.pulse = None;
    }

    /// Nothing followed yet. From here on the launcher settles refusals whenever it sees a build start (and a container
    /// host's lingering refusal as its check changes), names fallbacks for disappearing controls (R-RW94D)
    /// and catches up whenever Settings closes
    /// ([`Launcher::settings_closed`]). This is also the launcher's store observer for the launch slot. A
    /// reset replaces the store, so the slot's contents can cease to apply without a change to the slot itself.
    pub(super) fn new(window: &Window, cx: &mut Context<Launcher>) -> Self {
        let window = window.window_handle();
        RecipeBuilds {
            pulse: None,
            building: settings::recipes_building_now(cx),
            followed: BTreeSet::new(),
            drawn: Vec::new(),
            rows: cx.focus_handle(),
            keep_open_settings: false,
            open_settings: cx.focus_handle().tab_stop(true),
            _pushed: session::observe_current(cx, move |launcher: &mut Launcher, cx| {
                launcher.follow_launch(cx);
                settings::settle_recipe_refusals(&mut launcher.recipe_builds.building, cx);
                settings::lingering::settle_refusals(cx);
                launcher.a_build_row_went(window, cx);
                launcher.check_settings_buttons(window, cx);
                launcher.check_lingering_button(window, cx);
            }),
            _settings_closed: cx.observe_global::<settings::Closings>(move |launcher, cx| {
                launcher.settings_closed(window, cx)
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
        zone: local_time::Zone,
    ) -> Option<SnapshotBuild> {
        let build = SnapshotBuild::new(recipe, place, &self.build_account(), zone);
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
    ///
    /// Only a draw can refresh the platform zone (R-Z8AEY). Defer that read so ordinary host launches skip it.
    fn missing_builds(
        &self,
        cx: &App,
        zone: impl FnOnce(&App) -> local_time::Zone,
    ) -> Vec<(String, SnapshotBuild)> {
        let recipes = match settings::recipe_places(cx) {
            RecipePlaces::Unknown => Vec::new(),
            RecipePlaces::Unreadable(..) | RecipePlaces::Listed(_) => self.recipes_to_build(cx),
        };
        if recipes.is_empty() {
            return Vec::new();
        }
        // Two failures in the same draw must agree on the zone even if a refresh comes due between rows (R-Y3VKS).
        let zone = zone(cx);
        recipes
            .into_iter()
            .filter_map(|recipe| {
                let place = settings::snapshot_place(&recipe.name, cx);
                let build = self.missing_build(&recipe, place.as_ref(), zone)?;
                Some((recipe.name, build))
            })
            .collect()
    }

    /// After a push: if it takes away a row that is on screen, as a finished build does, name the Settings button as
    /// where focus goes should it have been on that row (R-KR9GC, R-RW94D). A user who built with Enter has their
    /// finger on the key that launches from almost everything near the row, and a build must never lead to a launch
    /// (R-X40DV).
    ///
    /// Only ask once per row. A later push unrelated to the build shouldn't replace another recovery preference.
    fn a_build_row_went(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        // Switching away from New sandbox retires the whole section. A push before the next draw must
        // leave the template's choice of focus intact (R-ESBSE).
        if self.recipe_builds.drawn.is_empty() || self.build_notice().is_none() {
            return;
        }
        // Focus recovery uses only the names. The formatted times are discarded.
        let offered = self.missing_builds(cx, |_| local_time::Zone::UTC);
        let before = self.recipe_builds.drawn.len();
        self.recipe_builds
            .drawn
            .retain(|drawn| offered.iter().any(|(name, _)| name == drawn));
        if self.recipe_builds.drawn.len() == before {
            return;
        }
        self.prefer_safe_control(window, cx);
    }

    /// The same gate for drawing the snapshot section and offering its Settings button as a focus target.
    fn build_notice(&self) -> Option<&'static str> {
        ProviderUi(self.draft.target.as_ref()?.provider()).build_notice()
    }

    /// A template that keeps New sandbox cannot remove Build or the account setup line. If one of those
    /// loses focus before the next draw, an update did it (R-X40DV). The update and a template waiting
    /// for the catalog can arrive in either order, so both use the same test before naming a fallback.
    pub(super) fn template_keeps_build_controls(&self, window: &Window, cx: &App) -> bool {
        self.build_notice().is_some()
            && (self.open_setup.is_focused(window)
                || self.recipe_builds.rows.contains_focused(window, cx))
    }

    /// A build or Settings button is going away. Keep the snapshot section's Settings button available as
    /// a safe landing even after the last build finishes (R-9BKQW).
    pub(super) fn prefer_safe_control(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        if self.layer.is_none() {
            return;
        }
        let builds = self.build_notice().is_some();
        let target = if builds {
            self.recipe_builds.keep_open_settings = true;
            &self.recipe_builds.open_settings
        } else {
            &self.cancel_focus
        };
        cx.notify();
        self.recover_disappeared_control(target, window, cx);
    }

    /// Prefer `target` only if the focused control goes away. The mark dates the removal, which can be
    /// minutes after the press. While covered, name the fallback for the return instead (R-RW94D).
    /// A launcher hidden for its own launch has no open layer and asks for nothing.
    pub(super) fn recover_disappeared_control(
        &self,
        target: &FocusHandle,
        window: AnyWindowHandle,
        cx: &mut App,
    ) {
        let Some(layer) = self.layer else {
            return;
        };
        let _ = window.update(cx, |_, window, cx| {
            if layers::top_layer(window, cx) == Some(layer) {
                // The template already named search (R-ESBSE) or its own tab's safe control (R-0ECGQ).
                if self.template_awaits_draw && !self.template_keeps_build_controls(window, cx) {
                    return;
                }
                focus::recover_in_layer_to(target, &Mark::take(cx), window, cx);
            } else {
                layers::return_instead_to(layer, target, window, cx);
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
        // The press checks eligibility and discards the status text (R-Z8AEY).
        if let Some(build) = self.missing_build(&recipe, place.as_ref(), local_time::Zone::UTC) {
            build.start(shown_missing, cx);
        }
        cx.notify();
    }

    /// The builds New sandbox offers, under its environment notice, and a line for each build that finished while the
    /// launcher showed it. Keep the Settings button alone when needed for focus recovery. Call it in every frame, so the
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
        let builds = self.missing_builds(cx, local_time::zone);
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
        let notice = self.build_notice()?;
        let finished = self.finished_builds(cx);
        if self.empty_recipes(cx).is_some()
            || (builds.is_empty() && finished.is_empty() && !self.recipe_builds.keep_open_settings)
        {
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
                    focus::track(div(), &self.recipe_builds.rows, focus::OnPress::Keep)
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
        let open_settings = self.recipes_button(cx);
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

    /// The empty catalog and snapshot section share a single safe focus target.
    /// Both stay guarded while the hook setup answer is being saved.
    pub(super) fn recipes_button(&self, cx: &Context<Self>) -> Button {
        let opener = self.recipe_builds.open_settings.clone();
        Button::new(
            "launcher-open-recipes",
            Link::Recipes.label(),
            HoverHelp::tooltip("Create or edit recipes. Your draft stays here."),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .focus(&opener)
        // An existing build can keep running, but Settings must not cover a save error.
        .busy(self.hook_save_holds_form(cx))
        .on_click(super::on_launcher(
            cx.weak_entity(),
            move |_, window, cx| {
                let mark = Mark::take(cx);
                let _ = Link::Recipes.open(&opener, &mark, window, cx);
            },
        ))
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
