//! One outbound tunnel, shared by the recipe editor and Host settings. Each editor owns the list,
//! the baseline it compares against, and what to do when the user edits or removes a row.

use farhelm_proto::recipes::{Tunnel, check_tunnels};
use gpui::{
    App, ClickEvent, Context, Div, InteractiveElement as _, ParentElement as _, Role, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, px,
};

use super::{Button, HoverHelp, TextInput, TextInputEvent, TextInputState, Tier};
use crate::theme;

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

impl TunnelDraft {
    /// Parse the fields only. Recipe saves check the result as part of the whole recipe, preserving
    /// which error the editor shows first. Host settings uses [`parse_tunnels`] for the same checks.
    pub(crate) fn parse(&self) -> Result<Tunnel, String> {
        let port = |text: &str| {
            text.trim()
                .parse::<u16>()
                .map_err(|_| "tunnel ports must be from 1 to 65535".to_string())
        };
        Ok(Tunnel {
            sandbox_port: port(&self.sandbox_port)?,
            host: self.host.trim().to_string(),
            port: port(&self.port)?,
        })
    }
}

/// Validate the complete list before a host save. Only the list can tell us about duplicate listeners.
pub(crate) fn parse_tunnels(rows: &[TunnelDraft]) -> Result<Vec<Tunnel>, String> {
    let tunnels = rows
        .iter()
        .map(TunnelDraft::parse)
        .collect::<Result<Vec<_>, _>>()?;
    check_tunnels(&tunnels)?;
    Ok(tunnels)
}

/// The two forms name the listening side differently and have separate element ids.
#[derive(Clone, Copy)]
pub(crate) enum Location {
    Recipe,
    Host,
}

impl Location {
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

    /// The index is only for the accessible names. A Remove press belongs to the row's key,
    /// even if another row takes its place before the release. The owner supplies the saved
    /// mapping because Host settings can receive a new list while the recipe baseline stays put.
    pub(crate) fn render(
        &self,
        index: usize,
        busy: bool,
        saved: Option<&TunnelDraft>,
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
        // Give the longer "Remote port" placeholder room without taking width from the hostname.
        let (listener_width, port_width) = match self.location {
            Location::Recipe => (96., 96.),
            Location::Host => (120., 72.),
        };
        let port = |suffix: &str, label: &'static str, input: &TextInputState, width: f32| {
            // The input's element ID doesn't expose its bounds to pointer tests.
            // Target the fixed-width wrapper so tests click the field a user sees.
            let field_id = format!("{id}-{suffix}");
            let selector = field_id.clone();
            div()
                .w(px(width))
                .flex_none()
                .debug_selector(move || selector)
                .child(
                    TextInput::new(
                        field_id,
                        input,
                        label,
                        HoverHelp::tooltip("A port from 1 to 65535"),
                    )
                    .height(px(FIELD_HEIGHT))
                    .monospace(),
                )
        };
        let arrow = |text: &'static str| {
            div()
                .flex_none()
                .text_color(theme::color(theme::palette(cx).fg_1))
                .child(text)
        };
        div()
            .id(SharedString::from(id.clone()))
            .role(Role::Group)
            .aria_label(SharedString::from(format!("Tunnel {number}")))
            .flex()
            .items_center()
            .gap(px(6.))
            .w_full()
            .min_w_0()
            .child(port(
                listener,
                self.location.listener_label(),
                &self.sandbox_port,
                listener_width,
            ))
            .child(arrow("→"))
            .child(
                div().flex_1().min_w_0().child(
                    TextInput::new(
                        format!("{id}-host"),
                        &self.host,
                        "Host",
                        HoverHelp::tooltip(
                            "Hostname or IP to reach from the machine running the helm",
                        ),
                    )
                    .height(px(FIELD_HEIGHT))
                    .monospace(),
                ),
            )
            .child(arrow(":"))
            .child(port("port", "Port", &self.port, port_width))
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
            )
    }
}
