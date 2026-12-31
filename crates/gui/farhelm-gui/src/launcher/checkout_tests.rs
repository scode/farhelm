//! Tests of the launcher's managed-checkout destination: the draft's destination edits and the copied-title rule, the
//! launch check and create body for a checkout, the suggestions' rules, and the dialog in the real main view over the
//! helm client's fake (the Where row, the repository field and its list, and the preview with what invalidates it).
//!
//! The oracle is `CONTRACT/checkouts.md`, and the old launcher's behavior at reference commit `24bc0580`
//! (`github_checkout.rs`, the destination parts of `list/create_form.rs`, and `github-checkout-composer.spec.ts`).
//! In the dialog tests the launcher opens on New on host1 (connected on connection 4, installation `identity1`) in
//! `/tmp/retained-folder`, a Command tab draft so that a press can launch; the fake answers only when told.

/// Choosing the already selected mode is activity, but leaves the launch intact.
/// The same folder should still release the approved write and exactly one create.
#[gpui::test]
fn choosing_yolo_again_keeps_the_pending_approval(cx: &mut TestAppContext) {
    let (mut helm, cx, preview, same) = stop_asking_waiting(cx);
    let before = draft(cx);
    click_in_body(cx, "launcher-permissions-YOLO");
    assert_eq!(draft(cx), before);
    helm.reply(preview, 200, Some(same));
    settle(cx);
    let write = take_only_setting_write(&mut helm, cx);
    helm.reply(write, 200, Some(json!({})));
    settle(cx);
    let commands = sent(&mut helm, cx);
    let [create] = &commands[..] else {
        panic!("expected one create, got {commands:?}")
    };
    assert_eq!(create.path, "/api/sessions");
    assert_eq!(create.body.as_ref().unwrap()["cwd"], "/work/bar-1");
}

/// Taking the typed name again changes only who put it there, so the answer still covers the launch (R-Y0FQK).
/// Specified: "Start, and don't ask again on this host" waits for the folder, `name:` takes the same name, and the
/// same folder comes back. The setting is saved once and one session starts, rather than a claim that the settings
/// changed.
#[gpui::test]
fn taking_the_typed_name_again_keeps_the_pending_approval(cx: &mut TestAppContext) {
    let (mut helm, cx, host) = checkout_yolo_question_with(cx, "review", |draft| {
        draft.origins.name = super::draft::TextOrigin::Edited;
    });
    let preview = hold_new_checkout_preview(&mut helm, cx);
    test_support::click(cx, STOP_ASKING);
    assert!(sent(&mut helm, cx).is_empty());
    let typed = draft(cx);
    test_support::click(cx, "launcher-search-row");
    cx.simulate_input("name:review");
    settle(cx);
    test_support::keys(cx, "enter");
    settle(cx);
    let taken = draft(cx);
    assert_ne!(
        taken.origins, typed.origins,
        "the premise: taking the name reloaded the field"
    );
    assert!(
        taken.same_choices(&typed),
        "the premise: nothing else changed"
    );
    let mut same = woken_checkout_reply(&host, "bar-review");
    same["config_revision"] = json!(5);
    helm.reply(preview, 200, Some(same));
    settle(cx);
    let write = take_only_setting_write(&mut helm, cx);
    helm.reply(write, 200, Some(json!({})));
    settle(cx);
    let commands = sent(&mut helm, cx);
    let [create] = &commands[..] else {
        panic!("expected one create, got {commands:?}")
    };
    assert_eq!(create.path, "/api/sessions");
    assert_eq!(create.body.as_ref().unwrap()["cwd"], "/work/bar-review");
}

/// A repeated choice cannot dismiss the saved preference. A failed preview
/// must leave both outcomes visible until an actual edit or launch.
#[gpui::test]
fn choosing_yolo_again_keeps_the_saved_notice(cx: &mut TestAppContext) {
    let (mut helm, cx, _, preview) = saved_with_preview_pending(cx);
    click_in_body(cx, "launcher-permissions-YOLO");
    assert_saved_setting(cx);
    helm.reply(preview, 409, Some(json!("Checkout root unavailable.")));
    settle(cx);
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Checkout root unavailable.")
    );
    assert_saved_setting(cx);
    // The preview no longer owns the answer. The notice still belongs to this draft.
    let before = draft(cx);
    click_in_body(cx, "launcher-permissions-YOLO");
    assert_eq!(draft(cx), before);
    assert_saved_setting(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Checkout root unavailable.")
    );
    assert!(sent(&mut helm, cx).is_empty());
    focus_checkout_prompt(cx);
    test_support::keys(cx, "h");
    assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);
    assert_eq!(shown_refusal(cx), None);
}
use std::time::Duration;

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::launcher::TemplateNameKind;
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, HostStateView, HostView, KeyedEntry,
};
use farhelm_proto::{
    AcceptedGithubPreview, CheckoutPreviewBinding, GithubRepo, LaunchTarget, Place, ProviderKind,
};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::draft::{DestinationKind, LaunchDraft, RunsOn, Tab};
use super::request::{
    Account, CONVERSATION_IN_CHECKOUT, PREVIEW_FAILED, Preview, Recipes, SELECT_REPOSITORY, Target,
    UNVERIFIED_HOST, WAIT_FOR_PREVIEW,
};
use super::view_tests::{
    answer_catalog, click_in_body, draft, fixture_hosts, launcher_on, launcher_with_hosts, name_of,
    option_name, read, recent_name, recent_selected, shown_refusal,
};
use crate::layers;
use crate::test_support::{self, settle};

/// The recipe catalog these tests check against: none read yet, which only a new environment's launch looks at.
static NO_CATALOG: Recipes = Recipes::Loading;

/// The Tensorlake account these tests check against: still being read, which only a new sandbox's launch looks at.
static NO_ACCOUNT: Account = Account::Reading;

fn repo(owner: &str, name: &str) -> GithubRepo {
    GithubRepo {
        owner: owner.into(),
        name: name.into(),
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The draft
// ---------------------------------------------------------------------------------------------------------------------

/// R-RQJD1: "The folder segment deliberately leaves checkout mode and restores the prior editable path", and R-9T3AG:
/// "Empty, invalid or unselected repository input cannot launch", nor fall back to a previous folder. Why: the folder
/// must survive a detour through Managed checkout, while nothing typed into the repository field may stand for a
/// choice. Specified: Managed checkout starts empty with the folder kept aside; typing a valid pair chooses nothing;
/// choosing one sets it and counts the choice; typing again drops it; Folder brings back the folder untouched; choosing
/// the kind already chosen keeps a chosen repository.
#[test]
fn the_destination_switch_keeps_the_folder_and_typed_text_never_chooses() {
    let mut draft = LaunchDraft::new(Some(1), "/tmp/retained-folder".into(), None);
    draft.edit_folder("/tmp/typed".into());
    draft.choose_destination(DestinationKind::Checkout);
    let checkout = draft.checkout.clone().expect("a checkout is chosen");
    assert_eq!((checkout.query.as_str(), checkout.repo), ("", None));
    draft.edit_repository_query("acme/bar".into());
    assert_eq!(
        draft.checkout.as_ref().and_then(|c| c.repo.clone()),
        None,
        "a typed pair is not a choice"
    );
    draft.choose_repository(repo("acme", "bar"));
    let checkout = draft.checkout.clone().unwrap();
    assert_eq!(checkout.repo, Some(repo("acme", "bar")));
    assert_eq!(draft.preview_generation, 1);
    assert_eq!(checkout.field_text(), "acme/bar");
    draft.choose_destination(DestinationKind::Checkout);
    assert_eq!(
        draft.checkout.as_ref().and_then(|c| c.repo.clone()),
        Some(repo("acme", "bar")),
        "choosing the kind already chosen keeps the repository"
    );
    draft.edit_repository_query("acme/ba".into());
    let checkout = draft.checkout.clone().unwrap();
    assert_eq!(
        (checkout.repo, draft.preview_generation),
        (None, 1),
        "typing drops the choice"
    );
    draft.choose_destination(DestinationKind::Folder);
    assert_eq!(draft.checkout, None);
    assert_eq!(
        draft.folder.value(),
        "/tmp/typed",
        "the folder comes back as it was"
    );
}

/// R-CPPQK: "Selecting a folder or editing the ordinary directory returns to an existing-directory launch without
/// changing the agent choice", and choosing a repository again obtains a new preview even for the same one. Specified:
/// a folder picked while a checkout is chosen ends checkout mode with the agent tab untouched; choosing the same
/// repository twice counts twice.
#[test]
fn a_picked_folder_ends_checkout_mode_and_each_choice_counts() {
    let mut draft = LaunchDraft::new(Some(1), "~".into(), None);
    draft.choose_tab(Tab::Command);
    draft.choose_repository(repo("acme", "bar"));
    draft.choose_repository(repo("acme", "bar"));
    assert_eq!(draft.preview_generation, 2);
    draft.edit_folder("/srv".into());
    assert_eq!(draft.destination_kind(), DestinationKind::Folder);
    assert_eq!(draft.folder.value(), "/srv");
    assert_eq!(draft.tab, Tab::Command, "the launch kind stays");
}

/// Restart with holds its destination (R-2YBBH), so nothing may turn it into a checkout, not even the
/// composer search's `gh:` choice. Specified: every destination edit leaves Restart with's draft as it was.
#[test]
fn restart_with_holds_its_destination() {
    let session = super::draft_tests::session(farhelm_proto::SessionLaunch::Command(
        farhelm_proto::CommandLaunch {
            custom_agent: None,
            command: "codex".into(),
            yolo: false,
            agent: Some(farhelm_proto::LaunchHarness::Codex),
            resume: Some("codex resume".into()),
        },
    ));
    let mut draft = LaunchDraft::restart_with("a", &session, Some(1)).expect("offered");
    let before = draft.clone();
    draft.choose_destination(DestinationKind::Checkout);
    draft.edit_repository_query("acme/bar".into());
    draft.choose_repository(repo("acme", "bar"));
    draft.edit_folder("/elsewhere".into());
    assert_eq!(draft, before);
}

/// R-42FHY: "Clone into a different repository, or of a source with no repository, ignores an untouched copied title",
/// and R-6F4CH: choosing Folder again "restores the source's directory and title". Why: a copied title would otherwise
/// name the new checkout's folder after another session without the user asking. Specified: for Clone, an untouched
/// copied title gives an empty checkout name and the field shows it empty, the folder destination shows the title
/// again, and a name the user types is kept; New's typed name is always kept. Replace with never reaches a checkout: it
/// holds the source's folder, so choosing a repository changes nothing.
#[test]
fn a_checkout_ignores_an_untouched_copied_title() {
    let session = super::draft_tests::session(farhelm_proto::SessionLaunch::Command(
        farhelm_proto::CommandLaunch {
            custom_agent: None,
            command: "true".into(),
            yolo: false,
            agent: None,
            resume: None,
        },
    ));
    let mut draft = LaunchDraft::clone_of(&session, Some(1));
    assert!(!session.title.is_empty(), "the premise: a title to copy");
    draft.choose_repository(repo("acme", "bar"));
    assert_eq!(draft.checkout_title(), "", "the copied title is ignored");
    assert_eq!(draft.shown_name(), "");
    draft.choose_destination(DestinationKind::Folder);
    assert_eq!(draft.shown_name(), session.title, "Folder shows it again");
    draft.choose_destination(DestinationKind::Checkout);
    draft.edit_name("Fix parser".into());
    assert_eq!(draft.checkout_title(), "Fix parser", "a typed name is kept");

    let mut replace = LaunchDraft::replace_with("a", &session, Some(1));
    replace.choose_repository(repo("acme", "bar"));
    replace.choose_destination(DestinationKind::Checkout);
    assert_eq!(
        replace.checkout, None,
        "Replace with holds the source's folder"
    );
    assert_eq!(
        replace.shown_name(),
        session.title,
        "and keeps its copied title"
    );
    let mut new = LaunchDraft::new(Some(1), "~".into(), None);
    new.edit_name("mine".into());
    new.choose_repository(repo("acme", "bar"));
    assert_eq!(new.checkout_title(), "mine");
}

// ---------------------------------------------------------------------------------------------------------------------
// Suggestions
// ---------------------------------------------------------------------------------------------------------------------

/// R-B4VPF: the launcher "always offers a valid manually entered pair", and the old
/// `repository_choices`: the typed pair (lowercased) first, then discovered repositories containing the text, each once,
/// at most 100. Specified: a valid pair is offered with nothing discovered; invalid text offers none; filtering and
/// deduplication; the cap with the typed pair kept first.
#[test]
fn a_valid_typed_pair_is_always_the_first_suggestion() {
    use super::view::repository_choices_for_tests as choices;
    assert_eq!(choices("Acme/Bar", &[]), vec![repo("acme", "bar")]);
    assert!(choices("acme/bar@main", &[]).is_empty());
    let found = [repo("acme", "bar"), repo("acme", "baz"), repo("other", "x")];
    // `acme/` is not a pair, so only the discovered repositories containing it are offered.
    assert_eq!(
        choices("acme/", &found),
        vec![repo("acme", "bar"), repo("acme", "baz")]
    );
    // `acme/ba` is a valid pair itself, so it comes first, before the discovered ones it filters.
    assert_eq!(
        choices("acme/ba", &found),
        vec![repo("acme", "ba"), repo("acme", "bar"), repo("acme", "baz")]
    );
    assert_eq!(
        choices("acme/bar", &[repo("acme", "bar"), repo("acme", "bar")]),
        vec![repo("acme", "bar")]
    );
    let many: Vec<GithubRepo> = (0..120)
        .map(|n| repo("acme", &format!("bar-{n}")))
        .collect();
    let capped = choices("acme/bar", &many);
    assert_eq!(capped.len(), 100);
    assert_eq!(capped[0], repo("acme", "bar"));
}

// ---------------------------------------------------------------------------------------------------------------------
// The launch check and the create body
// ---------------------------------------------------------------------------------------------------------------------

/// host1 connected on connection 4 with installation `identity1`, and the same row with no identity (never reached).
fn hosts() -> Vec<HostView> {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../farhelm-helm/http-contract/host-list.json"
    ))
    .unwrap();
    let host: HostView = serde_json::from_value(fixture["hosts"][0].clone()).unwrap();
    assert_eq!(
        (host.id, host.incarnation, host.identity.as_deref()),
        (1, 4, Some("identity1")),
        "the premise: the fixture's first host"
    );
    let mut unidentified = host.clone();
    unidentified.id = 2;
    unidentified.identity = None;
    vec![host, unidentified]
}

fn preview(cwd: &str, basename: &str) -> AcceptedGithubPreview {
    AcceptedGithubPreview {
        binding: CheckoutPreviewBinding {
            canonical_root: "/work".into(),
            basename: basename.into(),
            cwd: cwd.into(),
            config_revision: 3,
        },
        host: "1".into(),
        incarnation: 4,
        installation_identity: "identity1".into(),
    }
}

/// A complete Command tab draft on `host` in `/tmp/retained-folder`.
fn command_draft(host: i64) -> LaunchDraft {
    let mut draft = LaunchDraft::new(Some(host), "/tmp/retained-folder".into(), None);
    draft.choose_tab(Tab::Command);
    draft.edit_command("true".into());
    draft.choose_command_yolo(false);
    draft
}

/// The old launcher's order and words (`LaunchPrerequisites::refusal`, and its press-time check of a named
/// conversation): a checkout without a chosen repository asks for one, before the launch kind's own reasons; a named
/// conversation cannot start in a new clone, which comes before the preview wait; a connected host that reports no
/// installation identity cannot have a checkout; and a chosen repository waits for a current preview. Why: launching a
/// checkout without the exact folder shown would break R-2FHV4's "Before Launch is available, the composer shows the
/// exact host and path". Time alone never retries a failed preview, so it must not say to wait (R-0GZCQ).
/// Specified: each of those, and a ready preview launching.
#[test]
fn a_checkout_launches_only_with_a_repository_and_a_current_preview() {
    let hosts = hosts();
    let ready = preview("/work/bar-1", "bar-1");
    let target = |preview| Target {
        hosts: &hosts,
        catalog: None,
        preview,
        recipes: &NO_CATALOG,
        account: &NO_ACCOUNT,
    };
    let mut draft = LaunchDraft::new(Some(1), "~".into(), None);
    assert_eq!(
        draft.refusal(target(Preview::Waiting), None).as_deref(),
        Some("Choose an agent or shell before launching"),
        "the premise: the agent tab has a reason of its own"
    );
    draft.choose_destination(DestinationKind::Checkout);
    assert_eq!(
        draft
            .refusal(target(Preview::Ready(&ready)), None)
            .as_deref(),
        Some(SELECT_REPOSITORY),
        "before the agent tab's own reason"
    );
    let mut draft = command_draft(1);
    draft.choose_repository(repo("acme", "bar"));
    for (preview, words) in [
        (Preview::Waiting, WAIT_FOR_PREVIEW),
        (Preview::Failed, PREVIEW_FAILED),
    ] {
        assert_eq!(draft.refusal(target(preview), None).as_deref(), Some(words));
    }
    assert_eq!(draft.refusal(target(Preview::Ready(&ready)), None), None);
    let mut codex = LaunchDraft::new(Some(1), "~".into(), None);
    let _ = codex.choose_harness(farhelm_proto::LaunchHarness::Codex, None, None);
    codex.edit_conversation("my-thread".into());
    codex.choose_repository(repo("acme", "bar"));
    assert_eq!(
        codex.refusal(target(Preview::Waiting), None).as_deref(),
        Some(CONVERSATION_IN_CHECKOUT),
        "before the preview wait"
    );
    let mut unverified = command_draft(2);
    unverified.choose_repository(repo("acme", "bar"));
    assert_eq!(
        unverified
            .refusal(target(Preview::Ready(&ready)), None)
            .as_deref(),
        Some(UNVERIFIED_HOST)
    );
}

/// The create a checkout sends (the old `create_body` with its `github_checkout`): the previewed folder as `cwd`, the
/// preview's connection, and the repository, name and preview exactly as previewed, so the helm can refuse it if the
/// host's checkout folder changed since. An unnamed checkout sends no title and an empty checkout name, which the helm
/// names `<repo>-N`; a named one sends the name in both places, as the helm requires them to agree. A folder
/// destination sends no checkout.
#[test]
fn a_checkout_create_carries_its_preview() {
    let hosts = hosts();
    let ready = preview("/work/bar-1", "bar-1");
    let target = Target {
        hosts: &hosts,
        catalog: None,
        preview: Preview::Ready(&ready),
        recipes: &NO_CATALOG,
        account: &NO_ACCOUNT,
    };
    let mut draft = command_draft(1);
    draft.choose_repository(repo("acme", "bar"));
    let body = draft.create_body(target).expect("a complete checkout");
    assert_eq!(body.cwd, "/work/bar-1");
    assert_eq!(body.expected_incarnation, Some(4));
    assert_eq!(body.title, None);
    let checkout = body.github_checkout.expect("a checkout is requested");
    assert_eq!(checkout.repo, "acme/bar");
    assert_eq!(checkout.title.as_deref(), Some(""));
    assert_eq!(checkout.preview.as_ref(), Some(&ready));
    draft.edit_name("Fix parser".into());
    let body = draft.create_body(target).unwrap();
    assert_eq!(body.title.as_deref(), Some("Fix parser"));
    assert_eq!(
        body.github_checkout.and_then(|c| c.title).as_deref(),
        Some("Fix parser")
    );
    draft.choose_destination(DestinationKind::Folder);
    let body = draft.create_body(target).unwrap();
    assert_eq!(body.cwd, "/tmp/retained-folder");
    assert_eq!(body.github_checkout, None);
}

// ---------------------------------------------------------------------------------------------------------------------
// The dialog
// ---------------------------------------------------------------------------------------------------------------------

/// Every command the window sent since the last call (the fake hands each out once).
fn sent(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    cx.run_until_parked();
    helm.commands()
}

/// The commands among `commands` sent to `path`.
fn to(commands: &[FakeCommand], path: &str) -> Vec<FakeCommand> {
    commands
        .iter()
        .filter(|command| command.path == path)
        .cloned()
        .collect()
}

const REPOSITORIES: &str = "/api/github-repositories";
const PREVIEW: &str = "/api/github-checkout-preview";

/// The global list carries repository identities only, in recency order.
fn repositories(repos: &[(&str, &str)]) -> Value {
    json!(
        repos
            .iter()
            .map(|(owner, name)| json!({"owner": owner, "name": name}))
            .collect::<Vec<_>>()
    )
}

/// A pending repository reply also holds the commands the launcher sent after it on the ordered channel.
struct PendingRepositoryHistory {
    request: FakeCommand,
    following: Vec<FakeCommand>,
}

impl PendingRepositoryHistory {
    /// Answer the held history first, then release the later commands in their original order.
    fn answer(self, helm: &mut FakeHelm, cx: &mut VisualTestContext, status: u16, body: Value) {
        helm.reply(self.request.id, status, Some(body));
        for command in self.following.into_iter().chain(sent(helm, cx)) {
            assert_ne!(command.path, REPOSITORIES, "one global read per launcher");
            reply_checkout_launcher_read(helm, command, false);
        }
        settle(cx);
    }
}

/// Answer the ordinary fixture reads that accompany a repository or checkout-folder read.
fn reply_checkout_launcher_read(helm: &mut FakeHelm, command: FakeCommand, needs_root: bool) {
    let body = match command.path.as_str() {
        "/api/launch-catalog" | REPOSITORIES => Some(json!([])),
        path if path.starts_with("/api/launch-history?host=") => {
            Some(checkout_host_history(needs_root, 3))
        }
        _ => None,
    };
    helm.reply(command.id, 200, body);
}

/// Hold the first repository read so the test can observe loading, failure or fresh suggestions.
fn hold_repositories(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> PendingRepositoryHistory {
    let mut reads = sent(helm, cx).into_iter();
    let request = loop {
        let command = reads
            .next()
            .expect("the launcher reads global repository history");
        if command.path == REPOSITORIES {
            break command;
        }
        reply_checkout_launcher_read(helm, command, false);
    };
    assert_eq!(request.method, farhelm_helm_client::Method::Get);
    assert_eq!(request.body, None, "the read does not name a host or query");
    PendingRepositoryHistory {
        request,
        following: reads.collect(),
    }
}

/// Open directly on Managed checkout while its first global history answer is still pending.
fn checkout_open_with_history_pending(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, PendingRepositoryHistory) {
    let (mut helm, cx) = launcher_on(cx, command_draft(1));
    let request = hold_repositories(&mut helm, cx);
    test_support::click(cx, "launcher-destination-Managed checkout");
    assert_eq!(draft(cx).destination_kind(), DestinationKind::Checkout);
    (helm, cx, request)
}

/// A connected host's configuration comes with its launch history, independently of repository history.
fn checkout_host_history(needs_checkout_root: bool, revision: i64) -> Value {
    json!({
        "launches": [], "folders": [],
        "checkout_config_revision": revision, "needs_checkout_root": needs_checkout_root,
    })
}

/// A preview reply from host1's installation.
fn preview_reply(cwd: &str, basename: &str, revision: i64) -> Value {
    json!({
        "canonical_root": "/work", "basename": basename, "cwd": cwd, "config_revision": revision,
        "host": "1", "incarnation": 4, "installation_identity": "identity1",
    })
}

/// Edit the open launcher's draft as `edit` does, then let it redraw.
fn edit(cx: &mut VisualTestContext, edit: impl FnOnce(&mut LaunchDraft)) {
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

/// Read the actual Folder line's path. A pending or refused preview must leave no accessible path node behind.
fn checkout_folder(cx: &mut VisualTestContext) -> String {
    name_of(cx, "launcher-preview-path").unwrap_or_default()
}

/// Each Folder state must be distinguishable while keeping the same accessible status region. A stale state could
/// show an obsolete path or tell a screen reader that the launcher is ready before it actually is.
fn assert_folder_status(cx: &mut VisualTestContext, selector: &'static str, id: &str, words: &str) {
    let nodes = test_support::frame(cx);
    let status = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-preview"))
        .expect("the Folder line has a status region");
    assert_eq!(status.role, Some(gpui::Role::Status));
    assert_eq!(status.label.as_deref(), Some("Folder"));
    assert!(
        cx.debug_bounds(selector).is_some(),
        "Folder state {selector} is drawn"
    );
    let detail = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .expect("the Folder status words have an accessible name");
    assert_eq!(detail.label.as_deref(), Some(words));
    assert_eq!(detail.value.as_deref(), Some(words));
}

/// The launcher on a complete Command tab draft, with its catalog read answered and Managed checkout chosen from the
/// Where row.
fn checkout_open(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, cx) = launcher_on(cx, command_draft(1));
    answer_catalog(&mut helm, cx, Some(json!([])));
    test_support::click(cx, "launcher-destination-Managed checkout");
    assert_eq!(
        draft(cx).destination_kind(),
        DestinationKind::Checkout,
        "the premise: the click chose a managed checkout"
    );
    (helm, cx)
}

/// R-A5CD9: "Selecting managed checkout reveals a repository field and explains the directory's lifetime", the folder
/// line shows the preview, and empty repository input cannot launch. Folder restores the prior path. Why:
/// the old app's case "destination type keeps unselected repositories separate from the folder" guarded against a
/// launch quietly using the old folder. Specified: after Managed checkout, the repository field and the lifetime
/// sentence are drawn, the Folder line reads "Select a repository" and no folder check goes out; a press says
/// "Select a GitHub repository before launching" and sends nothing; Folder brings back the editable folder field
/// holding `/tmp/retained-folder`, and Launch then creates there.
#[gpui::test]
fn managed_checkout_hides_the_folder_until_a_repository_is_chosen(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    assert!(cx.debug_bounds("launcher-repository-row").is_some());
    test_support::advance(cx, Duration::from_millis(200));
    let commands = sent(&mut helm, cx);
    assert!(
        to(&commands, "/api/browse-directory").is_empty(),
        "no folder check for a checkout"
    );
    assert_eq!(checkout_folder(cx), "");
    assert_folder_status(
        cx,
        "launcher-preview-unselected",
        "launcher-preview-message",
        "Select a repository",
    );
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(format!("Not launched. {SELECT_REPOSITORY}").as_str())
    );
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    test_support::click(cx, "launcher-destination-Folder");
    assert!(cx.debug_bounds("launcher-repository-row").is_none());
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string()),
        "/tmp/retained-folder"
    );
    test_support::click(cx, "launcher-launch");
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    let body = create.body.clone().unwrap();
    assert_eq!(body["cwd"], json!("/tmp/retained-folder"));
    assert_eq!(body["github_checkout"], Value::Null);
}

/// Repository shares Host's address border. The Folder status spans the card beneath the address and Name,
/// so a long destination gets the full available width and the preview cannot repeat the path elsewhere.
#[gpui::test]
fn managed_checkout_shares_the_address_and_places_the_folder_below_it(cx: &mut TestAppContext) {
    let (_helm, cx) = checkout_open(cx);
    let address = cx
        .debug_bounds("launcher-address")
        .expect("the shared address");
    let host = cx
        .debug_bounds("launcher-host-row")
        .expect("the address's Host segment");
    let repository = cx
        .debug_bounds("launcher-repository-row")
        .expect("the address's Repository segment");
    let name = cx
        .debug_bounds("launcher-name-row")
        .expect("the optional Name row");
    let folder = cx
        .debug_bounds("launcher-folder-row")
        .expect("the full-width Folder line");
    assert!(address.contains(&host.origin) && address.contains(&repository.origin));
    assert_eq!(host.right(), repository.left());
    assert!(repository.right() <= address.right());
    assert!(folder.top() >= address.bottom().max(name.bottom()));
    assert_eq!(folder.left(), address.left());
    assert_eq!(folder.right(), name.right().max(address.right()));
    assert!(name_of(cx, "launcher-preview-heading").is_none());
    assert!(name_of(cx, "launcher-checkout-folder").is_none());
}

/// A click after Escape should place the caret without picking a repository.
/// Arrows can reopen the same filtered results at either end. Only a move to
/// another field on return should dismiss them.
#[test]
fn reopening_repository_and_switching_apps_keep_the_query() {
    super::view_tests::with_real_text_system(|cx| {
        let (mut helm, cx, request) = checkout_open_with_history_pending(cx);
        click_in_body(cx, "launcher-repository");
        let focused = |cx: &mut VisualTestContext| {
            read(cx, |launcher, window, cx| {
                launcher.repository_focused(window, cx)
            })
        };
        assert!(focused(cx));
        test_support::keys(cx, "a c m e /");
        request.answer(
            &mut helm,
            cx,
            200,
            repositories(&[("acme", "bar"), ("acme", "baz"), ("other", "x")]),
        );
        let first = "launcher-repository-option-acme/bar";
        let last = "launcher-repository-option-acme/baz";
        let list = "launcher-repository-list";
        assert_eq!(super::view_tests::selected_state(cx, first), Some(false));
        test_support::keys(cx, "escape");
        assert!(focused(cx));
        assert!(cx.debug_bounds(list).is_none());
        super::view_tests::switch_apps(cx, false);
        assert!(focused(cx));
        assert!(cx.debug_bounds(list).is_none());
        click_in_body(cx, "launcher-repository");
        assert_eq!(super::view_tests::selected_state(cx, first), Some(false));
        assert_eq!(super::view_tests::selected_state(cx, last), Some(false));
        let checkout = draft(cx).checkout.unwrap();
        assert_eq!(checkout.query, "acme/");
        assert_eq!(checkout.repo, None);
        test_support::keys(cx, "escape");
        assert!(cx.debug_bounds(list).is_none());
        test_support::keys(cx, "down");
        assert_eq!(super::view_tests::selected_state(cx, first), Some(true));
        test_support::keys(cx, "escape");
        assert!(cx.debug_bounds(list).is_none());
        test_support::keys(cx, "up");
        assert_eq!(super::view_tests::selected_state(cx, last), Some(true));
        super::view_tests::switch_apps(cx, false);
        assert!(focused(cx));
        assert_eq!(super::view_tests::selected_state(cx, last), Some(true));
        super::view_tests::switch_apps(cx, true);
        assert!(cx.debug_bounds(list).is_none());
        assert_eq!(draft(cx).checkout.unwrap(), checkout);

        click_in_body(cx, "launcher-repository");
        assert!(focused(cx));
        super::view_tests::reopen_at_start(cx, "launcher-repository", list);
        assert!(cx.debug_bounds(list).is_some());
        test_support::keys(cx, "x");
        assert_eq!(draft(cx).checkout.unwrap().query, "xacme/");
    });
}

/// Repository history is read on opening. Typing filters locally without another command; Enter selects
/// the highlighted repository, closes the field's list and leaves Launch for a separate press.
#[gpui::test]
fn repository_history_loads_on_open_and_enter_picks_a_filtered_match(cx: &mut TestAppContext) {
    let (mut helm, cx, request) = checkout_open_with_history_pending(cx);
    click_in_body(cx, "launcher-repository");
    assert!(
        read(cx, |launcher, window, cx| launcher
            .repository_focused(window, cx)),
        "the premise: the click focused the repository field"
    );
    assert!(
        cx.debug_bounds("launcher-repository-list").is_some(),
        "focusing the field opened its list"
    );
    let repository = cx
        .debug_bounds("launcher-repository-row")
        .expect("the repository segment");
    let list = cx
        .debug_bounds("launcher-repository-list")
        .expect("the open suggestions list");
    assert_eq!(list.left(), repository.left());
    assert_eq!(list.size.width, repository.size.width);
    test_support::keys(cx, "a c m e /");
    request.answer(
        &mut helm,
        cx,
        200,
        repositories(&[("acme", "bar"), ("acme", "baz"), ("other", "x")]),
    );
    assert!(cx.debug_bounds("launcher-repository-list").is_some());
    assert!(
        name_of(cx, "launcher-repository-option-acme/bar").is_some()
            && name_of(cx, "launcher-repository-option-acme/baz").is_some()
            && name_of(cx, "launcher-repository-option-other/x").is_none(),
        "the matching repositories are listed"
    );
    test_support::keys(cx, "down down enter");
    assert_eq!(
        draft(cx).checkout.and_then(|checkout| checkout.repo),
        Some(repo("acme", "baz"))
    );
    assert!(
        cx.debug_bounds("launcher-repository-list").is_none(),
        "picking closes the list"
    );
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.repository_field_text(cx)),
        "acme/baz"
    );
    assert!(
        to(&sent(&mut helm, cx), "/api/sessions").is_empty(),
        "Enter chose; it launched nothing"
    );
}

/// Distinguish failed history from a successful empty search on both surfaces. A user can still choose a typed pair.
#[gpui::test]
fn a_typed_pair_is_chosen_when_repository_history_fails(cx: &mut TestAppContext) {
    let (mut helm, cx, request) = checkout_open_with_history_pending(cx);
    click_in_body(cx, "launcher-repository");
    test_support::keys(cx, "a c m e /");
    request.answer(&mut helm, cx, 504, json!("repository history read failed"));
    let failed = Some("Couldn't load recent repositories. Type owner/repo directly.");
    assert_eq!(name_of(cx, "launcher-repository-empty").as_deref(), failed);
    test_support::click(cx, "launcher-search-row");
    super::search_view_tests::type_in(cx, "gh:acme/");
    assert_eq!(name_of(cx, "launcher-search-message").as_deref(), failed);
    click_in_body(cx, "launcher-repository");
    test_support::keys(cx, "q u x");
    test_support::click(cx, "launcher-repository-option-acme/qux");
    assert_eq!(
        draft(cx).checkout.and_then(|checkout| checkout.repo),
        Some(repo("acme", "qux"))
    );
    assert!(to(&sent(&mut helm, cx), REPOSITORIES).is_empty());
}

/// The repository row Enter would choose must remain visible while arrows wrap through an overflowing list. Checking
/// selection alone misses a clipped highlight, which gives no usable feedback while focus stays in the field.
#[gpui::test]
fn repository_arrows_keep_the_highlight_visible_through_wrapping(cx: &mut TestAppContext) {
    let (mut helm, cx, request) = checkout_open_with_history_pending(cx);
    click_in_body(cx, "launcher-repository");
    assert!(read(cx, |launcher, window, cx| launcher
        .repository_focused(window, cx)));
    let names: Vec<_> = (0..24).map(|index| format!("repo-{index:02}")).collect();
    let repos: Vec<_> = names.iter().map(|name| ("acme", name.as_str())).collect();
    request.answer(&mut helm, cx, 200, repositories(&repos));
    let row = |cx: &mut VisualTestContext, index| {
        let id = format!("launcher-repository-option-acme/repo-{index:02}");
        test_support::frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some(id.as_str()))
            .unwrap_or_else(|| panic!("the list has no row for {id}"))
    };
    let viewport = test_support::bounds(cx, "launcher-repository-list");
    assert!(
        row(cx, 23).bounds.top() >= viewport.bottom(),
        "the premise: the last row starts below the viewport"
    );
    // The GPUI list has no highlight when it opens. Down establishes the first highlight before testing wraps.
    for (key, presses, expected) in [
        ("down", 1, 0),
        ("up", 1, 23),
        ("down", 1, 0),
        ("down", 12, 12),
    ] {
        for _ in 0..presses {
            test_support::keys(cx, key);
        }
        let row = row(cx, expected);
        assert_eq!(row.selected, Some(true), "row {expected} is highlighted");
        assert_eq!(
            row.visible_bounds, row.bounds,
            "all of row {expected} is visible"
        );
        assert!(
            read(cx, |launcher, window, cx| launcher
                .repository_focused(window, cx)),
            "arrows leave focus in the field"
        );
    }
}

/// Editing the name refreshes the preview for the chosen repository. The existing history still applies.
#[gpui::test]
fn editing_the_checkout_name_reads_no_repository_suggestions(cx: &mut TestAppContext) {
    let (mut helm, cx, request) = checkout_open_with_history_pending(cx);
    click_in_body(cx, "launcher-repository");
    request.answer(&mut helm, cx, 200, repositories(&[("acme", "bar")]));
    test_support::click(cx, "launcher-repository-option-acme/bar");
    let previews = to(&sent(&mut helm, cx), PREVIEW);
    assert_eq!(
        previews.len(),
        1,
        "the premise: the choice requested its preview"
    );
    helm.reply(
        previews[0].id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert_eq!(
        checkout_folder(cx),
        "/work/bar-1",
        "the premise: the chosen repository has a ready preview"
    );

    click_in_body(cx, "launcher-name");
    assert!(read(cx, |launcher, window, cx| launcher
        .name
        .focus_handle(cx)
        .is_focused(window)));
    test_support::keys(cx, "x");
    test_support::advance(cx, Duration::from_millis(160));
    assert_eq!(draft(cx).shown_name(), "x");
    let commands = sent(&mut helm, cx);
    assert!(
        to(&commands, REPOSITORIES).is_empty(),
        "the name edit sends no repository history read"
    );
    let [preview] = &to(&commands, PREVIEW)[..] else {
        panic!("the name edit sends one preview");
    };
    assert_eq!(preview.body.as_ref().unwrap()["title"], json!("x"));
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-x", "bar-x", 3)),
    );
    settle(cx);
    assert_eq!(checkout_folder(cx), "/work/bar-x");
    test_support::advance(cx, Duration::from_millis(160));
    assert!(
        to(&sent(&mut helm, cx), REPOSITORIES).is_empty(),
        "accepting the next preview sends no repository history read"
    );
}

/// Focusing Repository closes the command results. Enter on a query with no matching history must
/// leave the repository unselected, including after the field's suggestion list closes and reopens.
#[gpui::test]
fn repository_focus_closes_search_and_enter_on_no_match_chooses_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx, request) = checkout_open_with_history_pending(cx);
    test_support::click(cx, "launcher-search-row");
    assert!(
        super::view_tests::search_focused(cx),
        "the premise: the search box has focus"
    );
    test_support::keys(cx, "h o s t : m i s s i n g");
    assert_eq!(
        name_of(cx, "launcher-search-message").as_deref(),
        Some("No host matches")
    );
    click_in_body(cx, "launcher-repository");
    assert!(!super::view_tests::has_node(cx, "launcher-search-results"));
    assert!(read(cx, |launcher, window, cx| launcher
        .repository_focused(window, cx)));
    test_support::keys(cx, "i n v a l i d");
    assert_eq!(
        name_of(cx, "launcher-repository-empty").as_deref(),
        Some("Loading repositories…")
    );
    request.answer(&mut helm, cx, 200, repositories(&[]));
    let words = Some("No repository matches. Type owner/repo directly.");
    assert_eq!(name_of(cx, "launcher-repository-empty").as_deref(), words);
    test_support::keys(cx, "enter");
    assert_eq!(name_of(cx, "launcher-repository-empty").as_deref(), words);
    test_support::keys(cx, "escape");
    assert!(!super::view_tests::has_node(
        cx,
        "launcher-repository-empty"
    ));
    test_support::keys(cx, "enter");
    assert_eq!(name_of(cx, "launcher-repository-empty").as_deref(), words);
    assert_eq!(draft(cx).checkout.and_then(|checkout| checkout.repo), None);
    assert_eq!(shown_refusal(cx), None);
    let commands = sent(&mut helm, cx);
    assert!(to(&commands, PREVIEW).is_empty());
    assert!(to(&commands, "/api/sessions").is_empty());
}

/// The command field's `gh:` query uses the history even on a Folder draft, including a valid typed
/// repository ahead of partial matches. It never issues a new request for each edit.
#[gpui::test]
fn gh_search_offers_recent_repositories_and_a_valid_typed_pair(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, command_draft(1));
    let request = hold_repositories(&mut helm, cx);
    assert_eq!(
        draft(cx).destination_kind(),
        DestinationKind::Folder,
        "the premise: a folder destination"
    );
    test_support::click(cx, "launcher-search-row");
    assert!(
        super::view_tests::search_focused(cx),
        "the premise: the search box has focus"
    );
    test_support::keys(cx, "g h : w i d g");
    assert_eq!(
        name_of(cx, "launcher-search-message").as_deref(),
        Some("Loading repositories…")
    );
    request.answer(
        &mut helm,
        cx,
        200,
        repositories(&[("acme", "widgets"), ("other", "x")]),
    );
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("Managed checkout: acme/widgets")
    );
    assert!(option_name(cx, 1).is_none(), "only the match");
    assert_eq!(
        name_of(cx, "launcher-search-group-GitHub repositories").as_deref(),
        Some("GitHub repositories")
    );

    test_support::keys(cx, "/ n e w");
    assert_eq!(
        option_name(cx, 0).as_deref(),
        Some("Managed checkout: widg/new"),
        "the typed pair is offered before any answer about it"
    );
    test_support::keys(cx, "enter");
    assert_eq!(draft(cx).destination_kind(), DestinationKind::Checkout);
    assert_eq!(
        draft(cx).checkout.and_then(|checkout| checkout.repo),
        Some(repo("widg", "new"))
    );
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.search.text(cx).to_string()),
        ""
    );
}

/// An invalid `gh:` query must hold Launch even on an otherwise complete Folder draft.
#[gpui::test]
fn a_gh_query_holds_launch_until_a_repository_is_chosen(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, command_draft(1));
    let request = hold_repositories(&mut helm, cx);
    test_support::click(cx, "launcher-search-row");
    assert!(
        super::view_tests::search_focused(cx),
        "the premise: the search box has focus"
    );
    test_support::keys(cx, "g h : x");
    request.answer(&mut helm, cx, 200, repositories(&[]));
    assert!(cx.debug_bounds("launcher-repository-row").is_none());
    assert_eq!(
        name_of(cx, "launcher-search-message").as_deref(),
        Some("No repository matches. Type owner/repo directly.")
    );
    test_support::keys(cx, "escape");
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx),
        Some(format!("Not launched. {SELECT_REPOSITORY}"))
    );
    assert!(
        to(&sent(&mut helm, cx), "/api/sessions").is_empty(),
        "no create"
    );

    test_support::click(cx, "launcher-destination-Managed checkout");
    click_in_body(cx, "launcher-repository");
    test_support::keys(cx, "a c m e / b a r");
    test_support::click(cx, "launcher-repository-option-acme/bar");
    assert_eq!(
        draft(cx).checkout.and_then(|checkout| checkout.repo),
        Some(repo("acme", "bar"))
    );
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.search.text(cx).to_string()),
        "",
        "the pick answered the gh: query"
    );
}

/// The preview: asked as soon as a repository is chosen, with the checkout's name (empty for an unnamed one); the
/// folder field waits, then shows the exact path; the name field offers the `repo-N` the checkout gets; and Launch
/// sends the create with the preview. R-2FHV4: "Before Launch is available, the composer shows the exact host and
/// path", and R-W6DDZ: "Whenever a checkout launch is unnamed, the name field shows the `repo-N` it will get as
/// placeholder text". Specified: one preview read for host1 on connection 4 of `acme/bar` with title ""; "Waiting for
/// checkout preview" and a refused press until it answers; then the path, the `bar-1` placeholder, and a create to
/// `/work/bar-1` carrying the preview.
#[gpui::test]
fn a_chosen_repository_is_previewed_before_it_launches(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
    let previews = to(&sent(&mut helm, cx), PREVIEW);
    let [asked] = &previews[..] else {
        panic!("one preview, not {}", previews.len());
    };
    assert_eq!(
        asked.body,
        Some(json!({"host": 1, "expected_incarnation": 4, "repo": "acme/bar", "title": ""}))
    );
    assert_folder_status(
        cx,
        "launcher-preview-pending",
        "launcher-preview-message",
        "Resolving checkout folder…",
    );
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(format!("Not launched. {WAIT_FOR_PREVIEW}").as_str())
    );
    helm.reply(
        asked.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert_eq!(checkout_folder(cx), "/work/bar-1");
    assert_folder_status(
        cx,
        "launcher-preview-ready",
        "launcher-preview-path",
        "/work/bar-1",
    );
    assert_eq!(
        read(cx, |launcher, _, _| launcher
            .checkout_name_placeholder_shown()),
        "bar-1"
    );
    test_support::click(cx, "launcher-launch");
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    let body = create.body.clone().unwrap();
    assert_eq!(body["cwd"], json!("/work/bar-1"));
    assert_eq!(body["github_checkout"]["repo"], json!("acme/bar"));
    assert_eq!(
        body["github_checkout"]["preview"]["cwd"],
        json!("/work/bar-1")
    );
}

/// A refused checkout launch brings the launcher back on its draft, with focus in the search box as for any launcher
/// (R-E3V4R: New, Clone and Replace with open in the command field), which is drawn whatever the destination. Why:
/// starting on a field that is not drawn (the editable folder field, while a checkout is chosen) would leave focus
/// wherever the focus coordinator's recovery puts it. Specified: with the preview ready, a press sends one create; the
/// helm's refusal brings the launcher back still on the checkout of `acme/bar`, its words shown, and the search box
/// focused.
#[gpui::test]
fn a_refused_checkout_launch_comes_back_with_focus_in_the_search_box(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
    let previews = to(&sent(&mut helm, cx), PREVIEW);
    assert_eq!(previews.len(), 1, "the premise: the preview is out");
    helm.reply(
        previews[0].id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    test_support::click(cx, "launcher-launch");
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    helm.reply(create.id, 409, Some(json!("host1 is busy")));
    settle(cx);
    assert_eq!(
        draft(cx).checkout.and_then(|checkout| checkout.repo),
        Some(repo("acme", "bar")),
        "the premise: back on the checkout draft"
    );
    assert!(shown_refusal(cx).is_some_and(|words| words.contains("host1 is busy")));
    assert!(read(cx, |launcher, window, cx| launcher
        .search
        .focus_handle(cx)
        .is_focused(window)));
}

/// A refused preview leaves no path and puts the helm's words in the same Folder status. The missing-folder
/// refusal must remain visible, and Launch still needs an accepted preview. What Launch then advises must work: the
/// destination is not called pending, and picking the same repository again in its list asks for a new preview, which
/// launches here because the folder has been set on the host meanwhile.
#[gpui::test]
fn a_refused_preview_says_why_and_shows_no_path(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    click_in_body(cx, "launcher-repository");
    test_support::keys(cx, "a c m e / b a r");
    test_support::click(cx, "launcher-repository-option-acme/bar");
    let previews = to(&sent(&mut helm, cx), PREVIEW);
    assert_eq!(previews.len(), 1, "the premise: the preview is out");
    let words = "no checkout folder is configured; set one in this host's settings or a default in Settings → Checkouts";
    helm.reply(previews[0].id, 400, Some(json!(words)));
    settle(cx);
    assert_eq!(checkout_folder(cx), "");
    assert_folder_status(
        cx,
        "launcher-preview-failed",
        "launcher-preview-error",
        words,
    );
    let action = name_of(cx, "launcher-launch").unwrap_or_default();
    assert!(action.contains("acme/bar (folder unavailable)"), "{action}");
    test_support::click(cx, "launcher-launch");
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    assert_eq!(
        shown_refusal(cx),
        Some(format!("Not launched. {PREVIEW_FAILED}"))
    );

    // Through the control, since the advice is only good if the list offers the repository already chosen.
    click_in_body(cx, "launcher-repository");
    test_support::click(cx, "launcher-repository-option-acme/bar");
    assert_eq!(shown_refusal(cx), None, "the pick answers the refusal");
    answer_preview(&mut helm, cx, 200, preview_reply("/work/bar-1", "bar-1", 3));
    test_support::click(cx, "launcher-launch");
    assert_eq!(to(&sent(&mut helm, cx), "/api/sessions").len(), 1);
}

/// R-ZN25R requires stale previews to leave the current destination and focus alone. With one preview out at a time,
/// a name typed while the first preview is out sends nothing until it answers; that late answer is not shown, and the
/// preview for the new name goes out at once; an agent-choice edit after the second answers asks again; a revision
/// observed higher than the answer's asks again, and an answer older than it is refused as stale; the host reconnecting
/// while a preview is out makes its answer stale and asks on the new connection; and leaving for Folder while a preview
/// is out keeps the folder destination, with its folder, when it answers. The focus half: the late answer leaves focus
/// in the name field the user is typing in.
#[gpui::test]
fn what_a_preview_answers_for_asks_again_and_late_answers_never_apply(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
    let first = to(&sent(&mut helm, cx), PREVIEW);
    assert_eq!(first.len(), 1, "the premise: the first preview is out");
    click_in_body(cx, "launcher-name");
    let name_focused = |cx: &mut VisualTestContext| {
        read(cx, |launcher, window, cx| {
            launcher.name.focus_handle(cx).is_focused(window)
        })
    };
    assert!(
        name_focused(cx),
        "the premise: the user is in the name field"
    );
    edit(cx, |draft| draft.edit_name("fix".into()));
    assert!(
        to(&sent(&mut helm, cx), PREVIEW).is_empty(),
        "one preview at a time"
    );
    helm.reply(
        first[0].id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert_eq!(checkout_folder(cx), "", "the late answer is not shown");
    assert!(name_focused(cx), "nor does it move focus");
    let second = to(&sent(&mut helm, cx), PREVIEW);
    let [second] = &second[..] else {
        panic!("one preview for the new name");
    };
    assert_eq!(second.body.as_ref().unwrap()["title"], json!("fix"));
    helm.reply(
        second.id,
        200,
        Some(preview_reply("/work/bar-fix", "bar-fix", 3)),
    );
    settle(cx);
    assert_eq!(checkout_folder(cx), "/work/bar-fix");

    edit(cx, |draft| draft.edit_command("false".into()));
    let third = to(&sent(&mut helm, cx), PREVIEW);
    assert_eq!(third.len(), 1, "an agent-choice change asks again");
    helm.reply(
        third[0].id,
        200,
        Some(preview_reply("/work/bar-fix", "bar-fix", 3)),
    );
    settle(cx);
    assert_eq!(checkout_folder(cx), "/work/bar-fix");

    observe_new_checkout_revision(cx);
    let fourth = to(&sent(&mut helm, cx), PREVIEW);
    assert_eq!(fourth.len(), 1, "a newer revision asks again");
    helm.reply(
        fourth[0].id,
        200,
        Some(preview_reply("/work/bar-fix", "bar-fix", 4)),
    );
    settle(cx);
    assert_eq!(
        checkout_folder(cx),
        "",
        "an answer older than the revision is not one"
    );
    assert!(name_of(cx, "launcher-preview-error").is_some());

    edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
    let fifth = to(&sent(&mut helm, cx), PREVIEW);
    assert_eq!(fifth.len(), 1, "choosing again asks again");
    reconnect(&mut helm, cx, 5);
    helm.reply(
        fifth[0].id,
        200,
        Some(preview_reply("/work/bar-fix", "bar-fix", 5)),
    );
    settle(cx);
    assert_eq!(
        checkout_folder(cx),
        "",
        "an answer about the old connection is not one"
    );
    let after = sent(&mut helm, cx);
    answer_reconnect_reads(&mut helm, cx, &after);
    let sixth = to(&after, PREVIEW);
    let [sixth] = &sixth[..] else {
        panic!("one preview for the new connection");
    };
    assert_eq!(
        sixth.body.as_ref().unwrap()["expected_incarnation"],
        json!(5)
    );

    test_support::click(cx, "launcher-destination-Folder");
    let mut reply = preview_reply("/work/bar-fix", "bar-fix", 5);
    reply["incarnation"] = json!(5);
    helm.reply(sixth.id, 200, Some(reply));
    settle(cx);
    assert_eq!(
        draft(cx).destination_kind(),
        DestinationKind::Folder,
        "a late answer does not bring the checkout back"
    );
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.folder.text(cx).to_string()),
        "/tmp/retained-folder"
    );
}

/// A preview for the original host cannot authorize a checkout on the new host. Check after the original reply and
/// while the replacement is still held, so the replacement cannot mask stale output. The new host must also reveal
/// its missing checkout folder through launch history even though the repository stays selected.
#[gpui::test]
fn switching_hosts_drops_the_old_preview_and_checks_the_new_hosts_setup(cx: &mut TestAppContext) {
    // The fixture's host10 is a second connected host with its own installation identity.
    let fleet = super::view_tests::fixture_hosts(&[0, 9]);
    let (mut helm, cx) = super::view_tests::launcher_with_hosts(cx, command_draft(1), fleet);
    let reads = sent(&mut helm, cx);
    assert_eq!(to(&reads, "/api/launch-history?host=1").len(), 1);
    for command in reads {
        reply_checkout_launcher_read(&mut helm, command, false);
    }
    settle(cx);
    test_support::click(cx, "launcher-destination-Managed checkout");
    assert!(cx.debug_bounds("launcher-checkout-setup").is_none());
    edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
    let previews = to(&sent(&mut helm, cx), PREVIEW);
    let [first] = &previews[..] else {
        panic!("the premise: host1's preview is held");
    };
    assert_eq!(first.body.as_ref().unwrap()["host"], json!(1));

    test_support::click(cx, "launcher-host");
    test_support::click(cx, "launcher-host-option-10");
    assert_eq!(draft(cx).host, Some(10), "the picker changed hosts");
    assert_eq!(
        draft(cx).checkout.and_then(|checkout| checkout.repo),
        Some(repo("acme", "bar"))
    );
    test_support::advance(cx, Duration::from_millis(160));
    let pending = sent(&mut helm, cx);
    assert!(to(&pending, PREVIEW).is_empty(), "a preview is already out");
    assert!(to(&pending, REPOSITORIES).is_empty());
    assert_eq!(
        to(&pending, "/api/launch-history?host=10").len(),
        1,
        "the new host is asked about its checkout folder despite the repository staying selected"
    );

    helm.reply(first.id, 200, Some(preview_reply("/work/old", "old", 3)));
    settle(cx);
    assert_eq!(
        checkout_folder(cx),
        "",
        "host1's late success has no authority"
    );
    assert!(
        cx.debug_bounds("launcher-checkout-setup").is_none(),
        "the new host's launch history is still held"
    );
    // These reads were queued while the first preview was out. The replacement preview is now behind them.
    for command in pending {
        let reply = if command.path == "/api/launch-history?host=10" {
            Some(checkout_host_history(true, 3))
        } else {
            None
        };
        helm.reply(command.id, 200, reply);
    }
    settle(cx);
    let commands = sent(&mut helm, cx);
    let previews = to(&commands, PREVIEW);
    let [preview] = &previews[..] else {
        panic!("the new host's preview is now out");
    };
    let setup_reads = to(&commands, "/api/checkout-root");
    let [setup_read] = &setup_reads[..] else {
        panic!("the visible setup field reads the default checkout folder");
    };
    assert_eq!(preview.body.as_ref().unwrap()["host"], json!(10));
    assert_eq!(preview.body.as_ref().unwrap()["repo"], json!("acme/bar"));
    assert_eq!(
        checkout_folder(cx),
        "",
        "the replacement preview is still held"
    );
    assert!(
        cx.debug_bounds("launcher-checkout-setup").is_some(),
        "the new host's history offered checkout-folder setup"
    );
    test_support::click(cx, "launcher-launch");
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    let mut reply = preview_reply("/work/new", "new", 3);
    reply["host"] = json!("10");
    reply["installation_identity"] = json!("identity10");
    helm.reply(preview.id, 200, Some(reply));
    helm.reply(setup_read.id, 200, Some(json!({"root": null})));
    settle(cx);
    assert_eq!(checkout_folder(cx), "/work/new");
}

/// Push host1 as connected on connection `incarnation`, as the helm does after the host reconnects. The app's Trash
/// then reads that host's checkout trash and the launcher rereads its launch history, which the caller answers in their
/// places in the fake's order (see [`answer_reconnect_reads`]).
fn reconnect(helm: &mut FakeHelm, cx: &mut VisualTestContext, incarnation: u64) {
    let mut host = hosts().remove(0);
    host.incarnation = incarnation;
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: test_support::meta(&["1"]),
        upsert: vec![KeyedEntry {
            key: "1".into(),
            value: serde_json::to_value(host).unwrap(),
        }],
        remove: Vec::new(),
    });
    settle(cx);
}

/// Answer the reads a reconnect sends among `commands`: the one checkout-trash read with a timeout, which the Trash
/// shows as its own failure, and the launcher's reread of the host's launch history with no body, so the launcher
/// offers no history and observes no new configuration revision. Settle both reads before the test proceeds.
fn answer_reconnect_reads(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    commands: &[FakeCommand],
) {
    let reads = to(commands, "/api/checkout-trash/list");
    assert_eq!(
        reads.len(),
        1,
        "one trash read after the reconnect, not {}",
        reads.len()
    );
    let mut answered: Vec<&FakeCommand> = commands
        .iter()
        .filter(|command| {
            command.path == "/api/checkout-trash/list"
                || command.path.starts_with("/api/launch-history")
        })
        .collect();
    answered.sort_by_key(|command| command.id);
    for command in answered {
        if command.path.starts_with("/api/launch-history") {
            helm.reply(command.id, 200, None);
        } else {
            helm.reply(command.id, 504, Some(json!("the host timed out")));
        }
    }
    settle(cx);
}

/// An answer from another installation of the host than the one the launcher asked about is not an answer about it
/// (the old `PreviewAuthority::accepts`): it shows the old "stale or belongs to a different host installation" words
/// and Launch keeps waiting.
#[gpui::test]
fn a_preview_from_another_installation_is_refused(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
    let previews = to(&sent(&mut helm, cx), PREVIEW);
    assert_eq!(previews.len(), 1, "the premise: the preview is out");
    let mut reply = preview_reply("/work/bar-1", "bar-1", 3);
    reply["installation_identity"] = json!("identity9");
    helm.reply(previews[0].id, 200, Some(reply));
    settle(cx);
    assert_eq!(checkout_folder(cx), "");
    assert_eq!(
        name_of(cx, "launcher-preview-error").as_deref(),
        Some(
            "The checkout folder preview is out of date or for a different host. Pick the repository again."
        )
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Naming, Clone of a managed checkout
// ---------------------------------------------------------------------------------------------------------------------

/// A command-launch session titled "source" in `/src/project`, in a managed checkout of `current` (its working copy)
/// and launched as a checkout of `launched` (its provenance).
fn checkout_session(
    current: Option<GithubRepo>,
    launched: Option<GithubRepo>,
) -> farhelm_proto::SessionInfo {
    let mut info = super::draft_tests::session(farhelm_proto::SessionLaunch::Command(
        farhelm_proto::CommandLaunch {
            custom_agent: None,
            command: "true".into(),
            yolo: false,
            agent: None,
            resume: None,
        },
    ));
    info.working_copy = current.map(|repo| farhelm_proto::WorkingCopyInfo {
        id: "copy-1".into(),
        repo,
        canonical_path: "/work/bar-1".into(),
        origin_session_id: "s0".into(),
    });
    info.github_repo = launched;
    info
}

/// Clone fills the repository itself. Until the user types, returning to Cancel
/// cannot lose any writing, even though the field already has a value.
#[gpui::test]
fn clone_repository_alone_keeps_cancel_safe(cx: &mut TestAppContext) {
    let draft = LaunchDraft::clone_of(&checkout_session(Some(repo("acme", "bar")), None), Some(1));
    let (_helm, cx) = launcher_on(cx, draft);
    super::replace_with_tests::tab_to_chip(cx, "launcher-cancel");
    let cancel = crate::test_support::focused_handle(cx);
    assert!(!cx.update(|window, cx| crate::focus::is_destructive(&cancel, window, cx)));
}

/// R-KEN4X: "Clone of a managed-checkout session starts on a new checkout of that repository, preferring current
/// association over launch provenance", named `<title>-clone`; R-YVWZJ: "The name field shows the effective name";
/// R-6F4CH: "choosing an existing folder again restores the source's directory and title" and "choosing the source
/// repository again restores the default name unless edited"; Clone into a different repository is unnamed; editing the
/// name makes it explicit. Specified: each of those on one Clone, and that a session with only launch provenance still
/// clones onto its repository.
#[test]
fn a_clone_of_a_managed_checkout_starts_on_its_repository_named_clone() {
    let session = checkout_session(Some(repo("acme", "bar")), Some(repo("acme", "old")));
    let mut draft = LaunchDraft::clone_of(&session, Some(1));
    let checkout = draft
        .checkout
        .clone()
        .expect("a Clone of a checkout starts on one");
    assert_eq!(
        checkout.repo,
        Some(repo("acme", "bar")),
        "the current association wins"
    );
    assert!(!draft.name.is_touched(), "seeded, not chosen");
    assert_eq!(draft.checkout_title(), "source-clone");
    assert_eq!(draft.shown_name(), "source-clone");
    draft.choose_destination(DestinationKind::Folder);
    assert_eq!(
        (draft.folder.value().as_str(), draft.shown_name().as_str()),
        ("/src/project", "source"),
        "Folder brings back the source's folder and title"
    );
    draft.choose_repository(repo("acme", "other"));
    assert_eq!(draft.checkout_title(), "", "another repository is unnamed");
    draft.choose_repository(repo("acme", "bar"));
    assert_eq!(
        draft.checkout_title(),
        "source-clone",
        "the source's repository again"
    );
    draft.edit_name("mine".into());
    assert_eq!(draft.checkout_title(), "mine", "a typed name is exact");

    let provenance = checkout_session(None, Some(repo("acme", "old")));
    let draft = LaunchDraft::clone_of(&provenance, Some(1));
    assert_eq!(
        draft.checkout.and_then(|checkout| checkout.repo),
        Some(repo("acme", "old"))
    );
    let plain = checkout_session(None, None);
    assert_eq!(LaunchDraft::clone_of(&plain, Some(1)).checkout, None);
}

/// R-6F4CH: in a Clone of a managed-checkout session, what choosing Folder gives depends on where the launch now goes:
/// "a new environment gives its home, and an existing host gives its default folder when the host was changed". The
/// source's directory exists on the source's host alone, so offering it anywhere else would name another place, and
/// losing it on the way back would cost the user the folder they cloned from. Specified: in New container, Folder is the
/// container's home; back on the source's host it is the source's directory; and on another host it is `~`, waiting for
/// that host's default.
#[test]
fn a_checkout_clones_folder_follows_where_it_launches() {
    let session = checkout_session(Some(repo("acme", "bar")), None);
    let mut draft = LaunchDraft::clone_of(&session, Some(1));
    draft.choose_runs_on(
        RunsOn::New(ProviderKind::Podman),
        Some(LaunchTarget::Environment {
            recipe: "web".into(),
            place: Place::PodmanHost(1),
        }),
    );
    let mut moved = draft.clone();
    draft.choose_destination(DestinationKind::Folder);
    assert_eq!(draft.folder.value(), "~", "the container's home");
    draft.choose_host(1, "~".into());
    assert_eq!(draft.folder.value(), "/src/project", "the source's host");
    assert!(!draft.folder_default_waiting());

    moved.choose_host(2, "~".into());
    moved.choose_destination(DestinationKind::Folder);
    assert_eq!(moved.folder.value(), "~");
    assert!(moved.folder_default_waiting(), "host2's default is decided");
}

/// A repository identity the shared parser would not produce (a capital, an invisible character) did not come from the
/// helm, so a Clone does not carry it into the editable field; the old launcher carried it, showing one with an
/// invisible character escaped behind a "Clear repository" button. The Clone still opens on a managed checkout, with
/// nothing chosen, so one press of Launch cannot start it inside the source's own checkout (R-9T3AG: "Empty, invalid or
/// unselected repository input cannot launch, and never falls back to a previous folder"). Specified: for a capitalized
/// and a formatting-character owner, the Clone is a managed checkout with no repository chosen and an empty field.
#[test]
fn a_clone_carries_only_a_repository_the_shared_parser_reads_back() {
    for owner in ["Acme", "ac\u{202e}me"] {
        let session = checkout_session(Some(repo(owner, "bar")), None);
        let draft = LaunchDraft::clone_of(&session, Some(1));
        let checkout = draft.checkout.expect("still a managed checkout");
        assert_eq!(
            (checkout.field_text(), checkout.repo),
            (String::new(), None),
            "{owner:?}"
        );
        assert_eq!(draft.clone_source, None);
    }
}

/// R-YVWZJ, R-M7QSN and R-3AJV4: Clone's default and a template base name use "the lowest free `-clone-N`" / "its first
/// free candidate from the base through `-2` to `-50`", each advanced only by a preview that finds the name taken;
/// "Changing hosts or repositories restarts the suffix search"; "typed and fixed names get no suffix"; and "past the
/// cap the conflict shows". Specified: a taken `source-clone` moves to `-2` and `-3`; an answer about a name the draft
/// no longer holds moves nothing; a host change starts over; a template base name numbers the same way; a fixed or
/// typed name never moves; at `-50` it stops.
#[test]
fn a_taken_default_name_moves_on_and_an_exact_one_stays() {
    let session = checkout_session(Some(repo("acme", "bar")), None);
    let mut draft = LaunchDraft::clone_of(&session, Some(1));
    assert!(draft.advance_checkout_name("source-clone"));
    assert_eq!(draft.checkout_title(), "source-clone-2");
    assert!(
        !draft.advance_checkout_name("source-clone"),
        "a late answer about the old name"
    );
    assert!(draft.advance_checkout_name("source-clone-2"));
    assert_eq!(draft.checkout_title(), "source-clone-3");
    draft.choose_host(2, "~".into());
    assert_eq!(
        draft.checkout_title(),
        "source-clone",
        "another host starts over"
    );
    for _ in 2..=50 {
        let title = draft.checkout_title();
        assert!(draft.advance_checkout_name(&title));
    }
    assert_eq!(draft.checkout_title(), "source-clone-50");
    assert!(!draft.advance_checkout_name("source-clone-50"), "the cap");

    let mut template = LaunchDraft::new(Some(1), "~".into(), None);
    template.edit_name("review".into());
    template.set_template_name_kind(farhelm_proto::launcher::TemplateNameKind::Base);
    template.choose_repository(repo("acme", "bar"));
    assert!(template.advance_checkout_name("review"));
    assert_eq!(template.checkout_title(), "review-2");
    template.set_template_name_kind(farhelm_proto::launcher::TemplateNameKind::Fixed);
    assert_eq!(template.checkout_title(), "review", "a fixed name is exact");
    assert!(!template.advance_checkout_name("review"));
    template.edit_name("typed".into());
    assert!(
        !template.advance_checkout_name("typed"),
        "a typed name is exact"
    );
}

/// A Clone's untouched title is numbered from `<title>-clone`, so a template that names the checkout `<title>` brings
/// another base although the text of the name does not change, and its search starts over (R-M7QSN). Comparing only the
/// text would give `source-2` with `source` free. Specified: a Clone moved on to `source-clone-2`, then given the base
/// name `source`, is named `source`.
#[test]
fn a_base_name_equal_to_a_clones_title_starts_its_own_numbering() {
    let session = checkout_session(Some(repo("acme", "bar")), None);
    let mut draft = LaunchDraft::clone_of(&session, Some(1));
    assert!(draft.advance_checkout_name("source-clone"));
    assert_eq!(draft.checkout_title(), "source-clone-2", "the premise");
    // What applying a template with this base name does (`templates::apply`).
    draft.edit_name("source".into());
    draft.set_template_name_kind(farhelm_proto::launcher::TemplateNameKind::Base);
    assert_eq!(draft.checkout_title(), "source");
}

// ---------------------------------------------------------------------------------------------------------------------
// Taken names, lost races, the inline setup and the guarded answer, in the dialog
// ---------------------------------------------------------------------------------------------------------------------

/// New supervisors name the path before the phrase that shipped
/// launchers recognize. They cannot assume the entry is a directory.
const TAKEN: &str = "The checkout name is taken at /work/bar-fix. Either a directory with that checkout name already exists, a file or link uses it, or Farhelm has reserved it. Choose another name.";

/// Answer what the window sent on opening in send order. Give the catalog no models and the other commands before
/// the first checkout preview an empty answer, as `answer_catalog` does. Leave that preview and everything after it
/// unanswered. A draft that opens on a chosen repository asks for a preview at once.
fn answer_catalog_keeping(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    answer_opening_reads(helm, cx, 200)
}

/// [`answer_catalog_keeping`], with the catalog read answered by `catalog_status`: 200 with no models, or a failure.
fn answer_opening_reads(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    catalog_status: u16,
) -> Vec<FakeCommand> {
    let mut sent = sent(helm, cx);
    sent.sort_by_key(|command| command.id);
    let first_preview = sent
        .iter()
        .position(|command| command.path == PREVIEW)
        .expect("the premise: the opening draft asked for its preview");
    let rest = sent.split_off(first_preview);
    let mut read = false;
    for command in sent {
        if command.path.ends_with("launch-catalog") {
            read = true;
            helm.reply(command.id, catalog_status, Some(json!([])));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    assert!(
        read,
        "the premise: the launcher read the catalog before the preview"
    );
    settle(cx);
    rest
}

/// Answer the one preview among `commands` (which start with it, unanswered, in the order sent) with `status` and
/// `body`, then the commands after it as `answer_catalog_keeping` answers them, returning what the preview asked.
fn answer_preview_in(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    commands: &[FakeCommand],
    status: u16,
    body: Value,
) -> Value {
    let previews = to(commands, PREVIEW);
    let [preview] = &previews[..] else {
        panic!("one preview, not {}", previews.len());
    };
    helm.reply(preview.id, status, Some(body));
    for command in commands.iter().filter(|command| command.id > preview.id) {
        if command.path.ends_with("launch-catalog") {
            helm.reply(command.id, 200, Some(json!([])));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    settle(cx);
    preview.body.clone().unwrap()
}

/// Answer the one preview among the commands sent since the last call with `status` and `body`, returning what it
/// asked.
fn answer_preview(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    status: u16,
    body: Value,
) -> Value {
    let previews = to(&sent(helm, cx), PREVIEW);
    let [preview] = &previews[..] else {
        panic!("one preview, not {}", previews.len());
    };
    helm.reply(preview.id, status, Some(body));
    settle(cx);
    preview.body.clone().unwrap()
}

/// R-YVWZJ: Clone's default name uses "the lowest free `-clone-N`" and "preview and launch use it alike". Specified, on
/// a Clone opened on a session in a checkout of `acme/bar`: the first preview asks for `source-clone`; the helm says it
/// is taken; the next asks for `source-clone-2`, which the name field then shows, and whose ready answer is the folder
/// shown.
#[gpui::test]
fn a_taken_clone_name_is_previewed_again_with_the_next_suffix(cx: &mut TestAppContext) {
    let mut draft =
        LaunchDraft::clone_of(&checkout_session(Some(repo("acme", "bar")), None), Some(1));
    draft.choose_tab(Tab::Command);
    draft.edit_command("true".into());
    draft.choose_command_yolo(false);
    let (mut helm, cx) = launcher_on(cx, draft);
    let first = answer_catalog_keeping(&mut helm, cx);
    let asked = answer_preview_in(&mut helm, cx, &first, 409, json!(TAKEN));
    assert_eq!(asked["title"], json!("source-clone"));
    let asked = answer_preview(
        &mut helm,
        cx,
        200,
        preview_reply("/work/bar-source-clone-2", "bar-source-clone-2", 3),
    );
    assert_eq!(asked["title"], json!("source-clone-2"));
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.name.text(cx).to_string()),
        "source-clone-2"
    );
    assert_eq!(checkout_folder(cx), "/work/bar-source-clone-2");
}

/// The same host, repository and first candidate can describe two different searches. Exercise the gap before
/// redraw with hand edits, and the queued replacement after redraw with one template batch (R-ZN25R, R-SAH4H).
/// No template picks the repository, which would invalidate the preview on its own.
#[gpui::test]
fn checkout_previews_do_not_survive_a_destination_round_trip(cx: &mut TestAppContext) {
    use super::environment_launch_tests::{plain_preferences, window_with_more};
    use crate::templates::dispatch::{Origin, Reference, dispatch};
    use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};
    use farhelm_proto::ui_channel::CollectionState;

    let host = |id| TemplateFields {
        host: Some(format!("identity{id}")),
        ..Default::default()
    };
    let environment = |place| TemplateFields {
        target: Some(LaunchTarget::Environment {
            recipe: "web".into(),
            place,
        }),
        ..Default::default()
    };
    let detours = [
        ("other", host(10)),
        ("container", environment(Place::PodmanHost(1))),
        ("sandbox", environment(Place::TensorlakeAccount)),
    ];
    let templates = CollectionState {
        collection: Collection::Templates,
        meta: test_support::meta(&["other", "container", "sandbox", "back"]),
        entries: detours
            .iter()
            .cloned()
            .chain([("back", host(1))])
            .map(|(name, fields)| KeyedEntry {
                key: name.into(),
                value: json!(LaunchTemplate {
                    name: name.into(),
                    fields
                }),
            })
            .collect(),
    };
    let session = checkout_session(Some(repo("acme", "bar")), None);
    let (mut helm, cx) = window_with_more(
        cx,
        LaunchDraft::clone_of(&session, Some(1)),
        fixture_hosts(&[0, 9]),
        plain_preferences(),
        vec![templates],
    );
    let mut pending = answer_catalog_keeping(&mut helm, cx);
    click_in_body(cx, "launcher-name");
    let focused = |cx: &mut VisualTestContext| {
        read(cx, |launcher, window, cx| {
            launcher.name.focus_handle(cx).is_focused(window)
        })
    };
    assert!(focused(cx));
    let expected =
        json!({"host": 1, "expected_incarnation": 4, "repo": "acme/bar", "title": "source-clone"});
    for (name, fields) in detours {
        for redraw in [false, true] {
            for (status, body) in [
                (
                    200,
                    preview_reply("/work/bar-source-clone", "bar-source-clone", 3),
                ),
                (409, json!(TAKEN)),
                (500, json!("checkout folder unavailable")),
            ] {
                let case = format!("{name}, redraw={redraw}, status={status}");
                let before = draft(cx).preview_generation;
                if redraw {
                    cx.update(|window, cx| {
                        dispatch(
                            Origin::Sequence,
                            &[Reference::Name(name.into()), Reference::Name("back".into())],
                            window,
                            cx,
                        )
                    });
                    settle(cx);
                    assert!(
                        sent(&mut helm, cx).is_empty(),
                        "only one preview in flight for {case}"
                    );
                } else {
                    // Leave the tracker on the old key until the reply itself requests a frame.
                    cx.update(|_, cx| {
                        let launcher = layers::last_opened::<super::view::Launcher>(cx).unwrap();
                        launcher.update(cx, |launcher, _| {
                            let draft = &mut launcher.draft;
                            if let Some(target) = &fields.target {
                                draft.choose_placement(Some(target.clone()));
                                draft.choose_placement(None);
                            } else {
                                draft.choose_host(10, "~".into());
                                draft.choose_host(1, "~".into());
                            }
                        });
                    });
                }
                assert_ne!(draft(cx).preview_generation, before, "{case}");
                assert_eq!(
                    answer_preview_in(&mut helm, cx, &pending, status, body),
                    expected,
                    "{case}"
                );
                assert!(focused(cx), "{case}");
                assert_eq!(checkout_folder(cx), "", "{case}");
                assert_eq!(name_of(cx, "launcher-preview-error"), None, "{case}");
                assert_eq!(draft(cx).checkout_title(), "source-clone", "{case}");
                // Hold the replacement for the next round trip. Only the last one gets to answer for the draft.
                pending = sent(&mut helm, cx);
                assert_eq!(pending.len(), 1, "{case}");
                assert_eq!(pending[0].path, PREVIEW, "{case}");
                assert_eq!(pending[0].body.as_ref(), Some(&expected), "{case}");
            }
        }
    }
    answer_preview_in(
        &mut helm,
        cx,
        &pending,
        200,
        preview_reply("/work/bar-source-clone", "bar-source-clone", 3),
    );
    assert_eq!(checkout_folder(cx), "/work/bar-source-clone");
    assert!(sent(&mut helm, cx).is_empty());
}

/// Automatic advances and repeated choices still belong to the same search. Leaving the host and coming
/// back starts over, even if the old candidate's preview was already on its way (R-M7QSN).
#[gpui::test]
fn an_advanced_base_survives_a_repeat_but_not_a_host_round_trip(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_with_hosts(cx, command_draft(1), fixture_hosts(&[0, 9]));
    answer_catalog(&mut helm, cx, Some(json!([])));
    edit(cx, |draft| {
        draft.choose_repository(repo("acme", "bar"));
        draft.set_name("docs".into(), Some(TemplateNameKind::Base));
    });
    let generation = draft(cx).preview_generation;
    let first = answer_preview(&mut helm, cx, 409, json!(TAKEN));
    assert_eq!(first["title"], "docs");
    let [second] = &to(&sent(&mut helm, cx), PREVIEW)[..] else {
        panic!("expected the next candidate");
    };
    assert_eq!(second.body.as_ref().unwrap()["title"], "docs-2");
    assert_eq!(draft(cx).preview_generation, generation);
    edit(cx, |draft| {
        draft.choose_host(1, "~".into());
        draft.choose_placement(None);
        draft.set_name("docs".into(), Some(TemplateNameKind::Base));
    });
    assert_eq!(draft(cx).checkout_title(), "docs-2");
    assert_eq!(draft(cx).preview_generation, generation);
    edit(cx, |draft| {
        draft.choose_host(10, "~".into());
        draft.choose_host(1, "~".into());
    });
    assert_eq!(draft(cx).checkout_title(), "docs");
    assert_ne!(draft(cx).preview_generation, generation);
    assert!(sent(&mut helm, cx).is_empty());
    helm.reply(second.id, 409, Some(json!(TAKEN)));
    settle(cx);
    let fresh = answer_preview(
        &mut helm,
        cx,
        200,
        preview_reply("/work/bar-docs", "bar-docs", 3),
    );
    assert_eq!(fresh, first);
    assert_eq!(checkout_folder(cx), "/work/bar-docs");
}

/// Going to a sandbox and back in one template batch leaves every visible choice as it was, but it is still the user's
/// edit. It ends the approved launch on the plain line (R-QHP63), and neither the old preview nor its replacement may
/// start it. The draft has tried an environment before, so only the preview generation tells the two drafts apart.
#[gpui::test]
fn a_placement_round_trip_cannot_release_a_waiting_launch(cx: &mut TestAppContext) {
    use super::view::BatchApplied;
    let round_trip = |draft: &mut LaunchDraft| {
        draft.choose_placement(Some(LaunchTarget::Environment {
            recipe: "web".into(),
            place: Place::TensorlakeAccount,
        }));
        draft.choose_placement(None);
    };
    let mut opened = yolo_checkout_draft();
    round_trip(&mut opened);
    let (mut helm, cx, pending) = guarded_waiting_with(cx, opened, 200);
    cx.update(|window, cx| {
        let launcher =
            layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.apply_batch(
                move |draft, _, _| {
                    round_trip(draft);
                    Ok(BatchApplied {
                        notice: None,
                        note: None,
                        template: None,
                        switched_agent: false,
                        escalation: None,
                        folder_set: false,
                        model_set: false,
                    })
                },
                window,
                cx,
            )
        });
    });
    settle(cx);
    assert_eq!(
        canceled_line(cx).as_deref(),
        Some(super::view::LAUNCH_CANCELED)
    );
    assert!(sent(&mut helm, cx).is_empty());
    let ready = preview_reply("/work/bar-1", "bar-1", 3);
    helm.reply(pending.id, 200, Some(ready.clone()));
    settle(cx);
    let fresh = sent(&mut helm, cx);
    assert_eq!(fresh.len(), 1);
    assert_eq!(fresh[0].path, PREVIEW);
    assert_eq!(fresh[0].body, pending.body);
    answer_preview_in(&mut helm, cx, &fresh, 200, ready);
    assert_eq!(checkout_folder(cx), "/work/bar-1");
    assert_eq!(shown_refusal(cx), None, "the user's edit is no refusal");
    assert!(sent(&mut helm, cx).is_empty());
}

/// A cached refusal for an exact name would strand the matching template base on "taken". Change only the policy
/// and require a fresh preview of `docs` before the launcher can show `docs-2` and explain the suffix (R-M7QSN).
#[gpui::test]
fn a_matching_template_base_rechecks_a_taken_exact_name(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
    answer_preview(&mut helm, cx, 200, preview_reply("/work/bar-1", "bar-1", 3));

    for exact in [None, Some(TemplateNameKind::Fixed)] {
        edit(cx, |draft| draft.set_name("docs".into(), exact));
        let asked = answer_preview(&mut helm, cx, 409, json!(TAKEN));
        assert_eq!(asked["title"], "docs");
        assert_eq!(
            name_of(cx, "launcher-preview-error").as_deref(),
            Some(TAKEN)
        );
        assert!(cx.debug_bounds("launcher-name-policy").is_none());
        assert!(to(&sent(&mut helm, cx), PREVIEW).is_empty());

        edit(cx, |draft| {
            draft.set_name("docs".into(), Some(TemplateNameKind::Base));
        });
        let asked = answer_preview(&mut helm, cx, 409, json!(TAKEN));
        assert_eq!(asked["title"], "docs");
        let asked = answer_preview(
            &mut helm,
            cx,
            200,
            preview_reply("/work/bar-docs-2", "bar-docs-2", 3),
        );
        assert_eq!(asked["title"], "docs-2");
        assert_eq!(checkout_folder(cx), "/work/bar-docs-2");
        assert_eq!(
            read(cx, |launcher, _, cx| launcher.name.text(cx).to_string()),
            "docs-2"
        );
        assert_eq!(
            name_of(cx, "launcher-name-policy").as_deref(),
            Some("From template · numbered if taken")
        );
        assert_eq!(
            name_of(cx, "launcher-name-taken").as_deref(),
            Some("(docs is taken)")
        );
    }
}

/// Both searches number names, but the last candidate of the first is the base of the second. Reusing the
/// exhausted search's refusal would leave `docs-50` stuck instead of trying `docs-50-2` (R-M7QSN).
#[gpui::test]
fn a_base_matching_an_exhausted_candidate_gets_a_new_preview(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    edit(cx, |draft| {
        draft.choose_repository(repo("acme", "bar"));
        draft.set_name("docs".into(), Some(TemplateNameKind::Base));
        for _ in 2..=50 {
            assert!(draft.advance_checkout_name(&draft.checkout_title()));
        }
    });
    let last = answer_preview(&mut helm, cx, 409, json!(TAKEN));
    assert_eq!(last["title"], "docs-50");
    assert_eq!(
        name_of(cx, "launcher-preview-error").as_deref(),
        Some(TAKEN)
    );
    assert!(to(&sent(&mut helm, cx), PREVIEW).is_empty());

    edit(cx, |draft| {
        draft.set_name("docs-50".into(), Some(TemplateNameKind::Base));
    });
    let first = answer_preview(&mut helm, cx, 409, json!(TAKEN));
    assert_eq!(first["title"], "docs-50");
    let next = answer_preview(
        &mut helm,
        cx,
        200,
        preview_reply("/work/bar-docs-50-2", "bar-docs-50-2", 3),
    );
    assert_eq!(next["title"], "docs-50-2");
    assert_eq!(checkout_folder(cx), "/work/bar-docs-50-2");
}

/// A reply can reach the launcher after an edit but before the next draw follows it. A refusal for exact `docs`
/// must leave the new base at `docs` until its own preview answers, even if the folder is now free (R-ZN25R).
#[gpui::test]
fn a_taken_exact_name_reply_before_redraw_cannot_advance_a_new_base(cx: &mut TestAppContext) {
    check_reply_before_name_redraw(cx, None, false);
}

/// Fixed then base before the next draw restores both the title and the base. A reply for the first search must
/// neither advance the second nor leave it stuck on the old refusal (R-M7QSN).
#[gpui::test]
fn a_base_restored_before_redraw_gets_its_own_preview(cx: &mut TestAppContext) {
    check_reply_before_name_redraw(cx, Some(TemplateNameKind::Base), false);
}

/// A folder destination drops the entire checkout. Recreating it for the same repository in the same batch
/// must still leave the first preview unable to advance the new search.
#[gpui::test]
fn a_base_restored_after_a_folder_detour_gets_its_own_preview(cx: &mut TestAppContext) {
    check_reply_before_name_redraw(cx, Some(TemplateNameKind::Base), true);
}

/// Hold an exact or numbered preview across the edit that starts a fresh search. Only the fresh reply finds
/// the folder free, so reusing the old answer would select a different folder or leave no folder at all.
fn check_reply_before_name_redraw(
    cx: &mut TestAppContext,
    initial: Option<TemplateNameKind>,
    via_folder: bool,
) {
    let (mut helm, cx) = checkout_open(cx);
    edit(cx, |draft| {
        draft.choose_repository(repo("acme", "bar"));
        draft.set_name("docs".into(), initial);
    });
    let [pending] = &to(&sent(&mut helm, cx), PREVIEW)[..] else {
        panic!("one preview of the original title");
    };
    assert_eq!(pending.body.as_ref().unwrap()["title"], "docs");
    assert_eq!(draft(cx).name_kind, initial);

    // Deliberately skip edit's notify and settle. The outstanding reply gets the first chance to request a draw,
    // so the preview tracker still holds the original key when the callback runs.
    cx.update(|_, cx| {
        let launcher = layers::last_opened::<super::view::Launcher>(cx).unwrap();
        launcher.update(cx, |launcher, _| {
            if initial.is_some() {
                if via_folder {
                    launcher.draft.edit_folder("/work".into());
                    assert!(launcher.draft.checkout.is_none());
                }
                launcher
                    .draft
                    .set_name("docs".into(), Some(TemplateNameKind::Fixed));
                assert!(launcher.draft.numbered_base().is_none());
                if via_folder {
                    launcher.draft.choose_repository(repo("acme", "bar"));
                }
            }
            launcher
                .draft
                .set_name("docs".into(), Some(TemplateNameKind::Base));
            assert_eq!(launcher.draft.numbered_base().as_deref(), Some("docs"));
        });
    });
    helm.reply(pending.id, 409, Some(json!(TAKEN)));
    settle(cx);
    let fresh = answer_preview(
        &mut helm,
        cx,
        200,
        preview_reply("/work/bar-docs", "bar-docs", 3),
    );
    assert_eq!(fresh["title"], "docs");
    assert_eq!(checkout_folder(cx), "/work/bar-docs");
    assert_eq!(draft(cx).checkout_title(), "docs");
}

/// Clone keeps the copied title so that choosing the original repository again can restore it.
/// The notice must use the name shown for the repository that actually got the create (R-42FHY).
#[gpui::test]
fn a_refused_checkout_clone_names_only_the_shown_title(cx: &mut TestAppContext) {
    for (repository, basename, expected) in [
        ("bar", "bar-source-clone", "“source-clone” didn't start."),
        ("other", "other-1", "Session didn't start."),
    ] {
        let mut app = cx.new_app();
        let mut draft =
            LaunchDraft::clone_of(&checkout_session(Some(repo("acme", "bar")), None), Some(1));
        draft.choose_tab(Tab::Command);
        draft.edit_command("true".into());
        draft.choose_command_yolo(false);
        draft.choose_repository(repo("acme", repository));
        let (mut helm, cx) = launcher_on(&mut app, draft);
        let first = answer_catalog_keeping(&mut helm, cx);
        answer_preview_in(
            &mut helm,
            cx,
            &first,
            200,
            preview_reply(&format!("/work/{basename}"), basename, 3),
        );
        assert_eq!(checkout_folder(cx), format!("/work/{basename}"));
        test_support::click(cx, "launcher-launch");
        let creates = to(&sent(&mut helm, cx), "/api/sessions");
        assert_eq!(creates.len(), 1);
        test_support::keys(cx, "x");
        helm.reply(creates[0].id, 409, Some(json!("host busy")));
        settle(cx);
        let words = test_support::notice_words(cx).expect("the refused Clone waits");
        assert!(words.starts_with(expected), "{words}");
    }
}

/// R-3AJV4: "If another create wins the displayed path, Launch reports the conflict and re-previews, never
/// auto-submitting". Specified: with a ready preview, the create the helm refuses with its proof that nothing was
/// accepted comes back saying "... nothing was accepted; review the refreshed preview and press Launch again", a new
/// preview goes out, and no second create is sent.
#[gpui::test]
fn a_lost_race_takes_a_new_preview_and_sends_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
    answer_preview(&mut helm, cx, 200, preview_reply("/work/bar-1", "bar-1", 3));
    test_support::click(cx, "launcher-launch");
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    let words =
        "the checkout preview is no longer current; obtain a new preview before resubmitting";
    helm.reply_marked(
        create.id,
        409,
        vec![farhelm_proto::ui_channel::HelmMarker::CreateUnaccepted],
        Some(json!(words)),
    );
    settle(cx);
    assert_eq!(
        shown_refusal(cx),
        Some(format!(
            "Not launched. {words}. Nothing was created. Review the updated folder path and press Launch again."
        ))
    );
    let after = sent(&mut helm, cx);
    assert_eq!(to(&after, PREVIEW).len(), 1, "a new preview");
    assert!(to(&after, "/api/sessions").is_empty(), "nothing sent again");
}

/// A new checkout's options can make its create too large for the connection to the host. The helm checks the size in
/// one place for every kind of request and doesn't mark this refusal as proof that nothing was accepted, so the
/// launcher adds nothing about the folder. Specified: the refusal reads "Not launched." and then the helm's words
/// alone, and no new preview or create goes out.
#[gpui::test]
fn a_checkout_create_too_large_to_send_shows_the_helms_words_alone(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
    answer_preview(&mut helm, cx, 200, preview_reply("/work/bar-1", "bar-1", 3));
    test_support::click(cx, "launcher-launch");
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    let words =
        "Farhelm didn't send this request because it's too large for the connection to the host";
    helm.reply(create.id, 400, Some(json!(words)));
    settle(cx);
    assert_eq!(shown_refusal(cx), Some(format!("Not launched. {words}")));
    let after = sent(&mut helm, cx);
    assert!(to(&after, PREVIEW).is_empty(), "no new preview");
    assert!(to(&after, "/api/sessions").is_empty(), "nothing sent again");
}

/// A CLI path can end in a space. If it matches the draft, even an apparently redundant
/// Save would trim it and replace the newly discovered folder without a choice.
#[gpui::test]
fn a_matching_inline_reload_cannot_trim_the_saved_folder(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, command_draft(1));
    show_inline_setup(&mut helm, cx);
    test_support::click(cx, "checkout-folder");
    cx.simulate_input("/work ");
    test_support::click(cx, "checkout-folder-save");
    let writes = sent(&mut helm, cx);
    assert_eq!(writes.len(), 1);
    assert_eq!(
        writes[0].body,
        Some(json!({"root": "/work", "expected": null}))
    );
    helm.reply(writes[0].id, 409, Some(json!("Changed elsewhere")));
    settle(cx);
    let reads = sent(&mut helm, cx);
    assert_eq!(reads.len(), 1);
    helm.reply(
        reads[0].id,
        200,
        Some(json!({"root": "/work ", "compare_on_save": true})),
    );
    settle(cx);
    let history = sent(&mut helm, cx);
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].path, "/api/launch-history?host=1");
    assert!(name_of(cx, "checkout-folder-comparison").is_some());
    test_support::show_next_frame(cx);
    click_in_body(cx, "checkout-folder-save");
    assert!(sent(&mut helm, cx).is_empty());
}

/// A refused folder save needs a fresh comparison base before the next edit. Restart setup can hold
/// that same editor. Whichever finishes first must leave the draft read-only until the other finishes.
#[gpui::test]
fn inline_checkout_edits_wait_for_both_the_reload_and_restart_setup(cx: &mut TestAppContext) {
    for reload_first in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx, save) = submit_inline_setup(&mut app);
        helm.reply(save, 409, Some(json!("Folder refused")));
        settle(cx);
        let [get] = &sent(&mut helm, cx)[..] else {
            panic!("expected one reload after the refused save");
        };
        assert_eq!(get.method, farhelm_helm_client::Method::Get);
        assert_eq!(get.path, "/api/checkout-root");
        let field = read(cx, |launcher, _, _| launcher.checkout_default_field())
            .expect("the refused edit stays in the launcher");
        assert!(cx.update(|_, cx| field.read(cx).needs_review()));

        // Drive the child view's hold directly so the ordered helm channel doesn't dictate which
        // finishes first. Reload the same base so there is no changed value to acknowledge.
        cx.update(|_, cx| field.update(cx, |field, cx| field.hold_for_launcher(true, cx)));
        let mut finish = |cx: &mut VisualTestContext, reload: bool| {
            if reload {
                helm.reply(
                    get.id,
                    200,
                    Some(json!({"root": null, "compare_on_save": true})),
                );
            } else {
                cx.update(|_, cx| field.update(cx, |field, cx| field.hold_for_launcher(false, cx)));
            }
            settle(cx);
        };
        let try_edit = |cx: &mut VisualTestContext| {
            click_in_body(cx, "checkout-folder");
            assert!(cx.update(|window, cx| field.read(cx).focused(window, cx)));
            test_support::keys(cx, "ctrl-e x");
            cx.update(|_, cx| field.read(cx).text(cx))
        };

        finish(cx, reload_first);
        assert_eq!(
            cx.update(|_, cx| field.read(cx).needs_review()),
            !reload_first
        );
        assert_eq!(try_edit(cx), "~/checkouts", "reload_first={reload_first}");

        finish(cx, !reload_first);
        assert!(!cx.update(|_, cx| field.read(cx).needs_review()));
        assert_eq!(try_edit(cx), "~/checkoutsx", "reload_first={reload_first}");
    }
}

/// Submit the inline setup with a repository already chosen and its preview refused for lack of a folder.
/// This is the state the launcher has to recover from after either a save or a CLI change.
fn submit_inline_setup(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, u64) {
    let (helm, cx) = launcher_on(cx, command_draft(1));
    submit_inline_setup_in(helm, cx)
}

/// Use the open fixture's host roster to submit the same initial setup on host1.
fn submit_inline_setup_in(
    mut helm: FakeHelm,
    cx: &mut VisualTestContext,
) -> (FakeHelm, &mut VisualTestContext, u64) {
    show_inline_setup(&mut helm, cx);
    test_support::click(cx, "checkout-folder");
    assert!(read(cx, |launcher, window, cx| launcher
        .checkout_default_field()
        .is_some_and(|field| field.read(cx).focused(window, cx))));
    test_support::keys(cx, "~ / c h e c k o u t s");
    test_support::click(cx, "checkout-folder-save");
    let put = sent(&mut helm, cx);
    let [save] = &to(&put, "/api/checkout-root")[..] else {
        panic!("one save");
    };
    assert_eq!(
        save.body,
        Some(json!({"root": "~/checkouts", "expected": null}))
    );
    (helm, cx, save.id)
}

/// Bring the open launcher to the inline setup field on host1, which has no checkout folder: a repository is chosen and
/// its preview was refused for lack of one.
fn show_inline_setup(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let reads = sent(helm, cx);
    assert_eq!(to(&reads, "/api/launch-history?host=1").len(), 1);
    for command in reads {
        reply_checkout_launcher_read(helm, command, true);
    }
    test_support::click(cx, "launcher-destination-Managed checkout");
    settle(cx);
    assert!(
        cx.debug_bounds("launcher-checkout-setup").is_some(),
        "the field shows"
    );
    let field_read = sent(helm, cx);
    let [get] = &to(&field_read, "/api/checkout-root")[..] else {
        panic!("the field reads the default folder");
    };
    helm.reply(
        get.id,
        200,
        Some(json!({"root": null, "compare_on_save": true})),
    );
    settle(cx);
    edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
    answer_preview(helm, cx, 400, json!("no checkout folder is configured"));
    assert!(
        cx.debug_bounds("launcher-checkout-setup").is_some(),
        "choosing a repository keeps it"
    );
}

/// Settle the held save and the reads it starts. The focus assertions depend on the setup field having been removed,
/// so both paths wait for the host to confirm its new checkout folder.
fn finish_inline_setup(helm: &mut FakeHelm, cx: &mut VisualTestContext, save: u64) {
    helm.reply(save, 204, None);
    settle(cx);
    finish_folder_recheck(helm, cx);
}

/// Settle the recheck that follows a saved checkout folder: one read of the host's history and no preview until it
/// answers, then one preview, with the setup field gone.
fn finish_folder_recheck(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    let after = sent(helm, cx);
    assert!(to(&after, PREVIEW).is_empty(), "wait for the new revision");
    assert_eq!(
        to(&after, "/api/launch-history?host=1").len(),
        1,
        "setup is checked again"
    );
    assert!(
        to(&after, REPOSITORIES).is_empty(),
        "the global repository history is still current"
    );
    // Answered in the order sent, as the fake requires; the field reads its route again after a done save.
    for command in after {
        let body = match command.path.as_str() {
            "/api/launch-history?host=1" => checkout_host_history(false, 4),
            "/api/checkout-root" => json!({"root": "~/checkouts", "compare_on_save": true}),
            // Any Settings close reads the Tensorlake account again.
            "/api/tensorlake" => {
                helm.reply(command.id, 200, None);
                continue;
            }
            other => panic!("unexpected command after the save: {other}"),
        };
        helm.reply(command.id, 200, Some(body));
    }
    settle(cx);
    assert_single_refreshed_preview(helm, cx, "/home/user/checkouts/bar-1");
    assert!(
        cx.debug_bounds("launcher-checkout-setup").is_none(),
        "the host needs no setup now"
    );
}

/// A new configuration revision needs one preview. Once it answers the folder is ready without another RPC.
fn assert_single_refreshed_preview(helm: &mut FakeHelm, cx: &mut VisualTestContext, cwd: &str) {
    let commands = sent(helm, cx);
    let [preview] = commands.as_slice() else {
        panic!("one refreshed preview: {commands:?}");
    };
    assert_eq!(preview.path, PREVIEW);
    helm.reply(preview.id, 200, Some(preview_reply(cwd, "bar-1", 4)));
    settle(cx);
    assert_eq!(checkout_folder(cx), cwd);
    assert!(sent(helm, cx).is_empty(), "a preview alone starts nothing");
}

/// This one launcher must be usable as soon as its setup succeeds. Saving must check the preview and
/// checkout-folder answer again, then move focus to the repository field if it finds setup can go away.
#[gpui::test]
fn a_host_without_a_checkout_folder_offers_the_setup_inline(cx: &mut TestAppContext) {
    let (mut helm, cx, save) = submit_inline_setup(cx);
    finish_inline_setup(&mut helm, cx, save);
    assert!(
        read(cx, |launcher, window, cx| launcher
            .repository_focused(window, cx)),
        "focus moved on to the repository field"
    );
}

/// R-V4P1S: a save that finishes after another click can refresh the launcher without pulling
/// focus away from the field the user chose while the save was still pending.
#[gpui::test]
fn a_late_inline_checkout_save_keeps_focus_in_the_new_field(cx: &mut TestAppContext) {
    let (mut helm, cx, save) = submit_inline_setup(cx);
    click_in_body(cx, "launcher-name");
    let name_focused = |cx: &mut VisualTestContext| {
        read(cx, |launcher, window, cx| {
            launcher.name.focus_handle(cx).is_focused(window)
        })
    };
    assert!(name_focused(cx), "the user moved to the name during Save");
    finish_inline_setup(&mut helm, cx, save);
    assert!(name_focused(cx), "the completed save left focus alone");
}

/// Open Settings' Checkouts page as nothing in the launcher does, since the inline field already covers a missing
/// folder: a user can still get there from any other Settings page. Every read is answered, with no default folder set.
fn open_checkout_settings(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let mark = crate::focus::Mark::take(cx);
        let opener = cx.focus_handle();
        let section = crate::settings::Section::Checkouts;
        assert!(crate::settings::open_at(section, &opener, &mark, window, cx).is_some());
    });
    answer_settings_reads(helm, cx);
    assert_eq!(
        name_of(cx, "settings-heading").as_deref(),
        Some("Checkouts"),
        "the premise"
    );
}

/// Answer whatever Settings reads as it opens. None of it may be a launch-history read or a preview, which belong to
/// the launcher underneath.
fn answer_settings_reads(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    for command in sent(helm, cx) {
        assert!(!asks_about_the_checkout(&command), "{command:?}");
        let body = (command.path == "/api/checkout-root")
            .then(|| json!({"root": null, "compare_on_save": true}));
        helm.reply(command.id, 200, body);
    }
    settle(cx);
}

/// Launch's help, which is why it cannot launch while it cannot. Hovering, unlike a press, moves no focus.
fn launch_help(cx: &mut VisualTestContext) -> Option<String> {
    crate::session_list::host_rail::tests::hover_help(cx, "launcher-launch")
}

/// Whether `command` is one of the launcher's own checks of a managed checkout.
fn asks_about_the_checkout(command: &FakeCommand) -> bool {
    command.path == PREVIEW || command.path.starts_with("/api/launch-history")
}

/// R-S17GV, R-28N2Z, R-9BKQW: a user who sets the default folder in Settings rather than in the launcher's own field has
/// done what the launcher asked, so it must notice without being reopened. It must not take their place in the form
/// either: focus is Settings' to give back. Specified, with the setup field showing and focus in the session name: a
/// default folder saved in Settings, then Settings closed, reads the host's history once; until that answers, Launch
/// says it waits for the preview and creates nothing; then one new preview goes out and the setup field is gone, with
/// focus still in the name.
#[gpui::test]
fn a_folder_saved_in_settings_ends_the_setup(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, command_draft(1));
    show_inline_setup(&mut helm, cx);
    click_in_body(cx, "launcher-name");
    let name_focused = |cx: &mut VisualTestContext| {
        read(cx, |launcher, window, cx| {
            launcher.name.focus_handle(cx).is_focused(window)
        })
    };
    assert!(name_focused(cx), "the premise");
    open_checkout_settings(&mut helm, cx);
    test_support::click(cx, "checkout-folder");
    test_support::keys(cx, "~ / c h e c k o u t s");
    test_support::click(cx, "settings-footer-save-checkouts");
    let put = sent(&mut helm, cx);
    let [save] = &put[..] else {
        panic!("one save: {put:?}");
    };
    assert_eq!(save.path, "/api/checkout-root");
    helm.reply(save.id, 204, None);
    settle(cx);
    answer_settings_reads(&mut helm, cx);

    test_support::keys(cx, "escape");
    assert_eq!(name_of(cx, "settings-heading"), None, "Settings closed");
    assert!(name_focused(cx), "closing returned focus to the name");
    assert_eq!(launch_help(cx).as_deref(), Some(WAIT_FOR_PREVIEW));
    finish_folder_recheck(&mut helm, cx);
    assert!(name_focused(cx), "the recheck moved no focus");
}

/// R-S17GV, R-G2CDR: the same for a quick launch that never showed the launcher. Its refusal waits behind "Session
/// didn't start", and the user may well set the folder in Settings before opening it. Specified: a repository quick
/// launch refused for a missing folder after the user moved on waits behind its notice; opening and closing Settings
/// sends no launcher check for it; and the launcher the notice opens, once the host says its folder is set, shows no
/// setup field, asks for one new preview, and creates nothing by itself.
#[gpui::test]
fn a_folder_set_before_opening_a_refused_quick_launch_counts(cx: &mut TestAppContext) {
    let (mut helm, cx, sent_after) = quick_launch_into_a_checkout(cx);
    let [preview] = &to(&sent_after, PREVIEW)[..] else {
        panic!("the preview goes out at once");
    };
    test_support::keys(cx, "x");
    helm.reply(
        preview.id,
        400,
        Some(json!("no checkout folder is configured")),
    );
    settle(cx);
    assert!(
        !test_support::any_open(cx),
        "the premise: it waits behind its notice"
    );
    assert_eq!(
        cx.update(|_, cx| crate::notices::waiting_launch(cx).unwrap().reason),
        crate::notices::WaitingReason::Refused
    );
    open_checkout_settings(&mut helm, cx);
    test_support::keys(cx, "escape");
    answer_settings_reads(&mut helm, cx);
    assert!(!test_support::any_open(cx), "the premise: Settings closed");

    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    let reads = sent(&mut helm, cx);
    assert_eq!(to(&reads, "/api/launch-history?host=1").len(), 1);
    for command in reads {
        assert_ne!(command.path, "/api/sessions");
        let body = match command.path.as_str() {
            "/api/launch-history?host=1" => Some(checkout_host_history(false, 4)),
            "/api/launch-catalog" | REPOSITORIES => Some(json!([])),
            _ => None,
        };
        helm.reply(command.id, 200, body);
    }
    settle(cx);
    assert_eq!(cx.debug_bounds("launcher-checkout-setup"), None);
    assert_eq!(launch_help(cx).as_deref(), Some(WAIT_FOR_PREVIEW));
    assert_single_refreshed_preview(&mut helm, cx, "/home/user/checkouts/bar-1");
}

/// R-28N2Z, R-ZN25R: each recheck makes Launch wait for a new preview, so nobody pays for it who is not waiting for a
/// folder. Specified: on a host that says it needs a checkout folder, a draft in a plain folder, and a managed checkout
/// on a host that has its folder, are left alone when Settings closes: no history read and no preview, and the
/// preview the checkout has stays good.
#[gpui::test]
fn closing_settings_rechecks_no_folder_that_is_not_needed(cx: &mut TestAppContext) {
    for managed in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = launcher_on(&mut app, command_draft(1));
        for command in sent(&mut helm, cx) {
            reply_checkout_launcher_read(&mut helm, command, !managed);
        }
        settle(cx);
        if managed {
            test_support::click(cx, "launcher-destination-Managed checkout");
            edit(cx, |draft| draft.choose_repository(repo("acme", "bar")));
            answer_preview(&mut helm, cx, 200, preview_reply("/work/bar-1", "bar-1", 3));
        }
        let before = launch_help(cx);
        assert_ne!(before.as_deref(), Some(WAIT_FOR_PREVIEW), "the premise");
        open_checkout_settings(&mut helm, cx);
        test_support::keys(cx, "escape");
        answer_settings_reads(&mut helm, cx);
        assert_eq!(name_of(cx, "settings-heading"), None, "Settings closed");
        assert_eq!(launch_help(cx), before, "managed: {managed}");
    }
}

/// R-MQ2SJ: a launcher that hid to wake its host reads the folder with the new connection's preview, so a visit to
/// Settings meanwhile must not disturb the press. Specified: while a checkout press waits for its suspended host,
/// opening and closing Settings sends no launch-history read and no preview, and the wake goes on. A suspended host has
/// no answer about its folder, so this does not reach the recheck's own guard for a hidden launcher;
/// [`a_checkout_wake_ignores_a_late_folder_save_reply`] goes through that.
#[gpui::test]
fn closing_settings_leaves_a_checkout_waiting_for_its_host_alone(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = suspended_checkout(cx, None);
    press_checkout_wake(&mut helm, cx);
    open_checkout_settings(&mut helm, cx);
    test_support::keys(cx, "escape");
    answer_settings_reads(&mut helm, cx);
    assert_checkout_preparing(cx);
}

/// If the launch-history recheck fails, the supervisor can still preview the newly saved checkout folder.
#[gpui::test]
fn a_failed_checkout_folder_recheck_still_retries_the_preview(cx: &mut TestAppContext) {
    let (mut helm, cx, save) = submit_inline_setup(cx);
    helm.reply(save, 204, None);
    settle(cx);
    let after = sent(&mut helm, cx);
    assert_eq!(to(&after, "/api/launch-history?host=1").len(), 1);
    assert!(
        to(&after, PREVIEW).is_empty(),
        "the local read is still pending"
    );
    for command in after {
        match command.path.as_str() {
            "/api/launch-history?host=1" => helm.reply(command.id, 500, None),
            "/api/checkout-root" => helm.reply(
                command.id,
                200,
                Some(json!({"root": "~/checkouts", "compare_on_save": true})),
            ),
            other => panic!("unexpected read after the save: {other}"),
        }
    }
    settle(cx);
    assert_single_refreshed_preview(&mut helm, cx, "/home/user/checkouts/bar-1");
    test_support::click(cx, "launcher-search-box");
    test_support::keys(cx, "f o l d e r : n o p e");
    assert_eq!(
        name_of(cx, "launcher-search-message").as_deref(),
        Some("No folder matches"),
        "the history read before is still searched"
    );
}

/// Changing hosts while setup is rechecked still needs the saved revision. The first host's reply
/// is obsolete and cannot release the preview for the new destination.
#[gpui::test]
fn switching_hosts_during_checkout_setup_waits_for_the_new_hosts_revision(cx: &mut TestAppContext) {
    let fleet = super::view_tests::fixture_hosts(&[0, 9]);
    let (helm, cx) = super::view_tests::launcher_with_hosts(cx, command_draft(1), fleet);
    let (mut helm, cx, save) = submit_inline_setup_in(helm, cx);
    helm.reply(save, 204, None);
    settle(cx);
    let first = sent(&mut helm, cx);
    assert_eq!(to(&first, "/api/launch-history?host=1").len(), 1);
    assert!(to(&first, PREVIEW).is_empty());

    test_support::click(cx, "launcher-host");
    test_support::click(cx, "launcher-host-option-10");
    assert_eq!(draft(cx).host, Some(10));
    let second = sent(&mut helm, cx);
    let [history] = second.as_slice() else {
        panic!("wait only for the new host's history: {second:?}");
    };
    assert_eq!(history.path, "/api/launch-history?host=10");

    for command in first {
        let body = match command.path.as_str() {
            "/api/launch-history?host=1" => checkout_host_history(false, 4),
            "/api/checkout-root" => json!({"root": "~/checkouts", "compare_on_save": true}),
            other => panic!("unexpected read after the save: {other}"),
        };
        helm.reply(command.id, 200, Some(body));
    }
    settle(cx);
    assert!(
        to(&sent(&mut helm, cx), PREVIEW).is_empty(),
        "host1 cannot release host10's preview"
    );
    helm.reply(history.id, 200, Some(checkout_host_history(false, 4)));
    settle(cx);
    let commands = sent(&mut helm, cx);
    let [preview] = commands.as_slice() else {
        panic!("one preview on the new host: {commands:?}");
    };
    assert_eq!(preview.path, PREVIEW);
    assert_eq!(preview.body.as_ref().unwrap()["host"], json!(10));
    let cwd = "/work/on-host10";
    let mut reply = preview_reply(cwd, "on-host10", 4);
    reply["host"] = json!("10");
    reply["installation_identity"] = json!("identity10");
    helm.reply(preview.id, 200, Some(reply));
    settle(cx);
    assert_eq!(checkout_folder(cx), cwd);
    assert!(to(&sent(&mut helm, cx), PREVIEW).is_empty());
}

/// The launcher's pending folder recheck cannot follow a host while it is hidden for Resume.
/// The wake uses its new connection's preview and completes the original press.
#[gpui::test]
fn a_checkout_wake_retires_a_pending_folder_recheck(cx: &mut TestAppContext) {
    checkout_wake_during_folder_save(cx, true);
}

/// A Save reply that arrives after Resume has been pressed must not add a visible-only recheck to the held launch.
#[gpui::test]
fn a_checkout_wake_ignores_a_late_folder_save_reply(cx: &mut TestAppContext) {
    checkout_wake_during_folder_save(cx, false);
}

/// Hold a save or its follow-up history read through the same wake. Both must preserve the original press.
fn checkout_wake_during_folder_save(cx: &mut TestAppContext, save_before_wake: bool) {
    let fleet = fixture_hosts(&[0, 11]);
    let mut host: HostView = serde_json::from_value(fleet.entries[1].value.clone()).unwrap();
    assert_eq!(host.id, 12);
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    let (helm, cx) = launcher_with_hosts(cx, command_draft(1), fleet);
    let (mut helm, cx, save) = submit_inline_setup_in(helm, cx);
    if save_before_wake {
        helm.reply(save, 204, None);
        settle(cx);
    }
    let old_reads = sent(&mut helm, cx);
    assert_eq!(
        to(&old_reads, "/api/launch-history?host=1").len(),
        usize::from(save_before_wake)
    );
    assert!(to(&old_reads, PREVIEW).is_empty());

    test_support::click(cx, "launcher-host");
    test_support::click(cx, "launcher-host-option-12");
    assert_eq!(draft(cx).host, Some(host.id));
    assert_eq!(
        draft(cx).checkout.and_then(|checkout| checkout.repo),
        Some(repo("acme", "bar"))
    );
    let resume = press_checkout_wake(&mut helm, cx);

    if !save_before_wake {
        helm.reply(save, 204, None);
    }
    for command in old_reads {
        let reply = match command.path.as_str() {
            "/api/launch-history?host=1" => checkout_host_history(false, 4),
            "/api/checkout-root" => json!({"root": "~/checkouts", "compare_on_save": true}),
            other => panic!("unexpected read after the save: {other}"),
        };
        helm.reply(command.id, 200, Some(reply));
    }
    helm.reply(resume.id, 200, None);
    settle(cx);
    // The footer's editor can reload its own saved value. The hidden launcher sends no setup recheck of its own.
    for command in sent(&mut helm, cx) {
        assert_eq!(command.path, "/api/checkout-root");
        helm.reply(
            command.id,
            200,
            Some(json!({"root": "~/checkouts", "compare_on_save": true})),
        );
    }
    connect_checkout_host(&mut helm, cx, &mut host);
    let preview = hold_woken_preview(&mut helm, cx, &host, "");
    let mut reply = woken_checkout_reply(&host, "bar-1");
    reply["config_revision"] = json!(4);
    preview.reply(&mut helm, 200, reply);
    settle(cx);
    let commands = sent(&mut helm, cx);
    let [create] = commands.as_slice() else {
        panic!("the original press should send one create: {commands:?}");
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["expected_incarnation"], host.incarnation);
    assert_eq!(body["github_checkout"]["preview"]["config_revision"], 4);
    assert!(!test_support::any_open(cx));
}

/// A new sandbox uses the same repository history even when the currently selected host needs a checkout folder.
/// Its Folder line offers that choice before it can say where the clone will go.
#[gpui::test]
fn new_sandbox_uses_global_repositories_without_the_source_hosts_checkout_folder(
    cx: &mut TestAppContext,
) {
    use super::environment_launch_tests::{plain_preferences, window_with};
    use super::view_tests::{fixture_hosts, pick_host_menu_row};
    use farhelm_proto::tensorlake::SshKeyStatus;

    let (mut helm, cx) = window_with(
        cx,
        command_draft(1),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
    );
    let reads = sent(&mut helm, cx);
    assert_eq!(to(&reads, REPOSITORIES).len(), 1);
    assert_eq!(to(&reads, "/api/launch-history?host=1").len(), 1);
    for read in reads {
        match read.path.as_str() {
            REPOSITORIES => helm.reply(read.id, 200, Some(repositories(&[("acme", "bar")]))),
            "/api/tensorlake" => helm.reply(
                read.id,
                200,
                Some(json!(super::environment_tests::account(
                    true,
                    SshKeyStatus::NotCreated
                ))),
            ),
            _ => reply_checkout_launcher_read(&mut helm, read, true),
        }
    }
    settle(cx);
    test_support::click(cx, "launcher-destination-Managed checkout");
    assert!(
        cx.debug_bounds("launcher-checkout-setup").is_some(),
        "the original host has no folder configured"
    );
    pick_host_menu_row(cx, "launcher-host-option-New sandbox");
    assert!(draft(cx).target.is_some());
    assert_eq!(draft(cx).destination_kind(), DestinationKind::Checkout);
    assert_folder_status(
        cx,
        "launcher-preview-unselected",
        "launcher-preview-message",
        "Select a repository",
    );
    click_in_body(cx, "launcher-repository");
    assert!(read(cx, |launcher, window, cx| launcher
        .repository_focused(window, cx)));
    assert!(cx.debug_bounds("launcher-checkout-setup").is_none());
    assert!(name_of(cx, "launcher-repository-option-acme/bar").is_some());
    assert!(
        to(&sent(&mut helm, cx), REPOSITORIES).is_empty(),
        "switching to New sandbox does not read again"
    );
    test_support::click(cx, "launcher-repository-option-acme/bar");
    assert_folder_status(
        cx,
        "launcher-preview-environment",
        "launcher-preview-message",
        "Cloned inside the new environment once it starts",
    );
}

/// A CLI change can end setup without resolving the user's edit. The preview follows the saved default and then
/// the next host's override. The refused edit stays available separately, and only an explicit Save after review
/// can replace the default. Neither the refusal nor the correction should launch the session.
#[gpui::test]
fn a_stale_inline_checkout_save_refreshes_the_preview_and_keeps_the_refusal(
    cx: &mut TestAppContext,
) {
    let (helm, cx) = launcher_with_hosts(cx, command_draft(1), fixture_hosts(&[0, 9]));
    let (mut helm, cx, save) = submit_inline_setup_in(helm, cx);
    let reason = "This checkout setting changed elsewhere.";
    helm.reply(save, 409, Some(json!(reason)));
    settle(cx);
    let reads = sent(&mut helm, cx);
    let [get] = reads.as_slice() else {
        panic!("one refetch should follow the refusal: {reads:?}");
    };
    assert_eq!(get.path, "/api/checkout-root");
    assert_eq!(get.method, farhelm_helm_client::Method::Get);
    helm.reply(
        get.id,
        200,
        Some(json!({"root": "~/cli", "compare_on_save": true})),
    );
    settle(cx);
    let refreshed = sent(&mut helm, cx);
    let [history] = refreshed.as_slice() else {
        panic!("only checkout setup is rechecked before the preview: {refreshed:?}");
    };
    assert_eq!(history.path, "/api/launch-history?host=1");
    helm.reply(history.id, 200, Some(checkout_host_history(false, 4)));
    settle(cx);
    assert_single_refreshed_preview(&mut helm, cx, "/home/user/cli/bar-1");
    assert!(cx.debug_bounds("launcher-checkout-setup").is_none());
    assert_eq!(
        test_support::label(cx, "checkout-folder-error").as_deref(),
        Some(reason)
    );
    assert!(name_of(cx, "launcher-checkout-default-note").is_some());
    assert!(name_of(cx, "checkout-folder-comparison").is_some_and(|words| words.contains("~/cli")));
    let field = read(cx, |launcher, _, _| launcher.checkout_default_field())
        .expect("the refused edit still has its original field");
    assert_eq!(cx.update(|_, cx| field.read(cx).text(cx)), "~/checkouts");
    test_support::show_next_frame(cx);
    click_in_body(cx, "checkout-folder-save");
    assert!(
        sent(&mut helm, cx).is_empty(),
        "Save cannot accept the change"
    );

    // Host10 already has its own folder. Its history reports that setup is unnecessary, and its preview
    // uses that override both before and after the user corrects the default.
    click_in_body(cx, "launcher-host");
    test_support::click(cx, "launcher-host-option-10");
    assert_eq!(draft(cx).host, Some(10));
    let requests = sent(&mut helm, cx);
    assert_eq!(to(&requests, "/api/launch-history?host=10").len(), 1);
    assert_eq!(to(&requests, PREVIEW).len(), 1);
    let override_path = "/srv/override/bar-1";
    let override_preview = |revision| {
        let mut reply = preview_reply(override_path, "bar-1", revision);
        reply["host"] = json!("10");
        reply["installation_identity"] = json!("identity10");
        reply
    };
    for request in requests {
        let body = match request.path.as_str() {
            "/api/launch-history?host=10" => checkout_host_history(false, 4),
            PREVIEW => override_preview(4),
            other => panic!("unexpected command on host change: {other}"),
        };
        helm.reply(request.id, 200, Some(body));
    }
    settle(cx);
    assert!(cx.debug_bounds("launcher-checkout-setup").is_none());
    assert_eq!(checkout_folder(cx), override_path);
    click_in_body(cx, "checkout-folder");
    assert!(cx.update(|window, cx| field.read(cx).focused(window, cx)));
    test_support::keys(cx, "ctrl-e 2");
    assert_eq!(cx.update(|_, cx| field.read(cx).text(cx)), "~/checkouts2");
    // click_in_body scrolls and clicks without presenting a frame. Both the edited comparison
    // and the newly available Save need their own presentation before a press can authorize them.
    test_support::show_next_frame(cx);
    // Keep my edit goes away once pressed. Focus has to land in the kept text. Recovery to the closest control
    // took it to the Host picker instead, where a second Enter would act on something else.
    for _ in 0..5 {
        if test_support::focus_in(cx, "checkout-folder-keep") {
            break;
        }
        test_support::keys(cx, "tab");
    }
    assert!(test_support::focus_in(cx, "checkout-folder-keep"));
    test_support::keys(cx, "enter");
    test_support::show_next_frame(cx);
    assert!(
        cx.update(|window, cx| field.read(cx).focused(window, cx)),
        "focus went to {:?}",
        test_support::focused_id(cx)
    );
    test_support::keys(cx, "enter");
    test_support::show_next_frame(cx);
    assert_eq!(cx.update(|_, cx| field.read(cx).text(cx)), "~/checkouts2");
    assert!(name_of(cx, "checkout-folder-comparison").is_none());
    assert!(
        sent(&mut helm, cx).is_empty(),
        "Keep only acknowledges the new base"
    );
    assert_eq!(checkout_folder(cx), override_path);
    click_in_body(cx, "checkout-folder-save");
    let writes = sent(&mut helm, cx);
    let [write] = writes.as_slice() else {
        panic!("one explicit correction: {writes:?}");
    };
    assert_eq!(write.method, farhelm_helm_client::Method::Put);
    assert_eq!(write.path, "/api/checkout-root");
    assert_eq!(
        write.body,
        Some(json!({"root": "~/checkouts2", "expected": "~/cli"}))
    );
    helm.reply(write.id, 204, None);
    settle(cx);
    let reads = sent(&mut helm, cx);
    assert_eq!(to(&reads, "/api/launch-history?host=10").len(), 1);
    assert_eq!(to(&reads, "/api/checkout-root").len(), 1);
    for request in reads {
        assert_eq!(request.method, farhelm_helm_client::Method::Get);
        let body = match request.path.as_str() {
            "/api/launch-history?host=10" => checkout_host_history(false, 5),
            "/api/checkout-root" => json!({"root": "~/checkouts2", "compare_on_save": true}),
            other => panic!("unexpected command before the new revision: {other}"),
        };
        helm.reply(request.id, 200, Some(body));
    }
    settle(cx);
    let refreshed = sent(&mut helm, cx);
    let [preview] = refreshed.as_slice() else {
        panic!("one preview after the correction: {refreshed:?}");
    };
    assert_eq!(preview.path, PREVIEW);
    assert_eq!(preview.body.as_ref().unwrap()["host"], json!(10));
    helm.reply(preview.id, 200, Some(override_preview(5)));
    settle(cx);
    assert_eq!(checkout_folder(cx), override_path);
    assert!(cx.debug_bounds("launcher-checkout-setup").is_none());
    assert!(cx.debug_bounds("checkout-folder").is_none());
    assert!(sent(&mut helm, cx).is_empty());
}

/// A Codex launch with YOLO chosen, into a managed checkout of `acme/bar` previewed ready, launched, refused for YOLO by
/// a host that asks first, and answered "Start guarded session instead": the moment the guarded launch waits for its
/// new preview. Returns that preview's command, unanswered, once it is checked that no create went out with it.
fn guarded_waiting(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, FakeCommand) {
    guarded_waiting_after(cx, None, 200)
}

/// Wait at the guarded answer's fresh preview of New's create, optionally with a template base name, and with the
/// catalog read answered by `catalog_status`. Only New and Clone wait on one: Replace with holds the source's folder
/// and never starts a managed checkout.
fn guarded_waiting_after<'a>(
    cx: &'a mut TestAppContext,
    base: Option<&str>,
    catalog_status: u16,
) -> (FakeHelm, &'a mut VisualTestContext, FakeCommand) {
    let mut draft = yolo_checkout_draft();
    if let Some(base) = base {
        draft.edit_name(base.into());
        draft.set_template_name_kind(farhelm_proto::launcher::TemplateNameKind::Base);
    }
    guarded_waiting_with(cx, draft, catalog_status)
}

/// [`guarded_waiting_after`] for a New `draft` that starts in YOLO mode in a managed checkout.
fn guarded_waiting_with(
    cx: &mut TestAppContext,
    draft: LaunchDraft,
    catalog_status: u16,
) -> (FakeHelm, &mut VisualTestContext, FakeCommand) {
    let (mut helm, cx) = launcher_on(cx, draft);
    let first = answer_opening_reads(&mut helm, cx, catalog_status);
    answer_preview_in(
        &mut helm,
        cx,
        &first,
        200,
        preview_reply("/work/bar-1", "bar-1", 3),
    );
    let preview = answer_guarded(&mut helm, cx);
    (helm, cx, preview)
}

/// New on host1 with Codex and YOLO chosen, into a managed checkout of `acme/bar`.
fn yolo_checkout_draft() -> LaunchDraft {
    let mut draft = LaunchDraft::new(
        Some(1),
        "~".into(),
        Some(farhelm_proto::LaunchPermission::Yolo),
    );
    let _ = draft.choose_harness(farhelm_proto::LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(farhelm_proto::LaunchPermission::Yolo));
    draft.choose_repository(repo("acme", "bar"));
    draft
}

/// Press Launch on [`yolo_checkout_draft`] with its preview ready, have the host refuse YOLO, and answer the question
/// with "Start guarded session instead". Returns the new preview the answer waits for, unanswered.
fn answer_guarded(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> FakeCommand {
    test_support::click(cx, "launcher-launch");
    let creates = to(&sent(helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create, not {}", creates.len());
    };
    helm.reply_marked(
        create.id,
        409,
        vec![farhelm_proto::ui_channel::HelmMarker::YoloConfirmation],
        Some(json!("YOLO launches on host1 need --yolo")),
    );
    settle(cx);
    assert_eq!(
        name_of(cx, "prompt-alternative-0").as_deref(),
        Some("Start guarded session instead"),
        "the premise: the question offers the guarded answer"
    );
    test_support::click(cx, "prompt-alternative-0");
    let after = sent(helm, cx);
    assert!(
        to(&after, "/api/sessions").is_empty(),
        "no launch before the preview"
    );
    let [preview] = &to(&after, PREVIEW)[..] else {
        panic!("the new preview");
    };
    preview.clone()
}

/// The reason in the refusal alert for a launch dropped because something other than the user's edit asked for a new
/// preview.
fn overtaken() -> Option<String> {
    Some(format!("Not launched. {}", super::view::PREVIEW_OVERTAKEN))
}

/// The plain line saying that the user's own edit ended a waiting launch, if it is shown.
fn canceled_line(cx: &mut VisualTestContext) -> Option<String> {
    name_of(cx, "launcher-canceled")
}

/// R-F8ZQN: the YOLO question's guarded answer launches "guarded instead"; switching to Guarded is an agent-choice
/// change, which R-ZN25R says "invalidate[s] an undispatched checkout preview". The old launcher waited for the new
/// preview and then submitted once (its `GuardedSubmitStamp`); refusing instead would turn the answer into a dead end.
/// Specified: once the new preview answers ready, one create goes out with that preview, guarded and without YOLO
/// consent. (This ran through Replace with until Replace with stopped offering a managed checkout; the wait itself is
/// New's.)
#[gpui::test]
fn the_guarded_answer_waits_for_the_new_preview_then_launches_once(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create once ready, not {}", creates.len());
    };
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["launch"]["permissions"], json!("guarded"));
    assert_eq!(body["confirm_yolo"], json!(false));
    assert_eq!(
        body["github_checkout"]["preview"]["cwd"],
        json!("/work/bar-1")
    );
}

/// R-JKVMN: the guarded answer is for the folder shown with the question. Another session can take that folder while the
/// question is open. Specified: a new preview naming another folder sends no create, the alert says so beside that
/// folder, and the next press launches there, guarded.
#[gpui::test]
fn the_guarded_answer_does_not_launch_in_another_folder(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    let moved = preview_reply("/work/bar-2", "bar-2", 3);
    helm.reply(preview.id, 200, Some(moved));
    settle(cx);
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    assert_eq!(shown_refusal(cx).as_deref(), Some(FOLDER_CHANGED));
    assert_eq!(checkout_folder(cx), "/work/bar-2");
    test_support::click(cx, "launcher-launch");
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create from the fresh press, not {}", creates.len());
    };
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["cwd"], "/work/bar-2");
    assert_eq!(body["launch"]["permissions"], "guarded");
}

/// R-3AJV4: Launch re-previews, "never auto-submitting or picking another directory". A hidden quick launch follows
/// its own base name's numbering, but the guarded answer's wait is in a launcher the user sees, whose name changing is
/// for the user to look at before pressing Launch again. Specified: a guarded wait on a template base name `review`,
/// whose new preview is answered taken and the next candidate's ready, sends no create, and the alert says that the
/// folder was looked up again (R-QHP63).
#[gpui::test]
fn a_guarded_wait_does_not_follow_a_taken_base_name(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting_after(cx, Some("review"), 200);
    assert_eq!(
        preview.body.as_ref().unwrap()["title"],
        json!("review"),
        "the premise: the guarded wait previews the base name"
    );
    helm.reply(preview.id, 409, Some(json!(TAKEN)));
    settle(cx);
    let asked = answer_preview(
        &mut helm,
        cx,
        200,
        preview_reply("/work/bar-review-2", "bar-review-2", 3),
    );
    assert_eq!(
        asked["title"],
        json!("review-2"),
        "the premise: the name moved on"
    );
    assert!(
        to(&sent(&mut helm, cx), "/api/sessions").is_empty(),
        "no create"
    );
    assert_eq!(shown_refusal(cx), overtaken());
}

/// The old cases "guarded checkout answer ... is cancelled by edit" and "... by close": the waiting launch answers for
/// the draft as it was answered, so an edit (here the initial prompt, which no preview depends on, so only the edit's
/// own rule can cancel it) or closing the launcher cancels it. Specified: for each, the ready preview that follows sends
/// no create.
///
/// The user was told that the launch was on its way, so the edit that ends it says so (R-QHP63), on a plain line and not
/// as a refusal. Specified: the line shows after the first typed character and stays through the second, no alert shows,
/// and the next press takes the line away and launches once.
#[gpui::test]
fn an_edit_cancels_the_guarded_answers_waiting_launch(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    click_in_body(cx, "launcher-prompt");
    assert_eq!(canceled_line(cx), None, "the premise: nothing edited yet");
    for (key, prompt) in [("h", "h"), ("i", "hi")] {
        test_support::keys(cx, key);
        assert_eq!(
            draft(cx).prompt,
            prompt,
            "the premise: the edit reached the draft"
        );
        assert_eq!(
            canceled_line(cx).as_deref(),
            Some(super::view::LAUNCH_CANCELED),
            "after {prompt}"
        );
    }
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    assert_eq!(shown_refusal(cx), None, "the user's edit is no refusal");

    test_support::click(cx, "launcher-launch");
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create from the next press, not {}", creates.len());
    };
    helm.reply(create.id, 409, Some(json!("The test refused the create")));
    settle(cx);
    assert_eq!(canceled_line(cx), None, "the press took the line away");
}

/// A choice button reports every press, one on the choice already shown included. That changes nothing, so it must not
/// end the waiting launch, let alone say that the user changed the setup (R-QHP63). Specified, while the guarded answer
/// waits: a click on Guarded, and Enter there, which also presses Launch, show neither a line nor an alert and send
/// nothing; the ready preview then sends the one create.
#[gpui::test]
fn choosing_the_same_permission_keeps_the_waiting_launch(cx: &mut TestAppContext) {
    const GUARDED: &str = "launcher-permissions-Guarded";
    for enter in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx, preview) = guarded_waiting(&mut app);
        assert_eq!(
            draft(cx).agent.permissions,
            Some(farhelm_proto::LaunchPermission::Guarded),
            "the premise: Guarded is chosen"
        );
        if enter {
            for _ in 0..80 {
                if test_support::focus_in(cx, GUARDED) {
                    break;
                }
                test_support::keys(cx, "tab");
            }
            assert!(
                test_support::focus_in(cx, GUARDED),
                "the premise: Tab reaches the chosen permission"
            );
            test_support::keys(cx, "enter");
        } else {
            click_in_body(cx, GUARDED);
        }
        assert_eq!(canceled_line(cx), None, "enter: {enter}");
        assert_eq!(shown_refusal(cx), None, "enter: {enter}");
        assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
        helm.reply(
            preview.id,
            200,
            Some(preview_reply("/work/bar-1", "bar-1", 3)),
        );
        settle(cx);
        assert_eq!(
            to(&sent(&mut helm, cx), "/api/sessions").len(),
            1,
            "enter: {enter}"
        );
    }
}

/// Choosing an agent whose Restart needs hooks asks about setting them up, and a launch must not go out past that open
/// question (R-MDAXG). A press on the agent already chosen keeps the waiting launch, so it must not ask. Specified for
/// Grok Build, while the guarded answer waits: a click on its chip reads no hook setting and opens no question; the
/// ready preview then sends the one create.
#[gpui::test]
fn choosing_the_same_agent_asks_nothing_beside_the_waiting_launch(cx: &mut TestAppContext) {
    let mut opened = yolo_checkout_draft();
    let _ = opened.choose_harness(farhelm_proto::LaunchHarness::GrokBuild, None, None);
    opened.choose_permissions(Some(farhelm_proto::LaunchPermission::Yolo));
    let (mut helm, cx, preview) = guarded_waiting_with(cx, opened, 200);
    click_in_body(cx, "launcher-harness-Grok Build 2.x");
    assert_eq!(
        draft(cx).agent.harness,
        Some(farhelm_proto::LaunchHarness::GrokBuild)
    );
    assert_eq!(canceled_line(cx), None);
    let after = sent(&mut helm, cx);
    assert!(
        !after
            .iter()
            .any(|command| command.path.starts_with("/api/agent-hook-setup")),
        "the hook setting was read, so a question can open: {:?}",
        after
            .iter()
            .map(|command| &command.path)
            .collect::<Vec<_>>()
    );
    assert!(to(&after, "/api/sessions").is_empty());
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert_eq!(to(&sent(&mut helm, cx), "/api/sessions").len(), 1);
}

/// Choosing another agent ends the waiting launch, and the launcher says so. An answer to the setup question that follows
/// asks for a launch of its own. Why: when that is refused, "Launch canceled" beside the new reason would be about
/// another launch. Specified: after Grok Build ends the wait and the host fails to name the new checkout's folder, "Launch
/// without" sends no create, shows its own reason and takes the line away.
#[gpui::test]
fn a_refused_setup_answer_takes_the_canceled_line_away(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    click_in_body(cx, "launcher-harness-Grok Build 2.x");
    assert_eq!(
        canceled_line(cx).as_deref(),
        Some(super::view::LAUNCH_CANCELED),
        "the premise: the choice ended the waiting launch"
    );
    // The helm answers these in the order they were sent, so the folder lookups before the setup read go first.
    let after = sent(&mut helm, cx);
    let read = after
        .iter()
        .position(|command| command.path == "/api/agent-hook-setup/grok")
        .expect("the choice read the setup setting");
    let failed = || Some(json!("The test refused the lookup"));
    helm.reply(preview.id, 500, failed());
    for command in &after[..read] {
        assert_eq!(command.path, PREVIEW);
        helm.reply(command.id, 500, failed());
    }
    helm.reply(after[read].id, 200, Some(json!({ "enabled": false })));
    settle(cx);
    test_support::click(cx, "prompt-alternative-1");
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    let reason = shown_refusal(cx).expect("the answer says why it did not launch");
    assert!(reason.starts_with("Not launched. "), "{reason}");
    assert_eq!(canceled_line(cx), None);
}

/// A second press of Launch asks for the launch that already waits for its checkout folder. Why: it used to be refused
/// with "wait before launching" while the launch still went out, and the press then counted as the user moving on, so the
/// session started without opening (R-C6E1B). Specified: a second press during the wait shows no refusal and sends
/// nothing; the ready preview then sends one create, and its session opens. A key pressed after the second press, while
/// the launch still waits, counts as moving on, so then nothing opens.
#[gpui::test]
fn a_second_press_takes_over_the_waiting_launch(cx: &mut TestAppContext) {
    let (mut helm, cx, create) = pressed_twice(cx, None);
    super::launch_tests::created(&mut helm, cx, create.id, "b");
    assert_eq!(super::launch_tests::selected(cx).as_deref(), Some("b"));
}

/// See [`a_second_press_takes_over_the_waiting_launch`]: only that press counts as an answer, not what comes after it.
#[gpui::test]
fn moving_on_after_the_second_press_opens_nothing(cx: &mut TestAppContext) {
    // Tab, since a typed character could edit the setup and end the wait.
    let (mut helm, cx, create) = pressed_twice(cx, Some("tab"));
    let before = super::launch_tests::selected(cx);
    super::launch_tests::created(&mut helm, cx, create.id, "b");
    assert_eq!(super::launch_tests::selected(cx), before);
}

/// R-QR5S8: a refused template shortcut's line lasts until the next Launch press. The press that takes over a waiting
/// launch is one too, and the line would otherwise read as its answer. Specified: a template refused during the wait
/// shows its line, a second press removes it and shows no refusal, and the preview then sends the one create.
#[gpui::test]
fn a_second_press_takes_a_refused_templates_line_away(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    cx.update(|window, cx| {
        let launcher =
            layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
        let refusal = crate::host_text::HostSentence::new("refused").text("No such template");
        launcher.update(cx, |launcher, cx| {
            launcher.apply_batch(move |_, _, _| Err(refusal), window, cx);
        });
    });
    settle(cx);
    assert!(name_of(cx, "launcher-note").is_some(), "the premise");
    test_support::click(cx, "launcher-launch");
    assert_eq!(name_of(cx, "launcher-note"), None);
    assert_eq!(shown_refusal(cx), None);
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert_eq!(to(&sent(&mut helm, cx), "/api/sessions").len(), 1);
}

/// Press Launch again while the guarded launch waits, press the key `then` if given, answer the preview, and return the
/// one create that went out.
fn pressed_twice<'a>(
    cx: &'a mut TestAppContext,
    then: Option<&str>,
) -> (FakeHelm, &'a mut VisualTestContext, FakeCommand) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    test_support::click(cx, "launcher-launch");
    assert_eq!(shown_refusal(cx), None);
    if let Some(key) = then {
        test_support::keys(cx, key);
    }
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create for both presses, not {}", creates.len());
    };
    let create = create.clone();
    (helm, cx, create)
}

/// A model typed while a launch waits must not be left out of it (R-BFTM7). The waiting launch was made before the text,
/// so it cannot carry it. Specified, with an id typed and still in the model field: a press says to settle the model and
/// ends the wait, so the ready preview sends nothing even once Escape has discarded the text; without that press, the
/// preview's answer shows the same reason and sends nothing either.
#[gpui::test]
fn a_model_typed_during_the_wait_is_never_left_out(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    typed_model_stops_the_wait(&mut helm, cx, &preview, true);
}

/// See [`a_model_typed_during_the_wait_is_never_left_out`]: the preview can arrive before any second press.
#[gpui::test]
fn a_model_being_typed_as_the_preview_arrives_is_never_left_out(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    typed_model_stops_the_wait(&mut helm, cx, &preview, false);
}

/// Type a model id during the wait, press Launch and then Escape if `press`, and answer the preview. The press calls the
/// launcher's own handler, because real input settles the text first where it can be settled, and this is about text
/// that is still unapplied when the press is judged.
fn typed_model_stops_the_wait(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    preview: &FakeCommand,
    press: bool,
) {
    const REASON: &str = "Not launched. Choose a model before launching";
    click_in_body(cx, "launcher-model");
    test_support::keys(cx, "z z z");
    assert_eq!(
        canceled_line(cx),
        None,
        "the premise: typing alone does not end the wait"
    );
    if press {
        cx.update(|window, cx| {
            let launcher =
                layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
            launcher.update(cx, |launcher, cx| launcher.press(window, cx));
        });
        settle(cx);
        assert_eq!(shown_refusal(cx).as_deref(), Some(REASON));
        // With the text gone nothing but the ended wait holds the launch back.
        test_support::keys(cx, "escape");
        assert!(test_support::any_open(cx));
        assert_ne!(super::view_tests::model_text(cx), "zzz");
    }
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert!(to(&sent(helm, cx), "/api/sessions").is_empty());
    if !press {
        assert_eq!(shown_refusal(cx).as_deref(), Some(REASON));
    }
}

/// Apply a template to the open launcher as a shortcut does. It sets the initial prompt, and shows `banner` if given.
fn pick_template(cx: &mut VisualTestContext, banner: Option<&'static str>) {
    use super::view::{BatchApplied, Note};
    cx.update(|window, cx| {
        let launcher =
            layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.apply_batch(
                move |draft, _, _| {
                    draft.edit_prompt("from the template".into());
                    Ok(BatchApplied {
                        notice: None,
                        note: banner.map(|words| {
                            Note::Banner(crate::host_text::HostSentence::new("banner").text(words))
                        }),
                        template: None,
                        switched_agent: false,
                        escalation: None,
                        folder_set: false,
                        model_set: false,
                    })
                },
                window,
                cx,
            )
        });
    });
    settle(cx);
}

/// A template applied while a launch waits is an edit that ends it (R-QHP63), and it can bring a banner of its own. Why:
/// the banner must not hide that the launch is gone. Specified: both show, and the next template, which ends nothing,
/// takes the line away.
#[gpui::test]
fn a_template_that_ends_a_waiting_launch_says_so_beside_its_banner(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = guarded_waiting(cx);
    pick_template(cx, Some("Choose a folder"));
    assert_eq!(
        name_of(cx, "launcher-banner").as_deref(),
        Some("Choose a folder")
    );
    assert_eq!(
        canceled_line(cx).as_deref(),
        Some(super::view::LAUNCH_CANCELED)
    );
    pick_template(cx, None);
    assert_eq!(canceled_line(cx), None);
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
}

/// One edit can end a waiting launch and drop a template that waits for the model list. Two lines would say the same
/// "because you changed the setup" twice. Specified, with the list being read again and a template picked while the
/// guarded launch waits: a typed character shows the one line about both.
#[gpui::test]
fn an_edit_that_drops_a_template_and_a_launch_says_both_on_one_line(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = guarded_waiting_after(cx, None, 500);
    click_in_body(cx, "launcher-catalog-retry");
    pick_template(cx, None);
    assert_eq!(draft(cx).prompt, "", "the premise: the template waits");
    click_in_body(cx, "launcher-prompt");
    test_support::keys(cx, "h");
    assert_eq!(
        name_of(cx, "launcher-note").as_deref(),
        Some(super::view::TEMPLATE_AND_LAUNCH_DROPPED)
    );
    assert_eq!(canceled_line(cx), None);
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
}

/// Enter on a permission button both edits and launches. The edit ends the waiting launch, and what the user has to know
/// is what became of this press, so its result stands alone (R-QHP63). Specified: pressing Enter on YOLO during the
/// wait sends nothing and shows the ordinary refusal to wait for the folder, with no line about the ended launch; once
/// the preview for the new choice is ready, nothing goes out by itself, and the next press launches once with YOLO.
#[gpui::test]
fn enter_on_a_permission_during_the_wait_shows_only_its_own_result(cx: &mut TestAppContext) {
    const YOLO: &str = "launcher-permissions-YOLO";
    let (mut helm, cx, preview) = guarded_waiting(cx);
    for _ in 0..80 {
        if test_support::focus_in(cx, YOLO) {
            break;
        }
        test_support::keys(cx, "tab");
    }
    assert!(
        test_support::focus_in(cx, YOLO),
        "the premise: Tab reaches the other permission"
    );
    assert_eq!(
        canceled_line(cx),
        None,
        "the premise: moving focus edits nothing"
    );
    test_support::keys(cx, "enter");
    assert_eq!(
        draft(cx).agent.permissions,
        Some(farhelm_proto::LaunchPermission::Yolo)
    );
    assert_eq!(
        shown_refusal(cx),
        Some(format!("Not launched. {WAIT_FOR_PREVIEW}"))
    );
    assert_eq!(canceled_line(cx), None);

    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    answer_preview(&mut helm, cx, 200, preview_reply("/work/bar-1", "bar-1", 3));
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    test_support::click(cx, "launcher-launch");
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create from the next press, not {}", creates.len());
    };
    assert_eq!(
        create.body.as_ref().unwrap()["launch"]["permissions"],
        json!("yolo")
    );
}

/// The other key that edits and launches: Enter on a recent setup (R-Q6GC6). With a repository chosen, only its own
/// setups are offered. One that ran on a host needs a new preview. Specified, for a setup of `acme/bar` with another
/// effort taken while the guarded launch waits: nothing is sent, the ordinary refusal to wait for the folder shows with
/// no line about the ended launch, and once the setup's own preview is ready the next press launches it once.
#[gpui::test]
fn enter_on_a_recent_setup_during_the_wait_shows_only_its_own_result(cx: &mut TestAppContext) {
    use super::recents_view_tests::{answer_history, chosen, history, launched};
    use farhelm_proto::{LaunchEffort, LaunchHarness, LaunchPermission};

    let mut setup = launched(
        "/work/old-checkout",
        &chosen(
            LaunchHarness::Codex,
            None,
            Some(LaunchEffort::High),
            Some(LaunchPermission::Guarded),
        ),
    );
    setup["github_repo"] = json!({ "owner": "acme", "name": "bar" });
    let (mut helm, cx) = launcher_on(cx, yolo_checkout_draft());
    // The history's configuration revision makes the first preview stale, so the one to answer is asked for after it.
    answer_history(&mut helm, cx, &history(vec![setup]));
    answer_preview(&mut helm, cx, 200, preview_reply("/work/bar-1", "bar-1", 1));
    let preview = answer_guarded(&mut helm, cx);
    test_support::click(cx, "launcher-search-box");
    // Two calls, since Enter counts only from a frame that has shown the highlight.
    test_support::keys(cx, "down");
    assert_eq!(
        recent_selected(cx, 0),
        Some(true),
        "the premise: the key is for the setup"
    );
    test_support::keys(cx, "enter");
    assert_eq!(
        shown_refusal(cx),
        Some(format!("Not launched. {WAIT_FOR_PREVIEW}"))
    );
    assert_eq!(canceled_line(cx), None);

    let ready = || preview_reply("/work/bar-1", "bar-1", 1);
    helm.reply(preview.id, 200, Some(ready()));
    settle(cx);
    answer_preview(&mut helm, cx, 200, ready());
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    test_support::click(cx, "launcher-launch");
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create from the next press, not {}", creates.len());
    };
    assert_eq!(
        create.body.as_ref().unwrap()["launch"]["effort"],
        json!("high")
    );
}

/// See [`enter_on_a_recent_setup_during_the_wait_shows_only_its_own_result`]: when the setup cannot be used, that Enter
/// is a refused press of Launch, and the launch that waited must not follow it (R-QHP63): the user was just told that
/// the last press did nothing. Specified, with a setup of `acme/bar` highlighted that can only be deleted: without
/// Enter the ready preview sends the guarded launch. With Enter the search box says why, no line speaks of a canceled
/// launch, and the ready preview sends nothing.
#[gpui::test]
fn enter_on_an_unusable_recent_setup_ends_the_guarded_answers_wait(cx: &mut TestAppContext) {
    use super::recents_view_tests::{answer_history, chosen, history, launched, retired_container};
    use farhelm_proto::{LaunchHarness, LaunchPermission, RETIRED_CONTAINER_REASON};

    let mut setup = launched(
        "/work/old-checkout",
        &retired_container(chosen(
            LaunchHarness::Codex,
            None,
            None,
            Some(LaunchPermission::Guarded),
        )),
    );
    setup["github_repo"] = json!({ "owner": "acme", "name": "bar" });
    let ready = || preview_reply("/work/bar-1", "bar-1", 1);
    for enter in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx) = launcher_on(&mut app, yolo_checkout_draft());
        // As above, the history makes the first preview stale.
        answer_history(&mut helm, cx, &history(vec![setup.clone()]));
        answer_preview(&mut helm, cx, 200, ready());
        let preview = answer_guarded(&mut helm, cx);
        test_support::click(cx, "launcher-search-box");
        // Two calls, since Enter counts only from a frame that has shown the highlight.
        test_support::keys(cx, "down");
        assert_eq!(recent_selected(cx, 0), Some(true), "enter: {enter}");
        if enter {
            test_support::keys(cx, "enter");
            assert_eq!(
                name_of(cx, "launcher-search-refusal").as_deref(),
                Some(RETIRED_CONTAINER_REASON)
            );
        }
        assert_eq!(canceled_line(cx), None, "enter: {enter}");
        helm.reply(preview.id, 200, Some(ready()));
        settle(cx);
        assert_eq!(
            to(&sent(&mut helm, cx), "/api/sessions").len(),
            usize::from(!enter),
            "enter: {enter}"
        );
    }
}

/// See [`enter_on_a_recent_setup_during_the_wait_shows_only_its_own_result`]: a setup that ran in a new container needs
/// no preview, so the same key launches it at once. Specified: Enter on such a setup of `acme/bar` while the guarded
/// launch waits sends that one environment create and no ordinary one, and the late answer to the ended launch's preview
/// sends nothing and shows neither a refusal nor the line about the ended launch.
#[gpui::test]
fn enter_on_a_container_setup_during_the_wait_launches_it_at_once(cx: &mut TestAppContext) {
    use super::environment_launch_tests::{plain_preferences, window_with};
    const CREATE: &str = "/api/environment-sessions";

    let hosts = fixture_hosts(&[0, 1, 2]);
    let (mut helm, cx) = window_with(cx, yolo_checkout_draft(), hosts, plain_preferences());
    let setups = json!([super::environment_recents_tests::environment(
        "web",
        Some("bar"),
        2
    )]);
    let mut opening = sent(&mut helm, cx);
    opening.sort_by_key(|command| command.id);
    for command in &opening {
        let body = match command.path.as_str() {
            PREVIEW => Some(preview_reply("/work/bar-1", "bar-1", 3)),
            "/api/environment-launch-history" => Some(setups.clone()),
            path if path.ends_with("launch-catalog") => Some(json!([])),
            _ => None,
        };
        helm.reply(command.id, 200, body);
    }
    settle(cx);
    let preview = answer_guarded(&mut helm, cx);
    test_support::click(cx, "launcher-search-box");
    // Two calls, since Enter counts only from a frame that has shown the highlight.
    test_support::keys(cx, "down");
    assert!(
        recent_name(cx, 0).is_some_and(|name| name.contains("web container")),
        "the premise: the container setup is offered"
    );
    test_support::keys(cx, "enter");
    let after = sent(&mut helm, cx);
    let [create] = &to(&after, CREATE)[..] else {
        panic!("one environment create, not {after:?}");
    };
    assert_eq!(create.body.as_ref().unwrap()["recipe"], json!("web"));
    assert!(to(&after, "/api/sessions").is_empty());

    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    let late = sent(&mut helm, cx);
    assert!(to(&late, "/api/sessions").is_empty() && to(&late, CREATE).is_empty());
    assert_eq!(shown_refusal(cx), None);
    assert_eq!(canceled_line(cx), None);
}

/// See [`an_edit_cancels_the_guarded_answers_waiting_launch`]: closing the launcher cancels it too. The user gave the
/// launch up, so no notice reports it.
#[gpui::test]
fn closing_the_launcher_cancels_the_guarded_answers_waiting_launch(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    test_support::click(cx, "launcher-cancel");
    assert!(
        !test_support::any_open(cx),
        "the premise: the launcher closed"
    );
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    cx.update(|_, cx| assert!(crate::notices::posted(cx).is_empty()));
}

/// R-3AJV4 and R-QHP63: a reconnect makes the awaited preview stale, so the launch is dropped, and the launcher says why
/// in words that stay true when the folder turns out to be the same. Specified: after a reconnect, neither the old
/// preview's answer nor the new one's, for the same folder, sends a create, and the alert says that the folder was
/// looked up again.
#[gpui::test]
fn a_reconnect_drops_the_guarded_launch_and_says_why(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    reconnect(&mut helm, cx, 5);
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert_eq!(shown_refusal(cx), overtaken());
    let after = sent(&mut helm, cx);
    let [next] = &to(&after, PREVIEW)[..] else {
        panic!("the preview for the new connection");
    };
    answer_reconnect_reads(&mut helm, cx, &after);
    let mut same_folder = preview_reply("/work/bar-1", "bar-1", 3);
    same_folder["incarnation"] = json!(5);
    helm.reply(next.id, 200, Some(same_folder));
    settle(cx);
    assert_eq!(
        checkout_folder(cx),
        "/work/bar-1",
        "the premise: the same folder"
    );
    assert!(to(&after, "/api/sessions").is_empty());
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    assert_eq!(shown_refusal(cx), overtaken());
}

/// With the host gone there is no folder to check, so the advice after a reconnect would not work (R-0GZCQ). Specified:
/// the host becomes unreachable during the wait, the preview fails with the lost connection, no create goes out, and the
/// alert says that the host became unavailable.
#[gpui::test]
fn a_disconnect_drops_the_guarded_launch_and_names_the_host(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    let mut host = hosts().remove(0);
    host.state = HostStateView::Unreachable {
        cause: "transport-failure".into(),
        last_error: "the connection closed".into(),
    };
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: test_support::meta(&["1"]),
        upsert: vec![KeyedEntry {
            key: "1".into(),
            value: serde_json::to_value(host).unwrap(),
        }],
        remove: Vec::new(),
    });
    settle(cx);
    helm.reply(preview.id, 502, Some(json!("the host went away")));
    settle(cx);
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    assert_eq!(
        shown_refusal(cx),
        Some(format!("Not launched. {}", super::launch::HOST_LOST))
    );
}

/// R-3AJV4: Launch re-previews, "never auto-submitting or picking another directory". The waiting launch is for the
/// preview the guarded answer made due; something else asking for a new one meanwhile (here a newer configuration
/// revision, which may name another folder) means the folder it would start in is one the user has not seen.
/// Specified: after the revision rises, neither the old preview's answer nor the new preview's ready answer sends a
/// create, and the alert says that the folder was looked up again (R-QHP63).
#[gpui::test]
fn another_preview_cancels_the_guarded_answers_waiting_launch(cx: &mut TestAppContext) {
    let (mut helm, cx, preview) = guarded_waiting(cx);
    cx.update(|_, cx| {
        let launcher =
            layers::last_opened::<super::view::Launcher>(cx).expect("a launcher is open");
        launcher.update(cx, |launcher, cx| {
            launcher.observe_checkout_config_revision(9, cx)
        });
    });
    settle(cx);
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 9)),
    );
    settle(cx);
    let after = sent(&mut helm, cx);
    assert!(
        to(&after, "/api/sessions").is_empty(),
        "not on the old answer"
    );
    let [next] = &to(&after, PREVIEW)[..] else {
        panic!("the preview for the new revision");
    };
    helm.reply(next.id, 200, Some(preview_reply("/work/bar-1", "bar-1", 9)));
    settle(cx);
    assert!(
        to(&sent(&mut helm, cx), "/api/sessions").is_empty(),
        "nor on the new one"
    );
    assert_eq!(shown_refusal(cx), overtaken());
}

/// The old case "Escape dismisses repository suggestions before closing the composer": the list is a layer of its own
/// above the launcher, so the first Escape closes only it and the second the launcher, and nothing is created. Why: an
/// Escape meant for the list must not discard the whole draft. Specified: with the list open over the repository
/// field, Escape closes the list with the launcher still open and the field still focused; a second Escape closes the
/// launcher; no create was sent.
#[gpui::test]
fn escape_closes_the_suggestions_before_the_launcher(cx: &mut TestAppContext) {
    let (mut helm, cx) = checkout_open(cx);
    click_in_body(cx, "launcher-repository");
    assert!(
        cx.debug_bounds("launcher-repository-list").is_some(),
        "the premise: the list is open"
    );
    test_support::keys(cx, "escape");
    assert!(
        cx.debug_bounds("launcher-repository-list").is_none(),
        "the list closed"
    );
    assert!(test_support::any_open(cx), "the launcher stayed");
    assert!(read(cx, |launcher, window, cx| launcher
        .repository_focused(window, cx)));
    test_support::keys(cx, "escape");
    assert!(
        !test_support::any_open(cx),
        "the second Escape closed the launcher"
    );
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
}

// ---------------------------------------------------------------------------------------------------------------------
// A quick launch into a managed checkout
// ---------------------------------------------------------------------------------------------------------------------

/// The real main view over the fake helm with session `a`, host1 and the preferences, and a quick launch prepared out
/// of sight (`prepare_unseen`, what a template's shortcut starts) whose templates make a complete Command tab launch
/// into a managed checkout of `acme/bar`. Answers the window's first reads and the catalog read in the order sent, and
/// returns the commands from then on, still unanswered.
fn quick_launch_into_a_checkout(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, Vec<FakeCommand>) {
    quick_launch_into_a_checkout_from(cx, false)
}

/// [`quick_launch_into_a_checkout`], from New's own prefill when `prefill` is set: with no session listed, so the
/// prefill's folder default is the host's own and still pending. Direct shortcuts already have a settled folder.
fn quick_launch_into_a_checkout_from(
    cx: &mut TestAppContext,
    prefill: bool,
) -> (FakeHelm, &mut VisualTestContext, Vec<FakeCommand>) {
    use crate::session_list::tests::{listing, preferences, session};
    let (mut helm, _connection) = test_support::started(cx);
    let sessions = if prefill {
        listing(&[], &[])
    } else {
        listing(&["a"], &[session("a")])
    };
    helm.connect(vec![
        sessions,
        super::view_tests::fixture_hosts(&[0]),
        preferences(&[], None),
    ]);
    cx.run_until_parked();
    let (_, cx) = test_support::open_view(cx, crate::main_view::MainView::new);
    cx.update(|window, cx| {
        let finish = |draft: &mut LaunchDraft, _: super::draft::Catalog<'_>, _: &gpui::App| {
            draft.choose_tab(Tab::Command);
            draft.edit_command("true".into());
            draft.choose_command_yolo(false);
            draft.choose_repository(repo("acme", "bar"));
            super::view::Prepared::Launch { notice: None }
        };
        let draft = if prefill {
            let draft = super::entry::new_prefill(cx).expect("New's prefill");
            assert_eq!(
                draft.folder_default,
                super::draft::FolderDefault::Pending,
                "the premise: the prefill's folder default is pending"
            );
            draft
        } else {
            LaunchDraft::new(Some(1), "~".into(), None)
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
    let mut first = sent(&mut helm, cx);
    first.sort_by_key(|command| command.id);
    let mut read = false;
    for command in &first {
        if command.path.ends_with("launch-catalog") {
            read = true;
            helm.reply(command.id, 200, Some(json!([])));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    assert!(read, "the premise: the quick launch read the catalog");
    settle(cx);
    let rest = sent(&mut helm, cx);
    (helm, cx, rest)
}

/// A repository template's quick launch from New's own prefill, whose folder default is still pending, reads no launch
/// history: the folder does not wait for it in a managed checkout, and the answer's configuration revision would make
/// the preview it waits for stale, so it would show New instead of starting. Specified: no history read goes out, the
/// preview does, and its ready answer starts the one create with nothing shown.
#[gpui::test]
fn a_repository_quick_launch_from_news_prefill_reads_no_history(cx: &mut TestAppContext) {
    let (mut helm, cx, sent_after) = quick_launch_into_a_checkout_from(cx, true);
    assert!(
        sent_after
            .iter()
            .all(|command| !command.path.starts_with("/api/launch-history")),
        "no history read"
    );
    let [preview] = &to(&sent_after, PREVIEW)[..] else {
        panic!("the preview goes out at once");
    };
    // Were a history read out, its answer, with a newer configuration revision, would come first and make the
    // preview stale; answering it so here keeps the outcome below meaningful should one ever go out again.
    for read in sent_after
        .iter()
        .filter(|command| command.path.starts_with("/api/launch-history"))
    {
        helm.reply(
            read.id,
            200,
            Some(json!({ "launches": [], "folders": [], "checkout_config_revision": 9 })),
        );
    }
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    assert_eq!(creates.len(), 1, "one create once ready");
    assert!(!test_support::any_open(cx), "the launcher was never shown");
}

/// R-97RXT: a template's shortcut "previews and launches without showing the path first", and the old app's case "quick
/// launch waits for a managed preview and starts directly". Why: a repository template's shortcut must start its
/// session, not open New saying it waits for a preview. Specified: once the templates are applied, a preview of
/// `acme/bar` goes out and no create; nothing is shown; the ready answer sends one create into the previewed folder,
/// with the preview, and the launcher is still never shown.
#[gpui::test]
fn a_quick_launch_into_a_checkout_waits_for_its_preview_out_of_sight(cx: &mut TestAppContext) {
    let (mut helm, cx, sent_after) = quick_launch_into_a_checkout(cx);
    assert!(
        to(&sent_after, "/api/sessions").is_empty(),
        "no create before the preview"
    );
    let [preview] = &to(&sent_after, PREVIEW)[..] else {
        panic!("the preview goes out at once");
    };
    assert!(
        !test_support::any_open(cx),
        "nothing is shown while it waits"
    );
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    let creates = to(&sent(&mut helm, cx), "/api/sessions");
    let [create] = &creates[..] else {
        panic!("one create once ready, not {}", creates.len());
    };
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["cwd"], json!("/work/bar-1"));
    assert_eq!(
        body["github_checkout"]["preview"]["cwd"],
        json!("/work/bar-1")
    );
    assert!(!test_support::any_open(cx), "the launcher was never shown");
}

/// Hidden checkout preparation and the create are one wait. A refused
/// shortcut cannot cover progress or take it down when its report expires.
#[gpui::test]
fn a_slow_checkout_counts_from_the_quick_launch_press(cx: &mut TestAppContext) {
    let (mut helm, cx, commands) = quick_launch_into_a_checkout(cx);
    let [preview] = &to(&commands, PREVIEW)[..] else {
        panic!("missing preview")
    };
    test_support::advance(cx, std::time::Duration::from_millis(1900));
    assert_eq!(name_of(cx, "launch-progress"), None);
    cx.update(|window, cx| {
        super::launch::report_wait("Wait for the pending launch to finish", window, cx)
    });
    settle(cx);
    assert!(name_of(cx, "launch-started-report").is_some());
    test_support::advance(cx, std::time::Duration::from_millis(200));
    let status = "Preparing checkout on host1…";
    assert_eq!(name_of(cx, "launch-progress").as_deref(), Some(status));
    assert_eq!(
        test_support::announced(cx, "launch-progress-label"),
        Some((status.to_owned(), gpui::accesskit::Live::Polite))
    );
    cx.update(|window, cx| {
        super::launch::report_wait("Wait for the pending launch to finish", window, cx)
    });
    settle(cx);
    assert_eq!(name_of(cx, "launch-progress").as_deref(), Some(status));
    test_support::advance(cx, std::time::Duration::from_secs(3));
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert!(name_of(cx, "launch-progress").is_some_and(|text| text.starts_with("Launching")));
    assert!(
        crate::session_list::tests::painted(&test_support::frame(cx))
            .iter()
            .any(|line| line == "5 s")
    );
    test_support::advance(cx, std::time::Duration::from_secs(4));
    assert!(name_of(cx, "launch-progress").is_some());
}

/// A quick launch that cannot start shows New with the same draft and what stopped it (R-12PKE: its refusal "reveals
/// New with the same draft"). Specified: the preview refused for a host with no checkout folder sends no create and
/// shows the launcher, its preview and its refusal alert saying the helm's words (R-QHP63).
#[gpui::test]
fn a_quick_launch_whose_preview_fails_is_shown(cx: &mut TestAppContext) {
    let (mut helm, cx, sent_after) = quick_launch_into_a_checkout(cx);
    let [preview] = &to(&sent_after, PREVIEW)[..] else {
        panic!("the preview goes out at once");
    };
    let words = "no checkout folder is configured; set one in this host's settings or a default in Settings → Checkouts";
    test_support::advance(cx, std::time::Duration::from_secs(3));
    assert!(name_of(cx, "launch-progress").is_some());
    helm.reply(preview.id, 400, Some(json!(words)));
    settle(cx);
    assert_eq!(name_of(cx, "launch-progress"), None);
    assert!(
        to(&sent(&mut helm, cx), "/api/sessions").is_empty(),
        "nothing started"
    );
    assert!(test_support::any_open(cx), "the launcher is shown");
    assert_eq!(
        name_of(cx, "launcher-preview-error").as_deref(),
        Some(words)
    );
    assert_eq!(shown_refusal(cx), Some(format!("Not launched. {words}")));
}

/// See [`a_reconnect_drops_the_guarded_launch_and_says_why`], for a launch the user has not seen: coming back without a
/// reason would look like a quick launch that opened New instead of starting (R-QHP63). Specified: the host reconnects
/// during the wait, so the old connection's preview sends no create and shows the launcher with the reason.
#[gpui::test]
fn a_quick_launch_whose_host_reconnects_is_shown_with_the_reason(cx: &mut TestAppContext) {
    let (mut helm, cx, sent_after) = quick_launch_into_a_checkout(cx);
    let [preview] = &to(&sent_after, PREVIEW)[..] else {
        panic!("the preview goes out at once");
    };
    assert!(!test_support::any_open(cx), "the premise: out of sight");
    reconnect(&mut helm, cx, 5);
    helm.reply(
        preview.id,
        200,
        Some(preview_reply("/work/bar-1", "bar-1", 3)),
    );
    settle(cx);
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    assert!(test_support::any_open(cx), "the launcher is shown");
    assert_eq!(shown_refusal(cx), overtaken());
}

// ---- Waking the existing checkout host ----------------------------------------------------------------------------

const WAKE_RESUME: &str = "/api/hosts/12/resume";

/// A complete form on a suspended sandbox. The repository is already chosen, so a single Launch press can
/// authorize the allocation. A typed title is kept exact, unlike a template's numbered base.
fn suspended_checkout<'a>(
    cx: &'a mut TestAppContext,
    title: Option<&str>,
) -> (FakeHelm, &'a mut VisualTestContext, HostView) {
    let hosts = fixture_hosts(&[0, 11]);
    let host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    assert_eq!(host.id, 12);
    assert!(host.identity.is_some());
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    let mut draft = command_draft(host.id);
    draft.choose_repository(repo("acme", "bar"));
    if let Some(title) = title {
        draft.edit_name(title.into());
    }
    let (mut helm, cx) = launcher_with_hosts(cx, draft, hosts);
    pre_wake_traffic(&mut helm, cx, title);
    (helm, cx, host)
}

/// The same suspended sandbox with its recorded identity missing. Both surfaces must explain why it cannot allocate
/// a checkout, even though a plain-folder launch can still try to wake it.
pub(crate) fn unverified_checkout_hosts() -> farhelm_proto::ui_channel::CollectionState {
    let mut hosts = fixture_hosts(&[0, 11]);
    assert_eq!(hosts.entries[1].key, "12");
    assert_eq!(hosts.entries[1].value["state"]["phase"], "suspended");
    hosts.entries[1].value["identity"] = Value::Null;
    hosts
}

/// R-6J06Y, R-Q2JT9: on a suspended sandbox whose setup never finished, a press must start no charges, and Folder must
/// still say why no checkout can be created there.
///
/// With a repository chosen, Folder says that the host was never verified. Launch points to Hosts to finish setup
/// and sends no Resume, preview or create.
#[gpui::test]
fn an_unfinished_suspended_sandbox_is_refused_without_a_resume(cx: &mut TestAppContext) {
    let mut hosts = unverified_checkout_hosts();
    hosts.entries[1].value["environment"]["setup_unfinished"] = Value::Bool(true);
    let mut draft = command_draft(12);
    draft.choose_repository(repo("acme", "bar"));
    let (mut helm, cx) = launcher_with_hosts(cx, draft, hosts);
    let detail = "launcher-preview-message";
    assert_folder_status(cx, "launcher-preview-unverified", detail, UNVERIFIED_HOST);
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).unwrap(),
        "Not launched. This sandbox's setup hasn't finished. Open Hosts to resume it and run setup again."
    );
    assert!(sent(&mut helm, cx).iter().all(|command| {
        !matches!(
            command.path.as_str(),
            WAKE_RESUME | PREVIEW | "/api/sessions"
        )
    }));
}

/// A repository choice on an unverified suspended host never authorizes Resume, preview or create.
#[gpui::test]
fn an_unverified_suspended_host_cannot_allocate_a_checkout(cx: &mut TestAppContext) {
    let mut draft = command_draft(12);
    draft.choose_repository(repo("acme", "bar"));
    let (mut helm, cx) = launcher_with_hosts(cx, draft, unverified_checkout_hosts());
    let detail = "launcher-preview-message";
    assert_folder_status(cx, "launcher-preview-unverified", detail, UNVERIFIED_HOST);
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        shown_refusal(cx).unwrap(),
        format!("Not launched. {UNVERIFIED_HOST}")
    );
    assert!(sent(&mut helm, cx).iter().all(|command| {
        !matches!(
            command.path.as_str(),
            WAKE_RESUME | PREVIEW | "/api/sessions"
        )
    }));
}

/// Verify the actual form is fully resolved up to the host connection. It names its allocation policy and
/// supplies no old folder or preview. Answer only unrelated reads before the press.
fn pre_wake_traffic(helm: &mut FakeHelm, cx: &mut VisualTestContext, title: Option<&str>) {
    let expected = if title.is_some() {
        "The folder is named after the session when the host is ready"
    } else {
        "The folder is picked automatically when the host is ready"
    };
    assert_folder_status(
        cx,
        "launcher-preview-wake",
        "launcher-preview-message",
        expected,
    );
    assert!(checkout_folder(cx).is_empty());
    assert!(name_of(cx, "launcher-checkout-folder").is_none());
    assert!(name_of(cx, "launcher-preview-path").is_none());
    let unexpected = super::environment_launch_tests::answer_except(helm, cx, |command| {
        matches!(
            command.path.as_str(),
            WAKE_RESUME | PREVIEW | "/api/sessions"
        )
    });
    assert!(
        unexpected.is_empty(),
        "no launch traffic before the press: {unexpected:?}"
    );
}

/// A checkout press sends only Resume. The held form keeps New and lifecycle changes out through the preview.
fn press_checkout_wake(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> FakeCommand {
    test_support::click(cx, "launcher-launch");
    one_checkout_wake(helm, cx)
}

/// Verify that the press reached the suspended host and retained the create's ownership before it has a path.
fn one_checkout_wake(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> FakeCommand {
    let commands = sent(helm, cx);
    let [resume] = &commands[..] else {
        panic!("only one Resume expected, got {commands:?}");
    };
    assert_eq!(resume.path, WAKE_RESUME);
    assert_checkout_preparing(cx);
    resume.clone()
}

/// The ordinary window remains usable while the checkout owns its destination and the launcher slot.
fn assert_checkout_preparing(cx: &mut VisualTestContext) {
    assert!(!test_support::any_open(cx));
    assert!(name_of(cx, "launch-wake").is_some());
    assert!(name_of(cx, "launch-progress").is_none());
    cx.update(|_, cx| {
        assert!(super::launch::busy(cx));
        assert!(super::launch::host_lifecycle_refusal(12, cx).is_some());
    });
}

/// The exact preview belongs to the new connection. Holding it proves the wake cannot submit with its old path.
pub(crate) struct HeldCheckoutPreview {
    command: FakeCommand,
    trash_reads: Vec<FakeCommand>,
}

impl HeldCheckoutPreview {
    /// Release the preview first, then any trash reads sent while the window processed the host change.
    pub(crate) fn reply(self, helm: &mut FakeHelm, status: u16, body: Value) {
        helm.reply(self.command.id, status, Some(body));
        for command in self.trash_reads {
            reply_checkout_trash(helm, &command);
        }
    }
}

/// Match the window's unrelated reconnect traffic without letting the fixture consume a create or a Retry.
fn reply_checkout_trash(helm: &mut FakeHelm, command: &FakeCommand) {
    assert_eq!(command.path, "/api/checkout-trash/list");
    helm.reply(
        command.id,
        200,
        Some(crate::trash::tests::listing(&[], false)),
    );
}

/// Hold the sole fresh preview. Either side of it can contain an independent trash-list read.
pub(crate) fn hold_woken_preview(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    host: &HostView,
    title: &str,
) -> HeldCheckoutPreview {
    let commands = sent(helm, cx);
    let previews = to(&commands, PREVIEW);
    let [preview] = &previews[..] else {
        panic!("one fresh preview of {title:?} expected, got {commands:?}");
    };
    let mut trash_reads = Vec::new();
    for command in commands {
        if command.id < preview.id {
            reply_checkout_trash(helm, &command);
        } else if command.id > preview.id {
            assert_eq!(command.path, "/api/checkout-trash/list");
            trash_reads.push(command);
        }
    }
    settle(cx);
    let body = preview.body.as_ref().unwrap();
    assert_eq!(body["host"], host.id);
    assert_eq!(body["expected_incarnation"], host.incarnation);
    assert_eq!(body["title"], title);
    assert_checkout_preparing(cx);
    HeldCheckoutPreview {
        command: preview.clone(),
        trash_reads,
    }
}

/// Match the same installed host and connection that the outgoing preview names.
pub(crate) fn woken_checkout_reply(host: &HostView, basename: &str) -> Value {
    let HostStateView::Connected { identity, .. } = &host.state else {
        panic!("the host must have a live connection to answer a preview");
    };
    assert!(identity.is_some(), "the fixture verifies the installation");
    assert_eq!(identity, &host.identity);
    let cwd = format!("/work/{basename}");
    let mut reply = preview_reply(&cwd, basename, 3);
    reply["host"] = json!(host.id.to_string());
    reply["incarnation"] = json!(host.incarnation);
    reply["installation_identity"] = json!(identity);
    reply
}

/// Release the exact preview and check the complete request. An expired or replaced wake must never get here.
pub(crate) fn create_woken_checkout(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    host: &HostView,
    preview: HeldCheckoutPreview,
    basename: &str,
) -> FakeCommand {
    let expected = woken_checkout_reply(host, basename);
    preview.reply(helm, 200, expected.clone());
    settle(cx);
    let commands = sent(helm, cx);
    let [create] = &commands[..] else {
        panic!("only one create expected, got {commands:?}");
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["expected_incarnation"], host.incarnation);
    assert_eq!(body["cwd"], expected["cwd"]);
    assert_eq!(
        body["github_checkout"]["preview"]["incarnation"],
        host.incarnation
    );
    assert_eq!(body["github_checkout"]["preview"]["cwd"], expected["cwd"]);
    assert!(!test_support::any_open(cx));
    create.clone()
}

/// Connect to the same installation on a fresh incarnation, which is the only legal connection for the preview.
pub(crate) fn connect_checkout_host(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    host: &mut HostView,
) {
    let identity = host.identity.as_deref().expect("verified fixture host");
    let connection = crate::hosts::tests::connected_with("0.40.0", identity, 1);
    super::wake_tests::push(helm, cx, host, connection);
}

/// A revealed form asks for its own preview. Answer in wire order, checking that no press sent a create,
/// settings write or second Resume before the preview was ready.
fn answer_reopened_checkout_preview(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    host: &HostView,
    basename: &str,
) {
    let commands = sent(helm, cx);
    assert_eq!(to(&commands, PREVIEW).len(), 1, "{commands:?}");
    for command in commands {
        let body = match command.path.as_str() {
            PREVIEW => Some(woken_checkout_reply(host, basename)),
            "/api/checkout-trash/list" => Some(crate::trash::tests::listing(&[], false)),
            _ if command.method == farhelm_proto::ui_channel::Method::Get => None,
            _ => panic!("unexpected command before the preview settled: {command:?}"),
        };
        helm.reply(command.id, 200, body);
    }
    settle(cx);
}

/// The approved checkout uses the single wake deadline to reach its connection. A preview held past that time
/// still belongs to the accepted press, so it can create without showing the form.
#[gpui::test]
fn a_woken_checkout_can_preview_after_the_connection_deadline(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = suspended_checkout(cx, None);
    let resume = press_checkout_wake(&mut helm, cx);
    helm.reply(resume.id, 200, None);
    settle(cx);
    test_support::advance(cx, Duration::from_secs(59));
    assert!(sent(&mut helm, cx).is_empty());
    connect_checkout_host(&mut helm, cx, &mut host);
    let preview = hold_woken_preview(&mut helm, cx, &host, "");
    test_support::advance(cx, Duration::from_secs(2));
    assert_checkout_preparing(cx);
    assert!(sent(&mut helm, cx).is_empty());
    let create = create_woken_checkout(&mut helm, cx, &host, preview, "bar-1");
    helm.reply(create.id, 409, Some(json!("The test refused the create")));
    settle(cx);
}

const FOLDER_CHANGED: &str =
    "Not launched. The checkout folder changed. Launch again to confirm the folder shown here.";

/// The guarded answer comes first among the alternatives when the launch offers it.
const YOLO_ONCE: &str = "prompt-confirm";
const GUARDED: &str = "prompt-alternative-0";
const STOP_ASKING: &str = "prompt-alternative-1";
const STOP_ASKING_WRITE: &str = "/api/hosts/12/yolo-without-asking";

/// Bring back the original YOLO question, with all three approving answers, after a verified checkout dispatch.
fn checkout_yolo_question(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, HostView) {
    checkout_yolo_question_named(cx, "")
}

/// A template base lets the preview move to a numbered candidate without a user edit.
fn checkout_yolo_question_named<'a>(
    cx: &'a mut TestAppContext,
    title: &str,
) -> (FakeHelm, &'a mut VisualTestContext, HostView) {
    checkout_yolo_question_with(cx, title, |draft| {
        draft.set_template_name_kind(TemplateNameKind::Base);
    })
}

/// `named` finishes a non-empty name, whose kind and origin decide what a later edit of it counts as.
fn checkout_yolo_question_with<'a>(
    cx: &'a mut TestAppContext,
    title: &str,
    named: fn(&mut LaunchDraft),
) -> (FakeHelm, &'a mut VisualTestContext, HostView) {
    let (mut helm, cx, mut host) = suspended_checkout(cx, None);
    edit(cx, |draft| {
        draft.choose_tab(Tab::Agent);
        let _ = draft.choose_harness(farhelm_proto::LaunchHarness::Codex, None, None);
        draft.choose_permissions(Some(farhelm_proto::LaunchPermission::Yolo));
        if !title.is_empty() {
            draft.edit_name(title.into());
            named(draft);
        }
    });
    let resume = press_checkout_wake(&mut helm, cx);
    helm.reply(resume.id, 200, None);
    settle(cx);
    connect_checkout_host(&mut helm, cx, &mut host);
    let preview = hold_woken_preview(&mut helm, cx, &host, title);
    let basename = if title.is_empty() {
        "bar-1".to_owned()
    } else {
        format!("bar-{title}")
    };
    let first = create_woken_checkout(&mut helm, cx, &host, preview, &basename);
    let body = first.body.as_ref().unwrap();
    assert_eq!(body["launch"]["permissions"], "yolo");
    assert!(
        body.get("confirm_yolo")
            .is_none_or(|value| value == &json!(false))
    );
    super::yolo_tests::refuse_for_yolo(&mut helm, cx, first.id);
    // Reopening the launcher reads this host's history. It shares the ordered channel with the answer.
    let mut reads = sent(&mut helm, cx);
    assert_eq!(reads.len(), 1, "{reads:?}");
    let history = reads.pop().unwrap();
    assert_eq!(history.method, farhelm_helm_client::Method::Get);
    assert_eq!(history.path, "/api/launch-history?host=12");
    // No new revision here. These cases explicitly introduce a fresh revision when needed.
    helm.reply(history.id, 200, None);
    settle(cx);
    assert!(name_of(cx, YOLO_ONCE).is_some());
    assert_eq!(
        name_of(cx, GUARDED).as_deref(),
        Some("Start guarded session instead"),
        "the premise: that place holds the guarded answer"
    );
    assert_eq!(
        name_of(cx, STOP_ASKING).as_deref(),
        Some("Start, and don't ask again on this host")
    );
    assert_eq!(checkout_folder(cx), format!("/work/{basename}"));
    (helm, cx, host)
}

/// A YOLO answer shown the wake allocation policy can create in a different directory after Resume reconnects the
/// same installation. The new preview still has to name that directory.
#[gpui::test]
fn a_confirmed_checkout_keeps_yolo_consent_through_wake_and_preview(cx: &mut TestAppContext) {
    answer_that_wakes_may_change_folder(cx, YOLO_ONCE);
}

/// The guarded answer may use another directory under the same condition, and gives no consent to YOLO.
#[gpui::test]
fn a_guarded_checkout_answer_may_change_folder_through_its_own_wake(cx: &mut TestAppContext) {
    answer_that_wakes_may_change_folder(cx, GUARDED);
}

/// The one exception to the folder check applies after saving, too. The launcher disclosed allocation on wake
/// and the answer actually started that wake, so it may use the newly allocated directory.
#[gpui::test]
fn stop_asking_may_change_folder_through_its_own_wake(cx: &mut TestAppContext) {
    answer_that_wakes_may_change_folder(cx, STOP_ASKING);
}

/// The answer's wake can work and its new preview still fail. By then the host no longer asks before YOLO launches,
/// so the form that comes back has to say so beside the refusal (R-Y0FQK).
#[gpui::test]
fn stop_asking_says_what_it_saved_when_the_preview_after_its_wake_fails(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = yolo_question_beside_a_wake_notice(cx);
    test_support::click(cx, STOP_ASKING);
    let write = take_only_setting_write(&mut helm, cx);
    helm.reply(write, 200, Some(json!({})));
    settle(cx);
    let resume = one_checkout_wake(&mut helm, cx);
    helm.reply(resume.id, 200, None);
    settle(cx);
    connect_checkout_host(&mut helm, cx, &mut host);
    let preview = hold_woken_preview(&mut helm, cx, &host, "");
    preview.reply(&mut helm, 409, json!("Checkout root unavailable."));
    settle(cx);
    let commands = sent(&mut helm, cx);
    assert!(to(&commands, "/api/sessions").is_empty(), "{commands:?}");
    let refusal = shown_refusal(cx).expect("the form came back with the reason");
    assert!(refusal.contains("Checkout root unavailable"), "{refusal}");
    assert_saved_setting(cx);
}

/// R-JKVMN: with the host already connected the same answer wakes nothing, so it is held to the folder shown.
#[gpui::test]
fn a_guarded_checkout_answer_keeps_its_folder_once_the_host_connected(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = yolo_question_beside_a_wake_notice(cx);
    connect_checkout_host(&mut helm, cx, &mut host);
    super::wake_tests::assert_published_host(cx, &host);
    answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-1");
    assert_eq!(checkout_folder(cx), "/work/bar-1");
    test_support::click(cx, GUARDED);
    // Switching to Guarded invalidates the preview. Only this second
    // lookup sees the directory change, after the answer was accepted.
    answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-2");
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(checkout_folder(cx), "/work/bar-2");
    assert_eq!(shown_refusal(cx).as_deref(), Some(FOLDER_CHANGED));
}

/// A press on the wake notice cannot use a connection that arrived before
/// redraw. Return the original folder so a path mismatch can't mask a launch.
#[gpui::test]
fn a_guarded_checkout_answer_cannot_use_an_unseen_connection(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = yolo_question_beside_a_wake_notice(cx);
    host.incarnation += 1;
    let identity = host.identity.clone().unwrap();
    let state = crate::hosts::tests::connected_with("0.40.0", &identity, 1);
    answer_before_redraw(cx, &mut host, state, GUARDED);
    answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-1");
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Your session settings changed. Review them and press Launch again.")
    );
}

/// Seeing a wake notice grants no permission to change folders on a later connected frame. The new folder
/// is already visible when the user answers, so a mismatch must stop even the settings write.
#[gpui::test]
fn stop_asking_keeps_its_folder_once_the_host_connected(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = yolo_question_beside_a_wake_notice(cx);
    connect_checkout_host(&mut helm, cx, &mut host);
    super::wake_tests::assert_published_host(cx, &host);
    answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-2");
    assert_eq!(checkout_folder(cx), "/work/bar-2");
    test_support::click(cx, STOP_ASKING);
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(shown_refusal(cx).as_deref(), Some(FOLDER_CHANGED));
    assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);
}

/// A reconnect during the write makes the wake stale before the new preview arrives. The setting still
/// takes effect, and the preview cannot restart the launch.
#[gpui::test]
fn stop_asking_cannot_wake_a_host_that_reconnected_during_the_write(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = yolo_question_beside_a_wake_notice(cx);
    test_support::click(cx, STOP_ASKING);
    let write = take_only_setting_write(&mut helm, cx);
    connect_checkout_host(&mut helm, cx, &mut host);
    super::wake_tests::assert_published_host(cx, &host);
    helm.reply(write, 200, Some(json!({})));
    settle(cx);
    assert_saved_setting(cx);
    answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-2");
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(checkout_folder(cx), "/work/bar-2");
    assert_saved_setting(cx);
}

/// The YOLO question on a frame that offers to wake the host, which was suspended while the question was open.
fn yolo_question_beside_a_wake_notice(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, HostView) {
    let (mut helm, cx, mut host) = checkout_yolo_question(cx);
    super::wake_tests::push(
        &mut helm,
        cx,
        &mut host,
        crate::session_list::environment_tests::suspended_at(100),
    );
    super::wake_tests::assert_published_host(cx, &host);
    assert!(name_of(cx, "prompt-confirm").is_some());
    assert_folder_status(
        cx,
        "launcher-preview-wake",
        "launcher-preview-message",
        "The folder is picked automatically when the host is ready",
    );
    for command in sent(&mut helm, cx) {
        match command.path.as_str() {
            "/api/launch-history?host=12" => {
                reply_checkout_launcher_read(&mut helm, command, false)
            }
            "/api/checkout-trash/list" => reply_checkout_trash(&mut helm, &command),
            _ => panic!("unexpected command before the answer: {command:?}"),
        }
    }
    settle(cx);
    assert!(sent(&mut helm, cx).is_empty());
    (helm, cx, host)
}

/// Give `answer` beside the wake notice and a new preview that names another folder. Exactly one create goes
/// there, with consent for either YOLO answer and none when the user chose Guarded.
fn answer_that_wakes_may_change_folder(cx: &mut TestAppContext, answer: &'static str) {
    let (mut helm, cx, mut host) = yolo_question_beside_a_wake_notice(cx);
    test_support::click(cx, answer);
    if answer == STOP_ASKING {
        let write = take_only_setting_write(&mut helm, cx);
        helm.reply(write, 200, Some(json!({})));
        settle(cx);
    }
    let confirmed_resume = one_checkout_wake(&mut helm, cx);
    helm.reply(confirmed_resume.id, 200, None);
    settle(cx);
    connect_checkout_host(&mut helm, cx, &mut host);
    let preview = hold_woken_preview(&mut helm, cx, &host, "");
    assert!(
        sent(&mut helm, cx).is_empty(),
        "the new preview is still unanswered"
    );
    let create = create_woken_checkout(&mut helm, cx, &host, preview, "bar-2");
    let body = create.body.as_ref().unwrap();
    let yolo = answer != GUARDED;
    assert_eq!(body["confirm_yolo"] == true, yolo);
    let mode = if yolo { "yolo" } else { "guarded" };
    assert_eq!(body["launch"]["permissions"], mode);
}

/// A reconnect outside the launcher also invalidates its old preview. The
/// answer waits for the matching preview instead of losing the accepted press.
#[gpui::test]
fn checkout_yolo_consent_waits_for_the_preview_after_an_independent_reconnect(
    cx: &mut TestAppContext,
) {
    same_checkout_after_reconnect(cx, YOLO_ONCE);
}

/// Approval survives a reconnect to the same installation. Once the folder matches, only the reply to the
/// settings write may release the launch, and the new request must use the fresh connection.
#[gpui::test]
fn stop_asking_waits_for_the_same_folder_after_reconnect(cx: &mut TestAppContext) {
    same_checkout_after_reconnect(cx, STOP_ASKING);
}

/// Hold the answer at the new preview so an early settings write or a create would be visible to the test.
fn same_checkout_after_reconnect(cx: &mut TestAppContext, answer: &'static str) {
    let (mut helm, cx, mut host) = checkout_yolo_question(cx);
    let original_incarnation = host.incarnation;
    connect_checkout_host(&mut helm, cx, &mut host);
    assert_ne!(host.incarnation, original_incarnation);
    assert!(name_of(cx, "prompt-confirm").is_some());
    assert_folder_status(
        cx,
        "launcher-preview-pending",
        "launcher-preview-message",
        "Resolving checkout folder…",
    );
    test_support::click(cx, answer);
    answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-1");
    if answer == STOP_ASKING {
        let write = take_only_setting_write(&mut helm, cx);
        helm.reply(write, 200, Some(json!({})));
        settle(cx);
    }
    let commands = sent(&mut helm, cx);
    let [create] = &commands[..] else {
        panic!("one confirmed create after its preview expected, got {commands:?}");
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["confirm_yolo"], true);
    assert_eq!(body["expected_incarnation"], host.incarnation);
    assert_eq!(
        body["github_checkout"]["preview"]["incarnation"],
        host.incarnation
    );
    assert_eq!(body["cwd"], "/work/bar-1");
}

/// An independent reconnect can keep the installation and change the numbered checkout directory. The old answer
/// cannot authorize the new path, whether the preview settles before or after the answer.
fn changed_checkout_requires_a_fresh_press(
    cx: &mut TestAppContext,
    preview_before_answer: bool,
    answer: &'static str,
) {
    let (mut helm, cx, mut host) = checkout_yolo_question(cx);
    let original_incarnation = host.incarnation;
    connect_checkout_host(&mut helm, cx, &mut host);
    super::wake_tests::assert_published_host(cx, &host);
    assert_ne!(host.incarnation, original_incarnation);
    assert!(name_of(cx, "prompt-confirm").is_some());
    assert_folder_status(
        cx,
        "launcher-preview-pending",
        "launcher-preview-message",
        "Resolving checkout folder…",
    );
    if preview_before_answer {
        answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-2");
        assert_eq!(checkout_folder(cx), "/work/bar-2");
    }
    test_support::click(cx, answer);
    if !preview_before_answer {
        answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-2");
    }
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(checkout_folder(cx), "/work/bar-2");
    assert!(name_of(cx, "prompt-confirm").is_none());
    assert_eq!(shown_refusal(cx).as_deref(), Some(FOLDER_CHANGED));
    assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);

    test_support::click(cx, "launcher-launch");
    let commands = sent(&mut helm, cx);
    let [create] = &commands[..] else {
        panic!("one create from the fresh press expected, got {commands:?}");
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["cwd"], "/work/bar-2");
    assert!(
        body.get("confirm_yolo")
            .is_none_or(|value| value == &json!(false))
    );
}

/// The pending-preview continuation spends the answer only if the new preview names the accepted path.
#[gpui::test]
fn checkout_yolo_consent_expires_when_the_awaited_preview_changes_the_path(
    cx: &mut TestAppContext,
) {
    changed_checkout_requires_a_fresh_press(cx, false, YOLO_ONCE);
}

/// A refreshed preview already on screen does not change which directory the original one-time question approved.
#[gpui::test]
fn checkout_yolo_consent_expires_when_a_ready_preview_changes_the_path(cx: &mut TestAppContext) {
    changed_checkout_requires_a_fresh_press(cx, true, YOLO_ONCE);
}

/// Stop asking changes future launches on this host. A reconnect that allocates a different folder must stop
/// even that write when the new preview arrives after the answer.
#[gpui::test]
fn stop_asking_checks_the_folder_before_saving(cx: &mut TestAppContext) {
    changed_checkout_requires_a_fresh_press(cx, false, STOP_ASKING);
}

/// A redraw alongside the question must not replace the path from the refused launch.
#[gpui::test]
fn stop_asking_rejects_a_different_folder_already_on_screen(cx: &mut TestAppContext) {
    changed_checkout_requires_a_fresh_press(cx, true, STOP_ASKING);
}

/// Keep the write pending at the precise boundary between the two folder checks.
fn take_only_setting_write(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    let commands = sent(helm, cx);
    let [write] = &commands[..] else {
        panic!("only the setting write expected, got {commands:?}");
    };
    assert_eq!(write.path, STOP_ASKING_WRITE);
    assert_eq!(write.body, Some(json!({ "yolo_without_asking": true })));
    write.id
}

/// The host setting is permanent even if the answer couldn't start this session. The user needs both outcomes.
fn assert_saved_setting(cx: &mut VisualTestContext) {
    let nodes = test_support::frame(cx);
    let saved = nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-yolo-setting-saved"))
        .expect("the saved setting is reported independently of the launch");
    assert_eq!(saved.role, Some(gpui::Role::Alert));
    let words = saved.label.as_deref().unwrap();
    assert!(
        words.contains("host12") && words.contains("without asking"),
        "{words}"
    );
}

/// Supply the same revision a launch history reply would deliver. This invalidates the folder without a draft
/// edit, which would retire the question, or a reconnect, which would change the host connection as well.
fn observe_new_checkout_revision(cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        let launcher = layers::last_opened::<super::view::Launcher>(cx).unwrap();
        launcher.update(cx, |launcher, cx| {
            launcher.observe_checkout_config_revision(5, cx)
        });
    });
    settle(cx);
}

/// Hold the one preview that can authorize a write or launch. Any other command here would be premature.
fn hold_new_checkout_preview(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    observe_new_checkout_revision(cx);
    let commands = sent(helm, cx);
    let [preview] = &commands[..] else {
        panic!("expected only the fresh preview, got {commands:?}");
    };
    assert_eq!(preview.path, PREVIEW);
    assert_folder_status(
        cx,
        "launcher-preview-pending",
        "launcher-preview-message",
        "Resolving checkout folder…",
    );
    preview.id
}

/// Hold the replacement preview through the save reply. The setting now applies to future sessions
/// while this launch still depends on the folder.
fn saved_with_preview_pending(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, HostView, u64) {
    let (mut helm, cx, host) = checkout_yolo_question(cx);
    test_support::click(cx, STOP_ASKING);
    let write = take_only_setting_write(&mut helm, cx);
    let preview = hold_new_checkout_preview(&mut helm, cx);
    helm.reply(write, 200, Some(json!({})));
    settle(cx);
    assert!(sent(&mut helm, cx).is_empty());
    assert_saved_setting(cx);
    (helm, cx, host, preview)
}

/// A taken template name changes the candidate, never the approval. Choosing
/// the same permission afterwards must leave both outcomes visible.
#[gpui::test]
fn automatic_numbering_preserves_the_saved_notice(cx: &mut TestAppContext) {
    let (mut helm, cx, host) = checkout_yolo_question_named(cx, "review");
    test_support::click(cx, STOP_ASKING);
    let write = take_only_setting_write(&mut helm, cx);
    let preview = hold_new_checkout_preview(&mut helm, cx);
    helm.reply(write, 200, Some(json!({})));
    settle(cx);
    assert_saved_setting(cx);
    helm.reply(preview, 409, Some(json!(TAKEN)));
    settle(cx);
    let commands = sent(&mut helm, cx);
    let [next] = &commands[..] else {
        panic!("expected only the next candidate, got {commands:?}");
    };
    assert_eq!(next.path, PREVIEW);
    assert_eq!(next.body.as_ref().unwrap()["title"], "review-2");
    let mut ready = woken_checkout_reply(&host, "bar-review-2");
    ready["config_revision"] = json!(5);
    helm.reply(next.id, 200, Some(ready));
    settle(cx);
    assert_eq!(checkout_folder(cx), "/work/bar-review-2");
    assert_eq!(shown_refusal(cx), overtaken());
    let before = draft(cx);
    click_in_body(cx, "launcher-permissions-YOLO");
    assert_eq!(draft(cx), before);
    assert_saved_setting(cx);
    assert_eq!(shown_refusal(cx), overtaken());
    assert!(sent(&mut helm, cx).is_empty());
}

/// The folder can change without a single edit. Check it again after saving so the launch cannot
/// silently move to another directory.
#[gpui::test]
fn stop_asking_rechecks_the_folder_after_saving(cx: &mut TestAppContext) {
    let (mut helm, cx, host, preview) = saved_with_preview_pending(cx);
    let mut changed = woken_checkout_reply(&host, "bar-2");
    changed["config_revision"] = json!(5);
    helm.reply(preview, 200, Some(changed));
    settle(cx);
    assert_eq!(checkout_folder(cx), "/work/bar-2");
    assert!(
        sent(&mut helm, cx).is_empty(),
        "neither a retry nor a rollback"
    );
    assert_eq!(shown_refusal(cx).as_deref(), Some(FOLDER_CHANGED));
    assert_saved_setting(cx);
    focus_checkout_prompt(cx);
    assert_saved_setting(cx);
    test_support::keys(cx, "h");
    assert_eq!(draft(cx).prompt, "h");
    assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);
    assert_eq!(shown_refusal(cx), None);
}

/// The saved setting is already visible while the launch waits. An edit retires that
/// notice and cancels the launch. A late preview must not bring either one back.
#[gpui::test]
fn editing_after_saving_clears_the_notice_and_cancels_the_launch(cx: &mut TestAppContext) {
    let (mut helm, cx, host, preview) = saved_with_preview_pending(cx);
    focus_checkout_prompt(cx);
    test_support::keys(cx, "h");
    assert_eq!(draft(cx).prompt, "h");
    assert_eq!(
        canceled_line(cx).as_deref(),
        Some(super::view::LAUNCH_CANCELED)
    );
    assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);
    let mut same = woken_checkout_reply(&host, "bar-1");
    same["config_revision"] = json!(5);
    helm.reply(preview, 200, Some(same));
    settle(cx);
    assert_eq!(checkout_folder(cx), "/work/bar-1");
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);
}

/// A click alone should leave any pending launch or refusal intact. Type only after the input owns focus.
fn focus_checkout_prompt(cx: &mut VisualTestContext) {
    click_in_body(cx, "launcher-prompt");
    assert!(read(cx, |launcher, window, cx| launcher
        .prompt
        .focus_handle(cx)
        .is_focused(window)));
}

/// Leave the permanent answer waiting for the original folder. Returning a valid reply for that folder lets
/// cancellation tests distinguish an obsolete callback from a preview the launcher would have rejected anyway.
fn stop_asking_waiting(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, u64, Value) {
    let (mut helm, cx, host) = checkout_yolo_question(cx);
    let preview = hold_new_checkout_preview(&mut helm, cx);
    test_support::click(cx, STOP_ASKING);
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(shown_refusal(cx), None);
    let mut same = woken_checkout_reply(&host, "bar-1");
    same["config_revision"] = json!(5);
    (helm, cx, preview, same)
}

/// The write that settles this question starts only after the fresh preview. Exercise its reply in the YOLO
/// tests just as for a write that started on the original press.
pub(super) fn stop_asking_after_preview(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, u64) {
    let (mut helm, cx, preview, same) = stop_asking_waiting(cx);
    helm.reply(preview, 200, Some(same));
    settle(cx);
    let write = take_only_setting_write(&mut helm, cx);
    (helm, cx, write)
}

/// The user can move on during the first wait. If the settings write took a new activity mark, the
/// launch would take focus back despite that click.
#[gpui::test]
fn a_click_before_the_setting_write_keeps_the_new_checkout_in_the_background(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, preview, same) = stop_asking_waiting(cx);
    focus_checkout_prompt(cx);
    helm.reply(preview, 200, Some(same));
    settle(cx);
    let write = take_only_setting_write(&mut helm, cx);
    helm.reply(write, 200, Some(json!({})));
    settle(cx);
    let commands = sent(&mut helm, cx);
    let [create] = &commands[..] else {
        panic!("one create after the host setting was saved, got {commands:?}");
    };
    assert_eq!(create.path, "/api/sessions");
    assert_eq!(create.body.as_ref().unwrap()["cwd"], "/work/bar-1");
    super::launch_tests::created(&mut helm, cx, create.id, "b");
    assert_ne!(super::launch_tests::selected(cx).as_deref(), Some("b"));
}

/// A prompt edit leaves the folder current, but the answer no longer applies to that launch. The ordinary
/// cancellation line must survive the late reply, and the host must keep asking.
#[gpui::test]
fn editing_before_the_preview_cancels_stop_asking(cx: &mut TestAppContext) {
    let (mut helm, cx, preview, same) = stop_asking_waiting(cx);
    focus_checkout_prompt(cx);
    test_support::keys(cx, "h");
    assert_eq!(draft(cx).prompt, "h");
    assert_eq!(
        canceled_line(cx).as_deref(),
        Some(super::view::LAUNCH_CANCELED)
    );
    helm.reply(preview, 200, Some(same));
    settle(cx);
    assert_eq!(checkout_folder(cx), "/work/bar-1");
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(
        canceled_line(cx).as_deref(),
        Some(super::view::LAUNCH_CANCELED)
    );
    assert_eq!(shown_refusal(cx), None);
}

/// Templates are held only during the write. While the answer waits to check the folder, applying a
/// template must cancel it and leave the host setting alone even if the folder matches.
#[gpui::test]
fn a_template_before_the_preview_cancels_stop_asking(cx: &mut TestAppContext) {
    let (mut helm, cx, preview, same) = stop_asking_waiting(cx);
    pick_template(cx, Some("Choose a folder"));
    assert_eq!(draft(cx).prompt, "from the template");
    assert_eq!(
        name_of(cx, "launcher-banner").as_deref(),
        Some("Choose a folder")
    );
    assert_eq!(
        canceled_line(cx).as_deref(),
        Some(super::view::LAUNCH_CANCELED)
    );
    helm.reply(preview, 200, Some(same));
    settle(cx);
    assert_eq!(checkout_folder(cx), "/work/bar-1");
    assert!(sent(&mut helm, cx).is_empty());
}

/// The launcher can still close before the settings write starts. A late matching preview has no authority
/// to change future launches or bring the form back.
#[gpui::test]
fn closing_before_the_preview_cancels_stop_asking_silently(cx: &mut TestAppContext) {
    let (mut helm, cx, preview, same) = stop_asking_waiting(cx);
    test_support::click(cx, "launcher-cancel");
    assert!(!test_support::any_open(cx));
    helm.reply(preview, 200, Some(same));
    settle(cx);
    assert!(sent(&mut helm, cx).is_empty());
    assert!(!test_support::any_open(cx));
    cx.update(|_, cx| assert!(crate::notices::posted(cx).is_empty()));
}

/// The user has asked for a launch. If the folder can't be checked, explain why it stopped before saving.
#[gpui::test]
fn a_failed_preview_stops_the_permanent_answer_before_saving(cx: &mut TestAppContext) {
    let (mut helm, cx, preview, _) = stop_asking_waiting(cx);
    helm.reply(preview, 409, Some(json!("Checkout root unavailable.")));
    settle(cx);
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Checkout root unavailable.")
    );
    assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);
    assert_eq!(name_of(cx, STOP_ASKING), None);
}

/// A failure already on screen has the same cause as one that arrives during the wait. Give the host's
/// reason on the answer and leave future launches unchanged.
#[gpui::test]
fn a_preview_failure_already_on_screen_stops_the_permanent_answer(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = checkout_yolo_question(cx);
    let preview = hold_new_checkout_preview(&mut helm, cx);
    helm.reply(preview, 409, Some(json!("Checkout root unavailable.")));
    settle(cx);
    assert_eq!(
        name_of(cx, "launcher-preview-error").as_deref(),
        Some("Checkout root unavailable.")
    );
    test_support::click(cx, STOP_ASKING);
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Checkout root unavailable.")
    );
    assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);
}

/// The write and preview share an ordered channel. Let the UI process both replies together so that
/// reporting the saved setting cannot hide the host's reason for refusing the launch.
#[gpui::test]
fn a_preview_failure_alongside_the_save_reply_reports_both_outcomes(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = checkout_yolo_question(cx);
    test_support::click(cx, STOP_ASKING);
    let write = take_only_setting_write(&mut helm, cx);
    let preview = hold_new_checkout_preview(&mut helm, cx);
    helm.reply(write, 200, Some(json!({})));
    helm.reply(preview, 409, Some(json!("Checkout root unavailable.")));
    settle(cx);
    assert!(sent(&mut helm, cx).is_empty());
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some("Not launched. Checkout root unavailable.")
    );
    assert_saved_setting(cx);
}

/// A press on the connected frame approves its exact directory. A suspension delivered before the next frame does
/// not also give that press permission to Resume the host and let it pick a different directory.
#[gpui::test]
fn a_checkout_yolo_answer_before_the_wake_notice_cannot_resume(cx: &mut TestAppContext) {
    answer_before_the_wake_notice_cannot_resume(cx, YOLO_ONCE);
}

/// The guarded answer approves only that directory too.
#[gpui::test]
fn a_guarded_checkout_answer_before_the_wake_notice_cannot_resume(cx: &mut TestAppContext) {
    answer_before_the_wake_notice_cannot_resume(cx, GUARDED);
}

/// Without a displayed wake notice, the permanent answer cannot save a setting for the changed launch.
#[gpui::test]
fn stop_asking_before_the_wake_notice_cannot_save(cx: &mut TestAppContext) {
    answer_before_the_wake_notice_cannot_resume(cx, STOP_ASKING);
}

/// Click `answer` on the frame drawn before the store holds `host` in `state`.
fn answer_before_redraw(
    cx: &mut VisualTestContext,
    host: &mut HostView,
    state: HostStateView,
    answer: &'static str,
) {
    test_support::show_next_frame(cx);
    let confirm = test_support::center(cx, answer);
    host.state = state;
    cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        let meta = store
            .read(cx)
            .collections()
            .meta(Collection::Hosts)
            .unwrap()
            .clone();
        let changes = farhelm_helm_client::collections::decode_changes(CollectionChanges {
            collection: Collection::Hosts,
            meta,
            upsert: vec![KeyedEntry {
                key: HostView::key(host.id),
                value: serde_json::to_value(&*host).unwrap(),
            }],
            remove: Vec::new(),
        })
        .unwrap();
        store.update(cx, |store, cx| store.apply(&changes, cx));
        assert_eq!(
            store
                .read(cx)
                .collections()
                .get::<HostView>(&HostView::key(host.id))
                .unwrap()
                .state,
            host.state,
        );
        test_support::click_before_redraw(confirm, window, cx);
    });
    settle(cx);
}

fn answer_before_the_wake_notice_cannot_resume(cx: &mut TestAppContext, answer: &'static str) {
    let (mut helm, cx, mut host) = checkout_yolo_question(cx);
    assert_eq!(checkout_folder(cx), "/work/bar-1");
    let suspended = crate::session_list::environment_tests::suspended_at(100);
    answer_before_redraw(cx, &mut host, suspended, answer);
    if answer == STOP_ASKING {
        // The permanent answer can catch the changed launch before it even checks the folder.
        assert_eq!(
            shown_refusal(cx).as_deref(),
            Some(
                "Not launched. Launching would have woken the host. Review the current setup and press Launch again."
            )
        );
        assert_eq!(name_of(cx, "launcher-yolo-setting-saved"), None);
    } else {
        assert_eq!(
            shown_refusal(cx).as_deref(),
            Some(
                "Not launched. The host now needs to wake before it can prepare a checkout. Review the current setup before trying again."
            ),
            "the answer reached the launcher against the connected frame"
        );
    }
    assert_folder_status(
        cx,
        "launcher-preview-wake",
        "launcher-preview-message",
        "The folder is picked automatically when the host is ready",
    );
    assert!(sent(&mut helm, cx).iter().all(|command| {
        !matches!(
            command.path.as_str(),
            WAKE_RESUME | "/api/sessions" | STOP_ASKING_WRITE
        )
    }));
}

/// A late connection belongs to the host, not the expired press. The reopened form may preview for a new
/// press, but will not spend the old one.
#[gpui::test]
fn a_late_checkout_connection_cannot_spend_the_expired_press(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = suspended_checkout(cx, None);
    let resume = press_checkout_wake(&mut helm, cx);
    helm.reply(resume.id, 200, None);
    settle(cx);
    test_support::advance(cx, Duration::from_secs(59));
    assert_checkout_preparing(cx);
    test_support::advance(cx, Duration::from_secs(1));
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Not launched. The host resumed, but didn't connect within 60 seconds. The session wasn't started — try again."
        ),
    );
    assert!(name_of(cx, "launch-wake").is_none());
    assert!(
        super::environment_launch_tests::answer_except(&mut helm, cx, |command| {
            matches!(
                command.path.as_str(),
                PREVIEW | "/api/sessions" | WAKE_RESUME
            )
        })
        .is_empty()
    );
    connect_checkout_host(&mut helm, cx, &mut host);
    answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-1");
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
    assert!(name_of(cx, "launcher-launch").is_some());
}

/// A typed name authorizes exactly its matching folder. When the new connection finds that name taken,
/// re-show the form with the refusal so the user can choose a different title.
#[gpui::test]
fn a_woken_checkout_with_a_taken_typed_name_returns_to_the_form(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = suspended_checkout(cx, Some("taken"));
    let resume = press_checkout_wake(&mut helm, cx);
    helm.reply(resume.id, 200, None);
    settle(cx);
    connect_checkout_host(&mut helm, cx, &mut host);
    let preview = hold_woken_preview(&mut helm, cx, &host, "taken");
    preview.reply(&mut helm, 409, json!(TAKEN));
    settle(cx);
    assert_eq!(shown_refusal(cx).unwrap(), format!("Not launched. {TAKEN}"));
    assert_eq!(
        name_of(cx, "launcher-preview-error").as_deref(),
        Some(TAKEN)
    );
    assert_eq!(
        read(cx, |launcher, _, cx| launcher.name.text(cx).to_string()),
        "taken"
    );
    assert!(name_of(cx, "launch-wake").is_none());
    let after = sent(&mut helm, cx);
    assert!(to(&after, PREVIEW).is_empty());
    assert!(to(&after, "/api/sessions").is_empty());
}

/// A race that takes the freshly previewed path spends the old press. The user sees the new path and decides
/// whether to send another create.
#[gpui::test]
fn a_woken_checkout_that_loses_its_path_previews_again_without_creating(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = suspended_checkout(cx, None);
    let resume = press_checkout_wake(&mut helm, cx);
    helm.reply(resume.id, 200, None);
    settle(cx);
    connect_checkout_host(&mut helm, cx, &mut host);
    let preview = hold_woken_preview(&mut helm, cx, &host, "");
    let create = create_woken_checkout(&mut helm, cx, &host, preview, "bar-1");
    let words =
        "the checkout preview is no longer current; obtain a new preview before resubmitting";
    helm.reply_marked(
        create.id,
        409,
        vec![farhelm_proto::ui_channel::HelmMarker::CreateUnaccepted],
        Some(json!(words)),
    );
    settle(cx);
    assert!(shown_refusal(cx).unwrap().contains("Nothing was created"));
    answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-2");
    assert_eq!(checkout_folder(cx), "/work/bar-2");
    assert!(to(&sent(&mut helm, cx), "/api/sessions").is_empty());
}

/// Read both setups on a verified connection. The repository stays usable through suspension, but the folder
/// belongs to this connection and must disappear.
fn connected_with_recents(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, HostView) {
    use super::recents_view_tests::{answer_history, chosen, history, launched};
    use farhelm_proto::{LaunchHarness, LaunchPermission};

    let mut hosts = fixture_hosts(&[0, 11]);
    let mut host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    host.state =
        crate::hosts::tests::connected_with("0.40.0", host.identity.as_deref().unwrap(), 1);
    hosts.entries[1].value = serde_json::to_value(&host).unwrap();
    let open_draft = LaunchDraft::new(Some(host.id), "/work".into(), None);
    let (mut helm, cx) = launcher_with_hosts(cx, open_draft, hosts);
    let codex = chosen(
        LaunchHarness::Codex,
        None,
        None,
        Some(LaunchPermission::Guarded),
    );
    let mut checkout = launched("/work/old-checkout", &codex);
    checkout["host"] = json!(host.id);
    checkout["github_repo"] = json!({ "owner": "acme", "name": "bar" });
    let mut folder = launched("/work", &codex);
    folder["host"] = json!(host.id);
    answer_history(&mut helm, cx, &history(vec![checkout, folder]));
    assert!(recent_name(cx, 1).is_some(), "both rows were read");
    let row = recent_name(cx, 0).unwrap();
    assert!(
        row.contains("acme/bar") && !row.contains("Suspended"),
        "{row}"
    );
    (helm, cx, host)
}

/// See suspension through the intermediate state where neither setup can be used.
fn suspend_with_recents(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext, HostView) {
    let (mut helm, cx, mut host) = connected_with_recents(cx);
    super::wake_tests::push(
        &mut helm,
        cx,
        &mut host,
        crate::session_list::environment_tests::changing(
            farhelm_proto::LifecycleDirection::Suspending,
        ),
    );
    assert!(recent_name(cx, 0).is_none(), "the host is still changing");
    super::wake_tests::push(
        &mut helm,
        cx,
        &mut host,
        crate::session_list::environment_tests::suspended_at(100),
    );
    assert!(
        recent_name(cx, 0).is_some_and(|name| name.contains("acme/bar")),
        "the same installation has the repository choice"
    );
    assert!(recent_name(cx, 1).is_none());
    assert!(
        draft(cx).checkout.is_none(),
        "the recent setup has not been applied"
    );
    let outstanding = super::environment_launch_tests::answer_except(&mut helm, cx, |command| {
        matches!(
            command.path.as_str(),
            WAKE_RESUME | PREVIEW | "/api/launch-history?host=12"
        )
    });
    assert!(
        outstanding.is_empty(),
        "suspension alone sends no Resume or checkout traffic"
    );
    (helm, cx, host)
}

/// The create must use the fresh connection's preview. Give it a path distinct from both the old preview
/// and the recent setup's original directory so either stale choice fails the request check.
fn finish_recent_checkout(helm: &mut FakeHelm, cx: &mut VisualTestContext, host: &mut HostView) {
    let resume = one_checkout_wake(helm, cx);
    helm.reply(resume.id, 200, None);
    settle(cx);
    connect_checkout_host(helm, cx, host);
    let preview = hold_woken_preview(helm, cx, host, "");
    let create = create_woken_checkout(helm, cx, host, preview, "bar-2");
    helm.reply(create.id, 409, Some(json!("The test refused the create")));
    settle(cx);
}

/// A stale press leaves the repository chosen. Presenting the allocation notice must not replay that press.
/// Only the next Launch can wake the host.
fn launch_after_refresh(helm: &mut FakeHelm, cx: &mut VisualTestContext, host: &mut HostView) {
    super::wake_tests::assert_published_host(cx, host);
    test_support::show_next_frame(cx);
    pre_wake_traffic(helm, cx, None);
    let current = draft(cx);
    assert_eq!(current.host, Some(host.id));
    assert_eq!(current.target, None);
    assert_eq!(current.checkout.unwrap().repo, Some(repo("acme", "bar")));
    assert_eq!(
        current.agent.harness,
        Some(farhelm_proto::LaunchHarness::Codex)
    );
    let name = name_of(cx, "launcher-launch").unwrap();
    assert!(
        name.contains("(Suspended)") && name.contains("acme/bar"),
        "{name}"
    );
    assert!(name_of(cx, "launcher-wake-phase").is_some_and(|phase| phase.contains("Suspended")));
    test_support::click(cx, "launcher-launch");
    finish_recent_checkout(helm, cx, host);
}

/// A click on the exact connected path cannot consent to waking a sandbox and allocating a different folder.
#[gpui::test]
fn a_checkout_click_on_a_connected_preview_cannot_wake(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = connected_with_recents(cx);
    super::view_tests::click_recent(cx, 0);
    answer_reopened_checkout_preview(&mut helm, cx, &host, "bar-1");
    assert_eq!(checkout_folder(cx), "/work/bar-1");
    assert!(
        name_of(cx, "launcher-launch")
            .unwrap()
            .contains("/work/bar-1")
    );
    let before = draft(cx);
    let suspended = crate::session_list::environment_tests::suspended_at(100);
    answer_before_redraw(cx, &mut host, suspended, "launcher-launch");
    assert_eq!(draft(cx), before);
    launch_after_refresh(&mut helm, cx, &mut host);
}

/// Enter fills a still-offered repository even if the host fell asleep under the highlight. GPUI has drawn
/// the new phase for the key, but the user has yet to see it (R-Q6GC6).
#[gpui::test]
fn recent_checkout_enter_across_suspension_fills_without_waking(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = connected_with_recents(cx);
    assert!(super::view_tests::search_focused(cx));
    test_support::keys(cx, "down");
    assert_eq!(recent_selected(cx, 0), Some(true));
    assert!(draft(cx).checkout.is_none());
    test_support::show_next_frame(cx);
    super::wake_tests::push(
        &mut helm,
        cx,
        &mut host,
        crate::session_list::environment_tests::suspended_at(100),
    );
    super::wake_tests::assert_published_host(cx, &host);
    // keys() would present the changed row before Enter.
    cx.simulate_keystrokes("enter");
    launch_after_refresh(&mut helm, cx, &mut host);
}

/// The empty command pane applies and launches a recent checkout in the same Enter. The setup supplies its
/// repository choice while suspended, and only the new connection can supply its folder.
#[gpui::test]
fn recent_checkout_enter_wakes_the_verified_host_before_previewing(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = suspend_with_recents(cx);
    test_support::keys(cx, "down");
    assert_eq!(recent_selected(cx, 0), Some(true));
    test_support::keys(cx, "enter");
    finish_recent_checkout(&mut helm, cx, &mut host);
}

/// The highlighted setup's host is the one Enter would wake. The form still names a new container, so
/// guarding this press by the footer alone would needlessly make it take two presses.
#[gpui::test]
fn a_suspended_recent_checkout_can_replace_a_new_environment_in_one_press(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = connected_with_recents(cx);
    let target = super::environment_tests::container("web", 1);
    edit(cx, |draft| draft.choose_placement(Some(target.clone())));
    assert!(recent_name(cx, 0).unwrap().contains("acme/bar"));
    super::wake_tests::push(
        &mut helm,
        cx,
        &mut host,
        crate::session_list::environment_tests::suspended_at(100),
    );
    assert!(super::view_tests::search_focused(cx));
    test_support::keys(cx, "down");
    assert_eq!(recent_selected(cx, 0), Some(true));
    let row = recent_name(cx, 0).unwrap();
    assert!(
        row.contains("acme/bar") && row.contains("Suspended"),
        "{row}"
    );
    assert_eq!(draft(cx).target, Some(target));
    assert!(name_of(cx, "launcher-recent-phase").is_some_and(|words| words.contains("Suspended")));
    test_support::keys(cx, "enter");
    finish_recent_checkout(&mut helm, cx, &mut host);
}

/// Retargeting a suspended row must withdraw the previous installation's repository setup immediately, even
/// though neither row has a connected history key.
#[gpui::test]
fn a_changed_installation_loses_its_retained_checkout_setup(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host) = suspend_with_recents(cx);
    host.identity = Some("another-installation".into());
    let state = host.state.clone();
    super::wake_tests::push(&mut helm, cx, &mut host, state);
    assert!(recent_name(cx, 0).is_none());
    assert!(
        sent(&mut helm, cx)
            .iter()
            .all(|command| command.path != WAKE_RESUME)
    );
}
