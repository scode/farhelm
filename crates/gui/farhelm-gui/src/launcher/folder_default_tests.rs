//! Tests of New's folder default in the real main view over the helm client's fake: New without an open session starts
//! in `~` and waits for the chosen host's launch history to name the folder its newest plain-folder launch started in,
//! Launch waits for it meanwhile, a failed read settles on `~`, and a quick launch prepared out of sight waits for it
//! too, or shows New when the history could not be read. A folder from a host's history, or New's default there,
//! stays bound to the installation it came from: once the host row names another, Launch refuses a folder the user
//! took, and an untouched default is decided again for the new one. A default waits behind a new environment or a
//! managed checkout, and is decided when the host's folder shows again. The draft's own rules (once per opening or host
//! change, a typed folder kept, Clone and the held modes) are `draft_tests`'.
//!
//! R-FB2G4 and R-EJQPF; R-XH3G1 (the hidden quick launch). Ported from the old
//! `e2e/tests/destination-authority.spec.ts` ("the launcher's folder follows each host's last launch until the user
//! types one", "applied … retains installation authority through Launch"), `quick-launch.spec.ts` ("quick launch shows
//! New when the host's recent setups cannot be read") and `podman-environments.spec.ts`'s held-read wait, at reference
//! commit `24bc0580`.

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::{Collection, CollectionChanges, CollectionState};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::draft::{FolderDefault, LaunchDraft, Mode, Tab};
use super::entry::{open_clone, open_new};
use super::entry_tests::{environment_window, window_on, window_with};
use super::environment_launch_tests::catalog;
use super::view_tests::{
    Field, click_in_body, click_recent, draft, fixture_hosts, focused, name_of, pick_host_menu_row,
    read, shown_refusal,
};
use crate::layers;
use crate::test_support::{self, any_open, settle};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// A history whose newest launch went into a fresh managed checkout and whose next went into `/srv/remote-work`, the
/// folder New should start in.
fn remote_history() -> Value {
    let launch = |cwd: &str, repo: Option<Value>| {
        json!({
            "host": 1,
            "github_repo": repo,
            "canonical_cwd": cwd,
            "cwd": cwd,
            "selection": { "harness": "codex" },
            "created_at": 1,
            "creation_seq": null,
        })
    };
    json!({
        "launches": [
            launch("/srv/checkouts/bar-1", Some(json!({ "owner": "acme", "name": "bar" }))),
            launch("/srv/remote-work", None),
        ],
        "folders": [],
        "checkout_config_revision": 1,
    })
}

/// Answer every command the window sent since the last call: the history read with `history` (a failed read for
/// `None`), the catalog with an empty one, anything else with no body. Returns the creates, unanswered.
fn answer(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    history: Option<&Value>,
) -> Vec<FakeCommand> {
    cx.run_until_parked();
    let mut creates = Vec::new();
    for command in helm.commands() {
        if command.path == "/api/sessions" {
            creates.push(command);
        } else if command.path.starts_with("/api/launch-history") {
            match history {
                Some(history) => helm.reply(command.id, 200, Some(history.clone())),
                None => helm.reply(command.id, 500, None),
            }
        } else if command.path.ends_with("launch-catalog") {
            helm.reply(command.id, 200, Some(json!([])));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    settle(cx);
    creates
}

/// Every command the window sent since the last call, unanswered.
fn sent(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    cx.run_until_parked();
    helm.commands()
}

/// Fill the open launcher's Command tab with a complete command launch, so only the folder can hold Launch back.
fn complete_command(cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        let launcher =
            layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.draft.choose_tab(Tab::Command);
            launcher.draft.edit_command("true".into());
            launcher.draft.choose_command_yolo(false);
            cx.notify();
        });
    });
    settle(cx);
}

/// New, without an open session, on the helm's own host.
fn new_without_a_session(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (helm, cx) = window_with(cx, None);
    assert!(cx.update(open_new), "the premise: New opened");
    settle(cx);
    (helm, cx)
}

// ---- A visible launcher --------------------------------------------------------------------------------------------

/// New without an open session starts in `~` and waits for the host's history: Launch says it waits for the host's last
/// folder and sends nothing. The answer moves the folder, and its field, to where the newest launch into a plain folder
/// started (a newer launch into a fresh managed checkout does not count), and Launch then launches there. Why: R-FB2G4
/// (the folder prefill's middle step), and the old app's refusal while the read was out (old "the launcher's folder
/// follows each host's last launch until the user types one").
#[gpui::test]
fn new_waits_for_the_hosts_last_folder_and_starts_there(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_without_a_session(cx);
    let opened: LaunchDraft = draft(cx);
    assert_eq!(opened.folder.value(), "~");
    assert_eq!(opened.folder_default, FolderDefault::Pending);
    complete_command(cx);
    // The reads are out but not answered yet.
    let reads = sent(&mut helm, cx);
    assert!(
        reads
            .iter()
            .any(|command| command.path.starts_with("/api/launch-history")),
        "the premise: New asked for the host's history"
    );
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Wait for this host's default folder to load before launching")
    );
    for command in reads {
        if command.path.starts_with("/api/launch-history") {
            helm.reply(command.id, 200, Some(remote_history()));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    settle(cx);
    assert!(
        sent(&mut helm, cx).is_empty(),
        "the refused press sent nothing"
    );
    assert_eq!(draft(cx).folder.value(), "/srv/remote-work");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string()),
        "/srv/remote-work",
        "the field shows it"
    );
    test_support::click(cx, "launcher-launch");
    let creates = answer(&mut helm, cx, Some(&remote_history()));
    let [create] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    assert_eq!(
        create.body.as_ref().unwrap()["cwd"],
        json!("/srv/remote-work")
    );
}

/// The folder arriving must not move the caret of a user who is editing the model beside it (R-RBT5F). The same resync
/// that writes the folder also visits the model field, and used to select its text, so the next key replaced the id.
/// Specified: `gpt-5` applied under Codex and the caret moved to before its last character; the host's history settles
/// the folder; an `x` typed then goes in at the caret.
#[gpui::test]
fn the_folder_arriving_keeps_the_caret_in_the_model_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_without_a_session(cx);
    let (history, others): (Vec<_>, Vec<_>) = sent(&mut helm, cx)
        .into_iter()
        .partition(|command| command.path.starts_with("/api/launch-history"));
    assert!(
        !history.is_empty(),
        "the premise: the history was asked for"
    );
    for command in others {
        helm.reply(command.id, 200, None);
    }
    settle(cx);
    test_support::click(cx, "launcher-harness-Codex");
    super::view_tests::click_in_body(cx, "launcher-model");
    cx.simulate_input("gpt-5");
    settle(cx);
    // Enter leaves the id selected, and an arrow alone would only collapse that selection.
    test_support::keys(cx, "enter end left");
    assert_eq!(
        draft(cx).agent.model.as_deref(),
        Some("gpt-5"),
        "the premise"
    );
    assert_eq!(
        draft(cx).folder_default,
        FolderDefault::Pending,
        "the premise"
    );
    for command in history {
        helm.reply(command.id, 200, Some(remote_history()));
    }
    settle(cx);
    assert_eq!(draft(cx).folder.value(), "/srv/remote-work", "the premise");
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(super::view_tests::model_text(cx), "gpt-x5");
}

/// A host chosen after New settled makes the folder wait again for that host's own default, and its history settles it
/// as the first host's did. Why: R-QNDMB, "Changing the host re-seeds a folder the user has not typed or picked" (old
/// "the launcher's folder follows each host's last launch until the user types one", its host change).
#[gpui::test]
fn a_host_change_waits_for_the_new_hosts_folder(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_without_a_session(cx);
    assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    assert_eq!(draft(cx).folder.value(), "/srv/remote-work", "the premise");
    // The draft edit the host picker makes (`LaunchDraft::choose_host`), made directly.
    cx.update(|_, cx| {
        let launcher =
            layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.draft.choose_host(9, "~".into());
            cx.notify();
        });
    });
    settle(cx);
    let waiting = draft(cx);
    assert_eq!(waiting.folder.value(), "~");
    assert_eq!(waiting.folder_default, FolderDefault::Pending);
    let mut nine = remote_history();
    nine["launches"][1]["cwd"] = json!("/srv/nine");
    let reads = sent(&mut helm, cx);
    assert!(
        reads
            .iter()
            .any(|command| command.path.starts_with("/api/launch-history?host=9")),
        "the premise: the new host's history was asked for"
    );
    for command in reads {
        if command.path.starts_with("/api/launch-history") {
            helm.reply(command.id, 200, Some(nine.clone()));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    settle(cx);
    assert_eq!(draft(cx).folder.value(), "/srv/nine");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string()),
        "/srv/nine",
        "the field shows it"
    );
}

/// Saving Restart setup can outlive a host's history read. A pending default offered no launch at the answer, so the
/// saved setting must leave the newly shown folder for the next press.
#[gpui::test]
fn hook_setup_does_not_launch_into_a_folder_that_arrived_during_the_save(cx: &mut TestAppContext) {
    hook_setup_during_folder_history(cx, None, None);
}

/// An explicit folder is already usable while history loads. An advisory default arriving during the save cannot
/// take away the accepted press for that same explicit folder.
#[gpui::test]
fn hook_setup_keeps_a_typed_folder_when_history_arrives_during_the_save(cx: &mut TestAppContext) {
    hook_setup_during_folder_history(cx, Some("/srv/typed-folder"), None);
}

/// A real input edit retires the answered question while its write is pending. The save still needs a visible
/// acknowledgment, and only a fresh press may use the edited folder.
#[gpui::test]
fn hook_setup_reports_the_save_after_the_user_edits_the_destination(cx: &mut TestAppContext) {
    hook_setup_during_folder_history(cx, Some("/srv/typed-folder"), Some("/srv/edited-folder"));
}

/// Answer the host's history after the settings write has gone out, then show the updated folder before releasing
/// the write. An explicit folder authorizes the first press unless the user edits it before the save reply.
fn hook_setup_during_folder_history(
    cx: &mut TestAppContext,
    typed: Option<&str>,
    edited: Option<&str>,
) {
    let (mut helm, cx) = new_without_a_session(cx);
    assert_eq!(cx.update(|_, cx| crate::local_state::selected(cx)), None);
    assert!(matches!(draft(cx).mode, Mode::New));
    assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    if let Some(folder) = typed {
        click_in_body(cx, "launcher-folder");
        assert!(focused(cx, Field::Folder));
        test_support::select_all_text(cx);
        cx.simulate_input(folder);
        settle(cx);
        assert_eq!(draft(cx).folder.value(), folder);
        assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    }

    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    let reads = sent(&mut helm, cx);
    let [read_hook] = &reads[..] else {
        panic!("one setup read expected, got {reads:?}");
    };
    assert_eq!(read_hook.path, "/api/agent-hook-setup/grok");
    helm.reply(read_hook.id, 200, Some(json!({"enabled": false})));
    settle(cx);
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Set up and launch")
    );

    test_support::click(cx, "launcher-host");
    test_support::click(cx, "launcher-host-option-9");
    let pending = draft(cx);
    assert_eq!(pending.host, Some(9));
    assert_eq!(pending.folder_default, FolderDefault::Pending);
    assert_eq!(pending.folder.value(), typed.unwrap_or("~"));
    assert_eq!(pending.folder.is_touched(), typed.is_some());
    assert_eq!(
        name_of(cx, "prompt-confirm").as_deref(),
        Some("Set up and launch")
    );
    let reads = sent(&mut helm, cx);
    let [history_read] = &reads[..] else {
        panic!("one history read expected, got {reads:?}");
    };
    assert_eq!(history_read.path, "/api/launch-history?host=9");

    test_support::click(cx, "prompt-confirm");
    let writes = sent(&mut helm, cx);
    let [write] = &writes[..] else {
        panic!("one setup write expected while history is pending, got {writes:?}");
    };
    assert_eq!(write.path, read_hook.path);
    assert_eq!(write.body, Some(json!({"enabled": true})));

    let mut history = remote_history();
    for launch in history["launches"].as_array_mut().unwrap() {
        launch["host"] = json!(9);
    }
    helm.reply(history_read.id, 200, Some(history));
    settle(cx);
    assert!(
        read(cx, |launcher, _, cx| launcher.launch_history(cx).is_some()),
        "the history arrived while the save was out"
    );
    // The untouched folder took the default; a typed one never waits for it, and leaves it undecided.
    assert!(!draft(cx).folder_default_waiting());
    if typed.is_none() {
        assert_eq!(draft(cx).folder_default, FolderDefault::Settled);
    }
    let destination = typed.unwrap_or("/srv/remote-work");
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string()),
        destination
    );
    assert!(
        sent(&mut helm, cx).is_empty(),
        "the setting write is still out"
    );

    if let Some(folder) = edited {
        assert!(
            name_of(cx, "prompt-confirm").is_some(),
            "the answered question is still shown"
        );
        click_in_body(cx, "launcher-folder");
        assert!(focused(cx, Field::Folder));
        test_support::select_all_text(cx);
        cx.simulate_input(folder);
        settle(cx);
        assert_eq!(draft(cx).folder.value(), folder);
        assert!(
            name_of(cx, "prompt-confirm").is_none(),
            "the edit retired the pending continuation"
        );
    }
    let destination = edited.unwrap_or(destination);

    helm.reply(write.id, 204, None);
    settle(cx);
    assert!(
        name_of(cx, "prompt-confirm").is_none(),
        "the save succeeded"
    );
    if typed.is_none() || edited.is_some() {
        assert!(any_open(cx), "the draft stays open after the save");
        assert_eq!(
            name_of(cx, "launcher-hook-setup-saved").as_deref(),
            Some(
                "Restart setup saved, but your session settings changed while saving. Review them and press Launch again."
            ),
        );
        assert!(
            sent(&mut helm, cx).is_empty(),
            "the old answer launched nothing"
        );
        test_support::click(cx, "launcher-launch");
    }
    let creates = sent(&mut helm, cx);
    let [create] = &creates[..] else {
        panic!("one create into {destination} expected, got {creates:?}");
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["host"], 9);
    assert_eq!(body["cwd"], destination);
}

/// A history read that fails settles New's folder on `~`, which a visible launcher launches into as any `~`. Why: the
/// read is advisory; failing it must not hold Launch for good (old `folder_default_step`'s unreadable arm).
#[gpui::test]
fn a_failed_history_read_settles_on_home(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_without_a_session(cx);
    complete_command(cx);
    test_support::show_next_frame(cx);
    assert_eq!(draft(cx).folder_default, FolderDefault::Pending);
    assert!(super::view_tests::search_focused(cx));
    assert!(answer(&mut helm, cx, None).is_empty());
    let settled = draft(cx);
    assert_eq!(settled.folder.value(), "~");
    assert_eq!(settled.folder_default, FolderDefault::Unread);
    // The same home is visible in the old frame, but Launch was still waiting for history.
    cx.simulate_keystrokes("enter");
    assert!(answer(&mut helm, cx, None).is_empty());
    test_support::click(cx, "launcher-launch");
    let creates = answer(&mut helm, cx, None);
    let [create] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    assert_eq!(create.body.as_ref().unwrap()["cwd"], json!("~"));
}

/// New beside an open session on the chosen host's installation takes that session's folder and waits for nothing.
/// Why: R-FB2G4 puts "the selected session's directory" first, ahead of the history.
#[gpui::test]
fn new_beside_an_open_session_waits_for_nothing(cx: &mut TestAppContext) {
    let (_helm, cx) = window_with(cx, Some("a"));
    assert!(cx.update(open_new), "the premise: New opened");
    settle(cx);
    let opened = draft(cx);
    assert_ne!(
        opened.folder.value(),
        "~",
        "the premise: the session's folder"
    );
    assert_eq!(opened.folder_default, FolderDefault::Settled);
    assert!(!opened.folder_default_waiting());
}

// ---- A default behind a new environment or a managed checkout ------------------------------------------------------

/// The text the folder field holds.
fn folder_field(cx: &mut VisualTestContext) -> String {
    read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string())
}

/// [`remote_history`] with `/srv/remote-work` replaced by `folder`.
fn history_naming(folder: &str) -> Value {
    let mut history = remote_history();
    history["launches"][1]["cwd"] = json!(folder);
    history
}

/// A host's history that arrives while a new container is chosen decides nothing yet: the default is taken when the
/// host's folder shows again, from the history there is then. Why: the first reply spent on the container's home left
/// Existing host in `~` for good (R-6F4V1), and a reconnect in between can bring a different answer. Specified: New
/// opens waiting for host1, moves to New container, gets host1's history, sees host1 reconnect and gets another; the
/// draft waits for nothing meanwhile and keeps the container's home, and Existing host then starts in the folder the
/// second reply names, in the draft and in the field.
#[gpui::test]
fn a_default_behind_a_new_container_is_decided_on_the_way_back(cx: &mut TestAppContext) {
    let hosts = fixture_hosts(&[0, 4, 8, 10]);
    let (mut helm, cx) = window_on(cx, None, hosts, vec![catalog()]);
    assert!(cx.update(open_new), "the premise: New opened");
    settle(cx);
    assert!(draft(cx).folder_default_waiting(), "the premise: New waits");
    pick_host_menu_row(cx, "launcher-host-option-New container");
    assert!(draft(cx).target.is_some(), "the premise: in a container");
    assert!(answer(&mut helm, cx, Some(&history_naming("/srv/first"))).is_empty());
    assert!(
        read(cx, |launcher, _, cx| launcher.launch_history(cx).is_some()),
        "the premise: the first history arrived in the container"
    );
    push_host(&mut helm, cx, &[0, 4, 8, 10], "1", false);
    let reads = sent(&mut helm, cx);
    let [read] = &reads
        .iter()
        .filter(|command| command.path.starts_with("/api/launch-history"))
        .collect::<Vec<_>>()[..]
    else {
        panic!("the premise: the reconnect reads the history again, got {reads:?}");
    };
    helm.reply(read.id, 200, Some(history_naming("/srv/second")));
    settle(cx);
    let inside = draft(cx);
    assert!(!inside.folder_default_waiting(), "Launch waits for nothing");
    assert_eq!(inside.folder.value(), "~", "the container's home");
    pick_host_menu_row(cx, "launcher-host-option-1");
    assert_eq!(draft(cx).folder.value(), "/srv/second");
    assert_eq!(folder_field(cx), "/srv/second", "the field shows it");
    assert_eq!(draft(cx).folder_default, FolderDefault::Settled);
}

/// The same holds behind a managed checkout: a history that arrives while one is chosen is taken when Folder is chosen
/// again, instead of leaving the folder at `~`. Why: the two put the host's folder aside in the same way, so the user
/// gets the host's last folder on either way back (R-6F4V1).
#[gpui::test]
fn a_default_behind_a_managed_checkout_is_decided_on_the_way_back(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_without_a_session(cx);
    assert!(draft(cx).folder_default_waiting(), "the premise: New waits");
    test_support::click(cx, "launcher-destination-Managed checkout");
    assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    assert!(!draft(cx).folder_default_waiting());
    test_support::click(cx, "launcher-destination-Folder");
    assert_eq!(draft(cx).folder.value(), "/srv/remote-work");
    assert_eq!(folder_field(cx), "/srv/remote-work", "the field shows it");
}

/// New beside a sandbox session opens in a new sandbox, with no host's folder to bring back. Once an existing host is
/// chosen it has one, which New container then sets aside like any other. Specified: Existing host starts in the host's
/// last folder; a folder typed there survives New container and back.
#[gpui::test]
fn new_beside_a_sandbox_session_keeps_a_folder_typed_on_a_host(cx: &mut TestAppContext) {
    let (mut helm, cx) = environment_window(cx, "c", "web");
    assert!(cx.update(open_new), "the premise: New opened");
    settle(cx);
    assert!(draft(cx).target.is_some(), "the premise: on a new sandbox");
    assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    pick_host_menu_row(cx, "launcher-host-option-1");
    assert_eq!(folder_field(cx), "/srv/remote-work", "host1's default");
    click_in_body(cx, "launcher-folder");
    test_support::select_all_text(cx);
    cx.simulate_input("/srv/typed");
    settle(cx);
    pick_host_menu_row(cx, "launcher-host-option-New container");
    assert_eq!(draft(cx).folder.value(), "~", "the container's home");
    pick_host_menu_row(cx, "launcher-host-option-1");
    assert_eq!(draft(cx).folder.value(), "/srv/typed");
    assert_eq!(folder_field(cx), "/srv/typed", "the field shows it");
}

/// Clone of a sandbox session in a managed checkout, moved to an existing host and then to Folder, starts in that
/// host's last folder and never in the source's directory. Why: the source's directory is a path inside its own
/// sandbox; on the host it would be missing, or name other work (R-QNDMB, R-6F4CH). A source in a plain folder is
/// `environment_tests::a_plain_clones_folder_comes_back_only_when_it_was_on_a_host`.
#[gpui::test]
fn a_clone_of_a_sandbox_session_takes_the_hosts_default_on_a_host(cx: &mut TestAppContext) {
    let (mut helm, cx) = environment_window(cx, "c", "web");
    assert!(cx.update(|window, cx| open_clone("c", window, cx)));
    settle(cx);
    let opened = draft(cx);
    assert!(
        opened.target.is_some() && opened.checkout.is_some(),
        "the premise: a Clone on a new sandbox, with the source's managed checkout"
    );
    assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    pick_host_menu_row(cx, "launcher-host-option-1");
    assert!(draft(cx).checkout.is_some(), "the checkout is kept");
    test_support::click(cx, "launcher-destination-Folder");
    assert_eq!(draft(cx).folder.value(), "/srv/remote-work");
    assert_eq!(folder_field(cx), "/srv/remote-work", "the field shows it");
}

// ---- A quick launch out of sight -----------------------------------------------------------------------------------

/// Prepare a quick launch of a complete command launch out of sight, from New's own prefill, as a template shortcut
/// does, and answer its catalog read; returns what it sent next, unanswered.
fn quick_launch(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, Vec<FakeCommand>) {
    let (mut helm, cx) = window_with(cx, None);
    cx.update(|window, cx| {
        let draft = super::entry::new_prefill(cx).expect("New's prefill");
        assert_eq!(draft.folder_default, FolderDefault::Pending, "the premise");
        let finish = |draft: &mut LaunchDraft, _: super::draft::Catalog<'_>, _: &gpui::App| {
            draft.choose_tab(Tab::Command);
            draft.edit_command("true".into());
            draft.choose_command_yolo(false);
            super::view::Prepared::Launch { notice: None }
        };
        assert!(super::view::prepare_unseen(
            draft,
            crate::focus::Mark::take(cx),
            finish,
            window,
            cx
        ));
    });
    settle(cx);
    let mut read = false;
    for command in sent(&mut helm, cx) {
        if command.path.ends_with("launch-catalog") {
            read = true;
            helm.reply(command.id, 200, Some(json!([])));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    assert!(read, "the premise: the quick launch read the catalog");
    settle(cx);
    let next = sent(&mut helm, cx);
    (helm, cx, next)
}

/// A quick launch prepared out of sight waits, still unseen, for the host's history, then launches into the folder it
/// names. Why: R-XH3G1: "a hidden quick launch waits for history", so a template's shortcut starts
/// in the host's last folder rather than in `~` or opening New to say it waits.
#[gpui::test]
fn a_quick_launch_waits_out_of_sight_for_the_hosts_last_folder(cx: &mut TestAppContext) {
    let (mut helm, cx, next) = quick_launch(cx);
    assert!(
        next.iter().all(|command| command.path != "/api/sessions"),
        "no create before the history"
    );
    let reads: Vec<&FakeCommand> = next
        .iter()
        .filter(|command| command.path.starts_with("/api/launch-history"))
        .collect();
    assert_eq!(
        reads.len(),
        1,
        "the quick launch asked for the history itself"
    );
    assert!(!any_open(cx), "nothing is shown while it waits");
    for command in &next {
        if command.path.starts_with("/api/launch-history") {
            helm.reply(command.id, 200, Some(remote_history()));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    settle(cx);
    let creates: Vec<FakeCommand> = sent(&mut helm, cx)
        .into_iter()
        .filter(|command| command.path == "/api/sessions")
        .collect();
    let [create] = &creates[..] else {
        panic!(
            "one create once the history answered, not {}",
            creates.len()
        );
    };
    assert_eq!(
        create.body.as_ref().unwrap()["cwd"],
        json!("/srv/remote-work")
    );
    assert!(!any_open(cx), "the launcher was never shown");
}

/// A quick launch whose host's history cannot be read shows New saying why, and launches nothing. Why: the
/// folder it would start in is only a stand-in then, and the old app's quick launch let the user check it (old "quick
/// launch shows New when the host's recent setups cannot be read").
#[gpui::test]
fn a_quick_launch_without_the_hosts_history_shows_new(cx: &mut TestAppContext) {
    let (mut helm, cx, next) = quick_launch(cx);
    assert_eq!(
        next.iter()
            .filter(|command| command.path.starts_with("/api/launch-history"))
            .count(),
        1,
        "the premise: the quick launch asked for the history"
    );
    for command in &next {
        if command.path.starts_with("/api/launch-history") {
            helm.reply(command.id, 500, None);
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    settle(cx);
    assert!(any_open(cx), "New is shown");
    assert_eq!(
        name_of(cx, "launcher-note").as_deref(),
        Some(
            "Couldn't quick-launch because this host's last folder couldn't be loaded. Check the folder below and \
             launch manually."
        )
    );
    assert!(
        answer(&mut helm, cx, None).is_empty(),
        "and nothing was launched"
    );
}

// ---- A folder's installation ---------------------------------------------------------------------------------------

/// The refusal of a folder taken on an installation the host row no longer names, the old launcher's words.
const MOVED: &str = "This host now connects to a different machine or Farhelm setup than the one that folder came from. Choose the host or folder again before launching.";

/// Push the registry's hosts at `positions` (host-list fixture rows) with host `key`'s row on a new connection, and,
/// when `retarget` is set, retargeted onto another installation (a new recorded identity), as the helm pushes either.
pub(super) fn push_host(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    positions: &[usize],
    key: &str,
    retarget: bool,
) {
    let mut state = super::view_tests::fixture_hosts(positions);
    let entry = state
        .entries
        .iter_mut()
        .find(|entry| entry.key == key)
        .expect("the premise: the host is in the fixture");
    if retarget {
        entry.value["identity"] = json!("replacement-install");
    }
    let incarnation = entry.value["incarnation"].as_u64().unwrap_or_default();
    entry.value["incarnation"] = json!(incarnation + 1);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// Apply `edit` directly to the open launcher's draft, to prepare it for a test of what the user does next. Use this
/// when the individual field gestures are outside the test's contract and the draft must remain inside the launcher
/// the user opened. It does not resync the field texts, so a field can still show the old value afterwards: assert on
/// the draft or on what a press sends, not on what the fields read.
pub(crate) fn edit_draft(cx: &mut VisualTestContext, edit: impl FnOnce(&mut LaunchDraft)) {
    cx.update(|_, cx| {
        let launcher =
            layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            edit(&mut launcher.draft);
            cx.notify();
        });
    });
    settle(cx);
}

/// Host1's history as [`new_with_history`] answers it: two recent setups and the saved folder `/srv/saved`.
fn history_with_saved() -> Value {
    let mut history = super::recents_view_tests::two_setups();
    history["folders"] = json!([{
        "host": 1,
        "canonical_cwd": "/srv/saved",
        "canonical_proven": true,
        "display_cwd": "/srv/saved",
        "created_at": 1,
        "creation_seq": null,
    }]);
    history
}

/// A launcher on a draft like New's, on host1 in `/tmp`, where the strip offers its setups, whose history holds the two
/// recent setups (Codex in `/tmp` first) and the saved folder `/srv/saved`. The folder starts untouched and bound to
/// nothing, so only taking a folder from the history binds it.
fn new_with_history(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let history = history_with_saved();
    let (mut helm, cx) = super::view_tests::launcher_with_hosts(
        cx,
        LaunchDraft::new(Some(1), "/tmp".into(), None),
        super::view_tests::fixture_hosts(&[0]),
    );
    super::recents_view_tests::answer_history(&mut helm, cx, &history);
    (helm, cx)
}

/// Take a folder from host1's history one way, retarget host1's row onto another installation, and press Launch:
/// it is refused, as [`refused_after`] checks. Returns the folder taken.
fn refused_after_retarget(
    cx: &mut TestAppContext,
    take: impl FnOnce(&mut VisualTestContext),
) -> (FakeHelm, &mut VisualTestContext, String) {
    refused_after(cx, |helm, cx| {
        take(cx);
        assert!(
            draft(cx).folder_install.is_some(),
            "the premise: the folder was bound before the retarget"
        );
        push_host(helm, cx, &[0], "1", true);
        assert!(answer(helm, cx, Some(&remote_history())).is_empty());
    })
}

/// Run `steps` on a launcher with host1's history, which take a folder from it and retarget host1's row in whatever
/// order, then press Launch: it is refused, beside Launch and under the host, and nothing is sent. Returns the folder
/// taken.
fn refused_after(
    cx: &mut TestAppContext,
    steps: impl FnOnce(&mut FakeHelm, &mut VisualTestContext),
) -> (FakeHelm, &mut VisualTestContext, String) {
    let (mut helm, cx) = new_with_history(cx);
    steps(&mut helm, cx);
    let taken = draft(cx);
    assert!(
        taken.folder.is_touched() && taken.folder_install.is_some(),
        "the premise: a folder taken from the history, bound to its installation"
    );
    let folder = taken.folder.value().clone();
    test_support::click(cx, "launcher-launch");
    assert_eq!(shown_refusal(cx), Some(format!("Not launched. {MOVED}")));
    assert_eq!(
        name_of(cx, "launcher-folder-installation-note").as_deref(),
        Some(MOVED),
        "said under the host too"
    );
    assert!(answer(&mut helm, cx, None).is_empty(), "nothing was sent");
    (helm, cx, folder)
}

/// A recent setup's folder taken while host1 named its first installation refuses Launch once the row is retargeted
/// onto another, and choosing the host again ends the refusal: Launch then goes out to that folder. Why: R-YX48Z: a
/// path on two installations may hold different work, and the helm refuses only a missing one (old
/// `destination-authority.spec.ts`, "applied {ordinary recent|search recent|saved folder} retains installation
/// authority through Launch").
#[gpui::test]
fn a_recent_setups_folder_refuses_launch_on_a_retargeted_host(cx: &mut TestAppContext) {
    let (mut helm, cx, folder) = refused_after_retarget(cx, |cx| click_recent(cx, 0));
    assert_eq!(folder, "/tmp");
    // The draft edit the host picker makes (`LaunchDraft::choose_host`), made directly.
    edit_draft(cx, |draft| draft.choose_host(1, "~".into()));
    assert_eq!(name_of(cx, "launcher-folder-installation-note"), None);
    test_support::click(cx, "launcher-launch");
    let creates = answer(&mut helm, cx, None);
    let [create] = &creates[..] else {
        panic!(
            "one create once the host is chosen again, not {}",
            creates.len()
        );
    };
    assert_eq!(create.body.as_ref().unwrap()["cwd"], json!("/tmp"));
}

/// A saved folder taken from the search box is bound to its installation as a recent setup's is. Why: the same rule
/// for every history pick (the old spec's "saved folder" case).
#[gpui::test]
fn a_saved_folder_from_search_refuses_launch_on_a_retargeted_host(cx: &mut TestAppContext) {
    let (_helm, _cx, folder) = refused_after_retarget(cx, |cx| {
        test_support::click(cx, "launcher-search-row");
        cx.simulate_input("folder:saved");
        settle(cx);
        test_support::keys(cx, "enter");
    });
    assert_eq!(folder, "/srv/saved");
}

/// A recent folder taken from the folder field's list is bound to its installation as a recent setup's is. Why: the
/// same rule for every history pick.
#[gpui::test]
fn a_recent_folder_from_the_folder_list_refuses_launch_on_a_retargeted_host(
    cx: &mut TestAppContext,
) {
    let (_helm, _cx, folder) = refused_after_retarget(cx, |cx| {
        click_in_body(cx, "launcher-folder");
        assert_eq!(
            name_of(cx, "launcher-folder-0").as_deref(),
            Some("/srv/saved"),
            "the premise: the list offers the saved folder first"
        );
        test_support::click(cx, "launcher-folder-0");
    });
    assert_eq!(folder, "/srv/saved");
}

/// A click on a recent folder that lands after the host row started naming another installation takes the folder for the
/// installation whose list offered the row, so Launch refuses it, even though the new installation lists the same path.
/// Why: R-CK99T: the binding "comes from the frame or keypress that offered the pick". Binding to the row as it stands
/// at the click would call the old machine's folder the new one's, and Launch would start in different work unasked.
/// The click is taken from the row before the change and delivered after it, since a test cannot hold back the redraw.
#[gpui::test]
fn a_recent_folder_click_after_a_retarget_keeps_the_offering_installation(cx: &mut TestAppContext) {
    let (_helm, _cx, folder) = refused_after(cx, |helm, cx| {
        click_in_body(cx, "launcher-folder");
        let click = read(cx, |launcher, _, cx| {
            launcher.folder_row_click_for_tests(0, cx)
        });
        push_host(helm, cx, &[0], "1", true);
        assert!(answer(helm, cx, Some(&history_with_saved())).is_empty());
        assert_eq!(
            name_of(cx, "launcher-folder-0").as_deref(),
            Some("/srv/saved"),
            "the premise: the new installation lists the same folder"
        );
        cx.update(|window, cx| {
            layers::last_opened::<super::view::Launcher>(cx)
                .expect("a launcher is open")
                .update(cx, |launcher, cx| click(launcher, window, cx));
        });
        settle(cx);
    });
    assert_eq!(folder, "/srv/saved");
}

/// A reconnect to the same installation (a new connection, the same recorded identity) keeps a taken folder: Launch
/// goes out to it. Why: only another installation may hold different work; refusing on every reconnect would make the
/// rule a nuisance (the old spec's control step).
#[gpui::test]
fn a_reconnect_to_the_same_installation_keeps_the_folder(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_with_history(cx);
    click_recent(cx, 0);
    assert!(
        draft(cx).folder_install.is_some(),
        "the premise: a bound folder"
    );
    push_host(&mut helm, cx, &[0], "1", false);
    assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    assert_eq!(name_of(cx, "launcher-folder-installation-note"), None);
    test_support::click(cx, "launcher-launch");
    let creates = answer(&mut helm, cx, None);
    let [create] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    assert_eq!(create.body.as_ref().unwrap()["cwd"], json!("/tmp"));
}

/// New's default from host1's history is decided again once the row is retargeted onto another installation: Launch
/// waits for the new installation's history, whose answer moves the untouched folder to its own last folder. Why: the
/// old installation's history says nothing about the new one (R-5QZ93).
#[gpui::test]
fn a_default_is_decided_again_on_a_retargeted_host(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_without_a_session(cx);
    assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    assert_eq!(draft(cx).folder.value(), "/srv/remote-work", "the premise");
    push_host(&mut helm, cx, &[0, 4, 8, 10], "1", true);
    assert_eq!(draft(cx).folder_default, FolderDefault::Pending);
    let mut replacement = remote_history();
    replacement["launches"][1]["cwd"] = json!("/srv/replacement");
    assert!(answer(&mut helm, cx, Some(&replacement)).is_empty());
    assert_eq!(draft(cx).folder.value(), "/srv/replacement");
    assert_eq!(draft(cx).folder_default, FolderDefault::Settled);
}

/// Launch can wait for a new default but Save as template captures what's on screen. While the replacement
/// history is outstanding, checking both boxes must refuse the old folder. Picking the host again resolves the
/// mismatch on reopening even if that read still hasn't answered.
#[gpui::test]
fn picking_the_host_again_allows_saving_a_pending_default(cx: &mut TestAppContext) {
    // Save needs a readable template collection to check the new name.
    let templates = CollectionState {
        collection: Collection::Templates,
        meta: test_support::meta(&[]),
        entries: vec![],
    };
    let (mut helm, cx) = window_on(cx, None, fixture_hosts(&[0, 4, 8, 10]), vec![templates]);
    assert!(cx.update(open_new));
    settle(cx);
    cx.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    assert_eq!(draft(cx).folder.value(), "/srv/remote-work");
    push_host(&mut helm, cx, &[0, 4, 8, 10], "1", true);
    assert!(draft(cx).folder_default_waiting());
    assert!(
        sent(&mut helm, cx)
            .iter()
            .any(|command| command.path.starts_with("/api/launch-history"))
    );
    test_support::click(cx, "launcher-save-template");
    test_support::click(cx, "save-template-field-host");
    assert_eq!(name_of(cx, "save-template-folder-warning"), None);
    test_support::click(cx, "save-template-field-destination");
    assert!(name_of(cx, "save-template-folder-warning").is_some());
    test_support::click(cx, "save-template-name");
    assert!(test_support::focus_in(cx, "save-template-name"));
    cx.simulate_input("pending");
    test_support::keys(cx, "enter");
    assert!(
        name_of(cx, "save-template-error")
            .unwrap()
            .contains("Can't save this host and folder together")
    );
    assert!(sent(&mut helm, cx).is_empty());
    test_support::click(cx, "save-template-cancel");
    pick_host_menu_row(cx, "launcher-host-option-1");
    assert!(draft(cx).folder_default_waiting());
    test_support::click(cx, "launcher-save-template");
    test_support::click(cx, "save-template-field-destination");
    assert_eq!(name_of(cx, "save-template-folder-warning"), None);
    assert_eq!(draft(cx).folder.value(), "/srv/remote-work");
    test_support::click(cx, "save-template-name");
    assert!(test_support::focus_in(cx, "save-template-name"));
    cx.simulate_input("both");
    test_support::keys(cx, "enter");
    let writes = sent(&mut helm, cx);
    let [write] = &writes[..] else {
        panic!("expected one template write, got {writes:?}");
    };
    assert_eq!(write.method, farhelm_helm_client::Method::Put);
    assert_eq!(write.path, "/api/templates/both");
    let body = write.body.as_ref().unwrap();
    assert_eq!(body["host"], "replacement-install");
    assert_eq!(body["destination"], json!({"folder":"/srv/remote-work"}));
}

/// The folder New took from the open session, untouched, is decided again too once that session's host row is
/// retargeted: from the new installation's history, since the session is on the old one. Why: it is New's default,
/// not a folder the user chose (the old launcher re-armed it on any change of target).
#[gpui::test]
fn an_inherited_folder_is_decided_again_on_a_retargeted_host(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(cx, Some("a"));
    assert!(cx.update(open_new), "the premise: New opened");
    settle(cx);
    let opened = draft(cx);
    assert_eq!(
        opened.host,
        Some(9),
        "the premise: beside session a on host9"
    );
    assert!(
        !opened.folder.is_touched() && opened.folder_install.is_some(),
        "the premise: session a's folder, untouched, bound to host9's installation"
    );
    let inherited = opened.folder.value().clone();
    assert_ne!(
        inherited, "/srv/remote-work",
        "the premise: a folder the history would change"
    );
    assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    push_host(&mut helm, cx, &[0, 4, 8, 10], "9", true);
    assert_eq!(draft(cx).folder_default, FolderDefault::Pending);
    assert_eq!(
        name_of(cx, "launcher-folder-installation-note"),
        None,
        "an untouched folder is decided again, not refused"
    );
    assert!(answer(&mut helm, cx, Some(&remote_history())).is_empty());
    assert_eq!(draft(cx).folder.value(), "/srv/remote-work");
}
