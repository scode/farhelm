//! The launcher's own side of a new environment: the checks it asks for as it opens, the Tensorlake account read, and
//! the notes it draws under the destination controls it shares with the template editor
//! (`crate::launcher::destination_rows`, which holds the rules for which environments to offer).
//!
//! R-W2PMD, R-2D97P and `CONTRACT/environments-containers.md`. Ported from the old app's
//! `use_environment_places` (`environment_ui.rs`) and the launcher's use of `PlacementPicker` in
//! `list/create_form.rs`, at reference commit `24bc0580`. Here's the TLDR:
//!
//! - **Edits are the draft's.** The host menu takes a default through
//!   [`crate::launcher::draft::LaunchDraft::choose_runs_on`]. Taking the same provider keeps the user's recipe and
//!   place. The draft fixes Folder to `~` when entering a new environment.
//! - **Nothing copied.** The recipes, the recipe places and each host's Podman check are pushed, so the rows read the
//!   store while they draw. Besides the account read below, the one thing sent is a background Podman check of every
//!   container host as the launcher opens, or as a quick launch prepares one out of sight ([`check_container_hosts`],
//!   R-CNTV1: "opening the launcher refreshes the probes in the background"), through the GUI's one way of asking for
//!   them (`crate::settings::check_container_hosts`), whose outcomes arrive through the push. A host's state is its
//!   pushed check, as in Settings → Containers once a host has a result. A host that can hold containers but has no
//!   result yet is listed, disabled with the helm's "needs a Podman check", until the check its opening asked for
//!   answers; one the helm cannot route a check to carries none, and says it cannot run containers.
//! - **New sandbox and the account.** The launcher reads the Tensorlake account as it opens ([`read_account`]) and
//!   again whenever Settings closes over it ([`reread_account`]). New sandbox is offered whatever the account says. Its
//!   menu tag, recipe options and setup line take their rules from [`ProviderUi`]'s `launch_offer_tag`,
//!   `recipe_pickable`, `recipe_listing`, `recipe_refusal` and `setup_words`.
//! - **The wait before the environment exists.** A launch whose pushed proposal expects the recipe's snapshot to be
//!   prepared first says so under the destination ([`ProviderUi::preparation_notice`]), with the wait and its cost. The
//!   progress pill repeats the reasons while it runs (`crate::launcher::pill`).
//! - **The question before a billed create**, "Create a sandbox for this session?", is the sibling `sandbox_question`
//!   module's: attempting to launch into a new sandbox asks it there, unless "Create Tensorlake sandboxes without asking"
//!   is on.

use farhelm_proto::environment::CreationOwnership;
use farhelm_proto::recipes::RecipeView;
use farhelm_proto::ui_channel::{Availability, Collection, HostView, PREFERENCES_KEY, Preferences};
use farhelm_proto::{LaunchTarget, RecipePlaceView};
use gpui::{
    AnyElement, AnyWindowHandle, App, Context, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div, px,
};
use std::rc::Rc;

use super::{Launcher, after_reads};
use crate::components::{Button, HoverHelp, Role, Tier};
use crate::environment_ui::{AccountCheck, LaunchAvailability, ProviderUi, SetupWords};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText};
use crate::hosts::identity::display_name;
use crate::launcher::destination_rows::{
    PlacementControls, PlacementEdit, PlacementMode, build_placement_controls, environment_choices,
};
use crate::launcher::draft::{RunsOn, Tab};
use crate::launcher::request::{Account, Recipes, container_reason, is_container_host};
use crate::session;
use crate::settings::{self, RecipePlaces};
use crate::theme::{self, metrics};

/// The gap between the setup line's words and its button.
const SETUP_GAP: f32 = 8.;

/// Ask the helm to check every host that can hold containers, in the background, as the launcher opens or a quick
/// launch prepares one out of sight (R-CNTV1: "opening the launcher refreshes the probes in the background"). Each
/// answer only says the check was asked for; its outcome reaches the Container host select through the pushed hosts. A
/// refusal is only logged: the host then keeps the reason of its last check, as Settings → Recipes does.
pub(super) fn check_container_hosts(cx: &mut App) {
    let hosts = container_host_ids(cx);
    crate::settings::check_container_hosts(hosts, cx, |host, reason, _| {
        tracing::debug!(host, reason = %reason.raw(), "Podman check not asked");
    });
}

/// Read the Tensorlake account (`GET /api/tensorlake`) for `launcher`, as it opens or as a quick launch prepares it out
/// of sight: whether an API key is saved, and Farhelm's SSH key, both of which New sandbox's recipes need. The
/// answer, or the read's failure, becomes the launcher's one [`Account`], and a quick launch waiting for its reads goes
/// on if the catalog has answered too ([`after_reads`]). The callback holds the launcher weakly, so a launcher dropped
/// meanwhile (closed, or a reset) takes the answer nowhere. A read that cannot be sent leaves the account `Reading`:
/// that happens only without a UI session, when the catalog read cannot be sent either and a quick launch is abandoned.
pub(super) fn read_account(launcher: WeakEntity<Launcher>, cx: &mut App) {
    crate::environment_ui::read_launch_availability(cx, move |answer, cx| {
        settle_account(&launcher, account_of(answer), cx);
    });
}

/// Read the account again for a launcher that is still open, after Settings closed over it: the user may have just made
/// the key its New sandbox was missing. The new answer never allows a create without the question unless the opening
/// read did ([`LaunchAvailability::read_again`], R-H5QV0).
///
/// Settings can already have returned focus to the setup line or a refusal by the time this answers. Check both
/// buttons against the new account before the next frame can replace either with a billed action.
///
/// A failed read is shown, like a failed opening read, when the launcher has no usable account: it would otherwise go
/// on asking for what the user may have just fixed (R-0GZCQ). A usable account is kept: a failed read shows nothing to
/// be missing, and the helm checks again when work starts.
pub(super) fn reread_account(
    launcher: WeakEntity<Launcher>,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    crate::environment_ui::read_launch_availability(cx, move |answer, cx| {
        let _ = launcher.update(cx, |launcher, cx| {
            let opening = match &launcher.account {
                Account::Read(opening) => Some(opening),
                Account::Reading | Account::Unreadable(_) => None,
            };
            match answer {
                Ok(account) => launcher.account = Account::Read(account.read_again(opening)),
                Err(error) if launcher.build_account() == AccountCheck::Ready => {
                    tracing::debug!(reason = %error.raw(), "Tensorlake account not read again");
                }
                Err(error) => launcher.account = Account::unreadable(error),
            }
            launcher.check_settings_buttons(window, cx);
            cx.notify();
        });
    });
}

/// The launcher's [`Account`] for the read's `answer`. The helm's failure words are host text, and stay so in option
/// labels and the launch refusal.
fn account_of(answer: Result<LaunchAvailability, HostText>) -> Account {
    match answer {
        Ok(settings) => Account::Read(settings),
        Err(error) => Account::unreadable(error),
    }
}

/// Give `launcher` its account and redraw it, then let a quick launch waiting for both reads go on.
fn settle_account(launcher: &WeakEntity<Launcher>, account: Account, cx: &mut App) {
    let Some(launcher) = launcher.upgrade() else {
        return;
    };
    launcher.update(cx, |launcher, cx| {
        launcher.account = account;
        cx.notify();
    });
    after_reads(launcher, cx);
}

/// The hosts whose Podman checks the launcher asks for: every listed host that can hold containers, whether or not it
/// has a result yet (the Container host select lists them all). None while the hosts collection is missing or
/// unavailable, because an unavailable list still names the last hosts it had, which may be gone (the shared check's
/// contract: the caller sends nothing then).
fn container_host_ids(cx: &App) -> Vec<i64> {
    let Some(store) = session::current_store(cx) else {
        return Vec::new();
    };
    let collections = store.read(cx).collections();
    match collections
        .meta(Collection::Hosts)
        .map(|meta| &meta.availability)
    {
        Some(Availability::Available) => collections
            .ordered::<HostView>()
            .into_iter()
            .filter(|host| is_container_host(host))
            .map(|host| host.id)
            .collect(),
        Some(Availability::Unavailable { .. }) | None => Vec::new(),
    }
}

impl Launcher {
    /// The offer and recipe controls read the same catalog and account state as the host menu. The recipes' order
    /// also determines the first usable recipe a new environment defaults to.
    fn placement_inputs<'a>(
        &'a self,
        cx: &'a App,
    ) -> (PlacementMode<'a>, Vec<RecipeView>, Vec<HostView>) {
        let collections = self.store.read(cx).collections();
        let recipes = match Recipes::of(collections) {
            Recipes::Listed(recipes) => recipes,
            Recipes::Loading | Recipes::Unreadable(_) => Vec::new(),
        };
        let mode = PlacementMode::Launch {
            last_places: collections
                .get::<Preferences>(PREFERENCES_KEY)
                .map_or(&[], |preferences| preferences.last_places.as_slice()),
            account: self.account.settings(),
        };
        (mode, recipes, self.hosts(cx))
    }

    /// The providers the host menu can enter now, with the target each would use on a first pick. Keep the selected
    /// environment visible after its place goes away so the menu can still show the draft's choice.
    pub(super) fn offered_environments(&self, cx: &App) -> Vec<LaunchTarget> {
        let (mode, recipes, hosts) = self.placement_inputs(cx);
        environment_choices(mode, &recipes, &hosts)
            .into_iter()
            .filter_map(|(provider, target)| {
                target.or_else(|| {
                    self.draft
                        .target
                        .as_ref()
                        .filter(|target| target.provider() == provider.0)
                        .cloned()
                })
            })
            .collect()
    }

    /// A real menu pick changes the draft first and then brings the text inputs into step with the environment's home.
    pub(super) fn pick_environment(
        &mut self,
        target: LaunchTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let choice = RunsOn::New(target.provider());
        let shown = RunsOn::of(self.draft.target.as_ref()) == choice;
        self.draft.choose_runs_on(choice, Some(target));
        if shown {
            // The retained choice can carry a missing place or an explicit recipe. Taking it again keeps both, and any
            // launch refusal explaining what is missing. It only makes the environment the user's own choice.
            return;
        }
        self.sync_fields(window, cx);
        self.changed(cx);
    }

    /// The shared recipe and container host controls for the selected environment. The address owns their layout.
    pub(super) fn placement_controls(
        &self,
        target: &LaunchTarget,
        cx: &mut Context<Self>,
    ) -> PlacementControls {
        let (mode, recipes, hosts) = self.placement_inputs(cx);
        let (on_edit, on_enter) = (cx.weak_entity(), cx.weak_entity());
        build_placement_controls(
            mode,
            Some(target),
            &recipes,
            &hosts,
            Some(Rc::new(move |window, cx| {
                let _ = on_enter.update(cx, |launcher, cx| launcher.press(window, cx));
            })),
            move |edit, _, cx| {
                let _ = on_edit.update(cx, |launcher, cx| {
                    let before = launcher.draft.target.clone();
                    match edit {
                        PlacementEdit::RunsOn(_) => unreachable!("only templates draw Runs on"),
                        PlacementEdit::Recipe(recipe) => launcher.draft.choose_recipe(recipe),
                        PlacementEdit::ContainerHost(host) => {
                            launcher.draft.choose_container_host(host)
                        }
                    }
                    // Picking the option already shown only makes the environment the user's own choice. As in
                    // `pick_environment`, a refusal on show still holds.
                    if launcher.draft.target != before {
                        launcher.changed(cx);
                    }
                });
            },
        )
    }

    /// The note under Container host ([`Self::place_note_words`]), as a status that assistive technology reads.
    pub(super) fn place_note(
        &self,
        target: &LaunchTarget,
        palette: &theme::Palette,
        cx: &App,
    ) -> Option<AnyElement> {
        let (sentence, ink) = self.place_note_words(target, palette, cx)?;
        Some(
            div()
                .id("launcher-place-note")
                .debug_selector(|| "launcher-place-note".into())
                .role(Role::Status)
                .aria_label(sentence.accessible_name())
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(ink))
                .child(sentence)
                .into_any_element(),
        )
    }

    /// What the note under Container host says and its ink, for a provider whose places build the recipe, in R-2D97P's
    /// order: running work first, then the place's own reason, then what the recipe's pushed status there says, then why
    /// there is no such status. Its words are the provider's ([`ProviderUi::launch_place_note`]).
    ///
    /// The note is quiet, except that a failed read is a request error and takes the launcher's warning color
    /// (R-QXVGM).
    ///
    /// "Checking build status…" promises an answer, so it shows only before the helm's first push of the statuses. A
    /// failed read gives its reason instead, and is never taken for the recipe missing there (R-YAEY1). With no recipe
    /// chosen there is nothing to say about a build.
    ///
    /// Hosts, recipes and their statuses are pushed separately, so between two pushes the note can say for a moment that
    /// a recipe isn't available where it is. The next push corrects it, and Launch doesn't depend on the note.
    ///
    /// Running work is followed by why the host cannot be used, if it cannot: the container host's reason or, without
    /// one, the place's. Never both, since both come from the host's Podman check. The recipe place's own reason is left
    /// out, because the helm keeps sending why an image is old while that very image is being replaced.
    /// With no work running, either source of unavailability still takes precedence over build history. An
    /// interrupted build can be retried only once the host can be used.
    ///
    /// A recipe edited since the place's image was built adds that this launch still uses the old one (R-1Q83D), beside
    /// whatever else the note says. An unavailable place and running work leave it out: what to deal with first is why
    /// nothing can start there, and what the work will change is not known here.
    ///
    /// No note while the chosen container host is no longer listed, as the old `PlacementPicker` drew none without a
    /// listed place; otherwise it would describe a recipe's build on a host that is gone. The Container host
    /// select keeps it as unavailable, and a press of Launch says why it cannot launch there.
    pub(in crate::launcher) fn place_note_words(
        &self,
        target: &LaunchTarget,
        palette: &theme::Palette,
        cx: &App,
    ) -> Option<(HostSentence, theme::Token)> {
        let note = ProviderUi(target.provider()).launch_place_note()?;
        let host = target.place().container_host();
        let host_view = host.and_then(|id| self.hosts(cx).into_iter().find(|host| host.id == id));
        if host.is_some() && host_view.is_none() {
            return None;
        }
        let place_reason = host_view.as_ref().and_then(container_reason);
        let build = self
            .store
            .read(cx)
            .collections()
            .get::<RecipePlaceView>(&RecipePlaceView::key(target.recipe(), target.place()))
            .cloned();
        // A build's reasons are the helm's words, which can quote a host, so they are host values; the rest is the
        // app's. The container host's own reason already says which it is.
        let sentence = HostSentence::new("launcher-place-note-words");
        let mut ink = palette.fg_2;
        let on_place = |sentence: HostSentence, words: &'static str| match &host_view {
            Some(host) => sentence.text(format!("{words} ")).host(&display_name(host)),
            None => sentence.text(words),
        };
        let sentence = match (place_reason, build) {
            (reason, Some(build)) if build.building => {
                let sentence = sentence.text(note.building);
                match (reason, build.unavailable_reason) {
                    (Some(reason), _) => sentence.text(" · ").line(&reason),
                    (None, Some(reason)) => sentence.text(" · ").host(&HostText::from_host(reason)),
                    (None, None) => sentence,
                }
            }
            (Some(reason), _) => sentence.line(&reason),
            (None, None) if target.recipe().is_empty() => return None,
            // Copies every row, so only a recipe without one pays for it.
            (None, None) => match settings::recipe_places(cx) {
                RecipePlaces::Unknown => sentence.text(note.checking),
                RecipePlaces::Unreadable(reason, _) => {
                    ink = palette.warn;
                    sentence.text("Couldn't load build status: ").host(&reason)
                }
                RecipePlaces::Listed(_) => on_place(sentence, note.not_offered_on),
            },
            (None, Some(build)) => {
                let change = build
                    .unavailable_reason
                    .is_none()
                    .then(|| ProviderUi::recipe_change(&build.details, true))
                    .flatten();
                let sentence = match (
                    build.unavailable_reason.as_ref().or(build.reason.as_ref()),
                    build.ready,
                ) {
                    (Some(reason), _) => sentence.host(&HostText::from_host(reason.as_str())),
                    (None, true) => on_place(sentence, note.ready_on),
                    (None, false) => sentence.text(note.first_launch),
                };
                match change {
                    Some(change) => sentence.text(format!(" · {change}")),
                    None => sentence,
                }
            }
        };
        Some((sentence, ink))
    }

    /// The chosen host's logout warning or the answer to a press that found
    /// another account there (R-8A4M7). It is apart from [`Self::place_note`], which is about the
    /// recipe, and it never keeps Launch from being pressed. Record the host only here, where we know
    /// the form drew its button (R-0ECGQ).
    pub(super) fn lingering_warning(
        &mut self,
        target: &LaunchTarget,
        cx: &App,
    ) -> Option<AnyElement> {
        let chosen = target.place().container_host()?;
        let host = self
            .store
            .read(cx)
            .collections()
            .get::<HostView>(&HostView::key(chosen))?;
        if host
            .container_check
            .as_ref()
            .and_then(settings::lingering::button)
            .is_some()
        {
            self.lingering_drawn = Some(chosen);
        }
        settings::lingering::warning(host, settings::lingering::Surface::Launcher, cx)
    }

    /// A push can take Keep sessions running away while the user still has a finger on Enter.
    /// Most nearby controls launch, and even Cancel would lose the draft (R-8A4M7).
    pub(super) fn check_lingering_button(
        &mut self,
        window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        let Some(host) = self.lingering_drawn else {
            return;
        };
        if self
            .store
            .read(cx)
            .collections()
            .get::<HostView>(&HostView::key(host))
            .and_then(|host| host.container_check.as_ref())
            .and_then(settings::lingering::button)
            .is_some()
        {
            return;
        }
        // Only a draw can arm this again. An unrelated push mustn't overwrite a later focus choice.
        self.lingering_drawn = None;
        self.lingering_gone = true;
        self.recover_disappeared_control(self.lingering_fallback(), window, cx);
    }

    /// New and Clone always offer Save as template for a new container. Enter opens its panel or,
    /// while it is busy, does nothing. Neither case loses the draft.
    pub(super) fn lingering_fallback(&self) -> &gpui::FocusHandle {
        match self.draft.tab {
            Tab::Agent => &self.more_options_focus,
            Tab::Command => &self.save_template_focus,
        }
    }

    /// The extra wait and cost this launch may have before its environment is created
    /// ([`ProviderUi::preparation_notice`]), from the pushed proposal for the chosen recipe and place. It is here, not
    /// only in the creation question, because the question can be turned off. Nothing shows until the proposal arrives.
    pub(super) fn preparation_note(
        &self,
        palette: &theme::Palette,
        cx: &App,
    ) -> Option<AnyElement> {
        let target = self.draft.target.as_ref()?;
        let key = RecipePlaceView::key(target.recipe(), target.place());
        let note = self
            .store
            .read(cx)
            .collections()
            .get::<RecipePlaceView>(&key)?
            .proposal(CreationOwnership::Session)
            .and_then(|proposal| ProviderUi(target.provider()).preparation_notice(proposal))?;
        Some(
            div()
                .id("launcher-preparation-notice")
                .role(Role::Label)
                .aria_label(note)
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.fg_2))
                .child(note)
                .into_any_element(),
        )
    }

    /// What the setup line says now and in which ink, or `None` when there is nothing to say (R-DHHS2): the first of
    /// the account's failed read, the key it lacks, and the reminder to register that key, which lasts until some
    /// recipe has a snapshot. Building one connects with the key, so a snapshot shows that the key was registered then.
    ///
    /// `None` too while the account or the recipe catalog is being read, or if the catalog cannot be: a snapshot that
    /// has not arrived is not a missing one, and the reminder must not come back for someone who has built one.
    ///
    /// It is apart from the drawing because a drawn frame does not record its text's color, so a test asks here. The
    /// refusals take the warning ink they have beside a recipe's build button (R-QXVGM). The provider's own words come
    /// along for the button.
    pub(in crate::launcher) fn setup_needed(
        &self,
        palette: &theme::Palette,
        cx: &App,
    ) -> Option<(SetupWords, HostSentence, Hsla)> {
        let setup = ProviderUi(self.draft.target.as_ref()?.provider()).setup_words()?;
        const ID: &str = "launcher-setup-sentence";
        match self.build_account() {
            AccountCheck::Unread => None,
            AccountCheck::Refused(remedy) => Some((
                setup,
                remedy.sentence(ID),
                theme::color(palette.warn_bright),
            )),
            AccountCheck::Ready => match Recipes::of(self.store.read(cx).collections()) {
                Recipes::Listed(recipes)
                    if recipes.iter().all(|recipe| recipe.snapshot.is_none()) =>
                {
                    let words = HostSentence::new(ID).text(setup.reminder);
                    Some((setup, words, theme::color(palette.fg_1)))
                }
                Recipes::Listed(_) | Recipes::Loading | Recipes::Unreadable(_) => None,
            },
        }
    }

    /// The setup line under Folder: what [`Self::setup_needed`] says, and the button to where the user sets it up. It
    /// comes before the snapshot builds because a build needs this step first, and it shows with no recipe chosen too,
    /// since a user who has not set anything up may have none. The words are a labelled node, because plain text is not
    /// in the accessibility tree.
    ///
    /// The button opens Settings over the launcher, as the snapshot builds' does (`super::recipe_build`): closing it
    /// returns focus to where it was and reads the account again ([`reread_account`]). If that takes the focused
    /// button away, Open Settings → Recipes takes its place as the focus target. While a key is missing the setup
    /// button opens at that key (R-9BKQW), and otherwise at the top of the page.
    pub(super) fn setup_line(&self, palette: &theme::Palette, cx: &App) -> Option<AnyElement> {
        let (setup, words, ink) = self.setup_needed(palette, cx)?;
        let opener = self.open_setup.clone();
        let fix = match self.build_account() {
            AccountCheck::Refused(remedy) => remedy.fix().cloned(),
            AccountCheck::Unread | AccountCheck::Ready => None,
        };
        Some(
            div()
                .debug_selector(|| "launcher-setup-line".into())
                .flex()
                .items_center()
                .gap(px(SETUP_GAP))
                .child(
                    div()
                        .id("launcher-setup-words")
                        .role(Role::Label)
                        .aria_label(words.accessible_name())
                        .flex_1()
                        .min_w_0()
                        .text_size(metrics::TEXT_SM)
                        .text_color(ink)
                        .child(words.named_by_parent()),
                )
                .child(
                    div().flex_none().child(
                        Button::new(
                            "launcher-open-setup",
                            setup.open_label,
                            HoverHelp::tooltip(setup.open_help),
                            Role::Button,
                        )
                        .tier(Tier::Neutral)
                        .focus(&opener)
                        .on_click(move |_, window, cx| {
                            let mark = Mark::take(cx);
                            let section = setup.section.clone();
                            let _ = match &fix {
                                Some(link) => link.open(&opener, &mark, window, cx),
                                None => settings::open_at(section, &opener, &mark, window, cx),
                            };
                        }),
                    ),
                )
                .into_any_element(),
        )
    }
}
