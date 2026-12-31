//! Tests of the launcher's Host menu and a new container's rows in the real main view over the helm client's
//! fake: which offers show, what New container chooses and shows (its note on the recipe's build there included), the
//! folder field on the way back to Existing host, the composer search rows New container refuses, the Podman checks the
//! launcher asks for as it opens, and the warning on a host that may end sessions at logout. R-W2PMD, R-2D97P and
//! `CONTRACT/environments-containers.md`.
//!
//! The fleet is the helm's pinned fixture's first three hosts: host1 (connected, Podman usable), host2 (Podman not
//! installed) and host3 (an SSH host with no Podman check yet); the catalog holds `web`, on managed Ubuntu. The window
//! and its answering helper are the launch tests' (`environment_launch_tests`).

use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::tensorlake::SshKeyStatus;
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, DuplicateIdentityRefusal,
    DuplicateIdentitySurface, HostView, KeyedEntry, Preferences,
};
use farhelm_proto::{LaunchHarness, LaunchTarget, Place, RecipePlaceView};
use gpui::TestAppContext;
use serde_json::json;

use super::environment_launch_tests::{
    answer_except, answer_with, container_draft, hold_account_read, plain_preferences, window_with,
    window_with_more,
};
use super::environment_tests::{account, ready_key};
use super::folder_default_tests::edit_draft;
use super::launch_tests::command_draft;
use super::recents_view_tests::{answer_history, chosen, history, launched};
use super::replace_with_tests::tab_to_chip;
use super::view_tests::{
    click_in_body, draft, fixture_hosts, name_of, option_name, pick_host_menu_row, read,
};
use crate::test_support::{self, keys, meta, settle};

/// The unlabelled `web` recipe has a sandbox size, but a container doesn't use it. Its closed field and open
/// row should both give just the general recipe help.
#[gpui::test]
fn a_container_recipe_leaves_sandbox_size_out_of_both_tooltips(cx: &mut TestAppContext) {
    use crate::session_list::host_rail::tests::hover_help;

    let (mut helm, cx) = window(cx);
    answer_except(&mut helm, cx, |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New container");
    assert_eq!(draft(cx).target.unwrap().recipe(), "web");
    let help = Some(super::destination_rows::RECIPE_HELP);
    assert_eq!(hover_help(cx, "launcher-recipe").as_deref(), help);
    test_support::click(cx, "launcher-recipe");
    assert_eq!(
        hover_help(cx, "launcher-recipe-option-web").as_deref(),
        help
    );
}

/// [`window_with`] on [`command_draft`], host1 to host3 and [`plain_preferences`].
fn window(
    cx: &mut TestAppContext,
) -> (
    farhelm_helm_client::fake::FakeHelm,
    &mut gpui::VisualTestContext,
) {
    window_with(
        cx,
        command_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
    )
}

/// R-W2PMD: New sandbox is always in the menu once the hosts are, because a user who has never set up Tensorlake would
/// not learn from a missing row that the launcher can start a sandbox. The tag warns before the pick, and only of what
/// a read showed. Specified: the row is there and untagged while the account is being read, after that read failed, and
/// with both keys though no recipe has a snapshot; it reads "New sandbox · needs setup" with no API key or no SSH key;
/// and an empty catalog changes nothing.
#[gpui::test]
fn new_sandbox_is_offered_whatever_its_setup(cx: &mut TestAppContext) {
    const OUT: &str = "the read is out";
    const FAILED: &str = "the read failed";
    let keyless = account(false, SshKeyStatus::NotCreated);
    let no_ssh_key = account(true, SshKeyStatus::NotCreated);
    let ready = account(true, ready_key("tl sbx ssh keys add"));
    let no_recipes = CollectionState {
        collection: Collection::Recipes,
        meta: crate::test_support::meta(&[]),
        entries: Vec::new(),
    };
    for (answer, tagged) in [
        (Err(OUT), false),
        (Err(FAILED), false),
        (Ok(&ready), false),
        (Ok(&keyless), true),
        (Ok(&no_ssh_key), true),
    ] {
        for recipes in [Vec::new(), vec![no_recipes.clone()]] {
            let mut app = cx.new_app();
            let hosts = fixture_hosts(&[0, 1, 2]);
            let (mut helm, cx) = window_with_more(
                &mut app,
                command_draft(),
                hosts,
                plain_preferences(),
                recipes,
            );
            if answer.is_ok() {
                answer_with(&mut helm, cx, answer.ok(), |_| false);
            } else {
                let read = hold_account_read(&mut helm, cx);
                if answer == Err(FAILED) {
                    helm.reply(read.id, 500, Some(json!("the settings are locked")));
                    test_support::settle(cx);
                }
            }
            click_in_body(cx, "launcher-host");
            assert_eq!(
                name_of(cx, "launcher-host-new").as_deref(),
                Some("New environment")
            );
            let expected = if tagged {
                "New sandbox · needs setup"
            } else {
                "New sandbox"
            };
            assert_eq!(
                name_of(cx, "launcher-host-option-New sandbox").as_deref(),
                Some(expected),
                "{answer:?}"
            );
        }
    }
}

/// R-W2PMD: New container needs a host whose Podman is usable, since without one there is nowhere to make a container.
/// It keeps that rule although New sandbox is always listed. Specified: with host1's Podman usable, the menu lists the
/// existing hosts and then "New container · experimental" under New environment; on a fleet with no usable container
/// host, New environment has New sandbox alone.
#[gpui::test]
fn new_container_needs_a_usable_container_host(cx: &mut TestAppContext) {
    let mut app = cx.new_app();
    let (_helm, usable) = window(&mut app);
    click_in_body(usable, "launcher-host");
    assert_eq!(
        name_of(usable, "launcher-host-existing").as_deref(),
        Some("Existing host")
    );
    assert_eq!(
        name_of(usable, "launcher-host-option-New container").as_deref(),
        Some("New container · experimental")
    );
    let hosts = fixture_hosts(&[1]);
    let (_helm, cx) = window_with(cx, command_draft(), hosts, plain_preferences());
    click_in_body(cx, "launcher-host");
    assert!(
        name_of(cx, "launcher-host-option-2").is_some(),
        "existing hosts are offered"
    );
    assert_eq!(name_of(cx, "launcher-host-option-New container"), None);
    assert!(name_of(cx, "launcher-host-option-New sandbox").is_some());
}

/// R-2D97P covers the default host, disabled choices and initial build-status check here.
/// R-GMYWK: "folder destinations use its home without Browse or recents", and R-G5AX6: "the launch
/// action's accessible name names the new container and its host". Specified: with host2 the last container host but
/// unusable, New container chooses `web` on host1, the first usable host. The picker names the environment and Folder
/// shows `~` as text, with no field; host2's option says why and cannot be chosen; the note says the build status is
/// being checked while the helm has pushed nothing about `web` there; the footer names "new web container on host1".
/// host2's reason can quote that host's own command output, so the list draws it isolated, as host text (R-N9C6S).
/// host3, an SSH host carrying no Podman check, is listed too, disabled with the helm's words for it. What the note
/// says once the recipe place arrives is [`the_note_follows_the_recipe_place`]'s.
#[gpui::test]
fn new_container_shows_its_rows_with_unusable_hosts_disabled(cx: &mut TestAppContext) {
    let preferences = Preferences {
        welcome_seen: Some(true),
        last_places: vec![Place::PodmanHost(2)],
        ..Preferences::default()
    };
    let (mut helm, cx) = window_with(cx, command_draft(), hosts_after_check(), preferences);
    answer_except(&mut helm, cx, |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New container");
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.target.clone()),
        Some(LaunchTarget::Environment {
            recipe: "web".into(),
            place: Place::PodmanHost(1),
        }),
        "the last container host is unusable, so the first usable one"
    );
    assert_eq!(
        name_of(cx, "launcher-host").as_deref(),
        Some("Host: New container")
    );
    assert_eq!(name_of(cx, "launcher-folder"), None, "no folder field");
    assert_eq!(
        name_of(cx, "launcher-folder-held").as_deref(),
        Some("~"),
        "Folder shows the environment's home as text"
    );
    assert!(name_of(cx, "launcher-recipe").is_some());
    test_support::click(cx, "launcher-container-host");
    let painted = crate::session_list::tests::painted(&test_support::frame(cx));
    // The lines as painted, not `painted`, which leaves out the isolates. The name and the reason each have their own,
    // so both are drawn as host text. The reason's last letters are cut here only because the test text system gives an
    // isolate a character's width; a real font gives it none, so the check stops short of them.
    let raw: Vec<String> = test_support::frame(cx)
        .iter()
        .flat_map(|node| node.texts.iter().map(|text| text.text.to_string()))
        .collect();
    assert!(
        raw.iter()
            .any(|line| line.contains("host2\u{2069} ·\u{2066} Podman is not installed on this")),
        "host2 says why, as host text: {raw:?}"
    );
    assert!(
        painted
            .iter()
            .any(|line| line.contains("This host cannot run containers")),
        "host3, which carries no check, is listed and says so: {painted:?}"
    );
    // The menu clips the reason above. Hovering must still explain the entire refusal.
    let help =
        crate::session_list::host_rail::tests::hover_help(cx, "launcher-container-host-option-2")
            .unwrap_or_default();
    assert!(
        help.contains("host2") && help.contains("Podman is not installed on this host"),
        "{help}"
    );
    test_support::click(cx, "launcher-container-host-option-2");
    assert_eq!(
        read(cx, |launcher, _, _| launcher
            .draft
            .target
            .clone()
            .map(|target| target.place())),
        Some(Place::PodmanHost(1)),
        "host2 cannot be chosen"
    );
    keys(cx, "escape");
    assert_eq!(
        name_of(cx, "launcher-place-note").as_deref(),
        Some("Checking build status…"),
        "before the recipe's place is pushed"
    );
    assert!(
        name_of(cx, "launcher-launch")
            .is_some_and(|name| name.starts_with("Launch Command · new web container on host1")),
        "{:?}",
        name_of(cx, "launcher-launch")
    );
}

/// The last container host used is New container's default while it is usable (R-2D97P), so a user who
/// launches on one machine keeps landing there. Specified: with host2 usable and the last container host, New container
/// chooses host2.
#[gpui::test]
fn new_container_defaults_to_the_last_container_host(cx: &mut TestAppContext) {
    let mut hosts: Vec<HostView> = (0..2)
        .map(|index| {
            let state = fixture_hosts(&[index]);
            serde_json::from_value(state.entries[0].value.clone()).unwrap()
        })
        .collect();
    if let Some(check) = hosts[1].container_check.as_mut() {
        check.usable = true;
        check.reason = None;
    }
    let preferences = Preferences {
        welcome_seen: Some(true),
        last_places: vec![Place::PodmanHost(2)],
        ..Preferences::default()
    };
    let (mut helm, cx) = window_with(
        cx,
        command_draft(),
        crate::hosts::tests::hosts(&hosts),
        preferences,
    );
    answer_except(&mut helm, cx, |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New container");
    assert_eq!(
        read(cx, |launcher, _, _| launcher
            .draft
            .target
            .clone()
            .map(|target| target.place())),
        Some(Place::PodmanHost(2))
    );
}

/// R-CNTV1: "opening the launcher refreshes the probes in the background", so a host checked long
/// ago does not keep a stale reason, and one never checked can become a container host from here. Specified: opening
/// the launcher asks for a Podman check of host1, host2 and host3, every host that can hold containers.
#[gpui::test]
fn opening_the_launcher_checks_the_container_hosts(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    cx.run_until_parked();
    // Looked at, not answered: the fake answers in order, and the catalog read before them waits too.
    let probes: Vec<String> = helm
        .commands()
        .into_iter()
        .map(|command| command.path)
        .filter(|path| path.ends_with("/podman-probe"))
        .collect();
    assert_eq!(
        probes,
        [
            "/api/hosts/1/podman-probe",
            "/api/hosts/2/podman-probe",
            "/api/hosts/3/podman-probe"
        ]
    );
}

/// The shared Podman check's contract: a caller sends nothing while the hosts list is unavailable, because that list
/// still names the last hosts it had, and a check asked for one that is gone would only be refused. Specified: with the
/// pushed hosts collection unavailable (still listing host1 to host3), opening the launcher asks for no Podman check.
#[gpui::test]
fn opening_the_launcher_checks_no_host_while_the_hosts_are_unavailable(cx: &mut TestAppContext) {
    let mut hosts = fixture_hosts(&[0, 1, 2]);
    hosts.meta.availability = Availability::Unavailable {
        error: "hosts unreadable".into(),
    };
    let (mut helm, cx) = window_with(cx, command_draft(), hosts, plain_preferences());
    cx.run_until_parked();
    assert!(
        name_of(cx, "launcher-destination-Folder").is_some(),
        "the premise: the launcher opened"
    );
    let probes: Vec<String> = helm
        .commands()
        .into_iter()
        .map(|command| command.path)
        .filter(|path| path.ends_with("/podman-probe"))
        .collect();
    assert_eq!(probes, Vec::<String>::new());
}

/// R-GMYWK: a container's "managed checkout is cloned inside it"; "folder destinations use its home". The
/// The destination switch stays available once a recipe is chosen. The Host segment names the environment and can
/// take a different target. Folder shows `~` with no field. Managed checkout shows a separate Repository field and
/// explains the folder's lifetime inside the environment without asking the source host for a preview.
#[gpui::test]
fn a_new_container_keeps_the_where_row(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    answer_except(&mut helm, cx, |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New container");
    assert!(
        name_of(cx, "launcher-destination-Folder").is_some(),
        "the Where row shows"
    );
    assert_eq!(
        name_of(cx, "launcher-host").as_deref(),
        Some("Host: New container")
    );
    assert_eq!(
        name_of(cx, "launcher-folder"),
        None,
        "Folder is the fixed home"
    );
    test_support::click(cx, "launcher-destination-Managed checkout");
    assert!(
        cx.debug_bounds("launcher-repository-row").is_some(),
        "the repository field shows"
    );
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.destination_kind()),
        crate::launcher::draft::DestinationKind::Checkout
    );
    // A repository chosen as the suggestions would choose it, through the draft's own edit.
    cx.update(|_, cx| {
        let launcher =
            crate::layers::last_opened::<super::view::Launcher>(cx).expect("the launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher
                .draft
                .choose_repository(farhelm_proto::parse_github_repo("owner/repo").unwrap());
            cx.notify();
        });
    });
    test_support::settle(cx);
    let previews = answer_except(&mut helm, cx, |command| {
        command.path.ends_with("checkout-preview")
    });
    assert_eq!(previews.len(), 0, "no preview is asked of the host");
    assert!(
        cx.debug_bounds("launcher-preview-environment").is_some(),
        "the checkout is said to be cloned inside the new environment"
    );
    assert_eq!(
        name_of(cx, "launcher-preview-message").as_deref(),
        Some("Cloned inside the new environment once it starts"),
    );
    let lifetime = "Creates a new folder named after the session inside the new container or sandbox. Deleting its last session removes it permanently.";
    assert_eq!(name_of(cx, lifetime).as_deref(), Some(lifetime));
    assert!(name_of(cx, "Creates a new folder named after the session. It moves to the trash when its last session is deleted.").is_none());
}

/// The folder field is its own text input, which follows the draft only when an edit syncs it; a Runs on edit that did
/// not sync it once left the field and the launch on two different folders, so the user saw one and launched in the
/// other. Specified: with a folder typed on Existing host, New container shows its home, and leaving it again for the
/// same host brings the typed folder back, in the draft and in the field (R-QNDMB).
#[gpui::test]
fn leaving_new_container_shows_the_drafts_folder_in_the_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    answer_except(&mut helm, cx, |_| false);
    click_in_body(cx, "launcher-folder");
    keys(cx, "/ s r c");
    let typed = draft(cx).folder.value().clone();
    assert_ne!(
        typed, "~",
        "the premise: a folder other than home was typed"
    );
    assert_eq!(folder_field(cx), typed, "the premise: the field shows it");
    pick_host_menu_row(cx, "launcher-host-option-New container");
    assert!(
        draft(cx).target.is_some(),
        "the premise: New container is chosen"
    );
    assert_eq!(
        name_of(cx, "launcher-folder-held").as_deref(),
        Some("~"),
        "the container's home, meanwhile"
    );
    pick_host_menu_row(cx, "launcher-host-option-1");
    let left = draft(cx);
    assert_eq!(left.target, None, "the premise: back on Existing host");
    assert_eq!(left.folder.value(), &typed, "the typed folder is back");
    assert_eq!(folder_field(cx), typed, "and the field shows it");
}

/// The text the folder field holds.
fn folder_field(cx: &mut gpui::VisualTestContext) -> String {
    read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string())
}

/// `web` on host1's recipe place as the helm lists it, `ready` there or not, building nothing, with no reason.
fn web_place(ready: bool) -> RecipePlaceView {
    RecipePlaceView {
        creation: vec![super::environment_tests::container_proposal(
            "web", 1, ready,
        )],
        details: farhelm_proto::RecipePlaceDetails::Podman {
            changed_since_built: false,
            claude_version: None,
            codex_version: None,
        },
        recipe: "web".into(),
        place: Place::PodmanHost(1),
        ready,
        building: false,
        reason: None,
        unavailable_reason: None,
        duplicate_identity: None,
        built_at: None,
        prepared_at: None,
        step: None,
        cleanup_pending: false,
    }
}

/// Push `view` as the only recipe place there is, and draw what follows from it.
fn push_place(helm: &mut FakeHelm, cx: &mut gpui::VisualTestContext, view: RecipePlaceView) {
    let key = RecipePlaceView::key(&view.recipe, view.place);
    helm.push(CollectionChanges {
        collection: Collection::RecipePlaces,
        meta: meta(&[key.as_str()]),
        upsert: vec![KeyedEntry {
            key,
            value: serde_json::to_value(view).unwrap(),
        }],
        remove: Vec::new(),
    });
    test_support::settle(cx);
}

/// The recipe places collection with no rows, for the helm's first snapshot. Without it there the launcher has had no
/// answer about any recipe, and pushes to it are ignored ([`window_with_more`]).
fn no_places(availability: Availability) -> CollectionState {
    let mut meta = meta(&[]);
    meta.availability = availability;
    CollectionState {
        collection: Collection::RecipePlaces,
        meta,
        entries: Vec::new(),
    }
}

/// The HTTP fixture has a recheck in flight. Let build status speak unless the test deliberately
/// pushes another check.
fn hosts_after_check() -> CollectionState {
    let mut hosts = fixture_hosts(&[0, 1, 2]);
    hosts.entries[0].value["container_check"]["refreshing"] = json!(false);
    hosts
}

/// Both catalog and place read failures use warning ink even though they share the quiet status line.
fn note_warns(cx: &mut gpui::VisualTestContext) -> bool {
    super::view_tests::read(cx, |launcher, _, cx| {
        let palette = crate::theme::palette(cx);
        let target = launcher.draft.target.as_ref().expect("a new container");
        let (_, ink) = launcher
            .place_note_words(target, palette, cx)
            .expect("a note");
        ink == palette.warn
    })
}

/// New container chosen on host1 in a launcher on host1 to host3, with `more` in the helm's first snapshot.
fn new_container(
    cx: &mut TestAppContext,
    more: Vec<CollectionState>,
) -> (FakeHelm, &mut gpui::VisualTestContext) {
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        hosts_after_check(),
        plain_preferences(),
        more,
    );
    answer_except(&mut helm, cx, |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New container");
    (helm, cx)
}

/// The holder's display name would split a plain message across two lines. The launcher has to
/// handle it as one host value even when the ID itself looks like escape notation.
fn duplicate(identity: &str) -> DuplicateIdentityRefusal {
    DuplicateIdentityRefusal {
        identity: identity.into(),
        holder_name: Some("אב\none".into()),
        surface: DuplicateIdentitySurface::ContainerCheck,
    }
}

/// The place and the host can arrive separately. Show the place's literal escape spelling until
/// the host reports a space instead. The conflict already rules out Launch before a Podman check,
/// and the refusal must show the same ID as the note.
#[gpui::test]
fn duplicate_checks_use_the_raw_id_in_the_note_and_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_container(cx, vec![no_places(Availability::Available)]);
    assert_eq!(draft(cx).target.unwrap().place(), Place::PodmanHost(1));
    push_place(
        &mut helm,
        cx,
        RecipePlaceView {
            duplicate_identity: Some(duplicate("prod<U+0020>1")),
            unavailable_reason: Some("plain refusal".into()),
            ..web_place(false)
        },
    );
    let note = name_of(cx, "launcher-place-note").unwrap();
    assert!(note.contains("prod<U+003C>U+0020>1"), "{note}");

    let mut hosts = hosts_after_check();
    let check = &mut hosts.entries[0].value["container_check"];
    assert_eq!(check["usable"], json!(true));
    check["checked_at"] = json!(null);
    check["usable"] = json!(false);
    check["reason"] = json!("plain refusal for prod<U+0020>1");
    check["duplicate_identity"] = json!(duplicate("prod 1"));
    helm.push(CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    settle(cx);
    let note = name_of(cx, "launcher-place-note").unwrap();
    assert!(note.contains("prod<U+0020>1"), "{note}");
    assert!(note.contains("אב<U+000A>one"), "{note}");
    assert!(note.contains("Hosts panel"), "{note}");
    assert!(
        !note.contains("<U+003C>U+") && !note.contains('\n'),
        "{note}"
    );
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        name_of(cx, "launcher-refusal"),
        Some(format!("Not launched. {note}"))
    );
}

/// A conflict discovered after the press comes back in the create reply. The reopened launcher
/// must explain that refusal even while its last host list still says the host is usable. Check
/// the painted text too, since the spoken words alone can't tell us whether the values were isolated.
#[gpui::test]
fn a_duplicate_on_container_admission_reaches_the_open_launcher(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_with(
        cx,
        container_draft(),
        hosts_after_check(),
        plain_preferences(),
    );
    answer_except(&mut helm, cx, |_| false);
    assert_eq!(draft(cx).target.unwrap().place(), Place::PodmanHost(1));
    test_support::click(cx, "launcher-launch");
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == "/api/environment-sessions"
    });
    let [create] = &sent[..] else {
        panic!("expected one container launch, got {sent:?}");
    };
    helm.reply_duplicate(
        create.id,
        409,
        vec![],
        Some(json!("plain refusal for prod<U+0020>1")),
        duplicate("prod 1"),
    );
    settle(cx);
    let refusal = name_of(cx, "launcher-refusal").unwrap();
    assert!(refusal.starts_with("Not launched. "), "{refusal}");
    assert!(refusal.contains("prod<U+0020>1"), "{refusal}");
    assert!(refusal.contains("אב<U+000A>one"), "{refusal}");
    assert!(!refusal.contains("<U+003C>U+"), "{refusal}");
    let frame = test_support::frame(cx);
    for value in ["prod<U+0020>1", "אב<U+000A>one"] {
        assert!(
            frame
                .iter()
                .flat_map(|node| &node.texts)
                .any(|line| crate::host_text::tests::paints_isolated(&line.text, value)),
            "expected {value} in its own isolate"
        );
    }
}

/// R-2D97P: the note under Container host is what tells a user whether Launch takes seconds or minutes, and "Checking
/// build status…" promises that the answer is coming. It used to stay up for good for a recipe the host doesn't offer.
/// Specified: with `web` chosen on host1, the note says "Checking build status…" while the helm has sent no places, and
/// "This recipe isn't available on host1" when it has sent them without `web` there; then "Builds on first launch here (a
/// few minutes)" for a place with nothing built and nothing building; "Ready on host1" once it is ready; and a failed
/// Rebuild's reason instead of that, though the previous image is still ready. The visible and spoken
/// note keep the error and the explanation of what happens next on separate lines.
#[gpui::test]
fn the_note_follows_the_recipe_place(cx: &mut TestAppContext) {
    let mut unanswered = cx.new_app();
    let (_helm, unanswered) = new_container(&mut unanswered, Vec::new());
    assert_eq!(
        name_of(unanswered, "launcher-place-note").as_deref(),
        Some("Checking build status…")
    );
    let (mut helm, cx) = new_container(cx, vec![no_places(Availability::Available)]);
    assert_eq!(
        name_of(cx, "launcher-place-note").as_deref(),
        Some("This recipe isn't available on host1")
    );
    push_place(&mut helm, cx, web_place(false));
    assert_eq!(
        name_of(cx, "launcher-place-note").as_deref(),
        Some("Builds on first launch here (a few minutes)")
    );
    push_place(&mut helm, cx, web_place(true));
    assert_eq!(
        name_of(cx, "launcher-place-note").as_deref(),
        Some("Ready on host1")
    );
    const FAILED: &str = "Rebuild failed: no such package.\nNew sessions use the previous image.";
    push_place(
        &mut helm,
        cx,
        RecipePlaceView {
            reason: Some(FAILED.into()),
            ..web_place(true)
        },
    );
    assert_eq!(name_of(cx, "launcher-place-note").as_deref(), Some(FAILED));
    let painted = crate::session_list::tests::painted(&test_support::frame(cx)).join("\n");
    assert!(painted.contains(FAILED), "{painted}");
}

/// A failed read says nothing about the recipe, so it must neither look like an answer still to come nor claim that the
/// recipe is missing (R-YAEY1). Specified: a first read that failed gives the failure's reason, and so does a failed
/// read after one that found no status for `web` on host1. Once `web` has been read ready there, a failed read, which
/// keeps the rows it had, leaves "Ready on host1". The failure is in the warning color and the rest is not (R-QXVGM).
#[gpui::test]
fn the_note_gives_the_reason_when_build_status_cannot_be_read(cx: &mut TestAppContext) {
    const UNREADABLE: &str = "Couldn't load build status: the database is locked";
    let failed = || Availability::Unavailable {
        error: "the database is locked".into(),
    };
    let note = |cx: &mut gpui::VisualTestContext| {
        let shown = name_of(cx, "launcher-place-note");
        let warns = note_warns(cx);
        assert_eq!(
            warns,
            shown.as_deref() == Some(UNREADABLE),
            "{shown:?}: the ink"
        );
        shown
    };
    let mut unread = cx.new_app();
    let (_helm, unread) = new_container(&mut unread, vec![no_places(failed())]);
    assert_eq!(note(unread).as_deref(), Some(UNREADABLE));

    let (mut helm, cx) = new_container(cx, vec![no_places(Availability::Available)]);
    let fail = |cx: &mut gpui::VisualTestContext, helm: &mut FakeHelm, kept: &[&str]| {
        let mut meta = meta(kept);
        meta.availability = failed();
        helm.push(CollectionChanges {
            collection: Collection::RecipePlaces,
            meta,
            upsert: Vec::new(),
            remove: Vec::new(),
        });
        settle(cx);
    };
    assert_eq!(
        note(cx).as_deref(),
        Some("This recipe isn't available on host1"),
        "the premise: a read without a status for web"
    );
    fail(cx, &mut helm, &[]);
    assert_eq!(note(cx).as_deref(), Some(UNREADABLE));
    push_web_base(&mut helm, cx, false);
    assert_eq!(note(cx).as_deref(), Some(UNREADABLE));
    push_web_base(&mut helm, cx, true);
    assert_eq!(note(cx).as_deref(), Some(UNREADABLE));

    push_place(&mut helm, cx, web_place(true));
    assert_eq!(note(cx).as_deref(), Some("Ready on host1"));
    let web = RecipePlaceView::key("web", Place::PodmanHost(1));
    fail(cx, &mut helm, &[web.as_str()]);
    assert_eq!(note(cx).as_deref(), Some("Ready on host1"));
}

/// Change just the catalog under an open launcher. In particular, don't send a fresh place row that
/// could conceal a stale promise from the previous base.
fn push_web_base(helm: &mut FakeHelm, cx: &mut gpui::VisualTestContext, supported: bool) {
    let mut catalog = super::environment_launch_tests::catalog();
    if !supported {
        catalog.entries[0].value["base"] = json!({"kind": "image", "image": "ubuntu"});
    }
    helm.push(CollectionChanges {
        collection: catalog.collection,
        meta: catalog.meta,
        upsert: catalog.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(draft(cx).target.expect("still chosen").recipe(), "web");
}

/// A saved image can outlive the base it was built from. The accessible status must give the same
/// refusal as Launch for every old outcome, then recover that exact history when the base works again.
#[gpui::test]
fn the_current_base_takes_precedence_over_container_history(cx: &mut TestAppContext) {
    let (mut helm, cx) = new_container(cx, vec![no_places(Availability::Available)]);
    let note = |cx: &mut gpui::VisualTestContext| name_of(cx, "launcher-place-note").unwrap();
    let refusal = "This recipe's base cannot run as a container";
    assert_eq!(note(cx), "This recipe isn't available on host1");
    push_web_base(&mut helm, cx, false);
    assert_eq!(note(cx), refusal);
    push_web_base(&mut helm, cx, true);

    let changed = RecipePlaceView {
        details: farhelm_proto::RecipePlaceDetails::Podman {
            changed_since_built: true,
            claude_version: None,
            codex_version: None,
        },
        ..web_place(true)
    };
    for (row, expected) in [
        (web_place(true), "Ready on host1"),
        (
            web_place(false),
            "Builds on first launch here (a few minutes)",
        ),
        (
            RecipePlaceView {
                reason: Some("Rebuild failed".into()),
                ..web_place(true)
            },
            "Rebuild failed",
        ),
        (
            RecipePlaceView {
                reason: Some("Build interrupted".into()),
                ..web_place(false)
            },
            "Build interrupted",
        ),
        (
            changed,
            "Ready on host1 · Changed since this image was built; rebuild to apply",
        ),
    ] {
        push_place(&mut helm, cx, row);
        assert_eq!(note(cx), expected);
        push_web_base(&mut helm, cx, false);
        assert_eq!(note(cx), refusal);
        push_web_base(&mut helm, cx, true);
        assert_eq!(note(cx), expected);
    }

    // A failed refresh keeps the changed image above. A host recheck keeps the edit warning only
    // while the current base still works on the previously usable host.
    let key = RecipePlaceView::key("web", Place::PodmanHost(1));
    let mut retained = meta(&[key.as_str()]);
    retained.availability = Availability::Unavailable {
        error: "refresh failed".into(),
    };
    helm.push(CollectionChanges {
        collection: Collection::RecipePlaces,
        meta: retained,
        upsert: vec![],
        remove: vec![],
    });
    settle(cx);
    push_web_base(&mut helm, cx, false);
    assert_eq!(note(cx), refusal);
    push_host1_check(&mut helm, cx, None, 2, true, false);
    assert_eq!(note(cx), "Checking container host…");
    push_web_base(&mut helm, cx, true);
    assert_eq!(
        note(cx),
        "Checking container host… · Changed since this image was built; rebuild to apply"
    );
    push_host1_check(&mut helm, cx, None, 3, false, false);
    assert_eq!(
        note(cx),
        "Ready on host1 · Changed since this image was built; rebuild to apply"
    );
}

/// A place can arrive before the catalog or survive a failed catalog read. Only an available catalog
/// listing the selected recipe can make the host's Ready status meaningful.
#[gpui::test]
fn a_ready_place_needs_a_current_recipe(cx: &mut TestAppContext) {
    let (mut helm, cx) = super::environment_launch_tests::window_with_only(
        cx,
        container_draft(),
        hosts_after_check(),
        plain_preferences(),
        vec![no_places(Availability::Available)],
    );
    answer_except(&mut helm, cx, |_| false);
    push_place(&mut helm, cx, web_place(true));
    assert_eq!(
        name_of(cx, "launcher-place-note").as_deref(),
        Some("Loading recipes…")
    );

    let mut other = cx.cx.new_app();
    let (mut helm, cx) = new_container(&mut other, vec![no_places(Availability::Available)]);
    push_place(&mut helm, cx, web_place(true));
    assert_eq!(
        name_of(cx, "launcher-place-note").as_deref(),
        Some("Ready on host1")
    );
    let mut failed = meta(&["web"]);
    failed.availability = Availability::Unavailable {
        error: "read failed".into(),
    };
    for (meta, remove, expected, warns) in [
        (failed, vec![], "Couldn't load recipes: read failed", true),
        (
            meta(&[]),
            vec!["web".into()],
            "The selected recipe is unavailable",
            false,
        ),
    ] {
        helm.push(CollectionChanges {
            collection: Collection::Recipes,
            meta,
            upsert: vec![],
            remove,
        });
        settle(cx);
        assert_eq!(
            name_of(cx, "launcher-place-note").as_deref(),
            Some(expected)
        );
        assert_eq!(note_warns(cx), warns);
    }
}

/// Loading and failed reads do not imply an empty account. The popup still
/// opens and explains why it cannot offer a recipe, including on keyboard use.
#[gpui::test]
fn recipe_popup_distinguishes_pending_and_failed_reads(cx: &mut TestAppContext) {
    for failed in [false, true] {
        let mut app = cx.new_app();
        let mut more = vec![];
        if failed {
            let mut state = super::environment_launch_tests::catalog();
            state.meta.availability = Availability::Unavailable {
                error: "read failed".into(),
            };
            more.push(state);
        }
        let (mut helm, cx) = super::environment_launch_tests::window_with_only(
            &mut app,
            command_draft(),
            hosts_after_check(),
            plain_preferences(),
            more,
        );
        answer_except(&mut helm, cx, |_| false);
        pick_host_menu_row(cx, "launcher-host-option-New container");
        assert_eq!(name_of(cx, "launcher-empty-recipes"), None);
        test_support::click(cx, "launcher-recipe");
        for key in ["space", "down", "up"] {
            let row = name_of(cx, "launcher-recipe-option-").unwrap_or_default();
            assert!(
                row.contains(if failed {
                    "Couldn't load recipes"
                } else {
                    "Loading recipes"
                }),
                "{row}"
            );
            keys(cx, "escape");
            assert_eq!(name_of(cx, "launcher-recipe-option-"), None);
            keys(cx, key);
        }
        assert!(name_of(cx, "launcher-recipe-option-").is_some());
    }
}

/// With no recipe there is no build to report, but why the host can't be used still matters (R-CWJ7Q). Specified: with
/// an empty catalog, New container on host1 shows no note; once host1's Podman check fails, the note gives that reason.
#[gpui::test]
fn without_a_recipe_the_note_gives_only_the_hosts_reason(cx: &mut TestAppContext) {
    const BROKEN: &str = "Podman is not installed on this host";
    let no_recipes = CollectionState {
        collection: Collection::Recipes,
        meta: meta(&[]),
        entries: Vec::new(),
    };
    let listed = no_places(Availability::Available);
    let (mut helm, cx) = new_container(cx, vec![no_recipes, listed]);
    let target = draft(cx).target.expect("a new container is chosen");
    assert_eq!(
        (target.recipe(), target.place()),
        ("", Place::PodmanHost(1))
    );
    assert_eq!(name_of(cx, "launcher-place-note"), None);
    assert!(
        name_of(cx, "launcher-empty-recipes")
            .is_some_and(|text| text.contains("Software and credentials"))
    );
    assert_eq!(
        name_of(cx, "launcher-open-recipes").as_deref(),
        Some("Open Settings → Recipes")
    );
    test_support::click(cx, "launcher-recipe");
    assert!(
        name_of(cx, "launcher-recipe-option-").is_some_and(|text| text.contains("No recipes yet"))
    );
    keys(cx, "escape");
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        name_of(cx, "launcher-refusal-fix").as_deref(),
        Some("Open Settings → Recipes")
    );

    let mut hosts = fixture_hosts(&[0, 1, 2]);
    let check = &mut hosts.entries[0].value["container_check"];
    check["usable"] = json!(false);
    check["reason"] = json!(BROKEN);
    helm.push(CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert_eq!(name_of(cx, "launcher-place-note").as_deref(), Some(BROKEN));
}

/// A host whose Podman check fails while it prepares a recipe has two things to say, and the user needs both: the work
/// they wait for is under way, and a launch there will be refused (R-CWJ7Q). Specified: with `web` being prepared on
/// host1 and its image outdated, the note says only "Preparing…". Once host1's Podman check fails, the note gives the
/// check's reason after it, once, also when the recipe's place repeats that reason. A place that names a reason its host
/// does not have gives its own. A change to an incompatible base must not hide work or host refusals.
#[gpui::test]
fn the_note_gives_a_running_preparation_before_why_the_host_is_unusable(cx: &mut TestAppContext) {
    const OLD: &str = "Preparation is more than 24 hours old. It runs again at next launch";
    const REFUSAL: &str = "Podman is not installed on this host";
    let places = CollectionState {
        collection: Collection::RecipePlaces,
        meta: meta(&[]),
        entries: Vec::new(),
    };
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
        vec![places],
    );
    answer_except(&mut helm, cx, |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New container");
    let preparing = |unavailable: Option<&str>| RecipePlaceView {
        building: true,
        reason: Some(OLD.into()),
        unavailable_reason: unavailable.map(Into::into),
        ..web_place(false)
    };
    let note = |cx: &mut gpui::VisualTestContext| name_of(cx, "launcher-place-note");
    // Even a base that can no longer launch must not hide ongoing work or either host refusal.
    push_web_base(&mut helm, cx, false);
    push_place(
        &mut helm,
        cx,
        RecipePlaceView {
            unavailable_reason: Some("the place's own reason".into()),
            ..web_place(true)
        },
    );
    assert_eq!(note(cx).as_deref(), Some("the place's own reason"));
    push_place(&mut helm, cx, preparing(None));
    assert_eq!(note(cx).as_deref(), Some("Preparing…"));

    push_place(&mut helm, cx, preparing(Some("the place's own reason")));
    assert_eq!(
        note(cx).as_deref(),
        Some("Preparing… · the place's own reason")
    );

    let mut hosts = fixture_hosts(&[0, 1, 2]);
    let check = &mut hosts.entries[0].value["container_check"];
    check["usable"] = json!(false);
    check["reason"] = json!(REFUSAL);
    helm.push(CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    test_support::settle(cx);
    push_place(&mut helm, cx, web_place(true));
    assert_eq!(note(cx).as_deref(), Some(REFUSAL));
    push_place(&mut helm, cx, preparing(None));
    assert_eq!(note(cx), Some(format!("Preparing… · {REFUSAL}")));
    push_web_base(&mut helm, cx, true);
    for unavailable in [None, Some(REFUSAL), Some("the place's own reason")] {
        push_place(&mut helm, cx, preparing(unavailable));
        assert_eq!(note(cx), Some(format!("Preparing… · {REFUSAL}")));
    }
}

/// R-1Q83D: an edit to a recipe reaches no container until its image is rebuilt, and the launcher is where a user would
/// otherwise start one believing the new packages are in it. Specified: with `web` changed since host1's image was
/// built, the note says so after "Ready on host1", an old image, unfinished work or a failed rebuild, and Launch
/// can still be pressed. While the recipe builds there, or host1 cannot be used, the note says that instead, and a build
/// that replaces an old image is no exception, although the helm still sends the old image's text.
#[gpui::test]
fn the_note_says_when_the_recipe_changed_since_its_image_was_built(cx: &mut TestAppContext) {
    let places = CollectionState {
        collection: Collection::RecipePlaces,
        meta: meta(&[]),
        entries: Vec::new(),
    };
    let (mut helm, cx) = window_with_more(
        cx,
        command_draft(),
        hosts_after_check(),
        plain_preferences(),
        vec![places],
    );
    answer_except(&mut helm, cx, |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New container");
    let changed = || RecipePlaceView {
        details: farhelm_proto::RecipePlaceDetails::Podman {
            changed_since_built: true,
            claude_version: None,
            codex_version: None,
        },
        ..web_place(true)
    };
    const OLD: &str = "Preparation is more than 24 hours old. It runs again at next launch";
    const FAILED: &str = "Rebuild failed: no such package. New sessions use the previous image.";
    const CHANGED: &str = "Changed since this image was built; rebuild to apply";
    for (view, note, usable) in [
        (changed(), format!("Ready on host1 · {CHANGED}"), true),
        (
            RecipePlaceView {
                reason: Some("Build interrupted".into()),
                ..web_place(false)
            },
            "Build interrupted".into(),
            true,
        ),
        (
            RecipePlaceView {
                ready: false,
                built_at: Some(1_700_000_000),
                reason: Some("Preparation incomplete".into()),
                ..changed()
            },
            format!("Preparation incomplete · {CHANGED}"),
            true,
        ),
        (
            RecipePlaceView {
                built_at: Some(1_700_000_000),
                prepared_at: Some(1_700_000_001),
                reason: Some("Rebuild interrupted. New sessions use the previous image".into()),
                ..changed()
            },
            format!("Rebuild interrupted. New sessions use the previous image · {CHANGED}"),
            true,
        ),
        (
            RecipePlaceView {
                ready: false,
                reason: Some(OLD.into()),
                ..changed()
            },
            format!("{OLD} · {CHANGED}"),
            true,
        ),
        (
            RecipePlaceView {
                reason: Some(FAILED.into()),
                ..changed()
            },
            format!("{FAILED} · {CHANGED}"),
            true,
        ),
        (
            RecipePlaceView {
                building: true,
                ..changed()
            },
            "Preparing…".into(),
            false,
        ),
        (
            RecipePlaceView {
                ready: false,
                building: true,
                reason: Some(OLD.into()),
                ..changed()
            },
            "Preparing…".into(),
            false,
        ),
        (
            RecipePlaceView {
                unavailable_reason: Some("Podman is not installed".into()),
                reason: Some("Rebuild interrupted".into()),
                ..changed()
            },
            "Podman is not installed".into(),
            false,
        ),
    ] {
        push_place(&mut helm, cx, view);
        assert_eq!(name_of(cx, "launcher-place-note"), Some(note.clone()));
        if usable {
            assert_eq!(takes_press(cx, "launcher-launch"), Some(true), "{note}");
        }
    }
}

/// A note about a host that is gone would describe a build that can't happen; the old
/// `PlacementPicker` drew none without a listed place. Specified: with New container on host1, once the registry stops
/// listing host1 the Container host select stays, keeping host1 as the chosen place, and no build note is drawn.
/// Launch says why it cannot start. Pressing the retained New container segment keeps that refusal visible, because
/// the shared picker sends no edit for a press on a chosen segment with nowhere to enter, so nothing reaches the
/// launcher's edit handler, which clears the refusal.
#[gpui::test]
fn no_note_once_the_container_host_is_gone(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    answer_except(&mut helm, cx, |_| false);
    pick_host_menu_row(cx, "launcher-host-option-New container");
    assert!(
        name_of(cx, "launcher-place-note").is_some(),
        "the premise: the note is drawn while host1 is listed"
    );
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["2", "3"]),
        upsert: Vec::new(),
        remove: vec!["1".into()],
    });
    test_support::settle(cx);
    assert_eq!(
        draft(cx).target.map(|target| target.place()),
        Some(Place::PodmanHost(1)),
        "the premise: host1 is still the chosen place"
    );
    assert!(
        name_of(cx, "launcher-container-host").is_some(),
        "the premise: the Container host select is still drawn"
    );
    assert_eq!(name_of(cx, "launcher-place-note"), None);

    test_support::click(cx, "launcher-launch");
    let refusal = name_of(cx, "launcher-refusal").expect("the missing host prevents launch");
    pick_host_menu_row(cx, "launcher-host-option-New container");
    assert_eq!(name_of(cx, "launcher-refusal"), Some(refusal));
}

/// R-VB8K5: Save as template checks an environment that Clone or New filled in only once the user picks it, also when
/// that is what the launcher already shows. The menu and the selects would otherwise swallow such a pick, since it
/// changes nothing on screen, and a refused launch must keep its refusal for the same reason. Specified: on a launcher
/// opened with a container of `web` on host1 filled in, picking New container, `web` or host1 again each make it the
/// user's choice and leave the placement and the refusal on show alone.
#[gpui::test]
fn picking_the_filled_in_environment_again_makes_it_the_users_choice(cx: &mut TestAppContext) {
    let mut seeded = command_draft();
    seeded.edit_command(String::new());
    seeded.seed_target(LaunchTarget::Environment {
        recipe: "web".into(),
        place: Place::PodmanHost(1),
    });
    let target = seeded.target.clone();
    let hosts = fixture_hosts(&[0, 1, 2]);
    let (mut helm, cx) = window_with(cx, seeded, hosts, plain_preferences());
    answer_except(&mut helm, cx, |_| false);
    test_support::click(cx, "launcher-launch");
    let refusal = name_of(cx, "launcher-refusal").expect("an empty command cannot launch");
    for (control, option) in [
        ("launcher-host", "launcher-host-option-New container"),
        ("launcher-recipe", "launcher-recipe-option-web"),
        (
            "launcher-container-host",
            "launcher-container-host-option-1",
        ),
    ] {
        edit_draft(cx, |draft| draft.environment_chosen = false);
        assert!(
            !draft(cx).environment_chosen,
            "the premise, before {option}"
        );
        click_in_body(cx, control);
        test_support::click(cx, option);
        let picked = draft(cx);
        assert!(picked.environment_chosen, "{option}");
        assert_eq!(picked.target, target, "{option}");
        assert_eq!(
            name_of(cx, "launcher-refusal"),
            Some(refusal.clone()),
            "{option}"
        );
    }
}

/// Why the last row taken from the composer search changed nothing, as the line above the box says it.
fn refusal(cx: &mut gpui::VisualTestContext) -> Option<String> {
    name_of(cx, "launcher-search-refusal")
}

/// R-GMYWK: a new container's folder destinations "use its home without Browse or recents"; and R-RHA5A: a recent setup
/// carries its place. The composer search's folder rows come from the existing host's history, so taking one in New
/// container would move the folder off the home or browse a machine that does not exist yet, while a recent setup
/// filled in place would launch in the container without its folder. Specified: in New container, a saved folder, a
/// typed path and Browse taken from the search each change nothing and say why above the box in the old search's words;
/// a recent setup taken from it goes back to Existing host with the setup's folder.
#[gpui::test]
fn new_container_refuses_folder_rows_and_takes_recent_setups_back_to_their_host(
    cx: &mut TestAppContext,
) {
    let mut answer = history(vec![launched(
        "/tmp",
        &chosen(LaunchHarness::Codex, None, None, None),
    )]);
    answer["folders"] = serde_json::json!([{
        "host": 1,
        "canonical_cwd": "/srv/project",
        "canonical_proven": true,
        "display_cwd": "/srv/project",
        "created_at": 1,
        "creation_seq": null,
    }]);
    let (mut helm, cx) = window(cx);
    answer_history(&mut helm, cx, &answer);
    pick_host_menu_row(cx, "launcher-host-option-New container");
    let before = draft(cx);
    assert!(
        before.target.is_some(),
        "the premise: New container is chosen"
    );
    let fixed = "New containers and sandboxes always start in their home folder.";

    test_support::click(cx, "launcher-search-row");
    cx.simulate_input("folder:project");
    settle(cx);
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("Use this path: /srv/project"),
        "the premise: the saved folder is offered"
    );
    keys(cx, "enter");
    assert_eq!(refusal(cx).as_deref(), Some(fixed));
    assert_eq!(draft(cx), before, "the saved folder changed nothing");

    for _ in 0.."folder:project".len() {
        keys(cx, "backspace");
    }
    cx.simulate_input("folder:/srv/other");
    settle(cx);
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("Use this path: /srv/other"),
        "the premise: the typed path is offered first"
    );
    assert_eq!(
        option_name(cx, 1).as_deref(),
        Some("Browse this path: /srv/other"),
        "the premise: and its Browse after it"
    );
    keys(cx, "enter");
    assert_eq!(refusal(cx).as_deref(), Some(fixed));
    assert_eq!(draft(cx), before, "the typed path changed nothing");
    // Enter reopens the closed results, and Down moves to Browse.
    keys(cx, "enter down enter");
    assert_eq!(
        refusal(cx).as_deref(),
        Some("You can't browse folders in a new container or sandbox before it starts.")
    );
    assert_eq!(draft(cx), before, "Browse changed nothing");

    for _ in 0.."folder:/srv/other".len() {
        keys(cx, "backspace");
    }
    cx.simulate_input("recent:");
    settle(cx);
    assert!(
        option_name(cx, 0).is_some_and(|name| name.starts_with("Recent setup: /tmp")),
        "the premise: the existing host's setup is offered"
    );
    keys(cx, "enter");
    let taken = draft(cx);
    assert_eq!(taken.target, None, "the setup went back to Existing host");
    assert_eq!(taken.folder.value(), "/tmp", "with the setup's folder");
}

// ---- A container host that may end sessions at logout --------------------------------------------------------------

/// Push host1 as the fixture has it, usable, with `command` as the lingering command of its check.
fn push_host1_lingering(
    helm: &mut FakeHelm,
    cx: &mut gpui::VisualTestContext,
    command: Option<&str>,
) {
    push_host1_check(
        helm,
        cx,
        command.map(|cmd| (cmd, "shown-account")),
        1,
        false,
        false,
    );
}

/// Push checks with the same wall time, including a check in progress. Only
/// completion of the next check can retire a mismatch, even on a fast host.
fn push_host1_check(
    helm: &mut FakeHelm,
    cx: &mut gpui::VisualTestContext,
    warning: Option<(&str, &str)>,
    check_id: u64,
    refreshing: bool,
    unverified: bool,
) {
    let mut hosts = fixture_hosts(&[0, 1, 2]);
    let check = &mut hosts.entries[0].value["container_check"];
    assert_eq!(check["usable"], json!(true), "premise: host1 is usable");
    check["lingering_command"] = json!(warning.map(|(command, _)| command));
    check["lingering_target"] = json!(warning.map(|(_, target)| target));
    check["check_id"] = json!(check_id);
    check["refreshing"] = json!(refreshing);
    check["lingering_unverified"] = json!(unverified);
    helm.push(CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    // click_in_body sends the press directly. Present the account first,
    // as the shared button requires for both keyboard and pointer presses.
    test_support::show_next_frame(cx);
}

/// Whether the button under `id` takes a press; `None` when it is not drawn. A busy button is drawn and takes none.
fn takes_press(cx: &mut gpui::VisualTestContext, id: &str) -> Option<bool> {
    test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .map(|node| node.flags.click)
}

/// R-8A4M7: the launcher says before launch when sessions on the chosen container host may end at logout, and never
/// stands in the way of launching there. Specified: nothing shows while host1's check carries no command; pushed with
/// one, the warning, its button, what the button covers and the administrator's command show, and Launch still takes a
/// press; host2, which cannot be used, shows none when chosen; back on host1, a press sends one `POST
/// /api/hosts/1/enable-lingering` and nothing else, and with that request out Launch sends its create all the same.
#[gpui::test]
fn the_launcher_warns_about_a_host_that_may_end_sessions_and_still_launches(
    cx: &mut TestAppContext,
) {
    const WARNING: &str = "launcher-lingering-1-warning";
    const ENABLE: &str = "launcher-lingering-1-enable";
    let (mut helm, cx) = window_with(
        cx,
        container_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
    );
    answer_except(&mut helm, cx, |_| false);
    assert!(
        name_of(cx, "launcher-place-note").is_some(),
        "premise: host1 is the chosen container host"
    );
    assert_eq!(name_of(cx, WARNING), None);

    push_host1_lingering(&mut helm, cx, Some("sudo loginctl enable-linger dev"));
    let warning = name_of(cx, WARNING).expect("host1 warns");
    assert!(warning.contains("may end"), "{warning}");
    let scope = name_of(cx, "launcher-lingering-1-scope").expect("the scope is spoken");
    assert!(scope.contains("everything this account runs"), "{scope}");
    let remedy = name_of(cx, "launcher-lingering-1-remedy").expect("the command is spoken");
    assert!(
        remedy.contains("sudo loginctl enable-linger dev"),
        "{remedy}"
    );
    assert_eq!(takes_press(cx, "launcher-launch"), Some(true));
    let unasked = answer_except(&mut helm, cx, |command| {
        command.path.ends_with("/enable-lingering")
    });
    assert_eq!(unasked, [], "showing the warning asks for nothing");

    click_in_body(cx, ENABLE);
    let mut pressed = helm.commands();
    assert_eq!(pressed.len(), 1, "{pressed:?}");
    let enable = pressed.remove(0);
    assert_eq!(enable.method, farhelm_helm_client::Method::Post);
    assert_eq!(enable.path, "/api/hosts/1/enable-lingering");
    assert_eq!(enable.body, Some(json!({"target": "shown-account"})));
    assert_eq!(takes_press(cx, ENABLE), Some(false), "busy while it is out");

    test_support::click(cx, "launcher-launch");
    let launched = helm.commands();
    assert!(
        launched
            .iter()
            .any(|command| command.path == "/api/environment-sessions"),
        "Launch did not wait for the button: {launched:?}"
    );
}

/// A replacement account on the same host keeps the button focused. Enter must wait for that account to be shown.
/// After it works, a second Enter could launch from a nearby choice. On the Agent tab it should reach
/// More options instead, keeping the launch draft (R-8A4M7).
#[gpui::test]
fn the_lingering_button_leaves_focus_in_the_launcher_when_it_goes(cx: &mut TestAppContext) {
    const ENABLE: &str = "launcher-lingering-1-enable";
    let mut agent = container_draft();
    agent.choose_harness(LaunchHarness::Codex, None, None);
    let (mut helm, cx) = window_with(cx, agent, fixture_hosts(&[0, 1, 2]), plain_preferences());
    answer_except(&mut helm, cx, |_| false);
    push_host1_lingering(&mut helm, cx, Some("sudo loginctl enable-linger dev"));
    tab_to_chip(cx, ENABLE);
    test_support::show_next_frame(cx);
    let mut hosts = fixture_hosts(&[0, 1, 2]);
    let check = &mut hosts.entries[0].value["container_check"];
    check["lingering_command"] = json!("sudo loginctl enable-linger replacement");
    check["lingering_target"] = json!("replacement-account");
    check["check_id"] = json!(2);
    helm.push(CollectionChanges {
        collection: hosts.collection,
        meta: hosts.meta,
        upsert: hosts.entries,
        remove: Vec::new(),
    });
    settle(cx);
    assert!(
        name_of(cx, "launcher-lingering-1-remedy")
            .unwrap()
            .contains("replacement")
    );
    assert_eq!(test_support::focused_id(cx).as_deref(), Some(ENABLE));
    // keys() would present the replacement before delivering Enter.
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!(helm.commands(), [], "the new account wasn't shown yet");
    keys(cx, "enter");
    let pressed = answer_except(&mut helm, cx, |command| {
        command.path == "/api/hosts/1/enable-lingering"
    });
    assert_eq!(pressed.len(), 1, "premise: Enter presses it: {pressed:?}");
    assert_eq!(
        pressed[0].body,
        Some(json!({"target":"replacement-account"}))
    );
    helm.reply(pressed[0].id, 204, None);
    test_support::settle(cx);

    push_host1_lingering(&mut helm, cx, None);
    assert_eq!(takes_press(cx, ENABLE), None, "premise: the button went");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("launcher-more-options")
    );
    let before = draft(cx);
    keys(cx, "enter");
    assert_eq!(draft(cx), before);
    let launches = answer_except(&mut helm, cx, |command| {
        command.path == "/api/environment-sessions"
    });
    assert_eq!(launches, []);
}

/// Cover the launcher without moving focus to another control before Settings records the return.
fn cover_with_containers(cx: &mut gpui::VisualTestContext) {
    cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        let opener = cx.focus_handle();
        let section = crate::settings::Section::Containers;
        assert!(crate::settings::open_at(section, &opener, &mark, window, cx).is_some());
    });
    settle(cx);
    assert!(name_of(cx, "settings-heading").is_some());
}

/// Command has no More options. Enter must open the template panel and keep the command, even if
/// Settings held focus when the warning went. Moving on before the push leaves focus alone (R-8A4M7).
#[gpui::test]
fn a_lingering_button_on_command_returns_to_save_as_template(cx: &mut TestAppContext) {
    const ENABLE: &str = "launcher-lingering-1-enable";
    for (covered, moved) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(
            &mut app,
            container_draft(),
            fixture_hosts(&[0, 1, 2]),
            plain_preferences(),
        );
        answer_except(&mut helm, cx, |_| false);
        push_host1_lingering(&mut helm, cx, Some("sudo loginctl enable-linger dev"));
        tab_to_chip(cx, ENABLE);
        if moved {
            tab_to_chip(cx, "launcher-cancel");
        }
        if covered {
            cover_with_containers(cx);
            answer_except(&mut helm, cx, |_| false);
        }
        push_host1_lingering(&mut helm, cx, None);
        if covered {
            assert!(name_of(cx, "settings-heading").is_some());
            keys(cx, "escape");
            answer_except(&mut helm, cx, |_| false);
            assert_eq!(name_of(cx, "settings-heading"), None);
        }
        assert_eq!(takes_press(cx, ENABLE), None);
        if moved {
            assert_eq!(
                test_support::focused_id(cx).as_deref(),
                Some("launcher-cancel")
            );
            continue;
        }
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some("launcher-save-template")
        );
        let before = draft(cx);
        assert!(!read(cx, |launcher, _, _| launcher.save_panel_open()));
        keys(cx, "enter");
        assert!(read(cx, |launcher, _, _| launcher.save_panel_open()));
        assert_eq!(draft(cx), before);
        assert_eq!(helm.commands(), []);
    }
}

/// A batch can switch tabs in the draw that retires a warning, or later while Settings is on top.
/// Search is right when the batch removed the focused control (R-ESBSE). Enter there would
/// launch if the host's push removed it. Once the warning has gone under Settings, a switch
/// to Command needs Save as template even if the batch also leaves the container.
/// The adjacent host selector survives the push, so only a template can remove it.
#[gpui::test]
fn a_template_keeping_the_lingering_host_keeps_enter_off_search(cx: &mut TestAppContext) {
    use super::draft::Tab;
    const ENABLE: &str = "launcher-lingering-1-enable";
    const SELECT: &str = "launcher-container-host";
    for (leave_container, push_first, covered, destination, focused) in [
        (true, false, false, Tab::Agent, ENABLE),
        (false, false, false, Tab::Agent, ENABLE),
        (false, true, false, Tab::Agent, ENABLE),
        (true, true, false, Tab::Agent, ENABLE),
        (true, true, false, Tab::Agent, SELECT),
        (false, true, true, Tab::Agent, SELECT),
        (false, true, true, Tab::Agent, ENABLE),
        (false, true, true, Tab::Command, ENABLE),
        (true, true, true, Tab::Command, ENABLE),
    ] {
        let mut app = cx.new_app();
        let mut start = container_draft();
        if destination == Tab::Command {
            start.choose_harness(LaunchHarness::Codex, None, None);
        }
        let original = start.tab;
        assert_ne!(original, destination);
        let (mut helm, cx) = window_with(
            &mut app,
            start,
            fixture_hosts(&[0, 1, 2]),
            plain_preferences(),
        );
        if !covered {
            answer_except(&mut helm, cx, |_| false);
        }
        push_host1_lingering(&mut helm, cx, Some("sudo loginctl enable-linger dev"));
        assert_eq!(takes_press(cx, ENABLE), Some(true));
        tab_to_chip(cx, focused);
        let apply = move |window: &mut gpui::Window, cx: &mut gpui::App| {
            let launcher = super::entry::open_launcher(window, cx).unwrap();
            launcher.update(cx, |launcher, cx| {
                launcher.apply_batch(
                    move |draft, _, _| {
                        if leave_container {
                            draft.choose_placement(None);
                        }
                        if destination == Tab::Agent {
                            draft.choose_harness(LaunchHarness::Codex, None, None);
                        } else {
                            draft.choose_tab(Tab::Command);
                        }
                        Ok(super::view::BatchApplied {
                            notice: None,
                            note: None,
                            template: Some("example".into()),
                            switched_agent: destination == Tab::Agent,
                            escalation: None,
                            folder_set: false,
                            model_set: false,
                        })
                    },
                    window,
                    cx,
                );
            });
        };
        if covered {
            // The catalog read holds the batch while Settings takes focus. Draw a frame without
            // the warning before replying so the old tab's preference is saved for the return.
            cx.update(apply);
            settle(cx);
            assert_eq!(draft(cx).tab, original);
            assert_eq!(test_support::focused_id(cx).as_deref(), Some(focused));
            cover_with_containers(cx);
            push_host1_lingering(&mut helm, cx, None);
            assert_eq!(takes_press(cx, ENABLE), None);
            answer_except(&mut helm, cx, |_| false);
            assert_eq!(draft(cx).tab, destination);
            assert!(name_of(cx, "settings-heading").is_some());
            keys(cx, "escape");
        } else {
            cx.update(|window, cx| {
                if !push_first {
                    apply(window, cx);
                }
                // Apply the host check directly so no frame can separate it from the batch.
                let hosts = fixture_hosts(&[0, 1, 2]);
                let changes = farhelm_helm_client::collections::decode_changes(CollectionChanges {
                    collection: hosts.collection,
                    meta: hosts.meta,
                    upsert: hosts.entries,
                    remove: Vec::new(),
                })
                .unwrap();
                crate::session::current_store(cx)
                    .unwrap()
                    .update(cx, |store, cx| store.apply(&changes, cx));
                if push_first {
                    // Let the observer name Save as template before the batch switches to Agent.
                    let handle = window.window_handle();
                    cx.defer(move |cx| {
                        handle
                            .update(cx, |_, window, cx| apply(window, cx))
                            .unwrap();
                    });
                }
            });
        }
        settle(cx);
        assert_eq!(takes_press(cx, ENABLE), None);
        assert_eq!(draft(cx).target.is_none(), leave_container);
        if leave_container && (!push_first || focused == SELECT) {
            assert!(super::view_tests::search_focused(cx));
        } else if focused == SELECT {
            assert_eq!(test_support::focused_id(cx).as_deref(), Some(SELECT));
        } else {
            let expected = match destination {
                Tab::Agent => "launcher-more-options",
                Tab::Command => "launcher-save-template",
            };
            assert_eq!(
                test_support::focused_id(cx).as_deref(),
                Some(expected),
                "leave_container={leave_container}, push_first={push_first}, covered={covered}"
            );
        }
    }
}

/// Press in Settings over the launcher. The check triggered by that press
/// reaches a different account and arrives before the refusal. Whether that
/// account has its own warning determines whether a retry is possible.
fn lingering_mismatch<'a>(
    cx: &'a mut TestAppContext,
    replacement: Option<(&str, &str)>,
) -> (FakeHelm, &'a mut gpui::VisualTestContext) {
    let (mut helm, cx) = window_with(
        cx,
        container_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
    );
    answer_except(&mut helm, cx, |_| false);
    cover_with_containers(cx);
    answer_except(&mut helm, cx, |_| false);
    push_host1_check(
        &mut helm,
        cx,
        Some(("sudo loginctl enable-linger dev", "shown-account")),
        4,
        false,
        true,
    );
    for place in ["launcher", "containers"] {
        let warning = name_of(cx, &format!("{place}-lingering-1-warning")).unwrap();
        assert!(
            warning.contains("couldn't check whether the setting changed"),
            "{warning}"
        );
        assert_eq!(
            takes_press(cx, &format!("{place}-lingering-1-enable")),
            Some(true)
        );
    }
    test_support::click(cx, "containers-lingering-1-enable");
    let commands = helm.commands();
    assert_eq!(commands.len(), 1, "{commands:?}");
    assert_eq!(commands[0].body, Some(json!({"target": "shown-account"})));
    push_host1_check(&mut helm, cx, replacement, 5, false, false);
    helm.reply(
        commands[0].id,
        409,
        Some(json!(
            "This host now reaches a different machine or account."
        )),
    );
    settle(cx);
    (helm, cx)
}

/// If the replacement account already lingers, losing both the warning and the
/// answer would look like a successful change. Both surfaces keep that refusal
/// without the button, even across a refresh start, until another check finishes
/// in the same second.
#[gpui::test]
fn both_surfaces_keep_a_lingering_mismatch_until_the_next_check_finishes(cx: &mut TestAppContext) {
    let (mut helm, cx) = lingering_mismatch(cx, None);
    for refreshing in [false, true] {
        if refreshing {
            push_host1_check(&mut helm, cx, None, 5, true, false);
        }
        for place in ["launcher", "containers"] {
            let refusal = name_of(cx, &format!("{place}-lingering-1-refused")).unwrap();
            assert!(
                refusal.contains("different machine or account"),
                "{refusal}"
            );
            for part in ["warning", "enable", "remedy"] {
                assert_eq!(
                    takes_press(cx, &format!("{place}-lingering-1-{part}")),
                    None
                );
            }
        }
    }
    push_host1_check(&mut helm, cx, None, 6, false, false);
    for place in ["launcher", "containers"] {
        assert_eq!(name_of(cx, &format!("{place}-lingering-1-refused")), None);
    }
}

/// A retry for the replacement can reuse a fresh check and fail without
/// starting another. Both surfaces must keep the mismatch during the retry,
/// show both refusals afterwards and retire only the mismatch at the next check.
#[gpui::test]
fn a_lingering_retry_keeps_the_mismatch_alongside_its_own_refusal(cx: &mut TestAppContext) {
    let replacement = Some(("sudo loginctl enable-linger other", "replacement-account"));
    let (mut helm, cx) = lingering_mismatch(cx, replacement);
    let button = "containers-lingering-1-enable";
    assert_eq!(takes_press(cx, button), Some(true));
    assert!(
        name_of(cx, "containers-lingering-1-remedy")
            .unwrap()
            .contains("enable-linger other")
    );
    test_support::click(cx, button);
    let retry = helm.commands();
    assert_eq!(retry.len(), 1, "{retry:?}");
    assert_eq!(retry[0].path, "/api/hosts/1/enable-lingering");
    assert_eq!(
        retry[0].body,
        Some(json!({"target": "replacement-account"}))
    );
    let alerts = [
        "launcher-lingering-1-refused",
        "containers-lingering-1-refused",
    ];
    for id in alerts {
        assert!(
            name_of(cx, id)
                .unwrap()
                .contains("different machine or account"),
            "{id}"
        );
    }
    helm.reply(retry[0].id, 500, Some(json!("Lingering was refused.")));
    settle(cx);
    for id in alerts {
        let words = name_of(cx, id).unwrap();
        assert!(
            words.contains("different machine or account"),
            "{id} {words}"
        );
        assert!(words.contains("Lingering was refused."), "{id} {words}");
    }
    push_host1_check(&mut helm, cx, replacement, 6, false, false);
    for id in alerts {
        let words = name_of(cx, id).unwrap();
        assert!(
            !words.contains("different machine or account"),
            "{id} {words}"
        );
        assert!(words.contains("Lingering was refused."), "{id} {words}");
    }
}

/// Both buttons for a host are one operation (R-KJ5VF). Settings can open over the launcher, and a second request, or a
/// refusal only the other place shows, would leave the user guessing which of the two is true. Specified, for each of
/// the two places as the one pressed: with Settings → Containers open over a launcher on host1, a press sends one
/// request and makes the button in both places busy; a press of Settings' button, the one in front, then sends nothing;
/// a refusal shows in both places; and a push of host1 without the command takes the warning and the refusal away in both.
#[gpui::test]
fn the_launcher_and_settings_share_one_lingering_button(cx: &mut TestAppContext) {
    const PLACES: [&str; 2] = [
        "launcher-lingering-1-enable",
        "containers-lingering-1-enable",
    ];
    for pressed_in_settings in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window_with(
            &mut app,
            container_draft(),
            fixture_hosts(&[0, 1, 2]),
            plain_preferences(),
        );
        answer_except(&mut helm, cx, |_| false);
        push_host1_lingering(&mut helm, cx, Some("sudo loginctl enable-linger dev"));
        // The launcher lies under Settings, so its button is pressed before Settings opens.
        if !pressed_in_settings {
            click_in_body(cx, PLACES[0]);
        }
        cover_with_containers(cx);
        if pressed_in_settings {
            test_support::click(cx, PLACES[1]);
        }
        let enabling = |command: &farhelm_helm_client::fake::FakeCommand| {
            command.path == "/api/hosts/1/enable-lingering"
        };
        let mut out = answer_except(&mut helm, cx, enabling);
        assert_eq!(out.len(), 1, "{out:?}");
        let enable = out.remove(0);
        for id in PLACES {
            assert_eq!(takes_press(cx, id), Some(false), "{id} is busy");
        }
        test_support::click(cx, PLACES[1]);
        assert_eq!(answer_except(&mut helm, cx, enabling), []);

        helm.reply(enable.id, 500, Some(json!("Lingering was refused.")));
        test_support::settle(cx);
        for id in [
            "launcher-lingering-1-refused",
            "containers-lingering-1-refused",
        ] {
            let refused = name_of(cx, id).unwrap_or_else(|| panic!("{id} shows the refusal"));
            assert!(
                refused.contains("Lingering was refused."),
                "{id}: {refused}"
            );
        }
        for id in PLACES {
            assert_eq!(takes_press(cx, id), Some(true), "{id} can be tried again");
        }

        push_host1_lingering(&mut helm, cx, None);
        for place in ["launcher", "containers"] {
            for part in ["warning", "enable", "refused"] {
                let id = format!("{place}-lingering-1-{part}");
                assert_eq!(takes_press(cx, &id), None, "{id} is gone");
            }
        }
    }
}
