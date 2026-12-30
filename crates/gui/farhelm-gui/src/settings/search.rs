//! Settings searches the app's words and the pushed custom agent registrations. Searching never mounts a section or
//! queries a host. Only opening a result runs the section's usual reads.

#[cfg(test)]
mod tests;

use farhelm_input_mapping::Platform;
use farhelm_proto::custom_agents::CustomAgent;
use gpui::{
    AnyElement, App, Context, FontWeight, HighlightStyle, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, ScrollHandle, StatefulInteractiveElement as _, Styled as _,
    StyledText, Subscription, Window, div, prelude::FluentBuilder as _, px, svg,
};

use super::{
    Choice, EXPERIMENTAL_AGENT, EXPERIMENTAL_AGENT_ID, EXPERIMENTAL_AGENT_LABEL, NO_AGENT_SETTINGS,
    NO_AGENT_SETTINGS_ID, SOUNDS_HELP, SOUNDS_ID, SOUNDS_LABEL, Section, SettingsDialog,
    TrustAgent, agent_trust, app, appearance, card, checkout_field, checkouts, choices, containers,
    credentials, file_types, ntfy, recipes, tensorlake, tensorlake_key, tensorlake_sandboxes,
    tensorlake_ssh_key, terminal, transfer,
};
use crate::actions::Dismiss;
use crate::assets::Icon;
use crate::components::{
    HoverHelp, OptionRow, TextInput, TextInputEvent, TextInputState, Vertical,
};
use crate::focus::{self, Mark};
use crate::hook_setup::HookAgent;
use crate::host_text::{Line, match_ranges as highlights};
use crate::theme::{self, Palette, metrics};
use crate::{layers, session};

/// Where a result lands after showing its section. The live view owns the handle and knows when it can take focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Top,
    Grace,
    Priority,
    QuietPriority,
    Leftovers,
    CachedRepositories,
    CredentialGroup(credentials::Group),
    SshKey,
    Sandboxes,
    CustomAgentCommand,
    Choice(Choice),
    IdleAutoSuspend,
    Trust(TrustAgent),
    CodexTrustLink,
    ClaudeAllowLink,
    ClaudeTrustLink,
    HookSetup(HookAgent),
    AppUpdates,
    AppCheck,
    Tunnels,
    FileTypes,
    VoiceShortcut,
    VoiceDevice,
    VoicePreamble,
    CheckoutFolder,
    PostClone,
    SpareCheckout,
    NtfyField(ntfy::Field),
    NtfySwitch(ntfy::Switch),
    NtfyQuietHour(ntfy::QuietHour),
    TensorlakeKey(tensorlake_key::Place),
    TensorlakeAsk,
    /// Create SSH key. Only a [`super::Link`] requires Create specifically. Search also offers Copy.
    TensorlakeSshKey,
    /// Search and restart links share the shown custom agent editor's resumption checkbox.
    CustomAgentResumption,
    /// The shown custom agent page's Display name. Only a [`super::Link`] goes there.
    CustomAgentName,
    /// Edit of the recipe the Recipes page was last told about ([`super::recipes::Recipes::link_to`]). Only a
    /// [`super::Link`] goes there, and it names the recipe, which does not fit in a `Copy` target.
    LinkedRecipe,
    /// A control on the Export & import page, which exists as soon as the section shows.
    Transfer(transfer::Control),
}

/// The waiting switch adds prompt names to the same search terms as the other push alerts.
const NTFY_SYNONYMS: &str = "push phone";

/// Search terms that never appear as excerpts. Ordinary synonyms match anywhere. Prompt names come
/// folded and match at word starts so "omp" won't find the waiting switch through "prompts" (R-JTDBW).
struct Synonyms {
    substrings: &'static str,
    prefixes: Vec<&'static str>,
}

/// The synonyms shared by the controls under the Quiet hours switch: its hour selects, which focus their own control,
/// and its priority segments, which scroll into view together. Their targets differ, so they need two match arms.
const QUIET_HOURS_PARTS_SYNONYMS: &str =
    "push phone schedule night silent mute do not disturb quiet hours";

/// An entry's stable element id refers to the setting or its group, never to the position in the results.
#[derive(PartialEq, Eq)]
struct Entry {
    section: Section,
    id: &'static str,
    label: &'static str,
    help: Vec<String>,
    /// Registration values are searchable without putting a host command in a result's help or label.
    registration_words: Vec<String>,
    target: Target,
}

impl Entry {
    fn new(
        section: Section,
        id: &'static str,
        label: &'static str,
        help: impl IntoIterator<Item = impl Into<String>>,
        target: Target,
    ) -> Self {
        Self {
            section,
            id,
            label,
            help: help.into_iter().map(Into::into).collect(),
            registration_words: Vec::new(),
            target,
        }
    }

    fn choice(choice: Choice) -> Self {
        Self::new(
            choice.section(),
            choice.id(),
            choice.label(),
            [choice.tooltip(), choice.help(false), choice.help(true)],
            Target::Choice(choice),
        )
    }

    /// Terms may match across different fields of the same entry. A section-name term matches all of its entries.
    fn matches(&self, words: &[String]) -> bool {
        let synonyms = self.synonyms();
        let fields: Vec<_> = [self.section.label(), synonyms.substrings, self.label]
            .into_iter()
            .chain(
                self.help
                    .iter()
                    .chain(&self.registration_words)
                    .map(String::as_str),
            )
            .map(fold)
            .collect();
        words.iter().all(|word| {
            fields.iter().any(|field| field.contains(word))
                || synonyms.prefixes.iter().any(|term| {
                    // Both "folder-tr" and "trust" should find "folder-trust".
                    term.starts_with(word)
                        || term.split('-').skip(1).any(|part| part.starts_with(word))
                })
        })
    }

    /// Prefer the help line that actually contains the query. Keep a little context when the first match would sit
    /// at the clipped end of the row. Synonym-only matches show the first ordinary help line.
    fn excerpt(&self, words: &[String]) -> (&str, bool) {
        let mut best = ("", 0, None);
        for line in &self.help {
            if line.is_empty() {
                continue;
            }
            let folded = fold(line);
            let count = words
                .iter()
                .filter(|word| folded.contains(word.as_str()))
                .count();
            if best.0.is_empty() || count > best.1 {
                best = (
                    line,
                    count,
                    highlights(line, words).first().map(|range| range.start),
                );
            }
        }
        let (line, _, first) = best;
        let Some(prefix) = first.map(|start| &line[..start]) else {
            return (line, false);
        };
        let Some((near, _)) = prefix.char_indices().rev().nth(30) else {
            return (line, false);
        };
        let start = prefix[..near]
            .char_indices()
            .rev()
            .find(|(_, ch)| ch.is_whitespace())
            .map_or(near, |(space, ch)| space + ch.len_utf8());
        (&line[start..], start > 0)
    }

    /// The waiting switch adds the built-ins' prompt names to the ordinary push alert terms.
    fn synonyms(&self) -> Synonyms {
        let mut prefixes = Vec::new();
        let substrings = match (&self.section, self.target) {
            (Section::Appearance, _) => "dark mode light theme color colour",
            (Section::Hosts, Target::IdleAutoSuspend) => {
                "idle suspend auto-suspend timeout billing"
            }
            (Section::Hosts, Target::Choice(Choice::AutoUpdateRemoteHosts)) => {
                "update upgrade server"
            }
            (Section::Recipes, _) => "template environment snapshot",
            (Section::Tensorlake, Target::TensorlakeKey(_)) => "token secret api key cloud",
            (Section::Containers, _) => "podman",
            (Section::Credentials, _) => "token secret api key login",
            (Section::Terminal, Target::Tunnels) => "tunnel",
            (Section::Voice, Target::VoiceShortcut) => {
                "dictation key binding rebind push to talk toggle"
            }
            (Section::Voice, Target::VoiceDevice) => "dictation input device audio",
            (Section::Voice, Target::VoicePreamble) => "dictation",
            (Section::Terminal, Target::Top) if self.id == terminal::ID => "links browser",
            (Section::Checkouts, _) => "clone git",
            (
                Section::Agent(_),
                Target::HookSetup(_) | Target::Choice(Choice::ShowHookSetupHint(_)),
            ) => "hooks restart conversation resume",
            (
                Section::Agent(_),
                Target::ClaudeAllowLink | Target::Choice(Choice::AllowClaudeDirect),
            ) => "subscription sdk account",
            (
                Section::Agent(_),
                Target::Trust(_)
                | Target::Choice(_)
                | Target::CodexTrustLink
                | Target::ClaudeTrustLink,
            ) => "agent trust",
            (Section::Agent(_), Target::Top) if self.id == agent_trust::CAUTION_ID => "agent trust",
            (Section::Notifications, Target::Choice(Choice::CheckAnnouncements)) => "news",
            (Section::Notifications, Target::Choice(_)) => "sound bell",
            (Section::Notifications, Target::Top) if self.id == SOUNDS_ID => "sound bell",
            // The Blocked agents card works without push alerts, so it is not found by "phone".
            (
                Section::Notifications,
                Target::NtfySwitch(ntfy::Switch::AskAgents)
                | Target::NtfyField(ntfy::Field::Criteria),
            ) => "agent instructions",
            // "delay" is how someone who has not met the term asks for a grace period.
            (Section::Notifications, Target::Grace) => "push phone delay",
            // How someone asks for quiet hours without knowing the name: a schedule, night, do not disturb.
            (Section::Notifications, Target::NtfySwitch(ntfy::Switch::QuietHours)) => {
                "push phone schedule night silent mute do not disturb"
            }
            // The hour selects and the priority segments below the switch are found by the switch's words and its
            // name, since that is all someone looking for them knows to type.
            (Section::Notifications, Target::NtfyQuietHour(_)) => QUIET_HOURS_PARTS_SYNONYMS,
            (Section::Notifications, Target::QuietPriority) => QUIET_HOURS_PARTS_SYNONYMS,
            (Section::Notifications, Target::NtfySwitch(ntfy::Switch::Waiting)) => {
                prefixes = ntfy::waiting_search_synonyms();
                NTFY_SYNONYMS
            }
            (Section::Notifications, _) => NTFY_SYNONYMS,
            (Section::App, _) => "update upgrade version",
            // How someone moving to a new laptop asks for this page without knowing its name.
            (Section::Transfer, _) => {
                "backup restore move migrate copy new laptop machine settings file"
            }
            (Section::CustomAgent(_) | Section::AddCustomAgent, _) => {
                "custom agents wrapper registration harness conversation report resume"
            }
            _ => "",
        };
        Synonyms {
            substrings,
            prefixes,
        }
    }
}

/// Assemble the authored sections in display order, interleaving the trust hints with their own agents just like the
/// Settings pane. Switch entries come from the same lists the dialog uses for their state.
///
/// Only settings this build draws are listed: the tunnel switch exists only where [`terminal::shown_on`] says so.
/// Sections this build hides (App without an active updater) are filtered when matching, since that depends on
/// live state the catalog does not see.
fn catalog(platform: Platform) -> Vec<Entry> {
    let mut entries = Vec::new();
    for section in Section::all() {
        let add = |id, label, help: &[&str], target| {
            Entry::new(section.clone(), id, label, help.iter().copied(), target)
        };
        if section == Section::Notifications {
            entries.push(add(SOUNDS_ID, SOUNDS_LABEL, &[SOUNDS_HELP], Target::Top));
        }
        let section_choices = || {
            let section = &section;
            Choice::ALL
                .iter()
                .copied()
                .filter(move |choice| &choice.section() == section)
                .map(Entry::choice)
        };
        // Results follow the drawing order. Every section draws its switches before its other controls, except App,
        // which draws the updater's controls first and the Show what's new switch after them.
        let choices_last = section == Section::App;
        if !matches!(section, Section::Agent(_)) && !choices_last {
            entries.extend(section_choices());
        }
        match &section {
            Section::Sessions => {}
            Section::Hosts => entries.push(Entry::new(
                section.clone(),
                choices::IDLE_ID,
                choices::IDLE_AUTO_SUSPEND.label,
                [
                    choices::IDLE_AUTO_SUSPEND.help,
                    choices::IDLE_AUTO_SUSPEND.tooltip,
                ]
                .into_iter()
                .chain(choices::IDLE_PRESETS.map(|(_, label)| label)),
                Target::IdleAutoSuspend,
            )),
            Section::Appearance => entries.push(Entry::new(
                section.clone(),
                appearance::ID,
                appearance::LABEL,
                [appearance::HELP, appearance::TOOLTIP].into_iter().chain(
                    appearance::CHOICES
                        .iter()
                        .flat_map(|&(_, label, help)| [label, help]),
                ),
                Target::Top,
            )),
            Section::Recipes => entries.push(add(
                "recipes",
                section.label(),
                &[recipes::HELP],
                Target::Top,
            )),
            Section::Tensorlake => {
                use tensorlake::{ASK_HELP, ASK_ID, ASK_LABEL, ASK_TOOLTIP};
                use tensorlake_key::Place::Tensorlake;
                use tensorlake_sandboxes as sandboxes;
                use tensorlake_ssh_key as ssh;
                entries.extend([
                    add(
                        "tensorlake-experimental",
                        tensorlake::EXPERIMENTAL_NAME,
                        &[tensorlake::EXPERIMENTAL_WARNING, tensorlake::INTRO],
                        Target::Top,
                    ),
                    add(
                        "tensorlake-key-storage-warning",
                        credentials::STORAGE_LABEL,
                        &[tensorlake_key::STORAGE_WARNING],
                        Target::Top,
                    ),
                    key_entry(section.clone(), Tensorlake),
                    add(ssh::ID, ssh::LABEL, &[ssh::HELP], Target::SshKey),
                    add(
                        sandboxes::ID,
                        sandboxes::HEADING,
                        &[sandboxes::HELP],
                        Target::Sandboxes,
                    ),
                    add(
                        ASK_ID,
                        ASK_LABEL,
                        &[ASK_HELP, ASK_TOOLTIP, tensorlake::USAGE_CREDITS_NOTE],
                        Target::TensorlakeAsk,
                    ),
                ]);
            }
            Section::Containers => entries.extend([
                add(
                    "containers-hosts",
                    section.label(),
                    &[containers::HELP],
                    Target::Top,
                ),
                add(
                    "containers-leftovers-heading",
                    containers::LEFTOVERS_LABEL,
                    &[containers::LEFTOVERS_HELP],
                    Target::Leftovers,
                ),
            ]),
            Section::Credentials => {
                entries.extend([
                    add(
                        credentials::STORAGE_ID,
                        credentials::STORAGE_LABEL,
                        &[credentials::STORAGE_HELP, credentials::INTRO],
                        Target::Top,
                    ),
                    key_entry(section.clone(), tensorlake_key::Place::Credentials),
                ]);
                entries.extend(credentials::search_lists().map(|(group, id, label, help)| {
                    add(id, label, &[help], Target::CredentialGroup(group))
                }));
            }
            Section::Terminal => {
                use terminal::{TUNNEL_HELP, TUNNEL_ID, TUNNEL_LABEL, TUNNEL_TOOLTIP};
                entries.push(Entry::new(
                    section.clone(),
                    terminal::ID,
                    terminal::LABEL,
                    [terminal::HELP, terminal::TOOLTIP].into_iter().chain(
                        terminal::CHOICES
                            .iter()
                            .flat_map(|&(_, label, help)| [label, help]),
                    ),
                    Target::Top,
                ));
                entries.extend([
                    add(
                        TUNNEL_ID,
                        TUNNEL_LABEL,
                        &[TUNNEL_HELP, TUNNEL_TOOLTIP],
                        Target::Tunnels,
                    ),
                    add(
                        file_types::ID,
                        file_types::label(platform),
                        &[file_types::HELP],
                        Target::FileTypes,
                    ),
                    add(
                        "settings-file-types-warning-html",
                        file_types::HTML_HEADING,
                        &[file_types::HTML_TEXT],
                        Target::Top,
                    ),
                    add(
                        "settings-file-types-warning-command",
                        file_types::OTHER_HEADING,
                        &[file_types::OTHER_TEXT],
                        Target::Top,
                    ),
                ]);
            }
            Section::Voice => {
                use super::voice::{
                    DEVICE, DEVICE_HELP, DEVICE_LABEL, PREAMBLE, PREAMBLE_HELP, PREAMBLE_LABEL,
                    SHORTCUT, SHORTCUT_HELP, SHORTCUT_LABEL,
                };
                entries.extend([
                    add(
                        SHORTCUT,
                        SHORTCUT_LABEL,
                        &[SHORTCUT_HELP],
                        Target::VoiceShortcut,
                    ),
                    add(DEVICE, DEVICE_LABEL, &[DEVICE_HELP], Target::VoiceDevice),
                    add(
                        PREAMBLE,
                        PREAMBLE_LABEL,
                        &[PREAMBLE_HELP, "Reset to default"],
                        Target::VoicePreamble,
                    ),
                ]);
            }
            Section::Checkouts => {
                let folder = &checkout_field::DEFAULT_FOLDER;
                let post_clone = &checkout_field::POST_CLONE;
                entries.extend([
                    add(
                        folder.id,
                        folder.label,
                        &[folder.help, checkouts::FOLDER_NOTE],
                        Target::CheckoutFolder,
                    ),
                    add(
                        post_clone.id,
                        post_clone.label,
                        &[post_clone.help, checkout_field::COMMAND_NOTE],
                        Target::PostClone,
                    ),
                    add(
                        checkouts::SPARE_ID,
                        checkouts::SPARE_LABEL,
                        &[checkouts::SPARE_HELP, checkouts::SPARE_TOOLTIP],
                        Target::SpareCheckout,
                    ),
                    add(
                        checkouts::CACHE_ID,
                        checkouts::CACHE_LABEL,
                        &[
                            checkouts::CACHE_NOTE,
                            checkouts::CLEAR_LABEL,
                            checkouts::CLEAR_HELP,
                        ],
                        Target::CachedRepositories,
                    ),
                ]);
            }
            Section::Agent(harness) => {
                let trust = TrustAgent::for_harness(*harness);
                let hooks = HookAgent::for_harness(*harness);
                // An experimental integration's note comes first, as drawn, so "experimental" finds the page.
                if harness.is_experimental() {
                    entries.push(add(
                        EXPERIMENTAL_AGENT_ID,
                        EXPERIMENTAL_AGENT_LABEL,
                        &[EXPERIMENTAL_AGENT],
                        Target::Top,
                    ));
                }
                if Choice::AllowClaudeDirect.section() == section {
                    entries.push(Entry::choice(Choice::AllowClaudeDirect));
                }
                if let Some(agent) = trust {
                    entries.push(Entry::new(
                        section.clone(),
                        agent.id(),
                        agent.label(),
                        std::iter::once(agent.tooltip()).chain(agent.help()),
                        Target::Trust(agent),
                    ));
                    if agent.has_caution() {
                        entries.push(add(
                            agent_trust::CAUTION_ID,
                            agent_trust::CAUTION_TITLE,
                            &agent_trust::CAUTION,
                            Target::Top,
                        ));
                    }
                    entries.extend(agent.hint().map(Entry::choice));
                }
                if let Some(agent) = hooks {
                    entries.push(Entry::new(
                        section.clone(),
                        agent.id(),
                        super::hook_settings::LABEL,
                        [
                            super::hook_settings::TOOLTIP.to_owned(),
                            agent.consent(),
                            agent.removal().to_owned(),
                        ],
                        Target::HookSetup(agent),
                    ));
                    entries.push(Entry::choice(Choice::ShowHookSetupHint(agent)));
                }
                if crate::harness::codex_can_save_trust(*harness) {
                    entries.push(add(
                        super::CODEX_TRUST_LINK_ID,
                        super::CODEX_TRUST_LINK,
                        &[super::CODEX_TRUST_HELP, crate::harness::CODEX_TRUST_WARNING],
                        Target::CodexTrustLink,
                    ));
                } else if harness.requires_claude_consent() {
                    entries.push(add(
                        super::CLAUDE_ALLOW_LINK,
                        Choice::AllowClaudeDirect.label(),
                        &[super::CLAUDE_SETUP],
                        Target::ClaudeAllowLink,
                    ));
                    entries.push(add(
                        super::CLAUDE_TRUST_LINK,
                        "Open Claude folder trust",
                        &[],
                        Target::ClaudeTrustLink,
                    ));
                } else if trust.is_none() && hooks.is_none() {
                    entries.push(add(
                        NO_AGENT_SETTINGS_ID,
                        NO_AGENT_SETTINGS,
                        &[],
                        Target::Top,
                    ));
                }
            }
            Section::Notifications => {
                // The Blocked agents card first, as drawn: its switch, found by "notify" and "blocked" through its
                // words and the card's note, then its criteria field.
                let (id, label, help) = ntfy::Switch::AskAgents.words();
                entries.push(add(
                    id,
                    label,
                    &[help, ntfy::BLOCKED_INTRO],
                    Target::NtfySwitch(ntfy::Switch::AskAgents),
                ));
                let (id, label, help) = ntfy::Field::Criteria.words();
                entries.push(Entry::new(
                    section.clone(),
                    id,
                    label,
                    [help, ntfy::BLOCKED_INTRO],
                    Target::NtfyField(ntfy::Field::Criteria),
                ));
                let switch = |switch: ntfy::Switch| {
                    let (id, label, help) = switch.words();
                    add(id, label, &[help, ntfy::INTRO], Target::NtfySwitch(switch))
                };
                entries.push(switch(ntfy::Switch::Enabled));
                entries.push(switch(ntfy::Switch::Waiting));
                // The blocked switch's visible help names the command that sends its alert, so "notify" finds it.
                let (id, label, help) = ntfy::Switch::Blocked.words();
                entries.push(add(
                    id,
                    label,
                    &[help, ntfy::BLOCKED_HELP, ntfy::INTRO],
                    Target::NtfySwitch(ntfy::Switch::Blocked),
                ));
                // The grace period, drawn under the switches, found by its note's words and its segments' labels.
                entries.push(Entry::new(
                    section.clone(),
                    ntfy::GRACE_ID,
                    ntfy::GRACE_LABEL,
                    [ntfy::GRACE_HELP.to_owned(), ntfy::GRACE_NOTE.to_owned()]
                        .into_iter()
                        .chain(ntfy::GRACE_CHOICES.into_iter().map(ntfy::grace_label)),
                    Target::Grace,
                ));
                for field in ntfy::Field::ALL {
                    let (id, label, help) = field.words();
                    let extra: &[&str] = match field {
                        ntfy::Field::Server => &[],
                        ntfy::Field::Topic => &[ntfy::TOPIC_HELP],
                        ntfy::Field::Token => &[ntfy::TOKEN_CHANGED_HELP, ntfy::TOKEN_CLEAR_HELP],
                        // Listed with its card above.
                        ntfy::Field::Criteria => continue,
                    };
                    entries.push(Entry::new(
                        section.clone(),
                        id,
                        label,
                        std::iter::once(help).chain(extra.iter().copied()),
                        Target::NtfyField(field),
                    ));
                }
                entries.push(Entry::new(
                    section.clone(),
                    "ntfy-priority",
                    ntfy::PRIORITY_LABEL,
                    std::iter::once(ntfy::PRIORITY_HELP).chain(
                        ntfy::PRIORITIES
                            .into_iter()
                            .map(|priority| priority.display_label()),
                    ),
                    Target::Priority,
                ));
                entries.push(switch(ntfy::Switch::ClearToken));
                // Quiet hours, drawn after the connection settings: the switch with its note, the hour selects, found
                // by their hours' labels too, and the priority segments with their labels.
                let (id, label, help) = ntfy::Switch::QuietHours.words();
                entries.push(add(
                    id,
                    label,
                    &[help, ntfy::QUIET_NOTE, ntfy::INTRO],
                    Target::NtfySwitch(ntfy::Switch::QuietHours),
                ));
                for (id, label, hour) in [
                    (
                        ntfy::QUIET_START_ID,
                        ntfy::QUIET_START_LABEL,
                        ntfy::QuietHour::Start,
                    ),
                    (
                        ntfy::QUIET_END_ID,
                        ntfy::QUIET_END_LABEL,
                        ntfy::QuietHour::End,
                    ),
                ] {
                    entries.push(Entry::new(
                        section.clone(),
                        id,
                        label,
                        [ntfy::QUIET_HOURS_HELP.to_owned()]
                            .into_iter()
                            .chain((0..24u8).map(ntfy::hour_label)),
                        Target::NtfyQuietHour(hour),
                    ));
                }
                entries.push(Entry::new(
                    section.clone(),
                    ntfy::QUIET_PRIORITY_ID,
                    ntfy::QUIET_PRIORITY_LABEL,
                    std::iter::once(ntfy::QUIET_PRIORITY_HELP)
                        .chain(ntfy::quiet_priorities().map(ntfy::quiet_priority_label)),
                    Target::QuietPriority,
                ));
            }
            Section::App => entries.extend([
                add(
                    app::CHECK_ID,
                    app::CHECK_LABEL,
                    &[app::CHECK_HELP],
                    Target::AppCheck,
                ),
                add(
                    app::ID,
                    app::LABEL,
                    &[app::TOOLTIP, app::HELP_ON, app::HELP_OFF],
                    Target::AppUpdates,
                ),
            ]),
            Section::Transfer => entries.extend([
                add(
                    transfer::CREDENTIALS_ID,
                    transfer::CREDENTIALS_LABEL,
                    &[
                        transfer::CREDENTIALS_TOOLTIP,
                        transfer::CREDENTIALS_WARNING,
                        transfer::CREDENTIALS_DELETE,
                    ],
                    Target::Transfer(transfer::Control::Credentials),
                ),
                add(
                    transfer::TUNNELS_ID,
                    transfer::TUNNELS_LABEL,
                    &[transfer::TUNNELS_HELP],
                    Target::Transfer(transfer::Control::Tunnels),
                ),
                add(
                    transfer::EXPORT_ID,
                    transfer::EXPORT_LABEL,
                    &[transfer::EXPORT_HELP, transfer::VERSION_WARNING_TITLE],
                    Target::Transfer(transfer::Control::Export),
                ),
                add(
                    transfer::IMPORT_ID,
                    transfer::IMPORT_LABEL,
                    &[transfer::IMPORT_HELP],
                    Target::Transfer(transfer::Control::Import),
                ),
            ]),
            Section::AddCustomAgent => entries.extend(custom_agent_entries(None)),
            Section::CustomAgent(_) => {}
        }
        if choices_last {
            entries.extend(section_choices());
        }
    }
    entries.retain(|entry| entry.target != Target::Tunnels || terminal::shown_on(platform));
    entries
}

/// Keep the searchable controls in drawing order on both Add and saved registrations. The
/// agent's name and ID narrow either result. Only Command indexes the registered executable.
fn custom_agent_entries(agent: Option<&CustomAgent>) -> [Entry; 2] {
    let section = agent.map_or(Section::AddCustomAgent, |agent| {
        Section::CustomAgent(agent.id.clone())
    });
    let mut command = Entry::new(
        section.clone(),
        "custom-agent-command",
        "Command",
        [super::custom_agents::COMMAND_HELP],
        Target::CustomAgentCommand,
    );
    let mut resumption = Entry::new(
        section,
        "custom-agent-resumption",
        "Supports session resumption",
        [super::custom_agents::RESUME_HELP],
        Target::CustomAgentResumption,
    );
    if let Some(agent) = agent {
        resumption.registration_words = vec![agent.display_name.clone(), agent.id.clone()];
        command.registration_words = resumption.registration_words.clone();
        command.registration_words.push(agent.command.clone());
    }
    [command, resumption]
}

fn key_entry(section: Section, place: tensorlake_key::Place) -> Entry {
    use tensorlake_key::{DASHBOARD_HELP, ID, KEY_HELP, REPLACE_HELP};
    Entry::new(
        section,
        ID,
        place.label(),
        [KEY_HELP, REPLACE_HELP, DASHBOARD_HELP, place.elsewhere()]
            .into_iter()
            .chain(place.heading_note()),
        Target::TensorlakeKey(place),
    )
}

fn fold(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).collect()
}

fn marked(text: &str, words: &[String], selected: bool, palette: &Palette) -> StyledText {
    let style = HighlightStyle {
        color: Some(theme::color(if selected {
            palette.on_fill
        } else {
            palette.accent
        })),
        font_weight: Some(FontWeight::BOLD),
        ..Default::default()
    };
    StyledText::new(text.to_owned()).with_highlights(
        highlights(text, words)
            .into_iter()
            .map(|range| (range, style)),
    )
}

/// Search takes over the right pane while the query has words. The dialog still owns the underlying section and its
/// drafts, even though the section is temporarily undrawn.
pub(super) struct Search {
    input: TextInputState,
    catalog: Vec<Entry>,
    words: Vec<String>,
    matches: Vec<usize>,
    selected: usize,
    scroll: ScrollHandle,
    _events: Subscription,
}

impl Search {
    pub(super) fn new(
        platform: Platform,
        window: &mut Window,
        cx: &mut Context<SettingsDialog>,
    ) -> Self {
        let input = TextInputState::new(window, cx);
        input.set_placeholder("Search", window, cx);
        let events = input.subscribe(window, cx, |dialog, event, window, cx| match event {
            TextInputEvent::Changed => dialog.search_edited(cx),
            TextInputEvent::Submitted { held: false, .. } => dialog.open_search_result(window, cx),
            TextInputEvent::Submitted { held: true, .. } => {}
        });
        Self {
            input,
            catalog: catalog(platform),
            words: Vec::new(),
            matches: Vec::new(),
            selected: 0,
            scroll: ScrollHandle::new(),
            _events: events,
        }
    }

    #[cfg(test)]
    pub(super) fn set_platform(&mut self, platform: Platform, cx: &App) {
        self.catalog = catalog(platform);
        self.edited(cx);
    }

    pub(super) fn active(&self) -> bool {
        !self.words.is_empty()
    }

    /// The navigation count describes the same rows as the results pane.
    pub(super) fn section_count(&self, section: &Section) -> usize {
        self.matches
            .iter()
            .filter(|&&index| &self.catalog[index].section == section)
            .count()
    }

    /// Keep an open query in step with pushes without moving its selection off the result the user chose.
    ///
    /// A push that changes any registration (another window's edit, the CLI, an agent) re-matches the query, which
    /// can shift or drop rows. The selection follows its entry by section and id, the way R-ZQ9X6 has focus follow a
    /// session rather than its position in the list, so Enter still opens the result the user moved to. A row that
    /// moved is scrolled back into view; one that kept its position leaves the scroll alone, even where the wheel took
    /// it out of view. Only when that entry left the results does the selection fall back to the first result, as an
    /// edit's does.
    pub(super) fn refresh_custom_catalog(&mut self, cx: &App) {
        if !self.active() {
            return;
        }
        let chosen = self.selected_key();
        if !self.update_custom_entries(cx) {
            return;
        }
        self.match_current_query(cx);
        let kept = chosen.and_then(|(section, id)| {
            self.matches.iter().position(|&index| {
                let entry = &self.catalog[index];
                entry.section == section && entry.id == id
            })
        });
        match kept {
            Some(position) if position == self.selected => {}
            Some(position) => {
                self.selected = position;
                self.reveal_selected();
            }
            None => self.select_first(),
        }
    }

    /// The selected result's identity, which survives re-matching where its position in the results may not.
    fn selected_key(&self) -> Option<(Section, &'static str)> {
        let entry = &self.catalog[*self.matches.get(self.selected)?];
        Some((entry.section.clone(), entry.id))
    }

    /// Place pushed registrations before Add as in navigation. A failed read keeps the last successful list.
    fn update_custom_entries(&mut self, cx: &App) -> bool {
        let mut entries = Vec::new();
        if let Some(store) = session::current_store(cx) {
            for agent in store.read(cx).collections().ordered::<CustomAgent>() {
                entries.extend(custom_agent_entries(Some(agent)));
            }
        }
        let end = self
            .catalog
            .iter()
            .position(|entry| entry.section == Section::AddCustomAgent)
            .unwrap_or(self.catalog.len());
        let start = self
            .catalog
            .iter()
            .position(|entry| matches!(entry.section, Section::CustomAgent(_)))
            .unwrap_or(end);
        if self.catalog[start..end] == entries {
            return false;
        }
        drop(self.catalog.splice(start..end, entries));
        true
    }

    /// Every edit selects the first result, including one that replaces a query with no matches.
    pub(super) fn edited(&mut self, cx: &App) {
        self.words = self.input.text(cx).split_whitespace().map(fold).collect();
        // Repeated terms impose the same requirement and would otherwise repeat highlight work on every redraw.
        self.words.sort_unstable();
        self.words.dedup();
        if self.active() {
            // Enter can arrive before the first result frame, so the edit itself needs the pushed registrations.
            self.update_custom_entries(cx);
        }
        self.match_current_query(cx);
        self.select_first();
    }

    /// Recompute the results for the current words; the callers decide where the selection goes.
    fn match_current_query(&mut self, cx: &App) {
        self.matches = if self.active() {
            self.catalog
                .iter()
                .enumerate()
                // A section this build hides offers nothing to open, so its settings are not results.
                .filter(|(_, entry)| {
                    entry.section.listed(cx)
                        && (entry.target != Target::Choice(Choice::ShowWhatsNew)
                            || crate::desktop::updates::upgrade_notes(cx).is_some())
                })
                .filter_map(|(index, entry)| entry.matches(&self.words).then_some(index))
                .collect()
        } else {
            Vec::new()
        };
    }

    fn select_first(&mut self) {
        self.selected = 0;
        self.scroll.scroll_to_item(0);
    }

    /// Programmatically replacing field text raises no input event, so reset the results here too.
    pub(super) fn clear(&mut self, window: &mut Window, cx: &mut App) {
        self.input.set_text("", window, cx);
        self.edited(cx);
    }

    /// Set the words the golden captures, using the same recomputation as a user's edit.
    #[cfg(test)]
    pub(super) fn set_query(&mut self, query: &str, window: &mut Window, cx: &mut App) {
        self.input.set_text(query.to_owned(), window, cx);
        self.edited(cx);
    }

    /// The selected result in display order, or none while the query is blank or has no matches.
    pub(super) fn chosen(&self) -> Option<(Section, Target)> {
        let entry = &self.catalog[*self.matches.get(self.selected)?];
        Some((entry.section.clone(), entry.target))
    }

    /// Search stays on screen across host updates. Checkouts names it as a safe place to recover
    /// focus when the focused host goes away.
    pub(super) fn focus_handle(&self, cx: &App) -> gpui::FocusHandle {
        self.input.focus_handle(cx)
    }

    pub(super) fn focus(&self, window: &mut Window, cx: &mut App) {
        focus::focus_in_layer(&self.focus_handle(cx), &Mark::take(cx), window, cx);
    }

    /// Result headings are scroll children but not keyboard stops; [`Self::reveal_selected`] counts them.
    fn step(&mut self, direction: Vertical, cx: &mut Context<SettingsDialog>) {
        self.selected = match direction {
            Vertical::Up => self.selected.saturating_sub(1),
            Vertical::Down => (self.selected + 1).min(self.matches.len().saturating_sub(1)),
        };
        if !self.matches.is_empty() {
            self.reveal_selected();
            cx.notify();
        }
    }

    /// Scroll only as far as it takes to show the selected row, counting the section headings above it, which are
    /// scroll children too. Nothing moves when the row is already in view.
    fn reveal_selected(&self) {
        if self.matches.is_empty() {
            return;
        }
        let sections = self.matches[..=self.selected]
            .chunk_by(|&left, &right| self.catalog[left].section == self.catalog[right].section)
            .count();
        self.scroll.scroll_to_item(self.selected + sections);
    }

    /// The field handles Escape only while it owns focus and has text. Header and footer dismissal never pass here.
    pub(super) fn field(
        &self,
        platform: Platform,
        cx: &Context<SettingsDialog>,
    ) -> impl IntoElement {
        let weak = cx.weak_entity();
        let step = weak.clone();
        let palette = theme::palette(cx);
        let shortcut = match platform {
            Platform::Mac => "⌘F",
            Platform::Linux => "Ctrl F",
        };
        let key_cap = div()
            .flex_none()
            .rounded(theme::metrics::RADIUS_CAP)
            .px(px(4.))
            .border_1()
            .border_color(theme::color(palette.border_dim))
            .bg(theme::color(palette.bg_1))
            .text_size(px(10.))
            .line_height(px(14.))
            .text_color(theme::color(palette.fg_1))
            .child(shortcut);
        div()
            .id("settings-search-field")
            .debug_selector(|| "settings-search-field".into())
            .flex_none()
            .on_action(move |_: &Dismiss, window, cx| {
                let cleared = weak
                    .update(cx, |dialog, cx| {
                        if dialog.search.input.text(cx).is_empty() {
                            return false;
                        }
                        dialog.search.clear(window, cx);
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if cleared {
                    // The held repeats belong to this clear, even though the next fresh press closes Settings.
                    focus::note_closing(true, window, cx);
                } else {
                    cx.propagate();
                }
            })
            .child(
                TextInput::new(
                    "settings-search",
                    &self.input,
                    "Search Settings",
                    HoverHelp::tooltip("Find settings by name or description"),
                )
                .height(px(28.))
                .line_prefix(
                    svg()
                        .size(px(14.))
                        .path(Icon::Search.path())
                        .text_color(theme::color(palette.fg_2)),
                )
                .when(!self.active(), |input| input.line_suffix(key_cap))
                .when(self.active(), |input| {
                    input.on_vertical(move |direction, _, cx| {
                        let _ = step.update(cx, |dialog, cx| dialog.search.step(direction, cx));
                    })
                }),
            )
    }

    /// Only the rows scroll. The heading, help and field stay in view as the arrow keys reveal more results.
    /// The help edge lives outside the scroll element so the scroll handle's child indices still address the rows.
    pub(super) fn pane(&self, window: &mut Window, cx: &mut Context<SettingsDialog>) -> AnyElement {
        let palette = theme::palette(cx);
        let query = self.input.text(cx);
        let count = self.matches.len();
        // An agent page can match by name even when it has no controls to configure.
        let heading = match count {
            0 => format!("No matches for “{}”", query.trim()),
            1 => format!("1 match for “{}”", query.trim()),
            _ => format!("{count} matches for “{}”", query.trim()),
        };
        let mut rows = Vec::new();
        let mut position = 0;
        for group in self
            .matches
            .chunk_by(|&left, &right| self.catalog[left].section == self.catalog[right].section)
        {
            let section = &self.catalog[group[0]].section;
            let id = format!("settings-search-group-{}", section.key());
            let title = match section {
                Section::AddCustomAgent => "Add custom agent".into(),
                _ => match section.display_label(cx) {
                    Line::Sentence(name) => name.underline_template_matches(query.trim()).into(),
                    title => title,
                },
            };
            let name = title.accessible_text();
            rows.push(
                card::heading(title, None, None, cx)
                    .id(id.clone())
                    .debug_selector(|| id)
                    .role(Role::Heading)
                    .aria_label(name)
                    .pb(px(6.))
                    .when(position != 0, |heading| heading.pt(px(12.)))
                    .into_any_element(),
            );
            // Keep each row a direct scroll child so selecting it by arrow keys can reveal it even in a tall card.
            for (offset, &index) in group.iter().enumerate() {
                let entry = &self.catalog[index];
                let first = offset == 0;
                let last = offset + 1 == group.len();
                rows.push(
                    card::surface(cx)
                        .rounded(px(0.))
                        .when(first, |row| row.rounded_tl(px(6.)).rounded_tr(px(6.)))
                        .when(last, |row| row.rounded_bl(px(6.)).rounded_br(px(6.)))
                        .when(!last, |row| row.border_b(px(0.)))
                        .child(self.row(entry, position == self.selected, palette, cx))
                        .into_any_element(),
                );
                position += 1;
            }
        }
        div()
            .relative()
            .min_w_0()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .child(layers::beside_edge("settings-search-help-edge", window, cx))
            .child(
                super::frame::heading_band(&self.scroll, palette)
                    .flex_col()
                    .min_w_0()
                    .child(
                        div()
                            .id("settings-search-heading")
                            .debug_selector(|| "settings-search-heading".into())
                            .role(Role::Heading)
                            .aria_label(heading.clone())
                            .truncate()
                            .text_size(px(16.))
                            .line_height(px(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(heading),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(metrics::TEXT_SM)
                            .line_height(px(16.))
                            .text_color(theme::color(palette.fg_1))
                            .child(if count == 0 {
                                "Try a setting name or a word from its description."
                            } else {
                                "↑ ↓ to choose · Enter to open"
                            }),
                    ),
            )
            .child(
                div()
                    .id("settings-search-results")
                    .role(Role::ListBox)
                    .aria_label("Matching settings")
                    .track_scroll(&self.scroll)
                    .flex()
                    .flex_col()
                    .flex_shrink_1()
                    .min_h_0()
                    .px(px(20.))
                    .pt(px(10.))
                    .pb(px(16.))
                    .overflow_y_scroll()
                    .children(rows),
            )
            .into_any_element()
    }

    fn row(
        &self,
        entry: &Entry,
        selected: bool,
        palette: &Palette,
        cx: &Context<SettingsDialog>,
    ) -> AnyElement {
        let weak = cx.weak_entity();
        let (section, target) = (entry.section.clone(), entry.target);
        // Screen readers encounter the option independently of its list's visible group heading.
        let name = if matches!(&section, Section::Agent(_) | Section::CustomAgent(_)) {
            format!(
                "{}, {}",
                section.display_label(cx).accessible_text(),
                entry.label
            )
        } else {
            entry.label.to_owned()
        };
        let (excerpt, clipped) = entry.excerpt(&self.words);
        let excerpt = if clipped {
            format!("…{excerpt}")
        } else {
            excerpt.to_owned()
        };
        OptionRow::new(
            format!("settings-result-{}-{}", section.key(), entry.id),
            name,
            HoverHelp::tooltip(
                entry
                    .help
                    .first()
                    .map_or(entry.label, String::as_str)
                    .to_owned(),
            ),
            Role::ListBoxOption,
        )
        .selected(selected)
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(metrics::TEXT_MD)
                .child(marked(entry.label, &self.words, selected, palette)),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(if selected {
                    palette.on_accent_dim
                } else {
                    palette.fg_1
                }))
                .child(marked(&excerpt, &self.words, selected, palette)),
        )
        .on_click(move |_, window, cx| {
            let _ = weak.update(cx, |dialog, cx| {
                dialog.open_search_target(section.clone(), target, window, cx)
            });
        })
        .into_any_element()
    }
}
