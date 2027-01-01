//! Settings → Credentials: the helm's catalog of named secrets (GitHub tokens and API endpoint tokens) in two lists,
//! each credential edited in place with a write-only secret, and the Tensorlake API key form above them.
//!
//! The catalog holds only the two token kinds (R-8C32M): Farhelm stores no agent subscription logins (R-RCF9H).
//!
//! `CONTRACT/environments-credentials.md` (the Credentials section) and R-52Y2H (the credential catalog stores values
//! unencrypted); `crates/farhelm-helm/src/credentials/CONTRACT.md`. Ported from the old app's `CredentialsSettings` and
//! `CredentialEditor` (`credentials_settings.rs`) and their storage warning (`StorageWarning` in
//! `tensorlake_settings.rs`), with their words, at reference commit `24bc0580`. Here's the TLDR of its rules:
//!
//! - **Metadata, read whenever the section shows.** The helm does not push the catalog, so the section reads `GET
//!   /api/credentials` (names, kinds, times, and the recipes and ordinary SSH hosts that use each, never a value) each
//!   time it is shown in an opening of the dialog, so that coming back from another section (Recipes) shows the
//!   current use, and again after each of its own saves and deletes, as the old one reloaded after one. Each answer
//!   replaces the list. Credential reads use the ordered lane (R-17MA0), so an earlier read always answers before a
//!   later one, and the old app's generation check has nothing to guard. A failed read keeps the last good list and
//!   shows the helm's reason with "Retry loading".
//! - **One editor in place.** Add or Edit replaces the overview with an [`Editor`] (Back, Name, the secret, Delete,
//!   Cancel and Save). Replacing sends only the new secret. The field starts empty and Save needs a value.
//!   A blank replacement wouldn't retry delivery (R-4G1V6). Back and Cancel drop the editor and its text without a
//!   question, and are unavailable while a save or the Delete is out; closing Settings asks about an unsaved draft with
//!   the dialog's other drafts. The editor checks the name's grammar and the secret's shape before sending, as the old
//!   one did, and says why it sent nothing; the helm checks both again.
//! - **Saves are the operation store's work** under [`OpKey::credential`], the key of the credential they act on (the
//!   key names the resource saved, as a host's or a template's does). The secret is a [`DraftInput`]: a refused save
//!   keeps it with the helm's words for correction (R-87W6Z: "a failed save keeps the draft and shows its reason"). A
//!   done save closes the editor and reads the catalog again; Delete does the same. The editor waits for the reply
//!   rather than letting the user leave first (R-32JTB: waiting for the helm's round trip is expected), so while the
//!   dialog stays open the reply always finds the editor that sent it, and a replacement's delivery failures always
//!   reach the overview.
//! - **Delivery failures after a save.** A replacement the helm committed but could not deliver everywhere still closes
//!   the editor (the value is saved; R-JTP60), and the overview then lists each host it did not reach with the helm's
//!   reason. The report belongs to that credential and survives unrelated edits (R-JTP60).
//! - **Who uses it, and Delete.** Each row and the open editor name the recipes and the ordinary SSH hosts that use the
//!   credential (R-8C32M); host names are the hosts' own text, so they are drawn as host text (R-BHA03, R-07RYQ),
//!   while recipe names are the user's own catalog entries. Delete is unavailable while either uses it (R-CQFT2): the
//!   helm refuses that delete too. Otherwise it asks first in the editor's footer, starting on Cancel (R-RW2E7).
//! - **An open editor follows each read.** A read's answer refreshes the open editor's credential, so its use line and
//!   Delete's availability follow it without touching the unsaved secret (R-CQFT2: "Reference changes
//!   refresh an open credential editor"). The editor refreshes its use lists on the next catalog read
//!   (R-FJKDA). Until then, a new reference can leave Delete available. Show the helm's refusal in place
//!   when a recipe or host now uses the credential (R-CQFT2).

mod editor;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::credentials::{
    CreateCredential, Credential, CredentialKind, DeliveryFailure, SaveCredential, SavedCredential,
    check_secret,
};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Div, ElementId, Entity,
    FocusHandle, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::card;
use super::choices;
use super::tensorlake_key::TensorlakeKey;
use crate::components::{Button, HoverHelp, Tier};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::layers;
use crate::local_time::{self, Zone};
use crate::operations::{Command, Work};
use crate::theme::{self, metrics};
pub(super) use editor::Editor;

/// `.host-settings-section`'s gap between a group's rows.
const GROUP_GAP: f32 = 14.;

/// The old editor's words for a name outside the recipe-name grammar.
const NAME_RULE: &str = "Use up to 32 lowercase letters, digits, and hyphens. Must start with a letter and end with \
                         a letter or digit.";

/// `/api/credentials`, or with `name` the credential's own route.
fn path(name: Option<&str>) -> Result<ApiPath, PathError> {
    match name {
        Some(name) => ApiPath::api(&["credentials", name]),
        None => ApiPath::api(&["credentials"]),
    }
}

/// `method` on `path` with `body`, a save of the credential the route names, named in a wordless refusal by its method
/// and route (a credential's name is the user's own, not an internal id, so it is shown).
fn command(method: Method, path: ApiPath, body: Option<serde_json::Value>) -> Command {
    let shown = format!("{} {}", method.as_str(), path.as_str());
    // A deletion is the editor's explicit write too, so it is a save in the store's terms: one kind for every editor,
    // busy only on its own key.
    Command::new(Work::Save, method, path, body, shown)
}

/// What Save sends: `POST /api/credentials` with the name, kind and secret for a new credential, `PUT
/// /api/credentials/<name>` with only the secret for a saved one.
/// Turning either into JSON cannot fail (strings and an enum); if it ever did, the request would go without a body
/// and the helm would refuse it with its own words.
fn save_command(
    name: &str,
    kind: CredentialKind,
    replacing: bool,
    secret: &str,
) -> Result<Command, PathError> {
    if replacing {
        let body = SaveCredential {
            secret: Some(secret.to_owned()),
        };
        Ok(command(
            Method::Put,
            path(Some(name))?,
            serde_json::to_value(body).ok(),
        ))
    } else {
        let body = CreateCredential {
            name: name.to_owned(),
            kind,
            secret: secret.to_owned(),
        };
        Ok(command(
            Method::Post,
            path(None)?,
            serde_json::to_value(body).ok(),
        ))
    }
}

/// Whether a recipe or an ordinary SSH host uses `credential`, which makes its Delete unavailable (R-CQFT2).
fn in_use(credential: &Credential) -> bool {
    !credential.used_by.is_empty() || !credential.used_by_hosts.is_empty()
}

/// The use line, drawn as one sentence under `id`: the recipes that use the credential, then the ordinary SSH hosts,
/// or that nothing does. Recipe names are the user's own catalog entries and are drawn as plain text; host names are
/// the hosts' own text (an alias or a destination), so they reach the screen only escaped (R-BHA03).
fn usage(id: impl Into<ElementId>, credential: Option<&Credential>) -> HostSentence {
    let sentence = HostSentence::new(id);
    let Some(credential) = credential else {
        return sentence
            .text("After saving, choose this credential in a recipe or an SSH host's settings.");
    };
    if !in_use(credential) {
        return sentence
            .text("Not assigned. Choose this credential in a recipe or an SSH host's settings.");
    };
    let mut sentence = if credential.used_by.is_empty() {
        sentence
    } else {
        sentence.text(format!(
            "Used by recipes: {}.",
            credential.used_by.join(", ")
        ))
    };
    if !credential.used_by_hosts.is_empty() {
        if !credential.used_by.is_empty() {
            sentence = sentence.text(" ");
        }
        sentence = sentence.text("Used by SSH hosts: ");
        for (index, host) in credential.used_by_hosts.iter().enumerate() {
            if index > 0 {
                sentence = sentence.text(", ");
            }
            sentence = sentence.host(&HostText::from_host(host.clone()));
        }
        sentence = sentence.text(".");
    }
    sentence
}

/// When the credential was saved or last replaced, to the minute in `zone`, the viewer's local time: the old list's
/// `Saved 2026-11-14, 09:05` without the "UTC" it wrote then (the maintainer decided on 2026-11-15 that the app's times
/// are local).
fn saved_status(credential: &Credential, zone: Zone) -> String {
    let at = credential.updated_at;
    let verb = if credential.revision == 1 {
        "Saved"
    } else {
        "Replaced"
    };
    format!(
        "{verb} {}, {}",
        local_time::date(at, zone),
        local_time::clock(at, zone)
    )
}

/// Closing Save bypasses the footer, so check for a blank token here too (R-4G1V6).
/// Only a new credential has an editable name.
fn malformed(
    name: &str,
    kind: CredentialKind,
    replacing: bool,
    secret: &str,
) -> Option<&'static str> {
    if !replacing && farhelm_proto::recipes::check_recipe_name(name).is_err() {
        return Some(NAME_RULE);
    }
    check_secret(kind, secret).err()
}

// ---- The two lists ------------------------------------------------------------------------------------------------

/// One of the overview's two lists, by its place in [`LISTS`]. Each list holds one credential kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Group(usize);

/// What one list says and is found by, and the kind of credential its Add makes.
struct List {
    heading: &'static str,
    add: &'static str,
    add_help: &'static str,
    /// The Add button's element id, which tests and the test bridge find it by, and the prefix of the list's own ids.
    add_id: &'static str,
    /// The one kind the list shows and its Add creates; `Group::of` maps a credential back to its list by it.
    kind: CredentialKind,
    /// The editor's name for one of the list's credentials ("GitHub token: work") and its title for a new one.
    label: &'static str,
    new_title: &'static str,
}

/// The lists, in the old overview's order.
const LISTS: [List; 2] = [
    List {
        heading: "GitHub tokens",
        add: "Add GitHub token",
        add_help: "Save a new GitHub token for recipes and SSH hosts",
        add_id: "credentials-add-github",
        kind: CredentialKind::GithubToken,
        label: "GitHub token",
        new_title: "New GitHub token",
    },
    List {
        heading: "API endpoint tokens",
        add: "Add endpoint token",
        add_help: "Save a new API endpoint token for recipes and SSH hosts",
        add_id: "credentials-add-endpoint",
        kind: CredentialKind::EndpointToken,
        label: "Endpoint token",
        new_title: "New endpoint token",
    },
];

/// The fixed names of the credential lists and their Add buttons. Saved names belong to the user.
pub(super) fn search_lists()
-> impl Iterator<Item = (Group, &'static str, &'static str, &'static str)> {
    LISTS
        .iter()
        .enumerate()
        .map(|(i, list)| (Group(i), list.add_id, list.heading, list.add))
}

/// The section's opening words: who uses these entries (R-WTKZZ added SSH hosts beside recipes), and why by name.
/// Delivery alone doesn't update the environment of an agent that's already running (R-GGTZ5).
pub(super) const INTRO: &str = "Recipes and SSH hosts refer to these by name, so you can replace \
                               a token here without editing any recipe or host. Once a host receives the new token, \
                               restart agent sessions and open new terminal tabs to use it.";
pub(super) const STORAGE_LABEL: &str = "Not encrypted on disk";
pub(super) const STORAGE_ID: &str = "credentials-storage-warning";
pub(super) const STORAGE_HELP: &str = "Farhelm stores these credentials (including the Tensorlake API key) in plain \
                                      text on the machine running the helm. Anyone who can read Farhelm's data folder \
                                      can read them. Once saved, Farhelm won't show the values again.";

impl Group {
    /// The API endpoint tokens' list.
    const ENDPOINT_TOKENS: Group = Group(1);

    /// The list a credential of `kind` is in. Every kind has exactly one list.
    fn of(kind: CredentialKind) -> Group {
        match kind {
            CredentialKind::GithubToken => Group(0),
            CredentialKind::EndpointToken => Group::ENDPOINT_TOKENS,
        }
    }

    fn words(self) -> &'static List {
        &LISTS[self.0]
    }
}

// ---- The overview -------------------------------------------------------------------------------------------------

/// The last replacement that missed hosts in this dialog. The editor drops the token when it closes.
struct DeliveryReport {
    /// A later form can stop a closing Save. The warning must outlive that save sequence.
    unseen: bool,
    name: String,
    failures: Vec<DeliveryFailure>,
}

/// Leaving and creating tell us nothing about delivery. Only a replacement reply
/// can report fresh failures, and only a deletion removes a focus target.
enum EditorClose {
    Left,
    SavedWithoutReport,
    Replaced(SavedCredential),
    Deleted(String),
}

/// The Credentials section, a view of its own that Settings makes the first time the section shows in an opening and
/// keeps until the dialog closes (see the module docs).
pub(super) struct Credentials {
    /// The catalog as the last answered read listed it; `None` until a read answers.
    catalog: Option<Vec<Credential>>,
    /// Why the last read failed, until a read answers.
    unreadable: Option<HostText>,
    /// The editor's draft stays here even if search or a key error temporarily brings back the overview.
    editor: Option<Entity<Editor>>,
    /// Search or a failed key save can bring the overview forward without dropping the credential draft.
    key_revealed: bool,
    undelivered: Option<DeliveryReport>,
    key: Entity<TensorlakeKey>,
    /// The row to restore when its ephemeral Edit button disappears, and any surviving opener (R-DK175).
    edited: Option<String>,
    opener: Option<gpui::WeakFocusHandle>,
    focused_edit: super::editing::FocusedEdit,
    /// Only the row being restored needs a stable handle across frames.
    linked: Option<(String, FocusHandle)>,
    /// Search targets the group's Add, also the fallback when no row remains.
    add: [FocusHandle; 2],
    /// The Settings footer's Close button, owned by the dialog. When a close's save missed hosts, focus that the
    /// closing editor took with it goes there rather than to a control in the page, whose reveal could scroll the lines
    /// naming those hosts out of view ([`Credentials::close_editor`]).
    settings_close: FocusHandle,
    window: AnyWindowHandle,
}

impl Credentials {
    /// The section, reading the catalog now, with `key` as its Tensorlake API key form.
    pub(super) fn new(
        key: Entity<TensorlakeKey>,
        settings_close: FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut credentials = Credentials {
            settings_close,
            catalog: None,
            unreadable: None,
            editor: None,
            key_revealed: false,
            undelivered: None,
            key,
            linked: None,
            edited: None,
            opener: None,
            focused_edit: Default::default(),
            add: [(); 2].map(|_| cx.focus_handle().tab_stop(true)),
            window: window.window_handle(),
        };
        credentials.read(cx);
        credentials
    }

    /// Only a report the overview hasn't shown yet holds up Close (R-JTP60).
    pub(super) fn has_unseen_delivery_report(&self) -> bool {
        self.undelivered
            .as_ref()
            .is_some_and(|report| report.unseen)
    }

    /// Drawing the editor doesn't show the report. Keep the details even after the sidebar mark goes away.
    pub(super) fn mark_delivery_report_seen(&mut self) {
        if self.visible_editor().is_none()
            && let Some(report) = &mut self.undelivered
        {
            report.unseen = false;
        }
    }

    /// A closing Save's explanation can stay on screen alongside the report until the user leaves.
    pub(super) fn has_delivery_failures(&self) -> bool {
        self.undelivered.is_some()
    }

    /// Pin the warning only when the overview with its details is showing.
    pub(super) fn delivery_warning(&self) -> Option<String> {
        if self.visible_editor().is_some() {
            return None;
        }
        let report = self.undelivered.as_ref()?;
        Some(format!(
            "Saved {} with delivery warnings. See details at the top of this page.",
            report.name
        ))
    }

    /// The open editor counts for closing even while the overview is showing a key error.
    pub(super) fn editor(&self) -> Option<Entity<Editor>> {
        self.editor.clone()
    }

    /// The footer follows the visible editor. Switching to the key hands Save back to the key form.
    pub(super) fn visible_editor(&self) -> Option<Entity<Editor>> {
        if self.key_revealed {
            None
        } else {
            self.editor()
        }
    }

    pub(super) fn reveal_key(&mut self, cx: &mut Context<Self>) {
        self.key_revealed = self.editor.is_some();
        cx.notify();
    }

    /// A failed save of `editor`, the open credential editor, brings it back in front of the key form a failed key
    /// save revealed, so the error the save left under the editor is on screen. Nothing for any other editor.
    pub(super) fn reveal_editor(&mut self, editor: &Entity<Editor>, cx: &mut Context<Self>) {
        if self.editor.as_ref() == Some(editor) && self.key_revealed {
            self.key_revealed = false;
            cx.notify();
        }
    }

    /// Start a new API endpoint token's editor for its golden.
    #[cfg(test)]
    pub(super) fn open_endpoint_editor_for_golden(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_editor(Group::ENDPOINT_TOKENS, None, window, cx);
    }

    /// The overview's copy of the Tensorlake key has a separate draft over the same account.
    pub(super) fn key(&self) -> Entity<TensorlakeKey> {
        self.key.clone()
    }

    /// Search cannot hand off to Add until the list loads, or while an editor owns the draft.
    pub(super) fn add_focus(&self, group: Group) -> Option<FocusHandle> {
        (self.catalog.is_some() && self.editor.is_none()).then(|| self.add[group.0].clone())
    }

    /// A late catalog reply can redraw the list before the focus handoff completes.
    fn link_to(&mut self, name: &str, cx: &mut Context<Self>) -> FocusHandle {
        let handle = cx.focus_handle().tab_stop(true);
        self.linked = Some((name.to_owned(), handle.clone()));
        handle
    }

    /// An open editor replaces the overview and its key field. Preserve the draft when search visits this section.
    pub(super) fn key_focus(&self, cx: &App) -> Option<gpui::FocusHandle> {
        self.visible_editor()
            .is_none()
            .then(|| self.key.read(cx).search_focus(cx))
    }

    /// Read the catalog; its answer replaces the list (the module docs say why answers cannot cross). The dialog calls
    /// it each time it shows the section again.
    pub(super) fn read(&mut self, cx: &mut Context<Self>) {
        let view = cx.weak_entity();
        choices::read_route(
            path(None),
            "GET /api/credentials",
            cx,
            move |answer: Result<Vec<Credential>, HostText>, cx| {
                let _ = view.update(cx, |view, cx| {
                    match answer {
                        Ok(catalog) => {
                            // An open editor takes its credential's current use (R-CQFT2: "Reference changes refresh
                            // an open credential editor without discarding its unsaved replacement text").
                            if let Some(editor) = &view.editor {
                                editor.update(cx, |editor, cx| editor.refresh(&catalog, cx));
                            }
                            view.catalog = Some(catalog);
                            view.unreadable = None;
                        }
                        Err(reason) => view.unreadable = Some(reason),
                    }
                    cx.notify();
                });
            },
        );
    }

    /// Open an editor in place of the overview, for `existing` or a new credential of `group`'s kind, with focus
    /// on its first field the user can type into once it is drawn, unless the user moves on before.
    fn open_editor(
        &mut self,
        group: Group,
        existing: Option<Credential>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editor.is_some() {
            return;
        }
        let mark = Mark::take(cx);
        let parent = cx.weak_entity();
        self.edited = existing.as_ref().map(|row| row.name.clone());
        self.opener = super::editing::editor_opener(
            window,
            cx,
            self.edited.as_deref(),
            &mut self.linked,
            &mut self.focused_edit,
        );
        let editor = cx.new(|cx| Editor::new(parent, group, existing, window, cx));
        // The overview can be showing instead of the editor when its reply arrives.
        cx.observe(&editor, |section, _, cx| {
            if section.key_revealed {
                cx.notify();
            }
        })
        .detach();
        let target = editor.read(cx).start(cx);
        self.editor = Some(editor);
        focus::focus_in_layer(&target, &mark, window, cx);
        cx.notify();
    }

    /// Drop the draft and its Delete question without focusing a hidden list, rereading the catalog or clearing a
    /// delivery report. Discard can leave Settings open on a refused checkout save.
    pub(super) fn discard_editor(&mut self, cx: &mut Context<Self>) {
        self.editor = None;
        self.key_revealed = false;
        cx.notify();
    }

    /// Back, Cancel and successful writes close the editor even if the user moved on. If the user
    /// waited, return to the opener or the nearest row, except when a closing save missed hosts and focus
    /// needs to stay clear of the page (see below).
    ///
    /// Read the catalog again so a deleted or created entry shows as it is now. Only a direct press supplies `window`.
    /// For a reply, use the section's window.
    ///
    /// The editor that calls this is always the open one: Back and Cancel are unavailable while its save or Delete is
    /// out, and Add is unavailable while an editor is open, so no other editor can open before the reply.
    fn close_editor(
        &mut self,
        group: Group,
        reason: EditorClose,
        closing: Option<Mark>,
        mark: &Mark,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        // Only a fresh failure affects this editor's focus recovery. A report retained
        // from an earlier edit is still useful, but didn't result from this save.
        let mut deleted = None;
        let mut missed_hosts = false;
        match reason {
            EditorClose::Replaced(saved) if !saved.delivery_failures.is_empty() => {
                missed_hosts = true;
                self.undelivered = Some(DeliveryReport {
                    unseen: true,
                    name: saved.credential.name,
                    failures: saved.delivery_failures,
                });
            }
            EditorClose::Replaced(saved) => self.clear_report(&saved.credential.name),
            EditorClose::Deleted(name) => {
                self.clear_report(&name);
                deleted = Some(name);
            }
            EditorClose::Left | EditorClose::SavedWithoutReport => {}
        }
        let deleted = deleted.as_deref();
        self.read(cx);
        self.editor = None;
        self.key_revealed = false;
        // A close that met missed hosts stays open on the overview, scrolled to its top, where the lines naming them
        // are the first rows (R-MBG7X). Any control in the page that takes focus now is revealed by the least distance
        // (R-4XB1H), and in a window too short for both it pushes those lines out of view: Add does when focus moves
        // there, and so does the closest remaining control when the coordinator's recovery (R-KR9GC) picks one for
        // focus the closing editor took with it (Escape pressed in its secret field, say). So that save leaves focus
        // where the close question left it while that control is still drawn (the Close that asked, say), and otherwise
        // asks recovery for the footer's Close, which sits outside the scrolling page. For an ordinary Save the pinned
        // warning stays visible even when returning focus scrolls the report away (R-JTP60).
        //
        // Use the latest close press for both moves. A close can come after the editor's own Save, or well
        // before this save if another form went first. Input since the close rules out both the preference
        // and the return to the list. Recovery then picks the closest control as usual (R-RW94D, R-8E0C9).
        let press = closing.unwrap_or(*mark);
        if closing.is_some() && missed_hosts {
            let close = self.settings_close.clone();
            let prefer = |window: &mut Window, cx: &mut App| {
                focus::recover_in_layer_to(&close, &press, window, cx)
            };
            match window {
                Some(window) => prefer(window, cx),
                None => {
                    let _ = self.window.update(cx, |_, window, cx| prefer(window, cx));
                }
            }
        } else {
            let target = self
                .opener
                .take()
                .and_then(|handle| handle.upgrade())
                .filter(|prior| {
                    self.linked.as_ref().is_none_or(|(name, handle)| {
                        handle != prior
                            || (Some(name.as_str()) != deleted
                                && self.catalog.iter().flatten().any(|row| row.name == *name))
                    })
                })
                .or_else(|| {
                    // The reread has not answered yet. Exclude only a confirmed deletion from the last catalog.
                    let edited = self.edited.as_deref()?;
                    let names = self
                        .catalog
                        .as_ref()?
                        .iter()
                        .filter(|row| Group::of(row.kind) == group)
                        .map(|row| row.name.as_str())
                        .filter(|name| Some(*name) != deleted);
                    let name = super::editing::return_row(edited, names)?;
                    Some(self.link_to(&name, cx))
                })
                .unwrap_or_else(|| self.add[group.0].clone());
            focus::focus_after_editor_close(&target, &press, window, self.window, cx);
        }
        cx.notify();
    }

    /// A successful write to another credential says nothing about the reported one (R-JTP60).
    fn clear_report(&mut self, name: &str) {
        self.undelivered.take_if(|report| report.name == name);
    }

    /// One list: its heading with Add, then a row per credential with Edit, or "None saved.".
    fn group(
        &mut self,
        group: Group,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let palette = theme::palette(cx);
        let weak = cx.weak_entity();
        let loaded = self.catalog.is_some();
        let add = Button::new(
            group.words().add_id,
            group.words().add,
            HoverHelp::tooltip(group.words().add_help),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .focus(&self.add[group.0])
        .disabled(!loaded || self.editor.is_some())
        .on_click({
            let weak = weak.clone();
            move |_, window, cx| {
                let _ = weak.update(cx, |view, cx| view.open_editor(group, None, window, cx));
            }
        });
        let heading = card::heading(
            group.words().heading,
            None,
            Some(add.into_any_element()),
            cx,
        )
        .id(ElementId::Name(
            format!("{}-heading", group.words().add_id).into(),
        ))
        .role(Role::Heading)
        .aria_label(group.words().heading);
        let listed: Vec<&Credential> = self
            .catalog
            .iter()
            .flatten()
            .filter(|credential| Group::of(credential.kind) == group)
            .collect();
        let none = (loaded && listed.is_empty()).then(|| choices::help("None saved.", cx));
        let zone = local_time::zone(cx);
        let rows = listed
            .into_iter()
            .map(|credential| {
                let edit_label = format!("Edit {}", credential.name);
                let existing = credential.clone();
                let weak = weak.clone();
                // `.recipe-row`: the name, its use and when it was saved, beside its Edit.
                div()
                    .id(ElementId::Name(
                        format!("credential-{}", credential.name).into(),
                    ))
                    .role(Role::ListItem)
                    .aria_label(SharedString::from(credential.name.clone()))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .font_family(crate::assets::TERMINAL_FONT)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::color(palette.fg_0))
                                    .child(credential.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(metrics::TEXT_SM)
                                    .text_color(theme::color(palette.fg_1))
                                    .child(usage(
                                        ElementId::Name(
                                            format!("credential-{}-usage", credential.name).into(),
                                        ),
                                        Some(credential),
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(metrics::TEXT_SM)
                                    .text_color(theme::color(palette.fg_1))
                                    .child(saved_status(credential, zone)),
                            ),
                    )
                    .child({
                        let edit = Button::new(
                            format!("credential-edit-{}", credential.name),
                            "Edit",
                            HoverHelp::tooltip(edit_label.clone()).beside_list(false),
                            Role::Button,
                        )
                        .accessible_name(edit_label)
                        .tier(Tier::Neutral)
                        .disabled(self.editor.is_some())
                        .on_click(move |_, window, cx| {
                            let existing = existing.clone();
                            let _ = weak.update(cx, |view, cx| {
                                view.open_editor(group, Some(existing), window, cx)
                            });
                        });
                        edit.focus(&self.focused_edit.draw(
                            &credential.name,
                            self.linked.as_ref(),
                            window,
                            cx,
                        ))
                    })
            })
            .collect::<Vec<_>>();
        div()
            .id(ElementId::Name(
                format!("credentials-{}", group.words().add_id).into(),
            ))
            .role(Role::Group)
            .aria_label(group.words().heading)
            .flex()
            .flex_col()
            .gap(px(GROUP_GAP))
            .min_w_0()
            .child(heading)
            .child(
                div()
                    .id(ElementId::Name(
                        format!("{}-list", group.words().add_id).into(),
                    ))
                    .relative()
                    .role(Role::List)
                    .aria_label(group.words().heading)
                    .flex()
                    .flex_col()
                    .child(layers::beside_edge(
                        format!("{}-help-edge", group.words().add_id),
                        window,
                        cx,
                    ))
                    .child(card::rows(
                        none.into_iter()
                            .map(IntoElement::into_any_element)
                            .chain(rows.into_iter().map(IntoElement::into_any_element)),
                        cx,
                    )),
            )
    }

    /// A search can uncover the overview while a draft is still open. Keep Resume above even a long
    /// list of delivery failures. A closing Save drops the editor, leaving those failures first.
    fn overview(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let palette = theme::palette(cx);
        let mut parts = Vec::new();
        if let Some(report) = &self.undelivered {
            for (index, failure) in report.failures.iter().enumerate() {
                let id = format!("credentials-undelivered-{index}");
                let sentence = HostSentence::new(ElementId::Name(id.clone().into()))
                    .text(format!("Saved {}, but couldn't deliver to ", report.name))
                    .host(&HostText::from_host(failure.host.clone()))
                    .text(": ")
                    .host(&HostText::from_host(failure.reason.clone()));
                parts.push(
                    choices::outcome_line(id, Role::Status, theme::color(palette.warn_bright))
                        .aria_label(sentence.accessible_name())
                        .child(sentence)
                        .into_any_element(),
                );
            }
            // Bare help text has no accessibility node. Both the retry instructions and the
            // reminder to restart running agents belong with the report for screen readers.
            const RETRY: &str = "Farhelm retries delivery when a host reconnects. To retry now, replace the credential again or choose Retry from the host's menu in the main window's Hosts panel.";
            parts.push(
                choices::help(RETRY, cx)
                    .id("credentials-delivery-retry")
                    .role(Role::Note)
                    .aria_label(RETRY)
                    .into_any_element(),
            );
        }
        parts.push(
            choices::help(INTRO, cx)
                .id("credentials-intro")
                .role(Role::Note)
                .aria_label(INTRO)
                .into_any_element(),
        );
        if let Some(editor) = self.editor.as_ref().filter(|_| self.key_revealed) {
            let target = editor.read(cx).start(cx);
            let weak = cx.weak_entity();
            parts.insert(
                0,
                div()
                    .flex()
                    .child(
                        Button::new(
                            "credential-resume",
                            "Resume editing credential",
                            HoverHelp::tooltip("Return to the credential draft"),
                            Role::Button,
                        )
                        .tier(Tier::Neutral)
                        .on_click(move |_, window, cx| {
                            let _ = weak.update(cx, |view, cx| {
                                view.key_revealed = false;
                                focus::focus_in_layer(&target, &Mark::take(cx), window, cx);
                                cx.notify();
                            });
                        }),
                    )
                    .into_any_element(),
            );
        }
        parts.push(storage_warning(STORAGE_ID, STORAGE_HELP, cx).into_any_element());
        parts.push(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(card::heading(
                    "Tensorlake API key",
                    super::tensorlake_key::Place::Credentials.heading_note(),
                    None,
                    cx,
                ))
                .child(card::rows([self.key.clone()], cx))
                .into_any_element(),
        );
        if self.catalog.is_none() && self.unreadable.is_none() {
            const LOADING: &str = "Loading credentials…";
            parts.push(
                choices::help(LOADING, cx)
                    .id("credentials-loading")
                    .role(Role::Status)
                    .aria_label(LOADING)
                    // The old line was a bare paragraph whose default margin stood between it and the first rule.
                    .mb(px(GROUP_GAP))
                    .into_any_element(),
            );
        }
        if let Some(reason) = &self.unreadable {
            let weak = cx.weak_entity();
            let retry = choices::retry_loading(
                "credentials-retry",
                "Retry loading",
                "Try loading saved credentials again",
                move |cx| {
                    let _ = weak.update(cx, |view, cx| {
                        view.unreadable = None;
                        view.read(cx);
                        cx.notify();
                    });
                },
            );
            parts.extend(choices::failure_with_retry(
                choices::failure_outcome("credentials-load-error", reason, cx),
                retry,
            ));
        }
        // Each list's heading pairs the catalog name with the Add action for that kind.
        div()
            .flex()
            .flex_col()
            .gap(px(GROUP_GAP))
            .min_w_0()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(GROUP_GAP))
                    .min_w_0()
                    .children(parts),
            )
            .children([0, 1].map(Group).map(|group| self.group(group, window, cx)))
            .into_any_element()
    }
}

impl Render for Credentials {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = match self.visible_editor() {
            Some(editor) => editor.into_any_element(),
            None => self.overview(window, cx),
        };
        div()
            .id("credentials")
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .child(shown)
    }
}

/// The danger-tinted "Not encrypted on disk" callout (`.credential-storage-warning`): its title in the danger ink over
/// `body`, on the dim danger fill with a 4-pixel danger edge on its left. Each of the overview and the editor draws one
/// (R-Y6DQK: they "show one prominent, danger-tinted Not encrypted on disk warning"), and so does the Tensorlake API
/// key form where Settings → Tensorlake draws it, worded for that one key (`super::tensorlake_key`).
pub(super) fn storage_warning(
    id: &'static str,
    body: &'static str,
    cx: &App,
) -> gpui::Stateful<Div> {
    let palette = theme::palette(cx);
    div()
        .id(id)
        .debug_selector(|| id.to_owned())
        .role(Role::Note)
        .aria_label(SharedString::from(format!("{STORAGE_LABEL}. {body}")))
        .flex()
        .flex_col()
        .gap(px(6.))
        .py(px(12.))
        .px(px(14.))
        .rounded(metrics::RADIUS_SM)
        .border_l_4()
        .border_color(theme::color(palette.danger))
        .bg(theme::color(palette.danger_bg_dim))
        .child(
            div()
                .text_size(metrics::TEXT_MD)
                .line_height(px(18.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::color(palette.danger))
                .child(STORAGE_LABEL),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(theme::color(palette.fg_0))
                .child(body),
        )
}
