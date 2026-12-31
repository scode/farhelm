//! One recipe's snapshot build, shared by the two places that offer it: the recipe's row in Settings → Recipes and the
//! launcher's New sandbox, for a recipe with no snapshot yet (`crate::launcher`'s `recipe_build` view).
//!
//! A build bills, so both must agree on what a press costs, when it is allowed and what is running. They share this
//! module instead of copying it. Here's the TLDR of its rules:
//!
//! - **One operation per recipe.** Every build goes out on [`OpKey::recipe`], so a press in one surface is busy in the
//!   other, and a refusal shows in both until a later build starts ([`settle_refusals`]) or an import may have
//!   replaced the configuration. The work belongs to the
//!   store and the helm, so closing either dialog cancels nothing.
//! - **Only a build that showed a snapshot may replace one.** A build offered while the recipe shows no snapshot says so
//!   in its request (R-327ED). If another build finished before the press arrives, the helm answers with the current
//!   state instead of billing for a second one. What was shown decides, not what is true at the press
//!   ([`SnapshotBuild::start`]).
//! - **Only a button the user could see takes a press.** A press counts only if the frame showing that button for that
//!   recipe was on screen when the press began (R-G9KB0, R-DT3YT). Each surface keeps one snapshot of all its build
//!   rows, in the order drawn ([`ShownBuilds`]), so a button that slid under the pointer because a row went is refused
//!   like one whose words changed.
//! - **One prerequisite check.** Build needs a saved API key and Farhelm's readable SSH key
//!   ([`AccountCheck`], R-VBYPY). The remedy shows beside the button, in the same words the
//!   launcher uses to refuse a launch. A readable key says nothing about registration, which Farhelm cannot check.
//! - **Status comes from the push.** An accepted request says only that the helm took it. Steps, failures and readiness
//!   all come from the pushed recipe places.

use std::collections::HashSet;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::recipes::{BuildSnapshot, BuildView, RecipeView};
use farhelm_proto::{RecipePlaceView, TensorlakeRecipeDetails};
use gpui::{
    AnyElement, App, Div, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::editor::RecipeUsers;
use super::places;
use super::{Line, SnapshotStatus, Source, Tone, Words, choices, snapshot_status, status_line};
use crate::components::{Button, HoverHelp, Tier};
use crate::environment_ui::{self, AccountCheck, ProviderUi, RecipePlaceUi, Remedy};
use crate::host_text::{HostSentence, HostText};
use crate::local_time::Zone;
use crate::operations::{Command, OpKey, Work};
use crate::prompt::{ActionFrame, ShownAction};
use crate::session;
use crate::theme::{self, metrics};

/// `POST /api/tensorlake/recipes/<name>/build`: start the recipe's snapshot build or join the one running. Named in a
/// wordless refusal by its method and route: a recipe's name is the user's own, not an internal id, so it is shown.
///
/// `only_missing` marks a build offered while the recipe shows no snapshot, so that it never replaces one (R-327ED).
/// Without it the request has no body, as Rebuild needs. A body is therefore never optional once `only_missing` is set:
/// a request that lost it would be a rebuild.
fn build_command(name: &str, only_missing: bool) -> Result<Command, PathError> {
    let path = ApiPath::api(&["tensorlake", "recipes", name, "build"])?;
    let shown = format!("POST {}", path.as_str());
    let body = only_missing.then(|| serde_json::json!(BuildSnapshot { only_missing: true }));
    Ok(Command::new(Work::Save, Method::Post, path, body, shown))
}

/// The build a recipe offers. The name says which state the user is recovering from or building on. Whether the
/// request may replace a snapshot depends on the snapshot, not on the name: Retry follows a failed first build and a
/// failed rebuild alike ([`SnapshotBuild::start`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::settings) enum BuildAction {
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

    /// The button's hover help. It says before a click that the build bills and what it needs from the user's
    /// Tensorlake account, or that a rebuild replaces the snapshot.
    fn help(self) -> &'static str {
        match self {
            BuildAction::Build => environment_ui::SNAPSHOT_BUILD_HELP,
            BuildAction::Rebuild => environment_ui::SNAPSHOT_REBUILD_HELP,
            BuildAction::Retry => environment_ui::SNAPSHOT_RETRY_HELP,
        }
    }
}

/// Where a build is drawn. Settings can open over the launcher, so both can be on screen at once and each needs its own
/// element ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Surface {
    /// The recipe's row in Settings → Recipes.
    Settings,
    /// The launcher's New sandbox.
    Launcher,
}

impl Surface {
    /// `id` as this surface spells it.
    fn id(self, id: String) -> SharedString {
        match self {
            Surface::Settings => id.into(),
            Surface::Launcher => format!("launcher-{id}").into(),
        }
    }

    /// The tone this surface draws `tone` in. The launcher keeps red for permission danger and shows failures in the
    /// warning colors (R-QXVGM).
    pub(super) fn tone(self, tone: Tone) -> Tone {
        match (self, tone) {
            (Surface::Launcher, Tone::Error) => Tone::Warning,
            (Surface::Launcher | Surface::Settings, tone) => tone,
        }
    }

    /// The tone of the remedy beside a disabled button. In the launcher it is what refuses the build, possibly in the
    /// helm's own words for a failed account read, so it takes the launcher's warning color (R-QXVGM). Settings shows it
    /// as a quiet note: its Tensorlake section is where the problem itself is reported.
    fn hint_tone(self) -> Tone {
        match self {
            Surface::Launcher => Tone::Warning,
            Surface::Settings => Tone::Muted,
        }
    }
}

/// One recipe's row as a surface draws it. A row without a build button counts too: the buttons under it move when it
/// comes or goes.
#[derive(Debug, PartialEq)]
pub(crate) struct DrawnRow {
    recipe: String,
    button: Option<DrawnBuild>,
}

impl DrawnRow {
    /// The row of `recipe` where nothing of its build is drawn.
    pub(crate) fn without_build(recipe: &str) -> Self {
        DrawnRow {
            recipe: recipe.to_owned(),
            button: None,
        }
    }
}

/// One build button as a surface draws it: everything that decides what a press on it means.
#[derive(Debug, PartialEq)]
struct DrawnBuild {
    action: BuildAction,
    /// Whether the recipe shows no snapshot, so a build must not replace one ([`build_command`]).
    missing: bool,
    /// Whether the button takes a press: enabled, with no work out on the recipe and no build running.
    pressable: bool,
}

/// The build buttons of one surface as drawn in one frame, which admit a press only once that frame has been on screen
/// (R-TS3VJ).
///
/// One snapshot covers all the surface's rows, in the order drawn. A build that ends can change a button's words or take
/// a row away, and another client can add or delete a recipe; each puts another paid build under the pointer or key. The
/// cost is that a change to one recipe's build holds the others' buttons back for one frame.
#[derive(Clone)]
pub(crate) struct ShownBuilds(Option<ShownAction<Vec<DrawnRow>>>);

impl ShownBuilds {
    /// The snapshot for the handlers of the buttons in the rows `drawn` in this frame. Call it once per surface and
    /// frame, with every row in the order drawn.
    ///
    /// An unchanged snapshot stays valid across redraws, so a running build's pulse holds no press back. It is kept in
    /// the window's keyed state, which GPUI drops with the first frame that does not ask for it, and is asked for only
    /// while a button is drawn. Buttons that left the screen and come back unchanged therefore count as not shown yet.
    pub(crate) fn capture(
        surface: Surface,
        drawn: Vec<DrawnRow>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        if drawn.iter().all(|row| row.button.is_none()) {
            return ShownBuilds(None);
        }
        let frame = window.use_keyed_state(
            ElementId::Name(surface.id("recipe-builds-shown".to_owned())),
            cx,
            |_, _| ActionFrame::<Vec<DrawnRow>>::default(),
        );
        ShownBuilds(Some(
            frame.update(cx, |frame, _| frame.capture(drawn, (), window)),
        ))
    }

    /// Whether the press being handled may start the recipe's build: `None` if its button was not yet on screen when the
    /// press began, or took no press then. Otherwise whether that button was shown for a recipe with no snapshot, which
    /// [`SnapshotBuild::start`] asks for. A refused press is dropped, never repeated once the frame is shown.
    pub(crate) fn pressed(&self, recipe: &str, cx: &App) -> Option<bool> {
        self.0
            .as_ref()?
            .shown_before_press(cx)?
            .iter()
            .find(|row| row.recipe == recipe)
            .and_then(|row| row.button.as_ref())
            .filter(|button| button.pressable)
            .map(|button| button.missing)
    }
}

/// What one recipe's build shows and offers now, worked out once per draw or press.
pub(crate) struct SnapshotBuild {
    /// The recipe's name, which the request and the accessible names carry.
    name: String,
    status: SnapshotStatus,
    /// What the user must do before any build, when nothing in the status already says it.
    hint: Option<Remedy>,
    /// Whether the helm could accept a build now, as far as the GUI knows. In-flight work is separate, since it keeps
    /// the button focusable.
    enabled: bool,
    /// Whether the recipe shows no snapshot, so a build must not replace one ([`build_command`]).
    missing: bool,
}

impl SnapshotBuild {
    /// The build of `recipe`, given its pushed row at the provider's account (`place`) and what the last account read
    /// says about the prerequisites. Times are written in `zone`.
    ///
    /// The account read and the places push can arrive in either order. A missing row therefore never enables a build,
    /// and never claims that a key is missing.
    pub(crate) fn new(
        recipe: &RecipeView,
        place: Option<&RecipePlaceView>,
        account: &AccountCheck,
        zone: Zone,
    ) -> Self {
        let place = place.and_then(|place| match ProviderUi::recipe_place(&place.details) {
            RecipePlaceUi::Snapshots(details) => Some((place, details)),
            RecipePlaceUi::Image(_) => None,
        });
        let details = place.map_or(&NOTHING_BUILT, |(_, details)| details);
        let unavailable = place.and_then(|(place, _)| place.unavailable_reason.as_ref());
        let mut status = snapshot_status(
            recipe,
            details,
            place.is_some_and(|(place, _)| place.cleanup_pending),
            zone,
        );
        if let Some(first) = status.lines.first_mut() {
            super::at_snapshot_place(first);
        }
        if let Some(reason) = unavailable {
            status.lines.push(Line {
                key: "availability",
                tone: Tone::Warning,
                words: vec![Words::Failure(HostText::from_host(reason.clone()))],
                running: false,
            });
        } else if place.is_none()
            && matches!(account, AccountCheck::Ready)
            && status.action.is_some()
            && let Some(provider) = ProviderUi::SNAPSHOTS.account_place()
        {
            status.lines.push(Line::app(
                "availability",
                Tone::Warning,
                format!("The {provider} account is unavailable."),
            ));
        }
        // One set of directions: the pushed reason already names the remedy when there is one.
        let hint = match account {
            AccountCheck::Refused(remedy) if unavailable.is_none() => Some(remedy.clone()),
            AccountCheck::Refused(_) | AccountCheck::Unread | AccountCheck::Ready => None,
        };
        SnapshotBuild {
            name: recipe.name.clone(),
            enabled: matches!(account, AccountCheck::Ready)
                && place.is_some()
                && unavailable.is_none(),
            missing: details.snapshot.is_none(),
            status,
            hint,
        }
    }

    /// Whether the recipe has no snapshot at the account, as last pushed.
    pub(crate) fn missing(&self) -> bool {
        self.missing
    }

    /// Whether a build of the recipe is running, whichever surface or client started it.
    pub(crate) fn building(&self) -> bool {
        self.status.lines.iter().any(|line| line.running)
    }

    /// The build's status lines in one region named for the recipe, so assistive technology reads the whole status as
    /// one. `pulse` is the running dot's opacity.
    pub(crate) fn region(&self, surface: Surface, pulse: f32, cx: &App) -> Stateful<Div> {
        let name = &self.name;
        // Each line's sentence is made once: drawn in its line, and named in the region's label.
        let sentences: Vec<HostSentence> = self
            .status
            .lines
            .iter()
            .map(|line| {
                line.sentence(
                    surface
                        .id(format!("recipe-{name}-snapshot-{}", line.key))
                        .to_string(),
                )
            })
            .collect();
        let accessible: Vec<String> = sentences
            .iter()
            .map(|sentence| sentence.accessible_name().to_string())
            .collect();
        let lines = self
            .status
            .lines
            .iter()
            .zip(sentences)
            .map(|(line, sentence)| {
                status_line(line, surface.tone(line.tone), sentence, pulse, cx)
            });
        div()
            .id(ElementId::Name(
                surface.id(format!("recipe-{name}-snapshot")),
            ))
            .role(Role::Status)
            .aria_label(SharedString::from(format!(
                "Snapshot of {name}: {}",
                spoken(&accessible)
            )))
            .flex()
            .flex_col()
            .gap(px(super::LINE_GAP))
            .min_w_0()
            .children(lines)
    }

    /// The build whose button `surface` draws, if it draws one.
    ///
    /// The launcher keeps the button drawn and busy while a build runs. Taking it away would move focus to a neighbor
    /// as the user presses it, and in a form whose fields launch on Enter, a second Enter there is not harmless.
    fn offered(&self, surface: Surface) -> Option<BuildAction> {
        match surface {
            Surface::Settings => self.status.action,
            Surface::Launcher => self
                .status
                .action
                .or(self.building().then_some(BuildAction::Build)),
        }
    }

    /// The recipe's row with the button [`SnapshotBuild::button`] draws in it, if any, for the surface's
    /// [`ShownBuilds`]. `in_flight` is as there.
    pub(crate) fn drawn(&self, surface: Surface, in_flight: bool) -> DrawnRow {
        DrawnRow {
            recipe: self.name.clone(),
            button: self.offered(surface).map(|action| DrawnBuild {
                action,
                missing: self.missing,
                pressable: self.enabled && !in_flight && !self.building(),
            }),
        }
    }

    /// The build's button, or `None` when the recipe offers no build. `in_flight` is whether work is out on the
    /// recipe's key ([`recipe_work`]). A press reaches `on_click` whether or not the button was on screen yet, so the
    /// handler asks the frame's [`ShownBuilds`] first.
    pub(crate) fn button(
        &self,
        surface: Surface,
        in_flight: bool,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Option<Button> {
        let name = &self.name;
        let running = self.building();
        let action = self.offered(surface)?;
        let help = HoverHelp::tooltip(action.help());
        Some(
            Button::new(
                surface.id(format!("recipe-build-{name}")),
                action.label(),
                match surface {
                    Surface::Settings => help.beside_list(false),
                    Surface::Launcher => help,
                },
                Role::Button,
            )
            .accessible_name(if running {
                format!("Building snapshot for {name}")
            } else {
                format!("{} for {name}", action.label())
            })
            .tier(Tier::Neutral)
            .disabled(!self.enabled && !running)
            .busy(in_flight || running)
            .on_click(move |_, window, cx| on_click(window, cx)),
        )
    }

    /// The remedy beside a button that needs one.
    pub(crate) fn hint(&self, surface: Surface, cx: &App) -> Option<Stateful<Div>> {
        let hint = self.hint.as_ref()?;
        let id = surface.id(format!("recipe-{}-key-hint", self.name));
        let words = hint.sentence(ElementId::Name(format!("{id}-words").into()));
        Some(
            div()
                .id(ElementId::Name(id))
                .role(Role::Status)
                .aria_label(words.accessible_name())
                .text_size(metrics::TEXT_SM)
                .text_color(surface.hint_tone().ink(theme::palette(cx)))
                .child(words.named_by_parent()),
        )
    }

    /// Start the offered build, or join the one running. Does nothing when no build is offered or a prerequisite is
    /// missing, or while the recipe already has work in flight. An accepted build needs nothing more here: the helm has
    /// pushed the recipe building by the time it replies. A refusal is the store's to keep on the key, where both
    /// surfaces show it.
    ///
    /// `shown_missing` is what the frame that admitted the press says ([`ShownBuilds::pressed`]): whether its button was
    /// shown for a recipe with no snapshot. This value can be newer than that frame: a finished build may be pushed
    /// before the next one is drawn. The press must still not replace that snapshot, since the user asked to build a
    /// missing one and a rebuild bills again (R-2TZ5M, R-327ED).
    pub(crate) fn start(&self, shown_missing: bool, cx: &mut App) {
        if !self.enabled || self.status.action.is_none() {
            return;
        }
        let name = self.name.as_str();
        let Some(operations) = session::current_operations(cx) else {
            return;
        };
        let command = match build_command(name, shown_missing || self.missing) {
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
    }
}

/// The details of a recipe with no row at the account: nothing is known to exist there.
pub(super) const NOTHING_BUILT: TensorlakeRecipeDetails = TensorlakeRecipeDetails {
    snapshot: None,
    build: BuildView::Idle,
    prepared: None,
    preparation: farhelm_proto::recipes::PrepareView::Idle,
};

/// What the operation store holds for the recipe `name`: whether work is out on its key, and the helm's words for the
/// last refused work, until new work, [`settle_refusals`] or a possible configuration replacement clears them.
/// A recipe shares one key across rebuilds and saves or deletes whose editor closed before showing the refusal.
/// A delete refused over hosts names them ([`RecipeUsers::sentence`]).
pub(crate) fn recipe_work(name: &str, cx: &App) -> (bool, Option<HostSentence>) {
    let key = OpKey::recipe(name);
    session::current_operations(cx)
        .map(|operations| {
            let operations = operations.read(cx);
            (
                operations.in_flight(&key).is_some(),
                operations.failure(&key).map(|failure| {
                    if failure.recipe_users.is_empty() {
                        HostSentence::new("recipe-refusal").host_lines(&failure.message)
                    } else {
                        RecipeUsers::new(&failure.recipe_users).sentence(name, cx)
                    }
                }),
            )
        })
        .unwrap_or_default()
}

/// The line that shows [`recipe_work`]'s refusal under the recipe `name`.
pub(crate) fn refusal_line(
    surface: Surface,
    name: &str,
    reason: HostSentence,
    cx: &App,
) -> AnyElement {
    choices::failure_sentence(surface.id(format!("recipe-{name}-build-error")), reason, cx)
        .text_color(surface.tone(Tone::Error).ink(theme::palette(cx)))
        .into_any_element()
}

/// The builds running as last pushed, for a surface that must not take them for new starts ([`settle_refusals`]).
/// Empty while the places are unknown or unreadable.
pub(crate) fn building_now(cx: &App) -> HashSet<Source> {
    places::building_places(cx).unwrap_or_default()
}

/// Forget a refusal when any place starts a new build of the same recipe.
/// A refusal on one place can arrive while another is building. A progress
/// update from that other place must leave the refusal on screen, so track
/// starts by place even though requests share one operation key. An
/// unreadable push leaves the last set intact, or the next successful read
/// could mistake ongoing work for a start.
///
/// Each surface calls it whenever the pushed state changes, and once as it is made ([`session::observe_current`]).
/// Settings starts with nothing seen, so reopening it drops a refusal whose recipe started building while it was
/// closed. The launcher opens far more often, and out of sight for a quick launch, so it starts from [`building_now`]:
/// opening it drops nothing, and only a start it sees does. The exception is a launcher opened while the places are
/// unreadable: it knows of no running build, so the next readable push counts every one as a start.
///
/// This is not the refusal's own completion, which is where `forget` is usually called. It is safe because the helm
/// pushes the changes a command causes before that command's reply: a press whose request is still out has nothing on
/// its key to drop (`forget` leaves work in flight alone), even when the push showing its own build arrives first, and
/// a refusal it settles with lands after that push and stays until the recipe next starts to build. A reset retires the
/// old store with its records, and the observation moves to the new store.
pub(crate) fn settle_refusals(seen: &mut HashSet<Source>, cx: &mut App) {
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

/// The status `lines` as one run of sentences for assistive technology. Some lines already end in a full stop and others
/// are fragments, so a line gets one only when it has no end of its own. The last keeps the end it has.
fn spoken(lines: &[String]) -> String {
    let mut words = String::new();
    for line in lines {
        if !words.is_empty() {
            words.push_str(if words.ends_with(['.', '…']) {
                " "
            } else {
                ". "
            });
        }
        words.push_str(line);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Red in the launcher means permission danger, such as YOLO, so a failed or refused build there must not borrow it
    /// (R-QXVGM). Settings has no such meaning to protect and keeps its red. Specified: a failure's ink is the warning
    /// color in the launcher and the danger color in Settings, and no other tone changes with the surface. The remedy
    /// beside a refused build is a refusal too, so the launcher warns there and Settings keeps its quiet note.
    #[test]
    fn a_failed_build_is_never_red_in_the_launcher() {
        assert_eq!(Surface::Launcher.tone(Tone::Error), Tone::Warning);
        assert_eq!(Surface::Settings.tone(Tone::Error), Tone::Error);
        for tone in [Tone::Plain, Tone::Positive, Tone::Warning, Tone::Muted] {
            assert_eq!(Surface::Launcher.tone(tone), tone);
            assert_eq!(Surface::Settings.tone(tone), tone);
        }
        assert_eq!(Surface::Launcher.hint_tone(), Tone::Warning);
        assert_eq!(Surface::Settings.hint_tone(), Tone::Muted);
    }

    /// A screen reader reads the joined name as it stands, and a line can bring its own punctuation, such as a sentence
    /// from the helm. Specified: fragments are joined by a full stop, a line that already has an end gets no second one,
    /// and the last line is left as it is.
    #[test]
    fn spoken_status_lines_never_double_their_full_stops() {
        let lines = [
            "No snapshot yet",
            "Nothing is billed.",
            "Checking…",
            "Try again",
        ];
        assert_eq!(
            spoken(&lines.map(String::from)),
            "No snapshot yet. Nothing is billed. Checking… Try again"
        );
        assert_eq!(spoken(&[]), "");
    }
}
