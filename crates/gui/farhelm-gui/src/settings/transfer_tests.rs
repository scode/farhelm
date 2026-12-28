//! Tests of Settings → Export & import over the helm client's fake transfers: what each button asks the system's file
//! panels and the helm, the import question built from the helm's inspection, what refuses an import and what it holds,
//! and what Settings does once an import has replaced the configuration.
//!
//! The native Save and Open panels are answered through GPUI's path prompt hook (`App::set_path_prompt_hook`), which
//! the test installs before pressing a button: the hook records what the app asked for and answers at once, so a test
//! sees both the suggested file name and the transfer that followed. The tests of what the page does while a panel is
//! still open install no hook, so the test platform holds the panel until they answer it. The transfers go to a
//! [`FakeTransfers`] served through the connection before the first snapshot, the same path the terminal's attachment
//! tests use.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use farhelm_helm_client::TransferError;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::fake::transfers::{FakeAnswer, FakeTransfer, FakeTransfers};
use farhelm_proto::gui_api::config_bundle::{
    ConfigBundleCounts, ConfigBundleInspection, ConfigImportBlocker, ConfigImportResult,
};
use farhelm_proto::ui_channel::Preferences;
use gpui::{
    IntoElement as _, ParentElement as _, PathPrompt, TestAppContext, VisualTestContext, div, px,
    size,
};

use super::choices::Choice;
use super::tests::{
    BOTH, CHECKOUTS_FAILED, DIALOG_BODY, Field, PROGRAM, appearance_chosen, checkouts_row,
    click_section, drawn, heading, idle_value, into_view, label_of, link_chosen, one_save,
    open_rail_serving, open_settings, push, reach, refuse_after, sent, show_checkouts, shows_whole,
    switch_on,
};
use super::transfer::{
    CREDENTIALS_ID, Control, EXPORT_CARD_ID, EXPORT_ID, EXPORT_OUTCOME_ID, IMPORT_CARD_ID,
    IMPORT_ID, IMPORT_OUTCOME_ID, LineEvent, TUNNELS_ID,
};
use super::{Section, SettingsDialog};
use crate::actions::THIS_PLATFORM;
use crate::hosts::status;
use crate::notices::{DroppedTransfer, Notice};
use crate::operations::{OpKey, Work};
use crate::session;
use crate::test_support::{any_open, bounds, click, focused_id, frame, keys, settle};
use farhelm_input_mapping::Platform;

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// What the app asked the system's file panels, in order: `Save <suggested name>` or `Open`.
type Asked = Rc<RefCell<Vec<String>>>;

/// Answer every file panel with `answer`, recording what was asked in the returned list. `None` stands for the user
/// cancelling the panel.
fn answer_panels(cx: &mut VisualTestContext, answer: Option<PathBuf>) -> Asked {
    let asked: Asked = Rc::default();
    let record = asked.clone();
    cx.update(|_, cx| {
        cx.set_path_prompt_hook(move |prompt| {
            record.borrow_mut().push(match &prompt {
                PathPrompt::Open(_) => "Open".to_owned(),
                PathPrompt::Save { suggested_name, .. } => {
                    format!("Save {}", suggested_name.clone().unwrap_or_default())
                }
            });
            answer.clone().map(|path| vec![path])
        })
    });
    asked
}

/// Settings open at Export & import, over a helm with default preferences, with the test's side of the transfers.
fn open_transfer(cx: &mut TestAppContext) -> (FakeTransfers, &mut VisualTestContext) {
    let (fake, served) = FakeTransfers::new();
    let (_helm, cx, _gear) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    open_settings(cx);
    click_section(cx, Section::Transfer);
    (fake, cx)
}

/// An inspection the helm might give: written by `exported`, inspected by a helm running `current`.
fn inspection(exported: &str, current: &str) -> ConfigBundleInspection {
    ConfigBundleInspection {
        bundle_sha256: "ab".repeat(32),
        exported_version: exported.to_owned(),
        current_version: current.to_owned(),
        schema_version: 1,
        includes_credentials: false,
        counts: ConfigBundleCounts {
            ssh_hosts: 2,
            ssh_host_tunnels: 0,
            ssh_hosts_with_tunnels: 0,
            launch_templates: 3,
            recipes: 1,
            custom_agents: 0,
            credentials: 0,
        },
        blockers: Vec::new(),
    }
}

/// The file the Open panel answers with in the import tests.
fn bundle_file() -> PathBuf {
    PathBuf::from("/fixture/moving/farhelm-configuration.tar.gz")
}

/// Press Import configuration…, have the Open panel answer [`bundle_file`], and answer the helm's inspection with
/// `inspected`. Returns what the panels were asked.
fn import_and_inspect(
    fake: &mut FakeTransfers,
    cx: &mut VisualTestContext,
    inspected: ConfigBundleInspection,
) -> Asked {
    let asked = answer_panels(cx, Some(bundle_file()));
    click(cx, IMPORT_ID);
    settle(cx);
    let mut started = fake.take();
    assert_eq!(started.len(), 1, "one inspection: {started:?}");
    match started.remove(0) {
        FakeTransfer::InspectConfigImport { file, answer } => {
            assert_eq!(file, bundle_file());
            answer.answer(Ok(inspected));
        }
        other => panic!("expected an inspection, got {other:?}"),
    }
    settle(cx);
    asked
}

/// The one import the GUI started since the last call: its digest, its version consent and its answer.
fn one_import(fake: &mut FakeTransfers) -> (String, bool, FakeAnswer<ConfigImportResult>) {
    let mut started = fake.take();
    assert_eq!(started.len(), 1, "one import: {started:?}");
    match started.remove(0) {
        FakeTransfer::ImportConfig {
            file,
            expected_sha256,
            allow_version_mismatch,
            answer,
        } => {
            assert_eq!(file, bundle_file(), "the import sends the inspected file");
            (expected_sha256, allow_version_mismatch, answer)
        }
        other => panic!("expected an import, got {other:?}"),
    }
}

/// What a successful import of [`inspection`]'s counts answers.
fn imported() -> ConfigImportResult {
    ConfigImportResult {
        imported: inspection("x", "x").counts,
        removed_ssh_hosts: 0,
    }
}

/// The work held on the import's key.
fn import_work(cx: &mut VisualTestContext) -> Option<Work> {
    cx.update(|_, cx| {
        session::current_operations(cx)
            .expect("a UI session")
            .read(cx)
            .in_flight(&OpKey::config_import())
    })
}

/// Everything a screen reader could read of what is drawn now ([`crate::test_support::spoken`]), one per element.
fn labels(cx: &mut VisualTestContext) -> Vec<String> {
    frame(cx)
        .into_iter()
        .filter_map(|node| crate::test_support::spoken(&node).map(str::to_owned))
        .collect()
}

/// Focus the Settings search field through its shortcut and type `query`.
fn search(cx: &mut VisualTestContext, query: &str) {
    keys(
        cx,
        match THIS_PLATFORM {
            Platform::Mac => "cmd-f",
            Platform::Linux => "ctrl-f",
        },
    );
    assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    cx.simulate_input(query);
    settle(cx);
}

// ---- Export ----------------------------------------------------------------------------------------------------------

/// R-5YFKT: the export must go where the user chose and include credentials only when they opted in, since an
/// unencrypted file of secrets the user did not ask for is the risk this page exists to avoid. Specified: the section
/// is listed as Export & import; Export configuration… asks the Save panel with a file name carrying this build's
/// version, and with the checkbox untouched sends an export without credentials to the chosen path; once answered, the
/// line in its card names that path. Checking the box draws the not-encrypted banner, and the next export sends
/// credentials but still excludes SSH host tunnels. Its line reminds the user to delete the file.
#[gpui::test]
fn export_asks_where_to_save_and_sends_the_credentials_choice(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    assert_eq!(
        label_of(cx, "settings-heading").as_deref(),
        Some("Export & import")
    );
    let destination = PathBuf::from("/fixture/out/config.tar.gz");
    let asked = answer_panels(cx, Some(destination.clone()));
    click(cx, EXPORT_ID);
    settle(cx);
    assert_eq!(
        *asked.borrow(),
        [format!(
            "Save farhelm-configuration-{}.tar.gz",
            farhelm_proto::BUILD_VERSION
        )]
    );
    let mut started = fake.take();
    let FakeTransfer::ExportConfig {
        include_credentials,
        include_ssh_host_tunnels,
        destination: sent_to,
        answer,
    } = started.remove(0)
    else {
        panic!("expected an export");
    };
    assert!(!include_credentials, "credentials stay out unless opted in");
    assert!(!include_ssh_host_tunnels);
    assert_eq!(sent_to, destination);
    answer.answer(Ok(()));
    settle(cx);
    let line = label_of(cx, EXPORT_OUTCOME_ID).expect("the export's outcome line");
    assert!(line.starts_with("Exported to "), "{line}");
    assert!(line.contains("config.tar.gz"), "{line}");

    assert!(label_of(cx, "settings-transfer-credentials-warning").is_none());
    click(cx, CREDENTIALS_ID);
    let warning = label_of(cx, "settings-transfer-credentials-warning")
        .expect("checking the box draws the not-encrypted banner");
    assert!(warning.starts_with("Not encrypted."), "{warning}");
    // The credentials warning and tunnel opt-in can push Export below the fold.
    super::tests::into_view(cx, EXPORT_ID);
    click(cx, EXPORT_ID);
    settle(cx);
    let FakeTransfer::ExportConfig {
        include_credentials,
        include_ssh_host_tunnels,
        answer,
        ..
    } = fake.take().remove(0)
    else {
        panic!("expected a second export");
    };
    assert!(include_credentials, "the opt-in reaches the request");
    assert!(!include_ssh_host_tunnels);
    answer.answer(Ok(()));
    settle(cx);
    let line = label_of(cx, EXPORT_OUTCOME_ID).expect("the second export's line");
    assert!(line.contains("delete it"), "{line}");
}

/// A redraw can install the Export handler before the checked box is visible. That handler must wait for
/// presentation. Once shown, the same button exports tunnels without also exporting credentials.
#[gpui::test]
fn ssh_tunnel_export_requires_a_presented_opt_in(cx: &mut TestAppContext) {
    use crate::test_support::{center, click_before_redraw, show_next_frame};
    let (mut fake, cx) = open_transfer(cx);
    let asked = answer_panels(cx, Some(bundle_file()));
    assert_eq!(super::tests::switch_on(cx, TUNNELS_ID), Some(false));
    let help = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("settings-transfer-tunnels-help"))
        .and_then(|node| node.value)
        .expect("the local access warning is accessible before opting in");
    assert!(help.contains("local services on your new machine while connected"));
    show_next_frame(cx);
    let toggle = center(cx, TUNNELS_ID);
    let export = center(cx, EXPORT_ID);
    cx.update(|window, cx| {
        click_before_redraw(toggle, window, cx);
        window.draw(cx).clear(cx);
        click_before_redraw(export, window, cx);
    });
    settle(cx);
    assert!(
        asked.borrow().is_empty(),
        "no Save panel before presentation"
    );
    assert_eq!(super::tests::switch_on(cx, TUNNELS_ID), Some(true));
    assert_eq!(
        center(cx, EXPORT_ID),
        export,
        "Export stayed under the pointer"
    );
    click(cx, EXPORT_ID);
    settle(cx);
    let mut started = fake.take();
    assert_eq!(started.len(), 1, "one export: {started:?}");
    let FakeTransfer::ExportConfig {
        include_credentials,
        include_ssh_host_tunnels,
        answer,
        ..
    } = started.remove(0)
    else {
        panic!("expected an export");
    };
    assert!(include_ssh_host_tunnels);
    assert!(!include_credentials);
    answer.answer(Ok(()));
    settle(cx);
}

/// Click each export opt-in, scrolling to it first, and check that it is disabled and neither changes: `credentials`
/// and `tunnels` are their values before and after, and the not-encrypted banner is up exactly when credentials are in.
/// Not being focusable is what tells a box drawn disabled from one whose toggle only refuses. `when` says what the page
/// is doing, for the failure message.
fn assert_opt_ins_locked(
    cx: &mut VisualTestContext,
    (credentials, tunnels): (bool, bool),
    when: &str,
) {
    use super::tests::{into_view, switch_on};
    for clicked in [None, Some(CREDENTIALS_ID), Some(TUNNELS_ID)] {
        if let Some(id) = clicked {
            into_view(cx, id);
            let drawn = frame(cx)
                .into_iter()
                .find(|node| node.element_id.as_deref() == Some(id))
                .unwrap_or_else(|| panic!("{id} is drawn"));
            assert!(!drawn.flags.focusable, "{id} is disabled {when}");
            click(cx, id);
            settle(cx);
        }
        assert_eq!(
            (switch_on(cx, CREDENTIALS_ID), switch_on(cx, TUNNELS_ID)),
            (Some(credentials), Some(tunnels)),
            "{when}, after clicking {clicked:?}"
        );
        assert_eq!(
            label_of(cx, "settings-transfer-credentials-warning").is_some(),
            credentials,
            "the banner follows the credentials choice {when}, after clicking {clicked:?}"
        );
    }
}

/// R-5YFKT: Settings stays usable behind the Save panel on macOS. If the credentials box could be unchecked there, the
/// "Not encrypted." banner would go away while Save still wrote every saved credential in the clear. Specified: with
/// both opt-ins checked, clicks on either change nothing while the Save panel is open and while the export is out, and
/// the banner stays up; the export carries both choices; once it ends, both boxes can be changed again. A cancelled
/// panel unlocks them too.
#[gpui::test]
fn the_export_opt_ins_are_locked_from_the_save_panel_until_the_export_ends(
    cx: &mut TestAppContext,
) {
    use super::tests::{into_view, switch_on};
    let (mut fake, cx) = open_transfer(cx);
    for id in [CREDENTIALS_ID, TUNNELS_ID] {
        into_view(cx, id);
        click(cx, id);
    }
    into_view(cx, EXPORT_ID);
    click(cx, EXPORT_ID);
    settle(cx);
    assert!(cx.did_prompt_for_new_path(), "the Save panel is open");
    assert_opt_ins_locked(cx, (true, true), "while the Save panel is open");
    assert!(cx.did_prompt_for_new_path(), "the Save panel stayed open");

    cx.simulate_new_path_selection(|_| Some(bundle_file()));
    settle(cx);
    let mut started = fake.take();
    assert_eq!(started.len(), 1, "one export: {started:?}");
    let FakeTransfer::ExportConfig {
        include_credentials,
        include_ssh_host_tunnels,
        answer,
        ..
    } = started.remove(0)
    else {
        panic!("expected an export");
    };
    assert!(include_credentials && include_ssh_host_tunnels);
    assert_opt_ins_locked(cx, (true, true), "while the export is out");
    answer.answer(Ok(()));
    settle(cx);

    into_view(cx, CREDENTIALS_ID);
    click(cx, CREDENTIALS_ID);
    assert_eq!(switch_on(cx, CREDENTIALS_ID), Some(false));

    into_view(cx, EXPORT_ID);
    click(cx, EXPORT_ID);
    settle(cx);
    assert!(cx.did_prompt_for_new_path(), "a second Save panel is open");
    assert_opt_ins_locked(cx, (false, true), "while the second Save panel is open");
    cx.simulate_new_path_selection(|_| None);
    settle(cx);
    into_view(cx, TUNNELS_ID);
    click(cx, TUNNELS_ID);
    assert_eq!(switch_on(cx, TUNNELS_ID), Some(false));
    assert!(fake.take().is_empty(), "the cancelled panel sent nothing");
}

/// R-5YFKT locks the opt-ins for an import too. Specified: with neither checked, clicks on either change nothing while
/// the Open panel is open and while the helm inspects the file; a refused inspection unlocks them.
#[gpui::test]
fn the_export_opt_ins_are_locked_while_an_import_file_is_picked_and_inspected(
    cx: &mut TestAppContext,
) {
    use super::tests::{into_view, switch_on};
    let (mut fake, cx) = open_transfer(cx);
    into_view(cx, IMPORT_ID);
    click(cx, IMPORT_ID);
    settle(cx);
    assert!(cx.did_prompt_for_paths(), "the Open panel is open");
    assert_opt_ins_locked(cx, (false, false), "while the Open panel is open");

    cx.simulate_path_prompt_response(|_| Some(vec![bundle_file()]));
    settle(cx);
    let mut started = fake.take();
    assert_eq!(started.len(), 1, "one inspection: {started:?}");
    let FakeTransfer::InspectConfigImport { answer, .. } = started.remove(0) else {
        panic!("expected an inspection");
    };
    assert_opt_ins_locked(cx, (false, false), "while the file is inspected");
    answer.answer(Err(TransferError::Lost(
        "fixture connection closed".to_owned(),
    )));
    settle(cx);
    into_view(cx, TUNNELS_ID);
    click(cx, TUNNELS_ID);
    assert_eq!(switch_on(cx, TUNNELS_ID), Some(true));
}

/// R-5YFKT and R-DT3YT: the boxes are drawn disabled only from the next frame, so a click right behind the press of
/// Export still runs the old frame's handler, and would show a choice the export does not carry. Specified: Export and
/// then each opt-in clicked with no redraw between leave both boxes unchecked, with the Save panel open.
#[gpui::test]
fn an_opt_in_clicked_before_the_export_press_is_drawn_does_not_change(cx: &mut TestAppContext) {
    use super::tests::switch_on;
    use crate::test_support::{center, click_before_redraw, show_next_frame};
    let (_fake, cx) = open_transfer(cx);
    show_next_frame(cx);
    let targets = [EXPORT_ID, CREDENTIALS_ID, TUNNELS_ID].map(|id| {
        assert!(shows_whole(cx, id, DIALOG_BODY), "{id} is on screen");
        center(cx, id)
    });
    cx.update(|window, cx| {
        for target in targets {
            click_before_redraw(target, window, cx);
        }
    });
    settle(cx);
    assert!(cx.did_prompt_for_new_path(), "the press opened the panel");
    assert_eq!(
        (switch_on(cx, CREDENTIALS_ID), switch_on(cx, TUNNELS_ID)),
        (Some(false), Some(false))
    );
}

/// R-5YFKT and R-DT3YT: the other order of the same race. Unchecking a box and pressing Export before a redraw exports
/// the choices last shown, so a page left showing the box unchecked would hide the banner while the file gets the
/// credentials. Specified: with both boxes checked and shown, unchecking each and then clicking Export with no redraw
/// between leaves both checked and the banner up, and the export carries both.
#[gpui::test]
fn an_opt_in_unchecked_right_before_export_shows_what_the_export_carries(cx: &mut TestAppContext) {
    use super::tests::switch_on;
    use crate::test_support::{center, click_before_redraw, show_next_frame};
    let (mut fake, cx) = open_transfer(cx);
    // Tall enough for the boxes, the banner and Export to be on screen together once scrolled to Export.
    cx.simulate_resize(size(px(1000.), px(1400.)));
    settle(cx);
    for id in [CREDENTIALS_ID, TUNNELS_ID] {
        click(cx, id);
        assert_eq!(switch_on(cx, id), Some(true));
    }
    super::tests::into_view(cx, EXPORT_ID);
    show_next_frame(cx);
    let targets = [CREDENTIALS_ID, TUNNELS_ID, EXPORT_ID].map(|id| {
        assert!(shows_whole(cx, id, DIALOG_BODY), "{id} is on screen");
        center(cx, id)
    });
    cx.update(|window, cx| {
        for target in targets {
            click_before_redraw(target, window, cx);
        }
    });
    settle(cx);
    assert!(cx.did_prompt_for_new_path(), "the press opened the panel");
    assert_opt_ins_locked(cx, (true, true), "after unchecking right before Export");
    cx.simulate_new_path_selection(|_| Some(bundle_file()));
    settle(cx);
    let FakeTransfer::ExportConfig {
        include_credentials,
        include_ssh_host_tunnels,
        ..
    } = fake.take().remove(0)
    else {
        panic!("expected an export");
    };
    assert!(include_credentials && include_ssh_host_tunnels);
}

/// R-DT3YT and R-TS3VJ: Export must act on choices the user can see. Coming back to the page with the same choices must
/// not count what was on screen before they left, or a key meant for the page they came from could open the Save panel.
/// Specified: with the tunnels box checked and shown, leave for another page and come back, or leave for search results
/// and come back through the one for Export, which puts focus on it. Draw without presenting: a click on the spot of
/// Export, or Enter on it, opens no panel. Once that frame is presented, a click there does.
#[gpui::test]
fn export_waits_until_a_page_returned_to_is_on_screen(cx: &mut TestAppContext) {
    use crate::test_support::{center, click_before_redraw, show_next_frame};
    let (_fake, cx) = open_transfer(cx);
    click(cx, TUNNELS_ID);
    settle(cx);
    let at = center(cx, EXPORT_ID);
    assert!(
        shows_whole(cx, EXPORT_ID, DIALOG_BODY),
        "the premise: Export is on screen without scrolling"
    );
    let settings = cx.update(|_, cx| {
        crate::layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open")
    });
    for searching in [false, true] {
        // Export goes by the last frame shown, so the choices it could wrongly reuse have to have been in one.
        show_next_frame(cx);
        assert_eq!(
            super::tests::switch_on(cx, TUNNELS_ID),
            Some(true),
            "the premise: the box is checked and shown (searching: {searching})"
        );
        settings.update_in(cx, |settings, window, cx| {
            if searching {
                settings.search.set_query("tunnel", window, cx);
            } else {
                settings.show(Section::Sessions, window, cx);
            }
            cx.notify();
        });
        show_next_frame(cx);
        assert!(
            !frame(cx)
                .iter()
                .any(|node| node.element_id.as_deref() == Some(EXPORT_ID)),
            "the premise: the page is gone (searching: {searching})"
        );
        cx.update(|window, cx| {
            settings.update(cx, |settings, cx| {
                if searching {
                    let export = super::Target::Transfer(super::transfer::Control::Export);
                    settings.open_search_target(Section::Transfer, export, window, cx);
                } else {
                    settings.show(Section::Transfer, window, cx);
                }
                cx.notify();
            });
            window.draw(cx).clear(cx);
            if !searching {
                click_before_redraw(at, window, cx);
            }
        });
        if searching {
            assert_eq!(
                focused_id(cx).as_deref(),
                Some(EXPORT_ID),
                "the premise: the search result put focus on Export"
            );
            // Not `keys`, which would show the frame first.
            cx.simulate_keystrokes("enter");
        }
        settle(cx);
        assert!(
            !cx.did_prompt_for_new_path(),
            "no Save panel before the page is presented (searching: {searching})"
        );
        show_next_frame(cx);
        assert_eq!(
            center(cx, EXPORT_ID),
            at,
            "the premise: the click spot is Export (searching: {searching})"
        );
        click(cx, EXPORT_ID);
        settle(cx);
        assert!(
            cx.did_prompt_for_new_path(),
            "Export works again (searching: {searching})"
        );
        cx.simulate_new_path_selection(|_| None);
        settle(cx);
    }
}

/// R-4EZSC and R-NR1D5: a close asked while the export is out must wait for it, or closing would drop the request and
/// the user would never learn whether the file was written. Specified: with an export in flight, Escape leaves Settings
/// open; once the export answers, Settings closes on its own.
#[gpui::test]
fn a_close_waits_for_an_export_in_flight(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    answer_panels(cx, Some(PathBuf::from("/fixture/out/config.tar.gz")));
    click(cx, EXPORT_ID);
    settle(cx);
    let FakeTransfer::ExportConfig { answer, .. } = fake.take().remove(0) else {
        panic!("expected an export");
    };
    keys(cx, "escape");
    assert!(any_open(cx), "Settings waits for the export");
    answer.answer(Ok(()));
    settle(cx);
    assert!(
        !any_open(cx),
        "the waiting close went on once the export answered"
    );
}

/// R-NR1D5: the Save panel stays open while the person uses Settings, so its answer can start an export under the
/// question about unsaved changes. Discard must not close Settings over it, or nobody learns whether the file was
/// written. Specified: with the panel open and a draft typed on Add custom agent, Close asks about the draft; choosing a
/// destination starts the export; Discard leaves Settings open while it is out; once it answers, the question about the
/// draft is back, and Discard then closes Settings.
#[gpui::test]
fn discard_waits_for_an_export_started_under_the_close_question(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    click(cx, EXPORT_ID);
    settle(cx);
    assert!(cx.did_prompt_for_new_path(), "the Save panel is open");
    click_section(cx, Section::AddCustomAgent);
    super::tests::fill(cx, "custom-agent-name", "Fixture Agent");
    super::tests::ask_to_close_over_a_draft(cx);
    cx.simulate_new_path_selection(|_| Some(PathBuf::from("/fixture/out/config.tar.gz")));
    settle(cx);
    let FakeTransfer::ExportConfig { answer, .. } = fake.take().remove(0) else {
        panic!("expected an export");
    };
    click(cx, "prompt-alternative-0");
    settle(cx);
    assert!(any_open(cx), "Discard waits for the export");
    assert_eq!(label_of(cx, "prompt"), None, "the question was answered");
    answer.answer(Ok(()));
    settle(cx);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?"),
        "the close goes on where it was"
    );
    click(cx, "prompt-alternative-0");
    settle(cx);
    assert!(!any_open(cx), "Discard closes Settings now");
}

/// R-NR1D5 and R-FCTN5: a failed export that stops a waiting close keeps Settings open on Export & import, which tells
/// the person why only if the line under Export is on screen. The credentials warning can push it below the fold.
/// Even at the smallest window size, returning from another page must reveal both the button and the line.
#[gpui::test]
fn a_failed_export_that_stops_a_close_is_scrolled_into_view(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    click(cx, CREDENTIALS_ID);
    settle(cx);
    answer_panels(cx, Some(PathBuf::from("/fixture/out/config.tar.gz")));
    super::tests::into_view(cx, EXPORT_ID);
    click(cx, EXPORT_ID);
    settle(cx);
    let FakeTransfer::ExportConfig { answer, .. } = fake.take().remove(0) else {
        panic!("expected an export");
    };
    // A short window forces the close refusal to reveal the outcome after switching back.
    cx.simulate_resize(size(px(720.), px(560.)));
    settle(cx);
    click_section(cx, Section::Sessions);
    keys(cx, "escape");
    assert!(any_open(cx), "the premise: Escape waits for the export");
    answer.answer(Err(TransferError::Lost(
        "fixture connection closed".to_owned(),
    )));
    settle(cx);
    assert!(any_open(cx), "the failure keeps Settings open");
    assert_eq!(heading(cx).as_deref(), Some("Export & import"));
    assert!(shows_whole(cx, EXPORT_ID, DIALOG_BODY));
    assert!(
        shows_whole(cx, EXPORT_OUTCOME_ID, DIALOG_BODY),
        "the outcome line {:?} is inside the body's visible part {:?}",
        bounds(cx, EXPORT_OUTCOME_ID),
        bounds(cx, DIALOG_BODY)
    );
}

/// R-0GZCQ: someone whose export fails has to know that saving it failed, not that a file could not be read. Specified:
/// the whole outcome line after the helm client could not write the file.
#[gpui::test]
fn an_export_that_was_not_saved_says_so(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    answer_panels(cx, Some(PathBuf::from("/fixture/out/config.tar.gz")));
    click(cx, EXPORT_ID);
    settle(cx);
    let FakeTransfer::ExportConfig { answer, .. } = fake.take().remove(0) else {
        panic!("expected an export");
    };
    answer.answer(Err(TransferError::NotSaved(
        "No space left on device (os error 28)".to_owned(),
    )));
    settle(cx);
    assert_eq!(
        label_of(cx, EXPORT_OUTCOME_ID).as_deref(),
        Some("Not exported: the file could not be saved: No space left on device (os error 28)")
    );
}

/// R-818J3: the helm's API carries paths as UTF-8, and a path that is not would reach it mangled or not at all; the
/// page must say so instead of sending anything. Specified: when the Save or the Open panel answers with a path that is
/// not valid UTF-8, no transfer starts and the line in its card says why.
#[cfg(unix)]
#[gpui::test]
fn a_path_that_is_not_utf8_is_refused_before_anything_is_sent(cx: &mut TestAppContext) {
    use std::os::unix::ffi::OsStringExt as _;
    let (mut fake, cx) = open_transfer(cx);
    let path = PathBuf::from(std::ffi::OsString::from_vec(
        b"/fixture/conf\xff.tar.gz".to_vec(),
    ));
    for (button, line_id) in [
        (EXPORT_ID, EXPORT_OUTCOME_ID),
        (IMPORT_ID, IMPORT_OUTCOME_ID),
    ] {
        answer_panels(cx, Some(path.clone()));
        into_view(cx, button);
        click(cx, button);
        settle(cx);
        assert!(fake.take().is_empty(), "{button}: nothing is sent");
        let line = label_of(cx, line_id).expect("the refusal's line");
        assert!(line.contains("isn't valid UTF-8"), "{button}: {line}");
    }
}

// ---- The import question ---------------------------------------------------------------------------------------------

/// Importing a file exported on this machine can bring the same hosts back without their session organization.
/// Both the export help and the question must make that loss clear before the user commits to either action.
#[gpui::test]
fn export_and_import_explain_what_remote_sessions_lose(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    let help = label_of(cx, "settings-transfer-export-help").expect("accessible export help");
    assert!(
        help.contains(
            "leaves out local and remote sessions (including their groups, pins and their order, mutes and read marks), recent folders"
        ),
        "{help}"
    );

    import_and_inspect(&mut fake, cx, inspection("1", "1"));
    let warning = label_of(cx, "settings-import-remote-losses").expect("accessible import warning");
    assert!(
        warning.contains(
            "Even if this file includes the same hosts, remote sessions lose their groups, pins and their order, \
             mutes and read marks. Empty groups disappear. Farhelm clears the list of recent remote folders."
        ),
        "{warning}"
    );
    let kept = label_of(cx, "settings-import-keeps").expect("what remains after import");
    assert!(
        kept.contains("Remote sessions and files stay on their hosts")
            && kept.contains(
                "local sessions keep running with their groups, pins, mutes and read marks intact"
            ),
        "{kept}"
    );
}

/// Import grants remote access even when credentials were left out. Count just the hosts with mappings so the
/// user can tell how many of the imported SSH hosts gain that access.
#[gpui::test]
fn the_import_question_counts_ssh_tunnels_and_warns_about_local_access(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    let mut inspected = inspection("1", "1");
    inspected.counts.ssh_host_tunnels = 3;
    inspected.counts.ssh_hosts_with_tunnels = 1;
    import_and_inspect(&mut fake, cx, inspected);
    let line = label_of(cx, "settings-import-tunnels").expect("accessible tunnel summary");
    assert!(
        line.contains("included (3 tunnels across 1 host)"),
        "{line}"
    );
    assert!(
        line.contains("While connected") && line.contains("local services on this machine"),
        "{line}"
    );
}

/// Replacement also drops any mappings the file omits. A zero count must tell the user about that loss.
#[gpui::test]
fn the_import_question_warns_when_ssh_tunnels_will_be_cleared(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    let inspected = inspection("1", "1");
    assert_eq!(inspected.counts.ssh_host_tunnels, 0);
    import_and_inspect(&mut fake, cx, inspected);
    let line = label_of(cx, "settings-import-tunnels").expect("accessible clearing warning");
    assert!(
        line.contains("not included")
            && line.contains("clear all outbound tunnels configured on SSH hosts"),
        "{line}"
    );
}

/// R-D49ES: an import can turn on folder trust, let agents on the imported hosts act without asking, and add commands
/// that run in every new checkout. Someone importing a file they didn't write agrees to code running on their hosts, so
/// the replacement warning (and any version-mismatch warning) must sit at the top of the question, wholly visible
/// without scrolling at the smallest window size while the confirming button is clickable—and even after a refusal
/// notice appears—while keyboard scrolling still brings lower details into view.
///
/// Specified, on the real text system (R-VE9DD) at `MIN_WINDOW_SIZE`:
/// - For both a same-version file and a mismatched-version file with no blockers (Confirm enabled), the replacement
///   banner, remote session losses and any version mismatch are wholly visible on open without scrolling.
///   A screen reader gets the replacement banner once. That banner stays wholly visible after a refusal.
/// - With four sandbox blockers making the body scroll, the replacement banner still starts wholly visible on open,
///   and Tab to the scroll region plus Down brings the lower `keeps` note wholly into view.
#[test]
fn the_import_question_names_trust_permissions_and_commands() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        for (exported, current) in [("1.2.3", "1.2.3"), ("1.1.0", "1.2.3")] {
            let mismatch = exported != current;
            let (mut fake, cx) = open_transfer(cx);
            import_and_inspect(&mut fake, cx, inspection(exported, current));
            cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
            settle(cx);

            let banner = label_of(cx, "settings-import-replaces").expect("the replacement banner");
            assert_eq!(
                labels(cx).iter().filter(|words| **words == banner).count(),
                1,
                "{exported}: a screen reader gets the banner once"
            );
            assert!(
                banner.contains(
                    "It also replaces folder trust, what agents on imported SSH hosts may do without asking, and the \
                     commands run in new checkouts."
                ),
                "{exported}: {banner}"
            );
            assert!(
                shows_whole(cx, "settings-import-replaces", "prompt-body"),
                "{exported}: replacement warning must be wholly visible without scrolling at MIN_WINDOW_SIZE"
            );
            if mismatch {
                assert!(
                    shows_whole(cx, "settings-import-mismatch", "prompt-body"),
                    "{exported}: version-mismatch warning must be wholly visible without scrolling at MIN_WINDOW_SIZE"
                );
            }
            assert!(
                shows_whole(cx, "settings-import-remote-losses", "prompt-body"),
                "{exported}: remote session losses must be visible before confirming"
            );

            // Confirming and receiving a refusal keeps the replacement warning wholly visible without scrolling.
            click(cx, "prompt-confirm");
            settle(cx);
            let (_, _, answer) = one_import(&mut fake);
            answer.answer(Err(TransferError::Refused {
                status: 409,
                message: "the file changed after it was inspected".to_owned(),
            }));
            settle(cx);
            assert!(
                shows_whole(cx, "settings-import-replaces", "prompt-body"),
                "{exported}: replacement warning stays wholly visible after a refusal at MIN_WINDOW_SIZE"
            );
        }

        // With four blockers making the question long, the warning still leads above the fold and the keyboard still
        // scrolls down to the lower details.
        let (mut fake, cx) = open_transfer(cx);
        let mut inspected = inspection("1.1.0", "1.2.3");
        inspected.blockers = ["one", "two", "three", "four"]
            .map(|name| ConfigImportBlocker::EnvironmentHost { name: name.into() })
            .into();
        import_and_inspect(&mut fake, cx, inspected);
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        assert!(
            shows_whole(cx, "settings-import-replaces", "prompt-body"),
            "blocked mismatch: replacement warning still starts wholly visible"
        );
        assert!(
            !shows_whole(cx, "settings-import-keeps", "prompt-body"),
            "premise: lower details start below the fold with four blockers"
        );
        reach(cx, "prompt-body-stop");
        for _ in 0..40 {
            if shows_whole(cx, "settings-import-keeps", "prompt-body") {
                break;
            }
            keys(cx, "down");
        }
        assert!(
            shows_whole(cx, "settings-import-keeps", "prompt-body"),
            "the keys bring the lower details into view"
        );
    });
}

/// R-D49ES and R-4PAGG: the answer must authorize exactly the file the helm inspected, and a stray Enter must keep the
/// configuration, because the import cannot be undone. Specified: Import configuration… asks the Open panel; once the
/// helm's inspection answers with the same version on both sides, the question "Replace this Farhelm's configuration?"
/// opens with focus on Cancel; its Replace configuration sends the inspected file with the inspection's digest and no
/// version consent, holding the import's key as an import while it is out; the helm's answer closes the question,
/// releases the key and leaves a line saying what was imported.
#[gpui::test]
fn a_same_version_import_starts_on_cancel_and_sends_the_inspected_digest(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    let inspected = inspection("1.2.3", "1.2.3");
    let digest = inspected.bundle_sha256.clone();
    let asked = import_and_inspect(&mut fake, cx, inspected);
    assert_eq!(*asked.borrow(), ["Open"]);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Replace this Farhelm's configuration?")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        label_of(cx, "prompt-confirm").as_deref(),
        Some("Replace configuration")
    );
    assert!(label_of(cx, "settings-import-mismatch").is_none());

    click(cx, "prompt-confirm");
    settle(cx);
    let (sha, mismatch, answer) = one_import(&mut fake);
    assert_eq!(sha, digest);
    assert!(!mismatch, "a same-version answer accepts no mismatch");
    assert_eq!(import_work(cx), Some(Work::ImportConfig));
    answer.answer(Ok(imported()));
    settle(cx);
    assert!(
        label_of(cx, "prompt").is_none(),
        "success closes the question"
    );
    assert_eq!(import_work(cx), None, "the key is released");
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the import's line");
    assert!(line.starts_with("Imported 2 remote SSH hosts"), "{line}");
    assert!(line.contains("show Take over in Hosts"), "{line}");
}

/// R-5YFKT: the line after an import tells the user to take over the remote SSH hosts it brought; with none, that
/// advice would send them looking for hosts that are not there. Specified: an import that brought no remote SSH host
/// leaves a line that names what came in and says nothing about Take over.
#[gpui::test]
fn an_import_without_ssh_hosts_says_nothing_about_take_over(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    let mut result = imported();
    result.imported.ssh_hosts = 0;
    click(cx, "prompt-confirm");
    settle(cx);
    let (_, _, answer) = one_import(&mut fake);
    answer.answer(Ok(result));
    settle(cx);
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the import's line");
    assert!(line.starts_with("Imported 0 remote SSH hosts"), "{line}");
    assert!(!line.contains("Take over"), "{line}");
}

/// R-D49ES: a refusal must keep the question open with the helm's reason, so the user learns why (here, the file
/// changed after it was inspected) instead of seeing the question vanish. Specified: when the helm refuses the import
/// with 409 and its words, the question stays open, shows those words, and the import's key is released.
#[gpui::test]
fn a_refused_import_keeps_the_question_open_with_the_helms_reason(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    click(cx, "prompt-confirm");
    settle(cx);
    let (_, _, answer) = one_import(&mut fake);
    answer.answer(Err(TransferError::Refused {
        status: 409,
        message: "the file changed after it was inspected".to_owned(),
    }));
    settle(cx);
    assert!(label_of(cx, "prompt").is_some(), "the question stays open");
    let reason = label_of(cx, "settings-import-refusal").expect("the refusal's reason");
    assert!(
        reason.contains("the file changed after it was inspected"),
        "{reason}"
    );
    assert_eq!(import_work(cx), None);
}

/// R-5YFKT and R-D49ES: importing a file another version wrote is unsupported, so the user must see that plainly, and
/// only the answer under that warning may tell the helm to accept the mismatch. Specified: an inspection whose versions
/// differ opens "Import configuration from a different version?" with the version-mismatch banner, focus on Cancel,
/// and the confirming answer Import anyway, which sends `allow_version_mismatch: true`.
#[gpui::test]
fn a_version_mismatch_warns_bluntly_and_only_its_answer_accepts_the_mismatch(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_transfer(cx);
    import_and_inspect(&mut fake, cx, inspection("1.1.0", "1.2.3"));
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Import configuration from a different version?")
    );
    let banner = label_of(cx, "settings-import-mismatch").expect("the unsupported-version banner");
    assert!(
        banner.starts_with("Version mismatch — importing is not supported."),
        "{banner}"
    );
    assert!(
        banner.contains("1.1.0") && banner.contains("1.2.3"),
        "{banner}"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        label_of(cx, "prompt-confirm").as_deref(),
        Some("Import anyway")
    );
    click(cx, "prompt-confirm");
    settle(cx);
    let (_, mismatch, _answer) = one_import(&mut fake);
    assert!(
        mismatch,
        "the mismatch question's answer accepts the mismatch"
    );
}

/// R-07RYQ: the bundle's version and the names the helm reports are text another machine wrote; drawn raw, a
/// right-to-left override or a terminal escape could disguise what the user is agreeing to. Specified: an inspection
/// whose exported version and blocker names hold such characters opens a question where they appear only escaped
/// (`<U+202E>`), and no accessible name anywhere carries the raw characters.
#[gpui::test]
fn bundle_metadata_and_blocker_names_reach_the_question_escaped(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    let mut inspected = inspection("1.0\u{202e}exe", "1.2.3");
    inspected.blockers = vec![
        ConfigImportBlocker::EnvironmentHost {
            name: "box\u{202e}gpj".to_owned(),
        },
        ConfigImportBlocker::RecipeArtifacts {
            recipe: "rust\u{1b}[31m".to_owned(),
        },
        ConfigImportBlocker::Busy {
            what: "a host being set up".to_owned(),
        },
    ];
    import_and_inspect(&mut fake, cx, inspected);
    assert!(
        label_of(cx, "prompt").is_some(),
        "the premise: the question opened"
    );
    let drawn = labels(cx);
    assert!(
        drawn.iter().any(|label| label.contains("1.0<U+202E>exe")),
        "the version appears escaped: {drawn:?}"
    );
    assert!(
        drawn.iter().any(|label| label.contains("box<U+202E>gpj")),
        "the blocker's name appears escaped: {drawn:?}"
    );
    assert!(
        drawn
            .iter()
            .all(|label| !label.contains('\u{202e}') && !label.contains('\u{1b}')),
        "no raw control characters: {drawn:?}"
    );
}

/// R-D49ES: the question must say which unsaved Settings drafts the import discards, since confirming drops them
/// without the close question ever asking. Specified: with an unsaved draft on Add custom agent, the question's line
/// names "Add custom agent".
#[gpui::test]
fn the_import_question_names_unsaved_drafts_it_discards(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    click_section(cx, Section::AddCustomAgent);
    super::tests::fill(cx, "custom-agent-name", "Fixture Agent");
    click_section(cx, Section::Transfer);
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    let line = label_of(cx, "settings-import-unsaved-line").expect("the unsaved drafts line");
    assert!(line.contains("Add custom agent"), "{line}");
    assert_eq!(
        labels(cx).iter().filter(|words| **words == line).count(),
        1,
        "a screen reader gets the unsaved-changes line once"
    );
}

/// R-51X61: a question must not open over what the user went on to do while the helm was checking the file; it would
/// take the keys they are typing. Specified: when a key is pressed after the Open panel answered and before the
/// inspection answers, no question opens and the line in its card says the file was not imported.
#[gpui::test]
fn moving_on_while_the_file_is_checked_opens_no_question(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    answer_panels(cx, Some(bundle_file()));
    click(cx, IMPORT_ID);
    settle(cx);
    let FakeTransfer::InspectConfigImport { answer, .. } = fake.take().remove(0) else {
        panic!("expected an inspection");
    };
    keys(cx, "tab");
    answer.answer(Ok(inspection("1.2.3", "1.2.3")));
    settle(cx);
    assert!(label_of(cx, "prompt").is_none(), "no question opens");
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the page says why");
    assert!(
        line.starts_with("Import cancelled because you moved"),
        "{line}"
    );
}

/// The one inspection the GUI started since the last call, of [`bundle_file`]: its answer.
fn one_inspection(fake: &mut FakeTransfers) -> FakeAnswer<ConfigBundleInspection> {
    let mut started = fake.take();
    assert_eq!(started.len(), 1, "one inspection: {started:?}");
    match started.remove(0) {
        FakeTransfer::InspectConfigImport { file, answer } => {
            assert_eq!(file, bundle_file());
            answer
        }
        other => panic!("expected an inspection, got {other:?}"),
    }
}

/// Press Import configuration… and leave the Open panel up, as a system that keeps Settings usable behind it does.
fn hold_the_open_panel(cx: &mut VisualTestContext) {
    super::tests::into_view(cx, IMPORT_ID);
    click(cx, IMPORT_ID);
    settle(cx);
    assert!(cx.did_prompt_for_paths(), "the Open panel is open");
}

/// Check that the file chosen in the Open panel imported nothing and that exactly the one notice about it is up.
pub(super) fn assert_import_dropped(cx: &mut VisualTestContext) {
    assert_eq!(
        cx.update(|_, cx| crate::notices::posted(cx)),
        [Notice::TransferDropped(DroppedTransfer::ImportCovered)]
    );
}

/// Check that the Import card's result is on screen, inside the body's visible part.
fn assert_outcome_in_view(cx: &mut VisualTestContext, when: &str) {
    assert!(
        shows_whole(cx, IMPORT_OUTCOME_ID, DIALOG_BODY),
        "{when}: the outcome line {:?} is inside the body's visible part {:?}",
        bounds(cx, IMPORT_OUTCOME_ID),
        bounds(cx, DIALOG_BODY)
    );
}

/// R-818J3: Settings can stay usable behind the Open panel. A question about replacing everything, opened over an
/// unrelated page, would leave its result where the user is not looking, and the import would blank the page they see.
/// Specified: with the panel open, type a name on Add custom agent, or search, in a window of the smallest size, and
/// only then choose a file. Export & import is back at once, with the line saying that the file is being checked on
/// screen and focus on something that is drawn, although the field that held it is gone. The import question opens over
/// the page once the helm has checked the file, and after the import the page's result line is on screen.
#[gpui::test]
fn choosing_a_file_shows_export_and_import_again(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    for searching in [false, true] {
        hold_the_open_panel(cx);
        if searching {
            search(cx, "tunnel");
        } else {
            click_section(cx, Section::AddCustomAgent);
            super::tests::fill(cx, "custom-agent-name", "Fixture Agent");
            // Every text field's inner element has this id.
            assert_eq!(
                focused_id(cx).as_deref(),
                Some("input-state"),
                "the premise: focus is in the field just typed into"
            );
        }
        assert!(
            !super::tests::drawn(cx, IMPORT_ID),
            "the premise: the page is gone (searching: {searching})"
        );
        cx.simulate_path_prompt_response(|_| Some(vec![bundle_file()]));
        settle(cx);
        assert_eq!(heading(cx).as_deref(), Some("Export & import"));
        assert_eq!(
            label_of(cx, IMPORT_OUTCOME_ID).as_deref(),
            Some("Checking the file…")
        );
        assert_outcome_in_view(cx, "while the file is checked");
        assert!(focused_id(cx).is_some(), "a drawn control holds focus");
        one_inspection(&mut fake).answer(Ok(inspection("1.2.3", "1.2.3")));
        settle(cx);
        assert_eq!(
            label_of(cx, "prompt").as_deref(),
            Some("Replace this Farhelm's configuration?")
        );
        click(cx, "prompt-confirm");
        settle(cx);
        let (_, _, answer) = one_import(&mut fake);
        answer.answer(Ok(imported()));
        settle(cx);
        assert_eq!(heading(cx).as_deref(), Some("Export & import"));
        let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the import's outcome line");
        assert!(line.starts_with("Imported "), "{line}");
        assert_outcome_in_view(cx, "after the import");
        assert!(focused_id(cx).is_some(), "a drawn control holds focus");
    }
}

/// R-R6TZG and R-97RYH: the notice is all that is left of a file or destination the user chose, so a screen reader has
/// to get its words too. Specified: in each of the three cases the banner speaks the whole sentence, which says that
/// nothing was imported or exported and what to do, and offers Dismiss.
#[gpui::test]
fn the_notices_about_a_dropped_transfer_are_spoken(cx: &mut TestAppContext) {
    let cx = crate::test_support::open(cx, |_, _| {
        div()
            .children(
                [
                    (1, DroppedTransfer::ImportCovered),
                    (2, DroppedTransfer::ExportAfterClose),
                    (3, DroppedTransfer::ImportAfterClose),
                ]
                .map(|(sequence, dropped)| (sequence, Notice::TransferDropped(dropped)))
                .map(crate::main_view::banner),
            )
            .into_any_element()
    });
    let spoken = labels(cx);
    for words in [
        "Nothing was imported because something else was open or still running. Finish or close it, then import again.",
        "Nothing was exported because Settings had already closed. To try again, go to Settings → Export & import.",
        "Nothing was imported because Settings had already closed. To try again, go to Settings → Export & import.",
        "Dismiss",
    ] {
        assert!(
            spoken.iter().any(|label| label == words),
            "{words:?} is among {spoken:?}"
        );
    }
}

/// R-818J3: a save the user pressed while the panel was open can be refused after the import question has opened, and a
/// refused save shows its own page when nothing was pressed since (R-6EQWQ). The import then empties that page, so the
/// user would be left with a blank page and no result. Specified: with the panel open, press Save on a Checkouts draft
/// and choose a file before the helm answers the save; once the question is open the helm refuses the save. Confirming
/// the import ends on Export & import with its result line on screen.
#[gpui::test]
fn a_save_refused_under_the_import_question_does_not_hide_the_result(cx: &mut TestAppContext) {
    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _gear) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    open_settings(cx);
    click_section(cx, Section::Transfer);
    hold_the_open_panel(cx);
    super::tests::type_a_checkout_draft(&mut helm, cx);
    click(cx, super::tests::CHECKOUTS_SAVE);
    let saves = sent(&mut helm);
    assert_eq!(saves.len(), 1, "the premise: the save is out: {saves:?}");
    cx.simulate_path_prompt_response(|_| Some(vec![bundle_file()]));
    settle(cx);
    one_inspection(&mut fake).answer(Ok(inspection("1.2.3", "1.2.3")));
    settle(cx);
    assert!(
        label_of(cx, "prompt").is_some(),
        "the premise: the import question is open"
    );
    helm.reply(
        saves[0].id,
        503,
        Some(serde_json::json!("fixture save refused")),
    );
    settle(cx);
    assert_eq!(
        heading(cx).as_deref(),
        Some("Checkouts"),
        "the premise: the refused save shows its page under the question"
    );
    click(cx, "prompt-confirm");
    settle(cx);
    let (_, _, answer) = one_import(&mut fake);
    answer.answer(Ok(imported()));
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Export & import"));
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the import's outcome line");
    assert!(line.starts_with("Imported "), "{line}");
    assert_outcome_in_view(cx, "after the import");
}

/// R-818J3 and R-0GZCQ: the same refused save can come earlier, while the file is still being checked. The question
/// must not open over an unrelated page, and a file that cannot be read opens no question, so the reason on the page is
/// all the user gets. Specified, for a file the helm accepts and one it refuses: with the panel open, press Save on a
/// Checkouts draft and choose a file; the helm refuses the save, then answers about the file. Export & import is back,
/// with the import question over it or the reason on screen.
#[gpui::test]
fn a_save_refused_while_the_file_is_checked_does_not_hide_the_answer(cx: &mut TestAppContext) {
    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _gear) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    open_settings(cx);
    click_section(cx, Section::Transfer);
    for accepted in [true, false] {
        hold_the_open_panel(cx);
        if accepted {
            super::tests::type_a_checkout_draft(&mut helm, cx);
        } else {
            // The first round left a draft. Its reload must unlock it for the second Save.
            let read = super::tests::sent_reads(&mut helm);
            assert_eq!(read.len(), 1, "the premise: one read-back: {read:?}");
            helm.reply(read[0].0, 200, Some(serde_json::json!({ "command": null })));
            click_section(cx, Section::Checkouts);
            assert_eq!(super::tests::text(cx, Field::PostClone), "make setup");
        }
        click(cx, super::tests::CHECKOUTS_SAVE);
        let saves = sent(&mut helm);
        assert_eq!(saves.len(), 1, "the premise: the save is out: {saves:?}");
        cx.simulate_path_prompt_response(|_| Some(vec![bundle_file()]));
        settle(cx);
        helm.reply(
            saves[0].id,
            503,
            Some(serde_json::json!("fixture save refused")),
        );
        settle(cx);
        assert_eq!(
            heading(cx).as_deref(),
            Some("Checkouts"),
            "the premise: the refused save shows its page (accepted: {accepted})"
        );
        let inspected = one_inspection(&mut fake);
        if accepted {
            inspected.answer(Ok(inspection("1.2.3", "1.2.3")));
            settle(cx);
            assert_eq!(
                label_of(cx, "prompt").as_deref(),
                Some("Replace this Farhelm's configuration?")
            );
            click(cx, "prompt-cancel");
            settle(cx);
            assert_eq!(heading(cx).as_deref(), Some("Export & import"));
        } else {
            inspected.answer(Err(TransferError::Refused {
                status: 400,
                message: "not a Farhelm configuration".to_owned(),
            }));
            settle(cx);
            assert_eq!(heading(cx).as_deref(), Some("Export & import"));
            let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the refusal's line");
            assert!(line.ends_with("not a Farhelm configuration"), "{line}");
            assert_outcome_in_view(cx, "after the refusal");
        }
    }
}

/// R-818J3 and R-NR1D5: Save in the question about unsaved changes closes Settings once the save is done. A file chosen
/// meanwhile is newer than that answer, and Settings closing anyway would take the reason the file was refused with it.
/// Specified: with the panel open, answer the close question with Save and choose a file; the helm refuses the file and
/// then finishes the save. Settings is still open on Export & import with the reason.
#[gpui::test]
fn choosing_a_file_takes_back_a_close_whose_save_is_out(cx: &mut TestAppContext) {
    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _gear) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    open_settings(cx);
    click_section(cx, Section::Transfer);
    hold_the_open_panel(cx);
    let save = super::tests::start_a_closing_checkout_save(&mut helm, cx);
    cx.simulate_path_prompt_response(|_| Some(vec![bundle_file()]));
    settle(cx);
    one_inspection(&mut fake).answer(Err(TransferError::Refused {
        status: 400,
        message: "not a Farhelm configuration".to_owned(),
    }));
    settle(cx);
    super::tests::finish_a_closing_checkout_save(&mut helm, cx, save);
    assert!(any_open(cx), "Settings stays open");
    assert_eq!(heading(cx).as_deref(), Some("Export & import"));
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the refusal's line");
    assert!(line.ends_with("not a Farhelm configuration"), "{line}");
}

/// Choosing a file withdraws the close while leaving its approved writes in place. The second write starts *after*
/// the choice. Even without another click, its refusal must leave the inspection result in view until the next Close.
#[gpui::test]
fn a_file_choice_keeps_a_later_refused_save_on_its_own_page(cx: &mut TestAppContext) {
    use farhelm_helm_client::Method;
    use serde_json::json;

    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    open_settings(cx);
    click_section(cx, Section::Transfer);
    hold_the_open_panel(cx);
    super::tests::type_a_checkout_draft(&mut helm, cx);
    super::tests::fill(cx, "checkout-folder", "~/work");
    super::tests::ask_to_close_over_a_draft(cx);
    click(cx, "prompt-confirm");
    let (folder, body) =
        crate::test_support::one_command(&mut helm, Method::Put, "/api/checkout-root");
    assert_eq!(body, json!({"root": "~/work"}));

    cx.simulate_path_prompt_response(|_| Some(vec![bundle_file()]));
    settle(cx);
    one_inspection(&mut fake).answer(Err(TransferError::Refused {
        status: 400,
        message: "not a Farhelm configuration".to_owned(),
    }));
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Export & import"));
    let focus = focused_id(cx);
    helm.reply(folder, 204, None);
    settle(cx);
    let requests = sent(&mut helm);
    let [read, command] = requests.as_slice() else {
        panic!("expected the folder read-back and the approved command write: {requests:?}");
    };
    assert_eq!(
        (read.method, read.path.as_str()),
        (Method::Get, "/api/checkout-root")
    );
    assert_eq!(
        (command.method, command.path.as_str()),
        (Method::Put, "/api/checkout-post-clone")
    );
    assert_eq!(command.body, Some(json!({"command": "make setup"})));
    helm.reply(read.id, 200, Some(json!({"root": "~/work"})));
    refuse_closing_command(&mut helm, cx, command.id);
    assert_eq!(focused_id(cx), focus);
    assert_eq!(heading(cx).as_deref(), Some("Export & import"));
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the refusal's line");
    assert!(line.ends_with("not a Farhelm configuration"), "{line}");
    assert_eq!(checkouts_row(cx).as_deref(), Some(CHECKOUTS_FAILED));
    click(cx, "settings-close");
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    assert_eq!(
        label_of(cx, "checkout-post-clone-error").as_deref(),
        Some("command refused")
    );
}

/// R-818J3: Close pressed while a save is out waits for it and asks about drafts later. If a file is chosen after that
/// press, the choice is newer, and a close that went on anyway would put its question over the import question.
/// Specified: with the panel open, a draft on Add custom agent and a switch's save out, press Close, then choose a
/// file. Once the save and the inspection have both answered, the import question is the one open, and cancelling it
/// leaves Settings open with nothing else asked.
#[gpui::test]
fn choosing_a_file_takes_back_a_close_that_is_still_waiting(cx: &mut TestAppContext) {
    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _gear) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    open_settings(cx);
    click_section(cx, Section::Transfer);
    hold_the_open_panel(cx);
    click_section(cx, Section::AddCustomAgent);
    super::tests::fill(cx, "custom-agent-name", "Fixture Agent");
    click_section(cx, Section::Sessions);
    click(cx, Choice::SkipSessionConfirmations.id());
    let (save, _) = super::tests::one_save(&mut helm);
    click(cx, "settings-close");
    assert!(
        any_open(cx) && label_of(cx, "prompt").is_none(),
        "the premise: the close waits for the save"
    );
    cx.simulate_path_prompt_response(|_| Some(vec![bundle_file()]));
    settle(cx);
    helm.reply(save, 204, None);
    settle(cx);
    one_inspection(&mut fake).answer(Ok(inspection("1.2.3", "1.2.3")));
    settle(cx);
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Replace this Farhelm's configuration?")
    );
    click(cx, "prompt-cancel");
    settle(cx);
    assert!(any_open(cx), "Settings stays open");
    assert!(label_of(cx, "prompt").is_none(), "and asks nothing else");
}

/// R-818J3 and R-0GZCQ: a file the helm cannot read opens no question, so the line in its card is all the user
/// gets. Specified: in a window of the smallest size, with the panel open, move to Sessions and choose a file: the
/// page is back, and when the helm refuses the file the line that says why is on screen. No close was waiting
/// for this failure, so it must not stop a later one.
#[gpui::test]
fn a_chosen_file_the_helm_refuses_says_so_in_view(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    hold_the_open_panel(cx);
    click_section(cx, Section::Sessions);
    cx.simulate_path_prompt_response(|_| Some(vec![bundle_file()]));
    settle(cx);
    one_inspection(&mut fake).answer(Err(TransferError::Refused {
        status: 400,
        message: "not a Farhelm configuration".to_owned(),
    }));
    settle(cx);
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the refusal's line");
    assert!(line.ends_with("not a Farhelm configuration"), "{line}");
    assert_outcome_in_view(cx, "after the refusal");
    keys(cx, "escape");
    assert!(!any_open(cx));
}

/// R-818J3, R-2805S and R-97RYH: choosing a file must not put a second question over one the user still has to answer,
/// nor lose the choice without a word. The answer can close Settings, and a line on the page with it, so a notice says
/// so. Specified: with the panel open and a draft typed on Add custom agent, Close asks about the draft; choosing a
/// file then sends nothing, leaves that question alone and posts one notice, and the notice is still up after Discard
/// has closed Settings. Pressing Import configuration… again, which is what the notice asks for, takes it down.
#[gpui::test]
fn a_file_chosen_under_the_close_question_imports_nothing_and_says_so(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    hold_the_open_panel(cx);
    click_section(cx, Section::AddCustomAgent);
    super::tests::fill(cx, "custom-agent-name", "Fixture Agent");
    super::tests::ask_to_close_over_a_draft(cx);
    cx.simulate_path_prompt_response(|_| Some(vec![bundle_file()]));
    settle(cx);
    assert!(fake.take().is_empty(), "nothing is sent");
    assert_eq!(
        label_of(cx, "prompt").as_deref(),
        Some("Save changes before closing?"),
        "the question is still the one that was open"
    );
    assert_import_dropped(cx);
    click(cx, "prompt-alternative-0");
    settle(cx);
    assert!(!any_open(cx), "Discard closes Settings");
    assert!(fake.take().is_empty(), "nothing is sent later either");
    assert_import_dropped(cx);
    open_settings(cx);
    click_section(cx, Section::Transfer);
    hold_the_open_panel(cx);
    assert_eq!(cx.update(|_, cx| crate::notices::posted(cx)), []);
}

/// R-818J3: a dialog opened from an approval card covers Settings without belonging to it, so asking whether Settings
/// has a question of its own would miss it. Specified: with the panel open, open a dialog and mark it as opened from an
/// approval card; choosing a file sends nothing, leaves that dialog open and posts the notice.
#[gpui::test]
fn a_file_chosen_under_an_approval_cards_dialog_imports_nothing(cx: &mut TestAppContext) {
    use crate::test_support::{is_open, open_dialog};
    let (mut fake, cx) = open_transfer(cx);
    hold_the_open_panel(cx);
    let button = cx.update(|_, cx| cx.focus_handle().tab_stop(true));
    let (dialog, _, _) = open_dialog(cx, vec![("card-dialog-button", button.clone())], &button);
    cx.update(|window, cx| crate::layers::opened_from_approval_card(dialog, window, cx));
    cx.simulate_path_prompt_response(|_| Some(vec![bundle_file()]));
    settle(cx);
    assert!(fake.take().is_empty(), "nothing is sent");
    assert!(is_open(cx, dialog), "the card's dialog is left alone");
    assert!(label_of(cx, "prompt").is_none(), "no import question");
    assert_import_dropped(cx);
}

// ---- A panel that outlives its page ---------------------------------------------------------------------------------

/// One of the two system panels this page opens.
#[derive(Clone, Copy, Debug)]
enum Panel {
    Save,
    Open,
}

impl Panel {
    /// Show Export & import in the open Settings, press this panel's button and leave the panel up.
    fn ask(self, cx: &mut VisualTestContext) {
        click_section(cx, Section::Transfer);
        match self {
            Panel::Save => {
                super::tests::into_view(cx, EXPORT_ID);
                click(cx, EXPORT_ID);
                settle(cx);
                assert!(cx.did_prompt_for_new_path(), "the Save panel is open");
            }
            Panel::Open => hold_the_open_panel(cx),
        }
    }

    /// Answer the oldest of these panels still up: with a path, or with a cancel for `None`.
    fn answer(self, cx: &mut VisualTestContext, path: Option<PathBuf>) {
        match self {
            Panel::Save => cx.simulate_new_path_selection(|_| path),
            Panel::Open => cx.simulate_path_prompt_response(|_| path.map(|path| vec![path])),
        }
        settle(cx);
    }

    /// The notice a choice in this panel leaves once its page has gone.
    fn dropped(self) -> Notice {
        Notice::TransferDropped(match self {
            Panel::Save => DroppedTransfer::ExportAfterClose,
            Panel::Open => DroppedTransfer::ImportAfterClose,
        })
    }
}

/// R-5YFKT and R-97RYH: the system can leave a panel up after Settings has closed, and a file the user then chooses
/// must not vanish without a word. Someone who thinks the export was written may wipe the old machine. A cancel asked
/// for nothing, so a notice about it would only be noise. Specified, for each of the two panels: with the panel up,
/// Escape closes Settings. A cancel then sends and posts nothing; a path sends nothing and posts the one notice for
/// that panel.
#[gpui::test]
fn a_choice_made_after_settings_closed_does_nothing_and_says_so(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    for panel in [Panel::Save, Panel::Open] {
        for (path, notices) in [(None, vec![]), (Some(bundle_file()), vec![panel.dropped()])] {
            if !any_open(cx) {
                open_settings(cx);
            }
            panel.ask(cx);
            keys(cx, "escape");
            assert!(!any_open(cx), "the premise: Settings closed ({panel:?})");
            panel.answer(cx, path.clone());
            assert!(fake.take().is_empty(), "nothing is sent ({panel:?})");
            assert_eq!(
                cx.update(|_, cx| crate::notices::posted(cx)),
                notices,
                "{panel:?} answered with {path:?}"
            );
        }
        cx.update(|_, cx| crate::notices::withdraw(panel.dropped(), cx));
    }
}

/// R-5YFKT and R-YBFYG: a reset of the UI session closes Settings and retires every wait that belongs to the session,
/// while the panel stays on screen. A choice made there must still be answered. Specified, for each of the two panels:
/// with the panel up, the connection breaks, which closes Settings; a path chosen after that sends nothing and posts
/// the notice for that panel.
#[gpui::test]
fn a_choice_made_after_a_reset_does_nothing_and_says_so(cx: &mut TestAppContext) {
    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _gear) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    for panel in [Panel::Save, Panel::Open] {
        open_settings(cx);
        panel.ask(cx);
        helm.break_channel();
        settle(cx);
        assert!(
            !any_open(cx),
            "the premise: the reset closed Settings ({panel:?})"
        );
        panel.answer(cx, Some(bundle_file()));
        assert!(fake.take().is_empty(), "nothing is sent ({panel:?})");
        assert!(
            cx.update(|_, cx| crate::notices::posted(cx))
                .contains(&panel.dropped()),
            "{panel:?}"
        );
        helm.connect(vec![super::tests::preferences_state(
            &Preferences::default(),
        )]);
        settle(cx);
    }
}

/// R-5YFKT: an old panel belongs to the Settings that opened it, so its answer must neither start a transfer in a new
/// opening nor touch a panel that opening has up. Specified, for each of the two panels: with the panel up, Settings
/// closes and opens again, and a path chosen in the old panel sends nothing, posts that panel's notice and says nothing
/// on the new page. The same button pressed on the new page then takes the notice down and opens a panel of its own,
/// whose answer is used.
#[gpui::test]
fn an_old_panels_answer_leaves_a_new_opening_of_settings_alone(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    for panel in [Panel::Save, Panel::Open] {
        if !any_open(cx) {
            open_settings(cx);
        }
        panel.ask(cx);
        keys(cx, "escape");
        assert!(!any_open(cx), "the premise: Settings closed ({panel:?})");
        open_settings(cx);
        click_section(cx, Section::Transfer);
        panel.answer(cx, Some(bundle_file()));
        assert!(fake.take().is_empty(), "nothing is sent ({panel:?})");
        assert_eq!(
            cx.update(|_, cx| crate::notices::posted(cx)),
            [panel.dropped()]
        );
        assert_eq!(
            label_of(cx, IMPORT_OUTCOME_ID),
            None,
            "the new page is untouched"
        );
        assert_eq!(
            label_of(cx, EXPORT_OUTCOME_ID),
            None,
            "no export result either"
        );

        panel.ask(cx);
        assert_eq!(
            cx.update(|_, cx| crate::notices::posted(cx)),
            [],
            "trying again takes the notice down"
        );
        panel.answer(cx, Some(bundle_file()));
        let started = fake.take();
        assert!(
            matches!(
                (panel, started.as_slice()),
                (Panel::Save, [FakeTransfer::ExportConfig { .. }])
                    | (Panel::Open, [FakeTransfer::InspectConfigImport { .. }])
            ),
            "the new page's own panel is answered as usual: {started:?}"
        );
        // Dropped without an answer, so the transfer ends and Settings may close.
        drop(started);
        settle(cx);
        keys(cx, "escape");
    }
}

/// R-5YFKT: an old panel can also be answered while the new page's own panel is up. Its notice is right then, but must
/// not stay up saying that nothing was exported beside an export that went ahead. Specified, for each of the two
/// panels: Settings closes with the panel up and opens again, the same button opens a second panel, and a path chosen
/// in the old one posts the notice; a path chosen in the new one takes it down and starts the transfer.
#[gpui::test]
fn a_transfer_that_goes_ahead_takes_down_an_old_panels_notice(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    for panel in [Panel::Save, Panel::Open] {
        if !any_open(cx) {
            open_settings(cx);
        }
        panel.ask(cx);
        keys(cx, "escape");
        assert!(!any_open(cx), "the premise: Settings closed ({panel:?})");
        open_settings(cx);
        panel.ask(cx);
        panel.answer(cx, Some(bundle_file()));
        assert!(fake.take().is_empty(), "nothing is sent ({panel:?})");
        assert_eq!(
            cx.update(|_, cx| crate::notices::posted(cx)),
            [panel.dropped()],
            "the premise: the old panel was the one answered"
        );

        panel.answer(cx, Some(bundle_file()));
        let started = fake.take();
        assert_eq!(started.len(), 1, "the new page's transfer: {started:?}");
        assert_eq!(cx.update(|_, cx| crate::notices::posted(cx)), []);
        // Dropped without an answer, so the transfer ends and Settings may close.
        drop(started);
        settle(cx);
        keys(cx, "escape");
    }
}

/// R-YBFYG: the system can also report that a panel failed once its page has gone. The user asked for a file, so that
/// is said, unlike a panel that went away without any answer, which counts as a cancel. Specified: with no page left, a
/// panel error posts the notice, and a dropped answer posts nothing. `answered` is called directly because the test
/// platform can only answer a panel with a path or a cancel.
#[gpui::test]
fn a_panel_error_after_the_page_has_gone_says_so(cx: &mut TestAppContext) {
    let (_fake, cx) = open_transfer(cx);
    let gone = gpui::WeakEntity::new_invalid();
    let dropped = DroppedTransfer::ExportAfterClose;
    for (answer, notices) in [
        (Err(()), vec![]),
        (
            Ok(Err("no panel service")),
            vec![Notice::TransferDropped(dropped)],
        ),
    ] {
        cx.update(|_, cx| {
            assert!(super::transfer::answered(answer, &gone, dropped, cx).is_none());
            assert_eq!(crate::notices::posted(cx), notices);
        });
    }
}

// ---- What refuses an import and what it holds -----------------------------------------------------------------------

/// R-818J3 and R-0762X: an import replaces every remote SSH host, so it must not race a launch, and a launch must not
/// start while it runs. Specified: while a launch is held in the operation store, Import configuration… opens no panel
/// and says a session is starting; once the launch is gone the import goes ahead, and while its request is out the
/// store reports host-registry work in flight, which is what refuses the launcher's Launch.
#[gpui::test]
fn an_import_is_refused_during_a_launch_and_refuses_launches_while_it_runs(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_transfer(cx);
    let launch = OpKey::new_launch();
    let hold = launch.clone();
    cx.update(|_, cx| {
        session::current_operations(cx)
            .expect("a UI session")
            .update(cx, |operations, cx| {
                operations.hold(&hold, Work::Launch, cx)
            })
            .expect("the launch is held");
    });
    let asked = answer_panels(cx, Some(bundle_file()));
    click(cx, IMPORT_ID);
    settle(cx);
    assert!(
        asked.borrow().is_empty(),
        "no panel opens while a launch is out"
    );
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the refusal's line");
    assert!(line.contains("a session is starting"), "{line}");

    cx.update(|_, cx| {
        session::current_operations(cx)
            .expect("a UI session")
            .update(cx, |operations, cx| operations.release(&launch, cx));
    });
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    click(cx, "prompt-confirm");
    settle(cx);
    let (_, _, answer) = one_import(&mut fake);
    assert!(
        cx.update(|_, cx| crate::hosts::host_change_in_flight(cx)),
        "the launcher sees host-registry work while the import is out"
    );
    answer.answer(Ok(imported()));
    settle(cx);
    assert!(!cx.update(|_, cx| crate::hosts::host_change_in_flight(cx)));
}

/// R-5YFKT and R-YBFYG: after an import, a page Settings had already loaded would otherwise keep showing, and saving,
/// the configuration that was just replaced. Specified: Checkouts, read before the import, reads its routes again when
/// shown after a successful import, and a draft left on Add custom agent is gone, so Close no longer asks about it.
#[gpui::test]
fn a_successful_import_makes_other_sections_read_again(cx: &mut TestAppContext) {
    let (fake, served) = FakeTransfers::new();
    let mut fake = fake;
    let (mut helm, cx, _gear) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    open_settings(cx);
    click_section(cx, Section::Checkouts);
    let reads: Vec<String> = sent(&mut helm).into_iter().map(|read| read.path).collect();
    assert_eq!(
        reads.len(),
        3,
        "the premise: Checkouts read its routes: {reads:?}"
    );
    click_section(cx, Section::AddCustomAgent);
    super::tests::fill(cx, "custom-agent-name", "Fixture Agent");
    click_section(cx, Section::Transfer);

    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    click(cx, "prompt-confirm");
    settle(cx);
    let (_, _, answer) = one_import(&mut fake);
    answer.answer(Ok(imported()));
    settle(cx);
    assert!(
        label_of(cx, "prompt").is_none(),
        "the premise: the import succeeded"
    );

    click_section(cx, Section::Checkouts);
    let again: Vec<String> = sent(&mut helm).into_iter().map(|read| read.path).collect();
    assert_eq!(again, reads, "Checkouts reads the imported configuration");
    click(cx, "settings-footer-close");
    settle(cx);
    assert!(!any_open(cx), "no draft is left to ask about");
}

/// R-6EQWQ: an import reads Checkouts again, so a mark left by an earlier refused save would lead to a page without any
/// error, and hold the next close there. Specified: with Checkouts marked for a folder refused after Export & import was
/// opened, a successful import takes the mark away, and Close closes Settings.
#[gpui::test]
fn a_successful_import_takes_an_unseen_refusals_mark_away(cx: &mut TestAppContext) {
    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _gear) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    let unset = serde_json::Value::Null;
    show_checkouts(&mut helm, cx, unset.clone(), unset, true);
    refuse_after(&mut helm, cx, Field::Folder, |cx| {
        click_section(cx, Section::Transfer);
    });
    assert_eq!(checkouts_row(cx).as_deref(), Some(CHECKOUTS_FAILED));

    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    let answer = confirm(&mut fake, cx);
    answer.answer(Ok(imported()));
    settle(cx);
    assert_eq!(checkouts_row(cx).as_deref(), Some("Checkouts"));
    click(cx, "settings-footer-close");
    settle(cx);
    assert!(!any_open(cx), "nothing holds the close");
}

/// R-YBFYG and R-1PRZX: a refused immediate choice keeps its failure line until its next save, and after an import that
/// line would stand beside an imported value it says nothing about, as if the import had failed there. Specified: with
/// Skip session confirmations, the idle timeout, Appearance and the link choice each refused once and showing their
/// failure lines, a successful import and the helm's push of the imported preferences leave each page showing the
/// imported value and no failure line.
#[gpui::test]
fn a_successful_import_takes_earlier_choice_failures_away(cx: &mut TestAppContext) {
    let skip = Choice::SkipSessionConfirmations.id();
    let choices = [
        (
            Section::Sessions,
            None,
            skip,
            Choice::SkipSessionConfirmations.error_id(),
        ),
        (
            Section::Hosts,
            Some(super::choices::IDLE_ID),
            "settings-idle-auto-suspend-option-120",
            "settings-idle-error".to_owned(),
        ),
        (
            Section::Appearance,
            None,
            "settings-appearance-Light",
            super::appearance::ERROR_ID.to_owned(),
        ),
        (
            Section::Terminal,
            None,
            BOTH,
            super::terminal::ERROR_ID.to_owned(),
        ),
    ];
    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _gear) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    open_settings(cx);
    for (section, menu, choice, error) in &choices {
        click_section(cx, section.clone());
        sent(&mut helm);
        if let Some(menu) = *menu {
            into_view(cx, menu);
            click(cx, menu);
        }
        click(cx, choice);
        let (save, _) = one_save(&mut helm);
        helm.reply(save, 503, Some(serde_json::json!("fixture save refused")));
        settle(cx);
        assert!(drawn(cx, error), "the premise: {error} is shown");
    }

    click_section(cx, Section::Transfer);
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    let answer = confirm(&mut fake, cx);
    let stored = Preferences {
        skip_session_confirmations: Some(true),
        idle_auto_suspend_minutes: Some(47),
        appearance: Some("dark".into()),
        terminal_link_click: Some("program".into()),
        ..Preferences::default()
    };
    push(&mut helm, &stored, cx);
    answer.answer(Ok(imported()));
    settle(cx);
    assert!(label_of(cx, "prompt").is_none(), "the import succeeded");

    for (section, _, _, error) in &choices {
        click_section(cx, section.clone());
        assert!(!drawn(cx, error), "{error} is gone");
        match section {
            Section::Sessions => assert_eq!(switch_on(cx, skip), Some(true)),
            Section::Hosts => assert_eq!(idle_value(cx), "47 minutes"),
            Section::Appearance => assert_eq!(appearance_chosen(cx), Some("Dark")),
            _ => assert_eq!(link_chosen(cx), Some(PROGRAM)),
        }
    }
}

// ---- Search and the Sessions help ------------------------------------------------------------------------------------

/// R-JTDBW and R-2KR14: someone moving to a new laptop searches for what they want to do, not for the page's name.
/// Specified: searching "migrate" lists the page's four controls (both opt-ins, Export configuration… and
/// Import configuration…) and nothing else, in the order the page draws them; Enter opens Export & import with focus on
/// the first of them; and searching "migrate replaces" lists only the import button, whose help says what an import replaces.
#[gpui::test]
fn search_finds_export_and_import_by_what_it_is_for(cx: &mut TestAppContext) {
    let (_fake, cx) = open_transfer(cx);
    click_section(cx, Section::Sessions);
    search(cx, "migrate");
    let results = |cx: &mut VisualTestContext| -> Vec<String> {
        frame(cx)
            .into_iter()
            .filter_map(|node| node.element_id.map(|id| id.to_string()))
            .filter(|id| id.starts_with("settings-result-"))
            .collect()
    };
    assert_eq!(
        results(cx),
        [CREDENTIALS_ID, TUNNELS_ID, EXPORT_ID, IMPORT_ID]
            .map(|id| format!("settings-result-transfer-{id}"))
    );
    keys(cx, "enter");
    settle(cx);
    assert_eq!(
        label_of(cx, "settings-heading").as_deref(),
        Some("Export & import")
    );
    assert_eq!(focused_id(cx).as_deref(), Some(CREDENTIALS_ID));
    search(cx, "migrate replaces");
    assert_eq!(
        results(cx),
        [format!("settings-result-transfer-{IMPORT_ID}")]
    );
}

/// A user searching for the access the export grants should reach the opt-in directly without changing it.
#[gpui::test]
fn search_finds_the_tunnel_checkbox_by_label_and_help(cx: &mut TestAppContext) {
    let (_fake, cx) = open_transfer(cx);
    click_section(cx, Section::Sessions);
    search(cx, "outbound tunnels local services");
    keys(cx, "enter");
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some(TUNNELS_ID));
    assert_eq!(super::tests::switch_on(cx, TUNNELS_ID), Some(false));
}

/// R-5YFKT and R-2KR14: an opt-in locked by an export can't take the focus a search result gives it. Sent there anyway,
/// the move would wait, and pull focus to the box when the export ended, long after the search. Specified: choosing the
/// tunnel opt-in from search while an export is out shows Export & import with the box in view and leaves focus in the
/// search field, also once the export has ended.
#[gpui::test]
fn searching_for_a_locked_opt_in_shows_it_without_moving_focus_later(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    answer_panels(cx, Some(bundle_file()));
    click(cx, EXPORT_ID);
    settle(cx);
    let FakeTransfer::ExportConfig { answer, .. } = fake.take().remove(0) else {
        panic!("expected an export");
    };
    click_section(cx, Section::Sessions);
    search(cx, "outbound tunnels local services");
    let field = focused_id(cx).expect("the search field holds focus");
    keys(cx, "enter");
    settle(cx);
    assert_eq!(heading(cx).as_deref(), Some("Export & import"));
    assert!(shows_whole(cx, TUNNELS_ID, DIALOG_BODY));
    assert_eq!(focused_id(cx).as_deref(), Some(field.as_str()));
    answer.answer(Ok(()));
    settle(cx);
    assert!(
        label_of(cx, EXPORT_OUTCOME_ID).is_some(),
        "the export has ended"
    );
    assert_eq!(focused_id(cx).as_deref(), Some(field.as_str()));
}

/// R-0CP42 and R-HXPNJ: Skip session confirmations never skips the configuration import question, and its help must
/// say so, or someone who turned it on could expect an import to replace everything without asking. The Mac's Cmd+W
/// after a closed tab (R-X3S14) is named too, or its question would look like the switch not working. Its exception for
/// open terminal tabs has to be as wide as the behavior (R-PAD9D, R-CR7XB): every Delete or Replace of a session with
/// open tabs asks, and help that named Delete alone, or said "a single session", would tell someone that the others
/// close their terminals unasked. Name an unreliable last status (R-CR7XB), or the help would claim that a
/// session still waiting for its first status asks too. Specified: in both states the switch's help names config
/// imports and says that deleting or replacing a session with open terminal tabs still asks, without limiting that to a
/// single session. An unreliable last status, losing a draft or recovery copy and Cmd+W after a tab closes also
/// need a warning here so users know when to expect a question. The help must cover both active and
/// unknown goals because either can start new work on Restart.
/// Closing consecutive tabs deliberately must be distinct from pressing the shortcut after a shell exits
/// (R-0CP42). Searching the import words finds the switch.
#[gpui::test]
fn the_skip_confirmations_help_names_configuration_import(cx: &mut TestAppContext) {
    for on in [false, true] {
        let help = Choice::SkipSessionConfirmations.help(on);
        assert!(
            help.contains("Restart still asks")
                && help.contains("goal is active")
                && help.contains("can't tell"),
            "help with the switch {on}: {help}"
        );
        assert!(
            help.contains("config imports"),
            "help with the switch {on}: {help}"
        );
        assert!(
            help.contains("⌘W still asks before deleting the session right after a tab closes")
                && help.contains("When a shell exits on its own and reveals another shell tab, Farhelm asks once")
                && help.contains("next input is ⌘W on a Mac or Ctrl+Shift+W on Linux")
                && help.contains("close several tabs in a row with the shortcut or close button without being asked"),
            "help with the switch {on}: {help}"
        );
        assert!(
            help.contains(
                "Deleting or replacing a session with open terminal tabs or a session whose last known status is \
                 no longer reliable still asks to confirm. So does deleting any sandbox or container session. \
                 Replace still asks if you'd lose an unsent draft or the only copy of a failed or unconfirmed message."
            ),
            "help with the switch {on}: {help}"
        );
        assert!(
            !help.contains("a single session"),
            "help with the switch {on}: {help}"
        );
    }
    let (_fake, cx) = open_transfer(cx);
    search(cx, "config imports");
    let result = format!(
        "settings-result-sessions-{}",
        Choice::SkipSessionConfirmations.id()
    );
    assert!(
        frame(cx)
            .into_iter()
            .any(|node| node.element_id.as_deref() == Some(result.as_str())),
        "searching the help's words finds the switch"
    );
}

// ---- After the helm answers an import --------------------------------------------------------------------------------

/// Confirm the open import question and return the import's answer, checking that exactly one import was sent.
fn confirm(fake: &mut FakeTransfers, cx: &mut VisualTestContext) -> FakeAnswer<ConfigImportResult> {
    click(cx, "prompt-confirm");
    settle(cx);
    let (_, _, answer) = one_import(fake);
    answer
}

/// Keep the receiving machine's opt-out throughout the import. A push turning updates on would itself clear
/// the failure and hide a missed reset in the import completion.
fn open_transfer_with_updates_off(
    cx: &mut TestAppContext,
) -> (FakeHelm, FakeTransfers, &mut VisualTestContext) {
    let (fake, served) = FakeTransfers::new();
    let off = Preferences {
        auto_update_remote_hosts: Some(false),
        ..Preferences::default()
    };
    let (mut helm, cx, _gear) = open_rail_serving(cx, &off, Vec::new(), Some(served));
    open_settings(cx);
    click_section(cx, Section::Transfer);
    super::tests::sent_reads(&mut helm);
    (helm, fake, cx)
}

/// The test rail omits the attention list. Read the flag that controls both its error and Try again,
/// checking that the stored choice still lets the error show.
fn always_update_failed(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| {
        assert!(!status::auto_updates_on(cx));
        status::auto_update_failed(cx)
    })
}

/// Try again uses the same save as Always update without starting any host Updates. Refuse that write
/// so the import starts with a real failure and no host work in flight.
fn fail_always_update(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    assert!(!always_update_failed(cx));
    cx.update(|_, cx| status::retry_auto_update(cx));
    settle(cx);
    let (save, body) = one_save(helm);
    assert_eq!(
        body,
        serde_json::json!({ "auto_update_remote_hosts": true })
    );
    helm.reply(save, 503, Some(serde_json::json!("fixture save refused")));
    settle(cx);
    assert!(always_update_failed(cx), "the save failed before import");
}

/// R-Q69SB. Even a successful replacement can leave automatic updates off. Success, a server error and a
/// lost answer all retire the earlier Try again. A later failed save must be able to show its own error.
#[gpui::test]
fn an_import_that_may_have_replaced_configuration_clears_the_always_update_failure(
    cx: &mut TestAppContext,
) {
    let (mut helm, mut fake, cx) = open_transfer_with_updates_off(cx);
    for result in [
        Ok(imported()),
        Err(TransferError::Refused {
            status: 500,
            message: "the hosts could not be reconnected".into(),
        }),
        Err(TransferError::Lost("the connection closed".into())),
    ] {
        fail_always_update(&mut helm, cx);
        import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
        let answer = confirm(&mut fake, cx);
        assert!(always_update_failed(cx), "still waiting for {result:?}");
        answer.answer(result);
        settle(cx);
        assert_eq!(import_work(cx), None);
        assert!(!always_update_failed(cx));
        super::tests::sent_reads(&mut helm);
    }
}

/// R-Q69SB. Neither a 409 nor a request that never left can supersede the old choice. Keep Try again
/// through both attempts on the same import question, without retrying the preference save.
#[gpui::test]
fn a_refusal_before_any_change_keeps_the_always_update_failure(cx: &mut TestAppContext) {
    let (mut helm, mut fake, cx) = open_transfer_with_updates_off(cx);
    fail_always_update(&mut helm, cx);
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    for error in [
        TransferError::Refused {
            status: 409,
            message: "a host is being set up".into(),
        },
        TransferError::NotSent("the request could not be built".into()),
    ] {
        let answer = confirm(&mut fake, cx);
        assert!(always_update_failed(cx), "still waiting for {error:?}");
        answer.answer(Err(error));
        settle(cx);
        assert_eq!(import_work(cx), None);
        assert!(always_update_failed(cx));
        super::tests::sent_reads(&mut helm);
    }
}

/// R-Q69SB. The failure belongs to the UI session. The import must still clear it when neither Settings
/// nor its Export & import page is there to receive the answer.
#[gpui::test]
fn an_import_clears_the_always_update_failure_after_settings_is_gone(cx: &mut TestAppContext) {
    let (mut helm, mut fake, cx) = open_transfer_with_updates_off(cx);
    fail_always_update(&mut helm, cx);
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    let answer = confirm(&mut fake, cx);

    // Ordinary dismissal waits for the answer. Tear down just the layer and its question here.
    // Resetting the UI session would itself forget the failure and drop the import's waiter.
    let (dialog, page) = cx.update(|window, cx| {
        let dialog =
            crate::layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
        let settings = dialog.read(cx);
        let page = settings
            .transfer
            .as_ref()
            .expect("Export & import")
            .downgrade();
        crate::layers::close(settings.layer.expect("Settings layer"), window, cx);
        (dialog.downgrade(), page)
    });
    settle(cx);
    assert!(dialog.upgrade().is_none(), "Settings is gone");
    assert!(page.upgrade().is_none(), "Export & import is gone");
    assert_eq!(import_work(cx), Some(Work::ImportConfig));
    assert!(always_update_failed(cx));
    answer.answer(Ok(imported()));
    settle(cx);
    assert_eq!(import_work(cx), None);
    assert!(!always_update_failed(cx));
    super::tests::sent_reads(&mut helm);
}

/// R-5YFKT and R-YBFYG: when the helm's answer leaves it unknown whether the configuration was replaced (a 500 after it
/// may have committed, a connection lost mid-import), saying "Not imported" could be false, and an open question would
/// invite a second replacement of whatever the first one left. Specified: for a 500 and for a lost connection, the
/// question closes, the import's key is released, the line in its card says the configuration may have been
/// replaced and carries the helm's (or the helm client's) words and never "Not imported", and Settings drops the draft
/// it would otherwise ask about, since its page reads what the helm now holds.
#[gpui::test]
fn an_import_that_may_have_replaced_the_configuration_says_so_and_closes_the_question(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_transfer(cx);
    click_section(cx, Section::AddCustomAgent);
    super::tests::fill(cx, "custom-agent-name", "Fixture Agent");
    click_section(cx, Section::Transfer);
    let failures = [
        (
            TransferError::Refused {
                status: 500,
                // Ends with a full stop, as the helm's sentences do: the line must not double it.
                message: "the hosts could not be reconnected.".to_owned(),
            },
            "the hosts could not be reconnected. Review your current settings",
        ),
        (
            TransferError::Lost("the connection closed".to_owned()),
            "the connection closed",
        ),
    ];
    for (index, (error, words)) in failures.into_iter().enumerate() {
        import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
        if index == 0 {
            assert!(
                label_of(cx, "settings-import-unsaved-line").is_some(),
                "the premise: the question names the draft the import would drop"
            );
        }
        confirm(&mut fake, cx).answer(Err(error));
        settle(cx);
        assert!(
            label_of(cx, "prompt").is_none(),
            "{words}: the question closes"
        );
        assert_eq!(import_work(cx), None, "{words}: the key is released");
        let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the page records the outcome");
        assert!(
            line.starts_with("The import may have replaced this Farhelm's configuration: "),
            "{line}"
        );
        assert!(line.contains(words), "{line}");
        assert!(!line.contains(".."), "{line}");
        assert!(!line.contains("Not imported"), "{line}");
    }
    click(cx, "settings-footer-close");
    settle(cx);
    assert!(!any_open(cx), "the draft was dropped with its page");
}

/// R-D49ES and R-YBFYG: a refusal the helm gives before it changes anything must leave Settings as it was, drafts
/// included, and must still be on record if the user cancels the question. Specified: after a 409 refusal, the page's
/// line carries the same "Not imported" reason as the question. Cancel leaves it in view at minimum size, and the
/// draft on Add custom agent survives, so Close still asks about it.
#[gpui::test]
fn a_refusal_before_any_change_keeps_drafts_and_records_the_reason(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    click_section(cx, Section::AddCustomAgent);
    super::tests::fill(cx, "custom-agent-name", "Fixture Agent");
    click_section(cx, Section::Transfer);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    into_view(cx, IMPORT_ID);
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    confirm(&mut fake, cx).answer(Err(TransferError::Refused {
        status: 409,
        message: "a host is being set up".to_owned(),
    }));
    settle(cx);
    click(cx, "prompt-cancel");
    settle(cx);
    assert!(label_of(cx, "prompt").is_none(), "the premise: cancelled");
    assert_outcome_in_view(cx, "after cancelling the refused import");
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the reason stays on the page");
    assert!(
        line.starts_with("Not imported: a host is being set up"),
        "{line}"
    );
    click(cx, "settings-footer-close");
    settle(cx);
    assert!(any_open(cx), "the draft survived, so Close asks about it");
}

/// R-818J3: the question may stay open for a while, and a launch or a Settings save started meanwhile must still keep
/// the import from racing it. Specified: with the question open, a launch held in the operation store makes the
/// confirming answer send nothing and say a session is starting, in the question and on the page; and with a
/// preference save in flight, Import configuration… opens no panel and says Settings is still saving.
#[gpui::test]
fn an_import_is_refused_at_the_answer_and_at_the_press_while_other_work_is_out(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_transfer(cx);
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    let launch = OpKey::new_launch();
    let held = launch.clone();
    let hold = move |key: OpKey, work: Work, cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            session::current_operations(cx)
                .expect("a UI session")
                .update(cx, |operations, cx| operations.hold(&key, work, cx))
                .expect("the work is held");
        });
    };
    hold(held, Work::Launch, cx);
    click(cx, "prompt-confirm");
    settle(cx);
    assert!(fake.take().is_empty(), "nothing is sent");
    let reason = label_of(cx, "settings-import-refusal").expect("the question's reason");
    assert!(reason.starts_with("Not imported: "), "{reason}");
    assert!(reason.contains("a session is starting"), "{reason}");
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the page's line");
    assert!(line.starts_with("Not imported: "), "{line}");
    assert!(line.contains("a session is starting"), "{line}");
    click(cx, "prompt-cancel");
    settle(cx);
    cx.update(|_, cx| {
        session::current_operations(cx)
            .expect("a UI session")
            .update(cx, |operations, cx| operations.release(&launch, cx));
    });

    hold(OpKey::preferences(), Work::Save, cx);
    let asked = answer_panels(cx, Some(bundle_file()));
    click(cx, IMPORT_ID);
    settle(cx);
    assert!(
        asked.borrow().is_empty(),
        "no panel opens while a save is out"
    );
    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the refusal's line");
    assert!(line.contains("Settings is still saving"), "{line}");
}

/// R-4PAGG: a stray Enter on the question must keep the configuration, since an import cannot be undone. Specified:
/// Enter with the question just opened closes it and sends no import.
#[gpui::test]
fn enter_on_the_import_question_keeps_the_configuration(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    keys(cx, "enter");
    settle(cx);
    assert!(label_of(cx, "prompt").is_none(), "Enter answered Cancel");
    assert!(fake.take().is_empty(), "no import was sent");
    assert_eq!(import_work(cx), None);
}

/// R-D49ES and R-818J3: a blocker the user has to clear elsewhere (a sandbox or container to delete, a recipe's builds,
/// this machine's own host to take over) cannot be dealt with while the question is open, so the question must not
/// offer an answer that can only be refused; a blocker that clears by itself keeps the answer, which the helm checks
/// again. Specified: with an environment-host blocker, and with the one about this machine's own host, the blocker's
/// line says what to do, the group says to cancel and take care of it first, and the confirming answer sends nothing;
/// with only a Busy blocker the answer sends the import.
#[gpui::test]
fn a_blocker_the_user_must_clear_withholds_the_confirming_answer(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    for (blocker, line) in [
        (
            ConfigImportBlocker::EnvironmentHost {
                name: "sandbox-1".to_owned(),
            },
            "Delete the sandbox or container sandbox-1 first.",
        ),
        (
            ConfigImportBlocker::LocalHostUnidentified,
            "Your local host isn't connected to this Farhelm. Wait for it to connect, or open Hosts to see what it needs \
             (for example, Take over).",
        ),
    ] {
        let mut blocked = inspection("1.2.3", "1.2.3");
        blocked.blockers = vec![blocker];
        import_and_inspect(&mut fake, cx, blocked);
        let group = labels(cx);
        for words in [
            line,
            "Cancel, take care of this first, then choose Import configuration… again.",
        ] {
            assert!(
                group.iter().any(|label| label == words),
                "{words:?} is among {group:?}"
            );
        }
        click(cx, "prompt-confirm");
        settle(cx);
        assert!(fake.take().is_empty(), "the withheld answer sends nothing");
        click(cx, "prompt-cancel");
        settle(cx);
    }

    let mut several = inspection("1.2.3", "1.2.3");
    several.blockers = vec![
        ConfigImportBlocker::EnvironmentHost {
            name: "sandbox-1".to_owned(),
        },
        ConfigImportBlocker::LocalHostUnidentified,
    ];
    import_and_inspect(&mut fake, cx, several);
    let words = "Cancel, take care of these first, then choose Import configuration… again.";
    assert!(
        labels(cx).iter().any(|label| label == words),
        "several blockers are \"these\""
    );
    click(cx, "prompt-cancel");
    settle(cx);

    let mut busy = inspection("1.2.3", "1.2.3");
    busy.blockers = vec![ConfigImportBlocker::Busy {
        what: "a host being set up".to_owned(),
    }];
    import_and_inspect(&mut fake, cx, busy);
    let _answer = confirm(&mut fake, cx);
}

/// R-0762X: the hold on the import's key must end with the request, not with the page, or a Settings page dropped while
/// an import is out would leave the launcher refusing every launch until the UI session reset. Specified: with an
/// import out, dropping the Export & import page leaves the key held as an import until the helm answers, and the
/// answer releases it.
#[gpui::test]
fn the_import_key_is_released_when_the_request_ends_even_without_the_page(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    import_and_inspect(&mut fake, cx, inspection("1.2.3", "1.2.3"));
    let answer = confirm(&mut fake, cx);
    let page = cx.update(|_, cx| {
        let dialog =
            crate::layers::last_opened::<super::SettingsDialog>(cx).expect("Settings is open");
        dialog.update(cx, |dialog, _| dialog.transfer.take())
    });
    let page = page.expect("the page was made").downgrade();
    settle(cx);
    assert!(page.upgrade().is_none(), "the premise: the page is gone");
    assert_eq!(import_work(cx), Some(Work::ImportConfig), "still out");
    answer.answer(Ok(imported()));
    settle(cx);
    assert_eq!(import_work(cx), None, "the answer released the key");
}

// ---- Inspection, close and the checkbox ------------------------------------------------------------------------------

/// Opening the picker commits to nothing. Keep the last refusal through a cancel, then replace it with progress
/// when the next check starts. Cancelling the resulting question must not uncover an old refusal under the progress.
#[gpui::test]
fn cancelling_the_file_picker_keeps_the_import_result(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    hold_the_open_panel(cx);
    Panel::Open.answer(cx, Some(bundle_file()));
    one_inspection(&mut fake).answer(Err(TransferError::Refused {
        status: 422,
        message: "invalid bundle".into(),
    }));
    settle(cx);
    let refusal = label_of(cx, IMPORT_OUTCOME_ID).expect("the first inspection failed");
    assert!(refusal.ends_with("invalid bundle"), "{refusal}");

    hold_the_open_panel(cx);
    assert_eq!(label_of(cx, IMPORT_OUTCOME_ID).as_ref(), Some(&refusal));
    Panel::Open.answer(cx, None);
    assert!(fake.take().is_empty());
    assert_eq!(label_of(cx, IMPORT_OUTCOME_ID), Some(refusal));

    hold_the_open_panel(cx);
    Panel::Open.answer(cx, Some(bundle_file()));
    assert_eq!(
        label_of(cx, IMPORT_OUTCOME_ID).as_deref(),
        Some("Checking the file…")
    );
    one_inspection(&mut fake).answer(Ok(inspection("1", "1")));
    settle(cx);
    assert!(drawn(cx, "settings-import-file"));
    click(cx, "prompt-cancel");
    assert!(!drawn(cx, "prompt"));
    assert!(!drawn(cx, IMPORT_OUTCOME_ID));
    click(cx, "settings-close");
    assert!(
        !any_open(cx),
        "the successful check released the close hold"
    );
}

/// Deliver the same failures to a close waiting on the transfer alone or alongside a preference save.
fn refuse_transfer(panel: Panel, request: FakeTransfer, cx: &mut VisualTestContext) {
    match (panel, request) {
        (Panel::Save, FakeTransfer::ExportConfig { answer, .. }) => fail_export(answer, cx),
        (Panel::Open, FakeTransfer::InspectConfigImport { answer, .. }) => {
            answer.answer(Err(TransferError::Refused {
                status: 422,
                message: "invalid bundle".into(),
            }));
            settle(cx);
        }
        (_, other) => panic!("unexpected transfer for {panel:?}: {other:?}"),
    }
}

/// A failure stops the close waiting for it and reveals the right card from another page. The final frame alone
/// can't tell whether Settings resumed the close too early and the independent unseen-export guard caught it.
/// Use real text because the warning's wrapping determines which card fits (R-VE9DD).
#[test]
fn a_waiting_close_receives_the_transfer_failure_before_paint() {
    for (panel, button) in [
        (Panel::Save, Control::Export),
        (Panel::Open, Control::Import),
    ] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let (mut fake, cx) = open_transfer(cx);
            // Leave too little room to show both cards so revealing the wrong button can clip the failure.
            click(cx, CREDENTIALS_ID);
            assert_eq!(switch_on(cx, CREDENTIALS_ID), Some(true));
            panel.ask(cx);
            panel.answer(cx, Some(bundle_file()));
            let mut requests = fake.take();
            assert_eq!(requests.len(), 1, "{requests:?}");
            let request = requests.remove(0);
            cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
            settle(cx);
            click_section(cx, Section::Sessions);
            keys(cx, "escape");
            assert_away(cx, false);

            // GPUI delivers to subscribers in registration order. Observe the same two events just after Settings
            // handles each, before a frame can consume the scroll request or count the failure as seen.
            let received = Rc::new(RefCell::new(Vec::new()));
            let record = received.clone();
            let subscription = cx.update(|_, cx| {
                let dialog =
                    crate::layers::last_opened::<SettingsDialog>(cx).expect("Settings is open");
                let dialog = dialog.read(cx);
                let page = dialog.transfer.clone().unwrap();
                assert!(dialog.close_waiting.is_some() && page.read(cx).holds_close());
                assert!(!dialog.unseen_export_failure);
                cx.subscribe(&page, move |page, event: &LineEvent, cx| {
                    let dialog = crate::layers::last_opened::<SettingsDialog>(cx)
                        .expect("Settings stayed open");
                    let dialog = dialog.read(cx);
                    assert_eq!(dialog.unseen_export_failure, button == Control::Export);
                    match event {
                        LineEvent::Settled { refused } => {
                            assert_eq!(*refused, Some(button));
                            assert!(!page.read(cx).holds_close());
                            assert!(dialog.close_waiting.is_none());
                            assert_eq!(dialog.shown, Section::Transfer);
                            assert!(dialog.close_scroll.is_some());
                            record.borrow_mut().push("settled");
                        }
                        _ => {
                            assert!(matches!(
                                (button, event),
                                (Control::Export, LineEvent::ExportChanged { failed: true })
                                    | (Control::Import, LineEvent::ImportChanged)
                            ));
                            assert!(
                                page.read(cx).holds_close(),
                                "an operations notification must still wait"
                            );
                            assert!(dialog.close_waiting.is_some());
                            assert_eq!(dialog.shown, Section::Sessions);
                            record.borrow_mut().push("line");
                        }
                    }
                })
            });
            refuse_transfer(panel, request, cx);
            drop(subscription);
            assert_eq!(*received.borrow(), ["line", "settled"]);
            match panel {
                Panel::Save => close_after_failure(cx),
                Panel::Open => {
                    assert_eq!(heading(cx).as_deref(), Some("Export & import"));
                    assert!(!drawn(cx, "prompt"));
                    let line = label_of(cx, IMPORT_OUTCOME_ID).expect("inspection refusal");
                    assert!(line.ends_with("invalid bundle"), "{line}");
                    assert_outcome_in_view(cx, "after the waiting close");
                    click(cx, "settings-close");
                    assert!(
                        !any_open(cx),
                        "the refusal applied to the earlier close only"
                    );
                }
            }
        });
    }
}

/// Another save can keep the first close pending after the transfer fails. A new Close must still
/// wait for that save, but reading the failure and asking again retires the earlier refusal.
#[gpui::test]
fn a_second_close_waits_only_for_the_remaining_save(cx: &mut TestAppContext) {
    for panel in [Panel::Open, Panel::Save] {
        let (mut fake, served) = FakeTransfers::new();
        let (mut helm, cx, _) =
            open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
        open_settings(cx);
        panel.ask(cx);
        panel.answer(cx, Some(bundle_file()));
        let mut requests = fake.take();
        assert_eq!(requests.len(), 1, "{requests:?}");
        click_section(cx, Section::Sessions);
        click(cx, Choice::ColorTerminalFrames.id());
        let (save, _) = one_save(&mut helm);
        keys(cx, "escape");
        cx.update(|_, cx| {
            let dialog =
                crate::layers::last_opened::<SettingsDialog>(cx).expect("Settings is open");
            assert!(
                dialog.read(cx).close_waiting.is_some(),
                "Escape started the first close"
            );
        });
        refuse_transfer(panel, requests.remove(0), cx);
        assert_away(cx, false);
        click_section(cx, Section::Transfer);
        match panel {
            Panel::Save => assert_export_shown(cx),
            Panel::Open => assert!(
                label_of(cx, IMPORT_OUTCOME_ID)
                    .unwrap()
                    .ends_with("invalid bundle")
            ),
        }
        click(cx, "settings-close");
        assert!(any_open(cx), "the switch save is still running");
        push(
            &mut helm,
            &Preferences {
                color_terminal_frames: Some(true),
                ..Preferences::default()
            },
            cx,
        );
        helm.reply(save, 204, None);
        settle(cx);
        assert!(
            !any_open(cx),
            "the finished {panel:?} failure belonged to the first close"
        );
    }
}

/// Search after Escape withdraws the waiting close even if the export succeeds. A failure must leave that search
/// alone too, but must still stop the next close until the user sees the line.
#[gpui::test]
fn input_takes_back_a_close_waiting_for_export(cx: &mut TestAppContext) {
    for failed in [false, true] {
        let (mut fake, cx) = open_transfer(cx);
        hold_save_panel(cx);
        let answer = start_export(&mut fake, cx);
        keys(cx, "escape");
        cx.update(|_, cx| {
            let dialog =
                crate::layers::last_opened::<SettingsDialog>(cx).expect("Settings is open");
            assert!(dialog.read(cx).close_waiting.is_some());
        });
        move_on(cx, true);
        if failed {
            fail_export(answer, cx);
        } else {
            answer.answer(Ok(()));
            settle(cx);
        }
        assert_away(cx, true);
        if failed {
            assert_marked(cx);
        }
        click(cx, "settings-close");
        if failed {
            close_after_failure(cx);
        } else {
            assert!(!any_open(cx));
        }
    }
}

/// R-NR1D5 and R-4EZSC: a close asked while the helm inspects the file must wait for it, and the question must then
/// not open over a closing Settings (R-51X61). Specified: with an inspection out, Escape leaves Settings open; once the
/// inspection answers, Settings closes and no question opens.
#[gpui::test]
fn a_close_waits_for_an_inspection_and_then_asks_nothing(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    answer_panels(cx, Some(bundle_file()));
    click(cx, IMPORT_ID);
    settle(cx);
    let FakeTransfer::InspectConfigImport { answer, .. } = fake.take().remove(0) else {
        panic!("expected an inspection");
    };
    keys(cx, "escape");
    assert!(any_open(cx), "Settings waits for the inspection");
    answer.answer(Ok(inspection("1.2.3", "1.2.3")));
    settle(cx);
    assert!(!any_open(cx), "Settings closed and no question opened");
}

/// R-5YFKT and R-07RYQ: an inspection the helm refuses must say so with the helm's words, and the file's name, which
/// the user's file system holds, must reach the line and the question only escaped. Specified: a 422 refusal of a file
/// whose name holds a right-to-left override leaves a "Could not read" line naming the file escaped with the helm's
/// reason; a successful inspection of that file opens a question whose summary names it escaped.
#[gpui::test]
fn the_inspected_files_name_is_escaped_and_a_refused_inspection_says_why(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    let file = PathBuf::from("/fixture/moving/conf\u{202e}zg.rat.tar.gz");
    for answer in [
        Err(TransferError::Refused {
            status: 422,
            message: "this is not a Farhelm configuration file".to_owned(),
        }),
        Ok(inspection("1.2.3", "1.2.3")),
    ] {
        answer_panels(cx, Some(file.clone()));
        click(cx, IMPORT_ID);
        settle(cx);
        let FakeTransfer::InspectConfigImport { answer: reply, .. } = fake.take().remove(0) else {
            panic!("expected an inspection");
        };
        let refused = answer.is_err();
        reply.answer(answer);
        settle(cx);
        let drawn = labels(cx);
        assert!(
            drawn.iter().all(|label| !label.contains('\u{202e}')),
            "no raw override: {drawn:?}"
        );
        if refused {
            let line = label_of(cx, IMPORT_OUTCOME_ID).expect("the inspection's line");
            assert!(
                line.starts_with("Could not read conf<U+202E>zg.rat.tar.gz"),
                "{line}"
            );
            assert!(
                line.contains("this is not a Farhelm configuration file"),
                "{line}"
            );
        } else {
            let summary =
                label_of(cx, "settings-import-file").expect("the question names the file");
            assert!(summary.contains("conf<U+202E>zg.rat.tar.gz"), "{summary}");
        }
    }
}

/// Consent to carry SSH access for one move must expire when Settings closes, even if no export took place.
#[gpui::test]
fn the_tunnel_checkbox_starts_unchecked_each_time_settings_opens(cx: &mut TestAppContext) {
    let (_fake, cx) = open_transfer(cx);
    click(cx, TUNNELS_ID);
    assert_eq!(super::tests::switch_on(cx, TUNNELS_ID), Some(true));
    keys(cx, "escape");
    settle(cx);
    assert!(!any_open(cx), "Settings closed");
    open_settings(cx);
    click_section(cx, Section::Transfer);
    assert_eq!(super::tests::switch_on(cx, TUNNELS_ID), Some(false));
}

/// R-5YFKT: the credentials opt-in must be given afresh for each opening of Settings, so a box checked for one move is
/// not still checked months later. Specified: the checkbox checked, Settings closed and opened again at Export &
/// import shows it unchecked.
#[gpui::test]
fn the_credentials_checkbox_starts_unchecked_each_time_settings_opens(cx: &mut TestAppContext) {
    let (_fake, cx) = open_transfer(cx);
    assert_eq!(super::tests::switch_on(cx, CREDENTIALS_ID), Some(false));
    click(cx, CREDENTIALS_ID);
    assert_eq!(super::tests::switch_on(cx, CREDENTIALS_ID), Some(true));
    keys(cx, "escape");
    settle(cx);
    assert!(!any_open(cx), "the premise: Settings closed");
    open_settings(cx);
    click_section(cx, Section::Transfer);
    assert_eq!(super::tests::switch_on(cx, CREDENTIALS_ID), Some(false));
}

// ---- Export failures that can outlive the user's next action ---------------------------------------------------------

/// Leave the native panel open. Close waits for a running export, so this is how the export can fail under the
/// unsaved-changes question in the first place.
pub(super) fn hold_save_panel(cx: &mut VisualTestContext) {
    Panel::Save.ask(cx);
}

/// Let the panel start the export, but leave the result in the test's hands so the user can move on first.
fn start_export(fake: &mut FakeTransfers, cx: &mut VisualTestContext) -> FakeAnswer<()> {
    assert!(cx.did_prompt_for_new_path(), "the Save panel is still open");
    Panel::Save.answer(cx, Some(bundle_file()));
    let mut started = fake.take();
    assert_eq!(started.len(), 1, "{started:?}");
    let FakeTransfer::ExportConfig { answer, .. } = started.remove(0) else {
        panic!("expected an export");
    };
    answer
}

/// Fail a request that got as far as saving the file. Look for this reason when checking what a close revealed.
fn fail_export(answer: FakeAnswer<()>, cx: &mut VisualTestContext) {
    answer.answer(Err(TransferError::NotSaved("disk full".into())));
    settle(cx);
}

/// The accessible name includes the search match count during search. The failure must be announced either way.
pub(super) fn assert_marked(cx: &mut VisualTestContext) {
    let row = label_of(cx, super::tests::section_button(Section::Transfer)).expect("transfer row");
    assert!(row.ends_with("export failed)"), "{row}");
}

/// Settle the export while the person is deciding what to do with drafts. Verify the mark before pressing any answer
/// so that an ordinary close cannot pass for a close that overlooked the failure.
pub(super) fn fail_under_question(fake: &mut FakeTransfers, cx: &mut VisualTestContext) {
    let question = "Save changes before closing?";
    assert!(super::tests::painted(cx).contains(question));
    fail_export(start_export(fake, cx), cx);
    assert!(super::tests::painted(cx).contains(question));
    assert_marked(cx);
}

/// A stopped close has to leave the person where they can read the reason, with no further demand for attention.
pub(super) fn assert_export_shown(cx: &mut VisualTestContext) {
    assert_eq!(heading(cx).as_deref(), Some("Export & import"));
    assert!(!drawn(cx, "prompt"));
    let line = label_of(cx, EXPORT_OUTCOME_ID).expect("the export's failure");
    assert!(
        line.starts_with("Not exported") && line.ends_with("disk full"),
        "{line}"
    );
    assert!(shows_whole(cx, EXPORT_OUTCOME_ID, DIALOG_BODY));
    assert_eq!(
        label_of(cx, super::tests::section_button(Section::Transfer)).as_deref(),
        Some("Export & import")
    );
}

/// Once the failure is on screen the next close must work, without asking again about discarded or saved drafts.
fn close_after_failure(cx: &mut VisualTestContext) {
    assert_export_shown(cx);
    click(cx, "settings-footer-close");
    assert!(!any_open(cx));
}

/// The two outcomes can coexist. Check the card bounds as well as the visible area, since a shared line below both
/// cards can scroll into view and still leave someone looking under Export with no indication of what happened.
/// Use real text layout so the credentials warning takes as many lines as it would in the app.
#[test]
fn each_card_shows_its_own_progress_and_result() {
    for minimum in [false, true] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let (mut fake, cx) = open_transfer(cx);
            click(cx, CREDENTIALS_ID);
            assert_eq!(switch_on(cx, CREDENTIALS_ID), Some(true));
            if minimum {
                cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
                settle(cx);
            }
            hold_save_panel(cx);
            let answer = start_export(&mut fake, cx);
            assert_eq!(
                label_of(cx, EXPORT_OUTCOME_ID).as_deref(),
                Some("Exporting…")
            );
            let check_card = |cx: &mut VisualTestContext, card, button, outcome| {
                assert!(shows_whole(cx, outcome, card), "{outcome} outside {card}");
                assert!(bounds(cx, button).bottom() <= bounds(cx, outcome).top());
                assert!(shows_whole(cx, outcome, DIALOG_BODY), "{outcome} clipped");
            };
            check_card(cx, EXPORT_CARD_ID, EXPORT_ID, EXPORT_OUTCOME_ID);
            let focus = focused_id(cx);
            fail_export(answer, cx);
            assert_eq!(focused_id(cx), focus);
            check_card(cx, EXPORT_CARD_ID, EXPORT_ID, EXPORT_OUTCOME_ID);
            assert_export_shown(cx);
            let failure = label_of(cx, EXPORT_OUTCOME_ID);

            hold_the_open_panel(cx);
            Panel::Open.answer(cx, Some(bundle_file()));
            assert_eq!(
                label_of(cx, IMPORT_OUTCOME_ID).as_deref(),
                Some("Checking the file…")
            );
            check_card(cx, IMPORT_CARD_ID, IMPORT_ID, IMPORT_OUTCOME_ID);
            one_inspection(&mut fake).answer(Ok(inspection("1", "1")));
            settle(cx);
            let answer = confirm(&mut fake, cx);
            assert_eq!(
                label_of(cx, IMPORT_OUTCOME_ID).as_deref(),
                Some("Importing…")
            );
            check_card(cx, IMPORT_CARD_ID, IMPORT_ID, IMPORT_OUTCOME_ID);
            answer.answer(Ok(imported()));
            settle(cx);
            assert!(
                label_of(cx, IMPORT_OUTCOME_ID)
                    .unwrap()
                    .starts_with("Imported ")
            );
            check_card(cx, IMPORT_CARD_ID, IMPORT_ID, IMPORT_OUTCOME_ID);
            assert_eq!(label_of(cx, EXPORT_OUTCOME_ID), failure);
        });
    }
}

/// An export finishing off screen must leave the current page or search and its focus alone. Both Escape from a
/// different page and Close from search must take the user to the error before letting Settings close.
#[gpui::test]
fn an_export_failure_away_from_the_page_waits_for_close(cx: &mut TestAppContext) {
    for searching in [false, true] {
        let (mut fake, cx) = open_transfer(cx);
        hold_save_panel(cx);
        let answer = start_export(&mut fake, cx);
        move_on(cx, searching);
        let focus = focused_id(cx);
        fail_export(answer, cx);
        assert_eq!(focused_id(cx), focus);
        assert_away(cx, searching);
        assert_marked(cx);
        if searching {
            click(cx, "settings-close");
        } else {
            keys(cx, "escape");
        }
        close_after_failure(cx);
    }
}

/// Keep Export & import in the filtered list so the test can check the mark without clearing the search.
fn move_on(cx: &mut VisualTestContext, searching: bool) {
    if searching {
        search(cx, "migrate");
    } else {
        click_section(cx, Section::Sessions);
    }
    assert_away(cx, searching);
}

/// The page has gone, including when search still has it selected underneath.
fn assert_away(cx: &mut VisualTestContext, searching: bool) {
    assert!(!drawn(cx, EXPORT_ID));
    if searching {
        assert!(drawn(cx, "settings-search-heading"));
        assert!(crate::test_support::focus_in(cx, "settings-search-field"));
    } else {
        assert_eq!(heading(cx).as_deref(), Some("Sessions"));
    }
}

/// Two drafts on different pages keep Export & import behind the question. Otherwise Close takes the user to the
/// one page with a draft, and the test never exercises the distinction between a covered and a hidden page.
fn ask_over_transfer(
    cx: &mut TestAppContext,
    minimum: bool,
) -> (FakeTransfers, &mut VisualTestContext) {
    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    open_settings(cx);
    super::tests::type_a_checkout_draft(&mut helm, cx);
    click_section(cx, Section::AddCustomAgent);
    super::tests::fill(cx, "custom-agent-name", "Fixture Agent");
    click_section(cx, Section::Transfer);
    // The credentials warning can push the error below the fold even at the default size. Include it only when
    // testing clipping, so the question alone covers the error in the other case.
    if minimum {
        click(cx, CREDENTIALS_ID);
    }
    assert_eq!(switch_on(cx, CREDENTIALS_ID), Some(minimum));
    hold_save_panel(cx);
    if minimum {
        cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
        settle(cx);
        super::tests::wheel(cx, 10000.);
    } else {
        // Leave space for the result before Close puts the question over the page and prevents further scrolling.
        let room = bounds(cx, DIALOG_BODY).center().y - bounds(cx, EXPORT_ID).bottom();
        if room < px(0.) {
            super::tests::wheel(cx, f32::from(room));
        }
    }
    super::tests::ask_to_close_over_a_draft(cx);
    assert_eq!(heading(cx).as_deref(), Some("Export & import"));
    fail_under_question(&mut fake, cx);
    (fake, cx)
}

/// A failure entirely inside the viewport still hasn't been seen while the question is up. Keep editing uncovers
/// it without the user having to scroll, which should clear the mark.
#[gpui::test]
fn the_unsaved_changes_question_keeps_a_visible_export_failure_marked(cx: &mut TestAppContext) {
    let (_fake, cx) = ask_over_transfer(cx, false);
    assert!(
        shows_whole(cx, EXPORT_OUTCOME_ID, DIALOG_BODY),
        "the question must cover an otherwise readable failure {:?} in {:?}",
        bounds(cx, EXPORT_OUTCOME_ID),
        bounds(cx, DIALOG_BODY)
    );
    assert_marked(cx);
    click(cx, "prompt-cancel");
    assert_export_shown(cx);
}

/// Keep editing uncovers the page, but does not bring a failure below the fold into view. The mark lasts until
/// scrolling reveals the line, whether by hand or by choosing the marked row.
#[test]
fn keep_editing_leaves_a_clipped_export_failure_unseen() {
    for by_row in [false, true] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let (_fake, cx) = ask_over_transfer(cx, true);
            click(cx, "prompt-cancel");
            assert!(!drawn(cx, "prompt"));
            assert!(bounds(cx, EXPORT_OUTCOME_ID).bottom() > bounds(cx, DIALOG_BODY).bottom());
            assert_marked(cx);
            if by_row {
                click_section(cx, Section::Transfer);
            } else {
                into_view(cx, EXPORT_OUTCOME_ID);
            }
            assert_export_shown(cx);
        });
    }
}

/// Pressing Export again starts nothing until a destination is chosen. Cancelling the panel must leave the clipped
/// failure marked and still stop Close, or the user would never learn that the first export failed (R-5YFKT).
#[test]
fn cancelling_a_new_export_keeps_an_unseen_failure() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut fake, cx) = ask_over_transfer(cx, true);
        click(cx, "prompt-cancel");
        assert_marked(cx);
        // Press the button directly, since choosing the marked section would scroll to the failure. Scroll only far
        // enough to show the button: the line sits just below it, and a coarser step can bring both into view.
        let short = bounds(cx, DIALOG_BODY).bottom() - bounds(cx, EXPORT_ID).bottom();
        if short < px(0.) {
            super::tests::wheel(cx, f32::from(short));
        }
        assert!(shows_whole(cx, EXPORT_ID, DIALOG_BODY));
        assert!(bounds(cx, EXPORT_OUTCOME_ID).bottom() > bounds(cx, DIALOG_BODY).bottom());
        assert_marked(cx);
        click(cx, EXPORT_ID);
        settle(cx);
        assert!(cx.did_prompt_for_new_path(), "the Save panel is open");
        assert!(bounds(cx, EXPORT_OUTCOME_ID).bottom() > bounds(cx, DIALOG_BODY).bottom());
        assert_marked(cx);
        Panel::Save.answer(cx, None);
        assert!(fake.take().is_empty(), "the cancelled panel sent nothing");
        assert!(bounds(cx, EXPORT_OUTCOME_ID).bottom() > bounds(cx, DIALOG_BODY).bottom());
        assert_marked(cx);
        // The drafts behind the question are still there, so an unguarded Close would ask about them again.
        click(cx, "settings-footer-close");
        assert_export_shown(cx);
    });
}

/// An approval card does not change the top layer. Its overlap alone must keep a failure unseen and stop Close.
/// Answering the card then uncovers the same line and releases the close guard.
#[gpui::test]
fn an_approval_card_keeps_an_export_failure_unseen(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_transfer(cx);
    hold_save_panel(cx);
    let answer = start_export(&mut fake, cx);
    let at = bounds(cx, EXPORT_OUTCOME_ID).origin;
    let card = crate::layers_tests::install_card(cx, Rc::new(move |_| Some(at)));
    assert!(bounds(cx, "card").intersects(&bounds(cx, EXPORT_OUTCOME_ID)));
    fail_export(answer, cx);
    for closing in [false, true] {
        if closing {
            click(cx, "settings-close");
        }
        assert_eq!(heading(cx).as_deref(), Some("Export & import"));
        assert!(shows_whole(cx, EXPORT_OUTCOME_ID, DIALOG_BODY));
        assert!(bounds(cx, "card").intersects(&bounds(cx, EXPORT_OUTCOME_ID)));
        assert_marked(cx);
    }
    click(cx, "card-allow");
    assert_eq!(card.answers.get(), 1);
    card.shown.set(false);
    crate::test_support::redraw(cx);
    close_after_failure(cx);
}

/// Leave an unseen failure above the viewport. Search goes straight to Import, bypassing the marked section
/// row's explicit reveal. Scrolling past the error by hand could count as seeing it.
fn import_below_failure(
    cx: &mut TestAppContext,
    repeats: usize,
) -> (FakeTransfers, &mut VisualTestContext) {
    let (mut fake, cx) = open_transfer(cx);
    click(cx, CREDENTIALS_ID);
    hold_save_panel(cx);
    let answer = start_export(&mut fake, cx);
    click_section(cx, Section::Sessions);
    cx.simulate_resize(crate::bootstrap::MIN_WINDOW_SIZE);
    settle(cx);
    answer.answer(Err(TransferError::NotSaved(
        "no space left on the destination drive ".repeat(repeats),
    )));
    settle(cx);
    assert_marked(cx);
    search(cx, "migrate replaces");
    keys(cx, "enter");
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some(IMPORT_ID));
    assert!(bounds(cx, EXPORT_OUTCOME_ID).top() < bounds(cx, DIALOG_BODY).top());
    assert_marked(cx);
    (fake, cx)
}

/// Measure at minimum size and keep the width (and therefore line wrapping) fixed. The dialog has a 5% margin
/// above and below. Leave eight pixels beyond the outcome so the button cannot fit alongside it.
fn window_for_outcome(
    cx: &mut VisualTestContext,
    outcome: &'static str,
) -> gpui::Size<gpui::Pixels> {
    let minimum = crate::bootstrap::MIN_WINDOW_SIZE;
    let line = bounds(cx, outcome);
    let page = bounds(cx, DIALOG_BODY);
    let extra = line.size.height + px(8.) - page.size.height;
    assert!(
        extra > px(0.),
        "{outcome} {line:?} must fill the smallest page {page:?}"
    );
    size(minimum.width, minimum.height + extra * (1. / 0.9))
}

/// The regression needs a result that fits alone. A shorter one could pass even if only the button was revealed,
/// and a taller one would only need its top in view.
fn assert_fits_alone(cx: &mut VisualTestContext, button: &'static str, outcome: &'static str) {
    let line = bounds(cx, outcome);
    let page = bounds(cx, DIALOG_BODY);
    let button = bounds(cx, button);
    assert!(
        line.size.height <= page.size.height && line.bottom() - button.top() > page.size.height,
        "outcome {line:?} must fit in {page:?} only without button {button:?}"
    );
}

/// If Close reveals only the button above the error, it can leave the last lines clipped on every press.
/// An error that fits by itself must be fully readable after one Close, and the second must close Settings.
#[test]
fn close_reveals_an_export_failure_that_fits_without_its_button() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (_fake, cx) = import_below_failure(cx, 36);
        let window = window_for_outcome(cx, EXPORT_OUTCOME_ID);
        cx.simulate_resize(window);
        settle(cx);
        assert_fits_alone(cx, EXPORT_ID, EXPORT_OUTCOME_ID);
        assert!(bounds(cx, EXPORT_OUTCOME_ID).top() < bounds(cx, DIALOG_BODY).top());
        assert_marked(cx);
        click(cx, "settings-close");
        assert!(
            shows_whole(cx, EXPORT_OUTCOME_ID, DIALOG_BODY),
            "Close left {:?} clipped by {:?}",
            bounds(cx, EXPORT_OUTCOME_ID),
            bounds(cx, DIALOG_BODY)
        );
        assert_eq!(
            label_of(cx, super::tests::section_button(Section::Transfer)).as_deref(),
            Some("Export & import")
        );
        click(cx, "settings-close");
        assert!(!any_open(cx));
    });
}

/// At minimum size the top of the result must be visible. Measure it there, then try again in a fresh window
/// sized to fit the whole result. Resizing after the reply could hide what the reply itself did to the scroll.
fn check_long_outcome(
    button: &'static str,
    outcome: &'static str,
    transfer: impl Fn(&mut FakeTransfers, &mut VisualTestContext),
) {
    let mut window = crate::bootstrap::MIN_WINDOW_SIZE;
    for measuring in [true, false] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let (mut fake, cx) = open_transfer(cx);
            cx.simulate_resize(window);
            settle(cx);
            into_view(cx, button);
            transfer(&mut fake, cx);
            if measuring {
                let line = bounds(cx, outcome);
                let page = bounds(cx, DIALOG_BODY);
                assert!(
                    line.top() >= page.top() && line.top() < page.bottom(),
                    "top of {outcome} {line:?} outside {page:?}"
                );
                window = window_for_outcome(cx, outcome);
            } else {
                assert_fits_alone(cx, button, outcome);
                assert!(
                    shows_whole(cx, outcome, DIALOG_BODY),
                    "{outcome} {:?} clipped by {:?}",
                    bounds(cx, outcome),
                    bounds(cx, DIALOG_BODY)
                );
            }
        });
    }
}

/// An export can succeed and still leave the user guessing where it went if the last part of the path is
/// clipped. Show the whole destination even when the button above it must scroll away.
#[test]
fn a_long_export_path_is_revealed_without_its_button() {
    check_long_outcome(EXPORT_ID, EXPORT_OUTCOME_ID, |fake, cx| {
        let destination = format!(
            "/fixture/{}config.tar.gz",
            "saved configuration files/".repeat(46)
        );
        answer_panels(cx, Some(PathBuf::from(&destination)));
        click(cx, EXPORT_ID);
        settle(cx);
        let FakeTransfer::ExportConfig { answer, .. } = fake.take().remove(0) else {
            panic!("expected an export");
        };
        answer.answer(Ok(()));
        settle(cx);
        let line = label_of(cx, EXPORT_OUTCOME_ID).expect("the export's result");
        assert!(
            line.starts_with("Exported to ") && line.contains(&destination),
            "{line}"
        );
    });
}

/// A refusal scrolls the page under the import question. After Cancel the user should be able to read the
/// entire reason without scrolling, even when the Import button and reason cannot fit together.
#[test]
fn a_long_import_refusal_is_visible_after_cancel() {
    check_long_outcome(IMPORT_ID, IMPORT_OUTCOME_ID, |fake, cx| {
        import_and_inspect(fake, cx, inspection("1", "1"));
        let reason = "no space left on the destination drive ".repeat(36);
        confirm(fake, cx).answer(Err(TransferError::Refused {
            status: 409,
            message: reason.clone(),
        }));
        settle(cx);
        let refusal = label_of(cx, "settings-import-refusal").expect("the question stays open");
        assert!(refusal.contains(reason.trim_end()), "{refusal}");
        click(cx, "prompt-cancel");
        settle(cx);
        assert!(!drawn(cx, "prompt"));
        assert_eq!(label_of(cx, IMPORT_OUTCOME_ID), Some(refusal));
    });
}

/// An import resets other pages and reveals its own result. A long export failure can stay unseen the whole time.
/// Go straight to Import through search, since scrolling past the error would count as seeing it.
#[test]
fn an_import_leaves_an_unseen_export_failure_marked() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut fake, cx) = import_below_failure(cx, 60);
        import_and_inspect(&mut fake, cx, inspection("1", "1"));
        assert_marked(cx);
        confirm(&mut fake, cx).answer(Ok(imported()));
        settle(cx);
        assert!(
            label_of(cx, IMPORT_OUTCOME_ID)
                .unwrap()
                .starts_with("Imported ")
        );
        assert_marked(cx);
        click(cx, "settings-close");
        let error = bounds(cx, EXPORT_OUTCOME_ID);
        let page = bounds(cx, DIALOG_BODY);
        assert!(error.size.height > page.size.height);
        assert!(error.top() >= page.top() && error.top() < page.bottom());
        assert!(
            label_of(cx, EXPORT_OUTCOME_ID)
                .unwrap()
                .contains("no space left")
        );
        assert_eq!(
            label_of(cx, super::tests::section_button(Section::Transfer)).as_deref(),
            Some("Export & import")
        );
    });
}

/// A closing Save with the export failure already behind its question. Leave the checkout write out so the tests can
/// control whether the user has moved on by the time it answers.
fn saving_after_failure(
    cx: &mut TestAppContext,
) -> (
    farhelm_helm_client::fake::FakeHelm,
    &mut VisualTestContext,
    u64,
) {
    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    open_settings(cx);
    hold_save_panel(cx);
    super::tests::type_a_checkout_draft(&mut helm, cx);
    super::tests::ask_to_close_over_a_draft(cx);
    fail_under_question(&mut fake, cx);
    click(cx, "prompt-confirm");
    let (save, body) = crate::test_support::one_command(
        &mut helm,
        farhelm_helm_client::Method::Put,
        "/api/checkout-post-clone",
    );
    assert_eq!(body, serde_json::json!({"command": "make setup"}));
    (helm, cx, save)
}

/// The user's decision to save stands. The export failure has to stop even a repeated Close during Save, when its
/// page is already drawn and the result might otherwise count as seen before the save finishes.
#[gpui::test]
fn a_closing_save_shows_the_export_failure_after_saving(cx: &mut TestAppContext) {
    for close_again in [false, true] {
        let (mut helm, cx, save) = saving_after_failure(cx);
        if close_again {
            click_section(cx, Section::Transfer);
            assert!(shows_whole(cx, EXPORT_OUTCOME_ID, DIALOG_BODY));
            assert_marked(cx);
            click(cx, "settings-close");
            assert_marked(cx);
        }
        super::tests::finish_a_closing_checkout_save(&mut helm, cx, save);
        close_after_failure(cx);
    }
}

/// A later Close reveals the export error without the completion pulling the user out of their section or search.
/// Settings must explain the failure even when the search leaves the marked row out altogether.
#[gpui::test]
fn a_closing_save_leaves_an_export_failure_for_later_after_moving_on(cx: &mut TestAppContext) {
    for query in [Some("idle auto-suspend"), Some("migrate"), None] {
        let (mut helm, cx, save) = saving_after_failure(cx);
        if let Some(query) = query {
            search(cx, query);
        } else {
            click_section(cx, Section::Sessions);
        }
        assert_away(cx, query.is_some());
        let hidden = query == Some("idle auto-suspend");
        assert_eq!(
            drawn(cx, super::tests::section_button(Section::Transfer)),
            !hidden
        );
        let focus = focused_id(cx);
        super::tests::finish_a_closing_checkout_save(&mut helm, cx, save);
        assert_eq!(focused_id(cx), focus);
        assert_away(cx, query.is_some());
        let explanation = super::tests::close_outcome(cx);
        assert!(
            explanation.contains("Export & import") && explanation.contains("failed"),
            "{explanation}"
        );
        if hidden {
            assert!(drawn(
                cx,
                "settings-result-hosts-settings-idle-auto-suspend"
            ));
        } else {
            assert_marked(cx);
        }
        if query == Some("migrate") {
            cx.simulate_input(" replaces");
            settle(cx);
            assert!(drawn(cx, &format!("settings-result-transfer-{IMPORT_ID}")));
            assert!(!drawn(cx, &format!("settings-result-transfer-{EXPORT_ID}")));
        }
        click(cx, "settings-close");
        close_after_failure(cx);
    }
}

/// Another writer saved the same command. With no edit left after reload, only the unseen
/// refusal can prevent Close from skipping the error.
fn refuse_closing_command(helm: &mut FakeHelm, cx: &mut VisualTestContext, save: u64) {
    helm.reply(save, 503, Some(serde_json::json!("command refused")));
    settle(cx);
    let reads = super::tests::sent_reads(helm);
    assert_eq!(reads.len(), 1, "{reads:?}");
    assert_eq!(reads[0].1, "/api/checkout-post-clone");
    helm.reply(
        reads[0].0,
        200,
        Some(serde_json::json!({"command": "make setup"})),
    );
    settle(cx);
}

/// Neither failure leaves a draft. Close from a search hiding both must show the command refusal first, then
/// the export failure on the next press. Painting the explanation in search counts as seeing neither one.
#[gpui::test]
fn close_reveals_a_hidden_closing_save_refusal_before_the_export_failure(cx: &mut TestAppContext) {
    let (mut helm, cx, save) = saving_after_failure(cx);
    search(cx, "idle auto-suspend");
    assert_eq!(checkouts_row(cx), None);
    assert!(!drawn(cx, super::tests::section_button(Section::Transfer)));
    refuse_closing_command(&mut helm, cx, save);
    assert_away(cx, true);
    let explanation = super::tests::close_outcome(cx);
    assert!(
        explanation.contains("Checkouts") && explanation.contains("failed"),
        "{explanation}"
    );
    click(cx, "settings-close");
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    assert_eq!(
        label_of(cx, "checkout-post-clone-error").as_deref(),
        Some("command refused")
    );
    assert!(shows_whole(cx, "checkout-post-clone-error", DIALOG_BODY));
    assert_marked(cx);
    click(cx, "settings-close");
    close_after_failure(cx);
}

/// The reloaded folder matches the draft, so neither that failure nor the export failure has a remaining edit to
/// keep Settings open. Each needs a turn of its own before Close can work.
#[gpui::test]
fn close_shows_a_refused_save_and_a_failed_export_in_turn(cx: &mut TestAppContext) {
    let (mut fake, served) = FakeTransfers::new();
    let (mut helm, cx, _) =
        open_rail_serving(cx, &Preferences::default(), Vec::new(), Some(served));
    let unset = serde_json::Value::Null;
    show_checkouts(&mut helm, cx, unset.clone(), unset, true);
    hold_save_panel(cx);
    click_section(cx, Section::Checkouts);
    refuse_after(&mut helm, cx, Field::Folder, |cx| {
        click_section(cx, Section::Sessions)
    });
    fail_export(start_export(&mut fake, cx), cx);
    assert_eq!(checkouts_row(cx).as_deref(), Some(CHECKOUTS_FAILED));
    assert_marked(cx);
    click(cx, "settings-close");
    assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
    assert!(shows_whole(cx, "checkout-folder-error", DIALOG_BODY));
    assert_marked(cx);
    click(cx, "settings-close");
    close_after_failure(cx);
}
