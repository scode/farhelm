//! One recipe's editor, drawn in place of the Recipes list: Back, Name, Size when applicable, Software with each base's
//! fields and the requirements note, Ubuntu packages and Tunnels; and its answers, Delete, Cancel and Save, which
//! Settings pins at the bottom of its dialog rather than letting them scroll with the fields.
//!
//! R-H6N07 and R-VZESP: the editor replaces the list in place, and Settings pins its actions and refusal messages
//! above Close. The leave question opens over the dialog. Ported from the old app's `RecipeEditor`
//! (`tensorlake/recipe_editor.rs` at reference commit `24bc0580`), with its words and the `.recipe-editor` rules in
//! `app.css`, and shaped after this app's Credentials editor (`settings/credentials/editor.rs`), whose in-place pattern
//! it shares: a view of its own that its section holds, closed through the section by its entity id, so a late reply
//! never closes an editor opened since. Here's the TLDR of its rules:
//!
//! - **The draft is read from the form.** The fields are plain inputs, and the whole recipe is one draft
//!   ([`draft::Draft`], the old model), built from the inputs whenever it is needed: to tell whether anything changed,
//!   whether an error still applies, and to save. Nothing mirrors keystrokes; an edit only redraws. The draft the
//!   editor opened with is its baseline, and the form has unsaved changes exactly when the two differ.
//! - **The credential choices are chosen by name.** The GitHub token and each agent's mode and endpoint come
//!   from the helm's credential catalog, read as the editor opens and, in Settings, whenever Recipes is shown again
//!   ([`credentials`] has their rules). The editor loads every one of them from the recipe it opens, so Edit then Save
//!   sends back exactly what it loaded, the choices the user did not touch included.
//! - **Save is the recipe's own work.** It checks a new name and the whole draft first, with the helm's shared rules,
//!   and says why it sent nothing; otherwise it creates (`POST /api/tensorlake/recipes`) or updates (`PUT
//!   /api/tensorlake/recipes/<name>`) through the operation store under [`OpKey::recipe`], the key the row's build
//!   uses, with every field read-only and Back and Cancel unavailable meanwhile, as in the old editor. A done save
//!   closes the editor, or finishes the leave whose question's Save sent it; the list already shows the change, which
//!   the helm pushed before it answered. A refused one keeps the draft with the helm's words, shown while the draft is
//!   as it was sent, so the next edit drops them as the old `oninput` did.
//! - **A refusal shown here leaves the key.** The key's one refusal record is what the row draws under its build
//!   button, so the editor forgets every refusal it shows itself ([`crate::operations::Operations::forget`]); otherwise
//!   a refused save would come back under the row as the last build's refusal once the editor closed. A refusal that
//!   lands after the editor is gone (Settings closed while the save was out) has nowhere else to show, so it stays on
//!   the key and the row shows it, in the helm's words, until the recipe's next build or save starts.
//! - **A tunnel error belongs to its draft.** The editor's own Save and the leave question's Save focus the bad
//!   input. When closing Settings, the close sequence decides whether to show the failed form (R-MBG7X).
//! - **The answers stay in view.** [`Editor::footer`] gives each dialog the buttons separately from the error and
//!   busy lines. Both dialogs pin the buttons below the scrolling notices. Settings puts Close beside them.
//! - **Two hosts, one editor.** Only Settings shows Back. Both dialogs start a new recipe in Name and ask before
//!   closing over unsaved changes. Each [`Host`] decides where a departure goes.
//! - **Leaving asks first, and Delete confirms.** Back, Cancel and closing Add host ask "Save these changes before
//!   leaving?" while the form has unsaved changes. Closing Settings asks about all drafts together.
//!   Delete's confirmation stays inline in the footer. [`leaving`] has the editor's rules.
//! - **A disk too small for the snapshot is explained before Save.** Save never rebuilds, because a build bills, so
//!   making the disk smaller than the built snapshot stops new sandboxes until the user rebuilds from the list or
//!   chooses a larger disk. The Size block says so with both sizes ([`Editor::disk_note`]) and refuses nothing.
//! - **Hosts in the way are named.** A saved recipe lists the hosts known to use it, since they keep it from being
//!   deleted, and a delete the helm refuses over hosts lists every one of them above the answers ([`users`]).

mod credentials;
mod leaving;
mod users;

pub(super) use users::InUse as RecipeUsers;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::recipes::{
    CreateRecipe, DiskShortfall, RecipeSave, RecipeView, TUNNELS_CAP, TunnelField,
    check_recipe_name,
};
use gpui::{
    AnyElement, AnyWindowHandle, App, Context, Entity, EntityId, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window, div, px,
};

use super::draft::{Base, Draft};
use super::{Recipes, Tone};
use crate::components::tunnel::{Location, TunnelDraft, TunnelRow};
use crate::components::{
    Button, HoverHelp, RadioGroup, RadioOption, TextInput, TextInputState, Tier,
    capitalize_validation,
};
use crate::environment_ui::{self, ProviderUi, RecipePlaceUi};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Refusal, Work};
use crate::prompt::Inline;
use crate::session;
use crate::settings::Refused;
use crate::settings::choices::{self, FIELD_HEIGHT, LABEL_GAP};
use crate::theme::{self, metrics};
use credentials::{Agent, Choices};
pub(crate) use leaving::Departure;
use std::rc::Rc;

/// `.recipe-editor`: the gap between the editor's parts.
const EDITOR_GAP: f32 = 8.;
/// `.recipe-editor .recipe-editor-title`: 18 pixels, bold.
const TITLE_TEXT: f32 = 18.;
/// `div.checkout-root-label > span` in the editor: a block's caption (Size, Software, Tunnels) at 14 pixels, semibold.
const CAPTION_TEXT: f32 = 14.;
/// `.recipe-size`: the three size fields' columns and their gap.
const SIZE_COLUMNS: u16 = 3;
const SIZE_GAP: f32 = 8.;
/// The packages box starts four rows high, as the old `<textarea rows="4">` did.
const PACKAGE_ROWS: usize = 4;
/// The Save button's element id, which [`Refused`] names its busy line after (`recipe-save-busy`).
const SAVE: &str = "recipe-save";
/// The Delete button's element id.
const DELETE: &str = "recipe-delete";

/// The Software cards in the old order: each base's title and what it says about where it runs.
const BASES: [(Base, &str, &str); 4] = [
    (
        Base::TensorlakeUbuntu,
        "Managed Ubuntu",
        "Ubuntu with systemd, for Tensorlake sandboxes and Podman containers.",
    ),
    (
        Base::Image,
        "Your image",
        "Tensorlake only: an image in your project, by name.",
    ),
    (
        Base::Snapshot,
        "Your snapshot",
        "Tensorlake only: a snapshot in your project, by ID.",
    ),
    (
        Base::ContainerImage,
        "Container image",
        "Runs on Podman hosts.",
    ),
];

/// The help under the tunnel rows: what a tunnel does, and that everything inside can use it.
const TUNNELS_HELP: &str = "Forward localhost ports inside the sandbox or container to hosts reachable from the helm's \
                            machine. Anything running inside it, including agents, can use these tunnels.";

/// Requirements shared by all custom bases (R-XSY62). Only a container recipe names its own login account.
const REQUIREMENTS: &str = "Farhelm builds on top of this base. It must be Ubuntu or Debian with apt, boot systemd as \
                            init, allow passwordless sudo for the login user, and have bash, curl, and git installed. \
                            The build checks these first and fails if any are missing.";

/// `/api/tensorlake/recipes`, or with `name` the recipe's own route.
fn path(name: Option<&str>) -> Result<ApiPath, PathError> {
    match name {
        Some(name) => ApiPath::api(&["tensorlake", "recipes", name]),
        None => ApiPath::api(&["tensorlake", "recipes"]),
    }
}

/// What Save sends: `POST /api/tensorlake/recipes` with the name and the recipe for a new one, `PUT
/// /api/tensorlake/recipes/<name>` with the bare recipe for a saved one, whose URL is the name's only authority. Named in
/// a wordless refusal by its method and route: a recipe's name is the user's own, not an internal id. Turning either
/// into JSON cannot fail (strings, numbers and enums); if it ever did, the request would go without a body and the helm
/// would refuse it with its own words.
fn save_command(name: &str, saved: bool, recipe: RecipeSave) -> Result<Command, PathError> {
    let (method, path, body) = if saved {
        (
            Method::Put,
            path(Some(name))?,
            serde_json::to_value(recipe).ok(),
        )
    } else {
        let body = CreateRecipe {
            name: name.to_owned(),
            recipe,
        };
        (Method::Post, path(None)?, serde_json::to_value(body).ok())
    };
    let shown = format!("{} {}", method.as_str(), path.as_str());
    Ok(Command::new(Work::Save, method, path, body, shown))
}

/// One text field and the subscription that redraws the editor on each edit; dropping it drops both.
struct Input {
    state: TextInputState,
    _edits: Subscription,
}

impl Input {
    /// `state` holding `text`, redrawing the editor whenever the user edits it, so whatever reads the draft (Save's
    /// look, the error line) follows.
    fn new(
        state: TextInputState,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Input {
        state.set_text(text.to_owned(), window, cx);
        let edits = state.subscribe(window, cx, |_, _, _, cx| cx.notify());
        Input {
            state,
            _edits: edits,
        }
    }

    /// A single-line field holding `text`.
    fn line(text: &str, window: &mut Window, cx: &mut Context<Editor>) -> Input {
        Input::new(TextInputState::new(window, cx), text, window, cx)
    }

    /// A one-row field that keeps a pasted line break, for text whose check must refuse one (the label, R-CC888).
    /// [`Input::line`] would turn the break into a space, or leave it out at the end, and save text other than what was
    /// pasted.
    fn keeping_line_breaks(text: &str, window: &mut Window, cx: &mut Context<Editor>) -> Input {
        Input::new(
            TextInputState::new_keeping_line_breaks(window, cx),
            text,
            window,
            cx,
        )
    }

    /// An agent endpoint shows its example URL only while the field is empty.
    fn placeholder(
        text: &str,
        placeholder: &'static str,
        window: &mut Window,
        cx: &mut Context<Editor>,
    ) -> Input {
        let input = Input::line(text, window, cx);
        input.state.set_placeholder(placeholder, window, cx);
        input
    }

    fn text(&self, cx: &App) -> String {
        self.state.text(cx).to_string()
    }
}

/// Where an editor is open (the module docs, "Two hosts, one editor"): what decides the parts that differ between its
/// hosting dialogs, and where its departures go.
pub(in crate::settings) enum Host {
    /// Settings → Recipes, in place of the list, with Back beside the title. Departures go to the
    /// section ([`Recipes::depart`]).
    Recipes(WeakEntity<Recipes>),
    /// Add host's Tensorlake sandbox, in place of its fields, for "New recipe…": no Back, and focus starting in Name.
    /// Departures go to the callback.
    AddHost(Departed),
}

impl Host {
    /// Only Settings sequences saves across pages. Add host has no enclosing Settings save to wait for.
    fn save_blocked(&self, cx: &App) -> bool {
        match self {
            Self::Recipes(parent) => parent.upgrade().is_none_or(|recipes| {
                crate::settings::editor_save_blocked(&recipes.read(cx).dialog, cx)
            }),
            Self::AddHost(_) => false,
        }
    }

    /// Whether the editor draws Back above its title: in Settings, where it returns to the list; not in Add host,
    /// where the editor's Cancel is the way back to the form, as the old `in_add_host` editor had no Back.
    fn has_back(&self) -> bool {
        match self {
            Host::Recipes(_) => true,
            Host::AddHost(_) => false,
        }
    }
}

/// Why the last Save or Delete did nothing, as the editor's footer shows it.
enum Problem {
    /// Words alone: the form's own, or the helm's.
    Words(HostText),
    /// A local refusal that also points to one input. The row is a position in the failed
    /// draft, independent of the key that stays with a row across removals.
    Tunnel {
        reason: HostText,
        index: usize,
        field: TunnelField,
    },
    /// A delete refused over the hosts that use the recipe, which are listed rather than described.
    InUse(users::InUse),
}

impl Problem {
    /// What `refusal` leaves to show: the hosts it lists, or its words for every other refusal.
    fn of(refusal: &Refusal) -> Problem {
        users::InUse::of(refusal)
            .map_or_else(|| Problem::Words(refusal.words.clone()), Problem::InUse)
    }
}

/// What an editor hosted by Add host calls when it leaves: with its entity id, so a late reply never moves an editor
/// opened since; where it goes; the recipe's name once it is saved (a done create included), which Add host chooses;
/// the press the departure answers; and the window, when a press is at hand rather than a reply.
pub(crate) type Departed =
    Rc<dyn Fn(EntityId, Departure, Option<String>, &Mark, Option<&mut Window>, &mut App)>;

/// One recipe's editor (see the module docs). A view of its own, dropped by Back, Cancel, a done save, or the dialog
/// closing; a save it started goes on in the operation store without it.
pub(crate) struct Editor {
    /// Where the editor is open, and where its departures go.
    host: Host,
    /// The saved recipe's name, or `None` for a new recipe.
    saved: Option<String>,
    /// The draft as the editor opened it: what "unsaved changes" is measured against.
    baseline: Draft,
    name: Input,
    /// The display label: the one part of a saved recipe's naming that stays editable.
    label: Input,
    cpus: Input,
    memory_gb: Input,
    disk_gb: Input,
    base: Base,
    image: Input,
    snapshot_id: Input,
    container_reference: Input,
    container_user: Input,
    packages: Input,
    tunnels: Vec<TunnelRow>,
    /// The key the next added tunnel row takes.
    next_tunnel: u64,
    /// The GitHub token and each agent's choices, and the credential catalog they are chosen from.
    choices: Choices,
    /// Why the last Save or Delete sent nothing or was refused, with the draft as it stood then; shown while the draft
    /// is still that ([`Editor::error`]).
    error: Option<(Problem, Draft)>,
    /// Whether this editor's save is out.
    saving: bool,
    /// Settings' save loop and a waiting close hear this editor's save through it. Add host handles departure on its
    /// own.
    pub(in crate::settings) save_receipt: crate::settings::editing::SaveReceipt,
    /// Whether this editor's Delete is out.
    deleting: bool,
    /// The host window, for a Delete's answer, which arrives with no window at hand ([`leaving`]).
    window: AnyWindowHandle,
    /// The delete confirmation, while it is up in the answers' place, frozen on the recipe's name.
    delete_question: Option<Inline<String>>,
    /// Where the leave question's Save goes once the save it sent is done, and the press that answered it.
    leaving: Option<(Departure, Mark)>,
    /// Whether the last Save sent nothing because the recipe's key already had work in flight (a build, say).
    refused: Refused,
    /// Back takes initial focus for a saved recipe ([`Editor::start`]).
    back: FocusHandle,
    /// Save's handle survives a centered question taking and releasing focus around a refused save.
    save_focus: FocusHandle,
}

impl Editor {
    /// A new recipe's editor for Add host's Tensorlake sandbox, whose departures go to `departed` (the module docs).
    pub(crate) fn for_add_host(
        departed: Departed,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::new(Host::AddHost(departed), None, window, cx)
    }

    /// An editor for `existing`, or for a new recipe with the old starting values, open where `host` says.
    pub(super) fn new(
        host: Host,
        existing: Option<&RecipeView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let baseline = existing.map_or_else(Draft::new_recipe, Draft::from_view);
        let name = Input::line(&baseline.name, window, cx);
        if existing.is_some() {
            // R-M101V: the name "never changes"; renaming means creating a new recipe.
            name.state.set_read_only(true, cx);
        }
        let tunnels: Vec<TunnelRow> = baseline
            .tunnels
            .iter()
            .zip(0..)
            .map(|(tunnel, key)| {
                TunnelRow::new(key, Location::Recipe, tunnel, window, cx, |_, cx| {
                    cx.notify()
                })
            })
            .collect();
        let mut editor = Editor {
            host,
            saved: existing.map(|view| view.name.clone()),
            choices: Choices::new(&baseline, window, cx),
            label: Input::keeping_line_breaks(&baseline.label, window, cx),
            cpus: Input::line(&baseline.cpus, window, cx),
            memory_gb: Input::line(&baseline.memory_gb, window, cx),
            disk_gb: Input::line(&baseline.disk_gb, window, cx),
            base: baseline.base,
            image: Input::line(&baseline.image, window, cx),
            snapshot_id: Input::line(&baseline.snapshot_id, window, cx),
            container_reference: Input::line(&baseline.container_reference, window, cx),
            container_user: Input::line(&baseline.container_user, window, cx),
            packages: Input::new(
                TextInputState::new_growing(PACKAGE_ROWS, window, cx),
                &baseline.packages,
                window,
                cx,
            ),
            next_tunnel: tunnels.len() as u64,
            tunnels,
            name,
            baseline,
            error: None,
            saving: false,
            save_receipt: crate::settings::editing::SaveReceipt::default(),
            deleting: false,
            window: window.window_handle(),
            delete_question: None,
            leaving: None,
            refused: Refused::default(),
            back: cx.focus_handle().tab_stop(true),
            save_focus: cx.focus_handle().tab_stop(true),
        };
        editor.read_credentials(cx);
        editor
    }

    /// Start typing a new recipe's name immediately in either dialog. A saved name is fixed, so Edit starts on Back.
    pub(crate) fn start(&self, cx: &App) -> FocusHandle {
        if self.saved.is_some() {
            self.back.clone()
        } else {
            self.name.state.focus_handle(cx)
        }
    }

    /// Open the production inline question for a saved recipe's Delete.
    #[cfg(test)]
    pub(in crate::settings) fn ask_delete_for_golden(
        &mut self,
        question: crate::settings::SavedRecipeQuestion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self.saved.clone().expect("the golden has a saved recipe");
        let asked = if matches!(question, crate::settings::SavedRecipeQuestion::DeleteAnyway) {
            leaving::DeleteQuestion::Captures
        } else {
            leaving::DeleteQuestion::First
        };
        let mark = crate::focus::Mark::take(cx);
        self.ask_recipe_delete(name, asked, Default::default(), &mark, window, cx);
        assert!(
            self.delete_question
                .as_ref()
                .is_some_and(|question| question.is_open(cx)),
            "the golden's saved recipe must have an open delete question"
        );
    }

    /// Show a Delete refused over `hosts`, each an id and the name the helm sent, as the helm's reply would.
    #[cfg(test)]
    pub(in crate::settings) fn refuse_delete_for_golden(
        &mut self,
        hosts: &[(i64, &str)],
        cx: &mut Context<Self>,
    ) {
        self.error = Some((
            Problem::InUse(users::InUse::for_golden(hosts)),
            self.draft(cx),
        ));
        cx.notify();
    }

    /// The draft the form holds now: every field's text, the chosen base, the tunnel rows and the credential choices.
    ///
    /// Every field is listed here, with no struct update from the baseline, so a field added to [`Draft`] fails to
    /// compile until the form reads it, rather than quietly coming back as it was loaded.
    pub(in crate::settings) fn draft(&self, cx: &App) -> Draft {
        let claude = self.choices.drafted(Agent::Claude, cx);
        let codex = self.choices.drafted(Agent::Codex, cx);
        Draft {
            name: self.name.text(cx),
            label: self.label.text(cx),
            saved_size: self.baseline.saved_size,
            cpus: self.cpus.text(cx),
            memory_gb: self.memory_gb.text(cx),
            disk_gb: self.disk_gb.text(cx),
            base: self.base,
            packages: self.packages.text(cx),
            image: self.image.text(cx),
            snapshot_id: self.snapshot_id.text(cx),
            container_reference: self.container_reference.text(cx),
            container_user: self.container_user.text(cx),
            claude: claude.endpoint,
            codex: codex.endpoint,
            claude_mode: claude.mode,
            codex_mode: codex.mode,
            github_token_credential: self.choices.github(),
            tunnels: self.tunnels.iter().map(|row| row.draft(cx)).collect(),
        }
    }

    /// What saving the disk size in the form would do to new sandboxes, while the recipe's snapshot needs a larger one.
    ///
    /// It reads the snapshot from the pushed place each time it draws, as the recipe's row does, so a rebuild that
    /// finishes while the editor is open removes it. A new recipe has no snapshot, and a size the form can't read is
    /// left to Save's own check.
    fn disk_note(&self, cx: &App) -> Option<String> {
        let place = super::places::snapshot_place(self.saved.as_deref()?, cx)?;
        let snapshot = match ProviderUi::recipe_place(&place.details) {
            RecipePlaceUi::Snapshots(details) => details.snapshot.as_ref()?.disk_gb,
            RecipePlaceUi::Image(_) => return None,
        };
        let chosen = self.disk_gb.text(cx).trim().parse::<u32>().ok()?;
        if chosen >= snapshot {
            return None;
        }
        let short = DiskShortfall {
            chosen_gb: chosen,
            snapshot_gb: snapshot,
        };
        Some(
            ProviderUi::SNAPSHOTS
                .disk_shortfall_words(short)?
                .before_save,
        )
    }

    /// The text field drawn under element id `id`, for tests that move focus into it by keyboard: GPUI Kit's fields carry
    /// no element id of their own, so a test asks the field's state whether it holds focus.
    #[cfg(test)]
    pub(in crate::settings) fn field(&self, id: &str) -> Option<&TextInputState> {
        let input = match id {
            "recipe-name" => &self.name,
            "recipe-label" => &self.label,
            "recipe-cpus" => &self.cpus,
            "recipe-memory" => &self.memory_gb,
            "recipe-disk" => &self.disk_gb,
            "recipe-image" => &self.image,
            "recipe-snapshot-id" => &self.snapshot_id,
            "recipe-container-reference" => &self.container_reference,
            "recipe-container-user" => &self.container_user,
            "recipe-packages" => &self.packages,
            "recipe-claude-url" => self.choices.url(Agent::Claude),
            "recipe-codex-url" => self.choices.url(Agent::Codex),
            _ => return None,
        };
        Some(&input.state)
    }

    /// Whether the form differs from what the editor opened with.
    fn dirty(&self, cx: &App) -> bool {
        self.draft(cx) != self.baseline
    }

    /// A pending delete has already made the user's intention about this draft explicit.
    pub(in crate::settings) fn edit_state(&self, cx: &App) -> crate::settings::editing::EditState {
        crate::settings::editing::EditState::of(self.saving, self.asks_before_leaving(cx))
    }

    /// The error to show: the last one, while the draft is still what it was when it came.
    fn error(&self, cx: &App) -> Option<&Problem> {
        self.error
            .as_ref()
            .filter(|(_, draft)| *draft == self.draft(cx))
            .map(|(problem, _)| problem)
    }

    /// Only the draft that produced the error can give its row number meaning. A removal can
    /// put another row at the same position, even if the invalid input itself is unchanged.
    fn tunnel_error(&self, cx: &App) -> Option<(usize, TunnelField)> {
        match self.error(cx)? {
            Problem::Tunnel { index, field, .. } => Some((*index, *field)),
            Problem::Words(_) | Problem::InUse(_) => None,
        }
    }

    /// The input to reveal for a failed Save. A save or delete clears the old error when it
    /// starts, so a busy editor has no input to reveal. Settings also uses this when a recipe
    /// stops a closing save, but only the close sequence knows whether to show that page.
    pub(in crate::settings) fn invalid_tunnel(&self, cx: &App) -> Option<&TextInputState> {
        let (index, field) = self.tunnel_error(cx)?;
        Some(self.tunnels.get(index)?.field(field))
    }

    /// Every text field, for locking them all while a save is out.
    fn inputs(&self) -> impl Iterator<Item = &TextInputState> {
        [
            &self.name,
            &self.label,
            &self.cpus,
            &self.memory_gb,
            &self.disk_gb,
            &self.image,
            &self.snapshot_id,
            &self.container_reference,
            &self.container_user,
            &self.packages,
        ]
        .into_iter()
        .chain(self.choices.inputs())
        .map(|input| &input.state)
        .chain(self.tunnels.iter().flat_map(TunnelRow::inputs))
    }

    /// Mark the save out or settled, locking the form while it is out ([`Editor::lock`]).
    fn set_saving(&mut self, saving: bool, cx: &mut App) {
        self.saving = saving;
        self.lock(cx);
    }

    /// Every field read-only while a save or a delete is out, as the old editor's `readonly: locked`, and editable
    /// again after, except a saved recipe's name, which never is.
    fn lock(&self, cx: &mut App) {
        let busy = self.busy();
        for input in self.inputs() {
            input.set_read_only(busy, cx);
        }
        self.name
            .state
            .set_read_only(busy || self.saved.is_some(), cx);
    }

    /// The editor's Save button and its leave question both act on a visible form. The prompt
    /// has already returned focus by the time it calls us. A closing Settings save calls
    /// [`Self::save`] directly since the user may be typing on another page.
    fn save_visible(&mut self, mark: &Mark, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.host.save_blocked(cx) {
            return false;
        }
        let sent = self.save(cx);
        if !sent && let Some(input) = self.invalid_tunnel(cx) {
            // The pinned error takes space from the scrolling form on either mount.
            let target = input.focus_handle(cx);
            crate::focus::focus_in_layer(
                crate::focus::LayerTarget::AfterLayout(&target),
                mark,
                window,
                cx,
            );
        }
        sent
    }

    /// Save (see the module docs): check, then create or update under the recipe's key, and say whether it was sent.
    /// Does nothing while a save or delete is out, when Save is drawn busy.
    pub(in crate::settings) fn save(&mut self, cx: &mut Context<Self>) -> bool {
        if self.busy() {
            return false;
        }
        let draft = self.draft(cx);
        let name = match &self.saved {
            Some(saved) => saved.clone(),
            None => draft.name.trim().to_owned(),
        };
        if self.saved.is_none()
            && let Err(reason) = check_recipe_name(&name)
        {
            self.fail(capitalize_validation(reason.to_owned()), draft, cx);
            return false;
        }
        let recipe = match draft.to_save() {
            Ok(recipe) => recipe,
            Err(error) => {
                let reason = HostText::from_host(capitalize_validation(error.message));
                let problem = match error.target {
                    Some((index, field)) => Problem::Tunnel {
                        reason,
                        index,
                        field,
                    },
                    None => Problem::Words(reason),
                };
                self.error = Some((problem, draft));
                cx.notify();
                return false;
            }
        };
        let command = match save_command(&name, self.saved.is_some(), recipe) {
            Ok(command) => command,
            Err(error) => {
                tracing::debug!(?error, "recipe save not built");
                return false;
            }
        };
        let Some(operations) = session::current_operations(cx) else {
            return false;
        };
        let key = OpKey::recipe(&name);
        let mark = Mark::take(cx);
        let editor = cx.weak_entity();
        let sent = draft;
        let forgetting = key.clone();
        let created = name.clone();
        let started = operations.update(cx, |operations, cx| {
            operations.start(&key, command, cx, move |settled, cx| {
                let refusal = match &settled.outcome {
                    Outcome::Refused(refusal) => refusal.words.clone(),
                    Outcome::Done(_) | Outcome::Accepted(_) => {
                        let _ = editor.update(cx, |editor, cx| {
                            // The recipe is saved now: the departure that follows carries its name, which is how
                            // Add host learns which recipe to choose (Settings' editor is dropped by the same
                            // departure). Recorded before `set_saving` locks the fields again, so a saved recipe's
                            // name is never editable.
                            editor.saved = Some(created);
                            editor.set_saving(false, cx);
                            // Departure still needs the press that finish consumes.
                            editor.saved(&mark, cx);
                            editor.save_receipt.finish(true, cx);
                        });
                        return;
                    }
                };
                let shown = editor
                    .update(cx, |editor, cx| {
                        editor.set_saving(false, cx);
                        editor.save_receipt.finish(false, cx);
                        // A refused save keeps the editor open, so a leave its question asked for does not happen.
                        editor.leaving = None;
                        editor.error = Some((Problem::Words(refusal), sent));
                        cx.notify();
                    })
                    .is_ok();
                // Shown here, so it leaves the key the row's build shares (the module docs).
                if shown && let Some(operations) = session::current_operations(cx) {
                    operations.update(cx, |operations, cx| operations.forget(&forgetting, cx));
                }
            })
        });
        let sent = started.is_ok();
        self.started(started, cx);
        sent
    }

    /// Record `words` as why Save sent nothing, against `draft`, the form as it stood.
    fn fail(&mut self, words: String, draft: Draft, cx: &mut Context<Self>) {
        self.error = Some((Problem::Words(HostText::from_host(words)), draft));
        cx.notify();
    }

    /// After a Save was asked: a started one locks the form, drops the last error and takes an unanswered inline Delete
    /// confirmation away, since the newer answer (a Save from Settings' close question or from the editor's own leave
    /// question, say) wins over it (R-2805S); a busy key says so ([`Refused`]).
    fn started(&mut self, started: Result<(), NotStarted>, cx: &mut Context<Self>) {
        self.refused.record(SAVE, &started);
        match started {
            Ok(()) => {
                self.error = None;
                self.delete_question = None;
                self.set_saving(true, cx);
            }
            Err(not_started) => tracing::debug!(?not_started, "recipe not saved"),
        }
        cx.notify();
    }

    /// Keep valid size edits when hiding the card. If the edit was incomplete, switching back
    /// should offer the saved size again (or the same editable defaults as a new recipe).
    fn choose_base(&mut self, base: Base, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        self.base = base;
        if self.draft(cx).resets_size(base) {
            self.cpus
                .state
                .set_text(self.baseline.cpus.clone(), window, cx);
            self.memory_gb
                .state
                .set_text(self.baseline.memory_gb.clone(), window, cx);
            self.disk_gb
                .state
                .set_text(self.baseline.disk_gb.clone(), window, cx);
        }
        cx.notify();
    }

    /// Start typing in the new Inside port. Only an explicit Add asks for focus, so loading
    /// existing tunnels still leaves the editor's opening focus to its host.
    fn add_tunnel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let mark = Mark::take(cx);
        let row = TunnelRow::new(
            self.next_tunnel,
            Location::Recipe,
            &TunnelDraft::default(),
            window,
            cx,
            |_, cx| cx.notify(),
        );
        self.next_tunnel += 1;
        let listener = row.field(TunnelField::Listener).focus_handle(cx);
        self.tunnels.push(row);
        crate::focus::focus_in_layer(&listener, &mark, window, cx);
        cx.notify();
    }

    /// A row's Remove: drop the row `key` and its text.
    fn remove_tunnel(&mut self, key: u64, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        self.tunnels.retain(|row| row.key != key);
        cx.notify();
    }

    /// Add host pins Cancel and Save below the optional outcome. It only creates recipes, so it
    /// never needs to know whether a Delete confirmation has replaced the buttons.
    pub(crate) fn actions(editor: &Entity<Editor>, cx: &App) -> (AnyElement, Option<AnyElement>) {
        let (row, outcome, _) = Self::footer(editor, false, cx);
        (row, outcome)
    }

    /// Both dialogs pin the row. Settings uses ghost buttons beside Close and hides Close while
    /// the inline delete confirmation occupies the row (the third return value).
    pub(in crate::settings) fn footer(
        editor: &Entity<Editor>,
        save_loop_active: bool,
        cx: &App,
    ) -> (AnyElement, Option<AnyElement>, bool) {
        let this = editor.read(cx);
        let in_settings = this.host.has_back();
        let weak = editor.downgrade();
        let busy = this.busy();
        let question = this
            .delete_question
            .as_ref()
            .filter(|delete| delete.is_open(cx))
            .map(|delete| {
                // The pinned action row sizes its children by their contents. Give the whole question the available
                // width so its warning wraps inside the footer before Cancel and Delete are laid out.
                if in_settings {
                    div()
                        .min_w_0()
                        .w_full()
                        .child(delete.clone())
                        .into_any_element()
                } else {
                    delete.clone().into_any_element()
                }
            });
        let confirming = question.is_some();
        let row = question.unwrap_or_else(|| {
            let delete = this.saved.is_some().then(|| {
                let weak = weak.clone();
                Button::new(
                    DELETE,
                    if this.deleting {
                        "Deleting…"
                    } else {
                        "Delete"
                    },
                    HoverHelp::tooltip("Delete this recipe").below(),
                    Role::Button,
                )
                .tier(if in_settings {
                    Tier::DangerGhost
                } else {
                    Tier::Neutral
                })
                .disabled(this.saving)
                .busy(this.deleting)
                .on_click(move |_, window, cx| {
                    let _ = weak.update(cx, |editor, cx| editor.ask_delete(window, cx));
                })
            });
            let cancel = {
                let weak = weak.clone();
                Button::new(
                    "recipe-cancel",
                    "Cancel",
                    HoverHelp::tooltip(
                        "Go back without saving (asks first if you have unsaved changes)",
                    )
                    .below(),
                    Role::Button,
                )
                .tier(if in_settings {
                    Tier::Ghost
                } else {
                    Tier::Neutral
                })
                .disabled(busy)
                .on_click(move |_, window, cx| {
                    let _ = weak.update(cx, |editor, cx| editor.leave(window, cx));
                })
            };
            let save = {
                let weak = weak.clone();
                Button::new(
                    SAVE,
                    if this.saving { "Saving…" } else { "Save" },
                    HoverHelp::tooltip("Save this recipe").below(),
                    Role::Button,
                )
                .accessible_name("Save")
                .tier(Tier::Primary)
                .focus(&this.save_focus)
                // The old Save was `aria-disabled` while a saved recipe had no unsaved changes, and still saved when
                // pressed.
                .refused(this.saved.is_some() && !this.dirty(cx))
                // Busy, not disabled, while saving, so a pressed Save keeps focus (R-7P3DR); disabled while a delete is
                // out, which has the busy look on Delete.
                .busy(this.saving || (!this.deleting && save_loop_active))
                .disabled(this.deleting)
                .on_click(move |_, window, cx| {
                    let _ = weak.update(cx, |editor, cx| {
                        editor.save_visible(&Mark::take(cx), window, cx);
                    });
                })
            };
            // `.recipe-editor-actions`: Delete pushed to the start (`margin-right: auto`), the rest at the end.
            div()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap(px(8.))
                .children(delete.map(|delete| div().mr_auto().child(delete)))
                .child(cancel)
                .child(save)
                .into_any_element()
        });
        let error = this.error(cx);
        let busy_line = choices::busy_line(&this.refused, SAVE, cx);
        let outcome = (error.is_some() || busy_line.is_some()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(error.map(|problem| {
                    match problem {
                        // A refused Delete can include output from removing an image.
                        Problem::Words(reason) => choices::failure_sentence(
                            "recipe-editor-error",
                            HostSentence::new("recipe-editor-error").host_lines(reason),
                            cx,
                        )
                        .into_any_element(),
                        Problem::Tunnel { reason, .. } => {
                            choices::failure_outcome("recipe-editor-error", reason, cx)
                                .into_any_element()
                        }
                        Problem::InUse(hosts) => {
                            let recipe = this.saved.as_deref().unwrap_or_default();
                            let reason = HostText::from_host(hosts.reason(recipe));
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(LABEL_GAP))
                                .child(choices::failure_outcome("recipe-editor-error", &reason, cx))
                                .child(hosts.list(cx))
                                .into_any_element()
                        }
                    }
                }))
                .children(busy_line)
                .into_any_element()
        });
        (row, outcome, confirming)
    }
}

/// A block's caption (`div.checkout-root-label > span`): Size, Software, Tunnels.
fn caption(text: &'static str, cx: &App) -> gpui::Div {
    div()
        .text_size(px(CAPTION_TEXT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::color(theme::palette(cx).fg_0))
        .child(text)
}

/// A field's label (`label.checkout-root-label > span`), at 13 pixels in the secondary ink: smaller than the blocks'
/// captions.
fn label(text: &'static str, edited: bool, cx: &App) -> gpui::Div {
    let palette = theme::palette(cx);
    crate::settings::editing::caption(text, edited.then_some(palette))
        .text_size(metrics::TEXT_MD)
        .text_color(theme::color(palette.fg_1))
}

/// A labelled single-line field, as wide as its column: `text` over `input`, drawn under `id`'s debug selector so tests
/// and the test bridge find it, monospace when `mono` (names, images and hosts, as the old `font-mono` fields).
fn field(
    text: &'static str,
    id: impl Into<SharedString>,
    input: &Input,
    help: &'static str,
    mono: bool,
    edited: bool,
    cx: &App,
) -> gpui::Div {
    let id: SharedString = id.into();
    let input = TextInput::new(id.clone(), &input.state, text, HoverHelp::tooltip(help))
        .height(px(FIELD_HEIGHT));
    let input = if mono { input.monospace() } else { input };
    div()
        .flex()
        .flex_col()
        .gap(px(LABEL_GAP))
        .w_full()
        .min_w_0()
        .child(label(text, edited, cx))
        .child(
            div()
                .w_full()
                .debug_selector(move || id.to_string())
                .child(input),
        )
}

/// Settings separates a group's heading from the card. Add host places the same contents in its own form.
fn editor_group(heading: gpui::Div, contents: gpui::Div, in_settings: bool, cx: &App) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(LABEL_GAP))
        .child(heading)
        .child(if in_settings {
            crate::settings::card::rows([contents], cx)
        } else {
            contents
        })
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Label stays editable on saved recipes too. Enter there leaves the draft alone
        // in Settings and Add host, even with a partially typed size or tunnel.
        if !self.busy() && self.asks_before_leaving(cx) {
            crate::focus::card_fallback(&self.label.state.focus_handle(cx), window, cx);
        }
        let palette = theme::palette(cx);
        let in_settings = self.host.has_back();
        // Mark the same text differences the editor uses to decide whether leaving needs an answer. Add host
        // hosts this editor inside its own form and keeps its original labels.
        let edited = |input: &Input, saved: &str| in_settings && input.text(cx) != saved;
        let caption_with_dot = |text, changed: bool| {
            if in_settings {
                crate::settings::editing::caption(text, changed.then_some(palette))
                    .text_size(metrics::TEXT_MD)
                    .font_weight(FontWeight::SEMIBOLD)
            } else {
                caption(text, cx)
            }
        };
        // The body is also used to create a recipe during Add host. Its wording, order and spacing are shared.
        let wrap = |content| {
            if in_settings {
                crate::settings::card::rows([content], cx)
            } else {
                content
            }
        };
        let weak = cx.weak_entity();
        // Every control is unavailable while a save or a delete is out, as the old editor's `locked`.
        let busy = self.busy();
        let title = match &self.saved {
            Some(name) => format!("Recipe: {name}"),
            None => "New recipe".to_owned(),
        };

        let back = {
            let weak = weak.clone();
            Button::new(
                "recipe-back",
                "‹ Recipes",
                HoverHelp::tooltip("Back to recipes (asks first if you have unsaved changes)"),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .compact()
            .focus(&self.back)
            .disabled(busy)
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |editor, cx| editor.leave(window, cx));
            })
        };
        let heading = div()
            .id("recipe-editor-title")
            .debug_selector(|| "recipe-editor-title".to_owned())
            .role(Role::Heading)
            .aria_label(title.clone())
            .text_size(if in_settings {
                metrics::TEXT_MD
            } else {
                px(TITLE_TEXT)
            })
            .font_weight(if in_settings {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::BOLD
            })
            .text_color(theme::color(palette.fg_0))
            .child(title.clone());

        // `.recipe-size`: CPUs, memory and disk side by side, each with its Usage Credits hint under it.
        let size_field = |text: &'static str,
                          id: &'static str,
                          input: &Input,
                          saved: &str,
                          hint: &'static str| {
            field(
                text,
                id,
                input,
                "A whole number",
                false,
                edited(input, saved),
                cx,
            )
            .child(
                div()
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.fg_1))
                    .child(hint),
            )
        };
        let size = div()
            .grid()
            .grid_cols(SIZE_COLUMNS)
            .gap(px(SIZE_GAP))
            .child(size_field(
                "CPUs",
                "recipe-cpus",
                &self.cpus,
                &self.baseline.cpus,
                "1–4 on Usage Credits",
            ))
            .child(size_field(
                "Memory, GB",
                "recipe-memory",
                &self.memory_gb,
                &self.baseline.memory_gb,
                "1–8 per CPU on Usage Credits",
            ))
            .child(size_field(
                "Disk, GB",
                "recipe-disk",
                &self.disk_gb,
                &self.baseline.disk_gb,
                "10–100 on Usage Credits",
            ));

        let draft = self.draft(cx);
        let cards = {
            let weak = weak.clone();
            BASES
                .into_iter()
                .fold(
                    RadioGroup::new(
                        "recipe-base",
                        "Software",
                        HoverHelp::tooltip(
                            "Base image for sandboxes and containers created from this recipe",
                        ),
                        Role::Group,
                    )
                    .cards(),
                    |group, (base, title, help)| {
                        // The description is the card's accessible description; the hover help repeats it, as the
                        // Terminal section's described choices do.
                        group.option(
                            RadioOption::new(title, HoverHelp::tooltip(help), base)
                                .discards(draft.resets_size(base))
                                .description(help),
                        )
                    },
                )
                .chosen(Some(self.base))
                .disabled(busy)
                .on_change(move |&base, window, cx| {
                    let _ = weak.update(cx, |editor, cx| editor.choose_base(base, window, cx));
                })
        };
        let cards = if in_settings {
            cards.card_columns(2)
        } else {
            cards
        };
        // The chosen base's own fields, then the custom-base note under any base but managed Ubuntu.
        let requirements = |note: SharedString| {
            choices::help(note.clone(), cx)
                .id("recipe-base-requirements")
                .debug_selector(|| "recipe-base-requirements".to_owned())
                .role(Role::Note)
                .aria_label(note)
                .into_any_element()
        };
        let base_fields: Vec<AnyElement> = match self.base {
            Base::TensorlakeUbuntu => Vec::new(),
            Base::Image => vec![
                field(
                    "Image",
                    "recipe-image",
                    &self.image,
                    "A Tensorlake image's name",
                    true,
                    edited(&self.image, &self.baseline.image),
                    cx,
                )
                .into_any_element(),
                choices::help(
                    "A Tensorlake image in your project. Run tl sbx image ls to list them.",
                    cx,
                )
                .into_any_element(),
                requirements(REQUIREMENTS.into()),
            ],
            Base::Snapshot => vec![
                field(
                    "Snapshot ID",
                    "recipe-snapshot-id",
                    &self.snapshot_id,
                    "A Tensorlake snapshot's ID",
                    true,
                    edited(&self.snapshot_id, &self.baseline.snapshot_id),
                    cx,
                )
                .into_any_element(),
                choices::help(
                    "A Tensorlake snapshot in your project. Run tl sbx checkpoint ls to list them.",
                    cx,
                )
                .into_any_element(),
                requirements(REQUIREMENTS.into()),
            ],
            Base::ContainerImage => vec![
                field(
                    "Container image",
                    "recipe-container-reference",
                    &self.container_reference,
                    "Include the registry in the image name, for example docker.io/library/ubuntu:24.04. For a private image, run podman login on the container host first.",
                    true,
                    edited(
                        &self.container_reference,
                        &self.baseline.container_reference,
                    ),
                    cx,
                )
                .into_any_element(),
                field(
                    "Container login user",
                    "recipe-container-user",
                    &self.container_user,
                    "The account sessions log in as inside the container",
                    true,
                    edited(&self.container_user, &self.baseline.container_user),
                    cx,
                )
                .into_any_element(),
                requirements(format!("The account you enter in \"Container login user\" must already exist in the image. {REQUIREMENTS}").into()),
            ],
        };

        let packages = div()
            .flex()
            .flex_col()
            .gap(px(LABEL_GAP))
            .w_full()
            .min_w_0()
            .child(label(
                "Ubuntu packages",
                edited(&self.packages, &self.baseline.packages),
                cx,
            ))
            .child(
                div()
                    .w_full()
                    .debug_selector(|| "recipe-packages".to_owned())
                    .child(
                        TextInput::new(
                            "recipe-packages",
                            &self.packages.state,
                            "Ubuntu packages",
                            HoverHelp::tooltip(
                                "Ubuntu packages to install, separated by spaces or new lines",
                            ),
                        )
                        .monospace(),
                    ),
            );

        let invalid = self.tunnel_error(cx);
        let tunnels = self.tunnels.iter().enumerate().map(|(index, row)| {
            let key = row.key;
            let weak = weak.clone();
            // Loaded keys are the original indices. Removing a row changes only the visible
            // numbering, and added rows have no saved counterpart.
            let saved = self.baseline.tunnels.get(key as usize);
            let field = invalid
                .filter(|(row, _)| *row == index)
                .map(|(_, field)| field);
            row.render(index, busy, saved, field, cx, move |_, _, cx| {
                let _ = weak.update(cx, |editor, cx| editor.remove_tunnel(key, cx));
            })
        });
        // The cap applies on Save. As before, the draft can have extra rows.
        let limit = format!("Up to {TUNNELS_CAP} tunnels per recipe");
        let add_tunnel = Button::new(
            "recipe-add-tunnel",
            "Add tunnel",
            HoverHelp::tooltip(
                "Forward a port inside the sandbox or container to a host and port reachable from the helm",
            ),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .disabled(busy)
        .on_click({
            let weak = weak.clone();
            move |_, window, cx| {
                let _ = weak.update(cx, |editor, cx| editor.add_tunnel(window, cx));
            }
        });

        let title_row = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .children(in_settings.then_some(back))
            .child(heading);
        let name = wrap(div().flex().flex_col().gap(px(EDITOR_GAP))
            .child(field(
                "Name",
                "recipe-name",
                &self.name,
                "The recipe's name; it can't be changed later",
                true,
                edited(&self.name, &self.baseline.name),
                cx,
            ))
            .child(choices::help(
                "Can't be changed later. Hosts refer to their recipe by name. Lowercase letters, digits and hyphens.",
                cx,
            ))
            .child(field(
                "Label",
                "recipe-label",
                &self.label,
                "A description you can change at any time",
                false,
                edited(&self.label, &self.baseline.label),
                cx,
            ))
            .child(choices::help(
                "Optional. Shown beside the name when you choose a recipe.",
                cx,
            )));
        // Right under the name, so the user meets the hosts that hold the recipe before reaching Delete in the footer.
        let users = self
            .saved
            .as_deref()
            .and_then(|recipe| users::preview(recipe, cx))
            .map(|hosts| {
                editor_group(
                    caption_with_dot(users::HEADING, false),
                    hosts,
                    in_settings,
                    cx,
                )
                .id("recipe-users-group")
                .debug_selector(|| "recipe-users-group".to_owned())
            });
        let base = draft.recipe_base();
        let size_heading = if in_settings {
            crate::settings::card::heading("Size", Some("Tensorlake sandboxes only"), None, cx)
        } else {
            caption("Size (Tensorlake sandboxes only)", cx)
        };
        let size = editor_group(
            size_heading,
            div()
                .flex()
                .flex_col()
                .gap(px(EDITOR_GAP))
                .child(size)
                .child(choices::help(
                    "Tensorlake decides which sizes your plan allows.",
                    cx,
                ))
                // A note, not a status: it follows the digits as they are typed, and announcing every one would talk
                // over the typing.
                .children(self.disk_note(cx).map(|words| {
                    choices::outcome_line(
                        "recipe-disk-note",
                        Role::Note,
                        Tone::Warning.ink(palette),
                    )
                    .aria_label(words.clone())
                    .child(words)
                })),
            in_settings,
            cx,
        );
        // Build help distinguishes the container artifact from the billed Tensorlake snapshot.
        let software = editor_group(
            caption_with_dot("Software", self.base != self.baseline.base),
            div().flex().flex_col().gap(px(EDITOR_GAP)).child(cards)
            .children(base_fields)
            .child(packages)
            .child(choices::help(
                "Optional. Separated by spaces or new lines. Changes take effect at the next recipe build.",
                cx,
            ))
            .child(choices::help(environment_ui::recipe_build_help(&base), cx)),
            in_settings, cx);
        let tunnels = editor_group(
            caption_with_dot(
                "Tunnels to your side",
                self.tunnels.iter().map(|row| row.draft(cx)).ne(self
                    .baseline
                    .tunnels
                    .iter()
                    .cloned()),
            ),
            div()
                .flex()
                .flex_col()
                .gap(px(EDITOR_GAP))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(LABEL_GAP))
                        .children(tunnels)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .flex_wrap()
                                .gap(px(EDITOR_GAP))
                                .child(add_tunnel)
                                .child(
                                    choices::help(limit.clone(), cx)
                                        .id("recipe-tunnels-limit")
                                        .role(Role::Note)
                                        .aria_label(limit),
                                ),
                        ),
                )
                // A note with its words as its name, as a host's tunnel settings have, because it says who can connect.
                .child(
                    choices::help(TUNNELS_HELP, cx)
                        .id("recipe-tunnels-help")
                        .role(Role::Note)
                        .aria_label(TUNNELS_HELP),
                ),
            in_settings,
            cx,
        );
        div()
            .id("recipe-editor")
            .role(Role::Region)
            .aria_label(title)
            .flex()
            .flex_col()
            .gap(px(EDITOR_GAP))
            .w_full()
            .min_w_0()
            .child(title_row)
            .child(choices::help(
                "Software and credentials for new container and sandbox sessions.",
                cx,
            ))
            .child(name)
            .children(users)
            .children(base.requires_size().then_some(size))
            .child(software)
            .child(tunnels)
            .children(self.credential_blocks(cx))
            .children(
                self.saved
                    .is_some()
                    .then(|| choices::help(environment_ui::recipe_edit_help(&base), cx)),
            )
    }
}
