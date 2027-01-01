//! Host settings' Credentials page: an ordinary SSH host's own choice of named credentials (a GitHub token, and
//! Claude Code's and Codex's None or API endpoint), saved with an explicit **Save** in the dialog's pinned footer.
//!
//! `CONTRACT/environments-credentials.md` (R-WTKZZ, R-CZ971, R-42X20), `CONTRACT/hosts-connection.md` (R-G8CKR,
//! R-MQYRV: placed after Permissions, saved with its own Save) and this module's `INTERNALS.md` (R-VJ0D4). Only hosts
//! whose kind offers it draw it ([`super::super::offers::HostKind::offers_credentials`]): the local host and
//! environment hosts have no choices of their own (an environment's come from its recipe). Here's the TLDR of its
//! rules:
//!
//! - **Shared pieces, own form.** The catalog read with its loading and Retry lines, the pickers, endpoint drafts
//!   and Claude Code warning come from [`crate::settings::named_credentials`] (R-C5M7F, R-CNNSD, R-8SJ0X). The
//!   section keeps its own delivery advice, layout and save. It carries no recipe editor state and sees no secret.
//!   See R-KRECB and R-M6FBY for the shape of the host's choices.
//! - **The catalog is read once per opening**, when the dialog opens; a credential added in Settings while the dialog
//!   stays open shows at its next opening.
//! - **Drafts follow pushes until touched** (R-67WK1, R-RBT5F). Each choice (the GitHub token, each agent's mode, URL
//!   and token) is a draft of its own over the host's pushed [`HostView::credentials`]: an untouched one follows a push
//!   (another client's save, an adoption that reset the host), a touched one keeps what the user chose. Switching an
//!   agent to None and back keeps its endpoint fields (R-R7KJH). A save out holds every draft still, and the drafts
//!   catch up with what was pushed meanwhile as soon as it settles without reloading them (R-VJ0D4). Any change to the
//!   stored choices redraws the section, since Save's busy look compares the drafts with them (R-7P3DR), even when no
//!   draft moves.
//! - **The installation is fixed at opening** (R-KRECB). If the registry learns or replaces its identity while
//!   settings are open, the user can still see their edits but has to reopen settings to choose for that installation.
//! - **Save sends the whole selection** (`PUT /api/hosts/{id}/credentials`, a complete replacement) as [`Work::Save`]
//!   under the host's key ([`OpKey::host`]), so it and the dialog's other saves on the host wait for each other; a
//!   press while another holds the key sends nothing and says so in the footer above it ([`Refused`]). It does not wait
//!   for the credential catalog: only the token pickers need that (R-C5M7F), and the helm checks every name a selection
//!   keeps (R-3W8WF), so a failed catalog read still lets the user switch an agent to None or change a base URL and
//!   save it, as the recipe editor does. The footer's Save and Discard are the section's own buttons, which the dialog
//!   draws only while the Credentials page is shown and holds unsaved or saving choices
//!   ([`HostCredentialsSection::footer_answers`]); each acts only on the selection its frame showed (R-G9KB0), so a
//!   press held across a page switch or beaten by a push does nothing. Discard puts every choice back as stored and
//!   leaves the catalog and the outcome of an earlier save alone. Save is busy, never disabled, while the save is out,
//!   so focus stays on it (R-7P3DR); the choices are unavailable then, and the dialog stays open on Escape and on its
//!   Close controls until the helm answers (R-DBKX9, R-KB711; the dialog's dismissal hook asks
//!   [`HostCredentialsSection::saving`]).
//! - **Unsaved choices are asked about.** With no save out, a dismissal while the drafts differ from the stored choices
//!   the user changed them from ([`HostCredentialsSection::unsaved`]) makes the dialog ask whether to discard them
//!   (R-DBKX9); the question is the dialog's, since only it can close itself.
//! - **Live delivery warning.** The card follows the host even after a save. During a save, after an identity
//!   change or when the footer already shows the same reason, leave it out (R-VJ0D4).
//! - **What a save says.** The form's own check (an API endpoint needs a base URL; the shared selection check the helm
//!   also runs) refuses before sending. A refusal keeps every draft with the helm's words in the footer above the
//!   button (R-0GZCQ). Either reason lasts only while it still applies: the user's change to any choice takes it away,
//!   since it would otherwise blame choices they already corrected or put back, and so does a push that stores exactly
//!   the drafted choices, which leaves nothing to save. A push that only moves an untouched draft carries the reason
//!   along, since the user did nothing about it. A press has one outcome, so the form's reason and the busy key's line
//!   never stand together. A done save reloads every draft and reports the delivery result for this save (R-KRECB). The
//!   host may already have reconnected and tried again by the time the helm reads its state and warning. After an
//!   identity change, the reply still describes that save (R-97RYH) but can't tell us what the installation now on
//!   record received. Only promise delivery on the next connection while the identity is unchanged. The warning
//!   can say delivery was still in progress at the reply bound (R-WTKZZ, R-VGMBW), so the line never rules out
//!   later delivery.

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::credentials::{CredentialKind, check_credential_selections};
use farhelm_proto::recipes::EndpointView;
use farhelm_proto::ui_channel::{
    HostCredentialDelivery, HostCredentialsView, HostStateView, HostView, SaveHostCredentials,
    SavedHostCredentials,
};
use gpui::{
    AnyElement, AnyWindowHandle, App, Context, Div, ElementId, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Subscription, Window, div, px,
};

use super::{GROUP_GAP, help};
use crate::components::{
    Button, HoverHelp, RadioGroup, RadioOption, TextInput, TextInputState, Tier,
};
use crate::drafts::{Draft, DraftInput};
use crate::host_text::{HostSentence, HostText};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Work};
use crate::prompt::ActionFrame;
use crate::session;
use crate::settings::named_credentials::{
    self, AgentMode, Catalog, CatalogIds, ENDPOINT_MISSING, EndpointDraft, GITHUB_MISSING, Pick,
};
use crate::settings::{Refused, card};
use crate::store::HelmStore;
use crate::theme::{self, metrics};

/// The footer Save's element id, which is also its [`Refused`] control: its busy line is `<id>-busy`. Distinct from
/// the Checkouts page's footer Save, so a press held across a page switch cannot finish as a click on the other.
const SAVE: &str = "host-credentials-save";
/// The footer Discard's element id, per page for the same reason.
const DISCARD: &str = "host-credentials-discard";
/// The endpoint URL fields' placeholder, the recipe editor's.
const URL_PLACEHOLDER: &str = "http://127.0.0.1:8080";
/// The words above the section's choices.
const INTRO: &str = "Assign credentials from Settings → Credentials to this host. Farhelm stores them in its own \
                     files and won't touch your existing agent or Git configs.";
/// Adoption clears the old choices. Once the form freezes, this advice can contradict the save result (R-KRECB).
const OFFLINE_HELP: &str =
    "If this host is offline, Farhelm sends the saved credentials the next time it connects.";
/// Explain both Git transports here. Someone relying on a forwarded key can get a surprise
/// even if Git works in their own SSH session (R-R70J7). Keep the helper and restart advice
/// specific to ordinary SSH hosts (R-AJ5AV, R-2DMB9, R-GGTZ5).
const GITHUB_HELP: &str = "Farhelm disables SSH agent forwarding, so keep an SSH key on this host for Git over SSH. \
                           Choose a GitHub token here to use it instead of your own credential helpers for github.com \
                           over HTTPS. Sessions and terminals on this host get the token as GH_TOKEN. Running programs \
                           keep the old token even if you choose None. Once the host receives the change, restart \
                           agent sessions and open new terminal tabs.";

/// One of the two agents whose endpoint the host chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Agent {
    Claude,
    Codex,
}

/// What one agent's block says and is found by. Element ids are spelled out per agent: the ones the test harness finds
/// are `'static`.
struct AgentWords {
    /// The agent's product name, over its mode choice and in its fields' labels.
    label: &'static str,
    /// The block's element id; its mode choice is `<id>-mode`.
    id: &'static str,
    /// The mode choice's element id; its options are `<mode_id>-<label>`.
    mode_id: &'static str,
    /// The mode choice's accessible name.
    mode: &'static str,
    /// The base URL field's element id.
    url_id: &'static str,
    /// The base URL field's label and accessible name.
    url: &'static str,
    /// The endpoint token picker.
    token: Pick,
    /// The help under the agent's block, saying what the endpoint does on this host.
    help: &'static str,
}

impl Agent {
    /// Both agents, in the order the section draws them.
    const ALL: [Agent; 2] = [Agent::Claude, Agent::Codex];

    /// This agent's labels, ids and help.
    fn words(self) -> AgentWords {
        match self {
            Agent::Claude => AgentWords {
                label: "Claude Code",
                id: "host-credentials-claude",
                mode_id: "host-credentials-claude-mode",
                mode: "Claude Code authentication mode",
                url_id: "host-credentials-claude-url",
                url: "Claude Code base URL",
                token: Pick {
                    id: "host-credentials-claude-token",
                    label: "Claude Code endpoint token",
                    kind: CredentialKind::EndpointToken,
                    missing: ENDPOINT_MISSING,
                },
                help: "Farhelm supplies the endpoint to new Claude Code sessions and terminals on this host. Restart a \
                       running session to pick up a change.",
            },
            Agent::Codex => AgentWords {
                label: "Codex",
                id: "host-credentials-codex",
                mode_id: "host-credentials-codex-mode",
                mode: "Codex authentication mode",
                url_id: "host-credentials-codex-url",
                url: "Codex base URL",
                token: Pick {
                    id: "host-credentials-codex-token",
                    label: "Codex endpoint token",
                    kind: CredentialKind::EndpointToken,
                    missing: ENDPOINT_MISSING,
                },
                help: "Farhelm supplies the endpoint when it launches a Codex session on this host. Restart a running \
                       session to pick up a change.",
            },
        }
    }

    /// The agent's endpoint in `stored`, if it has one.
    fn stored(self, stored: &HostCredentialsView) -> Option<&EndpointView> {
        match self {
            Agent::Claude => stored.claude.as_ref(),
            Agent::Codex => stored.codex.as_ref(),
        }
    }

    /// The words of the form's own refusal of an API endpoint with no base URL.
    fn needs_url(self) -> &'static str {
        match self {
            Agent::Claude => "Claude Code API endpoint needs a base URL",
            Agent::Codex => "Codex API endpoint needs a base URL",
        }
    }
}

/// The GitHub token picker's words.
const GITHUB: Pick = Pick {
    id: "host-credentials-github",
    label: "GitHub token",
    kind: CredentialKind::GithubToken,
    missing: GITHUB_MISSING,
};

/// One agent's drafts: its mode, and its endpoint's URL and token, kept whatever the mode.
struct AgentFields {
    /// None or API endpoint. Switching it leaves the URL and token drafts as they are (R-R7KJH).
    mode: Draft<AgentMode>,
    /// The endpoint's base URL, mirrored into its text field.
    url: DraftInput,
    /// The endpoint token's catalog name, empty for None.
    token: Draft<String>,
}

/// The status line for a committed save. Wrap any warning in host text at decode time (R-7KPFS).
enum Saved {
    Sent,
    Offline,
    Unconfirmed,
    Warning(HostText),
}

/// The section, a view of its own the dialog makes as it opens for a host that offers it (see the module docs).
pub(crate) struct HostCredentialsSection {
    /// The host's registry id. Fixed for the section's life.
    host: i64,
    /// Also fixed. Taking this from the latest push at Save could send an old draft to a new installation.
    expected_identity: Option<String>,
    /// Once a different installation has supplied even the untouched choices, this form can't be saved again,
    /// even if the original identity comes back.
    identity_changed: bool,
    /// A push can change an untouched choice between drawing Save and handling the press. The snapshot covers the
    /// whole replacement, whether Discard was offered and whether Save was busy (R-G9KB0).
    save_frame: ActionFrame<HostCredentialsView, (bool, bool)>,
    /// The credential catalog's names for the pickers, read once as the section opens.
    catalog: Catalog,
    /// The GitHub token's catalog name, empty for None.
    github: Draft<String>,
    /// Claude Code's mode and endpoint drafts.
    claude: AgentFields,
    /// Codex's mode and endpoint drafts.
    codex: AgentFields,
    /// Whether Save's request is out. The section, not a draft, holds it: one save covers every draft.
    saving: bool,
    /// Why the last Save did not save, with the selection the drafts described when it was said: the
    /// reason shows only while they still describe it ([`Self::error`]), so an edit takes it away and putting the
    /// choices back as stored leaves no reason beside a busy Save. The instruction to reopen a stale form is
    /// independent of the request's outcome, since a refusal can arrive after the change of identity.
    error: Option<(HostText, HostCredentialsView)>,
    /// What the last done save said; see [`Saved`].
    saved: Option<Saved>,
    /// Whether the last press of Save sent nothing because another save held the host's key.
    refused: Refused,
    /// The window the section is drawn in, where a save's completion updates the URL fields.
    window: AnyWindowHandle,
    /// The store's pushes, which untouched drafts follow.
    _pushes: Subscription,
}

impl HostCredentialsSection {
    /// The section over `view`'s choices, following `store` while it lives, and reading the catalog now.
    pub(super) fn new(
        view: &HostView,
        store: &Entity<HelmStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let stored = view.credentials.clone().unwrap_or_default();
        let pushes = cx.observe_in(store, window, |section, store, window, cx| {
            section.pushed(&store, window, cx)
        });
        let mut section = HostCredentialsSection {
            host: view.id,
            expected_identity: view.identity.clone(),
            identity_changed: false,
            save_frame: ActionFrame::default(),
            catalog: Catalog::default(),
            github: Draft::load(stored.github_token_credential.clone().unwrap_or_default()),
            claude: Self::agent_fields(Agent::Claude, &stored, window, cx),
            codex: Self::agent_fields(Agent::Codex, &stored, window, cx),
            saving: false,
            error: None,
            saved: None,
            refused: Refused::default(),
            window: window.window_handle(),
            _pushes: pushes,
        };
        Catalog::read(&mut section, |section| &mut section.catalog, cx);
        section
    }

    /// `agent`'s drafts over its stored endpoint, its URL field saving nothing on Enter (like the checkout folder's:
    /// the section has one explicit Save for all its choices).
    fn agent_fields(
        agent: Agent,
        stored: &HostCredentialsView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AgentFields {
        let endpoint = agent.stored(stored);
        let draft = EndpointDraft::of(endpoint);
        let state = TextInputState::new(window, cx);
        state.set_placeholder(URL_PLACEHOLDER, window, cx);
        AgentFields {
            mode: Draft::load(AgentMode::of(endpoint.is_some())),
            url: DraftInput::new(
                &draft.base_url,
                state,
                Self::url_of(agent),
                |_, _, _| {},
                window,
                cx,
            ),
            token: Draft::load(draft.token_credential),
        }
    }

    /// How a draft's mirror reaches `agent`'s URL field inside the section.
    fn url_of(agent: Agent) -> fn(&mut Self) -> &mut DraftInput {
        match agent {
            Agent::Claude => |section| &mut section.claude.url,
            Agent::Codex => |section| &mut section.codex.url,
        }
    }

    /// `agent`'s drafts.
    fn agent(&self, agent: Agent) -> &AgentFields {
        match agent {
            Agent::Claude => &self.claude,
            Agent::Codex => &self.codex,
        }
    }

    /// `agent`'s drafts, to edit.
    fn agent_mut(&mut self, agent: Agent) -> &mut AgentFields {
        match agent {
            Agent::Claude => &mut self.claude,
            Agent::Codex => &mut self.codex,
        }
    }

    /// Whether Save's request is out, which holds the dialog open on Escape and its Close controls.
    pub(crate) fn saving(&self) -> bool {
        self.saving
    }

    /// Whether the page holds choices the user has not saved or a save still out: what the sidebar's unsaved dot and
    /// the footer's Discard and Save show for.
    pub(crate) fn edited(&self, cx: &App) -> bool {
        self.saving || self.unsaved(cx)
    }

    /// The footer's Discard and Save while the Credentials page is shown and [`Self::edited`], or `None` with nothing
    /// to offer. Both carry the selection this frame shows and which buttons it offers, captured for the window to
    /// present ([`ActionFrame`], R-G9KB0): a press acts only on that selection, so an edit or push since does nothing,
    /// and the ids are this page's own, so a press held across a page switch never lands on the other page's buttons.
    /// Discard is left out while a save is out, as Settings' footer leaves it out, since the drafts are what is being
    /// saved.
    ///
    /// `still_shown` is asked again when a button is pressed: the window can deliver a press on a footer it presented
    /// after the user switched pages with the keyboard and before the next frame was drawn, and the section, living
    /// for the whole dialog, cannot tell that on its own.
    pub(crate) fn footer_answers(
        &mut self,
        still_shown: impl Fn(&App) -> bool + Clone + 'static,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Vec<Button>> {
        if !self.edited(cx) {
            self.save_frame.clear();
            return None;
        }
        let drafted = self.drafted();
        let busy = !self.can_save(&drafted, cx);
        // A refusal after an identity change brings Discard back while Save stays busy, over the same selection. Only
        // the first flag tells that frame from the one before it, so a press waits until the new button was shown.
        let action = self
            .save_frame
            .capture(drafted, (!self.saving, busy), window);
        let mut answers = Vec::new();
        if !self.saving {
            let (weak, action, still_shown) =
                (cx.weak_entity(), action.clone(), still_shown.clone());
            answers.push(
                Button::new(
                    DISCARD,
                    "Discard",
                    HoverHelp::tooltip("Restore this host's saved credential choices"),
                    Role::Button,
                )
                .discards(true)
                .tier(Tier::Ghost)
                .on_click(move |_, window, cx| {
                    let Some(shown) = action.shown().filter(|_| still_shown(cx)) else {
                        return;
                    };
                    let _ = weak.update(cx, |section, cx| section.discard(shown, window, cx));
                }),
            );
        }
        let weak = cx.weak_entity();
        answers.push(
            Button::new(
                SAVE,
                if self.saving { "Saving…" } else { "Save" },
                HoverHelp::tooltip("Save this host's credential choices and send them to the host"),
                Role::Button,
            )
            .accessible_name("Save")
            .tier(Tier::Primary)
            // Busy, not disabled, so a clicked Save keeps focus through its save (R-7P3DR).
            .busy(busy)
            .on_click(move |_, _, cx| {
                let Some(shown) = action.shown().filter(|_| still_shown(cx)) else {
                    return;
                };
                let _ = weak.update(cx, |section, cx| section.save(shown, cx));
            }),
        );
        Some(answers)
    }

    /// The page is not shown: drop the footer's snapshot, so a return to the page never reuses one the window
    /// presented before the user left it.
    pub(crate) fn clear_footer(&mut self) {
        self.save_frame.clear();
    }

    /// Discard what the footer showed: every choice back as stored, untouched, so pushes move them again. Nothing
    /// while a save is out (it holds the drafts) or once the drafts no longer describe `shown` (an edit since the
    /// footer was drawn stays for a fresh action). The reason a save was refused goes with the choices it was about;
    /// an earlier save's outcome line stays, since it still describes what the host received.
    fn discard(
        &mut self,
        shown: &HostCredentialsView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.saving || &self.drafted() != shown {
            return;
        }
        let Some(stored) = self.stored(cx) else {
            return;
        };
        self.reload(&stored, window, cx);
        self.error = None;
        self.refused.clear(SAVE);
        cx.notify();
    }

    /// Whether the user changed a choice and the drafts no longer match what the host has stored, which makes the
    /// dialog ask before a dismissal discards them (R-DBKX9). A choice touched and put back as stored is not unsaved,
    /// and neither is anything once the registry no longer lists the host (the dialog then closes as its subject goes).
    pub(crate) fn unsaved(&self, cx: &App) -> bool {
        self.touched()
            && self
                .stored(cx)
                .is_some_and(|stored| stored != self.drafted())
    }

    /// A close can lose typing even when the selection matches storage. None keeps the URL
    /// for a switch back to API endpoint, and the saved choice omits surrounding whitespace.
    pub(super) fn has_url_edits(&self) -> bool {
        Agent::ALL.into_iter().any(|agent| {
            let url = &self.agent(agent).url;
            url.draft().is_touched() && url.draft().value() != url.stored().unwrap_or_default()
        })
    }

    /// The selection the drafts describe, for tests that check what a push or a choice left without reading the
    /// controls' painted text.
    #[cfg(test)]
    pub(crate) fn drafted_for_test(&self) -> HostCredentialsView {
        self.drafted()
    }

    /// Claude Code's (`codex` false) or Codex's URL field, for tests that type into it and must know the keys reach it.
    #[cfg(test)]
    pub(crate) fn url_input_for_test(&self, codex: bool) -> TextInputState {
        let agent = if codex { Agent::Codex } else { Agent::Claude };
        self.agent(agent).url.input().clone()
    }

    /// The registry can change before the observer gets to update the drafts. Check it directly on a press.
    fn listed<'a>(&self, cx: &'a App) -> Option<&'a HostView> {
        session::current_store(cx)?
            .read(cx)
            .collections()
            .get::<HostView>(&HostView::key(self.host))
    }

    /// The host's choices as the store holds them now; `None` once the registry stopped listing it. A host the helm
    /// sends without choices (never an ordinary SSH host from a current helm) reads as all None.
    fn stored(&self, cx: &App) -> Option<HostCredentialsView> {
        Some(self.listed(cx)?.credentials.clone().unwrap_or_default())
    }

    /// The store changed: each untouched draft takes the host's pushed choice, a touched one keeps the user's
    /// (R-67WK1). While a save is out the drafts stay the ones being saved, but even then a change of identity
    /// invalidates the form. The push can arrive before the reply, so a save that settles without reloading the drafts
    /// runs this again ([`Self::catch_up`]).
    ///
    /// Every push redraws, whether or not a draft moved. A push can change the stored choices while moving no draft (a
    /// URL follows through its own field and reports no change; a touched draft ignores the push), yet Save's busy look
    /// and [`Self::error`] read them (R-7P3DR). Telling such a push apart would need a copy of the stored choices, and
    /// the section keeps none: the store is the one place they live (R-H800G).
    fn pushed(&mut self, store: &Entity<HelmStore>, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let Some(view) = store
            .read(cx)
            .collections()
            .get::<HostView>(&HostView::key(self.host))
        else {
            return;
        };
        let stored = view.credentials.clone().unwrap_or_default();
        if !self.identity_changed && view.identity != self.expected_identity {
            self.identity_changed = true;
            self.refused = Refused::default();
        }
        if self.saving {
            return;
        }
        // A reason showing now is about the choices the user made. A draft this push moves was not their doing, so
        // the reason is re-paired with the drafts as they end up rather than hidden (see [`Self::error`]).
        let showing = self.error(cx).is_some();
        self.github
            .follow(stored.github_token_credential.clone().unwrap_or_default());
        for agent in Agent::ALL {
            let endpoint = agent.stored(&stored);
            let draft = EndpointDraft::of(endpoint);
            let fields = self.agent_mut(agent);
            fields.mode.follow(AgentMode::of(endpoint.is_some()));
            fields.token.follow(draft.token_credential);
            fields.url.follow(&draft.base_url, window, cx);
        }
        if showing {
            let now = self.drafted();
            if let Some((_, about)) = self.error.as_mut() {
                *about = now;
            }
        }
    }

    /// Bring the untouched drafts up to the store's choices now, as a push would: what a save that settled without a
    /// reload owes the pushes it held back while it was out (R-VJ0D4).
    fn catch_up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(store) = session::current_store(cx) {
            self.pushed(&store, window, cx);
        }
    }

    /// Every draft afresh from `stored`, untouched: what a done save leaves, the helm now holding exactly these.
    fn reload(
        &mut self,
        stored: &HostCredentialsView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.github = Draft::load(stored.github_token_credential.clone().unwrap_or_default());
        for agent in Agent::ALL {
            let endpoint = agent.stored(stored);
            let draft = EndpointDraft::of(endpoint);
            let fields = self.agent_mut(agent);
            fields.mode = Draft::load(AgentMode::of(endpoint.is_some()));
            fields.token = Draft::load(draft.token_credential);
            fields.url.reload(Some(draft.base_url), window, cx);
        }
    }

    /// Whether any choice was changed by the user since it was loaded or last saved.
    fn touched(&self) -> bool {
        self.github.is_touched()
            || Agent::ALL.iter().any(|&agent| {
                let fields = self.agent(agent);
                fields.mode.is_touched()
                    || fields.token.is_touched()
                    || fields.url.draft().is_touched()
            })
    }

    /// `agent`'s choice as the drafts hold it, in the helm's view shape: its endpoint (URL trimmed, possibly blank)
    /// when its mode is API endpoint, nothing for None, whatever its endpoint fields hold.
    fn drafted_endpoint(&self, agent: Agent) -> Option<EndpointView> {
        let fields = self.agent(agent);
        (*fields.mode.value() == AgentMode::Endpoint).then(|| EndpointView {
            base_url: fields.url.draft().value().trim().to_owned(),
            token_credential: Some(fields.token.value().clone()).filter(|name| !name.is_empty()),
        })
    }

    /// The whole selection the drafts describe, in the helm's view shape, which is what Save compares with the stored
    /// choices to tell whether there is anything to save.
    fn drafted(&self) -> HostCredentialsView {
        HostCredentialsView {
            claude: self.drafted_endpoint(Agent::Claude),
            codex: self.drafted_endpoint(Agent::Codex),
            github_token_credential: Some(self.github.value().clone())
                .filter(|name| !name.is_empty()),
        }
    }

    /// The request body for the shown selection, or the first problem the user can fix here: an API endpoint with no
    /// base URL, or what the helm's own selection check refuses ([`check_credential_selections`], run again there).
    fn to_save(&self, shown: &HostCredentialsView) -> Result<SaveHostCredentials, String> {
        let endpoint = |agent: Agent| -> Result<_, String> {
            let Some(endpoint) = agent.stored(shown) else {
                return Ok(None);
            };
            EndpointDraft::of(Some(endpoint))
                .to_save()
                .map(Some)
                .ok_or_else(|| agent.needs_url().to_owned())
        };
        let save = SaveHostCredentials {
            expected_identity: self.expected_identity.clone(),
            claude: endpoint(Agent::Claude)?,
            codex: endpoint(Agent::Codex)?,
            github_token_credential: shown.github_token_credential.clone(),
        };
        check_credential_selections(
            save.claude.as_ref(),
            save.codex.as_ref(),
            save.github_token_credential.as_deref(),
        )?;
        Ok(save)
    }

    /// `PUT /api/hosts/{id}/credentials` with `body`, a save on the host's key.
    fn command(&self, body: &SaveHostCredentials) -> Result<Command, PathError> {
        Ok(Command::new(
            Work::Save,
            Method::Put,
            ApiPath::api(&["hosts", &HostView::key(self.host), "credentials"])?,
            serde_json::to_value(body).ok(),
            "PUT /api/hosts/[host]/credentials",
        ))
    }

    /// The same checks make Save busy at draw time and refuse a press that beats the redraw. The catalog is not one of
    /// them (see the module docs).
    fn can_save(&self, selection: &HostCredentialsView, cx: &App) -> bool {
        !self.saving
            && !self.identity_changed
            && self.listed(cx).is_some_and(|view| {
                view.identity == self.expected_identity
                    && view
                        .credentials
                        .as_ref()
                        .is_some_and(|stored| stored != selection)
            })
    }

    /// Save the selection the user saw. An edit or push since then can veto the press (R-2TZ5M).
    fn save(&mut self, shown: &HostCredentialsView, cx: &mut Context<Self>) {
        if !self.can_save(shown, cx) || &self.drafted() != shown {
            return;
        }
        let body = match self.to_save(shown) {
            Ok(body) => body,
            Err(problem) => {
                self.error = Some((HostText::from_host(problem), shown.clone()));
                self.saved = None;
                // This press's outcome is the form's refusal; an earlier busy line no longer describes it.
                self.refused.clear(SAVE);
                cx.notify();
                return;
            }
        };
        let command = match self.command(&body) {
            Ok(command) => command,
            Err(error) => {
                tracing::debug!(?error, "host credentials save not built");
                return;
            }
        };
        let Some(operations) = session::current_operations(cx) else {
            return;
        };
        let (section, window) = (cx.weak_entity(), self.window);
        let started = operations.update(cx, |operations, cx| {
            operations.start(
                &OpKey::host(&HostView::key(self.host)),
                command,
                cx,
                move |settled, cx| {
                    let outcome = settled.outcome.clone();
                    let _ = window.update(cx, |_, window, cx| {
                        let _ =
                            section.update(cx, |section, cx| section.settled(outcome, window, cx));
                    });
                },
            )
        });
        self.refused.record(SAVE, &started);
        match started {
            Ok(()) => {
                self.saving = true;
                self.error = None;
                self.saved = None;
                for agent in Agent::ALL {
                    self.agent(agent).url.input().set_read_only(true, cx);
                }
            }
            Err(not_started) => {
                // The busy line `record` just placed is this press's outcome; an earlier reason no longer is.
                if matches!(not_started, NotStarted::Busy(_)) {
                    self.error = None;
                }
                tracing::debug!(?not_started, "host credentials not saved");
            }
        }
        cx.notify();
    }

    /// A committed save reloads the choices even if delivery failed. A refusal keeps the touched drafts for correction
    /// and lets the untouched ones catch up with what was pushed while the save was out; its reason is paired with the
    /// drafts as they stand after that.
    fn settled(&mut self, outcome: Outcome, window: &mut Window, cx: &mut Context<Self>) {
        self.saving = false;
        for agent in Agent::ALL {
            self.agent(agent).url.input().set_read_only(false, cx);
        }
        match outcome {
            Outcome::Done(body) => {
                let reply =
                    body.and_then(|body| serde_json::from_value::<SavedHostCredentials>(body).ok());
                let (stored, delivery) = match reply {
                    Some(reply) => (reply.host.credentials.unwrap_or_default(), reply.delivery),
                    // Done establishes the save. The push can recover the choices (R-6XCCZ), but it has
                    // no receipt for this save, even if it shows a connected host with no warning.
                    None => (
                        self.stored(cx).unwrap_or_default(),
                        HostCredentialDelivery::Unconfirmed,
                    ),
                };
                self.reload(&stored, window, cx);
                self.saved = Some(match delivery {
                    HostCredentialDelivery::Confirmed => Saved::Sent,
                    HostCredentialDelivery::Offline => Saved::Offline,
                    HostCredentialDelivery::Unconfirmed => Saved::Unconfirmed,
                    HostCredentialDelivery::Failed(reason) => {
                        Saved::Warning(HostText::from_host(reason))
                    }
                });
            }
            Outcome::Refused(refusal) => {
                self.catch_up(window, cx);
                self.error = Some((refusal.words, self.drafted()));
            }
            // The route answers at once and never with 202; nothing is known to have been saved yet, so the drafts
            // are left as a refusal leaves them.
            Outcome::Accepted(_) => self.catch_up(window, cx),
        }
        cx.notify();
    }

    /// The GitHub picker or `agent`'s token picker chose `name` (empty for None). Ignored while a save is out.
    fn pick(&mut self, agent: Option<Agent>, name: String, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        let draft = match agent {
            None => &mut self.github,
            Some(agent) => &mut self.agent_mut(agent).token,
        };
        let _ = draft.edit(name);
        self.saved = None;
        cx.notify();
    }

    /// `agent`'s mode choice. Ignored while a save is out.
    fn choose_mode(&mut self, agent: Agent, mode: AgentMode, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        let _ = self.agent_mut(agent).mode.edit(mode);
        self.saved = None;
        cx.notify();
    }

    /// Why the last Save did not save, while it still applies: the drafts describe the selection it was about (the
    /// user's edits change that, a push that moves an untouched draft does not, see [`Self::pushed`]) and differ from
    /// the stored choices (once the host holds them there is nothing left to save, and Save is busy). A host the
    /// registry no longer lists has no stored choices to compare, so the reason stays.
    fn error(&self, cx: &App) -> Option<&HostText> {
        let drafted = self.drafted();
        let stored = self.stored(cx);
        self.error
            .as_ref()
            .filter(|(_, about)| *about == drafted && stored.as_ref() != Some(&drafted))
            .map(|(reason, _)| reason)
    }

    /// A label over a control, as Settings captions a field in a card ([`card::caption`]).
    fn label(text: &'static str, cx: &App) -> Div {
        card::caption(text, false, theme::palette(cx))
    }

    /// A picker with its label over it and its missing line under it.
    fn picker_group(
        &self,
        pick: &Pick,
        agent: Option<Agent>,
        chosen: &str,
        cx: &Context<Self>,
    ) -> Div {
        let weak = cx.weak_entity();
        let select = named_credentials::picker(
            pick,
            &self.catalog,
            chosen,
            self.saving,
            move |name, _, cx| {
                let _ = weak.update(cx, |section, cx| section.pick(agent, name, cx));
            },
        );
        div()
            .flex()
            .flex_col()
            .gap(px(GROUP_GAP))
            .min_w_0()
            .child(Self::label(pick.label, cx))
            .child(select)
            .children(named_credentials::missing_line(
                pick,
                &self.catalog,
                chosen,
                cx,
            ))
    }

    /// One agent's block: its name, its mode choice, the API endpoint's URL and token when that is chosen, and its
    /// help.
    fn agent_block(&self, agent: Agent, cx: &Context<Self>) -> AnyElement {
        let words = agent.words();
        let fields = self.agent(agent);
        let weak = cx.weak_entity();
        let modes = AgentMode::OPTIONS
            .into_iter()
            .fold(
                RadioGroup::new(
                    words.mode_id,
                    words.mode,
                    HoverHelp::tooltip(words.mode),
                    Role::RadioGroup,
                ),
                |group, (mode, text, help)| {
                    group.option(RadioOption::new(text, HoverHelp::tooltip(help), mode))
                },
            )
            .chosen(Some(*fields.mode.value()))
            .disabled(self.saving)
            .on_change(move |&mode, _, cx| {
                let _ = weak.update(cx, |section, cx| section.choose_mode(agent, mode, cx));
            });
        let endpoint = (*fields.mode.value() == AgentMode::Endpoint).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(GROUP_GAP * 2.))
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(GROUP_GAP))
                        .min_w_0()
                        .child(Self::label(words.url, cx))
                        .child(
                            div()
                                .w_full()
                                .debug_selector(move || words.url_id.to_owned())
                                .child(
                                    TextInput::new(
                                        words.url_id,
                                        fields.url.input(),
                                        words.url,
                                        HoverHelp::tooltip("The endpoint's base URL"),
                                    )
                                    .monospace(),
                                ),
                        ),
                )
                .child(self.picker_group(&words.token, Some(agent), fields.token.value(), cx))
                .children(match agent {
                    Agent::Claude => Some(named_credentials::claude_endpoint_warning(cx)),
                    Agent::Codex => None,
                })
        });
        div()
            .id(words.id)
            .role(Role::Group)
            .aria_label(words.label)
            .flex()
            .flex_col()
            .gap(px(GROUP_GAP * 2.))
            .min_w_0()
            .child(Self::label(words.label, cx))
            .child(div().flex().child(modes))
            .children(endpoint)
            .child(help(words.help, theme::palette(cx)))
            .into_any_element()
    }

    /// Only suggest reconnecting the host the user opened. A frozen form can still
    /// show a save result for the previous installation (R-KRECB). The footer
    /// qualifies its advice because delivery can finish after the reply (R-VGMBW).
    fn retry_advice(&self, cx: &App, advice: &'static str) -> &'static str {
        if !self.identity_changed
            && self
                .listed(cx)
                .is_some_and(|view| matches!(view.state, HostStateView::Connected { .. }))
        {
            advice
        } else {
            ""
        }
    }

    /// The footer describes one attempt. The live warning can cover other credentials
    /// or a later attempt, so only suppress an exact duplicate while the footer shows it.
    fn standing_warning(&self, cx: &App) -> Option<HostSentence> {
        if self.saving || self.identity_changed {
            return None;
        }
        let reason = self.listed(cx)?.credential_warning.as_deref()?;
        if !self.touched()
            && matches!(&self.saved, Some(Saved::Warning(saved)) if saved.raw() == reason)
        {
            return None;
        }
        Some(
            HostSentence::new("host-credentials-warning-text")
                .text("Credentials not delivered: ")
                .host(&HostText::from_host(reason))
                .text(self.retry_advice(
                    cx,
                    "\nChoose Retry from this host's menu in the main window's Hosts panel to reconnect and try sending the credentials again.",
                )),
        )
    }

    /// What the last press of Save said, which the dialog pins in its footer's notices while this page is shown
    /// rather than at the end of a page the user may have scrolled away from. A save can commit before first contact
    /// records the identity, yet the push can beat the reply. Keep the result of that save separate from the
    /// instruction to reopen the form before making further changes.
    ///
    /// The form freezes both when a known host is replaced and when a host reports its first ID, and the words tell the
    /// two apart: claiming a replacement when a new host merely came online is a false alarm about its identity.
    pub(crate) fn outcome_lines(&self, cx: &App) -> Vec<AnyElement> {
        let palette = theme::palette(cx);
        let line = |id: &'static str, role: Role, ink| {
            div()
                .id(id)
                .debug_selector(move || id.to_owned())
                .role(role)
                .w_full()
                .text_size(metrics::TEXT_SM)
                .line_height(px(super::HELP_LINE_HEIGHT))
                .text_color(ink)
        };
        let mut lines = Vec::new();
        let shown = self
            .saved
            .as_ref()
            .filter(|_| !self.saving && !self.touched());
        let error = self.error(cx);
        let refused = error.is_some();
        if refused || self.identity_changed {
            let mut sentence = HostSentence::new("host-credentials-error-text");
            sentence = match error {
                Some(reason) => sentence.host(reason),
                // The form froze because the host has an ID now, but only a host that had one before was replaced.
                None => sentence.text(if self.expected_identity.is_some() {
                    "This host was replaced or reinstalled while settings were open."
                } else {
                    super::FIRST_CONTACT
                }),
            };
            // Even an unrelated refusal can arrive after the identity push. The form still needs reopening.
            if self.identity_changed {
                // The helm may refuse a save because of the first contact itself, saying that the identity changed, and
                // that alone would read like a replacement.
                if refused && self.expected_identity.is_none() {
                    sentence = sentence.text(" ").text(super::FIRST_CONTACT);
                }
                sentence = sentence.text(if shown.is_some() {
                    " Reopen Host settings to review the current credentials."
                } else if self.expected_identity.is_some() {
                    " Reopen Host settings to configure credentials for the current host."
                } else {
                    // "The current host" would suggest that there had been another one.
                    " Reopen Host settings to configure its credentials."
                });
            }
            lines.push(
                line(
                    "host-credentials-error",
                    Role::Alert,
                    theme::color(palette.danger),
                )
                .aria_label(sentence.accessible_name())
                .child(sentence)
                .into_any_element(),
            );
        }
        lines.extend(self.refused.line(SAVE, |id, words| {
            div()
                .id(ElementId::Name(SharedString::from(id.clone())))
                .debug_selector(move || id)
                .role(Role::Alert)
                .aria_label(words)
                .text_size(metrics::TEXT_SM)
                .line_height(px(super::HELP_LINE_HEIGHT))
                .text_color(theme::color(palette.danger))
                .child(words)
                .into_any_element()
        }));
        let status = |words: &'static str| {
            line(
                "host-credentials-saved",
                Role::Status,
                theme::color(palette.fg_1),
            )
            .aria_label(words)
            .child(words)
            .into_any_element()
        };
        match shown {
            Some(Saved::Sent) => lines.push(status(
                match (self.identity_changed, &self.expected_identity) {
                    (true, Some(_)) => "Saved and delivered before the host changed.",
                    (true, None) => "Credentials saved and delivered.",
                    (false, _) => "Credentials saved and sent to this host",
                },
            )),
            Some(Saved::Offline) => lines.push(status(if self.identity_changed {
                "Credentials saved. The host was offline, so this save sent nothing."
            } else {
                "Credentials saved. Farhelm will send them when this host connects."
            })),
            Some(Saved::Unconfirmed) => {
                lines.push(status(
                    "Credentials saved, but delivery to the host couldn't be confirmed.",
                ));
            }
            Some(Saved::Warning(reason)) => {
                let sentence = HostSentence::new("host-credentials-undelivered-text")
                    .text("Credentials saved, but delivery couldn't be confirmed (")
                    .host(reason)
                    .text(").")
                    .text(self.retry_advice(
                        cx,
                        "\nIf Hosts in the main window shows “Credentials not delivered”, choose Retry from this host's menu to reconnect and try sending the credentials again.",
                    ));
                lines.push(
                    line(
                        "host-credentials-undelivered",
                        Role::Status,
                        theme::color(palette.warn_bright),
                    )
                    .aria_label(sentence.accessible_name())
                    .child(sentence)
                    .into_any_element(),
                );
            }
            None => {}
        }
        lines
    }
}

impl Render for HostCredentialsSection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let weak = cx.weak_entity();
        let catalog = self.catalog.state(
            CatalogIds {
                loading: "host-credentials-loading",
                error: "host-credentials-load-error",
                retry: "host-credentials-retry",
            },
            self.saving,
            move |cx| {
                let _ = weak.update(cx, |section, cx| {
                    Catalog::read(section, |section| &mut section.catalog, cx)
                });
            },
            cx,
        );
        let github = self
            .picker_group(&GITHUB, None, self.github.value(), cx)
            .child(
                help(GITHUB_HELP, palette)
                    .id("host-credentials-github-help")
                    .role(Role::Note)
                    .aria_label(GITHUB_HELP),
            );
        // The intro, any standing delivery warning and the catalog status lead the card; each choice is a row of its own.
        let words: SharedString = if self.identity_changed {
            INTRO.into()
        } else {
            format!("{INTRO} {OFFLINE_HELP}").into()
        };
        let intro = div()
            .flex()
            .flex_col()
            .gap(px(GROUP_GAP))
            .min_w_0()
            .child(
                help(words.clone(), palette)
                    .id("host-credentials-intro")
                    .role(Role::Note)
                    .aria_label(words),
            )
            .children(self.standing_warning(cx).map(|sentence| {
                div()
                    .id("host-credentials-warning")
                    .role(Role::Status)
                    .aria_label(sentence.accessible_name())
                    .w_full()
                    .text_size(metrics::TEXT_SM)
                    .line_height(px(super::HELP_LINE_HEIGHT))
                    .text_color(theme::color(palette.warn_bright))
                    .child(sentence)
            }))
            .children(catalog);
        let rows = [intro.into_any_element(), github.into_any_element()]
            .into_iter()
            .chain(Agent::ALL.map(|agent| self.agent_block(agent, cx)));
        // Save is the dialog footer's ([`Self::footer_answers`]), and so is what a press of it said
        // ([`Self::outcome_lines`], in the footer's notices).
        div()
            .id("host-credentials")
            .flex()
            .flex_col()
            .gap(px(super::SECTION_GAP))
            .w_full()
            .min_w_0()
            .child(card::rows(rows, cx))
    }
}
