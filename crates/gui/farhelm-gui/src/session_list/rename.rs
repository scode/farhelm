//! The naming editor changes a session title, changes a group name or
//! creates one group for a selection. All three share the draft and focus
//! rules. The helm validates the name for its subject.
//!
//! R-W077Z: "A list rename opens in a list-owned modal editor", owned by the list, not by the row-actions popup. The
//! editor is a dialog of the layer manager, centered over a veil, not a popover anchored to a row, so a listing that
//! reorders, filters or fails under it never moves or closes its field. Ported from the old app's `rename.rs`
//! (`RenameForm`, `RenameDialog`) and the editor ownership in `list/view.rs` at reference commit `24bc0580`.
//!
//! Here's the TLDR of its rules:
//!
//! - **The draft.** The field is a [`DraftInput`] seeded from the session's raw title ([`HostText::raw`]), so saving it
//!   untouched sends back the helm's own bytes, hidden characters included. Until the user edits it, the draft follows
//!   a rename the helm pushes (the command line, an agent); once edited, a push never overwrites it (R-RBT5F: "A
//!   refresh never changes what the user is typing"). It does not follow while a save is in flight. An untouched draft
//!   whose save the helm refused takes up the current title again.
//! - **The current title, escaped.** The field draws the raw title, so invisible and direction-changing characters in
//!   it go unseen. Whenever escaping changes the current title, the body also shows it escaped ("Current title:", or
//!   "Current name:" for a group), following the title the helm pushes (R-HT9A2, R-NNG26). Ordinary titles get no such
//!   line and, with nothing else to say, no body.
//! - **Saving.** Save, or Enter in the field, sends exactly what the field holds: no trimming, no emptiness check, no
//!   screening ([`command`]). The field keeps a pasted line feed ([`TextInputState::new_keeping_line_breaks`]),
//!   so a title the supervisor refuses reaches the supervisor, and its refusal is what the user reads. A refusal keeps
//!   the draft and shows the helm's words, escaped, under the field. A timely success closes the editor. Past the
//!   helm's reply bound the field is editable again. See R-XRY0V for when a late result closes the editor.
//!   While a save is in flight the field is read-only, Cancel and Close are disabled, Escape does nothing (the layer
//!   manager asks the editor's dismissal hook), and Save draws busy and ignores presses (R-SA17S).
//!   Save is busy rather than disabled because a disabled
//!   button gives up focus, and the old app kept a clicked Save focused. A Save that is turned off because the subject
//!   is gone is drawn and behaves the same way.
//! - **Focus.** It starts in the title field, and Tab follows R-SA17S's order, with Close first even though it is
//!   visually to the field's right. The body holds only text, so while it shows it is a stop of its own that the arrow
//!   and page keys scroll (R-A06TZ): an escaped title or a refusal can be far longer than the window. Closing it,
//!   however it closes, moves focus only if focus is still inside it. That is the layer manager's rule, and it is also
//!   the rule decided for a successful save ([`crate::operations::Settled::user_moved_on`]). Opened from a row's menu,
//!   focus then goes back to what held it when the editor opened (the menu's button, or for a context menu what held
//!   focus before it). Opened with the shortcut, it goes to the open session's terminal, whatever held focus when the
//!   shortcut was pressed (R-JV4T2: "closing that dialog returns focus to the terminal"; [`ReturnTo::Home`]).
//! - **The session going away.** The editor has no layer subject, so losing the row leaves it open. When a complete
//!   listing no longer has the session ([`session::listing_proves_gone`]) it says so and turns Save off, keeping the
//!   draft for the user to copy; a filtered, truncated or failed listing proves nothing and leaves Save enabled.
//! - **New group's sessions going away.** The helm refuses a whole new group over one missing session, so the editor
//!   leaves out those that a complete listing proves gone, when it opens and while it is open, and says how many
//!   (R-YF39B). They stay left out whatever a later listing shows. With none left it turns Create off, as for a
//!   session.
//! - **One request per session until the helm replies.** A reply at the bound releases the hold even though
//!   the host may still be working. The shortcut and naming mode honor the same holds as the row menu
//!   ([`menu::refused`]), including an inline confirmation and a change to the session's environment. The store
//!   refuses a Save if other work started on the session while the editor was open, and the editor says so where it
//!   shows the helm's refusals, keeping the draft.
//! - **A session the list does not show.** The editor reads the session from the store by key, never from the list,
//!   and the helm keeps the open session in the store while a filter or the listing cap leaves it out of the list
//!   (`super::filters`, "The query names the open session"). So the shortcut renames the open session "even if its row
//!   is filtered out" (R-JV4T2), seeded from its current title, and the editor follows its title there as for a
//!   listed one. Naming mode is the one case that opens without a store row: a just-created session can be missing from
//!   the store at its success, so it starts from the create reply's title instead.
//!
//! The old app's optimistic rename overlay is not ported: the UI channel pushes every change before the reply that
//! caused it (R-6XCCZ), so the store already shows the new title when the save succeeds.
//!
//! **Naming mode.** A quick launch whose success opened its new session, New never having been shown, opens this editor
//! over it to name it ([`open_naming`]; R-29D8Z: the naming dialog is the rename editor in naming mode, "without
//! holding up agent startup"). Its header explains that naming is optional and where to turn off the prompt,
//! even before the row arrives. Only that mode starts with the whole name selected, so typing replaces it, and treats a
//! save of the name the session has now as keeping it, closing with no request: the user who presses Enter on the
//! created name accepted it, and ordinary Rename sends even an unchanged title so the supervisor judges it. The new
//! session's agent may already be renaming it by then, so a title pushed while the whole name is selected is selected
//! whole again: the user who starts typing still replaces the name, whichever one is shown (R-GSGD4). A user who
//! has moved the caret means to change the name rather than replace it, so the field still takes the new title but does
//! not select it. A changed name is an ordinary rename. However it closes, focus goes to the new session's terminal
//! ([`ReturnTo::Home`], as for the shortcut), which takes no input while the editor is up, since the editor is a modal
//! dialog over it.

#[cfg(test)]
pub(crate) mod tests;

use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Collections, Method, PathError};
use farhelm_proto::session_requests::UpdateSessionGroup;
use farhelm_proto::ui_channel::{Availability, Collection, SessionRow};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, ClickEvent, Context, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window, div, px,
};

use crate::assets::{Icon, TERMINAL_FONT};
use crate::components::{
    Button, DialogFrame, HoverHelp, Ring, Role, TextInput, TextInputState, Tier, command_field,
    command_icon_tile, key_chip, return_key_content, return_stop,
};
use crate::drafts::DraftInput;
use crate::focus::{Mark, ReturnTo};
use crate::host_text::{self, HostSentence, HostText};
use crate::layers::{self, Dialog, DismissHook, Dismissal, LayerId, MainAction};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Tone, Work};
use crate::store::HelmStore;
use crate::theme::{self, Palette, metrics};
use crate::{local_state, session};

use super::SessionList;
use super::environment;
use super::groups;
use super::menu::{self, AgentName};
use super::row_marks::{self, HelpPlace, HostMark};
use super::status::{self, Badge, EndedGlyph};

/// Open Rename from the row menu. The shortcut ([`open_for_selected`]) shares the opening checks but returns
/// focus to the terminal.
///
/// `mark` is the [`Mark`] taken in the handler of the user's action (the item's click); nothing opens when the user has
/// moved on since (the layer manager's rule). Focus starts in the title field, and closing the editor returns it to
/// whatever held focus when it opened ([`ReturnTo::Opener`]), so a caller that wants focus back somewhere
/// particular opens it from there (the row menu closes itself first, which returns focus to where it was before the
/// menu opened: its button only if that held focus).
///
/// Returns the editor's layer, or `None` if the window is inert, the user moved on, or the session's actions
/// are held ([`menu::refused`]). An ordinary rename also needs a non-retired row to supply the title.
pub fn open(key: &str, mark: &Mark, window: &mut Window, cx: &mut App) -> Option<LayerId> {
    open_returning(key, mark, Mode::Ordinary(ReturnTo::Opener), window, cx)
}

/// Open the editor in naming mode (the module docs' "Naming mode") for the session a quick launch just created and
/// opened, under `key`: the name selected, an unchanged save closing with no request, focus going to that session's
/// terminal however it closes. The caller has decided the quick launch earned naming (New never shown, its success
/// opened the session, the preference on); `mark` is taken by that caller, and the opening is refused as [`open`]'s is,
/// except that a missing store row does not refuse it (below).
///
/// `created` is the session's title as the create's reply gave it, which the editor starts from while the store has
/// no row for the session yet: a session a filter or the listing cap leaves out of the list reaches the store only
/// once the list has asked the helm for the open session, which is after the success that opened it.
pub(crate) fn open_naming(
    key: &str,
    created: &str,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    open_returning(key, mark, Mode::Naming { created }, window, cx)
}

/// How the editor opens: an ordinary rename, closing back where its [`ReturnTo`] says, or naming mode (the module
/// docs), which always closes back to the new session's terminal. One enum, so naming cannot be asked for with another
/// return target.
enum Mode<'a> {
    /// The row menu's or the shortcut's rename of a session the store holds, closing back where the opener asks.
    Ordinary(ReturnTo),
    /// Naming a session just created, whose title the create's reply gave as `created`.
    Naming { created: &'a str },
}

/// `POST /api/sessions/{id}/rename` with `title` exactly as given: no trimming, no emptiness check, no screening of
/// control characters. The supervisor owns every rule about what a title may hold, and its refusal is the text the user
/// acts on. An empty title is a legal rename. Ported from the old app's `api::rename_session`.
pub(crate) fn command(session: &str, title: &str) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Rename,
        Method::Post,
        ApiPath::api(&["sessions", session, "rename"])?,
        Some(serde_json::json!({ "title": title })),
        "POST /api/sessions/[session]/rename",
    ))
}

/// Check the holds by key even when a quick launch's reply beats the row into the store. Only naming mode has
/// a title to start from in that case.
fn open_returning(
    key: &str,
    mark: &Mark,
    mode: Mode<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let store = session::current_store(cx)?;
    if menu::refused(key, cx) {
        tracing::debug!("rename not opened: the session's actions are unavailable");
        return None;
    }
    let row = store.read(cx).collections().get::<SessionRow>(key);
    // A retired containerized session supports Delete only; its menu offers no Rename, and the shortcut must not
    // reach one either (`super::retired`).
    if row.is_some_and(super::retired::is) {
        tracing::debug!("rename not opened: the session is a retired containerized session");
        return None;
    }
    let stored = row.map(|row| row.info.title.clone());
    let (title, returns_to, naming) = match mode {
        Mode::Ordinary(returns_to) => (stored?, returns_to, false),
        Mode::Naming { created } => (
            stored.unwrap_or_else(|| created.to_owned()),
            ReturnTo::Home,
            true,
        ),
    };
    open_editor(
        Subject::Session {
            key: key.to_owned(),
            naming,
        },
        &title,
        returns_to,
        mark,
        window,
        cx,
    )
}

/// Both menus end their list's order hold when Create succeeds. Only the marked menu clears marks, and it
/// does so earlier, when the request goes out. An editor opened directly for a test has no menu.
#[derive(Clone)]
pub(super) struct GroupMenu {
    pub(super) list: WeakEntity<SessionList>,
    pub(super) clear_marks: bool,
}

/// Open the same editor for a named group or for one new group containing
/// the selected sessions. The helm owns group-name validation.
pub(super) fn group(
    id: Option<i64>,
    sessions: Vec<String>,
    menu: Option<GroupMenu>,
    returns_to: ReturnTo,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let mut subject = id.map_or_else(
        || Subject::NewGroup {
            asked: sessions.len(),
            sessions,
            menu,
        },
        Subject::Group,
    );
    let operations = session::current_operations(cx)?;
    if operations.read(cx).in_flight(&subject.key()).is_some() {
        return None;
    }
    let store = session::current_store(cx)?;
    let collections = store.read(cx).collections();
    subject.leave_out_gone(collections);
    let title = subject.title(collections)?;
    open_editor(subject, &title, returns_to, mark, window, cx)
}

/// Open the same group editor the row menu uses, without needing to place the menu for the golden capture.
#[cfg(test)]
pub(crate) fn open_group_for_golden(id: Option<i64>, window: &mut Window, cx: &mut App) {
    let mark = Mark::take(cx);
    assert!(
        group(
            id,
            vec!["a".into()],
            None,
            ReturnTo::Opener,
            &mark,
            window,
            cx
        )
        .is_some(),
        "the fixture group editor opens"
    );
}

/// One dialog lifecycle for names from any list item. A layer belongs to
/// its editor even when the list moves or hides the item beneath it.
fn open_editor(
    subject: Subject,
    title: &str,
    returns_to: ReturnTo,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let store = session::current_store(cx)?;
    let editor = cx.new(|cx| RenameEditor::new(subject, title, &store, window, cx));
    let start = editor.read(cx).title.input().focus_handle(cx);
    let weak = editor.downgrade();
    // Enter on the dialog itself (after a click on its empty space) saves, unless Save is unavailable.
    let main_action: MainAction = Rc::new(move |window, cx| {
        let _ = weak.update(cx, |editor, cx| editor.save(window, cx));
    });
    // Escape follows Cancel's busy rule: it closes nothing while a save is in flight, wherever focus is in the dialog.
    let weak = editor.downgrade();
    let on_dismiss: DismissHook = Rc::new(move |_, cx| {
        let saving = weak
            .upgrade()
            .is_some_and(|editor| editor.read(cx).title.draft().is_saving());
        if saving {
            Dismissal::Stay
        } else {
            Dismissal::Close
        }
    });
    let layer = layers::open_dialog(
        Dialog {
            view: editor.clone().into(),
            container: cx.focus_handle(),
            start,
            // None on purpose: the editor never closes when its session goes, it turns Save off (module docs).
            subject: None,
            main_action: Some(main_action),
            // R-K8WN2: Rename does not have the keep-focus-on-empty-click rule yet.
            keeps_focus_on_empty_click: false,
            returns_to,
            on_dismiss: Some(on_dismiss),
            placement: layers::DialogPlacement::Centered,
            dismiss_on_outside_press: false,
        },
        mark,
        window,
        cx,
    )?;
    editor.update(cx, |editor, _| editor.layer = Some(layer));
    #[cfg(test)]
    layers::record_opened(&editor, cx);
    Some(layer)
}

/// The Rename shortcut ([`crate::actions::RenameSession`]): open the editor for the open session, which in this app is
/// the selected one, listed or not (the module docs' "A session the list does not show"). With no session selected,
/// or while a dialog or menu holds the keyboard (R-QZBPF: "a visible modal keeps keyboard ownership"; a popover that
/// never takes focus, such as a terminal link's destination display, is not one), it does nothing. The main
/// view calls it for the action wherever focus is, the terminal included, and the action is taken either way, as
/// `ONCE_PER_PRESS` requires.
pub(crate) fn open_for_selected(window: &mut Window, cx: &mut App) {
    // A key pressed inside a layer reaches the main view's handler too, since `root::wrap` draws the overlay inside the
    // main view's ground; this is what keeps the modal rule there.
    if layers::focus_layer_open(window, cx) {
        return;
    }
    let Some(key) = local_state::selected(cx) else {
        return;
    };
    let mark = Mark::take(cx);
    let _ = open_returning(&key, &mark, Mode::Ordinary(ReturnTo::Home), window, cx);
}

/// Model the subject separately from the dialog so session-only naming and
/// absence rules cannot affect a group rename or creation.
#[derive(Clone)]
enum Subject {
    Session {
        key: String,
        naming: bool,
    },
    Group(i64),
    NewGroup {
        /// The sessions Create will put in the group: those the dialog was opened for, without the ones proven gone.
        sessions: Vec<String>,
        /// How many sessions the dialog was opened for.
        asked: usize,
        menu: Option<GroupMenu>,
    },
}

impl Subject {
    /// A save shares the subject's operation key with its other edits.
    fn key(&self) -> OpKey {
        match self {
            Self::Session { key, .. } => OpKey::session(key),
            Self::Group(id) => OpKey::session_group(*id),
            Self::NewGroup { .. } => OpKey::new_session_group(),
        }
    }

    /// Follow pushed names until the user types. Creation starts blank.
    fn title(&self, collections: &Collections) -> Option<String> {
        match self {
            Self::Session { key, .. } => collections
                .get::<SessionRow>(key)
                .map(|row| row.info.title.clone()),
            Self::Group(id) => groups::roster(collections)
                .iter()
                .find(|group| group.id == *id)
                .map(|group| group.name.clone()),
            Self::NewGroup { .. } => Some(String::new()),
        }
    }

    /// Drop the sessions of a new group that `collections` prove gone, for good: a later listing that is filtered, cut
    /// or failed cannot tell that they are missing, and must not bring them back into the request (R-YF39B). The other
    /// subjects have nothing to leave out.
    fn leave_out_gone(&mut self, collections: &Collections) {
        if let Self::NewGroup { sessions, .. } = self {
            sessions.retain(|key| !session::listing_proves_gone(collections, key));
        }
    }

    /// What the dialog says about the sessions a new group leaves out while some remain. With none left it is
    /// [`Self::unavailable`] that speaks.
    fn left_out(&self) -> Option<String> {
        let Self::NewGroup {
            sessions, asked, ..
        } = self
        else {
            return None;
        };
        let gone = asked - sessions.len();
        (gone > 0 && !sessions.is_empty()).then(|| {
            let are = if gone == 1 { "is" } else { "are" };
            format!(
                "{gone} of the {asked} sessions {are} no longer available and will be left out."
            )
        })
    }

    /// The group roster is complete even under a filter. A failed read
    /// does not prove disappearance. New group is unavailable once every
    /// session it was opened for is proven gone (R-YF39B).
    fn unavailable(&self, collections: &Collections, has_title: bool) -> bool {
        match self {
            Self::Session { key, .. } => session::listing_proves_gone(collections, key),
            Self::Group(_) => {
                !has_title
                    && collections
                        .meta(Collection::Sessions)
                        .is_some_and(|meta| meta.availability == Availability::Available)
            }
            Self::NewGroup { sessions, .. } => sessions.is_empty(),
        }
    }

    /// Send the exact draft so the subject's writer owns validation.
    fn command(&self, draft: &str) -> Result<Command, PathError> {
        match self {
            Self::Session { key, .. } => command(key, draft),
            Self::Group(id) => groups::update(
                *id,
                UpdateSessionGroup {
                    name: Some(draft.to_owned()),
                    ..Default::default()
                },
            ),
            Self::NewGroup { sessions, .. } => groups::create(draft, sessions),
        }
    }

    /// Quick launch's follow-up naming keeps its untouched title locally.
    fn naming_session(&self) -> bool {
        matches!(self, Self::Session { naming: true, .. })
    }
}

/// Two Saves can have identical titles and edit revisions. Only the request identifies
/// which one finished. The row's waiting line can clear on either (R-0AM7N, R-XRY0V).
struct WaitingRename {
    request: u64,
    submitted: String,
    revision: u64,
    message: HostText,
}

impl WaitingRename {
    /// Match the Save by command ID (R-W9HNJ, R-XRY0V). A failed list read
    /// leaves old rows in the store. Their titles can't confirm a success, but the
    /// editor needs no row to show the reason a Save failed.
    /// On success, say whether the list confirms the submitted title.
    fn result(&self, key: &str, collections: &Collections) -> Option<Result<bool, HostText>> {
        let meta = collections.meta(Collection::Sessions)?;
        let result = meta.late_rename.as_ref()?;
        if result.request != self.request {
            return None;
        }
        if let Some(reason) = result.problem.as_deref() {
            return Some(Err(HostText::from_host(reason)));
        }
        if meta.availability != Availability::Available {
            return None;
        }
        // The host answered even if it has since disconnected. A stale
        // or missing row can't confirm the title, so keep the draft.
        Some(Ok(collections.get::<SessionRow>(key).is_some_and(|row| {
            !row.stale && row.info.title == self.submitted
        })))
    }
}

/// The open naming dialog tracks one subject and keeps the draft even if
/// the subject disappears while the user is typing.
pub(crate) struct RenameEditor {
    subject: Subject,
    /// The subject's current title as the helm last pushed it: for naming mode's unchanged-save check, and drawn
    /// escaped in the body whenever escaping changes it. Retained when the session leaves the listing.
    current: HostText,
    /// The title field (one row that keeps pasted line feeds) over its draft: the raw title until the user edits it,
    /// their text after.
    title: DraftInput,
    /// The field's wrapper can take focus from an approval card without saving on Enter.
    /// Keep this out of the ordinary Tab order (R-SA17S).
    card_return: FocusHandle,
    waiting: Option<WaitingRename>,
    /// Whether the subject is gone ([`Subject::unavailable`]), which turns Save off.
    unavailable: bool,
    /// Whether the last Save was not even sent because other work held the subject, which the editor says until the next
    /// Save (R-08Z5Q). Kept here and not in the shared draft, whose other editors have their own ways to say it.
    busy: bool,
    /// Set right after the layer opens; taken when the editor closes itself, so it closes once.
    layer: Option<LayerId>,
    /// The store's pushes.
    _pushes: Subscription,
}

impl RenameEditor {
    /// An editor over `key`, its draft and field holding `title` (raw), following `store` while it lives, in naming
    /// mode with the whole title selected when `naming` is set. The store is the current UI session's; a reset closes
    /// every dialog (`layers::close_all`), so the editor never outlives it.
    fn new(
        subject: Subject,
        title: &str,
        store: &Entity<HelmStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = TextInputState::new_keeping_line_breaks(window, cx);
        let title_field = DraftInput::new(
            title,
            input,
            |editor: &mut Self| &mut editor.title,
            Self::save,
            window,
            cx,
        );
        if subject.naming_session() {
            title_field.input().select_all(window, cx);
        }
        let pushes = cx.observe_in(store, window, |editor, store, window, cx| {
            editor.pushed(&store, window, cx)
        });
        // Only a new group can start with nothing left to act on. A session that naming mode opens for may be missing
        // from the store because its row has not arrived yet.
        let unavailable =
            matches!(&subject, Subject::NewGroup { sessions, .. } if sessions.is_empty());
        RenameEditor {
            subject,
            current: HostText::from_host(title),
            title: title_field,
            card_return: cx.focus_handle(),
            waiting: None,
            unavailable,
            busy: false,
            layer: None,
            _pushes: pushes,
        }
    }

    /// The store changed: follow the session's title where the draft allows, leave out a new group's sessions that the
    /// listing proves gone, and recompute whether the subject is gone. A listing that proves nothing leaves the last
    /// known title available for naming mode, which also keeps the whole name selected if it was.
    fn pushed(&mut self, store: &Entity<HelmStore>, window: &mut Window, cx: &mut Context<Self>) {
        let collections = store.read(cx).collections();
        self.subject.leave_out_gone(collections);
        let title = self.subject.title(collections);
        self.unavailable = self.subject.unavailable(collections, title.is_some());
        if let Some(title) = title {
            self.current = HostText::from_host(title.as_str());
            // Following a new title replaces the field's text, which drops its selection. While the whole name is still
            // selected, typing has to replace whatever name is shown, not join it (the module docs' "Naming mode").
            let input = self.title.input();
            let all_selected = self.subject.naming_session()
                && input.selected_range(cx) == (0..input.text(cx).len());
            self.title.follow(&title, window, cx);
            if all_selected {
                self.title.input().select_all(window, cx);
            }
        }
        self.settle_wait(window.window_handle(), cx);
        cx.notify();
    }

    /// Check both on the reply and on pushes. The result can reach the store before
    /// the waiting reply, in which case there may never be another push.
    fn settle_wait(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        let (Some(waiting), Subject::Session { key, .. }) = (&self.waiting, &self.subject) else {
            return;
        };
        let Some(store) = session::current_store(cx) else {
            return;
        };
        let collections = store.read(cx).collections();
        match waiting.result(key, collections) {
            None => return,
            Some(Err(reason)) => {
                self.busy = false;
                self.title.refuse(reason);
            }
            Some(Ok(matches_title)) => {
                if matches_title && waiting.revision == self.title.edit_revision() {
                    self.close_later(window, cx);
                }
            }
        }
        self.waiting = None;
    }

    /// Save the draft as the session's title, exactly as it stands. Does nothing while Save is unavailable or a save is
    /// in flight. A timely success closes the editor. A refusal stays in the draft unless the helm is still
    /// waiting for the host, in which case [`Self::settle_wait`] decides what to show. A save the store
    /// refuses because the subject has other work in flight sends nothing and says so in the same place. In naming mode a
    /// draft that is the session's current title closes the editor with nothing sent.
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.unavailable || self.title.draft().is_saving() {
            return;
        }
        // Naming keeps the name the session has now, byte for byte, without asking the supervisor to set it again.
        if self.subject.naming_session()
            && self.title.input().text(cx).as_ref() == self.current.raw()
        {
            return self.cancel(window, cx);
        }
        self.busy = false;
        let subject = self.subject.clone();
        // An untouched field can already have followed a newer title by the time
        // DraftInput delivers the 504. Keep the exact bytes this Save sends.
        let submitted = self.title.draft().value().clone();
        let revision = self.title.edit_revision();
        let handle = window.window_handle();
        let started = DraftInput::save(
            self,
            |editor| &mut editor.title,
            &subject.key(),
            |title| subject.command(title),
            window,
            cx,
            move |editor, settled, cx| {
                if let Subject::NewGroup {
                    menu: Some(menu), ..
                } = &editor.subject
                {
                    groups::after_menu_change(&menu.list, settled, cx);
                }
                if let Outcome::Done(_) = settled.outcome {
                    editor.close_later(handle, cx);
                } else if let Outcome::Refused(refusal) = &settled.outcome
                    && let Some(operations) = session::current_operations(cx)
                    && let Some(failure) = operations.read(cx).failure(&editor.subject.key())
                {
                    let Tone::ReplyBound(wait) = failure.tone else {
                        // The draft now owns this refusal. Clear the duplicate while this Save
                        // still owns the session's operation slot, so Cancel leaves no stale line.
                        if matches!(editor.subject, Subject::Session { .. }) {
                            operations.update(cx, |operations, cx| {
                                operations.forget(&editor.subject.key(), cx)
                            });
                        }
                        return;
                    };
                    // Share the row's classification of the 504, but only this Save's
                    // own result can settle the editor.
                    editor.title.forget_refusal();
                    editor.waiting = Some(WaitingRename {
                        request: wait.request,
                        submitted,
                        revision,
                        message: refusal.words.clone(),
                    });
                    editor.settle_wait(handle, cx);
                }
            },
        );
        match started {
            Ok(()) => {
                // Only a Save that went out supersedes an earlier wait.
                self.waiting = None;
                // A marked metadata choice clears its marks when it sends
                // the write. Cancel before dispatch leaves them available.
                if let Subject::NewGroup {
                    menu: Some(menu), ..
                } = &self.subject
                    && menu.clear_marks
                {
                    let _ = menu.list.update(cx, |list, cx| list.clear_marks(cx));
                }
            }
            Err(not_started) => {
                tracing::debug!(?not_started, "name not sent");
                self.busy = matches!(not_started, NotStarted::Busy(_));
                cx.notify();
            }
        }
    }

    /// Cancel: close the editor, keeping the session's title. Refused while a save is in flight. (Close dismisses
    /// the editor instead, through the layer manager, so its dismissal hook decides as it does for Escape.)
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.title.draft().is_saving() {
            return;
        }
        if let Some(layer) = self.layer.take() {
            layers::close(layer, window, cx);
        }
    }

    /// Close the editor from a save's completion, which has no window at hand: once the completion has returned, in
    /// `window` if it is still open.
    fn close_later(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) {
        let Some(layer) = self.layer.take() else {
            return;
        };
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| layers::close(layer, window, cx));
        });
    }
}

/// A click handler that runs `act` on the editor, if it is still open.
fn on_editor(
    editor: WeakEntity<RenameEditor>,
    act: fn(&mut RenameEditor, &mut Window, &mut Context<RenameEditor>),
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| {
        let _ = editor.update(cx, |editor, cx| act(editor, window, cx));
    }
}

impl Render for RenameEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let busy = self.title.draft().is_saving();
        // A retyped name still belongs to the user. It will survive a push
        // changing the stored name, but either exit would drop it.
        let discards = !busy && self.title.draft().is_touched();
        let weak = cx.weak_entity();
        let (heading, field, help, unavailable) = match self.subject {
            Subject::Session { naming, .. } => (
                if naming {
                    "Name new session"
                } else {
                    "Rename session"
                },
                "New session title",
                "New title for this session. Press Enter to save.",
                "This session is no longer available. You can copy your text or cancel.",
            ),
            Subject::Group(_) => (
                "Rename group",
                "New group name",
                "The group's new name. Enter saves it.",
                "This group is no longer available. You can copy the draft or cancel.",
            ),
            Subject::NewGroup { asked, .. } => (
                "New group",
                "Group name",
                "Enter saves the name and creates the group.",
                if asked == 1 {
                    "This session is no longer available. You can copy the name or cancel."
                } else {
                    "These sessions are no longer available. You can copy the name or cancel."
                },
            ),
        };
        // In naming mode the user never asked to rename anything. Either way
        // out needs to make clear that Cancel applies only to the name.
        // A new group, by contrast, exists only after Create, so Cancel says nothing is made.
        let dismiss_naming = "Close without renaming or stopping the session";
        let (save_label, save_help, cancel_help, close_label, close_help, body_label) =
            match self.subject {
                Subject::Session { naming: true, .. } => (
                    "Save",
                    "Save the new title",
                    dismiss_naming,
                    "Close naming",
                    dismiss_naming,
                    "Rename details",
                ),
                Subject::Session { naming: false, .. } => (
                    "Save",
                    "Save the new title",
                    "Cancel: keep the current title",
                    "Close rename",
                    "Close rename; keep the current title",
                    "Rename details",
                ),
                Subject::Group(_) => (
                    "Save",
                    "Save the new name",
                    "Cancel: keep the current name",
                    "Close rename",
                    "Close rename; keep the current name",
                    "Rename details",
                ),
                Subject::NewGroup { .. } => (
                    "Create",
                    "Create the group",
                    "Cancel without creating a group",
                    "Close new group",
                    "Close without creating a group",
                    "New group details",
                ),
            };
        let shortcut = matches!(self.subject, Subject::Session { .. }).then(|| {
            key_chip(
                crate::actions::RENAME_SESSION_SHORTCUT_NAME,
                palette.fg_1,
                palette,
            )
        });
        let field = div()
            .id("rename-field")
            .debug_selector(|| "rename-field".into())
            .child(command_field(
                TextInput::new(
                    "rename-title",
                    self.title.input(),
                    field,
                    HoverHelp::tooltip(help),
                ),
                command_icon_tile(Icon::Edit, palette).debug_selector(|| "rename-pencil".into()),
                shortcut,
            ));
        // Enter saves from both the input and the dialog container, and the body can be absent.
        // The field's wrapper is always drawn and has no action of its own.
        // A mouse save can leave focus here while the request is out. Dropping the
        // focused stop would let unrelated nearby controls take over mid-save.
        let field = if discards || self.card_return.is_focused(window) {
            return_stop(
                field,
                "rename-field",
                &self.card_return,
                Role::Group,
                heading.into(),
                Ring {
                    inset_x: px(-3.),
                    inset_y: px(-3.),
                    radius: metrics::RADIUS_LG,
                    ..Ring::default()
                },
                window,
                cx,
            )
        } else {
            field
        };
        // A quick launch can beat its row into the store (R-4THBT). Only the context
        // has to wait. Keep the explanation in the header so it adds no body stop.
        let context = session_context(&self.subject, palette, cx);
        let detail = if self.subject.naming_session() {
            let explanation = "Session started. Type a name or choose Cancel to keep the current one. \
                To skip this prompt, turn off “Name sessions on quick launch” in Settings → Sessions.";
            Some(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .id("rename-naming-help")
                            .role(Role::Label)
                            .aria_label(explanation)
                            .text_size(metrics::TEXT_SM)
                            .text_color(theme::color(palette.fg_1))
                            .child(explanation),
                    )
                    .children(context)
                    .into_any_element(),
            )
        } else {
            context
        };
        // A save that never went out is news about the draft on screen, so it goes before the last one's refusal. It
        // says to try again, which it can't while Save is unavailable.
        let busy_line = (self.busy && !self.unavailable).then(|| {
            // Named after the button that was pressed (R-NFHE1).
            let what = match self.subject {
                Subject::NewGroup { .. } => "Not created",
                Subject::Session { .. } | Subject::Group(_) => "Not saved",
            };
            HostText::from_host(format!("{what}: {}", NotStarted::BUSY_REASON))
        });
        let refusal = busy_line.as_ref().or(self.title.draft().refusal());
        // The field holds the raw title, since that is what the user edits and what Save sends, and the field draws
        // invisible and direction-changing characters as nothing (or reorders the text around them). So whenever
        // escaping changes the title it is also shown escaped here (R-HT9A2, R-07RYQ). The test is "escaping changes
        // it", not a list of characters: a title holding a literal "<U+" is escaped too, so the line keeps it from
        // passing for an escape. An unchanged title would just repeat the field and give every rename a body.
        let current = self.current.is_escaped().then(|| {
            let words = match self.subject {
                Subject::Session { .. } => "Current title: ",
                Subject::Group(_) | Subject::NewGroup { .. } => "Current name: ",
            };
            div()
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.fg_1))
                .child(
                    HostSentence::new("rename-current-title")
                        .text(words)
                        .host(&self.current),
                )
        });
        let left_out = self.subject.left_out();
        let has_body = current.is_some()
            || self.unavailable
            || left_out.is_some()
            || refusal.is_some()
            || self.waiting.is_some();
        let body = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .children(current)
            // Both warnings are sentences and not bare text, which assistive technology would never hear (R-R6TZG): the
            // user could make a smaller group than they asked for without knowing.
            .children(self.unavailable.then(|| {
                div()
                    .debug_selector(|| "rename-unavailable".into())
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.warn))
                    .child(HostSentence::new("rename-unavailable").text(unavailable))
            }))
            .children(left_out.map(|left_out| {
                div()
                    .debug_selector(|| "rename-left-out".into())
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.warn))
                    .child(HostSentence::new("rename-left-out").text(left_out))
            }))
            .children(self.waiting.as_ref().map(|waiting| {
                div()
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.fg_1))
                    .child(HostSentence::new("rename-waiting").host(&waiting.message))
            }))
            .children(refusal.map(|refusal| {
                // The helm's words may quote the refused title, so they are host text: escaped, as one labelled node.
                div()
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.danger))
                    .child(HostSentence::new("rename-refusal").host(refusal))
            }));
        let cancel = Button::new(
            "rename-cancel",
            "Cancel",
            HoverHelp::tooltip(cancel_help),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .discards(discards)
        .disabled(busy)
        .on_click(on_editor(weak.clone(), RenameEditor::cancel));
        let key_ink = if busy || self.unavailable {
            palette.fg_2
        } else {
            palette.on_fill
        };
        let save = Button::new(
            "rename-save",
            save_label,
            HoverHelp::tooltip(save_help),
            Role::Button,
        )
        .content(return_key_content(save_label, key_ink, palette))
        .tier(Tier::Primary)
        // Busy, not disabled, while a save is in flight: a disabled button drops out of focus, and the old app kept a
        // clicked Save focused (`aria-disabled` only) so focus stayed on the action the user chose. The same goes for a
        // subject that is gone (R-WNTDZ): focus would pass to Cancel, and an Enter meant for this button would throw
        // the typed name away. [`RenameEditor::save`] refuses in both cases.
        .busy(busy || self.unavailable)
        .on_click(on_editor(weak.clone(), RenameEditor::save));
        let frame = DialogFrame::new("rename", heading, body, vec![cancel, save])
            .width(px(440.))
            .heading_control(field, detail, None)
            .close_first_in_control_header()
            .note(heading)
            .close(
                close_label,
                HoverHelp::tooltip(close_help),
                busy,
                // A dismissal, so the editor's dismissal hook decides, as it does for Escape. Called from the click,
                // not from inside an update of the editor: the hook reads the editor.
                move |_, window, cx| {
                    let layer = weak.upgrade().and_then(|editor| editor.read(cx).layer);
                    if let Some(layer) = layer {
                        layers::dismiss(layer, window, cx);
                    }
                },
            )
            .close_discards(discards);
        if has_body {
            frame.scroll_stop(body_label)
        } else {
            frame.without_body()
        }
    }
}

/// Name the session below the draft field so a user can distinguish similar titles. A rename can outlive the
/// listing row and quick-launch naming can open before it arrives. In either case there is no context to show yet.
/// The host goes by the name the other surfaces beside the sidebar use ([`environment::host_name`]). Without any name
/// the directory stands alone, as in a sidebar row.
fn session_context(subject: &Subject, palette: &Palette, cx: &App) -> Option<AnyElement> {
    let Subject::Session { key, .. } = subject else {
        return None;
    };
    let store = session::current_store(cx)?;
    let collections = store.read(cx).collections();
    let row = collections.get::<SessionRow>(key)?;
    let (agent_icon, agent_ink) = row_marks::agent_mark(row, false, palette);
    let agent = match menu::agent_name(row, Some(collections)) {
        AgentName::Known(name) => div().child(name),
        AgentName::Registered(name) | AgentName::Program(name) => host_text::element(&name),
    };
    let host = HostMark::of(row, collections, None)
        .map(|mark| row_marks::host_mark("rename-context", mark, palette, HelpPlace::Ordinary));
    let directory = super::abbreviate_home(&row.info.cwd);
    let path = HostText::from_host(match environment::host_name(row, Some(collections)) {
        Some(name) => format!("{}:{directory}", name.raw()),
        None => directory,
    });
    let badge = status::badge_for(row, "rename-context-status".into(), cx);
    let status = Badge::word(badge.as_ref()).map(|word| {
        let mark = status::live_for(row, cx)
            .map(|live| live.mark(palette, false, row.stale, 0).into_any_element())
            .or_else(|| {
                EndedGlyph::of(row).map(|ended| {
                    row_marks::cell(
                        "rename-context-ended".into(),
                        ended.icon(),
                        ended.color(palette, false),
                    )
                    .into_any_element()
                })
            });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(5.))
            .child("·")
            .children(mark)
            .child(word)
    });
    Some(
        div()
            .id("rename-session-context")
            .debug_selector(|| "rename-session-context".into())
            .flex()
            .items_center()
            .gap(px(6.))
            .whitespace_nowrap()
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(palette.fg_1))
            .child(row_marks::cell(
                "rename-context-agent".into(),
                crate::harness::icon(agent_icon),
                agent_ink,
            ))
            .child(agent.max_w(gpui::relative(0.32)).min_w_0().truncate())
            .child("·")
            .children(host)
            .child(
                host_text::element(&path)
                    .flex_shrink_1()
                    .min_w_0()
                    .truncate()
                    .font_family(TERMINAL_FONT),
            )
            .children(status)
            .into_any_element(),
    )
}
