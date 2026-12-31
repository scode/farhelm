//! Each recipe's place rows use the same push, including places with no host.
//!
//! The helm decides visibility (R-JGP9G), freshness and which work is running. Settings never
//! reads the catalog's compatibility fields for those facts. A failed places read replaces
//! the host lines with an error. Keep the last account status so an interrupted build or
//! pending cleanup stays visible while the user retries the read.
//!
//! Host names follow the pushed registry, so naming a place starts no Podman check. A
//! removed host can still have outstanding work or resources to clean up.
//!
//! - **Checks, once per opening.** As the old section did on opening, the section asks the helm, once per opening of
//!   Settings, to check every host that can hold containers (`POST /api/hosts/<id>/podman-probe`, which the helm
//!   answers at once and runs in the background), so a place does not say "this host needs a Podman check" for good.
//!   The checks' outcomes reach the lines through the push (above).
//! - **Rebuild is accepted work** on the recipe's own key, like the row's snapshot build ([`super`], "Builds are
//!   accepted work"): `POST /api/recipes/<name>/rebuild` with the place, answered 202 once the provider admitted or
//!   joined the work, by which time the helm has pushed the place building. Every Rebuild of the recipe is busy while
//!   one is out. A place that is building, unavailable or incompatible with the recipe's base disables its button.
//!   The reason appears in the hover help. An unavailable host's reason is also on the line, beside running work, a
//!   stored build failure or old-image text. A refusal shows under the row, where the key's refusal shows. The words of each state
//!   are the place's provider's ([`crate::environment_ui::ProviderUi::recipe_place`]).

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::recipes::{BuildView, PrepareView, RecipeBase, RecipeView};
use farhelm_proto::ui_channel::{Availability, Collection};
use farhelm_proto::{RecipePlaceView, TensorlakeRecipeDetails};
use gpui::{
    AnyElement, App, Context, Div, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _,
    Window, div, px,
};

use super::build::DrawnRow;
use super::build::NOTHING_BUILT;
use super::{Recipes, ShownBuilds, SnapshotBuild, Surface, choices};
use crate::components::{Button, HoverHelp, Tier};
use crate::environment_ui::{ProviderUi, RecipePlaceUi, RecipePlaceWords};
use crate::host_text::{HostSentence, HostText, duplicate_identity_sentence};
use crate::local_time::{self, Zone};
use crate::operations::{Command, OpKey, Work};
use crate::session;
use crate::theme::{self, metrics};

/// `.recipe-row-status`'s gap between a place's words and its Rebuild.
const PLACE_GAP: f32 = 6.;

/// `POST /api/recipes/<name>/rebuild` with `place` in its body: rebuild the recipe at that place, or join the work
/// running there. Named in a wordless refusal by its route, the recipe's name being the user's own.
fn rebuild_command(name: &str, place: farhelm_proto::Place) -> Result<Command, PathError> {
    let path = ApiPath::api(&["recipes", name, "rebuild"])?;
    let shown = format!("POST {}", path.as_str());
    // Turning a place into JSON cannot fail (a tagged enum of an integer); if it ever did, the request would go without
    // a body and the helm would refuse it with its own words.
    let body = serde_json::to_value(place)
        .ok()
        .map(|place| serde_json::json!({ "place": place }));
    Ok(Command::new(Work::Save, Method::Post, path, body, shown))
}

/// The pushed places as the store holds them now, taken once per draw and shared by every row.
pub(crate) enum Places {
    /// No snapshot installed the collection yet (or the window is inert): every row says it is reading.
    Unknown,
    /// Keep the last account status visible during a failed refresh.
    Unreadable(HostText, Vec<RecipePlaceView>),
    /// Every recipe's places, in the helm's order.
    Listed(Vec<RecipePlaceView>),
}

/// The pushed places now ([`Places`]).
pub(crate) fn places(cx: &App) -> Places {
    let Some(store) = session::current_store(cx) else {
        return Places::Unknown;
    };
    let collections = store.read(cx).collections();
    let rows = || {
        collections
            .ordered::<RecipePlaceView>()
            .into_iter()
            .cloned()
            .collect()
    };
    match collections
        .meta(Collection::RecipePlaces)
        .map(|meta| &meta.availability)
    {
        None => Places::Unknown,
        Some(Availability::Unavailable { error }) => {
            Places::Unreadable(HostText::from_host(error.as_str()), rows())
        }
        Some(Availability::Available) => Places::Listed(rows()),
    }
}

/// The recipe `name`'s row at the account that holds its snapshots, as last pushed, or `None` without one. A row kept
/// across a failed refresh counts, as it does when it is drawn.
pub(crate) fn snapshot_place(name: &str, cx: &App) -> Option<RecipePlaceView> {
    let (Places::Listed(places) | Places::Unreadable(_, places)) = places(cx) else {
        return None;
    };
    places.into_iter().find(|place| {
        place.recipe == name
            && match ProviderUi::recipe_place(&place.details) {
                RecipePlaceUi::Snapshots(_) => true,
                RecipePlaceUi::Image(_) => false,
            }
    })
}

/// Clear a refusal only on a new build. The account's shared building
/// flag includes lazy preparation, which says nothing about a refused
/// Build snapshot. An unreadable push leaves the previous starts intact.
pub(super) fn building_places(cx: &App) -> Option<std::collections::HashSet<super::Source>> {
    let Places::Listed(places) = places(cx) else {
        return None;
    };
    Some(
        places
            .into_iter()
            .filter(|place| match ProviderUi::recipe_place(&place.details) {
                RecipePlaceUi::Snapshots(details) => {
                    matches!(details.build, BuildView::Building { .. })
                }
                RecipePlaceUi::Image(_) => place.building,
            })
            .map(|place| (place.recipe, place.place))
            .collect(),
    )
}

/// All the lines in one frame use the same clock and pulse.
#[derive(Clone, Copy)]
pub(super) struct RowTime {
    pub(super) pulse: f32,
    pub(super) now: Option<i64>,
    pub(super) zone: Zone,
}

impl Places {
    /// The recipe `name`'s row at the account that holds its snapshots, with its details.
    fn account(&self, name: &str) -> Option<(&RecipePlaceView, &TensorlakeRecipeDetails)> {
        let places = match self {
            Self::Unknown => return None,
            Self::Listed(places) | Self::Unreadable(_, places) => places,
        };
        places
            .iter()
            .filter(|place| place.recipe == name)
            .find_map(|place| match ProviderUi::recipe_place(&place.details) {
                RecipePlaceUi::Snapshots(details) => Some((place, details)),
                RecipePlaceUi::Image(_) => None,
            })
    }

    /// Whether the recipe `name`'s snapshot lines are drawn, with any build button. Not before the first push. After a
    /// failed read only beside a kept row, since the absence of one is then no evidence that the recipe has never been
    /// built.
    fn snapshot_shown(&self, name: &str) -> bool {
        match self {
            Self::Unknown => false,
            Self::Listed(_) => true,
            Self::Unreadable(..) => self.account(name).is_some(),
        }
    }

    /// Hold the pulse and age clock only for lines that will be drawn.
    /// Image rows show fixed timestamps and have no running dot.
    pub(super) fn timing(&self, shown: &[RecipeView]) -> (bool, bool) {
        let places = match self {
            Self::Unknown => return (false, false),
            Self::Listed(places) | Self::Unreadable(_, places) => places,
        };
        let (mut running, mut ages) = (false, false);
        for place in places {
            match ProviderUi::recipe_place(&place.details) {
                RecipePlaceUi::Snapshots(details) => {
                    if let Some(recipe) = shown.iter().find(|recipe| recipe.name == place.recipe) {
                        running |= matches!(details.build, BuildView::Building { .. })
                            || matches!(details.preparation, PrepareView::Preparing { .. });
                        ages |= super::prepared::shows_age(recipe, details);
                    }
                }
                RecipePlaceUi::Image(_) => {}
            }
        }
        (running, ages)
    }
}

impl Recipes {
    /// Rebuild `name` at `place` under the recipe's key. Does nothing while the recipe already has work in flight, when
    /// every Rebuild of it is drawn busy. An accepted rebuild needs nothing more here: the helm has pushed the place
    /// building by the time it replies. A refusal is the store's to keep on the key, where the row shows it.
    fn rebuild(&mut self, name: &str, place: farhelm_proto::Place, cx: &mut Context<Self>) {
        let Some(operations) = session::current_operations(cx) else {
            return;
        };
        let command = match rebuild_command(name, place) {
            Ok(command) => command,
            Err(error) => {
                tracing::debug!(?error, "recipe rebuild not built");
                return;
            }
        };
        let started = operations.update(cx, |operations, cx| {
            operations.start(&OpKey::recipe(name), command, cx, |_, _| {})
        });
        if let Err(not_started) = started {
            tracing::debug!(name, ?not_started, "recipe rebuild not started");
        }
        cx.notify();
    }

    /// The snapshot build of `recipe`, given what the push says about its places.
    fn snapshot_build(
        &self,
        recipe: &RecipeView,
        places: &Places,
        zone: Zone,
        cx: &App,
    ) -> SnapshotBuild {
        SnapshotBuild::new(
            recipe,
            places.account(&recipe.name).map(|(place, _)| place),
            &self.account_check(cx),
            zone,
        )
    }

    /// The snapshot of the rows of `shown` and the build buttons they are about to draw ([`ShownBuilds`]).
    pub(super) fn shown_builds(
        &self,
        shown: &[RecipeView],
        places: &Places,
        zone: Zone,
        window: &mut Window,
        cx: &mut App,
    ) -> ShownBuilds {
        let drawn = shown
            .iter()
            .map(|recipe| {
                if !places.snapshot_shown(&recipe.name) {
                    return DrawnRow::without_build(&recipe.name);
                }
                let (in_flight, _) = super::recipe_work(&recipe.name, cx);
                self.snapshot_build(recipe, places, zone, cx)
                    .drawn(Surface::Settings, in_flight)
            })
            .collect();
        ShownBuilds::capture(Surface::Settings, drawn, window, cx)
    }

    /// Keep the account's two status regions and action together after
    /// the host lines. A place only needs a host in the image layout.
    pub(super) fn place_lines(
        &self,
        recipe: &RecipeView,
        places: &Places,
        in_flight: bool,
        time: RowTime,
        builds: &ShownBuilds,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let name = recipe.name.as_str();
        let mut lines = Vec::new();
        let stale = matches!(places, Places::Unreadable(..));
        let listed = match places {
            Places::Unknown => {
                return vec![
                    choices::outcome_line(
                        format!("recipe-{name}-places-reading"),
                        Role::Status,
                        theme::color(theme::palette(cx).fg_1),
                    )
                    .aria_label("Checking recipe builds…")
                    .child("Checking recipe builds…")
                    .into_any_element(),
                ];
            }
            Places::Unreadable(reason, kept) => {
                lines.push(
                    choices::failure_outcome(format!("recipe-{name}-places-error"), reason, cx)
                        .into_any_element(),
                );
                kept
            }
            Places::Listed(places) => places,
        };
        for place in listed.iter().filter(|place| place.recipe == name) {
            match ProviderUi::recipe_place(&place.details) {
                RecipePlaceUi::Snapshots(_) => {}
                RecipePlaceUi::Image(words) => {
                    if !stale
                        && let Some(line) =
                            self.image_line(place, words, &recipe.base, in_flight, time.zone, cx)
                    {
                        lines.push(line.into_any_element());
                    }
                }
            }
        }
        if places.snapshot_shown(name) {
            lines.extend(self.snapshot_lines(recipe, places, in_flight, time, builds, cx));
        }
        lines
    }

    /// Explain prerequisites and unsupported bases even without an account
    /// entry. An absent entry never enables Build.
    ///
    /// `builds` holds the frame's build buttons, which decide whether a press counts.
    fn snapshot_lines(
        &self,
        view: &RecipeView,
        places: &Places,
        in_flight: bool,
        time: RowTime,
        builds: &ShownBuilds,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let RowTime { pulse, now, zone } = time;
        let name = &view.name;
        let details = places
            .account(name)
            .map_or(&NOTHING_BUILT, |(_, details)| details);
        let build = self.snapshot_build(view, places, zone, cx);
        let snapshot = build.region(Surface::Settings, pulse, cx);
        // `.recipe-row-prepared`: preparation is a status region of its own, apart from the build, as in the old row.
        let mut prepared = super::prepared::prepared_status(view, details, now, zone);
        super::at_snapshot_place(&mut prepared);
        let prepared_sentence = prepared.sentence(format!("recipe-{name}-prepared-line"));
        let prepared = div()
            .id(ElementId::Name(format!("recipe-{name}-prepared").into()))
            .role(Role::Status)
            .aria_label(SharedString::from(format!(
                "Preparation of {name}: {}",
                prepared_sentence.accessible_name()
            )))
            .min_w_0()
            .child(super::status_line(
                &prepared,
                prepared.tone,
                prepared_sentence,
                pulse,
                cx,
            ));
        let weak = cx.weak_entity();
        let (building, builds) = (name.to_owned(), builds.clone());
        let actions = build
            .button(Surface::Settings, in_flight, move |_, cx| {
                let Some(shown_missing) = builds.pressed(&building, cx) else {
                    return;
                };
                let _ = weak.update(cx, |section, cx| {
                    section.build(&building, shown_missing, cx)
                });
            })
            .map(|button| {
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(super::ACTIONS_GAP))
                    .mt(px(super::ACTIONS_MARGIN))
                    .child(button)
                    .children(build.hint(Surface::Settings, cx))
            });

        let mut lines = vec![snapshot.into_any_element(), prepared.into_any_element()];
        lines.extend(actions.map(IntoElement::into_any_element));
        lines
    }

    /// Image history can outlive the host. Its stable ID still names the
    /// row while cleanup is pending, even after the registry drops its name.
    ///
    /// Running work comes first. The helm keeps sending why the image is old, or
    /// how the last attempt failed, while the work that replaces the image runs,
    /// so those are left out until it ends.
    ///
    /// The build history can explain unfinished work even after a base
    /// change. Keep the reason the host or base can't be used alongside it
    /// so the user knows why Rebuild is unavailable.
    fn image_line(
        &self,
        place: &RecipePlaceView,
        words: RecipePlaceWords,
        base: &RecipeBase,
        in_flight: bool,
        zone: Zone,
        cx: &Context<Self>,
    ) -> Option<Stateful<Div>> {
        let palette = theme::palette(cx);
        let kind = place.place.provider();
        let provider = ProviderUi(kind);
        // Per-host history survives a base switch. Fresh images on that host
        // don't make the new base runnable there.
        let base_supported = base.supports(kind);
        let at = place.place.host()?;
        let id = format!("recipe-{}-place-{at}", place.recipe);
        // A duplicate ID is already escaped in the plain refusal. Keep it out of the
        // string comparisons and compose the same sentence into the row and the help.
        let duplicate = place.duplicate_identity.as_ref().map(|duplicate| {
            duplicate_identity_sentence(
                ElementId::Name(format!("{id}-rebuild-help").into()),
                duplicate,
            )
        });
        let can_rebuild = !place.building
            && place.unavailable_reason.is_none()
            && duplicate.is_none()
            && base_supported;
        let name = crate::hosts::identity::place_name(at, "Removed host", cx);
        let mut sentence = HostSentence::new(ElementId::Name(id.clone().into()))
            .host(&name)
            .text(" · ");
        // A failed check can be both the last failure and the reason the host is unavailable. The refusal then
        // begins with the failure's words, sometimes with more after them. Conversely, a build failure may
        // already end with the refusal after the step name. Keep the fuller explanation in either case.
        let refusal = place
            .unavailable_reason
            .as_ref()
            .filter(|_| duplicate.is_none());
        // The job records the short check error. If the host also supplied its cause, expand just
        // that error in place so the step stays attached to it.
        let expanded = place
            .reason
            .as_ref()
            .zip(refusal)
            .and_then(|(failure, why)| {
                let (step, short) = failure.split_once(": ")?;
                (!short.is_empty() && why.starts_with(short)).then(|| format!("{step}: {why}"))
            });
        let own = expanded
            .as_ref()
            .or(place.reason.as_ref())
            // The live check explains the same conflict with the ID. Keep
            // any distinct job failure, including one that names a step.
            .filter(|own| {
                duplicate.is_none() || own.as_str() != farhelm_proto::ui_channel::DUPLICATE_NOTICE
            })
            .filter(|own| !refusal.is_some_and(|refusal| refusal.starts_with(own.as_str())));
        // The reasons and the step are the helm's words (a host's Podman check, a failed build), which may quote a host.
        let add = |sentence: HostSentence, part: Option<&String>| match part {
            Some(part) => sentence
                .text(" · ")
                .host(&HostText::from_host(part.clone())),
            None => sentence,
        };
        sentence = if place.building {
            let sentence = add(sentence.text(words.building), place.step.as_ref());
            add(sentence, refusal)
        } else {
            let sentence = match own.or(refusal) {
                Some(reason) if !base_supported => sentence
                    .host_lines(&HostText::from_host(reason.clone()))
                    .text(" · ")
                    .text(provider.recipe_base_unsupported()),
                Some(reason) => sentence.host_lines(&HostText::from_host(reason.clone())),
                None if !base_supported => sentence.text(provider.recipe_base_unsupported()),
                None if duplicate.is_some() => sentence,
                None if place.ready => sentence.text(words.ready),
                None => sentence.text(words.not_built),
            };
            let extra = own.and_then(|failure| {
                refusal.filter(|why| !why.is_empty() && !failure.ends_with(why.as_str()))
            });
            let sentence = add(sentence, extra);
            add(sentence, place.step.as_ref())
        };
        if let Some(reason) = &duplicate {
            if place.building || own.is_some() || !base_supported || place.step.is_some() {
                sentence = sentence.text(" · ");
            }
            sentence = sentence.line(&reason.clone().into());
        }
        // Preparation can be months newer than the agents. Keep their
        // versions next to the build that installed them (R-7Y32C).
        if let Some(at) = place.built_at {
            sentence = sentence.text(format!(" · Built {}", local_time::stamp(at, zone)));
        }
        for version in ProviderUi::image_versions(&place.details) {
            sentence = sentence.text(" · ").host(&version);
        }
        if let Some(at) = place.prepared_at {
            sentence = sentence.text(format!(" · Prepared {}", local_time::stamp(at, zone)));
        }
        // A renewal after a recipe edit still uses the old base and packages.
        if let Some(change) = ProviderUi::recipe_change(&place.details, can_rebuild) {
            sentence = sentence.text(format!(" · {change}"));
        }
        if place.cleanup_pending {
            sentence = sentence.text(format!(" · {}", words.cleanup_pending));
        }
        let weak = cx.weak_entity();
        let (recipe, target) = (place.recipe.clone(), place.place);
        let rebuild_name = HostSentence::new(ElementId::Name(format!("{id}-rebuild-name").into()))
            .text(format!("Rebuild {} on ", place.recipe))
            .host(&name)
            .accessible_name();
        let rebuild_help = match (duplicate, refusal) {
            (Some(sentence), _) => HoverHelp::paragraphs([sentence]),
            (None, None) => HoverHelp::tooltip(if base_supported {
                words.rebuild_help
            } else {
                provider.recipe_base_unsupported()
            }),
            (None, Some(reason)) => HoverHelp::sentence(
                HostSentence::new(ElementId::Name(format!("{id}-rebuild-help").into()))
                    .host(&HostText::from_host(reason.clone())),
            ),
        };
        let rebuild = Button::new(
            format!("recipe-rebuild-{}-{at}", place.recipe),
            "Rebuild",
            rebuild_help.beside_list(false),
            Role::Button,
        )
        .accessible_name(rebuild_name)
        .tier(Tier::Neutral)
        .disabled(!can_rebuild)
        .busy(in_flight)
        .on_click(move |_, _, cx| {
            let _ = weak.update(cx, |section, cx| section.rebuild(&recipe, target, cx));
        });
        // Reserve the 65 px neutral Rebuild button and the gap in the text column.
        // Giving the padding back as margin keeps the action in flow without sizing
        // probes shaping every host's status again (R-44AXK).
        let reserved = px(65. + PLACE_GAP);
        let line = div()
            .id(ElementId::Name(id.into()))
            .role(Role::Status)
            .aria_label(sentence.accessible_name())
            .flex()
            .items_center()
            .justify_between()
            .gap(px(PLACE_GAP))
            .min_w_0()
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(palette.fg_1))
            .child(
                div()
                    .w_full()
                    .flex_none()
                    .pr(reserved)
                    .mr(-reserved)
                    .child(sentence),
            )
            .child(div().flex_none().child(rebuild));
        Some(line)
    }
}
