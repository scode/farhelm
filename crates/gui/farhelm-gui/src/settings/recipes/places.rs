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
//!   The reason appears in the hover help even when the line has a stored build failure to show. A refusal shows under the
//!   row, where the key's refusal shows. The words of each state are the place's provider's
//!   ([`crate::environment_ui::ProviderUi::recipe_place`]).

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::recipes::{BuildView, PrepareView, RecipeBase, RecipeView};
use farhelm_proto::ui_channel::{Availability, Collection, HostView};
use farhelm_proto::{RecipePlaceView, TensorlakeRecipeDetails};
use gpui::{
    AnyElement, App, Context, Div, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _,
    div, px,
};

use super::{Recipes, choices};
use crate::components::{Button, HoverHelp, Tier};
use crate::environment_ui::{ProviderUi, RecipePlaceUi, RecipePlaceWords};
use crate::host_text::{HostSentence, HostText};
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
pub(super) enum Places {
    /// No snapshot installed the collection yet (or the window is inert): every row says it is reading.
    Unknown,
    /// Keep the last account status visible during a failed refresh.
    Unreadable(HostText, Vec<RecipePlaceView>),
    /// Every recipe's places, in the helm's order.
    Listed(Vec<RecipePlaceView>),
}

/// The pushed places now ([`Places`]).
pub(super) fn places(cx: &App) -> Places {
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

    /// Keep the account's two status regions and action together after
    /// the host lines. A place only needs a host in the image layout.
    pub(super) fn place_lines(
        &self,
        recipe: &RecipeView,
        places: &Places,
        in_flight: bool,
        time: RowTime,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let name = recipe.name.as_str();
        let mut lines = Vec::new();
        let stale = matches!(places, Places::Unreadable(..));
        let places = match places {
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
        let mut account = None;
        for place in places.iter().filter(|place| place.recipe == name) {
            match ProviderUi::recipe_place(&place.details) {
                RecipePlaceUi::Snapshots(details) => account = Some((place, details)),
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
        // No retained account after a failed read is not evidence that
        // the recipe has never been built.
        if !stale || account.is_some() {
            lines.extend(self.snapshot_lines(recipe, account, in_flight, time, cx));
        }
        lines
    }

    /// Explain prerequisites and unsupported bases even without an account
    /// entry. An absent entry never enables Build.
    fn snapshot_lines(
        &self,
        view: &RecipeView,
        account: Option<(&RecipePlaceView, &TensorlakeRecipeDetails)>,
        in_flight: bool,
        time: RowTime,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let RowTime { pulse, now, zone } = time;
        let name = &view.name;
        let palette = theme::palette(cx);
        const EMPTY: TensorlakeRecipeDetails = TensorlakeRecipeDetails {
            snapshot: None,
            build: BuildView::Idle,
            prepared: None,
            preparation: PrepareView::Idle,
        };
        let details = account.map_or(&EMPTY, |(_, details)| details);
        let unavailable = account.and_then(|(place, _)| place.unavailable_reason.as_ref());
        let mut status = super::snapshot_status(
            view,
            details,
            account.is_some_and(|(place, _)| place.cleanup_pending),
            zone,
        );
        if let Some(first) = status.lines.first_mut() {
            super::at_snapshot_place(first);
        }
        // The account read and the places push can arrive in either order.
        // Give one set of directions when we know the key is missing, and
        // don't infer a missing key just because the account row is absent.
        let key_set = self.api_key_set(cx);
        let show_key_hint = key_set == Some(false) && unavailable.is_none();
        if let Some(reason) = unavailable {
            status.lines.push(super::Line {
                key: "availability",
                tone: super::Tone::Warning,
                words: vec![super::Words::Host(HostText::from_host(reason.clone()))],
                running: false,
            });
        } else if account.is_none()
            && key_set == Some(true)
            && status.action.is_some()
            && let Some(provider) = ProviderUi::SNAPSHOTS.account_place()
        {
            status.lines.push(super::Line::app(
                "availability",
                super::Tone::Warning,
                format!("The {provider} account is unavailable."),
            ));
        }
        // Each line's sentence is made once: drawn in its line, and named in the region's label below.
        let sentences: Vec<HostSentence> = status
            .lines
            .iter()
            .map(|line| line.sentence(format!("recipe-{name}-snapshot-{}", line.key)))
            .collect();
        let accessible: Vec<String> = sentences
            .iter()
            .map(|sentence| sentence.accessible_name().to_string())
            .collect();
        let lines = status
            .lines
            .iter()
            .zip(sentences)
            .map(|(line, sentence)| super::status_line(line, sentence, pulse, cx));
        // `.recipe-row-snapshot`: one status region per recipe, named for it, so assistive technology reads the whole
        // status as one.
        let snapshot = div()
            .id(ElementId::Name(format!("recipe-{name}-snapshot").into()))
            .role(Role::Status)
            .aria_label(SharedString::from(format!(
                "Snapshot of {name}: {}",
                accessible.join(". ")
            )))
            .flex()
            .flex_col()
            .gap(px(super::LINE_GAP))
            .min_w_0()
            .children(lines);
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
            .child(super::status_line(&prepared, prepared_sentence, pulse, cx));
        let actions = status.action.map(|action| {
            let weak = cx.weak_entity();
            let label = format!("{} for {name}", action.label());
            let building = name.to_owned();
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(super::ACTIONS_GAP))
                .mt(px(super::ACTIONS_MARGIN))
                .child(
                    Button::new(
                        format!("recipe-build-{name}"),
                        action.label(),
                        HoverHelp::tooltip(action.help()).beside_list(false),
                        Role::Button,
                    )
                    .accessible_name(label)
                    .tier(Tier::Neutral)
                    .disabled(key_set != Some(true) || unavailable.is_some() || account.is_none())
                    .busy(in_flight)
                    .on_click(move |_, _, cx| {
                        let _ = weak.update(cx, |section, cx| section.build(&building, cx));
                    }),
                )
                .children(show_key_hint.then(|| {
                    div()
                        .id(ElementId::Name(format!("recipe-{name}-key-hint").into()))
                        .role(Role::Status)
                        .aria_label(super::NO_KEY)
                        .text_size(metrics::TEXT_SM)
                        .text_color(theme::color(palette.fg_2))
                        .child(super::NO_KEY)
                }))
        });

        let mut lines = vec![snapshot.into_any_element(), prepared.into_any_element()];
        lines.extend(actions.map(IntoElement::into_any_element));
        lines
    }

    /// Image history can outlive the host. Its stable ID still names the
    /// row while cleanup is pending, even after the registry drops its name.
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
        let name = place_name(at, cx);
        let mut sentence = HostSentence::new(ElementId::Name(id.clone().into()))
            .host(&name)
            .text(" · ");
        sentence = match place.reason.as_ref().or(place.unavailable_reason.as_ref()) {
            // The helm's reason (a host's Podman check, a failed build), which may quote a host.
            Some(reason) => sentence.host(&HostText::from_host(reason.clone())),
            None if place.building => sentence.text(words.building),
            None if !base_supported => sentence.text(provider.recipe_base_unsupported()),
            None if place.ready => sentence.text(words.ready),
            None => sentence.text(words.not_built),
        };
        if let Some(step) = &place.step {
            sentence = sentence
                .text(" · ")
                .host(&HostText::from_host(step.clone()));
        }
        if let Some(at) = place.prepared_at {
            sentence = sentence.text(format!(" · Prepared {}", local_time::stamp(at, zone)));
        } else if let Some(at) = place.built_at {
            sentence = sentence.text(format!(" · Built {}", local_time::stamp(at, zone)));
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
        let rebuild_help = place.unavailable_reason.as_ref().map_or_else(
            || {
                HoverHelp::tooltip(if base_supported {
                    words.rebuild_help
                } else {
                    provider.recipe_base_unsupported()
                })
            },
            |reason| {
                HoverHelp::sentence(
                    HostSentence::new(ElementId::Name(format!("{id}-rebuild-help").into()))
                        .host(&HostText::from_host(reason.clone())),
                )
            },
        );
        let rebuild = Button::new(
            format!("recipe-rebuild-{}-{at}", place.recipe),
            "Rebuild",
            rebuild_help.beside_list(false),
            Role::Button,
        )
        .accessible_name(rebuild_name)
        .tier(Tier::Neutral)
        .disabled(place.building || place.unavailable_reason.is_some() || !base_supported)
        .busy(in_flight)
        .on_click(move |_, _, cx| {
            let _ = weak.update(cx, |section, cx| section.rebuild(&recipe, target, cx));
        });
        let line = div()
            .id(ElementId::Name(id.into()))
            .role(Role::Status)
            .aria_label(sentence.accessible_name())
            .flex()
            .items_center()
            .gap(px(PLACE_GAP))
            .min_w_0()
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(palette.fg_1))
            .child(div().flex_1().min_w_0().child(sentence))
            .child(div().flex_none().child(rebuild));
        Some(line)
    }
}

/// The name of the place's host `host` as the pushed hosts collection has it, or "Removed host" for a host that
/// is not registered any more. Host text, as every host name is.
fn place_name(host: i64, cx: &Context<Recipes>) -> HostText {
    session::current_store(cx)
        .and_then(|store| {
            store
                .read(cx)
                .collections()
                .get::<HostView>(&HostView::key(host))
                .map(crate::hosts::identity::display_name)
        })
        .unwrap_or_else(|| HostText::from_host("Removed host"))
}
