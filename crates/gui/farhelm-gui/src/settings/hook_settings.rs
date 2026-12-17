//! One agent's all-hosts hook setup switch and the shared preference that restores its prompt and hint.

use gpui::{App, Div, FocusHandle, ParentElement as _, Styled as _, Window, div, px};

use super::{card, choices, configured};
use crate::hook_setup::HookAgent;

pub(super) const LABEL: &str = "Set up conversation hooks on all hosts";
pub(super) const TOOLTIP: &str = "Automatically install Farhelm's conversation hooks in this agent's configuration when starting a session";

/// The switch keeps its focus target stable while the radio group, read, or save changes.
pub(super) struct HookSwitch {
    pub(super) state: configured::Configured,
    pub(super) focus: FocusHandle,
    pub(super) read_started: bool,
}

/// The agent's hook setup opt-in and its consequences stay in one click target. The hint preference has its own
/// switch and can change independently.
pub(super) fn row(
    agent: HookAgent,
    switch: &HookSwitch,
    refused: &super::Refused,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let contents = div()
        .flex()
        .items_start()
        .gap(px(8.))
        .child(card::agent_mark(agent.harness(), cx))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(card::switch_copy(LABEL, "", cx))
                .child(card::help("hook-setup-consent", agent.consent(), cx))
                .child(card::help("hook-setup-removal", agent.removal(), cx)),
        );
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            switch
                .state
                .consent_switch(agent.id(), LABEL, TOOLTIP, on_toggle, window, cx)
                .content(contents)
                .accessible_description(format!("{} {}", agent.consent(), agent.removal()))
                .focus(&switch.focus),
        )
        .children(configured::failure(
            agent.error_id(),
            "Could not load or save hook setup: ".into(),
            &switch.state,
            cx,
        ))
        .children(choices::busy_line(refused, agent.id(), cx))
}
