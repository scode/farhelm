//! Browse: list the folders one level under the folder as typed, on the chosen host, and take one as the folder.
//!
//! R-BMT37 ("browsing asks the supervisor for one bounded directory level") and R-YAFBF ("The create form provides a
//! directory picker and completer against the target host's filesystem"). Ported from the old launcher's Browse button
//! and `.launch-composer-browser` listing (`list/create_form.rs` and `list/create_form/draft.rs` at reference commit
//! `24bc0580`). Here's the TLDR:
//!
//! - **Asking.** The Browse button under the Host row, or the search's "Browse this path" row, sends
//!   `POST /api/browse-directory` for the folder as typed, on the chosen host's connection. Typing never reaches the
//!   host. The supervisor answers one level, bounded (at most 200 folders, said as `truncated`); a host that cannot be
//!   asked answers with its words, shown in place of the listing.
//! - **The listing** sits in the launcher's body, after the choices, as the old one did: "Use" the folder the host
//!   resolved, its parent, a line when there are more folders than listed, then one button per folder. Every button
//!   takes its folder as the user's own choice and closes the listing; nothing descends, so going deeper is Browse
//!   again on the taken folder, as before.
//! - **Latest wins.** A listing is about the host, the connection and the folder it was asked for; any change to them
//!   (an edit, a host change, a reconnect) forgets it and its request, so a late answer is dropped and an undone edit
//!   does not bring the listing back. Undo also retires a pending request when the folder stays the same (R-VWK8B).
//!   Browsing the same path again asks for a fresh listing.
//! - **Not offered** where the folder cannot change or is not a folder: a managed checkout, and Restart with, which
//!   holds its destination.

use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::session_requests::{BrowseDirectoryBody, BrowseDirectoryReply};
use gpui::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px, svg,
};

use super::{Launcher, on_launcher};
use crate::assets::Icon;
use crate::components::{Button, HoverHelp, Role, Tier};
use crate::host_text::{HostSentence, HostText};
use crate::launcher::draft::Field;
use crate::operations;
use crate::theme::{self, metrics};

/// What one listing is about: the host, the connection the launcher saw it on, and the folder as typed.
#[derive(Debug, PartialEq, Eq)]
struct BrowseKey {
    host: i64,
    incarnation: u64,
    cwd: String,
}

/// The launcher's browse: what it last asked about, and the answer for it.
#[derive(Default)]
pub(super) struct Browse {
    /// Compare the value with the draft, but the allocation with the reply.
    /// Two presses for the same path mustn't accept one another's answers.
    asked: Option<Rc<BrowseKey>>,
    /// The answer to `asked`, if it arrived.
    answered: Option<Result<BrowseDirectoryReply, HostText>>,
}

impl Browse {
    /// Undo retires outstanding work even for a permission-only reset. A
    /// completed listing still follows its destination through `follow_browse`.
    pub(super) fn forget_pending(&mut self) {
        if self.answered.is_none() {
            self.asked = None;
        }
    }
}

impl Launcher {
    /// Browse reads a changeable folder on an existing host. New environments have a held home and no host to ask.
    pub(super) fn offers_browse(&self) -> bool {
        self.draft.checkout.is_none()
            && self.draft.target.is_none()
            && !self.draft.holds(Field::Destination)
    }

    /// What a browse would be about now: the chosen host on the connection the registry lists, and the folder as it
    /// stands. A host that is not connected is asked anyway, as the old launcher did: the helm answers with why not.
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

    /// Browse the folder as it stands: ask the host for one level under it (see the module docs).
    pub(super) fn browse(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.browse_key(cx) else {
            return;
        };
        let Ok(path) = ApiPath::api(&["browse-directory"]) else {
            return;
        };
        let body = BrowseDirectoryBody {
            host: key.host,
            cwd: key.cwd.clone(),
            expected_incarnation: Some(key.incarnation),
            membership_only: false,
        };
        let Ok(body) = serde_json::to_value(&body) else {
            return;
        };
        let key = Rc::new(key);
        self.browse.asked = Some(Rc::clone(&key));
        self.browse.answered = None;
        let launcher = cx.weak_entity();
        operations::send(
            Method::Post,
            path,
            Some(body),
            "POST /api/browse-directory",
            cx,
            move |answer, cx| {
                let listing = match answer {
                    Ok(body) => body
                        .and_then(|body| serde_json::from_value::<BrowseDirectoryReply>(body).ok())
                        .ok_or_else(|| {
                            HostText::from_host("Couldn't read the folder list from this host.")
                        }),
                    Err(words) => Err(words),
                };
                let _ = launcher.update(cx, |launcher, cx| {
                    if launcher
                        .browse
                        .asked
                        .as_ref()
                        .is_some_and(|asked| Rc::ptr_eq(asked, &key))
                    {
                        launcher.browse.answered = Some(listing);
                        cx.notify();
                    }
                });
            },
        );
        cx.notify();
    }

    /// Forget a request or listing that is no longer about the host, connection and folder as they stand, so a late
    /// answer for it is dropped and an earlier listing never comes back when the user returns to its folder. Called
    /// while drawing, since a connection changes by a push with no edit of the launcher's.
    pub(super) fn follow_browse(&mut self, cx: &App) {
        if self.browse.asked.is_some()
            && self.browse.asked.as_deref() != self.browse_key(cx).as_ref()
        {
            self.browse = Browse::default();
        }
    }

    /// Take `folder` from the listing as the folder, the user's own choice, and close the listing.
    fn take_browsed(&mut self, folder: String, window: &mut Window, cx: &mut Context<Self>) {
        self.browse = Browse::default();
        self.folder_picked();
        self.draft.edit_folder(folder);
        self.sync_fields(window, cx);
        self.changed(cx);
    }

    /// The folder action at the far end of the address field. A press only reads, so it never waits on a launch's
    /// confirmation. The button stays in the form while hosts load, disabled until the draft names one.
    pub(super) fn browse_button(
        &self,
        palette: &theme::Palette,
        cx: &mut Context<Self>,
    ) -> Option<Button> {
        if !self.offers_browse() {
            return None;
        }
        Some(
            Button::new(
                "launcher-browse",
                "Browse this path",
                HoverHelp::tooltip("Browse: list the folders under this path on the host"),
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
            .disabled(self.draft.host.is_none())
            .on_click(on_launcher(cx.weak_entity(), Launcher::browse)),
        )
    }

    /// The listing, or the host's words refusing it, while the last answer is about the host, connection and folder as
    /// they stand.
    pub(super) fn browse_listing(
        &self,
        palette: &theme::Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let answer = self.browse.answered.as_ref()?;
        if self.browse.asked.as_deref()? != &self.browse_key(cx)? {
            return None;
        }
        let listing = match answer {
            Err(words) => {
                // The host's words, escaped, in the old error line's warning ink.
                let sentence = HostSentence::new("launcher-browse-error-words").host(words);
                return Some(
                    div()
                        .id("launcher-browse-error")
                        .role(Role::Alert)
                        .aria_label(sentence.accessible_name())
                        .text_size(metrics::TEXT_SM)
                        .text_color(theme::color(palette.warn_bright))
                        .child(sentence)
                        .into_any_element(),
                );
            }
            Ok(listing) => listing,
        };
        let mut rows = div()
            .id("launcher-browse-list")
            .relative()
            // Tests find the listing by where it is drawn; this records nothing outside test builds.
            .debug_selector(|| "launcher-browse-list".into())
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(crate::layers::beside_edge(
                "launcher-browse-help-edge",
                window,
                cx,
            ))
            .child(self.browse_choice(
                "launcher-browse-use".into(),
                "Use ",
                &listing.cwd,
                "Use this folder: the session will start here",
                cx,
            ));
        if let Some(parent) = &listing.parent {
            rows = rows.child(self.browse_choice(
                "launcher-browse-parent".into(),
                "Parent: ",
                parent,
                "Use the parent folder instead",
                cx,
            ));
        }
        if listing.truncated {
            rows = rows.child(
                div()
                    .id("launcher-browse-truncated")
                    .role(Role::Label)
                    .aria_label("More folders exist. Narrow the path and browse again.")
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.fg_1))
                    .child("More folders exist. Narrow the path and browse again."),
            );
        }
        for (index, child) in listing.children.iter().enumerate() {
            rows = rows.child(self.browse_choice(
                SharedString::from(format!("launcher-browse-{index}")),
                "",
                child,
                "Use this folder: the session will start here",
                cx,
            ));
        }
        Some(rows.into_any_element())
    }

    /// One of the listing's buttons: `lead` then `folder` (host text, in the terminal font), taking `folder` when
    /// pressed. The folder is the host's exact spelling, which the press takes, while the button draws it escaped.
    fn browse_choice(
        &self,
        id: SharedString,
        lead: &'static str,
        folder: &str,
        help: &'static str,
        cx: &mut Context<Self>,
    ) -> Button {
        let words = HostSentence::new(SharedString::from(format!("{id}-words")))
            .text(lead)
            .mono(&HostText::from_host(folder));
        let taken = folder.to_owned();
        let launcher = cx.weak_entity();
        Button::new(
            id,
            words.accessible_name(),
            HoverHelp::tooltip(help).beside_list(false),
            Role::Button,
        )
        .content(words.named_by_parent())
        .tier(Tier::BrowseRow)
        // A press replaces the folder at once. An untouched one is only the default.
        .discards(self.draft.folder.is_touched() && self.draft.folder.value() != folder)
        .on_click(move |_, window, cx| {
            let folder = taken.clone();
            let _ = launcher.update(cx, |launcher, cx| launcher.take_browsed(folder, window, cx));
        })
    }
}
