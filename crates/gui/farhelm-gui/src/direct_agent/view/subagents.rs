//! The host picks and orders the rows. A child can outlive the turn that delegated to it,
//! and the next interval of the same child can have a different assignment and start.
//! Don't derive any of these from the delegation calls left in the transcript.

use farhelm_proto::direct_agent::SubagentState;

use super::*;
use crate::components::{HoverHelp, with_hover_help, withdraw_hover_help};

/// Keep the editor's height budget independent of terminal zoom, as for pinned warnings.
const ROW_HEIGHT: f32 = 17.;

impl DirectAgentView {
    /// Return the rows, their share of the pane, and whether the frame needs the seconds clock.
    /// A disconnected view has only stale observations. Wait for the new snapshot before
    /// showing even a name, let alone counting elapsed work.
    ///
    /// A row cuts a long name or assignment, so hovering shows both in full (R-F20D9). The help keeps
    /// the words it began with while Claude's progress changes under it (R-KYSGE).
    pub(super) fn pinned_subagents(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Option<AnyElement>, Pixels, bool) {
        let open = self.is_live() && self.closed().is_none();
        // The rows sit right above a request or form, where help could cover what the user has to
        // answer. The old card goes one frame after the request arrives, well within the time the
        // request takes no answer (R-N40W8).
        let helps = !self.inert && self.transcript.ask().is_none() && !self.question_waits();
        let pins = &self.transcript.subagents;
        let ids: Vec<SharedString> = pins
            .rows
            .iter()
            .filter(|_| open)
            .map(|child| format!("direct-agent-child-{}", child.key).into())
            .collect();
        // End a missing row's help before this frame can paint it once more, over a request that may
        // have arrived in the same update. This comes before the return for a view without rows.
        // Rows still drawn must not go through here, since their bounds tracker would undo it.
        for gone in self.helped_subagents.iter().filter(|id| !ids.contains(id)) {
            withdraw_hover_help(gone, window, cx);
        }
        self.helped_subagents = if helps { ids.clone() } else { Vec::new() };
        let summary = match (pins.overflow, pins.incomplete) {
            (0, false) => None,
            (0, true) => Some("Some background activity may be missing".to_owned()),
            (1, false) => Some("+1 more subagent".to_owned()),
            (1, true) => Some("+1 more subagent · list incomplete".to_owned()),
            (n, false) => Some(format!("+{n} more subagents")),
            (n, true) => Some(format!("+{n} more subagents · list incomplete")),
        };
        let rows = pins.rows.len() + usize::from(summary.is_some());
        if rows == 0 || !open {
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
        for (child, id) in pins.rows.iter().zip(&ids) {
            let (status, tone, start) = match child.state {
                SubagentState::Running => ("Running", Tone::Prompt, child.started_at_ms),
                SubagentState::Waiting => ("Waiting", Tone::Warning, child.started_at_ms),
                SubagentState::Unknown => ("Unknown", Tone::Dim, None),
                SubagentState::Interrupted => ("Interrupted", Tone::Warning, None),
                SubagentState::Failed => ("Failed", Tone::Error, None),
            };
            let time = start.and_then(|ms| self.running_for(ms));
            counting |= time.is_some();
            // Keep the state and clock outside the part a long assignment can push out
            // of view. The label has the whole assignment, including its later lines.
            let value = |text: &str| HostText::from_host(layout_lines(text).join(" "));
            let label = value(&child.label);
            let task = child.assignment.as_deref().map(value);
            let mut detail = HostSentence::new("child-detail").host(&label);
            if let Some(task) = &task {
                detail = detail.text(" · ").host(task);
            }
            let help = helps.then(|| {
                let paragraph = |part: &str, words: &HostText| {
                    HostSentence::new(ElementId::Name(format!("{id}-help-{part}").into()))
                        .host(words)
                };
                HoverHelp::paragraphs(
                    std::iter::once(paragraph("name", &label))
                        .chain(task.as_ref().map(|task| paragraph("assignment", task))),
                )
            });
            let name = detail
                .clone()
                .prepend_text(format!("Subagent · {status} · "))
                .accessible_name();
            let row = div()
                .id(ElementId::Name(id.clone()))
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
            // Wire every drawn row, even without help, or a pointer already resting there would get
            // none once the request is settled. The row's own label already has the whole text.
            list = list.child(with_hover_help(
                row,
                id,
                help.as_ref(),
                false,
                None,
                window,
                cx,
            ));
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
