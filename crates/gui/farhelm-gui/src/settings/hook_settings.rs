//! One agent's all-hosts hook setup switch and the shared preference that restores its prompt and hint.

use gpui::{App, Div, FocusHandle, ParentElement as _, Styled as _, Window, div, px};

use super::{card, choices, configured};
use crate::hook_setup::HookAgent;

pub(super) const LABEL: &str = "Set up conversation tracking hooks on all hosts at launch";
pub(super) const TOOLTIP: &str = "Automatically install Farhelm's conversation-tracking hooks in this agent's configuration when starting a session";

/// The switch keeps its focus target stable while the radio group, read, or save changes.
pub(super) struct HookSwitch {
    pub(super) state: configured::Configured,
    pub(super) focus: FocusHandle,
    pub(super) read_started: bool,
}

/// A click on the switch saves immediately, so the removal path and consent text must stay outside it.
pub(super) fn row(
    agent: HookAgent,
    switch: &HookSwitch,
    refused: &super::Refused,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let toggle = switch
        .state
        .consent_switch(agent.id(), LABEL, TOOLTIP, on_toggle, window, cx)
        .accessible_description(format!("{} {}", agent.consent(), agent.removal()))
        .focus(&switch.focus);
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(card::consent_heading(agent.harness(), toggle, cx))
        .child(card::consent_help(
            format!("{}-consent", agent.id()),
            agent.consent(),
            cx,
        ))
        .child(card::consent_help(
            format!("{}-removal", agent.id()),
            agent.removal(),
            cx,
        ))
        .children(configured::failure(
            agent.error_id(),
            "Could not load or save conversation tracking setup: ".into(),
            &switch.state,
            cx,
        ))
        .children(choices::busy_line(refused, agent.id(), cx))
}
