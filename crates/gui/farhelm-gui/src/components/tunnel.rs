//! One outbound tunnel, shared by the recipe editor and Host settings. Each editor owns the list,
//! the baseline it compares against, and what to do when the user edits or removes a row.

use farhelm_proto::recipes::{
    TUNNELS_CAP, Tunnel, TunnelField, TunnelIssue, TunnelReason, check_tunnels_detailed,
};
use gpui::{
    App, ClickEvent, Context, Div, InteractiveElement as _, ParentElement as _, Role, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, px,
};

use super::{Button, HoverHelp, TextInput, TextInputEvent, TextInputState, Tier};
use crate::theme::{self, metrics};

const FIELD_HEIGHT: f32 = 36.;

/// Exact field text for unsaved-change comparisons. Even an incomplete port is an edit.
/// Both editors use the same field name for the listening port (R-1Z8ZE).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TunnelDraft {
    pub(crate) sandbox_port: String,
    pub(crate) host: String,
    pub(crate) port: String,
}

impl From<&Tunnel> for TunnelDraft {
    fn from(tunnel: &Tunnel) -> Self {
        Self {
            sandbox_port: tunnel.sandbox_port.to_string(),
            host: tunnel.host.clone(),
            port: tunnel.port.to_string(),
        }
    }
}

/// The position belongs to the draft that failed. A list limit or another
/// recipe error has no tunnel input to focus.
#[derive(Clone, Debug)]
pub(crate) struct DraftError {
    pub(crate) message: String,
    pub(crate) target: Option<(usize, TunnelField)>,
}

impl From<String> for DraftError {
    fn from(message: String) -> Self {
        Self {
            message,
            target: None,
        }
    }
}

impl From<&str> for DraftError {
    fn from(message: &str) -> Self {
        message.to_owned().into()
    }
}

impl DraftError {
    /// Display the current row number, even after an earlier row was removed.
    fn at(index: usize, field: TunnelField, remedy: String) -> Self {
        Self {
            message: format!("Tunnel {} — {remedy}", index + 1),
            target: Some((index, field)),
        }
    }

    /// Explain the failed check in the vocabulary of this form. Leave
    /// untrusted host text in its input rather than quoting it in a prompt.
    pub(crate) fn explain(issue: TunnelIssue, location: Location) -> Self {
        let TunnelIssue::Row {
            index,
            field,
            reason,
        } = issue
        else {
            return format!("Remove tunnels until at most {TUNNELS_CAP} remain").into();
        };
        let listener = location.listener_label();
        let remedy = match reason {
            TunnelReason::ZeroPort => format!(
                "enter a number from 1 to 65535 for the {}",
                location.label(field)
            ),
            TunnelReason::ReservedListener => {
                format!("choose a different {listener} because 22 is reserved for SSH")
            }
            TunnelReason::DuplicateListener(port) => {
                format!("choose a different {listener} because another tunnel already uses {port}")
            }
            TunnelReason::InvalidHost(host) if host.is_empty() => {
                "enter the destination host".into()
            }
            TunnelReason::InvalidHost(_) => {
                "enter a hostname, IPv4 address or bracketed IPv6 address in Host".into()
            }
        };
        Self::at(index, field, remedy)
    }
}

/// Parse all ports before checking any mapping. Recipe saves have other
/// checks between these phases, so a semantic error must wait for them.
pub(crate) fn parse_rows(
    rows: &[TunnelDraft],
    location: Location,
) -> Result<Vec<Tunnel>, DraftError> {
    rows.iter()
        .enumerate()
        .map(|(index, row)| {
            let port = |text: &str, field| {
                let text = text.trim();
                text.parse::<u16>().map_err(|error| {
                    // A blank row beyond the limit needs removal, not two more ports. Only
                    // replace a parse failure here so a parseable recipe still checks packages first.
                    if rows.len() > TUNNELS_CAP {
                        return DraftError::explain(TunnelIssue::TooMany, location);
                    }
                    let label = location.label(field);
                    let remedy = match error.kind() {
                        std::num::IntErrorKind::Empty => format!("enter the {label} (1–65535)"),
                        std::num::IntErrorKind::PosOverflow => {
                            format!("enter a number from 1 to 65535 for the {label}")
                        }
                        _ => format!("enter a number for the {label} (1–65535)"),
                    };
                    DraftError::at(index, field, remedy)
                })
            };
            Ok(Tunnel {
                sandbox_port: port(&row.sandbox_port, TunnelField::Listener)?,
                host: row.host.trim().to_string(),
                port: port(&row.port, TunnelField::Port)?,
            })
        })
        .collect()
}

/// Validate the complete list before a host save. Only the list can tell us about duplicate listeners.
pub(crate) fn parse_tunnels(rows: &[TunnelDraft]) -> Result<Vec<Tunnel>, DraftError> {
    let tunnels = parse_rows(rows, Location::Host)?;
    check_tunnels_detailed(&tunnels).map_err(|issue| DraftError::explain(issue, Location::Host))?;
    Ok(tunnels)
}

/// The two forms name the listening side differently and have separate element ids.
#[derive(Clone, Copy)]
pub(crate) enum Location {
    Recipe,
    Host,
}

impl Location {
    fn label(self, field: TunnelField) -> &'static str {
        match field {
            TunnelField::Listener => self.listener_label(),
            TunnelField::Host => "destination host",
            TunnelField::Port => "destination port",
        }
    }

    fn listener_label(self) -> &'static str {
        match self {
            Self::Recipe => "Inside port",
            Self::Host => "Remote port",
        }
    }
}

/// The inputs are the only copy of the editable text. Keep the row across draws so a refresh
/// leaves the caret and undo history alone. Dropping a row drops its subscriptions too.
pub(crate) struct TunnelRow {
    pub(crate) key: u64,
    location: Location,
    pub(crate) sandbox_port: TextInputState,
    pub(crate) host: TextInputState,
    pub(crate) port: TextInputState,
    _edits: [Subscription; 3],
}

impl TunnelRow {
    /// Give each new row a fresh key that survives removing an earlier row. The owner hears only
    /// user edits, so loading a saved list doesn't mark it touched in Host settings.
    pub(crate) fn new<V: 'static>(
        key: u64,
        location: Location,
        draft: &TunnelDraft,
        window: &mut Window,
        cx: &mut Context<V>,
        on_change: fn(&mut V, &mut Context<V>),
    ) -> Self {
        let mut field = |text: &str, label: &'static str| {
            let input = TextInputState::new(window, cx);
            input.set_text(text.to_owned(), window, cx);
            input.set_placeholder(label, window, cx);
            input
        };
        let sandbox_port = field(&draft.sandbox_port, location.listener_label());
        let host = field(&draft.host, "Host");
        let port = field(&draft.port, "Port");
        let edits = [&sandbox_port, &host, &port].map(|input| {
            input.subscribe(window, cx, move |owner, event, _, cx| {
                if let TextInputEvent::Changed = event {
                    on_change(owner, cx);
                }
            })
        });
        Self {
            key,
            location,
            sandbox_port,
            host,
            port,
            _edits: edits,
        }
    }

    /// The owner locks these with the rest of its form while saving.
    pub(crate) fn inputs(&self) -> [&TextInputState; 3] {
        [&self.sandbox_port, &self.host, &self.port]
    }

    /// Keep whitespace until save so the editor can tell whether a refusal still applies.
    pub(crate) fn draft(&self, cx: &App) -> TunnelDraft {
        TunnelDraft {
            sandbox_port: self.sandbox_port.text(cx).to_string(),
            host: self.host.text(cx).to_string(),
            port: self.port.text(cx).to_string(),
        }
    }

    /// Resolve a failure against the inputs already owned by this row.
    pub(crate) fn field(&self, field: TunnelField) -> &TextInputState {
        match field {
            TunnelField::Listener => &self.sandbox_port,
            TunnelField::Host => &self.host,
            TunnelField::Port => &self.port,
        }
    }

    /// The index numbers the row for the user. A Remove press belongs to the row's key,
    /// even if another row takes its place before the release. The owner supplies the saved
    /// mapping because Host settings can receive a new list while the recipe baseline stays put.
    pub(crate) fn render(
        &self,
        index: usize,
        busy: bool,
        saved: Option<&TunnelDraft>,
        invalid: Option<TunnelField>,
        cx: &App,
        remove: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let number = index + 1;
        // Removing a blank new row loses no writing. Compare the raw fields so even a
        // partially typed port that couldn't be saved yet is protected on return from a card.
        let discards = &self.draft(cx) != saved.unwrap_or(&TunnelDraft::default());
        let (prefix, listener, help) = match self.location {
            Location::Recipe => (
                "recipe",
                "sandbox-port",
                "Remove this tunnel from the recipe",
            ),
            Location::Host => ("host", "remote-port", "Remove this tunnel from the host"),
        };
        let id = format!("{prefix}-tunnel-{}", self.key);
        // Keep the captions with each row as the list scrolls. Only Host
        // stretches, leaving space for five digits on either side.
        let field = |suffix: &str, kind: TunnelField, label: &'static str, help: &'static str| {
            let field_id = format!("{id}-{suffix}");
            let caption = format!("{field_id}-label");
            // Keep repeated text out of the flexible input's sizing probes (R-44AXK).
            // The two port columns already have fixed widths.
            let caption_box = if kind == TunnelField::Host {
                div().w(px(48.))
            } else {
                div().w_full()
            };
            let selector = if kind == TunnelField::Host {
                format!("{field_id}-field")
            } else {
                field_id.clone()
            };
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    caption_box
                        .flex_none()
                        .debug_selector(move || caption)
                        .text_size(metrics::TEXT_SM)
                        .child(label),
                )
                .child(
                    div().debug_selector(move || selector).child(
                        TextInput::new(field_id, self.field(kind), label, HoverHelp::tooltip(help))
                            .height(px(FIELD_HEIGHT))
                            .invalid(invalid == Some(kind))
                            .monospace(),
                    ),
                )
        };
        let port_help = "A port from 1 to 65535";
        let arrow = |text: &'static str| {
            div()
                .flex_none()
                .h(px(FIELD_HEIGHT))
                .flex()
                .items_center()
                .text_color(theme::color(theme::palette(cx).fg_1))
                .child(text)
        };
        div()
            .id(SharedString::from(id.clone()))
            .role(Role::Group)
            .aria_label(SharedString::from(format!("Tunnel {number}")))
            .flex()
            .flex_col()
            .gap(px(4.))
            .w_full()
            .min_w_0()
            .child(
                div()
                    .w_full()
                    .flex_none()
                    .text_size(metrics::TEXT_SM)
                    .child(format!("Tunnel {number}")),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(px(6.))
                    .w_full()
                    .min_w_0()
                    .child(
                        field(
                            listener,
                            TunnelField::Listener,
                            self.location.listener_label(),
                            port_help,
                        )
                        .w(px(108.))
                        .flex_none(),
                    )
                    .child(arrow("→"))
                    .child(
                        field(
                            "host",
                            TunnelField::Host,
                            "Host",
                            "Hostname or IP to reach from the machine running the helm",
                        )
                        .flex_1()
                        .min_w_0(),
                    )
                    .child(arrow(":"))
                    .child(
                        field("port", TunnelField::Port, "Port", port_help)
                            .w(px(76.))
                            .flex_none(),
                    )
                    .child(
                        Button::new(
                            format!("{id}-remove"),
                            "Remove",
                            HoverHelp::tooltip(help),
                            Role::Button,
                        )
                        .accessible_name(format!("Remove tunnel {number}"))
                        .tier(Tier::Neutral)
                        .discards(discards)
                        .disabled(busy)
                        .on_click(remove),
                    ),
            )
    }
}
