//! A template's one-line summary: what it sets, in a fixed order, as the Templates list shows it under each name.
//!
//! The Templates dialog, quick switcher, Cmd+J and launcher search all use the same summary.
//!
//! Commands, resume commands and initial prompts (R-FFS9P) can be long, so the summary names those fields
//! without showing their contents. Values we do show can come from an agent. Each gets its own [`Part::Host`]
//! or [`Part::Mono`] so the line can escape it and isolate its direction from the app's words.
//!
//! The drawing is shared too ([`line`], and the ⚡ chord's text size, [`CHORD_TEXT`]), so that the lists show one
//! summary the same way rather than each keeping a copy.

use farhelm_proto::launcher::{LauncherKind, TemplateDestination, TemplateFields};
use farhelm_proto::ui_channel::HostView;
use farhelm_proto::{LaunchEffortValue, LaunchHarness, LaunchPermission};

use gpui::{Div, ElementId, ParentElement as _, Styled as _, div};

use super::apply::template_identity;
use crate::environment_ui::{TargetRun, launch_target_runs};
use crate::host_text::{HostSentence, HostText};
use crate::hosts::identity::display_name;
use crate::launcher::draft::harness_label;
use crate::permission::words::{effort_label, guarded_mode_name, permission_display};

/// One run of a summary. Runs are drawn one after another on one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// The app's own words.
    Words(String),
    /// A value from the template or host registry, drawn as host text in the interface face.
    Host(String),
    /// A folder path or shell words, drawn as host text in the monospace face.
    Mono(String),
}

/// What separates two fields' parts.
const SEPARATOR: &str = " · ";

/// `.templates-quick-chord`: the text size of the ⚡ chord where a list names it beside a template (the Templates
/// list's marked row, the quick switcher's Quick launch row), smaller than the 12-pixel summary.
pub(crate) const CHORD_TEXT: f32 = 11.;

/// Draw the summary as one line so an ellipsis can fall in any run, including a monospace value.
/// The caller supplies a row-specific id. Assistive technology reads the whole escaped summary at that id even
/// when the row only has room for its start. The caller still sets the text size and ink.
pub(crate) fn line(id: impl Into<ElementId>, parts: &[Part]) -> Div {
    let sentence = parts
        .iter()
        .fold(HostSentence::new(id), |sentence, part| match part {
            Part::Words(words) => sentence.text(words.clone()),
            Part::Host(value) => sentence.host(&HostText::from_host(value.as_str())),
            Part::Mono(value) => sentence.mono(&HostText::from_host(value.as_str())),
        });
    div().min_w_0().truncate().child(sentence)
}

/// Put an unavailable permission first, then what launches and where. In a narrow row even "Initial prompt"
/// can push the host and folder past the ellipsis. Pass the current hosts so alias edits show up immediately.
/// A template that sets nothing says "Sets nothing yet". Applying a template ignores retired workspace trust.
pub fn parts(fields: &TemplateFields, hosts: &[&HostView]) -> Vec<Part> {
    let mut summary = Summary::default();
    let unavailable = unavailable_permission_label(fields.agent, fields.permissions.flatten());
    if let Some(label) = &unavailable {
        summary.words(label);
    }
    if let Some(kind) = fields.kind {
        summary.words(match kind {
            LauncherKind::Agent => "Agent launch",
            LauncherKind::Command => "Command launch",
        });
    }
    if let Some(Some(id)) = &fields.custom_agent {
        summary.field(vec![Part::Host(id.clone())]);
    } else if let Some(agent) = fields.agent {
        summary.words(harness_label(agent));
    }
    // launch_target also resolves old recipe-only templates, so both get the same provider wording.
    if let Some(target) = fields.launch_target() {
        let mut runs = vec![Part::Words("New ".to_owned())];
        runs.extend(
            launch_target_runs(&target, hosts)
                .into_iter()
                .map(|run| match run {
                    TargetRun::Words(words) => Part::Words(words.to_owned()),
                    TargetRun::Host(value) => Part::Host(value),
                }),
        );
        summary.field(runs);
    } else if let Some(identity) = fields.host.as_deref() {
        // Use the same installation as template application. A retargeted row can still carry the old identity.
        match hosts
            .iter()
            .find(|host| template_identity(host) == Some(identity))
        {
            Some(host) => summary.field(vec![Part::Host(display_name(host).raw().to_owned())]),
            None => summary.words("Unavailable host"),
        }
    }
    if let Some(destination) = &fields.destination {
        match destination {
            TemplateDestination::Folder(path) if path.is_empty() => summary.words("Folder"),
            TemplateDestination::Folder(path) => summary.field(vec![Part::Mono(path.clone())]),
            TemplateDestination::Github(repo) if repo.is_empty() => summary.words("Destination"),
            TemplateDestination::Github(repo) => summary.field(vec![Part::Host(repo.clone())]),
        }
    }
    if fields.prompt.is_some() {
        summary.words("Initial prompt");
    }
    match &fields.model {
        Some(Some(model)) => summary.field(vec![Part::Host(model.clone())]),
        Some(None) => summary.words("Model default"),
        None => {}
    }
    match &fields.effort {
        Some(Some(LaunchEffortValue::Known(effort))) => {
            summary.words(&format!("Effort {}", effort_label(Some(*effort))));
        }
        Some(Some(LaunchEffortValue::Custom(effort))) => summary.field(vec![
            Part::Words("Effort ".into()),
            Part::Host(effort.clone()),
        ]),
        Some(None) => summary.words("Effort default"),
        None => {}
    }
    if let Some(permissions) = fields.permissions
        && unavailable.is_none()
    {
        summary.words(&format!(
            "Approvals {}",
            permission_label(fields.agent, permissions)
        ));
    }
    if let Some(words) = &fields.permission_flags {
        summary.field(vec![Part::Mono(farhelm_proto::join_permission_flags(
            words,
        ))]);
    }
    match &fields.wrapper_prefix {
        Some(Some(words)) => summary.field(vec![
            Part::Words("Wrapper prefix ".to_owned()),
            Part::Mono(words.join(" ")),
        ]),
        Some(None) => summary.words("Wrapper prefix none"),
        None => {}
    }
    if fields.command.is_some() {
        summary.words("Command");
    }
    match &fields.container {
        Some(Some(_)) => summary.words("Old container setting"),
        Some(None) => summary.words("Old container reset"),
        None => {}
    }
    if let Some(yolo) = fields.yolo {
        summary.words(if yolo { "YOLO" } else { "Not YOLO" });
    }
    match &fields.resume_command {
        Some(Some(_)) => summary.words("Resume command"),
        Some(None) => summary.words("Resume default"),
        None => {}
    }
    if let Some(name) = &fields.name {
        summary.field(vec![
            Part::Words("Name ".to_owned()),
            Part::Host(name.clone()),
        ]);
    }
    summary.finish()
}

/// The summary as plain text, values unescaped, for tests to compare whole summaries. Never draw this; the list draws
/// [`parts`] so the values go through host text.
#[cfg(test)]
pub fn plain(fields: &TemplateFields) -> String {
    parts(fields, &[])
        .into_iter()
        .map(|part| match part {
            Part::Words(text) | Part::Host(text) | Part::Mono(text) => text,
        })
        .collect()
}

/// Describe the permission the template stores so a list or approval card can identify the actual choice. An
/// explicit mode the agent cannot take keeps its name and says it is unavailable. Only a reset resolves to the
/// agent's default. With no agent type a reset stays agent-dependent, and a shell has no default permission.
pub(crate) fn permission_label(
    agent: Option<LaunchHarness>,
    permission: Option<LaunchPermission>,
) -> String {
    let Some(harness) = agent else {
        return match permission {
            Some(_) => permission_display(permission).to_owned(),
            None => "Agent default".to_owned(),
        };
    };
    if harness.is_shell() {
        return permission
            .map_or("None (shell)", |mode| permission_display(Some(mode)))
            .to_owned();
    }
    if let Some(label) = unavailable_permission_label(agent, permission) {
        return label;
    }
    match permission.or_else(|| harness.omitted_permission()) {
        Some(LaunchPermission::Guarded) => guarded_mode_name(harness)
            .unwrap_or_else(|| permission_display(Some(LaunchPermission::Guarded)))
            .to_owned(),
        Some(chosen) => permission_display(Some(chosen)).to_owned(),
        None => permission_display(None).to_owned(),
    }
}

/// A named non-shell agent can reject an explicit mode. Use one label for the list and the approval card.
fn unavailable_permission_label(
    agent: Option<LaunchHarness>,
    permission: Option<LaunchPermission>,
) -> Option<String> {
    let (agent, mode) = (agent?, permission?);
    (!agent.is_shell() && !agent.offers_permission(mode))
        .then(|| format!("{} (not supported)", permission_display(Some(mode))))
}

/// The parts collected so far, with the separator put in between fields.
#[derive(Default)]
struct Summary {
    parts: Vec<Part>,
}

impl Summary {
    fn words(&mut self, words: &str) {
        self.field(vec![Part::Words(words.to_owned())]);
    }

    fn field(&mut self, runs: Vec<Part>) {
        if !self.parts.is_empty() {
            self.parts.push(Part::Words(SEPARATOR.to_owned()));
        }
        self.parts.extend(runs);
    }

    fn finish(self) -> Vec<Part> {
        if self.parts.is_empty() {
            vec![Part::Words("Sets nothing yet".to_owned())]
        } else {
            self.parts
        }
    }
}
