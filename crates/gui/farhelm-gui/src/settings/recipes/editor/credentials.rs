//! The recipe editor's credential choices: the GitHub token, and each agent's None or API endpoint with the endpoint's
//! base URL and token, chosen by name from the helm's credential catalog.
//!
//! R-CNNSD (the endpoint picker "offers None and endpoint-token names, None being an explicit choice, and keeps the
//! selected name across URL changes. It points to Settings → Credentials for entering or replacing values. An
//! unavailable draft choice stays visible until the user chooses another or None; it cannot be saved as a missing
//! reference"), R-4GJDX (each agent's recipe credential choice is None or API endpoint), R-R7KJH (switching modes
//! retains the endpoint draft but saves only the selected choice) and R-15CW7 (the GitHub block).
//! Ported from the old editor's GitHub and Agents blocks, its `CredentialPicker` and `EndpointFields`
//! (`tensorlake/recipe_editor.rs` at reference commit `24bc0580`), with their words. Here's the TLDR of its rules:
//!
//! - **Names, never values.** A recipe stores only credential names; each picker offers None and the catalog's names
//!   of its kind, and nothing here sees a secret.
//! - **The endpoint keeps its draft.** An agent's endpoint URL and token and its mode are separate fields that switching
//!   modes never clears; the draft model sends only the selected mode's choice ([`super::draft`]).
//! - **The catalog is read as the editor opens and as its page is shown again.** The catalog is not pushed, so the
//!   editor reads `GET /api/credentials` when it opens. The help here sends the user to Settings → Credentials, so an
//!   editor left open in Settings reads it again whenever Recipes is shown (R-C5M7F): a credential added or removed
//!   there shows, and the draft and its chosen names stay as they are. In Add host, which has no pages to return to,
//!   the editor reads it once.
//!
//! The catalog read with its loading and Retry lines, the picker with its "(unavailable)" choice, the endpoint
//! draft and mode and the Claude Code warning are shared with Host settings ([`crate::settings::named_credentials`],
//! R-8SJ0X). The recipe editor keeps its own delivery advice, layout and save.

use farhelm_proto::LaunchHarness;
use farhelm_proto::credentials::CredentialKind;
use gpui::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::{Editor, Input, caption, field, label};
use crate::components::{HoverHelp, RadioGroup, RadioOption};
use crate::settings::named_credentials::{
    self, AgentMode, Catalog, CatalogIds, ENDPOINT_MISSING, EndpointDraft, GITHUB_MISSING,
};
use crate::settings::recipes::draft::Draft;
use crate::settings::{
    card,
    choices::{self, LABEL_GAP},
};
use crate::theme::{self, metrics};

/// The endpoint URL's placeholder, the old one.
const URL_PLACEHOLDER: &str = "http://127.0.0.1:8080";

/// One of the two agents a recipe authenticates, as the draft model has a field set for each. Its words are the old
/// editor's, which named Claude Code in full where it labelled a field and "Claude" in the group and login names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Agent {
    Claude,
    Codex,
}

/// What one agent's block shows and how its picker's lines read.
struct AgentWords {
    /// The agent's product name ("Claude Code"), over its mode choice and in its endpoint fields' labels.
    label: &'static str,
    /// The element ids' stem ("recipe-claude").
    id: &'static str,
    /// The block's accessible name and its mode choice's.
    group: &'static str,
    mode: &'static str,
    /// The endpoint group's name, its URL field's and its token picker's labels, and the token picker's element id.
    endpoint: &'static str,
    url: &'static str,
    token: &'static str,
    token_id: &'static str,
    /// The help under the block.
    help: &'static str,
}

impl Agent {
    const ALL: [Agent; 2] = [Agent::Claude, Agent::Codex];

    /// The Settings editor uses the same mark as sessions of the agent whose sign-in it configures.
    fn harness(self) -> LaunchHarness {
        match self {
            Self::Claude => LaunchHarness::Claude,
            Self::Codex => LaunchHarness::Codex,
        }
    }

    fn words(self) -> AgentWords {
        match self {
            Agent::Claude => AgentWords {
                label: "Claude Code",
                id: "recipe-claude",
                group: "Claude authentication",
                mode: "Claude authentication mode",
                endpoint: "Claude Code endpoint",
                url: "Claude Code base URL",
                token: "Claude Code endpoint token",
                token_id: "recipe-claude-token",
                help: "Applies to new Claude Code sessions and terminals. If you change or remove the endpoint, \
                       the change takes effect when an existing sandbox or container next connects. \
                       Then start or restart a session, or open a new terminal.",
            },
            Agent::Codex => AgentWords {
                label: "Codex",
                id: "recipe-codex",
                group: "Codex authentication",
                mode: "Codex authentication mode",
                endpoint: "Codex endpoint",
                url: "Codex base URL",
                token: "Codex endpoint token",
                token_id: "recipe-codex-token",
                help: "Applies to new Codex sessions. If you change or remove the endpoint, the change takes effect \
                       when an existing sandbox or container next connects. Then start or restart a session.",
            },
        }
    }

    /// The draft's fields for this agent: its endpoint and mode.
    fn of(self, draft: &Draft) -> (&EndpointDraft, AgentMode) {
        match self {
            Agent::Claude => (&draft.claude, draft.claude_mode),
            Agent::Codex => (&draft.codex, draft.codex_mode),
        }
    }
}

/// One agent's part of the draft, as [`Choices::drafted`] reads it from the form: the editor spreads it over the
/// draft's per-agent fields.
pub(super) struct AgentDraft {
    pub(super) endpoint: EndpointDraft,
    pub(super) mode: AgentMode,
}

/// One agent's drafts: its mode and its endpoint's fields, kept whatever the mode.
pub(super) struct AgentChoice {
    mode: AgentMode,
    url: Input,
    /// The endpoint token's name, empty for None.
    token: String,
}

/// The editor's credential choices and the catalog they are chosen from (see the module docs).
pub(super) struct Choices {
    /// The credential catalog the pickers offer, as last read (the module docs).
    catalog: Catalog,
    /// The GitHub token's name, empty for None.
    github: String,
    /// Claude's and Codex's choices.
    claude: AgentChoice,
    codex: AgentChoice,
}

impl Choices {
    /// The choices `baseline` holds, with nothing read yet.
    pub(super) fn new(baseline: &Draft, window: &mut Window, cx: &mut Context<Editor>) -> Self {
        let agent = |agent: Agent, window: &mut Window, cx: &mut Context<Editor>| {
            let (endpoint, mode) = agent.of(baseline);
            AgentChoice {
                mode,
                url: Input::placeholder(&endpoint.base_url, URL_PLACEHOLDER, window, cx),
                token: endpoint.token_credential.clone(),
            }
        };
        Choices {
            catalog: Catalog::default(),
            github: baseline.github_token_credential.clone(),
            claude: agent(Agent::Claude, window, cx),
            codex: agent(Agent::Codex, window, cx),
        }
    }

    /// `agent`'s choices: a named field per agent, so no table order can pair an agent with the other's choices.
    fn agent(&self, agent: Agent) -> &AgentChoice {
        match agent {
            Agent::Claude => &self.claude,
            Agent::Codex => &self.codex,
        }
    }

    /// `agent`'s choices, for a pick or a mode choice to change.
    fn agent_mut(&mut self, agent: Agent) -> &mut AgentChoice {
        match agent {
            Agent::Claude => &mut self.claude,
            Agent::Codex => &mut self.codex,
        }
    }

    /// The GitHub token's name as chosen, empty for None.
    pub(super) fn github(&self) -> String {
        self.github.clone()
    }

    /// `agent`'s choices as the draft holds them: every mode's field, whatever the mode.
    pub(super) fn drafted(&self, agent: Agent, cx: &App) -> AgentDraft {
        let choice = self.agent(agent);
        AgentDraft {
            endpoint: EndpointDraft {
                base_url: choice.url.text(cx),
                token_credential: choice.token.clone(),
            },
            mode: choice.mode,
        }
    }

    /// The endpoint URL fields, for locking them while a save is out.
    pub(super) fn inputs(&self) -> impl Iterator<Item = &Input> {
        [&self.claude.url, &self.codex.url].into_iter()
    }

    /// `agent`'s endpoint URL field, for tests that type into it.
    #[cfg(test)]
    pub(super) fn url(&self, agent: Agent) -> &Input {
        &self.agent(agent).url
    }
}

/// Which picker: the GitHub token's, or one agent's endpoint token's. It says what the picker is called, which kind of
/// credential it offers, and what its choice changes.
#[derive(Clone, Copy)]
enum Pick {
    Github,
    Token(Agent),
}

impl Pick {
    fn words(self) -> named_credentials::Pick {
        match self {
            Pick::Github => named_credentials::Pick {
                id: "recipe-github",
                label: "GitHub token",
                kind: CredentialKind::GithubToken,
                missing: GITHUB_MISSING,
            },
            Pick::Token(agent) => {
                let words = agent.words();
                named_credentials::Pick {
                    id: words.token_id,
                    label: words.token,
                    kind: CredentialKind::EndpointToken,
                    missing: ENDPOINT_MISSING,
                }
            }
        }
    }
}

impl Editor {
    /// Read the credential catalog (the module docs); its answer replaces what the pickers offer.
    pub(in crate::settings::recipes) fn read_credentials(&mut self, cx: &mut Context<Self>) {
        Catalog::read(self, |editor| &mut editor.choices.catalog, cx);
    }

    /// A picker chose `name` (empty for None).
    fn pick(&mut self, pick: Pick, name: String, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        match pick {
            Pick::Github => self.choices.github = name,
            Pick::Token(agent) => self.choices.agent_mut(agent).token = name,
        }
        cx.notify();
    }

    /// An agent's mode choice.
    fn choose_mode(&mut self, agent: Agent, mode: AgentMode, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        self.choices.agent_mut(agent).mode = mode;
        cx.notify();
    }

    /// One picker (`CredentialPicker`): its label over a select of None and the catalog's names of its kind, `chosen`
    /// kept visible when the catalog lacks it, and the picker's missing line under it then. Unavailable until the
    /// catalog is read and while a save is out.
    fn picker(&self, pick: Pick, chosen: &str, cx: &Context<Self>) -> AnyElement {
        let saved = match pick {
            Pick::Github => &self.baseline.github_token_credential,
            Pick::Token(agent) => &agent.of(&self.baseline).0.token_credential,
        };
        let words = pick.words();
        let weak = cx.weak_entity();
        let select = named_credentials::picker(
            &words,
            &self.choices.catalog,
            chosen,
            self.busy(),
            move |name, _, cx| {
                let _ = weak.update(cx, |editor, cx| editor.pick(pick, name, cx));
            },
        );
        div()
            .flex()
            .flex_col()
            .gap(px(LABEL_GAP))
            .w_full()
            .min_w_0()
            .child(label(
                words.label,
                self.host.has_back() && chosen != saved,
                cx,
            ))
            .child(select)
            .children(named_credentials::missing_line(
                &words,
                &self.choices.catalog,
                chosen,
                cx,
            ))
            .into_any_element()
    }

    /// The catalog's loading line, or its failure with Retry loading credentials, above the pickers.
    fn catalog_state(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let weak = cx.weak_entity();
        self.choices.catalog.state(
            CatalogIds {
                loading: "recipe-credentials-loading",
                error: "recipe-credentials-error",
                retry: "recipe-credentials-retry",
            },
            self.busy(),
            move |cx| {
                let _ = weak.update(cx, |editor, cx| editor.read_credentials(cx));
            },
            cx,
        )
    }

    /// One agent's block: its name, its mode choice, and the chosen mode's fields, then its help.
    fn agent_block(&self, agent: Agent, cx: &Context<Self>) -> AnyElement {
        let words = agent.words();
        let choice = self.choices.agent(agent);
        let (saved_endpoint, saved_mode) = agent.of(&self.baseline);
        let weak = cx.weak_entity();
        let modes = AgentMode::OPTIONS
            .into_iter()
            .fold(
                RadioGroup::new(
                    format!("{}-mode", words.id),
                    words.mode,
                    HoverHelp::tooltip(words.mode),
                    Role::RadioGroup,
                ),
                |group, (mode, text, help)| {
                    group.option(RadioOption::new(text, HoverHelp::tooltip(help), mode))
                },
            )
            .chosen(Some(choice.mode))
            .disabled(self.busy())
            .on_change(move |&mode, _, cx| {
                let _ = weak.update(cx, |editor, cx| editor.choose_mode(agent, mode, cx));
            });
        let in_settings = self.host.has_back();
        let modes = if in_settings {
            modes.small_segments().fit_words(true)
        } else {
            modes
        };
        let fields = match choice.mode {
            AgentMode::None => None,
            AgentMode::Endpoint => Some(
                div()
                    .id(SharedString::from(format!("{}-endpoint", words.id)))
                    .role(Role::Group)
                    .aria_label(words.endpoint)
                    .flex()
                    .flex_col()
                    .gap(px(LABEL_GAP))
                    .child(field(
                        words.url,
                        format!("{}-url", words.id),
                        &choice.url,
                        "Endpoint base URL (can point to a tunnel port, such as http://127.0.0.1:8080)",
                        true,
                        self.host.has_back() && choice.url.text(cx) != saved_endpoint.base_url,
                        cx,
                    ))
                    .child(self.picker(Pick::Token(agent), &choice.token, cx))
                    .children(match agent {
                        Agent::Claude => Some(named_credentials::claude_endpoint_warning(cx)),
                        Agent::Codex => None,
                    })
                    .into_any_element(),
            ),
        };
        let name = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .children(in_settings.then(|| card::agent_mark(agent.harness(), cx)))
            .child(
                crate::settings::editing::caption(
                    words.label,
                    (in_settings && choice.mode != saved_mode).then(|| theme::palette(cx)),
                )
                .text_size(metrics::TEXT_MD)
                .text_color(theme::color(theme::palette(cx).fg_0)),
            );
        let mode = div().flex().child(modes);
        let (name, mode) = if in_settings {
            (name.flex_wrap().child(mode), None)
        } else {
            (name, Some(mode))
        };
        div()
            .id(SharedString::from(words.id))
            .role(Role::Group)
            .aria_label(words.group)
            .flex()
            .flex_col()
            .gap(px(LABEL_GAP))
            .child(name)
            .children(mode)
            .children(fields)
            .child(choices::help(words.help, cx))
            .into_any_element()
    }

    /// The GitHub and Agents blocks, under the tunnels, with the catalog's state above them.
    pub(super) fn credential_blocks(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let mut blocks = self.catalog_state(cx);
        let in_settings = self.host.has_back();
        let group = |title, block| {
            let heading = if in_settings {
                card::heading(title, None, None, cx)
            } else {
                caption(title, cx)
            };
            super::editor_group(heading, block, in_settings, cx).into_any_element()
        };
        blocks.push(
            group("GitHub", div()
                .flex()
                .flex_col()
                .gap(px(LABEL_GAP))
                .child(self.picker(Pick::Github, &self.choices.github, cx))
                .child(choices::help(
                    "Sessions get this token as GH_TOKEN, and Git uses it for github.com over HTTPS, including fresh \
                     checkouts of private repositories. Add or replace tokens in Settings → Credentials. A change to \
                     this selection takes effect when an existing sandbox or container next connects. Then restart \
                     agent sessions and open new terminal tabs.",
                    cx,
                ))
            ),
        );
        blocks.push(
            group("Agents", div()
                .flex()
                .flex_col()
                .gap(px(LABEL_GAP))
                .child(choices::help(
                    "With a Claude or ChatGPT subscription, choose None and sign in to the agent inside each new \
                     sandbox or container. An API endpoint URL can point to a tunnel port, such as \
                     http://127.0.0.1:8080.",
                    cx,
                ))
                .children(Agent::ALL.map(|agent| self.agent_block(agent, cx)))
                .child(choices::help(
                    "Add or replace endpoint tokens in Settings → Credentials. This recipe saves their names, not \
                     their values.",
                    cx,
                ))
            ),
        );
        blocks
    }
}
