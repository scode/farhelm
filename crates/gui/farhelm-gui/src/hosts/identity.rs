//! How a host is named and marked: the one home of a registered host's display name ([`display_name`], and
//! [`row_host_name`] for the name the helm sent with a session), its identity mark, its chosen shape in its chosen
//! color ([`host_mark`]), and what its phase is called ([`phase`]).
//!
//! The rail, the Hosts panel, Add host, the launcher, and the host menu and settings read these from here, so that no
//! area reaches into another's private module. Hosts and attention share a recipe label for session-owned
//! environments ([`row_name`]). Where the user needs to identify a particular environment, [`full_name`] keeps
//! the registry name alongside the recipe.
//! For ordinary hosts, filters and attention expand a short name when it would be ambiguous ([`distinct_name_among`]).
//!
//! [`phase`] holds a phase's words, its tone (the color group of its dot and words), its hover, and the detail lines
//! under a host's row. It is `pub(crate)` so that the launcher's host picker can show the phase words; the detail
//! lines are the Hosts panel's, and the session pane's unavailable card reads two of their parts, the evidence and the
//! remedy ([`phase::evidence`], [`phase::remedy`]), so that a session on an unreachable host says what the host's row
//! says.

pub(crate) mod phase;

#[cfg(test)]
pub(crate) mod tests;

use farhelm_helm_client::Collections;
use farhelm_proto::host_appearance::{HostColor, HostIcon};
use farhelm_proto::ui_channel::{Availability, Collection, HostView, SessionRow};
use gpui::{App, ElementId, Pixels, Styled, Svg, svg};

use crate::assets::Icon;
use crate::host_text::{HostSentence, HostText};
use crate::theme::{self, Palette, Token};

/// The name the registry gives the local host when the user gave it no alias. Only this exact name is shown as
/// "Local (this machine)": an alias stays the user's word, and a remote host that happens to carry this name is not
/// the local one.
pub(crate) const LOCAL_NAME: &str = "this machine";

/// The registry name for launch, settings and diagnostics, with the familiar
/// local spelling. Only the Hosts and attention rows abbreviate a generated
/// resource name ([`row_name`]).
pub(crate) fn display_name(host: &HostView) -> HostText {
    named(&host.name, host.is_local())
}

/// Look up the other entry that currently has a reported Farhelm ID on record (R-JWFRY).
/// The entry named in a frozen Duplicate may have adopted another ID since the refusal.
/// A failed refresh leaves the old rows visible but can't confirm anyone's claim.
pub(crate) fn duplicate_holder<'a>(
    collections: &'a Collections,
    refused: i64,
) -> impl Fn(&str) -> Option<&'a HostView> {
    move |identity| {
        let meta = collections.meta(Collection::Hosts)?;
        if !matches!(meta.availability, Availability::Available) {
            return None;
        }
        meta.order
            .iter()
            .filter_map(|key| collections.get::<HostView>(key))
            .find(|other| other.id != refused && other.identity.as_deref() == Some(identity))
    }
}

/// A recipe's recorded place or a previous container listing can outlive
/// the host. Use the current registry name for as long as it exists.
/// The fallback can start a row or follow a preposition in a sentence.
pub(crate) fn place_name(host: i64, removed: &'static str, cx: &App) -> HostText {
    crate::session::current_store(cx)
        .and_then(|store| {
            store
                .read(cx)
                .collections()
                .get::<HostView>(&HostView::key(host))
                .map(display_name)
        })
        .unwrap_or_else(|| HostText::from_host(removed))
}

/// Hosts and its actions menu share a label so a user following an attention
/// row can recognize the same environment there (R-3YMM2).
pub(crate) fn row_name(host: &HostView) -> HostSentence {
    label(host, display_name)
}

/// Use the full display name when another listed host has the same short name.
/// Include hosts without attention rows so a filter and an Update button agree.
/// The rail and session rows still use the host's own short name.
pub(crate) fn distinct_name_among<'a>(
    host: &HostView,
    listed: impl IntoIterator<Item = &'a HostView>,
) -> HostText {
    let short = short_name(host);
    if listed
        .into_iter()
        .any(|other| other.id != host.id && short_name(other) == short)
    {
        display_name(host)
    } else {
        short
    }
}

/// Attention and its progress card keep the Hosts label for a session-owned
/// environment even when a short name would need expanding.
pub(crate) fn attention_name_among<'a>(
    host: &HostView,
    listed: impl IntoIterator<Item = &'a HostView>,
) -> HostSentence {
    label(host, |host| distinct_name_among(host, listed))
}

/// A session-owned environment without an alias is the one case where
/// both lists use a compound label. Keep it a sentence all the way to
/// the screen, including when a control adds its own words (R-N9C6S).
fn label(host: &HostView, ordinary: impl FnOnce(&HostView) -> HostText) -> HostSentence {
    let line = HostSentence::new(gpui::SharedString::from(format!("host-label-{}", host.id)));
    let Some(environment) = host
        .environment
        .as_ref()
        .filter(|_| host.is_session_owned && host.alias.is_none())
    else {
        return line.host(&ordinary(host));
    };
    let line = crate::environment_ui::target_sentence(
        line,
        &environment.target,
        environment.place_name.as_deref(),
    );
    // Session launches end in random characters. The last four help
    // distinguish launches but needn't be unique. Details and Delete
    // keep the full resource name.
    let start = environment
        .name
        .char_indices()
        .rev()
        .nth(3)
        .map_or(0, |(index, _)| index);
    let suffix = &environment.name[start..];
    line.text(" · ").host(&HostText::from_host(suffix))
}

/// Pair a session-owned environment's label with the caller's exact name.
/// An approval can carry an earlier alias than the registry shows now.
/// A blank name leaves just the label. Return `None` for ordinary hosts
/// and standalone environments so each caller keeps its usual wording.
pub(crate) fn environment_with_exact(
    id: impl Into<ElementId>,
    host: &HostView,
    exact: &HostText,
) -> Option<HostSentence> {
    let environment = host
        .environment
        .as_ref()
        .filter(|_| host.is_session_owned)?;
    let label = crate::environment_ui::target_sentence(
        HostSentence::new(id),
        &environment.target,
        environment.place_name.as_deref(),
    );
    Some(if exact.raw().trim().is_empty() {
        label
    } else {
        label.text(" (").host(exact).text(")")
    })
}

/// Name a target from the current registry. Two launches can share the
/// same recipe and place, so keep the whole name even on an aliased host.
pub(crate) fn full_name(id: impl Into<ElementId>, host: &HostView) -> HostSentence {
    let id = id.into();
    let name = display_name(host);
    environment_with_exact(id.clone(), host, &name)
        .unwrap_or_else(|| HostSentence::new(id).host(&name))
}

/// The alias, or the SSH destination without its user and domain, or
/// "Local" on the helm's own machine. An environment keeps its registry
/// name. Its destination can be a private transport coordinate such as
/// `podman:<container>`, which isn't a hostname (R-0380F).
pub(crate) fn short_name(host: &HostView) -> HostText {
    let destination = host
        .destination
        .as_deref()
        .filter(|_| host.environment.is_none());
    let short = farhelm_proto::host_name::host_short_name(
        host.is_local(),
        destination,
        host.alias.as_deref(),
    );
    if short.is_empty() {
        HostText::from_host(host.name.as_str())
    } else {
        HostText::from_host(short)
    }
}

/// The display name of the host `row`'s session runs on, or `None` when the helm sent no name with it; each caller has
/// its own words for that. A surface that names a session's host in full from its row takes it from here, because the row
/// calls the helm's own machine [`LOCAL_NAME`], and drawing that as sent would give the same computer a second name
/// (R-TNNA4). The tunnel views (`terminal::tunnels`) and Replace's YOLO question use the registry's name for the host
/// instead, so that a rename shows there at once.
///
/// The name is the row's, so a host the registry no longer lists still has one. The registry, `collections`, only says
/// whether the host is the local one. Without a registry, or before it lists the host, the name stays as sent.
pub(crate) fn row_host_name(
    row: &SessionRow,
    collections: Option<&Collections>,
) -> Option<HostText> {
    if row.host_name.is_empty() {
        return None;
    }
    let local = collections
        .and_then(|collections| collections.get::<HostView>(&HostView::key(row.host)))
        .is_some_and(HostView::is_local);
    Some(named(&row.host_name, local))
}

/// The rule [`display_name`] and [`row_host_name`] share: `name` is the helm's name for a host, and `is_local`
/// whether the registry places that host on the helm's own machine. A name that only matches [`LOCAL_NAME`] on a host
/// not known to be local stays as it is.
///
/// For a session's host use [`row_host_name`], which looks up whether the host is local.
pub(crate) fn named(name: &str, is_local: bool) -> HostText {
    if is_local && name == LOCAL_NAME {
        HostText::from_host("Local (this machine)")
    } else {
        HostText::from_host(name)
    }
}

/// A host's mark: its chosen shape `icon` at `size`, tinted with its chosen `color` (the ordinary foreground for the
/// default color). Decorative: what it stands for is in the accessible name of the control it sits in. Every host mark
/// in the app goes through this, the session list's rows and rail and the quick switcher included, so they cannot drift.
pub(crate) fn host_mark(icon: HostIcon, color: HostColor, size: Pixels, palette: &Palette) -> Svg {
    svg()
        .path(glyph(icon).path())
        .size(size)
        .flex_none()
        .text_color(theme::color(tint(color, palette)))
}

/// The drawing of each host shape.
fn glyph(icon: HostIcon) -> Icon {
    match icon {
        HostIcon::Cloud => Icon::HostCloud,
        HostIcon::House => Icon::HostHouse,
        HostIcon::Flask => Icon::HostFlask,
        HostIcon::Database => Icon::HostDatabase,
        HostIcon::Chip => Icon::HostChip,
        HostIcon::Rocket => Icon::HostRocket,
        HostIcon::Gear => Icon::HostGear,
        HostIcon::Gem => Icon::HostGem,
        HostIcon::Hexagon => Icon::HostHexagon,
        HostIcon::Triangle => Icon::HostTriangle,
        HostIcon::Ring => Icon::HostRing,
        HostIcon::Square => Icon::HostSquare,
        HostIcon::Bug => Icon::HostBug,
        HostIcon::Factory => Icon::HostFactory,
        HostIcon::Castle => Icon::HostCastle,
        HostIcon::Laptop => Icon::HostLaptop,
    }
}

/// The token a host color tints with: the palette's `host` entry at the color's place in `HostColor::ALL` less one
/// (`--host-icon-<color>`), and the ordinary foreground for the default color, as the old mark's inline style did. The
/// host settings' color swatches fill with it too, so a swatch and the mark it picks never disagree.
pub(crate) fn tint(color: HostColor, palette: &Palette) -> Token {
    match color {
        HostColor::Default => palette.fg_0,
        HostColor::Lavender => palette.host[0],
        HostColor::Orchid => palette.host[1],
        HostColor::Teal => palette.host[2],
        HostColor::Steel => palette.host[3],
        HostColor::Sand => palette.host[4],
        HostColor::Copper => palette.host[5],
        HostColor::Red => palette.host[6],
    }
}

/// Freeze a short list for a confirmation. A truncated page tells us there are
/// more sessions but cannot tell us how many. An empty page proves nothing.
pub(super) fn known_sessions(rows: &[SessionRow], truncated: bool) -> Option<HostSentence> {
    const LIMIT: usize = 5;
    if rows.is_empty() {
        return None;
    }
    let mut line = HostSentence::new("host-known-sessions").text("Known sessions: ");
    for (i, row) in rows.iter().take(LIMIT).enumerate() {
        if i != 0 {
            line = line.text(", ");
        }
        let title = if row.info.title.is_empty() {
            &row.info.id
        } else {
            &row.info.title
        };
        line = line.host(&HostText::from_host(title.as_str()));
    }
    Some(if truncated {
        line.text(", and more")
    } else if rows.len() > LIMIT {
        line.text(format!(", and {} more", rows.len() - LIMIT))
    } else {
        line
    })
}
