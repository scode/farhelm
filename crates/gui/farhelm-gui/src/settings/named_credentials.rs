//! The pieces every form that selects named credentials shares: the catalog read with its loading and Retry lines, the
//! credential picker, and each agent's None or API endpoint draft.
//!
//! Two forms choose credentials by name from the helm's catalog: the recipe editor (`super::recipes`, whose choices
//! reach every host made from the recipe) and an ordinary SSH host's Credentials section in Host settings
//! (`crate::hosts::settings`, whose choices reach that one host). They choose the same things the same way (R-C5M7F for
//! the catalog reader; R-CNNSD for the picker's rules; R-R7KJH for the retained endpoint draft), so what they choose
//! with lives here, including the warning both show at Claude Code's endpoint. Each form keeps its own delivery
//! advice, layout and save.
//! Nothing here sends a save or knows which form it is drawn in.
//!
//! - **Names, never values.** The catalog read (`GET /api/credentials`) returns names, kinds and uses; a picker offers
//!   None and the names of one kind, and nothing here ever sees a secret.
//! - **The catalog is read, not pushed.** A form reads it when it opens ([`Catalog::read`]); until the read answers
//!   every picker is unavailable and "Loading credentials…" shows, and a failed read shows the helm's reason with a
//!   Retry that reads again ([`Catalog::state`]), beside the last list if there is one. A recipe editor left open in
//!   Settings reads it again whenever Recipes is shown, so a credential added in Settings → Credentials meanwhile is
//!   on offer. The other forms show it at their next opening.
//! - **A missing choice stays visible.** A name the catalog does not list (deleted since, or never of that kind) stays
//!   the picker's choice, labelled "(unavailable)", with a line saying to choose another, until the user does
//!   ([`picker`], [`missing_line`]). The helm refuses a save naming a missing or wrong-kind credential, so nothing here
//!   checks the reference itself.
//! - **Each agent keeps its endpoint draft.** An agent's mode and its endpoint's fields are separate, so switching to
//!   None and back never loses the URL or token typed; a save sends only the selected mode's choice
//!   ([`EndpointDraft::to_save`]).
//!
//! NOTE: Credential names reach the pickers' labels as plain text, not host text: they are the user's own entries in
//! this helm's catalog, which the helm holds to the credential-name grammar (R-P2BMH), as the Credentials section draws
//! them.

use farhelm_helm_client::ApiPath;
use farhelm_proto::credentials::{Credential, CredentialKind};
use farhelm_proto::recipes::{EndpointSave, EndpointView};
use gpui::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, Role, SharedString,
    StatefulInteractiveElement as _, Window,
};

use super::choices;
use crate::components::{HoverHelp, Select, SelectOption};
use crate::host_text::HostText;

/// One endpoint's URL and named credential selection, with no secret draft.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct EndpointDraft {
    pub(crate) base_url: String,
    /// The endpoint token's catalog name, empty for None.
    pub(crate) token_credential: String,
}

impl EndpointDraft {
    /// The draft of a saved endpoint, or an empty one when there is none: a saved agent opens with its URL and token, an
    /// agent without an endpoint with empty fields.
    pub(crate) fn of(view: Option<&EndpointView>) -> Self {
        EndpointDraft {
            base_url: view
                .map(|endpoint| endpoint.base_url.clone())
                .unwrap_or_default(),
            token_credential: view
                .and_then(|endpoint| endpoint.token_credential.clone())
                .unwrap_or_default(),
        }
    }

    /// The save shape of this draft: the base URL trimmed, an empty token name sent as no token. `None` means the draft
    /// has no base URL, which every caller refuses for an agent in API endpoint mode (an endpoint needs one); an agent
    /// in None mode never asks.
    pub(crate) fn to_save(&self) -> Option<EndpointSave> {
        let base_url = self.base_url.trim();
        if base_url.is_empty() {
            return None;
        }
        Some(EndpointSave {
            base_url: base_url.to_string(),
            token_credential: (!self.token_credential.is_empty())
                .then(|| self.token_credential.clone()),
        })
    }
}

/// How one agent authenticates where the choice applies. Each agent keeps its endpoint draft while only the selected
/// mode's choice is saved, so switching to None never submits a hidden endpoint.
///
/// There is no subscription mode: Settings offers no vendor OAuth or subscription login to pick (R-4GJDX).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AgentMode {
    None,
    Endpoint,
}

impl AgentMode {
    /// The mode a saved agent opens in: API endpoint when it has one, otherwise None.
    pub(crate) fn of(endpoint: bool) -> AgentMode {
        if endpoint {
            AgentMode::Endpoint
        } else {
            AgentMode::None
        }
    }

    /// The mode choice's options, in order, with their words and hover help: the recipe editor's, which an ordinary
    /// SSH host's section reuses so the two forms offer the choice in the same words.
    pub(crate) const OPTIONS: [(AgentMode, &'static str, &'static str); 2] = [
        (
            AgentMode::None,
            "None",
            "Don't configure sign-in for this agent",
        ),
        (
            AgentMode::Endpoint,
            "API endpoint",
            "Point the agent at an API endpoint, with an optional saved token",
        ),
    ];
}

/// The credential catalog as a form's read answered it, and why the last read failed (see the module docs).
#[derive(Default)]
pub(crate) struct Catalog {
    /// The catalog as its last read answered; `None` until one does.
    listed: Option<Vec<Credential>>,
    /// Why the last read failed, until a read answers.
    unreadable: Option<HostText>,
}

/// The element ids a form draws its catalog lines under, so each form's tests find its own.
pub(crate) struct CatalogIds {
    pub(crate) loading: &'static str,
    pub(crate) error: &'static str,
    pub(crate) retry: &'static str,
}

impl Catalog {
    /// Read the catalog for the view `V` that holds this catalog where `field` reaches it; the answer replaces what the
    /// pickers offer, or records why it failed, and redraws the view. A failure from an earlier read is cleared as this
    /// one is sent, so Retry shows the loading line again, or, when an earlier read left a list, just that list.
    pub(crate) fn read<V: 'static>(
        view: &mut V,
        field: fn(&mut V) -> &mut Catalog,
        cx: &mut Context<V>,
    ) {
        field(view).unreadable = None;
        let weak = cx.weak_entity();
        choices::read_route(
            ApiPath::api(&["credentials"]),
            "GET /api/credentials",
            cx,
            move |answer: Result<Vec<Credential>, HostText>, cx| {
                let _ = weak.update(cx, |view, cx| {
                    let catalog = field(view);
                    match answer {
                        Ok(listed) => catalog.listed = Some(listed),
                        Err(reason) => catalog.unreadable = Some(reason),
                    }
                    cx.notify();
                });
            },
        );
        cx.notify();
    }

    /// Whether a read has answered, which makes the pickers available.
    pub(crate) fn is_loaded(&self) -> bool {
        self.listed.is_some()
    }

    /// The catalog's names of credentials of `kind`, in the catalog's order; none before a read answers.
    pub(crate) fn names(&self, kind: CredentialKind) -> Vec<&str> {
        self.listed
            .iter()
            .flatten()
            .filter(|credential| credential.kind == kind)
            .map(|credential| credential.name.as_str())
            .collect()
    }

    /// The lines above a form's pickers: the helm's reason for a failed read with its Retry (unavailable while `busy`,
    /// running `retry`), or "Loading credentials…" until the first read answers, or nothing once one has.
    pub(crate) fn state(
        &self,
        ids: CatalogIds,
        busy: bool,
        retry: impl Fn(&mut App) + 'static,
        cx: &App,
    ) -> Vec<AnyElement> {
        if let Some(reason) = &self.unreadable {
            let button = choices::retry_loading(
                ids.retry,
                "Retry loading credentials",
                "Try loading saved credentials again",
                retry,
            )
            .disabled(busy);
            let line = choices::failure_outcome(ids.error, reason, cx);
            return choices::failure_with_retry(line, button).into();
        }
        if self.listed.is_none() {
            const LOADING: &str = "Loading credentials…";
            return vec![
                choices::help(LOADING, cx)
                    .id(ids.loading)
                    .role(Role::Status)
                    .aria_label(LOADING)
                    .into_any_element(),
            ];
        }
        Vec::new()
    }
}

/// A successful delivery says nothing about which server receives a token. Keep that distinction beside the fields
/// in both forms, including for screen readers (R-8SJ0X, R-R6TZG).
pub(crate) fn claude_endpoint_warning(cx: &App) -> AnyElement {
    const WARNING: &str = "Check Claude Code's own settings. A different URL there could send your token to the wrong \
                           server. In terminal tabs, shell startup files can still override the URL or token.";
    choices::help(WARNING, cx)
        .id("claude-endpoint-warning")
        .role(Role::Label)
        .aria_label(WARNING)
        .into_any_element()
}

/// What a picker is called and offers.
pub(crate) struct Pick {
    /// The picker's element id, spelled out per picker: element ids the test harness finds are `'static`.
    pub(crate) id: &'static str,
    /// Its accessible name and the words above it.
    pub(crate) label: &'static str,
    /// The one kind of credential it offers.
    pub(crate) kind: CredentialKind,
    /// The line under the picker while its choice is not in the catalog.
    pub(crate) missing: &'static str,
}

/// The line under every endpoint token picker while its choice is not in the catalog.
pub(crate) const ENDPOINT_MISSING: &str =
    "The selected endpoint token is no longer available. Choose another or None.";
/// The line under every GitHub token picker while its choice is not in the catalog.
pub(crate) const GITHUB_MISSING: &str =
    "The selected GitHub token is no longer available. Choose another or None.";

/// The picker (R-CNNSD): a select of None and the catalog's names of `pick`'s kind, `chosen` (empty for None) kept
/// visible when the catalog lacks it, unavailable until the catalog is read and while `disabled`. `on_choose` gets the
/// chosen name, empty for None, only when it differs from `chosen`.
pub(crate) fn picker(
    pick: &Pick,
    catalog: &Catalog,
    chosen: &str,
    disabled: bool,
    on_choose: impl Fn(String, &mut Window, &mut App) + 'static,
) -> Select {
    let loaded = catalog.is_loaded();
    let retained = if loaded {
        format!("{chosen} (unavailable)")
    } else {
        chosen.to_owned()
    };
    Select::new(
        pick.id,
        pick.label,
        HoverHelp::tooltip(pick.label),
        Role::ComboBox,
    )
    .options(
        std::iter::once(SelectOption::new(
            "",
            "None",
            HoverHelp::tooltip("No credential"),
        ))
        .chain(catalog.names(pick.kind).into_iter().map(|name| {
            SelectOption::new(
                SharedString::from(name.to_string()),
                SharedString::from(name.to_string()),
                HoverHelp::tooltip("A credential saved in Settings → Credentials"),
            )
        })),
    )
    .chosen(SharedString::from(chosen.to_owned()))
    .retained(
        retained,
        HoverHelp::tooltip("Not in Settings → Credentials; choose another or None"),
    )
    .disabled(!loaded || disabled)
    .on_choose(move |value, window, cx| on_choose(value.to_string(), window, cx))
}

/// The line under `pick`'s picker while its choice `chosen` names a credential the read catalog does not list, drawn
/// under `<id>-missing`. Nothing before the catalog is read, when every name would look missing.
pub(crate) fn missing_line(
    pick: &Pick,
    catalog: &Catalog,
    chosen: &str,
    cx: &App,
) -> Option<AnyElement> {
    let gone = !chosen.is_empty() && !catalog.names(pick.kind).contains(&chosen);
    (catalog.is_loaded() && gone).then(|| {
        choices::failure_line(format!("{}-missing", pick.id), pick.missing, cx).into_any_element()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Why this matters: a recipe and a host save the same endpoint shape, and a blank URL must clear the endpoint
    /// rather than send an empty one the helm would refuse. Specified: the URL is trimmed, an empty token name is no
    /// token, a blank URL is no endpoint, and a saved endpoint's draft round-trips through [`EndpointDraft::of`].
    #[test]
    fn an_endpoint_draft_saves_its_trimmed_url_and_optional_token() {
        let draft = EndpointDraft {
            base_url: "  http://127.0.0.1:8080 ".into(),
            token_credential: String::new(),
        };
        let save = draft.to_save().expect("a URL selects an endpoint");
        assert_eq!(save.base_url, "http://127.0.0.1:8080");
        assert_eq!(save.token_credential, None);
        let blank = EndpointDraft {
            base_url: "  ".into(),
            token_credential: "work".into(),
        };
        assert!(blank.to_save().is_none(), "a blank URL selects no endpoint");
        let view = EndpointView {
            base_url: "http://gateway".into(),
            token_credential: Some("work".into()),
        };
        assert_eq!(
            EndpointDraft::of(Some(&view)),
            EndpointDraft {
                base_url: "http://gateway".into(),
                token_credential: "work".into(),
            }
        );
        assert_eq!(EndpointDraft::of(None), EndpointDraft::default());
        assert_eq!(AgentMode::of(true), AgentMode::Endpoint);
        assert_eq!(AgentMode::of(false), AgentMode::None);
    }
}
