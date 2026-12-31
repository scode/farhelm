//! Browse asks the chosen host for one bounded directory level at a time (R-BMT37). Only Use edits Folder.
//! Search's "Browse this path" already picked its starting path before getting here. Cancel leaves that pick
//! alone too. Cancel ignores late replies. The helm can still refine folder history (R-A280D).
//!
//! Keep the draft that opened Browse separate from the path being read. For instance, while Folder still says
//! "~", the user can open a symlink, see its resolved target and go up to that target's parent. A refusal at
//! any step leaves the last successful level available, with the failed path beside it.

use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::InvalidFolderNames;
use farhelm_proto::session_requests::{BrowseDirectoryBody, BrowseDirectoryReply};
use gpui::{
    AnyElement, App, Context, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    px, svg,
};

use super::{Launcher, on_launcher};
use crate::assets::Icon;
use crate::components::{Button, HoverHelp, Role, Tier};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::launcher::draft::Field;
use crate::prompt::{ActionFrame, ShownAction};
use crate::theme::{self, metrics};
use crate::{layers, operations};

/// Compare the value with the draft, but the allocation with replies and presses. Cancel followed by Browse
/// on exactly the same path mustn't accept the earlier answer.
#[derive(Clone, Debug, PartialEq, Eq)]
struct BrowseKey {
    host: i64,
    incarnation: u64,
    cwd: String,
}

/// Keep both focus handles across reads. The opener survives closing the listing and Cancel survives navigation.
pub(super) struct Browse {
    opener: FocusHandle,
    cancel: FocusHandle,
    button: ActionFrame<BrowseKey, bool>,
    open: Option<Read>,
}

/// One request owns the whole listing's actions. A failed read reoffers the old level under the new identity.
struct Read {
    anchor: Rc<BrowseKey>,
    requested: HostText,
    status: Status,
    listing: Option<Listing>,
    reveal: Option<Mark>,
    rows: ActionFrame<Rc<BrowseKey>, bool>,
}

/// Independent of the last successful listing, which remains available after a failed navigation.
enum Status {
    Pending,
    Ready,
    Failed(operations::SendFailure),
}

/// Keep the host's exact spelling for the next request or pick, and the escaped spelling for display.
struct Listing {
    cwd: HostText,
    parent: Option<HostText>,
    children: Vec<HostText>,
    truncated: bool,
    /// A failed navigation keeps this warning with the last readable level. The samples can never be picks.
    invalid_utf8: Option<HostSentence>,
}

/// Build the warning at decode time so only the listing's actual paths reach the navigation controls.
/// The host supplies both the count and the examples. Bound them here even if it ignored the scan limits.
fn skipped_folders(skipped: InvalidFolderNames) -> Option<HostSentence> {
    let count = skipped.count.min(InvalidFolderNames::MAX_COUNT);
    if count == 0 {
        return None;
    }
    // A name full of controls grows considerably when escaped. Put the remedy before the samples.
    let mut words = HostSentence::new("launcher-browse-invalid-utf8").text(if count == 1 {
        "Skipped 1 folder because its name isn't valid UTF-8. \
         Rename it on this host to use it in Farhelm."
            .to_owned()
    } else {
        format!(
            "Skipped {count} folders because their names aren't valid UTF-8. \
             Rename them on this host to use them in Farhelm."
        )
    });
    let limit = InvalidFolderNames::MAX_EXAMPLES.min(count as usize);
    let examples = skipped.examples.into_iter().take(limit);
    let intro = match examples.len() {
        0 => return Some(words),
        1 => " Example: “",
        _ => " Examples: “",
    };
    for (index, example) in examples.enumerate() {
        let end = example.floor_char_boundary(InvalidFolderNames::MAX_EXAMPLE_BYTES);
        let name = HostText::from_host(&example[..end]);
        words = words
            .text(if index == 0 { intro } else { ", “" })
            .mono(&name)
            .text("”");
    }
    Some(words.text("."))
}

impl From<BrowseDirectoryReply> for Listing {
    fn from(reply: BrowseDirectoryReply) -> Self {
        let mut children: Vec<_> = reply
            .children
            .into_iter()
            .map(HostText::from_host)
            .collect();
        // Older supervisors can return dot folders first. Keep their order within each group. A dot in
        // an ancestor's name says nothing about the child, and we can't recover anything the host cut.
        children.sort_by_key(|path| {
            path.raw()
                .rsplit('/')
                .next()
                .is_some_and(|name| name.starts_with('.'))
        });
        Self {
            cwd: HostText::from_host(reply.cwd),
            parent: reply.parent.map(HostText::from_host),
            children,
            truncated: reply.truncated,
            invalid_utf8: reply.invalid_utf8.and_then(skipped_folders),
        }
    }
}

impl Browse {
    /// The launcher owns these handles even while a held destination hides the controls.
    pub(super) fn new(cx: &App) -> Self {
        Self {
            opener: cx.focus_handle().tab_stop(true),
            cancel: cx.focus_handle().tab_stop(true),
            button: ActionFrame::default(),
            open: None,
        }
    }

    /// The previous level can still be present while a navigation is pending.
    fn pending(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|read| matches!(read.status, Status::Pending))
    }

    /// Undo retires an outstanding request even on a permission-only reset (R-VWK8B). A completed listing
    /// still follows the destination through follow_browse.
    pub(super) fn forget_pending(&mut self) {
        if self.pending() {
            self.open = None;
        }
    }
}

impl Launcher {
    /// Managed checkouts, held destinations and new environments have no editable folder to browse.
    pub(super) fn offers_browse(&self) -> bool {
        self.draft.checkout.is_none()
            && self.draft.target.is_none()
            && !self.draft.holds(Field::Destination)
    }

    /// Keep Escape local even after the read finishes.
    pub(super) fn browse_open(&self) -> bool {
        self.browse.open.is_some()
    }

    /// Only the host round trip holds the launcher. A displayed level or refusal doesn't.
    pub(super) fn browse_pending(&self) -> bool {
        self.browse.pending()
    }

    /// Ask even for a disconnected host so the helm can explain the refusal.
    fn browse_key(&self, cx: &App) -> Option<BrowseKey> {
        if !self.offers_browse() {
            return None;
        }
        let view = self.chosen_host(cx)?;
        Some(BrowseKey {
            host: view.id,
            incarnation: view.incarnation,
            cwd: self.draft.folder.value().clone(),
        })
    }

    /// Check the live connection too. The registry can change before the next draw runs follow_browse.
    fn current_read(&self, anchor: &Rc<BrowseKey>, cx: &App) -> bool {
        self.browse
            .open
            .as_ref()
            .is_some_and(|read| Rc::ptr_eq(&read.anchor, anchor))
            && self.browse_key(cx).as_ref() == Some(anchor.as_ref())
    }

    /// Both entry points start at Folder. Search has already applied its path and keeps keyboard focus.
    pub(super) fn browse(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.browse_key(cx) else {
            return;
        };
        self.read_level(HostText::from_host(key.cwd.as_str()), key, cx);
    }

    /// Reuse the draft anchor's value for navigation. Each press asks anew, even on a return to the same path.
    fn read_level(&mut self, requested: HostText, key: BrowseKey, cx: &mut Context<Self>) {
        if self.browse_blocked(cx) {
            return;
        }
        let Ok(path) = ApiPath::api(&["browse-directory"]) else {
            return;
        };
        let body = BrowseDirectoryBody {
            host: key.host,
            cwd: requested.raw().to_owned(),
            expected_incarnation: Some(key.incarnation),
            membership_only: false,
        };
        let Ok(body) = serde_json::to_value(&body) else {
            return;
        };
        let anchor = Rc::new(key);
        // A new search can pick another path before the next draw. Never carry a level across that edit.
        let listing = self
            .browse
            .open
            .take()
            .filter(|read| read.anchor == anchor)
            .and_then(|read| read.listing);
        self.browse.open = Some(Read {
            anchor: anchor.clone(),
            requested,
            status: Status::Pending,
            listing,
            reveal: Some(Mark::take(cx)),
            rows: ActionFrame::default(),
        });
        let launcher = cx.weak_entity();
        let sent = operations::send_judged(
            Method::Post,
            path,
            Some(body),
            "POST /api/browse-directory",
            cx,
            move |answer, cx| {
                let _ = launcher.update(cx, |launcher, cx| {
                    if !launcher.current_read(&anchor, cx) {
                        return;
                    }
                    let listing = answer.and_then(|body| {
                        body.and_then(|body| {
                            serde_json::from_value::<BrowseDirectoryReply>(body).ok()
                        })
                        .ok_or_else(|| {
                            HostText::from_host("The host returned an unreadable folder list.")
                                .into()
                        })
                    });
                    launcher.finish_read(listing, cx);
                });
            },
        );
        if !sent {
            self.finish_read(
                Err(HostText::from_host("Not connected to the helm.").into()),
                cx,
            );
        }
        cx.notify();
    }

    /// A reply releases the hold but never moves focus. Only a success replaces the previous level.
    fn finish_read(
        &mut self,
        answer: Result<BrowseDirectoryReply, operations::SendFailure>,
        cx: &mut Context<Self>,
    ) {
        let Some(read) = &mut self.browse.open else {
            return;
        };
        read.status = match answer {
            Ok(listing) => {
                read.listing = Some(listing.into());
                Status::Ready
            }
            Err(failure) => Status::Failed(failure),
        };
        cx.notify();
    }

    /// Reconnects and edits retire both the request and its previous level. If a focused row goes away,
    /// prefer a safe action to the nearest field (Enter there could launch). A template names its own fallback.
    pub(super) fn follow_browse(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.offers_browse() {
            self.browse.button.clear();
        }
        if let Some(read) = &self.browse.open
            && self.browse_key(cx).as_ref() != Some(read.anchor.as_ref())
        {
            self.browse.open = None;
            if let Some(layer) = self.layer {
                let target = if self.browse_key(cx).is_some() {
                    &self.browse.opener
                } else {
                    &self.cancel_focus
                };
                if layers::top_layer(window, cx) != Some(layer) {
                    layers::return_instead_to(layer, target, window, cx);
                } else if !self.template_awaits_draw {
                    focus::recover_in_layer_to(target, &Mark::take(cx), window, cx);
                }
            }
        }
    }

    /// Cancel and Use both return to Browse. Enter there can only ask for another listing.
    pub(super) fn cancel_browse(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.browse.open = None;
        focus::focus_in_layer(&self.browse.opener, &Mark::take(cx), window, cx);
        cx.notify();
    }

    /// Use makes an explicit, unbound pick even if the resolved path spells the same as a history entry.
    fn take_browsed(&mut self, folder: String, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_browse(window, cx);
        self.folder_picked();
        self.draft.edit_folder(folder);
        self.sync_fields(window, cx);
        self.changed(cx);
    }

    /// The press must have started on the displayed draft, including its connection. A busy opener keeps
    /// its place in the Tab order so an outstanding read never drops focus into the Folder field.
    pub(super) fn browse_button(
        &mut self,
        palette: &theme::Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Button> {
        if !self.offers_browse() {
            return None;
        }
        let blocked = self.browse_blocked(cx);
        let key = self.browse_key(cx);
        let shown = key.map(|key| self.browse.button.capture(key, blocked, window));
        Some(
            Button::new(
                "launcher-browse",
                "Browse this path",
                HoverHelp::tooltip(if self.browse_pending() {
                    super::BROWSE_PENDING
                } else if blocked {
                    super::BROWSE_BLOCKED
                } else {
                    "Browse folders on this host. Choose Use to set Folder."
                }),
                Role::Button,
            )
            .content(
                div()
                    .flex()
                    .items_center()
                    .h(super::host_picker::control_content_height())
                    .child(
                        svg()
                            .path(Icon::Folder.path())
                            .size(px(14.))
                            .flex_none()
                            .text_color(theme::color(palette.fg_1)),
                    ),
            )
            .tier(Tier::Ghost)
            .focus(&self.browse.opener)
            .busy(blocked)
            .disabled(shown.is_none())
            .on_click(on_launcher(
                cx.weak_entity(),
                move |launcher, window, cx| {
                    if let Some(key) = shown
                        .as_ref()
                        .and_then(|action| action.shown_before_press(cx))
                        && launcher.browse_key(cx).as_ref() == Some(key)
                    {
                        launcher.browse(cx);
                        focus::focus_in_layer(&launcher.browse.opener, &Mark::take(cx), window, cx);
                    }
                },
            )),
        )
    }

    /// Show the pending read or refusal beside Cancel. Keep this first line in the same place when a reply
    /// replaces the rows. Search can reveal it without giving up focus, even on a scrolled form.
    pub(super) fn browse_listing(
        &mut self,
        palette: &theme::Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let blocked = self.browse_blocked(cx);
        let setup_held = self.hook_save_holds_form(cx);
        let read = self.browse.open.as_mut()?;
        if let Some(mark) = read.reveal.take() {
            let cancel = self.browse.cancel.clone();
            let layer = self.layer;
            // Only the draw knows the new position. Defer the scroll alone (R-MGT79), once per press.
            window.defer(cx, move |window, cx| {
                if !focus::has_moved_on(&mark, cx) && layers::top_layer(window, cx) == layer {
                    focus::reveal_control(&cancel, window, cx);
                }
            });
        }

        let anchor = read.anchor.clone();
        let cancel = Button::new(
            "launcher-browse-cancel",
            "Cancel browsing",
            HoverHelp::tooltip("Close the folder browser and keep the path in Folder.")
                .beside_list(false),
            Role::Button,
        )
        .focus(&self.browse.cancel)
        .busy(setup_held)
        .on_click(on_launcher(
            cx.weak_entity(),
            move |launcher, window, cx| {
                if launcher.current_read(&anchor, cx) {
                    launcher.cancel_browse(window, cx);
                }
            },
        ));
        let mut rows = div()
            .id("launcher-browse-list")
            .relative()
            .debug_selector(|| "launcher-browse-list".into())
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(8.))
            .child(layers::beside_edge("launcher-browse-help-edge", window, cx));
        let mut header = div()
            .flex()
            .items_start()
            .gap(px(8.))
            .child(div().flex_none().child(cancel));
        if let Some((id, role, color, words)) = match &read.status {
            Status::Pending => Some((
                "launcher-browse-pending",
                Role::Status,
                palette.fg_1,
                HostSentence::new("launcher-browse-progress-words")
                    .text("Reading ")
                    .mono(&read.requested)
                    .text("…"),
            )),
            Status::Failed(error) => Some((
                "launcher-browse-error",
                Role::Alert,
                palette.warn_bright,
                HostSentence::new("launcher-browse-error-words")
                    .text("Couldn't open ")
                    .mono(&read.requested)
                    .text(" — ")
                    .line(&super::folder_read_error("launcher-browse-failure", error).into()),
            )),
            Status::Ready => None,
        } {
            header = header.child(
                div()
                    .id(id)
                    .role(role)
                    .aria_label(words.accessible_name())
                    .min_w_0()
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(color))
                    .child(words.named_by_parent()),
            );
        }
        if matches!(read.status, Status::Pending) || read.listing.is_none() {
            return Some(rows.child(header).into_any_element());
        }

        // These rows are offered together. One presentation check for the level also covers a held press
        // on Use or Parent when either button's path changes under the pointer.
        let shown = read.rows.capture(read.anchor.clone(), blocked, window);
        let read = self.browse.open.as_ref()?;
        let listing = read.listing.as_ref()?;
        let use_folder = self.browse_choice(Choice::Use, &listing.cwd, &shown, blocked, cx);
        if matches!(read.status, Status::Failed(_)) {
            rows = rows.child(header).child(use_folder);
        } else {
            rows = rows.child(header.child(div().min_w_0().flex_1().child(use_folder)));
        }
        if let Some(parent) = &listing.parent {
            rows = rows.child(self.browse_choice(Choice::Parent, parent, &shown, blocked, cx));
        }
        if let Some(warning) = &listing.invalid_utf8 {
            rows = rows.child(
                div()
                    .min_w_0()
                    .flex_none()
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.warn_bright))
                    .child(warning.clone()),
            );
        }
        // A scan limit and an unsupported name can both explain omissions. Typing the latter won't help.
        if listing.truncated || (listing.children.is_empty() && listing.invalid_utf8.is_none()) {
            let (id, words) = if listing.truncated {
                (
                    "launcher-browse-truncated",
                    if listing.invalid_utf8.is_some() {
                        "Only part of this folder was checked or shown. You can type a full UTF-8 path in Folder."
                    } else {
                        "Only part of this folder was checked or shown. You can type the full path in Folder."
                    },
                )
            } else {
                ("launcher-browse-empty", "No folders to show")
            };
            rows = rows.child(
                div()
                    .id(id)
                    .role(Role::Label)
                    .aria_label(words)
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.fg_1))
                    .child(words),
            );
        }
        for child in &listing.children {
            rows = rows.child(self.browse_choice(Choice::Child, child, &shown, blocked, cx));
        }
        Some(rows.into_any_element())
    }

    /// Parent and children read one more level. Only Use can discard typed text on return from an approval
    /// card (R-XY93X), and only when the resolved directory differs from what the user typed.
    fn browse_choice(
        &self,
        choice: Choice,
        folder: &HostText,
        shown: &ShownAction<Rc<BrowseKey>>,
        blocked: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        let (id, lead, help): (SharedString, _, _) = match choice {
            Choice::Use => (
                "launcher-browse-use".into(),
                "Use ",
                "Set Folder to this path without launching.",
            ),
            Choice::Parent => (
                "launcher-browse-parent".into(),
                "Parent: ",
                "Open the parent folder without changing Folder.",
            ),
            Choice::Child => (
                format!("launcher-browse-child-{}", folder.raw()).into(),
                "",
                "Open this folder without changing Folder.",
            ),
        };
        let words = HostSentence::new(SharedString::from(format!("{id}-words")))
            .text(lead)
            .mono(folder);
        let shown = shown.clone();
        let folder = folder.clone();
        Button::new(
            id,
            words.accessible_name(),
            HoverHelp::tooltip(match (blocked, choice) {
                (false, _) => help,
                (true, Choice::Use) => {
                    "Finish the current launch or save before choosing a folder."
                }
                (true, _) => super::BROWSE_BLOCKED,
            })
            .beside_list(false),
            Role::Button,
        )
        .content(div().w_full().flex_none().child(words.named_by_parent()))
        .tier(Tier::BrowseRow)
        .busy(blocked)
        .discards(
            matches!(choice, Choice::Use)
                && self.draft.folder.is_touched()
                && self.draft.folder.value() != folder.raw(),
        )
        .on_click(on_launcher(
            cx.weak_entity(),
            move |launcher, window, cx| {
                let Some(anchor) = shown.shown_before_press(cx) else {
                    return;
                };
                if !launcher.current_read(anchor, cx) || launcher.browse_blocked(cx) {
                    return;
                }
                match choice {
                    Choice::Use => launcher.take_browsed(folder.raw().to_owned(), window, cx),
                    Choice::Parent | Choice::Child => {
                        focus::focus_in_layer(&launcher.browse.cancel, &Mark::take(cx), window, cx);
                        launcher.read_level(folder.clone(), (**anchor).clone(), cx);
                    }
                }
            },
        ))
    }
}

/// Use and Parent keep their own button identity. Each child follows its path through reordering.
#[derive(Clone, Copy)]
enum Choice {
    Use,
    Parent,
    Child,
}
