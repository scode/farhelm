//! The Settings dialog: the helm's shared choices, grouped in sections, opened from the gear at the foot of the host
//! rail.
//!
//! `CONTRACT/settings-and-preferences.md` (from R-AP3N5: the rail's gear opens Settings).
//! Ported from the old app's `settings.rs` (`SettingsDialog`) with its header from `hosts/settings_dialog.rs`
//! (`HostDialogHeader`) and its layout from the `.app-settings-*` and `.host-dialog-framed` rules in `app.css`, all at
//! reference commit `24bc0580`. Here's the TLDR of its rules:
//!
//! - **The frame.** The host dialogs' framed header (a gear tile, the title "Settings", the summary, and its own header
//!   close control, "Close settings") over independently scrolling navigation and page panes, with a pinned page
//!   heading and footer. The footer holds Close and any actions for the current page or editor. It is
//!   760 pixels wide and 780 tall, capped by the window, whatever section is shown, so switching sections never moves
//!   the frame or its close controls (`.app-settings-dialog[aria-label="Settings"]`).
//! - **The sections.** A list of section buttons on the left, each with its icon and full label and the solid selection
//!   fill on the one shown, and the shown section beside it under a heading of the same name. Only the sections this
//!   build has are listed, in R-AP3N5's order ([`Section::all`]), and App only while the desktop app's updater runs
//!   ([`Section::listed`]). Each section's state lives in the dialog for as long as it is open, so a hidden section
//!   keeps its pending saves, failure lines and unsaved text (Checkouts' fields); only the shown one is drawn, so Tab
//!   never reaches a hidden control.
//! - **Opening and closing.** [`open`] is the gear's entry point. It opens at Sessions with focus on its first switch
//!   (R-7GS15: "The gear always opens the Sessions section and focuses its first switch"). Everything else that sends
//!   the user to one control uses a [`Link`], which opens the control's page and focuses it once it can take focus: the
//!   messages R-9BKQW lists, a trust hint ([`open_at_agent_trust`]) and a hook hint ([`open_at_hook_setup`]).
//!   Escape, the header's close control and the footer's Close check the same drafts. The close question names changes
//!   even on hidden pages. Saving from it waits for acknowledged writes before closing. Closing returns focus to where
//!   it was before Settings opened (R-JAXZF: the gear only if it held focus then) and sets [`Closings`], so the trust
//!   hint band can read the current trust setting.
//! - **Saving a choice.** Voice's shortcut and microphone, the preference switches, Appearance's choice, Terminal's link
//!   choice and Hosts' idle picker each save one field of the helm's preference row at once, with
//!   [`crate::drafts::save`] under [`OpKey::preferences`]. The workspace trust
//!   switches and Checkouts' spare switch save the same way through their own routes ([`configured`]). While the save
//!   is in flight the control shows the value being saved (its draft); otherwise it shows what the helm stores, so a
//!   refused save shows the stored value again, with the failure line under the control until its next save starts
//!   (R-ZAXXN: a failed save is reported and its attempted change discarded; R-GP73S adds the adjacent error for the
//!   settings it lists). A configuration import that may have replaced a shared choice that saves at once takes its line
//!   away too (R-YBFYG). Nothing is optimistic,
//!   queued, retried or read back. Checkouts' folder and post-clone command are the exception: each is a text field the
//!   user saves explicitly, a [`CheckoutField`] of its own. It retains a refused draft and reads back after either
//!   a done or refused save ([`checkout_field`]). So are Notifications' ntfy alerts: a form the user saves
//!   explicitly, a view of its own ([`ntfy`]). So is Terminal's file-types field, which saves its preference only when
//!   the user presses Save, keeping a refused or malformed draft ([`file_types`]). Voice's preamble works the same
//!   way, with Reset to default treated as an edit ([`voice`]). So is Credentials, whose named
//!   secrets each save under their own key, with the Tensorlake API key form above them ([`credentials`],
//!   [`tensorlake_key`]). Tensorlake draws a second copy of that form over the same account, so a save in either shows
//!   in both, and saves its create-without-asking switch through the account's route, showing only the choice the helm
//!   stored ([`tensorlake`]). Recipes lists the helm's recipes, whose snapshot builds are accepted work under each
//!   recipe's own key, and edits one in place, saving the whole recipe under that key ([`recipes`]); while Recipes
//!   shows an open editor, the dialog pins the editor's actions in the same row as Close, below the editor's status.
//!   Terminal's tunnel switch saves like a switch only when turned off; turned on, it asks the terminal's tunnel
//!   warning, whose Allow saves the consent, and shows the stored choice until the helm pushes it ([`terminal`]). App's
//!   switch is not the helm's at all: it writes the desktop app's own setting through its updater, at once and with a
//!   final answer, so it has no draft and never holds the preference row's key ([`app`]). Containers saves no choice at
//!   all: it shows what the helm reads from its container hosts, and its Refresh and confirmed Deletes are plain
//!   commands, not operations on a key ([`containers`]).
//!
//! **Shared writes.** The operation store admits one request on the preference key at a time. Pressing another
//! control while that key is held leaves the control as it was and gives the reason beside it ([`refused`]).
//! Radios still move keyboard focus when the key refuses a choice. The footer's explicit multi-form Save sequences
//! the form saves, each through its usual key, and stops at the first refusal.
//!
//! NOTE: Not ported yet, each recorded in `docs/gpui/parity/settings-and-hosts.md`. The one-pane layout at 620 pixels
//! wide and below ("‹ Settings" back to the list) is not built, since the window's minimum width is above it. A
//! section switch does not move focus to the shown section's heading, as the old app did so a keyboard user went on
//! from there: the focus coordinator moves focus to a control only while no layer is open, and the heading is not a
//! control. Checkouts' docs link has its own line and can require scrolling even at full dialog height.

mod agent_trust;
mod app;
mod appearance;
pub(crate) mod card;
mod checkout_field;
mod checkouts;
mod choices;
pub(crate) use choices::preference_command;
mod configured;
mod containers;
#[cfg(test)]
mod containers_tests;
#[cfg(test)]
mod credential_tests;
mod credentials;
mod custom_agents;
#[cfg(test)]
pub(crate) use custom_agents::{
    ask_custom_agent_delete_for_golden, hold_custom_agent_save_for_golden,
    stage_custom_agent_draft, stage_custom_agent_save_refusal,
};
pub(crate) mod editing;
#[cfg(test)]
pub(crate) use editing::{stage_ntfy_refusal, stage_settled_key_conflict, stage_unseen_refusal};
mod file_types;
#[cfg(test)]
mod file_types_tests;
pub(crate) mod frame;
mod hook_settings;
mod link;
pub(crate) use link::Link;
/// The credential catalog read, picker and endpoint draft shared by the recipe editor and Host settings' Credentials.
pub(crate) mod named_credentials;
mod ntfy;
pub(crate) use ntfy::waiting_filter_note;
#[cfg(test)]
mod recipe_credential_tests;
#[cfg(test)]
mod recipe_editor_tests;
#[cfg(test)]
mod recipe_leave_tests;
#[cfg(test)]
mod recipe_place_tests;
#[cfg(test)]
pub(crate) use recipe_place_tests::account_place;
#[cfg(test)]
mod recipe_tests;
mod recipes;
mod voice;
#[cfg(test)]
mod voice_tests;
/// A recipe's one-line summary (size, base, packages, tunnels), which Add host's Tensorlake sandbox shows under its Recipe
/// choice as Recipes shows it under the recipe's name, so one recipe never has two descriptions.
pub(crate) use recipes::summary as recipe_summary;
/// The recipe editor, which Add host's Tensorlake sandbox also hosts for its "New recipe…" ([`recipes::Host`]).
pub(crate) use recipes::{
    Departed as RecipeDeparted, Departure as RecipeDeparture, Editor as RecipeEditor,
};
/// A recipe's snapshot build, which the launcher's New sandbox offers for a recipe that has none (`settings/recipes/build.rs`).
pub(crate) use recipes::{
    Places as RecipePlaces, ShownBuilds, SnapshotBuild, Source as BuildSource,
    Surface as BuildSurface, building_now as recipes_building_now, pushed_places as recipe_places,
    recipe_work, refusal_line as recipe_refusal_line, settle_refusals as settle_recipe_refusals,
    snapshot_place,
};
mod refused;
mod search;
mod tensorlake;
mod tensorlake_key;
#[cfg(test)]
mod tensorlake_sandbox_tests;
mod tensorlake_sandboxes;
#[cfg(test)]
pub(crate) use tensorlake_sandboxes::cleanup_key_refusal_for_golden;
#[cfg(test)]
mod tensorlake_key_tests;
mod tensorlake_ssh_key;
#[cfg(test)]
mod tensorlake_tests;
mod terminal;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::{copy_key_counts, copy_menu_counts, select_help, switch_description};
mod transfer;
#[cfg(test)]
pub(crate) use transfer::{
    ask_import_for_golden, check_transfer_credentials_for_golden, fail_export_for_golden,
};
#[cfg(test)]
mod transfer_tests;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use farhelm_helm_client::PathError;
use farhelm_input_mapping::Platform;
use farhelm_proto::LaunchHarness;
use farhelm_proto::ui_channel::{PREFERENCES_KEY, Preferences};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window, div, px, svg,
};

use crate::assets::Icon;
use crate::components::{Button, DialogFrame, HoverHelp, Tier};
use crate::drafts::{self, Draft};
use crate::focus::{self, Mark, ReturnTo};
use crate::layers::{self, Dialog, Dismissal, LayerId};
use crate::operations::{Command, OpKey, Outcome};
use crate::session;
use crate::theme::{self, Preference};

use crate::hook_setup::HookAgent;
use agent_trust::Trust;
use choices::{Choice, Switch};
use configured::Configured;
use search::{Search, Target};
use tensorlake_key::{Place, TensorlakeAccount, TensorlakeKey};

/// What the session view's trust hint band says for an agent, kept with the rest of that agent's trust vocabulary.
pub(crate) use agent_trust::BandWords;
pub use agent_trust::TrustAgent;
pub use checkout_field::{CheckoutField, CheckoutUpdated, FolderScope};
/// The one way the GUI asks the helm for Podman checks, for the launcher too ([`containers::check_container_hosts`]).
pub(crate) use containers::check_container_hosts;
/// The warning that a container host may end sessions at logout, which the launcher shows under its Container host too
/// (`settings/containers/lingering.rs`).
pub(crate) use containers::lingering;
/// The line saying why a press sent nothing, shared with the host settings dialog, whose saves share a host's key the way
/// Settings' share the preference row's.
pub(crate) use refused::Refused;

/// The guarded switch that Settings draws its save-at-once preference switches with, shared with the host settings
/// dialog, whose switches save at once too and can grant agents permissions on the host.
pub(crate) use configured::presented_switch;
use terminal::{LinkClick, TunnelConsent};

/// Hands the helm's stored appearance to the theme, for the main view's subscription to the current UI session. It
/// lives with the section that saves the choice, so the start hook's rule and the reading of the row's word are area
/// code, not shared wiring.
pub(crate) use appearance::follow_stored as follow_stored_appearance;

/// `.app-settings-dialog[aria-label="Settings"]`'s width.
const WIDTH: f32 = 760.;
/// Its height, capped by the window: what the old Checkouts section needed, kept for every section.
const HEIGHT: f32 = 780.;
/// The search shortcut is scoped to the Settings frame, including its header and footer.
pub(crate) const SEARCH_CONTEXT: &str = "Settings";
/// `.host-settings-section`'s gap between a section's heading and its groups.
const SECTION_GAP: f32 = 14.;

/// The header's summary where App is listed: the old dialog's words, true there because App's switch is this device's
/// own setting while every other choice is the helm's.
///
/// NOTE: "and for this device" described the old app, which kept appearance and the status sounds per device. In this
/// app they are helm preferences (the maintainer's decision of 2026-11-13), so only the desktop app's automatic-update
/// choice (Settings → App) is this device's.
const SUMMARY_WITH_APP: &str = "For every host on this helm, plus this app";

/// The header's summary where App is not listed (no updater runs: Linux, and dev or agent builds), where nothing in the
/// dialog belongs to this device. The migration's orchestrator decided on 2026-11-15 that the words follow whether App
/// is listed, dropping "and for this device" without it. The old app at reference commit `24bc0580` had only the one
/// summary, so these are its words cut short rather than words of their own.
const SUMMARY: &str = "For every host on this helm";

/// The footer explains why forms and ordinary switches behave differently. True on every page that draws it, which is
/// why Notifications has a note of its own ([`NOTIFICATIONS_NOTE`]). Search results, which mix pages, draw it too.
const FOOTER_NOTE: &str = "Switches save right away. Form changes wait for Save.";

/// Notifications names the cards because the switches in the Blocked agents and ntfy form wait for Save.
const NOTIFICATIONS_NOTE: &str =
    "Sounds and announcements save right away. Blocked agents and ntfy alerts wait for Save.";

/// Both close buttons and Escape go through the same draft check.
const CLOSE_HELP: &str = "Close Settings. Farhelm asks first if you have unsaved changes.";
const SOUNDS_ID: &str = "settings-sounds";
const SOUNDS_LABEL: &str = "Sounds";
const SOUNDS_HELP: &str = "No sound plays for the session you're currently viewing.";

/// Open Settings at Sessions with focus on its first switch, on top of everything else in `window`: the gear's entry
/// point (R-7GS15: "The gear always opens the Sessions section and focuses its first switch").
///
/// `opener` is the gear's focus handle and `mark` the [`Mark`] taken in its click handler. Settings names the gear
/// ([`ReturnTo::Control`]), and closing returns focus to where it was before Settings opened (R-JAXZF, R-DK175): to the
/// gear when the gear held focus then (reached with Tab, or clicked on Linux), and otherwise to what did, as after a
/// macOS click, which leaves the gear unfocused. Nothing opens when the user has moved on since `mark` or the window is
/// inert.
///
/// Returns the dialog's layer, or `None` when nothing opened.
pub fn open(
    opener: &FocusHandle,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    open_at(Section::Sessions, opener, mark, window, cx)
}

/// [`open`], at `section` with focus on its first control (on the dialog itself for pages whose first control needs
/// its own focus handling, [`Section::first`]). The screenshot goldens call it for each section. A [`Link`] opens
/// through [`open_dialog`], the form that also hands back the dialog.
pub(crate) fn open_at(
    section: Section,
    opener: &FocusHandle,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    open_dialog(section, opener, mark, window, cx).map(|(layer, _)| layer)
}

/// [`open_at`], handing back the dialog too, for an entry point that tells it more.
fn open_dialog(
    section: Section,
    opener: &FocusHandle,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<(LayerId, Entity<SettingsDialog>)> {
    // An inert window has no store to draw the switches from, and nothing to save through.
    let store = session::current_store(cx)?;
    if focus::has_moved_on(mark, cx) {
        return None;
    }
    let dialog = cx.new(|cx| {
        cx.observe(&store, |dialog: &mut SettingsDialog, _, cx| {
            dialog.cache_focus_recovery(cx);
            cx.notify();
        })
        .detach();
        SettingsDialog::new(section.clone(), window, cx)
    });
    let container = cx.focus_handle();
    let start = dialog
        .read(cx)
        .start(&section, cx)
        .unwrap_or_else(|| container.clone());
    let layer = layers::open_dialog_with_shortcuts(
        Dialog {
            view: dialog.clone().into(),
            container: container.clone(),
            start,
            subject: None,
            // None on purpose: Enter on the dialog itself does nothing, as in the old app, where container Enter never
            // toggled a choice (`settings.spec.ts`, "settings gap keeps focus while text and container Enter keep their
            // own behavior").
            main_action: None,
            // R-K8WN2 lists the dialogs that share the Settings installer among those that keep focus on the control in
            // use, and the old Settings did (`DialogFocus::remembered`, whose gap rule is on).
            keeps_focus_on_empty_click: true,
            returns_to: ReturnTo::Control(opener.clone()),
            // Escape and either close button check every loaded form, including drafts on hidden pages.
            on_dismiss: Some(Rc::new({
                let dialog = dialog.downgrade();
                move |window: &mut Window, cx: &mut App| {
                    dialog
                        .update(cx, |dialog, cx| dialog.ask_to_close(window, cx))
                        .unwrap_or(Dismissal::Close)
                }
            })),
            placement: layers::DialogPlacement::Centered,
            dismiss_on_outside_press: false,
        },
        SEARCH_CONTEXT,
        vec![
            layers::DialogShortcut::new(
                crate::actions::SearchSettings,
                Rc::new({
                    let dialog = dialog.downgrade();
                    move |window, cx| {
                        let _ = dialog.update(cx, |dialog, cx| dialog.search.focus(window, cx));
                    }
                }),
            ),
            // The Edit menu's Copy, for the selectable help. It belongs to the whole dialog so that it works
            // before the read answers, when the dialog itself holds focus. The copy keys need nothing here: the
            // root view handles them in every layer (`crate::root::wrap`).
            layers::DialogShortcut::new(
                crate::actions::CopyTerminalSelection,
                Rc::new(crate::components::copy_selected_text),
            ),
        ],
        mark,
        window,
        cx,
    )?;
    dialog.update(cx, |dialog, cx| {
        dialog.layer = Some(layer);
        dialog.show(section, window, cx);
    });
    #[cfg(test)]
    layers::record_opened(&dialog, cx);
    Some((layer, dialog))
}

/// Set each time a Settings dialog is released, however it closed (Escape, a close control, a reset's `close_all`), so
/// observing it is how a view learns that Settings closed: the trust hint band reads its agent's trust again then,
/// since the helm does not push trust and the user may have changed it in Settings, whichever entry point opened it
/// (`crate::session_pane::trust_band`). A dialog whose opening was refused is released too, which costs the band one
/// more read.
pub(crate) struct Closings;

impl gpui::Global for Closings {}

/// The trust hint band's Settings button opens the agent's own page at its trust switch. The hint's button and its
/// click mark are the opener and mark, as in [`open`].
///
/// The switch is unavailable until the section's read of the agent's trust answers ([`agent_trust`]), and an
/// unavailable control cannot hold focus. The dialog holds focus until the read succeeds and the coordinator sees
/// an available switch. A key or click after `mark`, including a click that leaves focus in place, ends the handover.
/// When the read fails, the dialog keeps focus and shows the failure beside the switch.
///
/// NOTE: Trust is not pushed. A hint band that shows only while its agent's trust is off (R-WKF9D) does not learn from
/// this function that the user turned trust on in Settings: it returns only the layer. As the old band did, the
/// session view's band reads trust again when Settings closes, by observing [`Closings`].
pub fn open_at_agent_trust(
    agent: TrustAgent,
    opener: &FocusHandle,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    Link::Trust(agent).open(opener, mark, window, cx)
}

/// Open the agent's settings and focus the setup switch once the helm confirms its current value.
pub(crate) fn open_at_hook_setup(
    agent: HookAgent,
    opener: &FocusHandle,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    Link::HookSetup(agent).open(opener, mark, window, cx)
}

/// Read explicit consent from its configuration route. Failed reads never stand for an off switch.
pub(crate) fn read_hook_setup(
    agent: HookAgent,
    cx: &mut App,
    on_read: impl FnOnce(Result<bool, crate::host_text::HostText>, &mut App) + 'static,
) {
    configured::read_enabled(agent.route(), cx, on_read);
}

/// Persist the same all-hosts switch from Settings and the launch prompt.
pub(crate) fn hook_setup_command(agent: HookAgent, enabled: bool) -> Result<Command, PathError> {
    configured::enabled_command(agent.route(), enabled)
}

/// Store the dismissal both surfaces observe, using the Settings preference field and operation key.
pub(crate) fn dismiss_hook_setup_command(agent: HookAgent) -> Result<Command, PathError> {
    Choice::ShowHookSetupHint(agent).command(false)
}

/// `PUT /api/preferences` turning `agent`'s "Show the hint when ... asks about a managed checkout" off, exactly as its
/// switch here saves it: for the trust hint band's Don't show again, which stores the same shared dismissal. `None` for
/// an agent without a hint (Pi).
pub(crate) fn hide_trust_hint_command(
    agent: TrustAgent,
) -> Option<Result<crate::operations::Command, farhelm_helm_client::PathError>> {
    agent.hint().map(|choice| choice.command(false))
}

/// Whether the pushed preference row lets `agent`'s trust hint show, by the rule its switch here reads (shown unless
/// the dismissal is stored `true`): for the trust hint band, so the two never disagree on an unset field. Never for an
/// agent without a hint (Pi).
pub(crate) fn trust_hint_shown(agent: TrustAgent, cx: &App) -> bool {
    let store = session::current_store(cx);
    let collections = store.as_ref().map(|store| store.read(cx).collections());
    let preferences = collections.and_then(|all| all.get::<Preferences>(PREFERENCES_KEY));
    agent
        .hint()
        .is_some_and(|choice| choice.stored(preferences))
}

/// `PUT /api/preferences` turning "Set up new hosts without asking" on, exactly as its switch here saves it: for the
/// host setup confirmation's permanent answer, which sets the same preference.
pub(crate) fn skip_host_setup_command()
-> Result<crate::operations::Command, farhelm_helm_client::PathError> {
    Choice::SkipHostSetupConfirmation.command(true)
}

/// `PUT /api/preferences` turning "Remove hosts without asking" on, exactly as its switch here saves it: for the host
/// removal confirmation's permanent answer, which sets the same preference.
pub(crate) fn skip_host_remove_command()
-> Result<crate::operations::Command, farhelm_helm_client::PathError> {
    Choice::SkipHostRemoveConfirmation.command(true)
}

/// `PUT /api/preferences` turning "Update remote hosts automatically" on, exactly as its switch here saves it: for the
/// attention list's Always update and its Try again ([`crate::hosts::status::always_update`]), which set the same
/// preference.
pub(crate) fn auto_update_command()
-> Result<crate::operations::Command, farhelm_helm_client::PathError> {
    Choice::AutoUpdateRemoteHosts.command(true)
}

/// Decide the open Settings dialog's tunnel switch for `platform` ([`SettingsDialog::decide_tunnels_for`]), for a
/// golden that pictures the Mac's Terminal section on any machine. Reaches the dialog through the handle the dialog's
/// opening records for tests. Panics when no dialog is open: called too early, it would otherwise leave the switch
/// decided for this machine's platform, and a test of that same platform would pass without testing anything.
#[cfg(test)]
pub(crate) fn decide_tunnels_for_opened(platform: Platform, cx: &mut App) {
    match layers::last_opened::<SettingsDialog>(cx) {
        Some(dialog) => dialog.update(cx, |dialog, cx| dialog.decide_tunnels_for(platform, cx)),
        None => panic!("no Settings dialog is open to decide its tunnel switch for"),
    }
}

/// Show a settled search in a golden without waiting for synthetic keyboard events before the first paint.
#[cfg(test)]
pub(crate) fn search_for_opened(query: &str, window: &mut Window, cx: &mut App) {
    let dialog =
        layers::last_opened::<SettingsDialog>(cx).expect("Settings is open for its golden");
    dialog.update(cx, |dialog, cx| {
        dialog.search.set_query(query, window, cx);
        dialog.search.focus(window, cx);
        cx.notify();
    });
}

/// The field each draft golden edits. A pending read leaves the input unavailable.
#[cfg(test)]
pub(crate) fn draft_input_for_opened(
    section: Section,
    cx: &App,
) -> Option<crate::components::TextInputState> {
    let dialog = layers::last_opened::<SettingsDialog>(cx)?;
    let dialog = dialog.read(cx);
    match section {
        Section::Terminal => Some(dialog.file_types.as_ref()?.read(cx).input_for_golden()),
        Section::Checkouts => dialog
            .checkout_fields
            .as_ref()?
            .folder
            .read(cx)
            .input_for_golden(),
        Section::Notifications => {
            let alerts = dialog.ntfy.as_ref()?.read(cx);
            alerts.search_focus(ntfy::Switch::Enabled)?;
            Some(alerts.topic_input())
        }
        Section::Recipes => dialog
            .recipes
            .as_ref()?
            .read(cx)
            .editor()?
            .read(cx)
            .field("recipe-name")
            .cloned(),
        Section::Credentials => Some(
            dialog
                .credentials
                .as_ref()?
                .read(cx)
                .visible_editor()?
                .read(cx)
                .secret_for_golden(),
        ),
        _ => None,
    }
}

/// The edited golden verifies that the real form accepted the staged input before the scene can settle.
#[cfg(test)]
pub(crate) fn draft_changed_for_opened(section: Section, cx: &App) -> bool {
    layers::last_opened::<SettingsDialog>(cx)
        .is_some_and(|dialog| dialog.read(cx).section_edited(&section, cx))
}

/// Move an open golden to a second form, using the same page transition as its navigation.
#[cfg(test)]
pub(crate) fn show_for_opened(section: Section, window: &mut Window, cx: &mut App) {
    let dialog =
        layers::last_opened::<SettingsDialog>(cx).expect("Settings is open for its golden");
    dialog.update(cx, |dialog, cx| dialog.show(section, window, cx));
}

/// Open a new recipe's editor in the open Settings dialog's Recipes section, as New recipe does, for the golden that
/// pictures the editor. Panics when no dialog is open or Recipes was never shown, which would leave the golden picturing
/// the list instead.
#[cfg(test)]
pub(crate) fn open_new_recipe_for_opened(window: &mut Window, cx: &mut App) {
    let recipes = layers::last_opened::<SettingsDialog>(cx)
        .and_then(|dialog| dialog.read(cx).recipes.clone());
    match recipes {
        Some(recipes) => recipes.update(cx, |recipes, cx| recipes.open_editor(None, window, cx)),
        None => panic!("no Settings dialog shows Recipes to open the recipe editor in"),
    }
}

/// The saved-recipe scenes stage either the first Delete or the follow-up
/// that needs explicit consent to forget an absent image capture.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) enum SavedRecipeQuestion {
    Delete,
    DeleteAnyway,
}

/// Stage the real saved-recipe editor and optionally open its inline delete question.
#[cfg(test)]
pub(crate) fn open_saved_recipe_for_opened(
    question: Option<SavedRecipeQuestion>,
    window: &mut Window,
    cx: &mut App,
) {
    let editor = open_saved_recipe(window, cx);
    if let Some(question) = question {
        editor.update(cx, |editor, cx| {
            editor.ask_delete_for_golden(question, window, cx)
        });
    }
}

/// Stage the real saved-recipe editor as a Delete refused over three hosts leaves it: hosts 4 and 5, which the scene's
/// host list may hold, and host 6, which it does not.
#[cfg(test)]
pub(crate) fn open_refused_recipe_for_opened(window: &mut Window, cx: &mut App) {
    let editor = open_saved_recipe(window, cx);
    editor.update(cx, |editor, cx| {
        editor.refuse_delete_for_golden(
            &[
                (4, "gpubox"),
                (5, "parser-rewrite"),
                (6, "farhelm-host-k7q2"),
            ],
            cx,
        )
    });
}

/// The editor of the fixture recipe `rust-dev`, opened in the Settings dialog on screen.
#[cfg(test)]
fn open_saved_recipe(window: &mut Window, cx: &mut App) -> gpui::Entity<recipes::Editor> {
    let saved = recipe_tests::entry("rust-dev", recipe_tests::idle(), serde_json::Value::Null);
    let saved = serde_json::from_value(saved).expect("the saved recipe fixture decodes");
    let recipes = layers::last_opened::<SettingsDialog>(cx)
        .and_then(|dialog| dialog.read(cx).recipes.clone())
        .expect("Settings is open at Recipes for its golden");
    recipes.update(cx, |recipes, cx| {
        recipes.open_editor(Some(&saved), window, cx);
        recipes.editor().expect("the saved recipe editor is open")
    })
}

/// Open the in-place editor of a new API endpoint token on a staged Credentials page.
#[cfg(test)]
pub(crate) fn open_endpoint_credential_for_opened(window: &mut Window, cx: &mut App) {
    let credentials = layers::last_opened::<SettingsDialog>(cx)
        .and_then(|dialog| dialog.read(cx).credentials.clone())
        .expect("Settings is open at Credentials for its golden");
    credentials.update(cx, |credentials, cx| {
        credentials.open_endpoint_editor_for_golden(window, cx)
    });
}

/// A staged inline question has to wait for the fake helm's leftovers response.
#[cfg(test)]
pub(crate) fn ask_first_container_for_opened(window: &mut Window, cx: &mut App) -> bool {
    let Some(containers) = layers::last_opened::<SettingsDialog>(cx)
        .and_then(|dialog| dialog.read(cx).containers.clone())
    else {
        return false;
    };
    let Some(row) = containers.read(cx).first_leftover_for_golden() else {
        return false;
    };
    containers.update(cx, |containers, cx| {
        containers.ask_for_golden(row, window, cx)
    });
    true
}

/// Wait for the recipe editor's initial focus before moving the viewport in its end scene.
#[cfg(test)]
pub(crate) fn page_scroll_for_opened(
    wait_for_recipe_focus: bool,
    window: &Window,
    cx: &App,
) -> Option<ScrollHandle> {
    let dialog = layers::last_opened::<SettingsDialog>(cx)?;
    let dialog = dialog.read(cx);
    if wait_for_recipe_focus {
        let editor = dialog.recipes.as_ref()?.read(cx).editor()?;
        if !editor.read(cx).start(cx).is_focused(window) {
            return None;
        }
    }
    Some(dialog.page_scroll.clone())
}

/// The helm's preference row, if it pushed one.
fn preferences(collections: &farhelm_helm_client::Collections) -> Option<&Preferences> {
    collections.get::<Preferences>(PREFERENCES_KEY)
}

/// A launch must use the helm's pushed value. A pending switch or an old launch
/// selection says nothing about whether the user still allows new sessions.
pub(crate) fn claude_allowed(cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        Choice::AllowClaudeDirect.stored(preferences(store.read(cx).collections()))
    })
}

/// Every entry point must show the same terms. The link leaves the question open and pressing
/// Enter on the initial answer leaves the preference alone. Each accepted save calls `saving`
/// so the launcher can record the user's decision even if the write fails. Only a confirmed
/// save can call `stored` to continue the launch.
pub(crate) fn ask_claude_consent(
    subject: crate::layers::Subject,
    home_on_escape: bool,
    saving: impl Fn(&mut App) + 'static,
    stored: impl FnOnce(Mark, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    use crate::prompt::{self, Answer, Question};
    use std::cell::Cell;

    let question = Question::new(
        "Enable Claude (Farhelm)?",
        Answer::new("I accept the risk and enable Claude (Farhelm)",
            HoverHelp::tooltip("Allow starting and restarting Claude (Farhelm) sessions on this helm"),
            Tier::Primary),
        (),
    )
    .line("There’s been confusion about what Anthropic’s terms allow when using a Claude subscription through another app. Out of caution, we ask you to take responsibility for any risk under those terms if you use a subscription.")
    .line("Farhelm uses Anthropic’s official Agent SDK to run your installed Claude Code on the session host. Claude handles sign-in and uses that host’s account settings. Usage charges may apply.")
    .line("Farhelm doesn’t provide an account, modify your Claude installation or check whether your subscription covers this use.")
    .link("Read Anthropic’s guidance", "https://code.claude.com/docs/en/legal-and-compliance", HoverHelp::tooltip("Open Anthropic’s guidance in your browser"))
    .width(px(620.))
    .starts_on_cancel()
    .keeps_focus_on_empty_click();

    // Only a Restart from the session header sends Escape home.
    // Explicit Cancel always returns to the opener.
    let question = if home_on_escape {
        question.returns_home_on_escape()
    } else {
        question
    };

    // A retry gets a new attempt. Only the first successful save can resume
    // the original action, and only while its question still belongs to it.
    let layer = Rc::new(Cell::new(None));
    let active = layer.clone();
    let stored = Rc::new(Cell::new(Some(stored)));
    let opened = prompt::ask_fallible(
        question,
        Some(subject),
        &Mark::take(cx),
        move |(), attempt, window, cx| {
            // The user can move on while this write is pending. A retry is
            // another answer, so date the launch from this attempt (R-C6E1B).
            let accepted = Mark::take(cx);
            let Some(operations) = session::current_operations(cx) else {
                return attempt.failed("Connection reset. Try again.", cx);
            };
            let Ok(command) = Choice::AllowClaudeDirect.command(true) else {
                return attempt.failed("Could not save Allow Claude (Farhelm).", cx);
            };
            let handle = window.window_handle();
            let layer = active.clone();
            let stored = stored.clone();
            // start hands the attempt to the reply only if it accepts the command.
            let pending = Rc::new(Cell::new(Some(attempt)));
            let reply = pending.clone();
            let started = operations.update(cx, |operations, cx| {
                operations.start(&OpKey::preferences(), command, cx, move |settled, cx| {
                    let Some(attempt) = reply.take() else { return };
                    if let Outcome::Refused(reason) = &settled.outcome {
                        return attempt.failed(crate::host_text::HostSentence::new("claude-consent-refusal").host(&reason.words), cx);
                    }
                    if !matches!(settled.outcome, Outcome::Done(_)) || !claude_allowed(cx) {
                        return attempt.failed("Could not confirm Allow Claude (Farhelm). Check Settings and try again.", cx);
                    }
                    let open = layer.get().is_some_and(|id| handle.update(cx, |_,window,cx| layers::is_open(id,window,cx)).unwrap_or(false));
                    attempt.succeeded(cx);
                    if open && let Some(resume) = stored.take() {
                        cx.defer(move |cx| resume(accepted, cx));
                    }
                })
            });
            if started.is_ok() {
                saving(cx);
            }
            if let Err(reason) = started
                && let Some(attempt) = pending.take()
            {
                let message = if matches!(reason, crate::operations::NotStarted::Busy(_)) {
                    format!("Not saved: {}", crate::operations::NotStarted::BUSY_REASON)
                } else {
                    "Could not save Allow Claude (Farhelm). Try again.".to_string()
                };
                attempt.failed(message, cx);
            }
        },
        window,
        cx,
    );
    layer.set(opened);
}

const CLAUDE_SETUP: &str = "On the session host, install Claude Code and Node.js, then install the Claude Agent SDK globally with npm. Under Claude Code, turn on Allow Claude (Farhelm) and folder trust. Project hooks, commands and servers may run without asking.";
const CLAUDE_ALLOW_LINK: &str = "settings-open-claude-allow";
const CLAUDE_TRUST_LINK: &str = "settings-open-claude-trust";

const NO_AGENT_SETTINGS: &str = "This agent has no settings.";
const NO_AGENT_SETTINGS_ID: &str = "settings-agent-empty";

/// Direct integrations don't need hooks for conversation tracking. Folder trust depends on the agent.
const EXPERIMENTAL_AGENT: &str = "Experimental. Farhelm draws these sessions itself with a transcript and prompt \
     editor instead of the agent's terminal UI. No hook setup is needed. Details may still change.";
const CODEX_TRUST_LINK_ID: &str = "settings-open-codex-trust";
const CODEX_TRUST_LINK: &str = "Open Codex folder trust";
const CODEX_TRUST_HELP: &str = "Codex (Farhelm) uses your existing Codex sign-in on the session host. \
    Codex handles your credentials. Terminal Codex and Codex (Farhelm) share the folder trust switch under Agents → Codex.";
/// The element id of the [`EXPERIMENTAL_AGENT`] note, which settings search jumps to.
const EXPERIMENTAL_AGENT_ID: &str = "settings-agent-experimental";
/// The name settings search lists the [`EXPERIMENTAL_AGENT`] note under; the note itself draws no heading.
const EXPERIMENTAL_AGENT_LABEL: &str = "Experimental integration";

/// A section of the dialog.
///
/// Ordinary pages have an explicit order. Agent pages are derived from the launch harnesses so an agent appears even
/// when Farhelm has no settings for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Section {
    Sessions,
    Appearance,
    Hosts,
    Recipes,
    /// The helm's Tensorlake account: its API key and whether sandboxes are created without asking ([`tensorlake`]).
    Tensorlake,
    /// Whether each container host can run containers, and the containers this helm left behind ([`containers`]).
    Containers,
    Credentials,
    Terminal,
    Voice,
    Checkouts,
    Agent(LaunchHarness),
    /// The ID stays stable when the helm pushes a rename.
    CustomAgent(String),
    AddCustomAgent,
    Notifications,
    /// The desktop app's own automatic-updates switch, listed only while its updater runs ([`Section::listed`]).
    App,
    /// Export & import: saving this helm's configuration to a file and replacing it from one ([`transfer`]).
    Transfer,
}

impl Section {
    /// Settings navigation and search share this order so results follow the same sequence as the section list.
    fn all() -> impl Iterator<Item = Section> {
        [
            Section::Sessions,
            Section::Appearance,
            Section::Terminal,
            Section::Voice,
            Section::Notifications,
            Section::Credentials,
            Section::Transfer,
            Section::App,
            Section::Hosts,
            Section::Checkouts,
            Section::Containers,
            Section::Recipes,
            Section::Tensorlake,
        ]
        .into_iter()
        .chain(
            LaunchHarness::BUILT_INS
                .iter()
                .copied()
                .filter(|harness| !harness.is_shell())
                .map(Section::Agent),
        )
        .chain([Section::AddCustomAgent])
    }

    /// Whether the dialog lists this section in this app: every section in [`Section::all`], except App, which only a
    /// desktop app whose updater runs has (R-AP3N5: "App shows only with an active updater"). The updater's own answer
    /// decides, so no platform or build is checked here.
    fn listed(&self, cx: &App) -> bool {
        match self {
            Section::App => crate::desktop::updates::runs(cx),
            Section::Sessions
            | Section::Appearance
            | Section::Hosts
            | Section::Recipes
            | Section::Tensorlake
            | Section::Containers
            | Section::Credentials
            | Section::Terminal
            | Section::Voice
            | Section::Checkouts
            | Section::Agent(_)
            | Section::CustomAgent(_)
            | Section::AddCustomAgent
            | Section::Notifications
            | Section::Transfer => true,
        }
    }

    /// Search uses the same stable suffix as the navigation button.
    fn key(&self) -> String {
        self.nav_button_id()
            .trim_start_matches("settings-section-")
            .to_owned()
    }

    /// Element IDs stay the same as settings move within a page or groups change position.
    fn button_id(&self) -> &'static str {
        match self {
            Section::Sessions => "settings-section-sessions",
            Section::Appearance => "settings-section-appearance",
            Section::Hosts => "settings-section-hosts",
            Section::Recipes => "settings-section-recipes",
            Section::Tensorlake => "settings-section-tensorlake",
            Section::Containers => "settings-section-containers",
            Section::Credentials => "settings-section-credentials",
            Section::Terminal => "settings-section-terminal",
            Section::Voice => "settings-section-voice",
            Section::Checkouts => "settings-section-checkouts",
            Section::Agent(harness) => crate::harness::settings_button_id(*harness),
            Section::CustomAgent(_) => "settings-section-custom-agent",
            Section::AddCustomAgent => "settings-section-add-custom-agent",
            Section::Notifications => "settings-section-notifications",
            Section::App => "settings-section-app",
            Section::Transfer => "settings-section-transfer",
        }
    }

    /// The section's name, on its button and as its heading.
    fn label(&self) -> &'static str {
        match self {
            Section::Sessions => "Sessions",
            Section::Appearance => "Appearance",
            Section::Hosts => "Hosts",
            Section::Recipes => "Recipes",
            Section::Tensorlake => "Tensorlake",
            Section::Containers => "Containers",
            Section::Credentials => "Credentials",
            Section::Terminal => "Terminal",
            Section::Voice => "Voice",
            Section::Checkouts => "Checkouts",
            Section::Agent(harness) => crate::harness::name(*harness),
            Section::CustomAgent(_) => "Custom agent",
            Section::AddCustomAgent => "+ Add custom agent",
            Section::Notifications => "Notifications",
            Section::App => "App",
            Section::Transfer => "Export & import",
        }
    }

    /// The section's glyph on its button, the old app's (`settings_section_icon`).
    fn icon(&self) -> Icon {
        match self {
            Section::Sessions => Icon::Sessions,
            Section::Appearance => Icon::Appearance,
            Section::Hosts => Icon::Hosts,
            Section::Recipes => Icon::Folder,
            Section::Tensorlake => Icon::Key,
            Section::Containers => Icon::EnvironmentContainer,
            Section::Credentials => Icon::Lock,
            Section::Terminal => Icon::Terminal,
            Section::Voice => Icon::Microphone,
            Section::Checkouts => Icon::Branch,
            Section::Agent(harness) => crate::harness::icon(crate::harness::glyph(*harness)),
            Section::CustomAgent(_) | Section::AddCustomAgent => Icon::HarnessCustom,
            Section::Notifications => Icon::Bell,
            Section::App => Icon::App,
            Section::Transfer => Icon::Document,
        }
    }

    /// The control focus starts on when Settings opens at this section, if it starts on a switch. Voice has no
    /// switch. Appearance and Terminal start with a radio group whose handles live in the component's own element
    /// state, so opening there focuses the dialog itself (see [`open_at`]).
    /// Agent pages return `None` too, since their trust switch is unavailable until the section's read answers
    /// ([`open_at_agent_trust`]). Checkouts starts with a text field that stays read-only until its read answers.
    /// Credentials, Recipes and Tensorlake also wait for their reads ([`credentials`], [`recipes`], [`tensorlake`]).
    /// Only their goldens open at these sections.
    /// `None` for Containers too, whose first control, Refresh, belongs to a view made as the section first
    /// shows ([`containers`]); only its golden opens there. `None` for Notifications too, although its first control,
    /// the waiting sound's switch, could take focus: nothing in the app opens Settings there (only its golden and its
    /// tests do), and the ntfy form's tests walk Tab from the dialog itself. `None` for App as well, whose switch is
    /// not a preference [`Choice`]: [`SettingsDialog::start`] gives it its own handle.
    fn first(&self) -> Option<Choice> {
        match self {
            Section::Sessions => Some(Choice::SkipSessionConfirmations),
            Section::Appearance => None,
            Section::Hosts => Some(Choice::AutoUpdateRemoteHosts),
            Section::Recipes => None,
            Section::Tensorlake => None,
            Section::Containers => None,
            Section::Credentials => None,
            Section::Terminal => None,
            Section::Voice => None,
            Section::Checkouts => None,
            Section::Agent(_) => None,
            Section::CustomAgent(_) | Section::AddCustomAgent => None,
            Section::Notifications => None,
            Section::App => None,
            Section::Transfer => None,
        }
    }
}

/// The open dialog: which section is shown, every section's state, and its layer.
pub(crate) struct SettingsDialog {
    /// The section drawn beside the list; the others keep their state undrawn.
    shown: Section,
    /// Search temporarily replaces the page. Keep its scroll offset in the dialog so clearing the query restores it.
    page_scroll: ScrollHandle,
    /// One scroll for the next draw, requested by Save, close, a marked section or Export & import.
    /// Navigation and search cancel it before layout so the next page can reveal its own target.
    close_scroll: Option<editing::CloseScroll>,
    /// The footer's Close button. It is the one control a close stopped by missed hosts can leave focus on without
    /// scrolling the Credentials page, so that page's editor asks focus recovery for it ([`credentials::Credentials`]).
    close_focus: FocusHandle,
    /// The explicit saves still owned by the last footer Save or close Save, sent one at a time.
    save_loop: Option<editing::SaveLoop>,
    /// One slot suffices (R-RY5HT). Only a
    /// write started here has a page we can name when it holds a close.
    pending_choice: Option<Section>,
    /// A closing Save can stop on a page hidden by search or another editor.
    /// Keep its explanation in the frame, independent of either page's notices.
    close_outcome: Option<editing::CloseOutcome>,
    /// The notices region remembers its scroll position. Reveal a new explanation
    /// once, then let the user scroll down to the editor's own messages.
    /// Remember whether the form was showing too. Coming back to a page
    /// acknowledges its report, but repainting the same page does not.
    drawn_close_outcome: Option<(gpui::SharedString, bool)>,
    /// One candidate per form until its page is drawn. Either checkout field can turn clean after its
    /// reload, even while closing Save is working on the other (R-6EQWQ).
    unseen_refusals: Vec<editing::CloseRefusal>,
    /// What the page footer's Save and Discard were last drawn offering, with whether the window has shown it, and
    /// whether Discard was drawn and Save busy ([`SettingsDialog::page_answers`]).
    page_frame: crate::prompt::ActionFrame<editing::PageAction, (bool, bool)>,
    /// What a custom agent page's footer Save and Discard were last drawn offering, with whether they were enabled and
    /// busy ([`SettingsDialog::custom_footer`]). One per dialog rather than per editor, so returning to a page always
    /// draws a fresh snapshot the window has not presented yet.
    custom_frame: crate::prompt::ActionFrame<custom_agents::FooterAction, (bool, bool, bool)>,
    /// A Close or Escape waiting for work to settle before it asks or closes (R-NR1D5).
    close_waiting: Option<editing::PendingClose>,
    /// The window the dialog is drawn in, for completions that arrive with no window at hand.
    window: AnyWindowHandle,
    /// Wakes a waiting close when a preference save that no Settings form owns settles
    /// ([`SettingsDialog::operations_changed`]).
    _operations: Option<Subscription>,
    /// A close Save was refused because it cannot pick one of two different replacement keys for the same account.
    /// Credentials says so only while the two typed keys still differ: the flag alone would keep the message after one
    /// of them was emptied or made the same.
    key_conflict: bool,
    /// The field lives with the dialog. Searching temporarily replaces the right pane and keeps its section state.
    search: Search,
    /// One per [`Choice`], in [`Choice::ALL`]'s order, whichever section draws it.
    switches: Vec<Switch>,
    /// Only a pending save and its refusal live here. The picker otherwise follows the pushed row, including
    /// durations set through the API that aren't among the presets.
    idle_auto_suspend: Draft<u32>,
    idle_focus: FocusHandle,
    /// Appearance's radio group: like a switch's draft, it holds the value being saved and the last refusal, and its
    /// loaded value never reaches the screen ([`appearance::section`]).
    appearance: Draft<Preference>,
    /// Terminal's link choice: like a switch's draft, it holds the value being saved and the last refusal, and its
    /// loaded value never reaches the screen ([`terminal::links`]).
    link_click: Draft<LinkClick>,
    /// The link choice's option that Tab enters it on, as last drawn ([`RadioGroup::report_entry_handle`]): the control
    /// a close stopped by the choice's refused save reveals, with its failure line under the group.
    link_click_entry: Rc<RefCell<Option<FocusHandle>>>,
    /// Terminal's tunnel switch: its off save, the last failure in either direction and its focus handle
    /// ([`terminal::tunnel_switch`]).
    tunnels: TunnelConsent,
    /// Trust switches, in [`TrustAgent::ALL`]'s order. Each page reads its own switch the first time it is shown.
    trust: Vec<Trust>,
    /// The link lives on the direct agent's page. The switch's own handle belongs to the destination page.
    codex_trust_link: FocusHandle,
    claude_allow_link: FocusHandle,
    claude_trust_link: FocusHandle,
    /// Configuration switches are read on demand by the two agent pages.
    hooks: [hook_settings::HookSwitch; 2],
    /// Checkouts' two explicitly saved fields, made the first time the section is shown in this opening, which is when
    /// they read their routes.
    checkout_fields: Option<CheckoutFields>,
    /// Checkouts' spare switch. Its read is sent with the fields', so `checkout_fields` also says whether it was sent.
    spare: Configured,
    spare_focus: FocusHandle,
    /// Pending clears and their last answers belong to this opening, even while another section is showing.
    cache_clears: HashMap<i64, checkouts::CacheClear>,
    /// The whole group, including the empty state. The heading alone would clip the first row.
    cache_bounds: transfer::LineMeasurement,
    /// Notifications' ntfy alerts form, made the first time the section is shown in this opening, which is when it
    /// reads the helm's settings once for this opening.
    ntfy: Option<Entity<ntfy::NtfyAlerts>>,
    /// Terminal's file-types field, made the first time the section is shown in this opening ([`file_types`]).
    file_types: Option<Entity<file_types::FileTypes>>,
    /// Keep draft text across navigation, but enumerate microphones each time the page opens.
    voice: voice::Controls,
    preamble: Option<Entity<voice::Preamble>>,
    /// The Containers section, made the first time it is shown in this opening, which is when it reads the helm's
    /// container hosts and leftovers.
    containers: Option<Entity<containers::Containers>>,
    /// App's automatic-updates switch: its focus handle and the reason its last press was not saved ([`app`]).
    app: app::AppUpdates,
    /// Redraw App's check button as the shared updater publishes progress from any of its entry points.
    _updater: Option<Subscription>,
    /// The Credentials section, made the first time it is shown in this opening; it reads the catalog then and each
    /// time it is shown again.
    credentials: Option<Entity<credentials::Credentials>>,
    /// The Export & import section, made the first time it is shown in this opening ([`transfer`]). An import does not
    /// reset it ([`SettingsDialog::configuration_replaced`]): it is the page the import was started from.
    transfer: Option<Entity<transfer::Transfer>>,
    /// What this opening knows of the Tensorlake account, shared by every Tensorlake API key form in it (R-1TKV9: a
    /// save or clear in either form updates both); made with the first section that draws one, which reads it then.
    tensorlake: Option<Entity<TensorlakeAccount>>,
    /// The Tensorlake section, made the first time it is shown in this opening, over the shared account above, which
    /// reads it then if no section has yet ([`tensorlake`]).
    tensorlake_section: Option<Entity<tensorlake::Tensorlake>>,
    /// The Recipes section, made the first time it is shown in this opening. Its rows are the pushed catalog; whether
    /// a key is saved comes from the shared account above, read then if no section has yet ([`recipes`]).
    recipes: Option<Entity<recipes::Recipes>>,
    /// Drafts belong to this opening, including those a user leaves on another custom-agent page.
    custom_agents: std::collections::BTreeMap<Option<String>, Entity<custom_agents::Editor>>,
    /// The search result or [`Link`] waiting for its control to become available.
    focus_on: Option<Handover>,
    /// Set right after the layer opens; what the close controls dismiss.
    layer: Option<LayerId>,
    /// Sets [`Closings`] when this dialog is released.
    _closing: Subscription,
    /// The control here whose press sent nothing last because another save held the preference row's key: the
    /// switches, Appearance, Terminal's link choice and tunnel switch, the spare switch and the trust switches
    /// ([`refused`]). Checkouts' fields and the ntfy form, views of their own, keep their own.
    refused: Refused,
    /// The platform the Terminal section decides its tunnel switch for ([`terminal::shown_on`]): this build's, which
    /// tests and goldens replace ([`SettingsDialog::decide_tunnels_for`]) so the Mac's section is covered on any machine.
    /// Held here and read the same way in every build, rather than chosen by a test-only branch while drawing.
    platform: Platform,
}

/// Checkouts' text fields, each a view of its own ([`CheckoutField`]) that the dialog draws as a child.
struct CheckoutFields {
    folder: Entity<CheckoutField>,
    post_clone: Entity<CheckoutField>,
}

/// A read or write still has the requested control disabled. The mark limits the handover to the
/// initiating input, and the window lets the completion hand focus over outside the draw pass.
struct Handover {
    target: Target,
    mark: Mark,
    window: AnyWindowHandle,
}

/// A press can arrive after a page or closing Save started but before the footer repainted (R-G9KB0).
/// Only the loop itself can dispatch an editor save then. A stale button from a closed dialog also has no work.
fn editor_save_blocked(dialog: &WeakEntity<SettingsDialog>, cx: &App) -> bool {
    dialog
        .upgrade()
        .is_none_or(|dialog| dialog.read(cx).save_loop.is_some())
}

impl SettingsDialog {
    /// Decide the tunnel switch, and the file-types field's modifier, for `platform` instead of this build's: the
    /// test-only setter of [`Self::platform`], so tests and goldens draw the Mac's Terminal section on any machine.
    /// Takes effect at the next draw.
    #[cfg(test)]
    pub(crate) fn decide_tunnels_for(&mut self, platform: Platform, cx: &mut Context<Self>) {
        self.platform = platform;
        self.search.set_platform(platform, cx);
        if let Some(field) = &self.file_types {
            field.update(cx, |field, cx| field.set_platform(platform, cx));
        }
        cx.notify();
    }

    /// A dialog showing `shown`, with no save of its own yet.
    fn new(shown: Section, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let switches = Choice::ALL
            .iter()
            .map(|&choice| Switch {
                choice,
                // A draft's value is shown only while it is being saved, and is set by the click that saves it, so
                // what it is loaded with never reaches the screen (`Switch::shown`).
                draft: Draft::load(false),
                focus: cx.focus_handle().tab_stop(true),
            })
            .collect();
        SettingsDialog {
            shown,
            page_scroll: ScrollHandle::new(),
            close_scroll: None,
            close_focus: cx.focus_handle().tab_stop(true),
            save_loop: None,
            pending_choice: None,
            close_outcome: None,
            drawn_close_outcome: None,
            unseen_refusals: Vec::new(),
            page_frame: crate::prompt::ActionFrame::default(),
            custom_frame: crate::prompt::ActionFrame::default(),
            close_waiting: None,
            window: window.window_handle(),
            _operations: session::current_operations(cx).map(|operations| {
                cx.observe_in(&operations, window, |dialog, _, window, cx| {
                    dialog.operations_changed(window, cx)
                })
            }),
            key_conflict: false,
            search: Search::new(crate::actions::THIS_PLATFORM, window, cx),
            switches,
            idle_auto_suspend: Draft::load(farhelm_proto::DEFAULT_IDLE_AUTO_SUSPEND_MINUTES),
            idle_focus: cx.focus_handle().tab_stop(true),
            appearance: Draft::load(Preference::System),
            link_click: Draft::load(LinkClick::Intercept),
            link_click_entry: Rc::default(),
            tunnels: TunnelConsent::new(cx),
            codex_trust_link: cx.focus_handle().tab_stop(true),
            claude_allow_link: cx.focus_handle().tab_stop(true),
            claude_trust_link: cx.focus_handle().tab_stop(true),
            trust: TrustAgent::ALL
                .iter()
                .map(|&agent| Trust {
                    agent,
                    state: Configured::new(),
                    focus: cx.focus_handle().tab_stop(true),
                    read_started: false,
                })
                .collect(),
            hooks: HookAgent::ALL.map(|_| hook_settings::HookSwitch {
                state: Configured::new(),
                focus: cx.focus_handle().tab_stop(true),
                read_started: false,
            }),
            checkout_fields: None,
            spare: Configured::new(),
            spare_focus: cx.focus_handle().tab_stop(true),
            cache_clears: HashMap::new(),
            cache_bounds: Default::default(),
            ntfy: None,
            file_types: None,
            voice: voice::Controls::new(window, cx),
            preamble: None,
            containers: None,
            app: app::AppUpdates::new(cx),
            _updater: crate::desktop::updates::entity(cx)
                .map(|updater| cx.observe(&updater, |_, _, cx| cx.notify())),
            credentials: None,
            transfer: None,
            tensorlake: None,
            tensorlake_section: None,
            recipes: None,
            custom_agents: std::collections::BTreeMap::new(),
            focus_on: None,
            layer: None,
            _closing: cx.on_release(|dialog: &mut SettingsDialog, cx| {
                dialog.voice.disarm(cx);
                cx.set_global(Closings)
            }),
            refused: Refused::default(),
            platform: crate::actions::THIS_PLATFORM,
        }
    }

    /// The index of `choice`'s switch in [`SettingsDialog::switches`].
    fn index(choice: Choice) -> usize {
        Choice::ALL
            .iter()
            .position(|&each| each == choice)
            .unwrap_or_default()
    }

    /// Where focus starts when the dialog opens at `section`, or `None` to start on the dialog itself
    /// ([`Section::first`]).
    ///
    /// App's switch is not a preference [`Choice`], so it has its own handle, given only while App is listed: where no
    /// updater runs, the section draws nothing, and a handle with no element behind it could not take focus.
    fn start(&self, section: &Section, cx: &App) -> Option<FocusHandle> {
        if *section == Section::App {
            return section.listed(cx).then(|| self.app.focus.clone());
        }
        let first = section.first()?;
        Some(self.switches[Self::index(first)].focus.clone())
    }

    /// Show `section`, keeping each page's state while it is hidden. Each agent's section reads its trust choice once
    /// per opening. Showing Checkouts for the first time makes
    /// its fields (which read their routes) and reads the spare switch, showing Notifications for the first time makes
    /// its form, which reads the helm's ntfy settings, and showing Containers for the first time makes its section,
    /// which reads the leftovers and asks the helm to check every container host. Showing Credentials makes it the
    /// first time, which reads the Tensorlake account too if no section has yet, and reads its catalog every time;
    /// showing Tensorlake makes it the first time, over the same account, read then if no section has yet and not
    /// again, as the old account was read once per opening (a refused Create SSH key reads it once more right away,
    /// [`tensorlake_ssh_key`]); showing Recipes makes it the first time, over the same account, read then if no
    /// section has yet, and later has a recipe editor left open read the credentials again, since they may have changed
    /// on Credentials meanwhile.
    fn show(&mut self, section: Section, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_on = None;
        self.close_scroll = None;
        if self.shown != section {
            self.page_scroll.set_offset(gpui::Point::default());
        }
        self.shown = section.clone();
        self.voice.disarm(cx);
        if section == Section::Voice {
            self.voice.refresh(cx);
            self.preamble
                .get_or_insert_with(|| cx.new(|cx| voice::Preamble::new(window, cx)));
        }
        if let Some(key) = section.custom_agent_key() {
            self.open_custom_editor(key, window, cx);
        }
        if section == Section::Transfer && self.transfer.is_none() {
            let (dialog, handle) = (cx.weak_entity(), self.window);
            let page = cx.new(|cx| transfer::Transfer::new(dialog, handle, cx));
            cx.subscribe_in(&page, window, |dialog, page, event, window, cx| {
                dialog.transfer_changed(page, event, window, cx);
            })
            .detach();
            self.transfer = Some(page);
        }
        if section == Section::Containers && self.containers.is_none() {
            let surface = self.layer.map(|layer| (self.window, layer));
            self.containers = Some(cx.new(|cx| containers::Containers::new(surface, cx)));
        }
        if section == Section::Terminal && self.file_types.is_none() {
            let platform = self.platform;
            self.file_types = Some(cx.new(|cx| file_types::FileTypes::new(platform, window, cx)));
        }
        if section == Section::Notifications && self.ntfy.is_none() {
            let form = cx.new(|cx| ntfy::NtfyAlerts::new(window, cx));
            cx.observe(&form, |dialog, _, cx| dialog.finish_handover(cx))
                .detach();
            self.ntfy = Some(form);
        }
        if section == Section::Credentials {
            match &self.credentials {
                // Shown again: the catalog is not pushed, so it is read again (the section's module docs).
                Some(section) => section.update(cx, |section, cx| section.read(cx)),
                None => {
                    let account = self
                        .tensorlake
                        .get_or_insert_with(|| cx.new(TensorlakeAccount::new))
                        .clone();
                    let key =
                        cx.new(|cx| TensorlakeKey::new(account, Place::Credentials, window, cx));
                    let close = self.close_focus.clone();
                    let view = cx.new(|cx| credentials::Credentials::new(key, close, window, cx));
                    cx.observe(&view, |dialog, _, cx| {
                        dialog.finish_handover(cx);
                        // The dialog owns the pinned refusal even while the overview hides its editor.
                        cx.notify();
                    })
                    .detach();
                    self.credentials = Some(view);
                }
            }
        }
        if section == Section::Tensorlake && self.tensorlake_section.is_none() {
            let account = self
                .tensorlake
                .get_or_insert_with(|| cx.new(TensorlakeAccount::new))
                .clone();
            let key =
                cx.new(|cx| TensorlakeKey::new(account.clone(), Place::Tensorlake, window, cx));
            let surface = self.layer.map(|layer| (self.window, layer));
            let view = cx.new(|cx| tensorlake::Tensorlake::new(account, key, surface, window, cx));
            cx.observe(&view, |dialog, _, cx| dialog.finish_handover(cx))
                .detach();
            self.tensorlake_section = Some(view);
        }
        if section == Section::Recipes {
            match &self.recipes {
                Some(recipes) => recipes.update(cx, |recipes, cx| recipes.shown_again(cx)),
                None => {
                    // Whether a key is saved comes from the account Credentials and Tensorlake share ([`recipes`]).
                    let account = self
                        .tensorlake
                        .get_or_insert_with(|| cx.new(TensorlakeAccount::new))
                        .clone();
                    let scroll = self.page_scroll.clone();
                    let dialog = cx.weak_entity();
                    self.recipes = Some(
                        cx.new(|cx| recipes::Recipes::new(dialog, account, scroll, window, cx)),
                    );
                }
            }
        } else if let Some(recipes) = &self.recipes {
            // Undrawn from now on: it must not keep holding the running pulse ([`recipes::Recipes::hidden`]).
            recipes.update(cx, |recipes, _| recipes.hidden());
        }
        if section == Section::Checkouts && self.checkout_fields.is_none() {
            self.checkout_fields = Some(CheckoutFields {
                folder: cx.new(|cx| {
                    CheckoutField::folder(FolderScope::Default, checkouts::FOLDER_NOTE, window, cx)
                        .with_pinned_save()
                }),
                post_clone: cx.new(|cx| CheckoutField::post_clone(window, cx).with_pinned_save()),
            });
            let dialog = cx.weak_entity();
            checkouts::read_spare(cx, move |answer, cx| {
                let _ = dialog.update(cx, |dialog, cx| {
                    dialog.spare.read_answered(answer);
                    dialog.finish_handover(cx);
                    cx.notify();
                });
            });
        }
        if let Section::Agent(harness) = section
            && let Some(agent) = TrustAgent::for_harness(harness)
            && !self.trust[agent.index()].read_started
        {
            self.trust[agent.index()].read_started = true;
            let dialog = cx.weak_entity();
            agent.read(cx, move |answer, cx| {
                let _ = dialog.update(cx, |dialog, cx| dialog.trust_known(agent, answer, cx));
            });
        }
        if let Section::Agent(harness) = section
            && let Some(agent) = HookAgent::for_harness(harness)
            && !self.hooks[agent.index()].read_started
        {
            self.hooks[agent.index()].read_started = true;
            let dialog = cx.weak_entity();
            read_hook_setup(agent, cx, move |answer, cx| {
                let _ = dialog.update(cx, |dialog, cx| {
                    dialog.hooks[agent.index()].state.read_answered(answer);
                    dialog.finish_handover(cx);
                    cx.notify();
                });
            });
        }
        cx.notify();
    }

    /// The read of `agent`'s trust answered: the switch shows it, and takes focus, scrolled into view, if
    /// [`open_at_agent_trust`] asked for it and the user has not moved on since.
    fn trust_known(
        &mut self,
        agent: TrustAgent,
        answer: Result<bool, crate::host_text::HostText>,
        cx: &mut Context<Self>,
    ) {
        self.trust[agent.index()].state.read_answered(answer);
        self.finish_handover(cx);
        cx.notify();
    }

    /// Disabled controls are untracked. Wait for the section to unlock the control before asking the
    /// coordinator to wait for the frame that draws it enabled. A later key or click ends the handover.
    fn finish_handover(&mut self, cx: &mut Context<Self>) {
        let Some(handover) = &self.focus_on else {
            return;
        };
        if focus::has_moved_on(&handover.mark, cx) {
            self.focus_on = None;
        } else if let Some(handle) = self.search_target(handover.target, cx)
            && let Some(handover) = self.focus_on.take()
        {
            let _ = handover.window.update(cx, |_, window, cx| {
                focus::focus_in_layer(&handle, &handover.mark, window, cx);
            });
        }
    }

    /// Resolve a handle from the section's current state. Read-only fields are still drawn as focusable. Disabled
    /// switches, checkboxes and selects, and controls that this build or a section's current editor hides, have no
    /// position.
    fn search_target(&self, target: Target, cx: &App) -> Option<FocusHandle> {
        match target {
            Target::Top
            | Target::Grace
            | Target::Priority
            | Target::QuietPriority
            | Target::Leftovers
            | Target::CachedRepositories => None,
            Target::CredentialGroup(group) => self.credentials.as_ref()?.read(cx).add_focus(group),
            Target::SshKey => self.tensorlake_section.as_ref()?.read(cx).ssh_focus(cx),
            Target::Sandboxes => self
                .tensorlake_section
                .as_ref()?
                .read(cx)
                .sandboxes_focus(cx),
            Target::CustomAgentCommand => Some(self.custom_editor()?.read(cx).command_focus(cx)),
            Target::Choice(choice) => Some(self.switches[Self::index(choice)].focus.clone()),
            Target::IdleAutoSuspend => Some(self.idle_focus.clone()),
            Target::CodexTrustLink => Some(self.codex_trust_link.clone()),
            Target::ClaudeAllowLink => Some(self.claude_allow_link.clone()),
            Target::ClaudeTrustLink => Some(self.claude_trust_link.clone()),
            Target::Trust(agent) => {
                let trust = &self.trust[agent.index()];
                trust.state.available().then(|| trust.focus.clone())
            }
            Target::HookSetup(agent) => {
                let switch = &self.hooks[agent.index()];
                switch.state.available().then(|| switch.focus.clone())
            }
            Target::AppUpdates => self.start(&Section::App, cx),
            Target::AppCheck => Section::App
                .listed(cx)
                .then(|| self.app.check_focus.clone()),
            Target::Tunnels => {
                terminal::shown_on(self.platform).then(|| self.tunnels.focus.clone())
            }
            Target::FileTypes => Some(self.file_types.as_ref()?.read(cx).search_focus(cx)),
            Target::VoiceShortcut => Some(self.voice.shortcut_focus.clone()),
            Target::VoiceDevice => Some(self.voice.device_focus.clone()),
            Target::VoicePreamble => Some(
                self.preamble
                    .as_ref()?
                    .read(cx)
                    .input
                    .input()
                    .focus_handle(cx),
            ),
            Target::CheckoutFolder => Some(
                self.checkout_fields
                    .as_ref()?
                    .folder
                    .read(cx)
                    .search_focus(cx),
            ),
            Target::PostClone => Some(
                self.checkout_fields
                    .as_ref()?
                    .post_clone
                    .read(cx)
                    .search_focus(cx),
            ),
            Target::SpareCheckout => self.spare.available().then(|| self.spare_focus.clone()),
            Target::NtfyField(field) => {
                Some(field.input(self.ntfy.as_ref()?.read(cx)).focus_handle(cx))
            }
            Target::NtfySwitch(switch) => self.ntfy.as_ref()?.read(cx).search_focus(switch),
            Target::NtfyQuietHour(hour) => self.ntfy.as_ref()?.read(cx).quiet_hour_focus(hour),
            Target::TensorlakeKey(Place::Tensorlake) => {
                let section = self.tensorlake_section.as_ref()?.read(cx);
                Some(section.key().read(cx).search_focus(cx))
            }
            Target::TensorlakeKey(Place::Credentials) => {
                let section = self.credentials.as_ref()?.read(cx);
                section.key_focus(cx)
            }
            Target::TensorlakeAsk => self.tensorlake_section.as_ref()?.read(cx).search_focus(cx),
            Target::TensorlakeSshKey => {
                let section = self.tensorlake_section.as_ref()?.read(cx);
                section.create_ssh_key_focus(cx)
            }
            Target::CustomAgentResumption => self.custom_editor()?.read(cx).resumption_focus(),
            Target::CustomAgentName => Some(self.custom_editor()?.read(cx).name_focus(cx)),
            Target::LinkedRecipe => self.recipes.as_ref()?.read(cx).linked_focus(cx),
            Target::Transfer(control) => {
                Some(self.transfer.as_ref()?.read(cx).search_focus(control))
            }
        }
    }

    /// Until the transfer veil is drawn, the page's pointer guard and both Close buttons
    /// need the live state. The buttons sit outside the guarded body.
    fn transfer_busy(&self, cx: &App) -> bool {
        self.transfer
            .as_ref()
            .is_some_and(|page| page.read(cx).busy())
    }

    /// A search temporarily undraws Recipes, just like changing sections does. Keep its draft and release its clocks.
    fn search_edited(&mut self, cx: &mut Context<Self>) {
        self.close_scroll = None;
        self.search.edited(cx);
        self.voice.disarm(cx);
        if self.search.active()
            && self.shown == Section::Recipes
            && let Some(recipes) = &self.recipes
        {
            recipes.update(cx, |recipes, _| recipes.hidden());
        }
        cx.notify();
    }

    fn open_search_result(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((section, target)) = self.search.chosen() {
            // The next pane may focus a multiline field. The Enter that picked this result must not type into it.
            focus::note_closing(true, window, cx);
            self.open_search_target(section, target, window, cx);
        }
    }

    /// A group has no single focus target. Use a permanent control on the page to locate its scroll
    /// container and this frame's group bounds to decide how far to scroll (R-2KR14).
    fn search_region(&self, target: Target, cx: &App) -> Option<editing::CloseScroll> {
        match target {
            Target::Leftovers => Some(self.containers.as_ref()?.read(cx).leftovers_region()),
            Target::CachedRepositories => Some(editing::CloseScroll::region(
                self.search_target(Target::CheckoutFolder, cx)?,
                self.cache_bounds.clone(),
            )),
            Target::Grace | Target::Priority | Target::QuietPriority => {
                let form = self.ntfy.as_ref()?.read(cx);
                let bounds = match target {
                    Target::Grace => &form.grace_bounds,
                    Target::Priority => &form.priority_bounds,
                    _ => &form.quiet_priority_bounds,
                };
                Some(editing::CloseScroll::region(
                    ntfy::Field::Topic.input(form).focus_handle(cx),
                    bounds.clone(),
                ))
            }
            _ => None,
        }
    }

    /// Showing a section clears the previous reveal. Schedule a group reveal afterwards and keep
    /// focus in Search whenever the result cannot take it.
    fn open_search_target(
        &mut self,
        section: Section,
        target: Target,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search.clear(window, cx);
        let mark = Mark::take(cx);
        self.show(section, window, cx);
        if self.shown == Section::Credentials {
            self.show_credential_key(cx);
        }
        if !self.focus_or_wait(target, &mark, window, cx) {
            self.close_scroll = self.search_region(target, cx);
            self.page_scroll.set_offset(gpui::Point::default());
            self.search.focus(window, cx);
        }
    }

    /// Tell the Recipes page, just shown, which recipe a [`Link`] is for, so that recipe's Edit can take focus.
    fn link_recipe(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(recipes) = &self.recipes {
            recipes.update(cx, |recipes, cx| recipes.link_to(name, cx));
        }
    }

    /// A Restart with link knows the ID the session needs. Only the Add editor knows whether it can still accept it.
    fn prefill_add_custom_agent(&self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(editor) = self.custom_agents.get(&None) {
            editor.update(cx, |editor, cx| editor.prefill_id(id, window, cx));
        }
    }

    /// Move focus to `target` on the page just shown, for a search result or a [`Link`], and say whether it could take
    /// focus now. Controls waiting on a read or write get focus from [`Self::finish_handover`] when
    /// available. For any other missing control, focus stays where it is.
    ///
    /// NOTE: Call this, not [`Self::finish_handover`], while handling a click or key. That one updates the window
    /// through its handle, which fails without a word while the window is already being updated, as it is in every
    /// input handler, and the focus move is lost.
    fn focus_or_wait(
        &mut self,
        target: Target,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Some(handle) = self.search_target(target, cx) {
            focus::focus_in_layer(&handle, mark, window, cx);
            return true;
        }
        let waits = matches!(
            target,
            Target::Trust(_)
                | Target::HookSetup(_)
                | Target::SpareCheckout
                | Target::NtfySwitch(_)
                | Target::NtfyQuietHour(_)
                | Target::CredentialGroup(_)
                | Target::SshKey
                | Target::Sandboxes
                | Target::TensorlakeAsk
                | Target::TensorlakeSshKey
                | Target::CustomAgentResumption
        );
        self.focus_on = waits.then(|| Handover {
            target,
            mark: *mark,
            window: window.window_handle(),
        });
        false
    }

    /// Save the value the switch offered through its own route, under the preference row's key like other Settings
    /// choices ([`configured`]). [`agent_trust`] explains why the key is shared. `state` reaches the switch in the
    /// dialog. Its element id, `control`, ties a refusal to the switch both on screen ([`refused`]) and in the log, and
    /// its search target, `target`, lets a close that the refusal stops scroll the page to it.
    /// The section keeps the new value once the helm accepts it. A refusal leaves the choice read before.
    #[allow(
        clippy::too_many_arguments,
        reason = "each argument names one part of the switch; a struct would only rename them"
    )]
    fn toggle_configured(
        &mut self,
        control: &'static str,
        target: Target,
        section: Section,
        state: impl Fn(&mut Self) -> &mut Configured + Copy + 'static,
        on: bool,
        command: impl FnOnce(bool) -> Result<Command, PathError>,
        cx: &mut Context<Self>,
    ) {
        if !state(self).available() {
            return;
        }
        if state(self).draft.edit(on) {
            let page = section.clone();
            let started = drafts::save(
                self,
                move |dialog: &mut SettingsDialog| &mut state(dialog).draft,
                &OpKey::preferences(),
                |on| command(*on),
                cx,
                move |dialog, settled, cx| {
                    if matches!(settled.outcome, Outcome::Done(_)) {
                        state(dialog).saved(on);
                    }
                    dialog.switch_settled(section, Some(target.into()), &settled.outcome, cx);
                },
            );
            if started.is_ok() {
                self.pending_choice = Some(page);
            }
            self.refused.record(control, &started);
            if let Err(not_started) = started {
                tracing::debug!(control, ?not_started, "configuration switch not saved");
            }
        } else {
            // The switch's own save is in flight: work on the same key.
            self.refused.refuse(control);
        }
        cx.notify();
    }

    /// A switch or choice that saves at once (one of `section`'s; `target` names it when its page can scroll to it)
    /// settled with `outcome`: a close waiting on it resumes, after this completion, showing `section` scrolled to the
    /// control if the helm refused the save.
    fn switch_settled(
        &mut self,
        section: Section,
        target: Option<editing::RefusedControl>,
        outcome: &Outcome,
        cx: &mut Context<Self>,
    ) {
        self.pending_choice = None;
        let refused = matches!(outcome, Outcome::Refused(_));
        self.close_settled_later(
            refused.then(|| editing::CloseRefusal::switch(section, target)),
            cx,
        );
    }

    /// Resume a waiting close ([`SettingsDialog::close_settled`]) once the current update and the effects it queued
    /// are done, in the dialog's window: for completions that run with no window at hand. A refusal is recorded at
    /// once, since the operation store's notification ([`SettingsDialog::operations_changed`]) can resume the close
    /// before this deferred call runs, and must not close over it.
    fn close_settled_later(
        &mut self,
        refused: Option<editing::CloseRefusal>,
        cx: &mut Context<Self>,
    ) {
        let Some(pending) = &mut self.close_waiting else {
            return;
        };
        pending.refuse(refused);
        let (handle, dialog) = (self.window, cx.weak_entity());
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = dialog.update(cx, |dialog, cx| dialog.close_settled(None, window, cx));
            });
        });
    }

    /// Save an immediate choice as a single preference field. If this draft or another preference save is
    /// already in flight, send nothing and explain why beside `control` ([`refused`]). When a refusal stops a
    /// close, `target` tells the page which control to scroll into view with its failure line.
    #[allow(
        clippy::too_many_arguments,
        reason = "each argument names one part of the choice; a struct would only rename them"
    )]
    fn save_choice<T: Clone + PartialEq + 'static>(
        &mut self,
        control: &'static str,
        target: Option<editing::RefusedControl>,
        section: Section,
        field: impl Fn(&mut Self) -> &mut Draft<T> + Copy + 'static,
        value: T,
        command: impl FnOnce(&T) -> Result<Command, PathError>,
        cx: &mut Context<Self>,
    ) {
        if field(self).edit(value) {
            let page = section.clone();
            let started = drafts::save(
                self,
                field,
                &OpKey::preferences(),
                command,
                cx,
                move |dialog, settled, cx| {
                    // Only an acknowledged choice may change a live stream. The draft
                    // refuses edits and pushes while saving, and settle calls us before
                    // another edit can run, so its value is still the UID we sent.
                    // A choice here never asks to resume a kept recording (R-PPJJJ).
                    if section == Section::Voice
                        && control == voice::DEVICE
                        && matches!(settled.outcome, Outcome::Done(_))
                    {
                        crate::voice::controller::switch(
                            dialog.voice.device.value().clone(),
                            None,
                            cx,
                        );
                    }
                    dialog.switch_settled(section, target, &settled.outcome, cx)
                },
            );
            if started.is_ok() {
                self.pending_choice = Some(page);
            }
            self.refused.record(control, &started);
            if let Err(not_started) = started {
                // Values can include a microphone's hardware UID. The control
                // and the reason suffice to identify a blocked save.
                tracing::debug!(control, ?not_started, "preference not saved");
            }
        } else {
            self.refused.refuse(control);
        }
        cx.notify();
    }

    /// The user turned `choice`'s switch to `on`: save it as the preference row's field ([`SettingsDialog::save_choice`]).
    /// A press of "Update remote hosts automatically" is a newer choice than any earlier Always update, so that one's
    /// failed save stops showing in the attention list and one still waiting for hosts' answers is never sent
    /// ([`crate::hosts::status::auto_update_chosen`]), whether or not this press's own save starts.
    fn toggle(&mut self, choice: Choice, on: bool, cx: &mut Context<Self>) {
        if choice == Choice::AutoUpdateRemoteHosts {
            crate::hosts::status::auto_update_chosen(cx);
        }
        let running = if choice == Choice::ShowWhatsNew {
            crate::desktop::updates::upgrade_notes(cx).map(|host| host.running.clone())
        } else {
            None
        };
        let index = Self::index(choice);
        self.save_choice(
            choice.id(),
            Some(Target::Choice(choice).into()),
            choice.section(),
            move |dialog: &mut SettingsDialog| &mut dialog.switches[index].draft,
            on,
            |on| match running {
                Some(running) => choices::whats_new_command(&running, *on),
                None => choice.command(*on),
            },
            cx,
        );
    }

    /// The user chose `preference` in Appearance: save it as the preference row's `appearance` field, as a switch saves
    /// ([`SettingsDialog::save_choice`]). The palette changes only once the helm stores the choice and pushes it, like
    /// any change to the preference row.
    fn choose_appearance(&mut self, preference: Preference, cx: &mut Context<Self>) {
        self.save_choice(
            appearance::ID,
            None,
            Section::Appearance,
            |dialog: &mut SettingsDialog| &mut dialog.appearance,
            preference,
            |preference| appearance::command(*preference),
            cx,
        );
    }

    /// The user chose `choice` for terminal web links: save it as the preference row's `terminal_link_click` field, as a
    /// switch saves ([`SettingsDialog::save_choice`]).
    fn choose_link_click(&mut self, choice: LinkClick, cx: &mut Context<Self>) {
        self.save_choice(
            terminal::ID,
            Some(editing::RefusedControl::LinkClick),
            Section::Terminal,
            |dialog: &mut SettingsDialog| &mut dialog.link_click,
            choice,
            |choice| terminal::command(*choice),
            cx,
        );
    }

    /// Opening a consent question is a press on a preference switch. If a
    /// save already holds the key, explain the refusal under that switch
    /// before asking the user to accept terms we couldn't save.
    fn may_ask_consent(&mut self, control: &'static str, cx: &mut Context<Self>) -> bool {
        let busy = session::current_operations(cx).is_some_and(|operations| {
            operations
                .read(cx)
                .in_flight(&OpKey::preferences())
                .is_some()
        });
        if busy {
            self.refused.refuse(control);
        } else {
            self.refused.clear(control);
        }
        cx.notify();
        !busy
    }

    /// The user turned the tunnel switch off: save `tunnel_consent: false` at once, as a switch saves
    /// ([`SettingsDialog::save_choice`]), with the helm's words under the switch if it refuses. No warning: withdrawing
    /// consent narrows what a remote page can do, and the helm closes the open tunnels when it stores it.
    fn turn_tunnels_off(&mut self, cx: &mut Context<Self>) {
        if !self.tunnels.off.edit(false) {
            self.refused.refuse(terminal::TUNNEL_ID);
            cx.notify();
            return;
        }
        let started = drafts::save(
            self,
            |dialog: &mut SettingsDialog| &mut dialog.tunnels.off,
            &OpKey::preferences(),
            |_| terminal::tunnels_off_command(),
            cx,
            |dialog, settled, cx| {
                if let Outcome::Refused(refusal) = &settled.outcome {
                    dialog.tunnels.failure = Some(refusal.words.clone());
                }
                dialog.switch_settled(
                    Section::Terminal,
                    Some(Target::Tunnels.into()),
                    &settled.outcome,
                    cx,
                );
            },
        );
        self.refused.record(terminal::TUNNEL_ID, &started);
        match started {
            Ok(()) => {
                self.pending_choice = Some(Section::Terminal);
                self.tunnels.failure = None;
            }
            Err(not_started) => tracing::debug!(?not_started, "tunnel consent not withdrawn"),
        }
        cx.notify();
    }

    /// The tunnel switch, wired to this dialog: on asks the terminal's warning with a mark taken at the press, off
    /// saves at once (see [`terminal`]'s module docs).
    fn tunnel_switch(
        &self,
        preferences: Option<&Preferences>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let weak = cx.weak_entity();
        terminal::tunnel_switch(
            &self.tunnels,
            preferences,
            &self.refused,
            move |on, window, cx| {
                if !on {
                    let _ = weak.update(cx, |dialog, cx| dialog.turn_tunnels_off(cx));
                    return;
                }
                let mark = Mark::take(cx);
                if !weak
                    .update(cx, |dialog, cx| {
                        if !dialog.may_ask_consent(terminal::TUNNEL_ID, cx) {
                            return false;
                        }
                        dialog.tunnels.failure = None;
                        true
                    })
                    .unwrap_or(false)
                {
                    return;
                }
                // Asked from the press, not from inside an update of the dialog, since the layer manager may ask the
                // dialog things as the warning opens over it. Nothing comes back here: a refused save shows inside the
                // warning, which stays up over Settings until it is answered or the save is stored (R-56SP9), and a
                // stored one needs nothing, since the helm pushes the stored consent and the switch follows it. No
                // close of Settings can be waiting on the save either: the busy warning holds every dismissal, and a
                // close asked before the warning opened was given up by the press that opened it (R-NR1D5). A close
                // asked after the warning went still waits on any preferences save out (`forms_busy`), and the
                // operation store's notification resumes it (R-5QYXT).
                crate::terminal::tunnels::ask_consent(&mark, window, cx);
            },
            window,
            cx,
        )
        .into_any_element()
    }

    /// `choice`'s switch with its help and failure line, toggling through this dialog.
    fn switch(
        &self,
        choice: Choice,
        preferences: Option<&Preferences>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let weak = cx.weak_entity();
        choices::group(
            &self.switches[Self::index(choice)],
            preferences,
            &self.refused,
            move |on, window, cx| {
                if choice == Choice::AllowClaudeDirect && on {
                    if let Some(dialog) = weak.upgrade()
                        && dialog.update(cx, |dialog, cx| dialog.may_ask_consent(choice.id(), cx))
                    {
                        ask_claude_consent(
                            layers::Subject::of(&dialog),
                            false,
                            |_| {},
                            |_, _| {},
                            window,
                            cx,
                        );
                    }
                    return;
                }
                let _ = weak.update(cx, |dialog, cx| dialog.toggle(choice, on, cx));
            },
            window,
            cx,
        )
        .into_any_element()
    }

    /// The four status sound preferences share one card. Each row carries its own description and preview.
    fn sounds(
        &self,
        preferences: Option<&Preferences>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .id(SOUNDS_ID)
            .role(Role::Region)
            .aria_label(SOUNDS_LABEL)
            .flex()
            .flex_col()
            .gap(px(6.))
            .min_w_0()
            .child(
                div()
                    .id("settings-sounds-heading")
                    .role(Role::Heading)
                    .aria_label(SOUNDS_LABEL)
                    .child(card::heading(SOUNDS_LABEL, Some(SOUNDS_HELP), None, cx)),
            )
            .child(card::rows(
                [
                    self.switch(Choice::SoundWaiting, preferences, window, cx),
                    self.switch(Choice::SoundApproval, preferences, window, cx),
                    self.switch(Choice::SoundTurnFinished, preferences, window, cx),
                    self.switch(Choice::SoundSshSignIn, preferences, window, cx),
                ],
                cx,
            ))
            .into_any_element()
    }

    /// The shown section's content below its heading.
    fn body(
        &self,
        section: Section,
        preferences: Option<&Preferences>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        match section {
            Section::Sessions => vec![
                card::rows(
                    [
                        self.switch(Choice::SkipSessionConfirmations, preferences, window, cx),
                        self.switch(Choice::NameSessionsOnQuickLaunch, preferences, window, cx),
                        self.switch(Choice::ColorTerminalFrames, preferences, window, cx),
                    ],
                    cx,
                )
                .into_any_element(),
            ],
            Section::Appearance => {
                let weak = cx.weak_entity();
                vec![
                    appearance::section(
                        &self.appearance,
                        preferences,
                        &self.refused,
                        move |&preference, _, cx| {
                            let _ = weak.update(cx, |dialog, cx| {
                                dialog.choose_appearance(preference, cx);
                            });
                        },
                        cx,
                    )
                    .into_any_element(),
                ]
            }
            Section::Hosts => vec![
                card::help(
                    "settings-hosts-panel",
                    "To add, edit, update, take over or remove a host, use the Hosts panel. Close Settings and choose \
                     Hosts in the main window's navigation rail.",
                    cx,
                )
                .into_any_element(),
                card::rows(
                    [
                        self.switch(Choice::AutoUpdateRemoteHosts, preferences, window, cx),
                        self.switch(Choice::SkipHostSetupConfirmation, preferences, window, cx),
                        self.switch(Choice::SkipHostRemoveConfirmation, preferences, window, cx),
                        self.idle_picker(preferences, cx).into_any_element(),
                    ],
                    cx,
                )
                .into_any_element(),
            ],
            Section::Containers => self
                .containers
                .iter()
                .map(|section| section.clone().into_any_element())
                .collect(),
            Section::Voice => self.voice_page(preferences, cx),
            Section::Terminal => {
                let weak = cx.weak_entity();
                let mut body = vec![
                    terminal::links(
                        &self.link_click,
                        &self.link_click_entry,
                        preferences,
                        &self.refused,
                        move |&choice, _, cx| {
                            let _ =
                                weak.update(cx, |dialog, cx| dialog.choose_link_click(choice, cx));
                        },
                        cx,
                    )
                    .into_any_element(),
                ];
                // Below the link choices, as in the old desktop app, and only where tunnels open.
                if terminal::shown_on(self.platform) {
                    body.push(self.tunnel_switch(preferences, window, cx));
                }
                // Last, as in the old desktop app, and in every desktop app.
                body.extend(self.file_types.iter().map(|form| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(card::heading("Downloaded files", None, None, cx))
                        .child(card::rows([form.clone()], cx))
                        .into_any_element()
                }));
                body
            }
            Section::Checkouts => {
                let weak = cx.weak_entity();
                let spare = checkouts::spare(
                    &self.spare,
                    &self.spare_focus,
                    &self.refused,
                    move |on, _, cx| {
                        let _ = weak.update(cx, |dialog, cx| {
                            dialog.toggle_configured(
                                checkouts::SPARE_ID,
                                Target::SpareCheckout,
                                Section::Checkouts,
                                |dialog| &mut dialog.spare,
                                on,
                                checkouts::spare_command,
                                cx,
                            )
                        });
                    },
                    window,
                    cx,
                );
                self.checkout_fields
                    .iter()
                    .map(|fields| {
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(card::heading("New checkouts", None, None, cx))
                            .child(card::rows(
                                [fields.folder.clone(), fields.post_clone.clone()],
                                cx,
                            ))
                            .into_any_element()
                    })
                    .chain([
                        card::rows([spare], cx).into_any_element(),
                        self.cached_repositories(cx).into_any_element(),
                    ])
                    .collect()
            }
            Section::Agent(harness) => {
                let mut panels = Vec::new();
                if Choice::AllowClaudeDirect.section() == Section::Agent(harness) {
                    panels.push(
                        card::rows(
                            [self.switch(Choice::AllowClaudeDirect, preferences, window, cx)],
                            cx,
                        )
                        .into_any_element(),
                    );
                }
                if harness.requires_claude_consent() {
                    panels.push(
                        card::help("settings-claude-setup", CLAUDE_SETUP, cx).into_any_element(),
                    );
                    for (id, label, focus, target) in [
                        (
                            CLAUDE_ALLOW_LINK,
                            Choice::AllowClaudeDirect.label(),
                            &self.claude_allow_link,
                            Target::Choice(Choice::AllowClaudeDirect),
                        ),
                        (
                            CLAUDE_TRUST_LINK,
                            "Open Claude folder trust",
                            &self.claude_trust_link,
                            Target::Trust(TrustAgent::Claude),
                        ),
                    ] {
                        let weak = cx.weak_entity();
                        let link = Button::new(
                            id,
                            label,
                            HoverHelp::tooltip("Go to this switch under Agents → Claude Code"),
                            Role::Link,
                        )
                        .tier(Tier::Link)
                        .focus(focus)
                        .on_click(move |_, window, cx| {
                            let _ = weak.update(cx, |dialog, cx| {
                                dialog.open_search_target(
                                    Choice::AllowClaudeDirect.section(),
                                    target,
                                    window,
                                    cx,
                                )
                            });
                        });
                        panels.push(div().flex().child(link).into_any_element());
                    }
                }
                if let Some(agent) = TrustAgent::for_harness(harness) {
                    let trust = &self.trust[agent.index()];
                    let weak = cx.weak_entity();
                    panels.push(
                        agent_trust::block(
                            trust,
                            &self.refused,
                            move |on, _, cx| {
                                let _ = weak.update(cx, |dialog, cx| {
                                    let index = agent.index();
                                    dialog.toggle_configured(
                                        agent.id(),
                                        Target::Trust(agent),
                                        Section::Agent(harness),
                                        move |dialog| &mut dialog.trust[index].state,
                                        on,
                                        |on| agent.command(on),
                                        cx,
                                    )
                                });
                            },
                            agent
                                .hint()
                                .map(|choice| self.switch(choice, preferences, window, cx)),
                            window,
                            cx,
                        )
                        .into_any_element(),
                    );
                }
                if let Some(agent) = HookAgent::for_harness(harness) {
                    let index = agent.index();
                    let weak = cx.weak_entity();
                    let opt_in = hook_settings::row(
                        agent,
                        &self.hooks[index],
                        &self.refused,
                        move |on, _, cx| {
                            let _ = weak.update(cx, |dialog, cx| {
                                dialog.toggle_configured(
                                    agent.id(),
                                    Target::HookSetup(agent),
                                    Section::Agent(harness),
                                    move |dialog| &mut dialog.hooks[index].state,
                                    on,
                                    |on| hook_setup_command(agent, on),
                                    cx,
                                );
                            });
                        },
                        window,
                        cx,
                    );
                    panels.push(
                        card::rows(
                            [
                                opt_in.into_any_element(),
                                self.switch(
                                    Choice::ShowHookSetupHint(agent),
                                    preferences,
                                    window,
                                    cx,
                                ),
                            ],
                            cx,
                        )
                        .into_any_element(),
                    );
                }
                if crate::harness::codex_can_save_trust(harness) {
                    // Navigate as a trust search result would. This reuses the one pending read and waits for
                    // the switch to become focusable only while the user stays put.
                    let weak = cx.weak_entity();
                    let link = Button::new(
                        CODEX_TRUST_LINK_ID,
                        CODEX_TRUST_LINK,
                        HoverHelp::tooltip(
                            "Go to the shared folder trust switch under Agents → Codex",
                        ),
                        Role::Link,
                    )
                    .tier(Tier::Link)
                    .focus(&self.codex_trust_link)
                    .on_click(move |_, window, cx| {
                        let _ = weak.update(cx, |dialog, cx| {
                            let agent = TrustAgent::Codex;
                            dialog.open_search_target(
                                Section::Agent(agent.harness()),
                                Target::Trust(agent),
                                window,
                                cx,
                            );
                        });
                    });
                    panels.push(
                        card::help("settings-codex-sign-in", CODEX_TRUST_HELP, cx)
                            .into_any_element(),
                    );
                    panels.push(
                        card::help(
                            "settings-codex-auto-trust",
                            crate::harness::CODEX_TRUST_WARNING,
                            cx,
                        )
                        .into_any_element(),
                    );
                    panels.push(div().flex().child(link).into_any_element());
                }
                // An experimental integration's page says so first (R-X7A0R, R-AP3N5):
                // the marking comes from `LaunchHarness::is_experimental`, never from naming the harness. Whether the
                // page has settings of its own is decided before that note goes in, since the note is not one.
                let empty = panels.is_empty();
                if harness.is_experimental() {
                    panels.insert(
                        0,
                        card::help(EXPERIMENTAL_AGENT_ID, EXPERIMENTAL_AGENT, cx)
                            .into_any_element(),
                    );
                }
                if empty {
                    panels.push(
                        card::help(NO_AGENT_SETTINGS_ID, NO_AGENT_SETTINGS, cx).into_any_element(),
                    );
                }
                panels
            }
            Section::CustomAgent(_) | Section::AddCustomAgent => custom_agents::catalog_notice(cx)
                .into_iter()
                .chain(
                    self.custom_editor()
                        .cloned()
                        .map(IntoElement::into_any_element),
                )
                .collect(),
            Section::Notifications => [
                self.sounds(preferences, window, cx),
                card::rows(
                    [self.switch(Choice::CheckAnnouncements, preferences, window, cx)],
                    cx,
                )
                .into_any_element(),
            ]
            .into_iter()
            .chain(self.ntfy.iter().cloned().map(IntoElement::into_any_element))
            .collect(),
            Section::App => {
                let weak = cx.weak_entity();
                let rows = app::section(
                    &self.app,
                    move |on, _, cx| {
                        let _ = weak.update(cx, |dialog, cx| {
                            dialog.app.set(on, cx);
                            cx.notify();
                        });
                    },
                    window,
                    cx,
                )
                .into_iter()
                .flatten()
                .map(IntoElement::into_any_element)
                .chain(
                    crate::desktop::updates::upgrade_notes(cx)
                        .is_some()
                        .then(|| self.switch(Choice::ShowWhatsNew, preferences, window, cx)),
                );
                vec![card::rows(rows, cx).into_any_element()]
            }
            Section::Credentials => {
                let conflict = (self.key_conflict && self.keys_disagree(cx)).then(|| {
                    let message = "You entered two different Tensorlake keys. Save the one you want to use, \
                                   or discard the extra change if the right key is already saved.";
                    choices::outcome_line(
                        "settings-key-conflict",
                        Role::Alert,
                        theme::color(theme::palette(cx).danger),
                    )
                    .aria_label(message)
                    .child(message)
                    .into_any_element()
                });
                conflict
                    .into_iter()
                    .chain(
                        self.credentials
                            .iter()
                            .cloned()
                            .map(IntoElement::into_any_element),
                    )
                    .collect()
            }
            Section::Tensorlake => self
                .tensorlake_section
                .iter()
                .map(|section| section.clone().into_any_element())
                .collect(),
            Section::Recipes => self
                .recipes
                .iter()
                .map(|section| section.clone().into_any_element())
                .collect(),
            Section::Transfer => self
                .transfer
                .iter()
                .map(|section| section.clone().into_any_element())
                .collect(),
        }
    }

    /// A configuration import replaced what every lazily loaded section shows: forget each one, with its drafts, failure
    /// lines and refused presses, so it is made again, and reads the imported configuration, the next time it shows
    /// ([`SettingsDialog::show`]). The import question named the drafts this discards before the user confirmed, and
    /// an import never starts while work a close waits for is out (`forms_busy`).
    ///
    /// A cache clear or leftover Delete started in this dialog refuses an import while it runs. Only their old
    /// outcomes can be dropped here. An unanswered recipe Delete refuses the import even across an ordinary close
    /// and reopen (R-818J3). Other work that carries on by itself (a recipe build, a recipe Delete still cleaning
    /// up after its answer, Create SSH key) can still be running when its page goes. Only the page's wait ends
    /// here (R-S6GA7). The remade page reads the work's state from the helm, and the
    /// helm refuses the import itself while a recipe still has unfinished work (R-CC2S1).
    ///
    /// Immediate choices (switches, Appearance, Terminal's link choice and Hosts' idle timeout) already show the pushed
    /// preference row whenever no save is out, but the failure line of a refused one would stay beside the imported
    /// value, so their drafts start anew as in [`SettingsDialog::new`]. That drops no save: an import is refused while a
    /// preference save is out (R-818J3). App's automatic-updates switch is this device's own setting, not part of an
    /// import, and keeps its line. Export & import stays too, including its export line.
    fn configuration_replaced(&mut self, cx: &mut Context<Self>) {
        self.checkout_fields = None;
        self.spare = Configured::new();
        self.cache_clears.clear();
        self.ntfy = None;
        self.file_types = None;
        self.preamble = None;
        self.voice.clear(cx);
        self.containers = None;
        self.credentials = None;
        self.tensorlake = None;
        self.tensorlake_section = None;
        self.recipes = None;
        self.custom_agents.clear();
        for trust in &mut self.trust {
            trust.state = Configured::new();
            trust.read_started = false;
        }
        for hook in &mut self.hooks {
            hook.state = Configured::new();
            hook.read_started = false;
        }
        self.tunnels.failure = None;
        for switch in &mut self.switches {
            switch.draft = Draft::load(false);
        }
        self.idle_auto_suspend = Draft::load(farhelm_proto::DEFAULT_IDLE_AUTO_SUSPEND_MINUTES);
        self.appearance = Draft::load(Preference::System);
        self.link_click = Draft::load(LinkClick::Intercept);
        self.pending_choice = None;
        self.refused = Refused::default();
        self.key_conflict = false;
        self.close_outcome = None;
        self.unseen_refusals.clear();
        self.focus_on = None;
        cx.notify();
    }
}

/// A click handler that dismisses the dialog through the layer manager, as Escape does: what both close controls do.
/// Called from the click, not from inside an update of the dialog, since the layer manager may ask the dialog things.
fn dismiss(
    dialog: WeakEntity<SettingsDialog>,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| {
        let layer = dialog.upgrade().and_then(|dialog| dialog.read(cx).layer);
        if let Some(layer) = layer {
            layers::dismiss(layer, window, cx);
        }
    }
}

/// The transfer dialog takes focus when it opens, but until the next
/// paint GPUI still dispatches pointer events to this page. Stop them
/// in capture, before a search field, navigation row or checkbox reacts.
/// The hitbox leaves approval cards above Settings usable throughout.
fn transfer_input_guard(dialog: WeakEntity<SettingsDialog>) -> impl IntoElement {
    gpui::canvas(
        |bounds, window, _| {
            window
                .insert_hitbox(bounds, gpui::HitboxBehavior::Normal)
                .id
        },
        move |_, hit, window, _| {
            let guard = move |phase, over_page: bool, window: &mut Window, cx: &mut App| {
                if phase == gpui::DispatchPhase::Capture
                    && over_page
                    && dialog
                        .upgrade()
                        .is_some_and(|dialog| dialog.read(cx).transfer_busy(cx))
                {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            };
            let press = guard.clone();
            let release = guard.clone();
            window.on_mouse_event(move |_: &gpui::MouseDownEvent, phase, window, cx| {
                press(phase, hit.is_hovered(window), window, cx)
            });
            window.on_mouse_event(move |_: &gpui::MouseUpEvent, phase, window, cx| {
                release(phase, hit.is_hovered(window), window, cx)
            });
            window.on_mouse_event(move |_: &gpui::ScrollEvent, phase, window, cx| {
                guard(phase, hit.should_handle_scroll(window), window, cx)
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl Render for SettingsDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let store = session::current_store(cx);
        self.sync_custom_agents(store.as_ref(), window, cx);
        self.search.refresh_custom_catalog(cx);
        let preferences = store
            .as_ref()
            .and_then(|store| preferences(store.read(cx).collections()))
            .cloned();
        let weak = cx.weak_entity();

        let searching = self.search.active();
        if let Some(scroll) = self.close_scroll.take()
            && !searching
        {
            // The page's end first, applied as this frame lays the page out; the reveal then runs once this frame is
            // on screen, when the refused control has recorded where it is drawn ([`editing::CloseScroll`]).
            match scroll.from() {
                editing::PageEnd::Top => self.page_scroll.set_offset(gpui::Point::default()),
                editing::PageEnd::Bottom => self.page_scroll.scroll_to_bottom(),
            }
            // Focus recovery can scroll the page again when the focused control on the old page disappears.
            // Restore the starting edge even for ntfy, whose error at the bottom has no control to reveal.
            let page = self.page_scroll.clone();
            window.defer(cx, move |window, cx| {
                page.set_offset(match scroll.from() {
                    editing::PageEnd::Top => gpui::Point::default(),
                    editing::PageEnd::Bottom => gpui::point(px(0.), -page.max_offset().y),
                });
                if let Some(reveal) = scroll.reveal() {
                    reveal.show(window, cx);
                }
                window.refresh();
            });
        }
        let page = if searching {
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .bg(theme::color(palette.settings_page))
                .child(self.search.pane(window, cx))
                .into_any_element()
        } else {
            self.page_drawn(window, cx);
            self.page(preferences.as_ref(), window, cx)
        };
        let body = div()
            .flex()
            .flex_1()
            .min_h_0()
            .text_color(theme::color(palette.fg_0))
            .children(
                (!searching && self.shown == Section::Transfer && !self.transfer_busy(cx))
                    .then(|| transfer_input_guard(weak.clone())),
            )
            .child(self.navigation(window, cx))
            .child(page);

        let close = Button::new(
            "settings-footer-close",
            "Close",
            HoverHelp::tooltip(CLOSE_HELP),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .focus(&self.close_focus)
        .on_click(dismiss(weak.clone()));
        // An open editor owns the row even if another form on this page is dirty. Its Delete question replaces its
        // controls until the question is answered.
        let editor_footer = match (searching, &self.shown) {
            (false, Section::Recipes) => self
                .recipes
                .as_ref()
                .and_then(|recipes| recipes.read(cx).editor())
                .map(|editor| recipes::Editor::footer(&editor, self.save_loop.is_some(), cx)),
            (false, Section::Credentials) => self
                .credentials
                .as_ref()
                .and_then(|credentials| credentials.read(cx).visible_editor())
                .map(|editor| {
                    credentials::Editor::footer(&editor, weak.clone(), self.save_loop.is_some(), cx)
                }),
            (false, Section::CustomAgent(_) | Section::AddCustomAgent) => {
                self.custom_footer(window, cx)
            }
            _ => None,
        };
        // A frame that draws no custom agent footer (search results, another page, a page whose editor is gone) must
        // drop its snapshot, or a return to the page could reuse one the window presented before the person left it.
        if searching || self.custom_editor().is_none() {
            self.custom_frame.clear();
        }
        // The same for Export's snapshot, which its page keeps.
        if (searching || self.shown != Section::Transfer)
            && let Some(page) = &self.transfer
        {
            page.update(cx, |page, _| page.undrawn());
        }
        let pending = if !searching && editor_footer.is_none() {
            self.page_answers(window, cx)
        } else {
            self.page_frame.clear();
            None
        };
        // Search has no result to open while a page is visible. It stays put across section
        // changes, unlike the switch where Settings opened. The credential and recipe editors
        // register their own fields when they replace the page.
        if pending.is_some()
            || (!searching
                && self.custom_editor().is_some_and(|editor| {
                    editor.read(cx).edit_state(cx) == editing::EditState::Dirty
                }))
        {
            focus::card_fallback(&self.search.focus_handle(cx), window, cx);
        }
        let confirming = editor_footer
            .as_ref()
            .is_some_and(|(_, _, confirming)| *confirming);
        let divided = !confirming && (editor_footer.is_some() || pending.is_some());
        let (note, mut answers) =
            pending.map_or((None, Vec::new()), |(note, answers)| (Some(note), answers));
        let note = note.or_else(|| {
            if editor_footer.is_some() && !confirming {
                self.editor_note(cx)
            } else {
                None
            }
        });
        if !confirming {
            answers.push(close);
        }
        let frame = DialogFrame::new("settings", "Settings", body, answers);
        let frame = if let Some(name) = note {
            frame.footer_lead(editing::unsaved_lead("settings-unsaved", name, palette))
        } else if !confirming && self.shown.custom_agent_key().is_none() {
            // A custom registration stores its capability checkboxes together with the other draft fields. Search
            // results cover the page, so they never get Notifications' note.
            let notifications = !searching && self.shown == Section::Notifications;
            frame.note(if notifications {
                NOTIFICATIONS_NOTE
            } else {
                FOOTER_NOTE
            })
        } else {
            frame
        };
        let (mut frame, notices) = match editor_footer {
            Some((actions, notices, _)) => (frame.footer_actions(actions), notices),
            None if !searching && self.shown == Section::Credentials => {
                let error = self
                    .credentials
                    .as_ref()
                    .and_then(|view| view.read(cx).editor())
                    .and_then(|editor| editor.read(cx).draw_error(cx));
                (frame, error)
            }
            None => (frame, None),
        };
        // Search can hide even the marked sidebar row. Keep this pointer independent of the
        // closing Save's result so a later refusal still explains why the sequence stopped.
        let pointer = (searching
            && self.has_unseen_delivery_report(cx)
            && !matches!(self.close_outcome, Some(editing::CloseOutcome::Deliveries)))
        .then(|| {
            let text = frame::DELIVERY_HELP;
            choices::outcome_line(
                "settings-delivery-warning",
                Role::Alert,
                theme::color(palette.warn_bright),
            )
            .aria_label(text)
            .child(text)
        });
        let result = if let Some(outcome) = self.close_outcome(cx) {
            let label = outcome.accessible_name();
            let at_target = self.showing_close_result(cx);
            if self.drawn_close_outcome.as_ref().map(|(text, _)| text) != Some(&label) {
                frame = frame.notices_from_start();
            }
            self.drawn_close_outcome = Some((label.clone(), at_target));
            Some(
                choices::outcome_line(
                    "settings-close-outcome",
                    Role::Alert,
                    theme::color(palette.warn_bright),
                )
                .aria_label(label)
                .child(outcome.named_by_parent()),
            )
        } else {
            self.drawn_close_outcome = None;
            None
        };
        if result.is_some() || pointer.is_some() {
            // A registration name can wrap past the height limit even during search,
            // when there are no editor controls to take keyboard focus.
            frame = frame.notices_stop("Settings save result").notices(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .children(result)
                    .children(pointer)
                    .children(notices),
            );
        } else if let Some(notices) = notices {
            frame = frame.notices(notices);
        }
        let frame = if divided {
            frame.separate_close()
        } else {
            frame
        };
        frame
            .summary(if Section::App.listed(cx) {
                SUMMARY_WITH_APP
            } else {
                SUMMARY
            })
            .tile(
                svg()
                    .path(Icon::Settings.path())
                    .size(px(28.))
                    .text_color(theme::color(palette.fg_0)),
            )
            .width(px(WIDTH))
            .fixed_height(px(HEIGHT))
            .split_body()
            .close(
                "Close settings",
                HoverHelp::tooltip(CLOSE_HELP),
                false,
                dismiss(weak),
            )
    }
}
