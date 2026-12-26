//! The host rail's expansion: whether the rail is its collapsed 56 pixels or its expanded 220, how that choice is
//! saved, and how much of the window the expanded rail takes from the main pane.
//!
//! R-JNBM8: the Expand control "expands the whole rail, its foot included, to 220px beside the session list"; R-2G9MF:
//! rail expansion is a helm preference shared by every client, so a window opens with the rail as last left, and a helm
//! with none starts collapsed; and R-WDYX3: "Expanding the rail adds 164px to the sidebar's shown width and takes that
//! space from the main pane". Ported from the old app's `assets/sidebar-width.js` (`storedRailOpen`, `shownWidth`,
//! `mountRailToggle`) and the stylesheet's `--host-rail-width` rules at reference commit `24bc0580`; the old app kept
//! the choice per device in `localStorage`, and the maintainer decided on 2026-11-13 that it becomes the helm's
//! `host_rail_open` preference, starting unset, with nothing carried over.
//!
//! - **The preference row decides.** The rail is expanded exactly while the helm stores `host_rail_open` true; unset,
//!   false, or no preference row at all is collapsed. The list keeps no copy of it: [`Expansion::shown`] reads the
//!   store as the rail draws, so a choice made in another window or by an agent expands or collapses this one as it
//!   arrives.
//! - **The control writes it the way Compact is written** (`super::super::order`, "Compact"): a sparse
//!   `PUT /api/preferences` naming only `host_rail_open`, queued and saved under the preference row's key
//!   ([`super::super::queued_preference`]), shown as the choice waiting or being saved and as the stored value at every
//!   other moment; a press while another preference write is in flight waits for it. It saves the state the pressed
//!   button named, not the opposite of the state at the press (R-DT3YT): an earlier choice can be refused between the
//!   frame that drew the button and the press. So two presses before a new frame ask for the same state. A refused
//!   write is logged and shows nothing. A refusal of the latest write returns the rail to what the helm stores
//!   (R-WTXW1). The parity file records it as a deviation
//!   (`docs/gpui/parity/sidebar-and-session-view.md`, "Deviations from the old app").
//! - **The stored width keeps its meaning.** Expanding adds [`EXTRA`] to the width the sidebar shows, never to the
//!   stored one; `crate::sidebar` has the rule.
//!
//! The write belongs to one UI session, like everything the list keeps per session, but the sidebar must read the
//! expansion with only `&App` (to place its divider's grip and decide whether its header floats), which a
//! [`crate::session::PerSession`] cannot give. So [`Expansion`] records the store it saved under and ignores its write
//! under any other: after a reset the rail shows what the new snapshot stores, a press queued under the old session is
//! never sent, and the next press starts afresh.

#[cfg(test)]
mod tests;

use farhelm_helm_client::{Collections, PathError};
use gpui::{App, Context, EntityId, Pixels, px};

use crate::operations::Command;
use crate::session;
use crate::session_list::queued_preference::QueuedPreference;
use crate::session_list::selection;

/// `--host-rail-width` while the rail is collapsed: its whole width, its right edge included.
const COLLAPSED_WIDTH: f32 = 56.;

/// `html.host-rail-open { --host-rail-width: 220px }`: the expanded rail's whole width.
const EXPANDED_WIDTH: f32 = 220.;

/// What expanding adds to the sidebar's shown width: the difference between the two rail widths (the old script's
/// `RAIL_EXTRA`, which it kept "in sync with app.css" by hand; here it is worked out from them).
pub(crate) const EXTRA: u32 = (EXPANDED_WIDTH - COLLAPSED_WIDTH) as u32;

/// The rail's whole width, its right edge included, expanded or not.
pub(crate) fn width(expanded: bool) -> Pixels {
    px(if expanded {
        EXPANDED_WIDTH
    } else {
        COLLAPSED_WIDTH
    })
}

/// Whether the helm stores the rail expanded in `collections`: only an explicit `true` is, as only the old script's
/// own `"true"` opted a device into the wider rail.
pub(crate) fn stored(collections: &Collections) -> bool {
    selection::preferences(collections).and_then(|preferences| preferences.host_rail_open)
        == Some(true)
}

/// `PUT /api/preferences` naming only `host_rail_open`: sparse, so it never puts back a stale copy of a field another
/// client changed.
fn command(expanded: bool) -> Result<Command, PathError> {
    crate::settings::preference_command(serde_json::json!({ "host_rail_open": expanded }))
}

/// The rail's expansion as this window shows it: the stored preference, or the choice waiting to be sent or being
/// saved. The session list holds one for the window's life and hands it to the sidebar through
/// [`crate::session_list::SessionList::rail_expanded`].
pub(crate) struct Expansion {
    /// The choice waiting to be sent or being saved; while neither, the rail reads the store.
    write: QueuedPreference<bool>,
    /// The store of the UI session the write was made under. The write counts only while that store is the current
    /// one (see the module docs).
    store: Option<EntityId>,
}

impl Expansion {
    /// No choice made: the rail shows what the helm stores.
    pub(crate) fn new() -> Self {
        Expansion {
            write: QueuedPreference::new(false),
            store: None,
        }
    }

    /// Whether the rail is expanded now: the choice waiting or in flight under the current UI session, else the stored
    /// preference. Collapsed while the window is inert.
    pub(crate) fn shown(&self, cx: &App) -> bool {
        let Some(store) = session::current_store(cx) else {
            return false;
        };
        let stored = stored(store.read(cx).collections());
        if self.store == Some(store.entity_id()) {
            return self.write.shown(stored);
        }
        stored
    }

    /// The Expand or Collapse control was pressed: save `expanded`, the state its name promised. Nothing happens while
    /// the window is inert. A press while another preference write is in flight is shown at once and sent once that
    /// write settles, and a refused save is logged and shows nothing (the module docs).
    pub(crate) fn set_expanded(&mut self, expanded: bool, cx: &mut Context<Self>) {
        let Some(store) = session::current_store(cx) else {
            return;
        };
        // A write made under an earlier UI session may still read as saving or queued: a reset drops its reply and its
        // store. It means nothing now, so the new session starts with a fresh one.
        if self.store != Some(store.entity_id()) {
            self.store = Some(store.entity_id());
            self.write = QueuedPreference::new(stored(store.read(cx).collections()));
        }
        QueuedPreference::choose(
            self,
            |expansion: &mut Expansion| &mut expansion.write,
            expanded,
            |expanded| command(*expanded),
            "the rail's expansion",
            cx,
        );
    }
}
