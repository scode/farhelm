//! The host picks and orders the rows. A child can outlive the turn that delegated to it,
//! and the next interval of the same child can have a different assignment and start.
//! Don't derive any of these from the delegation calls left in the transcript.

use farhelm_proto::direct_agent::SubagentState;

use super::*;

/// Keep the editor's height budget independent of terminal zoom, as for pinned warnings.
const ROW_HEIGHT: f32 = 17.;

impl DirectAgentView {
    /// Return the rows, their share of the pane, and whether the frame needs the seconds clock.
    /// A disconnected view has only stale observations. Wait for the new snapshot before
    /// showing even a name, let alone counting elapsed work.
    pub(super) fn pinned_subagents(&self) -> (Option<AnyElement>, Pixels, bool) {
        let pins = &self.transcript.subagents;
        let summary = match (pins.overflow, pins.incomplete) {
            (0, false) => None,
            (0, true) => Some("Some background activity may be missing".to_owned()),
            (1, false) => Some("+1 more subagent".to_owned()),
            (1, true) => Some("+1 more subagent · list incomplete".to_owned()),
            (n, false) => Some(format!("+{n} more subagents")),
            (n, true) => Some(format!("+{n} more subagents · list incomplete")),
        };
        let rows = pins.rows.len() + usize::from(summary.is_some());
        if rows == 0 || !self.is_live() || self.closed().is_some() {
            return (None, px(0.), false);
        }

        let height = px(ROW_HEIGHT * rows as f32);
        let mut list = div()
            .flex_none()
            .flex()
            .flex_col()
            .h(height)
            .px(px(PANE_PADDING))
            .text_size(theme::metrics::TEXT_SM)
            .line_height(px(ROW_HEIGHT));
        let mut counting = false;
        for child in &pins.rows {
            let (status, tone, start) = match child.state {
                SubagentState::Running => ("Running", Tone::Prompt, child.started_at_ms),
                SubagentState::Waiting => ("Waiting", Tone::Warning, child.started_at_ms),
                SubagentState::Unknown => ("Unknown", Tone::Dim, None),
                SubagentState::Interrupted => ("Interrupted", Tone::Warning, None),
                SubagentState::Failed => ("Failed", Tone::Error, None),
            };
            let key = child.key;
            let time = start.and_then(|ms| self.running_for(ms));
            counting |= time.is_some();
            // Keep the state and clock outside the part a long assignment can push out
            // of view. The label has the whole assignment, including its later lines.
            let value = |text: &str| HostText::from_host(layout_lines(text).join(" "));
            let mut detail = HostSentence::new("child-detail").host(&value(&child.label));
            if let Some(task) = &child.assignment {
                detail = detail.text(" · ").host(&value(task));
            }
            let name = detail
                .clone()
                .prepend_text(format!("Subagent · {status} · "))
                .accessible_name();
            let row = div()
                .id(ElementId::Name(format!("direct-agent-child-{key}").into()))
                .role(Role::Label)
                .aria_label(name)
                .flex_none()
                .h(px(ROW_HEIGHT))
                .flex()
                .gap(px(8.))
                .child(
                    div()
                        .flex_none()
                        .text_color(tone_color(tone))
                        .child(format!("Subagent · {status}")),
                )
                .children(time.map(|time| {
                    div()
                        .id("subagent-time")
                        .role(Role::Label)
                        .aria_label(format!("Subagent elapsed {time}"))
                        .flex_none()
                        .text_color(tone_color(Tone::Dim))
                        .child(time)
                }))
                .child(div().min_w_0().truncate().child(detail.named_by_parent()));
            list = list.child(row);
        }
        if let Some(summary) = summary {
            list = list.child(
                div()
                    .id("direct-agent-child-summary")
                    .role(Role::Label)
                    .aria_label(summary.clone())
                    .text_color(tone_color(Tone::Dim))
                    .truncate()
                    .child(summary),
            );
        }
        (Some(list.into_any_element()), height, counting)
    }
}
