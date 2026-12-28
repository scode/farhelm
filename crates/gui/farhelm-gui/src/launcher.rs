//! The session launcher: New, Clone, Replace with and Restart with, one launcher with one set of controls (R-KAVJ2:
//! "Clone, Replace with and New are one launcher, differing only in what is pre-filled, what is held, and what
//! launching does").
//!
//! Built in pieces. So far:
//!
//! - [`draft`]: what the launcher holds, and every edit to it, with no GPUI types.
//! - [`entry`]: the entry points other surfaces call to open New and Clone, and what they need to draw their triggers;
//!   and a quick launch's: a fresh draft (`direct_prefill`), New opened with a banner or a refusal
//!   (`open_with`), and the open launcher a shortcut applies to (`open_launcher`).
//! - [`launch`]: a submitted New or Clone, from the press of Launch to what its reply opens or brings back, and a quick
//!   launch held while it is prepared out of sight (`view::prepare_unseen`), before it is started or shown.
//! - `pill`: the progress pill and the "Started" report a hidden launcher leaves at the bottom of the window.
//! - `model`: the model field's rules (which catalog rows it lists, what Enter in it means), with no GPUI types.
//!   The Templates editor's model suggestions are its rows for one agent type.
//! - [`recents`]: which recent setups the chosen host's launch history and the helm's launches into new environments
//!   offer, in what order, and a row's words, with no GPUI types.
//! - [`request`]: whether a draft can launch, the one reason it cannot, and the request body it sends: the ordinary
//!   create, or a launch into a new environment (New container, New sandbox), which has its own route and its own
//!   reasons, a new sandbox's checked against the Tensorlake account the launcher reads as it opens.
//! - [`search`]: the composer search's rules (what a query means, the rows it offers, the row preselected, what an
//!   empty result says), with no view.
//! - `destination_rows`: the controls shared with the template editor: Runs on with a new environment's Recipe and
//!   Container host, and the Folder or Managed checkout choice.
//! - [`view`]: the launcher's dialog, drawing a draft and turning the user's input into its edits; its Podman check
//!   requests, account read and build notes for a new environment are in `view::placement`.
//! - `words`: the launcher's own words for agent choices (its chip order, docs link and agent notes); the permission
//!   and effort names other surfaces show too are `crate::permission::words`.
//!
//! The launcher's seams, which the templates-and-quick-launch work plugs into rather than adding a mechanism of its
//! own:
//!
//! - **Edits.** Every hand edit is one method on [`draft::LaunchDraft`] that carries all of the edit's effects
//!   (reconciliation, the remembered wrapper prefix, the escalation banner). Launch templates use the folded YOLO
//!   answer (R-GGHZ4) and go through these methods for other edits (R-VBXRE), as the composer search's
//!   results do (a recent setup instead restores a whole stored launch, as Clone's seeding does). Judge escalation
//!   once after replay. A visible launcher compares with its original draft. A direct sequence starts without
//!   an agent, so its earlier templates supply the comparison points (R-4XYRN).
//! - **What a mode holds.** [`draft::LaunchDraft::holds`] is the one presence check for the fields Restart with and
//!   Replace with hold fixed. [`crate::templates::apply`] treats a template's matching assignment to a held field
//!   as a no-op.
//! - **One submit path.** [`request`] turns a complete draft into its one request body, and [`launch`] sends it and
//!   deals with the reply; a launch started without showing the launcher goes through the same check, body and reply
//!   handling.

mod custom_registration;
pub(crate) mod destination_rows;
pub mod draft;
pub mod entry;
pub mod launch;
pub(crate) mod model;
pub(crate) mod pill;
pub mod recents;
pub mod request;
pub mod search;
pub mod view;
mod words;
pub(crate) use words::HARNESS_PICKER_ORDER;
mod yolo;

#[cfg(test)]
mod browse_tests;
#[cfg(test)]
pub(crate) mod checkout_tests;
#[cfg(test)]
mod custom_flags_tests;
#[cfg(test)]
mod draft_tests;
#[cfg(test)]
pub(crate) mod entry_tests;
#[cfg(test)]
pub(crate) mod environment_launch_tests;
#[cfg(test)]
mod environment_recents_tests;
#[cfg(test)]
pub(crate) mod environment_tests;
#[cfg(test)]
mod environment_view_tests;
#[cfg(test)]
pub(crate) mod escalation_tests;
#[cfg(test)]
mod field_list_tests;
#[cfg(test)]
mod folder_check_tests;
#[cfg(test)]
pub(crate) mod folder_default_tests;
#[cfg(test)]
mod folder_list_tests;
#[cfg(test)]
pub(crate) mod launch_tests;
#[cfg(test)]
mod model_tests;
#[cfg(test)]
mod pending_tests;
#[cfg(test)]
mod recents_tests;
#[cfg(test)]
pub(crate) mod recents_view_tests;
#[cfg(test)]
pub(crate) use recents_view_tests::custom_flag_setups;
#[cfg(test)]
pub(crate) mod recipe_build_tests;
#[cfg(test)]
pub(crate) mod replace_with_tests;
#[cfg(test)]
mod request_tests;
#[cfg(test)]
mod restart_with_tests;
#[cfg(test)]
mod sandbox_view_tests;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod search_view_tests;
#[cfg(test)]
mod typed_model_tests;
#[cfg(test)]
pub(crate) mod view_tests;
#[cfg(test)]
pub(crate) mod wake_tests;
#[cfg(test)]
pub(crate) mod yolo_tests;

use farhelm_helm_client::ApiPath;
use farhelm_proto::launcher::LaunchCatalogModel;
use gpui::App;

use crate::host_text::HostText;
use crate::operations;

/// Read the release's model catalog through the current UI session. The helm serves this on demand. The caller
/// owns when to request it and what to do with the reply.
///
/// Returns whether the request was sent. A `false` result leaves no callback pending. A sent request follows
/// [`operations::read`]'s rules for deferred replies and UI session resets.
pub(crate) fn read_model_catalog(
    cx: &mut App,
    on_read: impl FnOnce(Result<Vec<LaunchCatalogModel>, HostText>, &mut App) + 'static,
) -> bool {
    let Ok(path) = ApiPath::api(&["launch-catalog"]) else {
        return false;
    };
    // Hiding a row in the picker alone would still let its retired owner claim a typed ID.
    // Search, model inference and template validation must all see the same filtered catalog.
    operations::read::<Vec<LaunchCatalogModel>>(
        path,
        "GET /api/launch-catalog",
        cx,
        move |mut reply, cx| {
            if let Ok(models) = &mut reply {
                models.retain(|model| !model.harness.is_retired());
            }
            on_read(reply, cx);
        },
    )
}
