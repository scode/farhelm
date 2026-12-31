//! Tests of the quick-launch dispatcher: resolving references and choosing the incomplete banner (pure), and, in the
//! real main view over the helm client's fake, what the ⚡ chord, the number keys and a sequence's Enter do with what
//! they name.
//!
//! The window tests start with no sessions, and direct launches start on the helm's own host (host1, connected, install
//! `identity1`) in `~`, and with these templates: `go` launches on its own (a command, YOLO answered no), `partial`
//! only sets a folder, `nowhere` names a host no install has, `offline` would launch `offline-cmd` on host2, which is
//! still connecting, `model-only` sets only the model `gpt-x`, which the catalog lists for Codex alone, and `wrong-model`
//! asks Claude for that Codex model. Which ones hold ⚡ and the number keys is each test's choice. A create the window
//! sends is read off the fake helm's commands; every other command is answered at once, the catalog read with
//! [`catalog`]. What the launcher says is read from its banner's and refusal alert's accessible text, which is the whole
//! sentence.

use std::collections::BTreeMap;
use std::time::Duration;

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::launcher::{LaunchTemplate, LauncherKind, TemplateDestination, TemplateFields};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionMeta, CollectionState, HostStateView,
    HostView, KeyedEntry, Preferences, SessionRow,
};
use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchTarget, Place};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::json;

use super::SEQUENCE_PREFIX_NAME;
use super::dispatch::{Origin, Reference, incomplete_banner, resolve};
use super::save_tests::panel_name_focused;
use super::sequence::{self, Binding, Refusal};
use super::shortcuts::Bindings;
use super::summary::Part;
use crate::actions::{QUICK_LAUNCH_CHORD, QUICK_SWITCHER_CHORD, SEQUENCE_PREFIX_CHORD};
use crate::launcher::checkout_tests::{
    connect_checkout_host, create_woken_checkout, hold_woken_preview, woken_checkout_reply,
};
use crate::launcher::environment_launch_tests::{self, answer_except, answer_with};
use crate::launcher::environment_tests::{account, built_json, ready_key, sandbox_place};
use crate::launcher::launch_tests::{creates_answering, creates_answering_with, is_status};
use crate::launcher::request::container_reason;
use crate::launcher::view::BANNER_SHOWS_FOR;
use crate::launcher::view_tests::fixture_hosts;
use crate::launcher::wake_tests::push as push_waking_host;
use crate::launcher::yolo_tests::refuse_for_yolo;
use crate::launcher::{self, launch};
use crate::main_view::MainView;
use crate::notices;
use crate::session_list::host_rail::tests::{node, within};
use crate::session_list::tests::{listing, painted, preferences_state, session};
use crate::test_support::{self, any_open, focused_id, frame, keys, label, meta, settle, started};
use crate::{focus, local_state};

// ---- Resolving and the banner ----------------------------------------------------------------------------------------

/// A template named `name` with `fields`.
fn template(name: &str, fields: TemplateFields) -> LaunchTemplate {
    LaunchTemplate {
        name: name.into(),
        fields,
    }
}

/// Names of what [`resolve`] found, or why it found nothing.
fn names(
    references: &[Reference],
    bindings: &Bindings,
    templates: &[LaunchTemplate],
) -> Result<Vec<String>, Refusal> {
    resolve(references, bindings, templates)
        .map(|found| found.into_iter().map(|template| template.name).collect())
}

/// Which refusal wins decides whether the user lands in Templates or in New, and R-K4BPH ties "no usable mark" to
/// Templates: a mark that names a deleted template must not launch nothing silently nor stand in for another one.
/// Specified: ⚡, a key and an exact name resolve in order, repeats kept; a ⚡ or key bound to nothing, or to a name no
/// template has, is refused as that unbound reference, with its digit, the first in order winning, named alone only
/// when it was the whole batch; a missing exact name wins over any of them, as the old dispatcher's missing-name check
/// did; names match exactly, never by case.
#[test]
fn references_resolve_in_order_and_unusable_ones_choose_the_fallback() {
    let templates = [
        template("one", TemplateFields::default()),
        template("two", TemplateFields::default()),
    ];
    let bindings = Bindings {
        marked: Some("two".into()),
        keys: BTreeMap::from([
            ("1".to_owned(), "one".to_owned()),
            ("2".to_owned(), "gone".to_owned()),
        ]),
    };
    let mark = Reference::Mark;
    let key = |digit: &str| Reference::Key(digit.into());
    let name = |name: &str| Reference::Name(name.into());
    assert_eq!(
        names(
            &[key("1"), mark.clone(), name("one")],
            &bindings,
            &templates
        ),
        Ok(vec!["one".into(), "two".into(), "one".into()])
    );
    assert_eq!(
        names(&[key("2"), mark.clone()], &bindings, &templates),
        Err(Refusal::Unbound(Binding {
            reference: sequence::Reference::Key("2".into()),
            alone: false,
        })),
        "a key bound to a deleted template is unusable"
    );
    let unmarked = Bindings {
        marked: None,
        ..bindings.clone()
    };
    assert_eq!(
        names(&[mark.clone(), key("9")], &unmarked, &templates),
        Err(Refusal::Unbound(Binding {
            reference: sequence::Reference::Mark,
            alone: false,
        })),
        "the first unusable binding is the one reported"
    );
    assert_eq!(
        names(&[key("9"), name("gone")], &bindings, &templates),
        Err(Refusal::Missing("gone".into())),
        "a missing name wins over an unusable binding"
    );
    assert_eq!(
        names(&[name("ONE")], &bindings, &templates),
        Err(Refusal::Missing("ONE".into())),
        "an exact name matches by case"
    );
    assert_eq!(
        names(&[key("9")], &bindings, &templates),
        Err(Refusal::Unbound(Binding {
            reference: sequence::Reference::Key("9".into()),
            alone: true,
        })),
        "a batch of one unbound key is named alone"
    );
}

/// The banner explains the gesture the user made, and the wrong advice would send them in circles: telling a sequence
/// to use the prefix it already used hides that the combined setup is what lacks a choice. Specified, in the old app's
/// words: a number key names its template and the prefix as this platform spells it; ⚡, Cmd+J and the switcher name
/// the template as needing more choices; a sequence speaks of the whole setup. Template names are host parts.
#[test]
fn the_incomplete_banner_follows_the_origin() {
    let templates = [template("model-only", TemplateFields::default())];
    let host = Part::Host("model-only".into());
    assert_eq!(
        incomplete_banner(Origin::NumberKey, &templates),
        vec![
            host.clone(),
            Part::Words(format!(
                " can't launch on its own. Fill in the remaining fields above, or press {} to combine it with other \
                 templates.",
                super::SEQUENCE_PREFIX_NAME
            )),
        ]
    );
    for origin in [Origin::Mark, Origin::TemplateList, Origin::Switcher] {
        assert_eq!(
            incomplete_banner(origin, &templates),
            vec![
                host.clone(),
                Part::Words(
                    " needs a few more settings before it can launch. Fill them in above.".into()
                ),
            ],
            "{origin:?}"
        );
    }
    assert_eq!(
        incomplete_banner(
            Origin::Sequence,
            &[templates[0].clone(), templates[0].clone()]
        ),
        vec![Part::Words(
            "This sequence is missing required fields. Fill them in above to launch.".into()
        )]
    );
}

// ---- The window ------------------------------------------------------------------------------------------------------

/// The model catalog the helm answers with: `gpt-x`, a Codex model and no other agent type's.
fn catalog() -> serde_json::Value {
    json!([{ "id": "gpt-x", "harness": "codex", "efforts": [] }])
}

/// A command launch of `true` answered not YOLO, which launches on its own.
fn runs_true() -> TemplateFields {
    TemplateFields {
        kind: Some(LauncherKind::Command),
        command: Some("true".into()),
        yolo: Some(false),
        ..TemplateFields::default()
    }
}

/// The templates collection holding the module docs' templates, available or not.
pub(super) fn templates(availability: Availability) -> CollectionState {
    let all = [
        template("go", runs_true()),
        template(
            "partial",
            TemplateFields {
                destination: Some(TemplateDestination::Folder("/srv/partial".into())),
                ..TemplateFields::default()
            },
        ),
        template(
            "nowhere",
            TemplateFields {
                host: Some("no-such-install".into()),
                ..runs_true()
            },
        ),
        template(
            "offline",
            TemplateFields {
                host: Some("identity2".into()),
                command: Some("offline-cmd".into()),
                ..runs_true()
            },
        ),
        template(
            "model-only",
            TemplateFields {
                model: Some(Some("gpt-x".into())),
                ..TemplateFields::default()
            },
        ),
        template(
            "wrong-model",
            TemplateFields {
                agent: Some(LaunchHarness::Claude),
                model: Some(Some("gpt-x".into())),
                ..TemplateFields::default()
            },
        ),
    ];
    let keys: Vec<&str> = all.iter().map(|template| template.name.as_str()).collect();
    CollectionState {
        collection: Collection::Templates,
        meta: CollectionMeta {
            availability,
            ..meta(&keys)
        },
        entries: all
            .iter()
            .map(|template| KeyedEntry {
                key: template.name.clone(),
                value: serde_json::to_value(template).unwrap(),
            })
            .collect(),
    }
}

/// The preferences collection with ⚡ on `marked`, if anything, and no number keys, from a helm that has shown the
/// Welcome card.
pub(super) fn marked(marked: Option<&str>) -> CollectionState {
    bound(marked, &[])
}

/// The preferences collection with ⚡ on `marked`, if anything, and number keys `keys` (each a digit and the template
/// name it holds).
fn bound(marked: Option<&str>, keys: &[(&str, &str)]) -> CollectionState {
    preferences_state(Preferences {
        quick_launch_template: marked.map(str::to_owned),
        template_shortcuts: keys
            .iter()
            .map(|(key, name)| ((*key).to_owned(), (*name).to_owned()))
            .collect(),
        // `welcome_seen` has been inert since the startup Welcome card was removed; fixtures keep it to avoid churn.
        welcome_seen: Some(true),
        ..Preferences::default()
    })
}

/// The real main view over the fake helm: no sessions, [`hosts`], the templates and ⚡ on `mark`.
pub(super) fn window<'a>(
    cx: &'a mut TestAppContext,
    mark: Option<&str>,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (mut helm, _connection) = started(cx);
    helm.connect(vec![
        listing(&[], &[]),
        // host1, the helm's own (connected, `identity1`), and host2 (ssh, connecting, `identity2`).
        fixture_hosts(&[0, 1]),
        marked(mark),
        templates(Availability::Available),
    ]);
    cx.run_until_parked();
    let (_, window) = test_support::open_view(cx, MainView::new);
    settle(window);
    (helm, window)
}

/// `state` pushed as the helm pushes a change.
pub(super) fn push(helm: &mut FakeHelm, cx: &mut VisualTestContext, state: CollectionState) {
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    });
    settle(cx);
}

/// The creates the window sent since the last call, every other command answered at once, the catalog read with
/// [`catalog`], round after round (the launcher's own helper).
pub(super) fn creates(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    creates_answering(helm, cx, &catalog())
}

/// Press the ⚡ chord once.
pub(super) fn chord(cx: &mut VisualTestContext) {
    keys(cx, QUICK_LAUNCH_CHORD);
}

/// Press number key `digit`'s chord once, as this platform spells it (Cmd+digit, Ctrl+Shift+digit). The keystroke
/// carries no native identity, so the physical-key table matches it by its logical key, as it does every injected key
/// (`crate::actions`).
pub(super) fn number_key(cx: &mut VisualTestContext, digit: u8) {
    let chord = if cfg!(target_os = "macos") {
        format!("cmd-{digit}")
    } else {
        format!("ctrl-shift-{digit}")
    };
    keys(cx, &chord);
}

/// The list already shows the folder before the user picks the template. Only the open draft
/// distinguishes a pending or refused pick from one that actually changed the launch.
pub(super) fn partial_applied(cx: &mut VisualTestContext) -> bool {
    launcher::view_tests::shown_draft(cx).folder.value() == "/srv/partial"
}

/// Every line of text the frame painted, joined with single spaces.
pub(super) fn text(cx: &mut VisualTestContext) -> String {
    painted(&frame(cx)).join(" ")
}

/// The launcher's banner, by its accessible text, if one is drawn.
pub(super) fn banner(cx: &mut VisualTestContext) -> Option<String> {
    label(cx, "launcher-banner")
}

/// The launcher's refusal alert (a press's reason, the helm's words), by its accessible text, if one is drawn.
fn refusal(cx: &mut VisualTestContext) -> Option<String> {
    label(cx, "launcher-refusal")
}

/// The launcher's refusal note (a quick launch's refusal on New, a shortcut's in the open launcher), drawn as its own
/// alert above the refusal alert, by its accessible text, if one is drawn.
pub(super) fn note(cx: &mut VisualTestContext) -> Option<String> {
    label(cx, "launcher-note")
}

/// Whether the launch whose create is out is still a quick launch New never showed.
pub(super) fn unseen(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| launch::pending_unseen_quick_launch(cx))
}

/// Open New, as its button would, and answer its catalog read, checking that it opened with nothing to say.
fn open_new(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    assert!(
        cx.update(launcher::entry::open_new),
        "the premise: New opened"
    );
    assert!(creates(helm, cx).is_empty(), "opening New sends no create");
    assert_eq!(
        (banner(cx), note(cx), refusal(cx)),
        (None, None, None),
        "the premise: New says nothing"
    );
}

// ---- The page ----

/// The point of quick launch is a session without the launcher: the chord "starts the marked template directly when no
/// dialog is open, without showing the launcher on success" (R-QAPWR), through New's submission path (R-RH01T).
/// The "never shown" mark must hold until the launch settles, since naming the session turns on it. Specified: with
/// `go` marked, the chord sends one create on the default host (host1, `~`) with the template's command, opens no layer
/// and leaves the launch marked as a quick launch never shown; a press while the create is out sends nothing more, and
/// the sequence prefix shows a refusal until Escape; a create still out two
/// seconds later shows the launcher's progress pill, as any hidden launch does (R-E733N: "Once the launch request has
/// waited about two seconds, a small pill at the bottom of the window shows"), since a quick launch is nothing but a
/// launch whose launcher was never drawn; once the helm lists the new session and answers, the pill goes, and since the
/// presses made while the create was out count as moving on (R-ATB8Q: success selects the new session only if the user
/// "pressed no key or pointer button since dispatch or their last launcher answer"), nothing is selected and the
/// "Started" report names the session. A quick launch the user waited for opening its session is
/// `a_taken_base_name_is_numbered_and_launched_out_of_sight`.
#[gpui::test]
fn the_chord_launches_the_marked_template_unseen(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("go"));
    chord(cx);
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one press sent one create, not {}", sent.len());
    };
    let body = create.body.clone().unwrap_or_default();
    assert_eq!(body["host"], json!(1), "{body}");
    assert_eq!(body["cwd"], json!("~"), "{body}");
    assert_eq!(
        body["command"]["command"],
        json!("true"),
        "the template's command"
    );
    assert!(!any_open(cx), "the launcher was never shown");
    assert!(
        unseen(cx),
        "the launch is marked as a quick launch New never showed"
    );

    chord(cx);
    assert!(
        creates(&mut helm, cx).is_empty(),
        "a press while the create is out sent nothing"
    );
    assert!(unseen(cx), "and left the mark alone");
    keys(cx, SEQUENCE_PREFIX_CHORD);
    assert!(
        label(cx, "sequence-pill").is_some_and(|text| text.contains("pending launch")),
        "the prefix explains why it cannot launch"
    );
    keys(cx, "escape");
    test_support::advance(cx, Duration::from_secs(2));
    let progress = label(cx, "launch-progress").expect("the progress pill shows");
    assert!(progress.starts_with("Launching on "), "{progress:?}");

    push(&mut helm, cx, listing(&["n"], &[session("n")]));
    helm.reply(create.id, 200, Some(session("n").entry().value));
    settle(cx);
    assert_eq!(
        label(cx, "launch-progress"),
        None,
        "the reply took the pill down"
    );
    assert_eq!(
        cx.update(|_, cx| local_state::selected(cx)),
        None,
        "the user moved on, so nothing opened"
    );
    assert_eq!(
        label(cx, "launch-started-report").as_deref(),
        Some("Started “n”")
    );
}

/// R-PTJQY: there is "No naming dialog for a launch that revealed New", even "if a later submission succeeds". The mark
/// that naming reads must go the moment the launcher is shown. Specified: `go` launched by the chord and refused by the
/// helm comes back shown with the helm's words; a press of Launch sends a second create, which is no longer a quick
/// launch New never showed.
#[gpui::test]
fn a_revealed_quick_launch_is_no_longer_unseen(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("go"));
    chord(cx);
    let sent = creates(&mut helm, cx);
    assert!(
        unseen(cx),
        "the premise: the first create is an unseen quick launch"
    );
    test_support::advance(cx, Duration::from_secs(3));
    helm.reply(sent[0].id, 409, Some(json!("the folder does not exist")));
    settle(cx);
    assert_eq!(
        refusal(cx).as_deref(),
        Some("Not launched. the folder does not exist")
    );
    test_support::click(cx, "launcher-launch");
    assert_eq!(
        creates(&mut helm, cx).len(),
        1,
        "Launch sent the draft again"
    );
    assert!(
        !unseen(cx),
        "a launch from the shown launcher is not unseen"
    );
    // A launch from the revealed form starts a fresh two-second wait.
    test_support::advance(cx, Duration::from_millis(1900));
    assert!(label(cx, "launch-progress").is_none());
    test_support::advance(cx, Duration::from_millis(200));
    assert!(label(cx, "launch-progress").is_some());
}

/// R-4FH5Z: "An edited marked template that does not supply what its active launch kind needs opens New with it applied
/// and a prominent banner saying it needs more choices", and the banner is the launcher's to clear once the user starts
/// editing. Launching it would only be refused. Specified: with `partial` marked, the chord sends no create and opens
/// New with the template's folder and a banner below the actions asking the user to complete the setup above. Editing
/// the folder takes the banner away, so move focus out of the command field before typing.
#[gpui::test]
fn an_incomplete_mark_opens_new_with_its_choices_and_banner(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    chord(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(partial_applied(cx), "New, with the template applied");
    assert_eq!(
        banner(cx).as_deref(),
        Some("partial needs a few more settings before it can launch. Fill them in above.")
    );
    assert!(
        test_support::bounds(cx, "launcher-launch").bottom()
            <= test_support::bounds(cx, "launcher-banner").top(),
        "the banner was shown below the actions and fields it refers to"
    );
    test_support::click(cx, "launcher-folder-row");
    assert!(
        within(&frame(cx), "launcher-folder")
            .iter()
            .any(|node| node.flags.focused)
    );
    assert!(
        banner(cx).is_some(),
        "focus alone leaves the banner in view"
    );
    keys(cx, "x");
    assert_eq!(banner(cx), None, "an edit took the banner away");
}

/// A template's model picks its owning harness when none is selected (R-98DHP, R-VBXRE).
/// That needs the catalog, so a quick launch reads it before applying. Specified:
/// with `model-only` marked, the chord opens New with the model applied, its agent type Codex picked by the catalog (the
/// footer names it), and the needs-more-choices banner, not a refusal.
#[gpui::test]
fn a_model_only_template_picks_its_agent_type_from_the_catalog(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("model-only"));
    chord(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert_eq!(note(cx), None, "the model applied");
    assert_eq!(
        banner(cx).as_deref(),
        Some("model-only needs a few more settings before it can launch. Fill them in above.")
    );
    let shown = text(cx);
    assert!(
        shown.contains("gpt-x"),
        "the model field shows it: {shown:?}"
    );
    assert!(
        label(cx, "launcher-launch").is_some_and(|name| name.starts_with("Launch Codex · ")),
        "the launch action names Codex as the agent type"
    );
}

/// R-94924: a template field that does not apply, such as "a model the chosen agent type does not offer", "is refused
/// naming the field and applies nothing". Without the catalog the model would launch as a typed id for that agent.
/// Specified: with `wrong-model` marked (Claude with a Codex-only model), the chord sends no create and opens New with
/// "Not launched." and the refusal naming the model.
#[gpui::test]
fn a_model_the_agent_type_does_not_offer_is_refused(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("wrong-model"));
    chord(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    let shown = note(cx).expect("New opened with a refusal");
    assert!(
        shown.starts_with("Not launched. Template \"wrong-model\" was not applied. Model: ")
            && shown.contains("Claude")
            && shown.contains("gpt-x"),
        "{shown:?}"
    );
}

/// A failed recipe read with a direction override in the helm's explanation, to catch an unescaped error in New.
pub(super) fn unreadable_recipes() -> CollectionState {
    CollectionState {
        collection: Collection::Recipes,
        meta: CollectionMeta {
            availability: Availability::Unavailable {
                error: "read \u{202e}failed".into(),
            },
            ..meta(&[])
        },
        entries: Vec::new(),
    }
}

/// Verify the store saw a failed read. An absent collection would exercise the loading fallback instead.
pub(super) fn assert_recipes_unreadable(cx: &mut VisualTestContext) {
    use crate::launcher::request::Recipes;
    cx.update(|_, cx| {
        let store = crate::session::current_store(cx).expect("connected window");
        assert!(matches!(
            Recipes::of(store.read(cx).collections()),
            Recipes::Unreadable(_)
        ));
    });
}

/// A failed read says nothing about whether the recipe still exists. Quick launch must show the helm's error
/// alongside the recipe name, leave the draft untouched and still let a shortcut apply a folder on its own.
#[gpui::test]
fn an_unreadable_catalog_refuses_only_templates_that_need_recipes(cx: &mut TestAppContext) {
    let (mut helm, _connection) = started(cx);
    helm.connect(vec![
        listing(&[], &[]),
        fixture_hosts(&[0, 1]),
        bound(Some("build"), &[("1", "partial")]),
        templates_with(template(
            "build",
            TemplateFields {
                recipe: Some("web".into()),
                ..runs_true()
            },
        )),
        unreadable_recipes(),
    ]);
    cx.run_until_parked();
    let (_, cx) = test_support::open_view(cx, MainView::new);
    settle(cx);
    assert_recipes_unreadable(cx);
    chord(cx);
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == "/api/environment-sessions" || command.path == "/api/sessions"
    });
    assert!(sent.is_empty());
    assert_eq!(
        note(cx).as_deref(),
        Some(
            "Not launched. Template \"build\" was not applied. Host: Can't check recipe \"web\". read <U+202E>failed"
        )
    );
    let draft = launcher::view_tests::shown_draft(cx);
    assert!(draft.target.is_none());
    assert!(draft.command.command.is_empty());
    assert!(!partial_applied(cx));
    number_key(cx, 1);
    assert!(partial_applied(cx));
    assert_eq!(note(cx), None);
}

/// Assert that the shown launcher holds nothing the refused `nowhere` sets: its Command tab, its command and its YOLO
/// answer. A partly applied `nowhere` would leave those behind; it names no folder, so looking at that proves nothing
/// about the refusal. Its host matches no row and could not be chosen, so the last check shows only that the refusal did
/// not move the draft's own host.
fn assert_nothing_of_nowhere_applied(cx: &mut VisualTestContext) {
    let draft = crate::launcher::view_tests::shown_draft(cx);
    assert_eq!(
        draft.tab,
        crate::launcher::draft::Tab::Agent,
        "nowhere's tab was not applied"
    );
    assert_eq!(
        draft.command.command, "",
        "nowhere's command was not applied"
    );
    assert_eq!(
        draft.command.yolo, None,
        "nowhere's YOLO answer was not applied"
    );
    assert_eq!(draft.host, Some(1), "the refusal left the host alone");
}

/// R-94924 and R-12PKE: a template that does not apply "is refused with a message naming the field, and nothing from it
/// is applied", and a quick launch's refusal reveals New with it. Specified: with `nowhere` marked, the chord sends no
/// create and opens New on intrinsic defaults (none of the fields `nowhere` sets changed) with the refusal alert, "Not
/// launched." first, naming `nowhere` and its host.
#[gpui::test]
fn a_refused_mark_opens_new_unchanged_with_the_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("nowhere"));
    chord(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    let shown = note(cx).expect("New opened with a refusal");
    assert!(
        shown.starts_with("Not launched. ") && shown.contains("nowhere") && shown.contains("host"),
        "{shown:?}"
    );
    assert_nothing_of_nowhere_applied(cx);
}

/// The launcher, not the shortcut, judges whether a draft can launch: a template naming a host that is not connected
/// must neither send a create nor launch somewhere else (the old "quick launch reveals an offline host without
/// dispatching a create"), and the launcher it shows must show the draft it would launch, its fields included, not the
/// prefill it was made from. Specified: with `offline` marked, the chord sends no create and shows the launcher with
/// "Not launched." and the host reason beside Launch, its command field holding the template's `offline-cmd` (which the
/// footer never shows, so only the field can paint it).
#[gpui::test]
fn a_draft_the_launcher_refuses_is_shown_with_its_reason(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("offline"));
    chord(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing was sent");
    assert_eq!(
        refusal(cx).as_deref(),
        Some("Not launched. Choose a connected host before launching")
    );
    assert!(
        text(cx).contains("offline-cmd"),
        "the command field shows the draft's command"
    );
}

/// Hold Resume open so the tests can move the selection or change host state independently of its reply.
fn begin_suspended_quick_launch(
    cx: &mut TestAppContext,
    destination: Option<TemplateDestination>,
) -> (FakeHelm, &mut VisualTestContext, HostView, FakeCommand) {
    begin_template_wake(
        cx,
        TemplateFields {
            destination,
            ..runs_true()
        },
        false,
    )
}

/// Press the marked template or its number key against a suspended host with a loaded custom-agent catalog.
fn press_template_on_suspended_host(
    cx: &mut TestAppContext,
    fields: TemplateFields,
    numbered: bool,
) -> (FakeHelm, &mut VisualTestContext, HostView) {
    let (mut helm, connection) = started(cx);
    let mut hosts = fixture_hosts(&[0, 11]);
    hosts.entries[1].value["name"] = json!("שלום\u{202e}box");
    let host: HostView = serde_json::from_value(hosts.entries[1].value.clone()).unwrap();
    assert_eq!(host.identity.as_deref(), Some("identity12"));
    assert!(matches!(host.state, HostStateView::Suspended { .. }));
    let snapshot = vec![
        listing(&[], &[]),
        hosts,
        CollectionState {
            collection: Collection::CustomAgents,
            meta: meta(&[]),
            entries: Vec::new(),
        },
        if numbered {
            bound(None, &[("1", "paused")])
        } else {
            marked(Some("paused"))
        },
        templates_with(template(
            "paused",
            TemplateFields {
                host: Some("identity12".into()),
                ..fields
            },
        )),
    ];
    helm.connect(snapshot.clone());
    cx.run_until_parked();
    test_support::check_store(&connection, &snapshot, cx);
    let (_, cx) = test_support::open_view(cx, MainView::new);
    settle(cx);
    if numbered {
        number_key(cx, 1);
    } else {
        chord(cx);
    }
    (helm, cx, host)
}

/// Hold the authorized Resume for inspection. No preview or create can precede it, even when the template
/// already carries a managed checkout and a base name.
fn begin_template_wake(
    cx: &mut TestAppContext,
    fields: TemplateFields,
    numbered: bool,
) -> (FakeHelm, &mut VisualTestContext, HostView, FakeCommand) {
    let (mut helm, cx, host) = press_template_on_suspended_host(cx, fields, numbered);
    let sent = answer_except(&mut helm, cx, |command| {
        matches!(
            command.path.as_str(),
            "/api/sessions" | PREVIEW | "/api/hosts/12/resume"
        )
    });
    let [resume] = &sent[..] else {
        panic!("one Resume expected, got {sent:?}")
    };
    assert_eq!(resume.path, "/api/hosts/12/resume");
    assert!(!any_open(cx));
    (helm, cx, host, resume.clone())
}

/// A marked template can survive retirement of its declared agent. Pressing the chord must reveal
/// New with the refusal before any attempt to resume the target host, and leave its prefill intact.
#[gpui::test]
fn a_retired_declaration_on_a_shortcut_never_wakes_the_host(cx: &mut TestAppContext) {
    check_retired_shortcut(cx, LaunchHarness::Grok);
}

/// Retirement without a successor has the same effect. A saved Cursor shortcut must leave the host suspended.
#[gpui::test]
fn a_cursor_declaration_on_a_shortcut_never_wakes_the_host(cx: &mut TestAppContext) {
    check_retired_shortcut(cx, LaunchHarness::Cursor);
}

/// Check Resume as well as create. A refusal after attempting to wake the host comes too late.
fn check_retired_shortcut(cx: &mut TestAppContext, retired: LaunchHarness) {
    let (mut helm, cx, _) = press_template_on_suspended_host(
        cx,
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(retired),
            command: Some("my-tool {farhelm_args}".into()),
            yolo: Some(false),
            ..TemplateFields::default()
        },
        false,
    );
    let sent = answer_except(&mut helm, cx, |command| {
        matches!(
            command.path.as_str(),
            "/api/sessions" | "/api/hosts/12/resume"
        )
    });
    assert!(sent.is_empty(), "the refused shortcut sent {sent:?}");
    let shown = note(cx).expect("New opened with a refusal");
    assert!(
        shown.contains("paused")
            && shown.contains(retired.display_name())
            && shown.contains("agent type"),
        "{shown}"
    );
    let draft = crate::launcher::view_tests::shown_draft(cx);
    assert_eq!(draft.host, Some(1));
    assert!(draft.command.command.is_empty());
}

/// A shortcut for a withdrawn registration brings New forward to explain the refusal. Waking its suspended host
/// first could start billing for a launch that cannot happen.
#[gpui::test]
fn a_deleted_custom_agent_shortcut_leaves_the_host_suspended(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = press_template_on_suspended_host(
        cx,
        TemplateFields {
            agent: Some(LaunchHarness::Custom),
            custom_agent: Some(Some("withdrawn-code".into())),
            destination: Some(TemplateDestination::Folder("~".into())),
            ..TemplateFields::default()
        },
        false,
    );
    let sent = answer_except(&mut helm, cx, |command| {
        matches!(
            command.path.as_str(),
            "/api/sessions" | "/api/hosts/12/resume"
        )
    });
    assert!(sent.is_empty(), "an invalid draft sent {sent:?}");
    assert!(any_open(cx));
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx)
            .agent
            .custom_agent
            .as_deref(),
        Some("withdrawn-code"),
    );
    assert_eq!(
        refusal(cx).as_deref(),
        Some("Not launched. This custom agent was deleted. Choose another agent to launch.")
    );
}

/// The tests with an explicit folder all authorize a complete launch at the shortcut.
fn begin_folder_wake(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext, HostView, FakeCommand) {
    begin_suspended_quick_launch(cx, Some(TemplateDestination::Folder("~".into())))
}

/// A shortcut authorizes Resume and keeps the launcher out of sight. Once connected, the usual quick-launch
/// success path selects the session and opens its naming editor.
#[gpui::test]
fn a_suspended_quick_launch_resumes_then_opens_its_naming_editor(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host, resume) = begin_folder_wake(cx);
    assert!(
        crate::session_list::host_rail::tests::texts_within(&frame(cx), "launch-wake")
            .iter()
            .any(|text| crate::host_text::tests::paints_isolated(&text.text, "שלום<U+202E>box")),
        "the host name cannot reorder the pill's words"
    );
    helm.reply(resume.id, 200, None);
    settle(cx);
    push_waking_host(
        &mut helm,
        cx,
        &mut host,
        crate::session_list::environment_tests::connected(),
    );
    let launched = creates(&mut helm, cx);
    let [create] = &launched[..] else {
        panic!("one create expected, got {launched:?}")
    };
    assert_eq!(create.body.as_ref().unwrap()["host"], 12);
    assert!(!any_open(cx));
    let made = session("n").host(12);
    push(&mut helm, cx, listing(&["n"], std::slice::from_ref(&made)));
    helm.reply(create.id, 200, Some(made.entry().value));
    settle(cx);
    assert_eq!(
        cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("n")
    );
    assert!(cx.debug_bounds("rename-field").is_some());
    assert!(
        within(&frame(cx), "rename-title")
            .iter()
            .any(|node| node.flags.focused),
        "the naming editor took focus in its title field"
    );
}

/// The hidden launch must leave input with the switcher the user opens during Resume, even when its create
/// succeeds. The switcher read is behind Resume on the same channel.
#[gpui::test]
fn a_suspended_quick_launch_leaves_the_switcher_in_control(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host, resume) = begin_folder_wake(cx);
    keys(cx, QUICK_SWITCHER_CHORD);
    assert!(cx.debug_bounds("quick-switcher").is_some());
    let search_focused = |cx: &mut VisualTestContext| {
        within(&frame(cx), "quick-switcher-search")
            .iter()
            .any(|node| node.flags.focused)
    };
    assert!(search_focused(cx), "the switcher's field took focus");
    assert!(label(cx, "launch-wake").is_some());
    let reads = helm.commands();
    let [read] = &reads[..] else {
        panic!("only the switcher read should be queued, got {reads:?}");
    };
    assert_eq!(read.path, "/api/sessions?sort=activity");
    helm.reply(resume.id, 200, None);
    helm.reply(
        read.id,
        200,
        Some(json!({ "sessions": [], "total": 0, "truncated": false })),
    );
    settle(cx);
    push_waking_host(
        &mut helm,
        cx,
        &mut host,
        crate::session_list::environment_tests::connected(),
    );
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create expected, got {sent:?}");
    };
    // The wake has its own clock. The create gets the whole delay.
    test_support::advance(cx, Duration::from_millis(1900));
    assert!(label(cx, "launch-progress").is_none());
    test_support::advance(cx, Duration::from_millis(200));
    assert!(label(cx, "launch-progress").is_some());
    let made = session("n").host(12);
    push(&mut helm, cx, listing(&["n"], std::slice::from_ref(&made)));
    helm.reply(create.id, 200, Some(made.entry().value));
    settle(cx);
    assert!(creates(&mut helm, cx).is_empty());
    assert!(cx.debug_bounds("quick-switcher").is_some());
    assert!(search_focused(cx), "the switcher's field kept focus");
    assert_eq!(cx.update(|_, cx| local_state::selected(cx)), None);
    assert!(label(cx, "launcher-launch").is_none());
    assert!(cx.debug_bounds("rename-field").is_none());
}

/// The capsule during a wake represents preparation. Refusing the sole authorized create returns the quick
/// launch's draft while the user is still waiting for it.
#[gpui::test]
fn a_suspended_quick_launch_returns_after_its_one_create_is_refused(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host, resume) = begin_folder_wake(cx);
    test_support::advance(cx, Duration::from_secs(3));
    cx.update(|window, cx| {
        crate::launcher::launch::report_wait("Wait for the pending launch to finish", window, cx)
    });
    settle(cx);
    assert!(is_status(cx, "launch-wake"));
    assert!(label(cx, "launch-progress").is_none());
    assert!(helm.commands().is_empty());
    helm.reply(resume.id, 200, None);
    settle(cx);
    push_waking_host(
        &mut helm,
        cx,
        &mut host,
        crate::session_list::environment_tests::connected(),
    );
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create expected, got {sent:?}");
    };
    helm.reply(create.id, 409, Some(json!("The test refused the create")));
    settle(cx);
    assert_eq!(
        refusal(cx).as_deref(),
        Some("Not launched. The test refused the create")
    );
    assert!(label(cx, "launch-wake").is_none());
    assert!(creates(&mut helm, cx).is_empty());
}

/// Opening a session during Resume must not redirect the shortcut to that session's folder. The wake
/// supplies a connection, and the launch can use home immediately without asking for that host's history.
#[gpui::test]
fn a_suspended_quick_launch_keeps_its_folder_default_when_selection_moves(cx: &mut TestAppContext) {
    let (mut helm, cx, mut host, resume) = begin_suspended_quick_launch(cx, None);
    assert_eq!(cx.update(|_, cx| local_state::selected(cx)), None);
    let mut sessions = listing(&["other"], &[session("other").host(12).cwd("/srv/other")]);
    sessions.entries[0].value["host_identity"] = json!(host.identity);
    push(&mut helm, cx, sessions);
    test_support::click(cx, "session-row-other");
    assert_eq!(
        cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("other")
    );
    assert_eq!(
        cx.update(|_, cx| {
            let store = crate::session::current_store(cx).expect("the test opened a helm");
            let open = launcher::entry::open_session(cx);
            launcher::entry::session_folder(store.read(cx).collections(), open.as_ref(), 12)
        })
        .as_deref(),
        Some("/srv/other"),
        "the later selection is a valid folder default on this installation"
    );
    helm.reply(resume.id, 200, None);
    settle(cx);
    answer_except(&mut helm, cx, |_| false);
    push_waking_host(
        &mut helm,
        cx,
        &mut host,
        crate::session_list::environment_tests::connected(),
    );
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == "/api/sessions" || command.path.starts_with("/api/launch-history")
    });
    let [create] = &sent[..] else {
        panic!("expected a create without a history read, got {sent:?}");
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["host"], 12);
    assert_eq!(body["expected_incarnation"], host.incarnation);
    assert_eq!(body["cwd"], "~");
    helm.reply(create.id, 409, Some(json!("The test refused the create")));
    settle(cx);
}

/// The launch history of `host` whose only launch went into `/srv/last-work`.
fn last_work_history(host: i64) -> serde_json::Value {
    json!({
        "launches": [{
            "host": host, "github_repo": null, "canonical_cwd": "/srv/last-work", "cwd": "/srv/last-work",
            "selection": { "harness": "codex" }, "created_at": 1, "creation_seq": null,
        }],
        "folders": [],
        "checkout_config_revision": 1,
    })
}

/// Each shortcut authorizes the base name's suffix search on the awakened connection. The first folder is
/// taken, so only the second fresh preview may send a create.
fn a_checkout_shortcut_numbers_its_base_after_wake(cx: &mut TestAppContext, numbered: bool) {
    let fields = TemplateFields {
        destination: Some(TemplateDestination::Github("acme/bar".into())),
        name: Some("review".into()),
        ..runs_true()
    };
    let (mut helm, cx, mut host, resume) = begin_template_wake(cx, fields, numbered);
    helm.reply(resume.id, 200, None);
    settle(cx);
    connect_checkout_host(&mut helm, cx, &mut host);
    let first = hold_woken_preview(&mut helm, cx, &host, "review");
    first.reply(&mut helm, 409, json!(TAKEN));
    settle(cx);
    let second = hold_woken_preview(&mut helm, cx, &host, "review-2");
    let create = create_woken_checkout(&mut helm, cx, &host, second, "bar-review-2");
    assert_eq!(create.body.as_ref().unwrap()["title"], "review-2");
    helm.reply(create.id, 409, Some(json!("The test refused the create")));
    settle(cx);
    assert_eq!(
        refusal(cx).as_deref(),
        Some("Not launched. The test refused the create")
    );
    assert!(label(cx, "launch-wake").is_none());
    assert!(creates(&mut helm, cx).is_empty());
}

/// The marked template launches under its own numbered name without reopening the form.
#[gpui::test]
fn the_marked_checkout_wakes_the_host_and_numbers_its_name(cx: &mut TestAppContext) {
    a_checkout_shortcut_numbers_its_base_after_wake(cx, false);
}

/// The number key keeps the same allocation authority as the marked template through the wake.
#[gpui::test]
fn a_number_key_checkout_wakes_the_host_and_numbers_its_name(cx: &mut TestAppContext) {
    a_checkout_shortcut_numbers_its_base_after_wake(cx, true);
}

/// A host dropping out before the new preview answers is a visible launch refusal. A late ready preview
/// cannot silently re-arm the spent shortcut.
#[gpui::test]
fn a_woken_checkout_shortcut_returns_if_the_host_drops_out_during_preview(cx: &mut TestAppContext) {
    let destination = TemplateDestination::Github("acme/bar".into());
    let (mut helm, cx, mut host, resume) = begin_suspended_quick_launch(cx, Some(destination));
    helm.reply(resume.id, 200, None);
    settle(cx);
    connect_checkout_host(&mut helm, cx, &mut host);
    let preview = hold_woken_preview(&mut helm, cx, &host, "");
    let late = woken_checkout_reply(&host, "bar-1");
    push_waking_host(
        &mut helm,
        cx,
        &mut host,
        HostStateView::Unreachable {
            cause: "Connection lost".into(),
            last_error: "The test disconnected the host".into(),
        },
    );
    assert_eq!(
        refusal(cx).as_deref(),
        Some("Not launched. The host became unavailable before the session could launch")
    );
    assert!(label(cx, "launcher-launch").is_some());
    assert!(label(cx, "launch-wake").is_none());
    preview.reply(&mut helm, 200, late);
    settle(cx);
    assert!(creates(&mut helm, cx).is_empty());
}

/// A quick launch being prepared holds the launch slot, and R-2TKVM keeps the launcher busy then as during a launch:
/// New must not open over it, another shortcut or the sequence prefix must not start a second one (the old app refused
/// the prefix while a launch was pending, too), and a result the user moved on from must not open over what they went
/// on to (R-V4P1S). Replace with is refused the same way: the GPUI page is not blocked during the
/// preparation (the parity file's deviation "Hidden quick-launch preparation does not block the page"), so its entry
/// must refuse rather than put Replace with's draft in the launcher the preparation holds. Specified: with session `a`
/// listed, `partial` marked and the chord pressed, before the catalog read answers, New and Replace with of `a` refuse
/// to open, a second chord opens nothing, and the prefix captures the refused sequence. The read's answer opens
/// nothing, sends no create, and the notice asks for more choices and offers the launcher. One catalog read was sent in all:
/// a preparation draws nothing, and a second one would end like the first, so its read is the only sign of it.
#[gpui::test]
fn presses_during_a_preparation_wait_and_its_result_respects_the_moved_on_rule(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = window(cx, Some("partial"));
    push(&mut helm, cx, listing(&["a"], &[session("a")]));
    chord(cx);
    assert!(!any_open(cx), "the premise: the preparation draws nothing");
    assert!(
        !cx.update(launcher::entry::open_new),
        "New waits for the preparation"
    );
    assert!(
        !cx.update(|window, cx| launcher::entry::open_replace_with("a", window, cx)),
        "Replace with waits for the preparation"
    );
    chord(cx);
    assert!(!any_open(cx), "a second chord opened nothing");
    keys(cx, SEQUENCE_PREFIX_CHORD);
    assert!(
        cx.update(|_, cx| super::armed::is_armed(cx)),
        "even a hidden preparation must keep typing out of the session"
    );
    keys(cx, "x enter");
    assert!(!any_open(cx), "Enter did not try to resolve x");
    let catalog_reads = std::cell::Cell::new(0);
    let sent = answer_except(&mut helm, cx, |command| {
        if command.path.ends_with("launch-catalog") {
            catalog_reads.set(catalog_reads.get() + 1);
        }
        command.path == "/api/sessions"
    });
    assert!(
        sent.is_empty(),
        "answering the catalog read sent no create: {sent:?}"
    );
    assert_eq!(
        catalog_reads.get(),
        1,
        "the second chord started no second preparation"
    );
    assert!(
        !any_open(cx),
        "nothing opened over what the user went on to"
    );
    assert!(
        cx.update(
            |_, cx| notices::waiting_launch(cx).map(|launch| launch.reason)
                == Some(notices::WaitingReason::MoreChoices)
        ),
        "the notice offers the launcher"
    );
    // An incomplete template's banner expires after six seconds. The notice still has to say why
    // the form waits when the next store push refreshes it.
    test_support::advance(cx, Duration::from_secs(7));
    push(&mut helm, cx, marked(Some("go")));
    assert_eq!(
        cx.update(|_, cx| notices::waiting_launch(cx).unwrap().reason),
        notices::WaitingReason::MoreChoices
    );
}

/// A shortcut can fail on either side of applying the template. Only a valid but incomplete
/// template calls for more choices. A rejected template and an offline host must each send the
/// user to the refusal on the waiting form.
#[gpui::test]
fn a_quick_launch_refusal_never_asks_for_more_choices(cx: &mut TestAppContext) {
    for mark in ["nowhere", "offline"] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window(&mut app, Some(mark));
        chord(cx);
        assert!(!any_open(cx), "still preparing {mark}");
        keys(cx, "x");
        assert!(creates(&mut helm, cx).is_empty());
        assert!(!any_open(cx));
        assert_eq!(
            cx.update(|_, cx| notices::waiting_launch(cx).unwrap().reason),
            notices::WaitingReason::Refused,
            "{mark}"
        );
        test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
        let shown = note(cx).or_else(|| refusal(cx)).expect("a reason");
        let reason = if mark == "offline" { "host" } else { mark };
        assert!(shown.contains(reason), "{shown}");
    }
}

/// A failed Resume also returns through quick-launch preparation. Nothing more the user could
/// choose in the template would make that Resume succeed.
#[gpui::test]
fn a_failed_wake_posts_a_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx, _, resume) = begin_suspended_quick_launch(cx, None);
    keys(cx, "x");
    helm.reply(resume.id, 409, Some(json!("resume refused")));
    settle(cx);
    assert!(!any_open(cx));
    assert_eq!(
        cx.update(|_, cx| notices::waiting_launch(cx).unwrap().reason),
        notices::WaitingReason::Refused
    );
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert!(refusal(cx).is_some());
}

/// R-K4BPH: "With no usable ⚡ mark and no dialog open, the chord opens Templates with an explanation". Specified: with
/// nothing marked, and again once ⚡ moves to a name no template has, the chord opens Templates with the ⚡ hint and
/// sends no create.
#[gpui::test]
fn a_missing_or_unusable_mark_opens_templates_with_its_hint(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    for mark in [None, Some("deleted")] {
        push(&mut helm, cx, marked(mark));
        assert!(!any_open(cx), "{mark:?}: the premise: nothing is open");
        chord(cx);
        assert!(
            creates(&mut helm, cx).is_empty(),
            "{mark:?}: nothing launched"
        );
        assert!(
            label(cx, "templates-hint")
                .unwrap()
                .starts_with("No template is marked ⚡ for quick launch. Mark a template with ⚡"),
            "{mark:?}: Templates with its hint"
        );
        keys(cx, "escape");
    }
}

/// R-RTA1T: while the helm reports templates unavailable, a press on the page is refused with "Couldn't prepare quick
/// launch:" on New; the old app opened New with "Couldn't prepare quick launch" when its template read failed. Saying
/// the mark is missing, or opening Templates, would be false while ⚡ is set. Specified: with `go` marked and the helm
/// reporting its templates unavailable ("busy"), the chord sends no create and opens New with "Not launched. Couldn't
/// prepare quick launch: busy".
#[gpui::test]
fn unavailable_templates_refuse_a_press_on_the_page(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("go"));
    let busy = Availability::Unavailable {
        error: "busy".into(),
    };
    push(&mut helm, cx, templates(busy));
    chord(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert_eq!(
        note(cx).as_deref(),
        Some("Not launched. Couldn't prepare quick launch: busy")
    );
}

/// A quick launch refused after the user moved on waits as a New form behind its notice, and once that notice is
/// dismissed nothing on screen says so. A press used to do nothing then, for no visible reason (R-G2CDR). It must not
/// start another launch or put its template on the draft the error is about either. Specified, with the notice up and
/// again after Dismiss: while `go`'s create is out, another chord sends and opens nothing; once it is refused, the
/// chord, now on `partial`, brings the form back from the Hosts panel with go's command and error, without partial's
/// folder, and sends nothing. A chord on a name the store does not have does the same rather than opening Templates.
#[gpui::test]
fn a_press_brings_back_a_waiting_new_form(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    for (dismissed, mark) in [(false, "partial"), (true, "partial"), (true, "deleted")] {
        push(&mut helm, cx, marked(Some("go")));
        chord(cx);
        let sent = creates(&mut helm, cx);
        assert_eq!(sent.len(), 1, "the premise: go launched");
        chord(cx);
        assert!(creates(&mut helm, cx).is_empty(), "a pending launch");
        assert!(!any_open(cx), "still takes the press without effect");
        helm.reply(sent[0].id, 409, Some(json!("host1 is not connected")));
        settle(cx);
        let posted = cx.update(|_, cx| {
            notices::waiting_launch(cx).map(|launch| launch.reason)
                == Some(notices::WaitingReason::Refused)
        });
        assert!(!any_open(cx) && posted, "the premise: the refusal waits");
        if dismissed {
            test_support::click(cx, "notice-dismiss-LaunchNotStarted");
        }

        push(&mut helm, cx, marked(Some(mark)));
        show_hosts_panel(cx);
        chord(cx);
        assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
        launcher::entry_tests::assert_new_form_is_back(cx);
        assert!(!partial_applied(cx), "no template applied");
        assert!(!hosts_panel(cx), "the panel went");
        keys(cx, "escape");
    }
}

/// R-SNQ66: "visible dialogs other than the launcher keep the keyboard", for the ⚡ chord and the number keys alike
/// (R-DBRVK: "other visible modals keep the keyboard"). A chord that launched or applied from under another dialog
/// would act behind the user's back. Specified: with ⚡ and number key 1 on `go` and Templates open, the chord and the
/// number key send nothing and leave the window as it was.
#[gpui::test]
fn the_chord_and_number_keys_do_nothing_under_another_dialog(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("go"));
    push(&mut helm, cx, bound(Some("go"), &[("1", "go")]));
    cx.update(|window, cx| {
        let mark = focus::Mark::take(cx);
        let hint = super::Hint::from(Binding {
            reference: sequence::Reference::Key("9".into()),
            alone: true,
        });
        super::open_with_hint(hint, &mark, window, cx)
    })
    .expect("Templates opened");
    settle(cx);
    let before = text(cx);
    chord(cx);
    number_key(cx, 1);
    assert!(creates(&mut helm, cx).is_empty(), "nothing launched");
    assert_eq!(text(cx), before, "nothing changed");
}

/// A sequence launches without taking focus from the terminal. The next Enter reaches that terminal and makes
/// the pending launch leave it selected when the reply arrives (R-ATB8Q). The Enter that launched, still held, is not
/// that next one: its repeats must neither reach the agent the user launched from nor count as moving on (R-22S0V).
#[gpui::test]
fn a_sequences_enter_launches_unseen(cx: &mut TestAppContext) {
    let snapshot = vec![
        listing(&["a"], &[session("a")]),
        fixture_hosts(&[0, 1]),
        crate::session_list::tests::preferences(&["a"], Some("a")),
        templates(Availability::Available),
    ];
    let mut main = test_support::open_main(cx, snapshot);
    main.terminal_live();
    keys(main.cx, &format!("{SEQUENCE_PREFIX_CHORD} g o enter"));
    let [create]: [FakeCommand; 1] = creates(&mut main.helm, main.cx)
        .try_into()
        .expect("one create");
    assert!(unseen(main.cx) && !any_open(main.cx), "launched unseen");
    assert!(test_support::terminal_focused(main.cx));
    assert_eq!(main.program_input(), 0, "the sequence stayed in Farhelm");
    crate::focus_tests::held(main.cx, "enter");
    crate::focus_tests::held(main.cx, "enter");
    assert_eq!(main.program_input(), 0, "nor did the rest of that Enter");
    keys(main.cx, "enter");
    assert_eq!(main.program_input(), 1);
    launcher::launch_tests::created(&mut main.helm, main.cx, create.id, "b");
    let selected = main.cx.update(|_, cx| local_state::selected(cx));
    assert_eq!(selected.as_deref(), Some("a"));
    assert!(test_support::terminal_focused(main.cx) && !any_open(main.cx));
    let report = label(main.cx, "launch-started-report");
    assert_eq!(report.as_deref(), Some("Started “b”"));
}

/// A waiting agent may take Enter as permission. The prefix must protect the terminal even when the slot
/// is busy, and freeing it halfway through a valid name must not turn the refusal into another launch.
#[gpui::test]
fn a_busy_prefix_keeps_the_name_and_terminator_out_of_the_terminal(cx: &mut TestAppContext) {
    let snapshot = vec![
        listing(&["a"], &[session("a")]),
        fixture_hosts(&[0, 1]),
        crate::session_list::tests::preferences(&["a"], Some("a")),
        templates(Availability::Available),
    ];
    let mut main = test_support::open_main(cx, snapshot);
    main.terminal_live();
    keys(main.cx, &format!("{SEQUENCE_PREFIX_CHORD} g o enter"));
    let [create]: [FakeCommand; 1] = creates(&mut main.helm, main.cx)
        .try_into()
        .expect("one create");
    assert!(test_support::terminal_focused(main.cx));

    keys(main.cx, &format!("{SEQUENCE_PREFIX_CHORD} g left o escape"));
    crate::focus_tests::held(main.cx, "escape");
    assert_eq!(main.program_input(), 0);
    assert!(label(main.cx, "sequence-pill").is_none());
    keys(main.cx, "x");
    assert_eq!(main.program_input(), 1, "Escape restored normal typing");

    keys(main.cx, &format!("{SEQUENCE_PREFIX_CHORD} g"));
    launcher::launch_tests::created(&mut main.helm, main.cx, create.id, "b");
    assert!(main.cx.update(|_, cx| launcher::entry::new_available(cx)));
    assert!(
        label(main.cx, "sequence-pill")
            .is_some_and(|text| text.contains("Launch sequence unavailable"))
    );
    keys(main.cx, "o enter");
    crate::focus_tests::held(main.cx, "enter");
    assert_eq!(main.program_input(), 0, "no name, Enter or repeat escaped");
    assert!(label(main.cx, "sequence-pill").is_none());
    assert!(creates(&mut main.helm, main.cx).is_empty());
    assert!(test_support::terminal_focused(main.cx) && !any_open(main.cx));
}

/// A host change takes precedence over a waiting New form. Restoring the form now could deliver the
/// rest of the shortcut to it, so the refusal must take Enter and leave the draft behind its notice.
#[gpui::test]
fn a_busy_prefix_leaves_a_waiting_form_alone(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("go"));
    launcher::entry_tests::a_new_form_waits(&mut helm, cx);
    launcher::launch_tests::start_host_change(cx, launcher::launch_tests::HostChange::Probe);
    keys(cx, SEQUENCE_PREFIX_CHORD);
    assert!(label(cx, "sequence-pill").is_some_and(|text| text.contains("host change")));
    keys(cx, "g o enter");
    assert!(!any_open(cx));
    assert!(cx.update(|_, cx| notices::waiting_launch(cx).is_some()));
    assert!(label(cx, "sequence-pill").is_none());
}

/// Why this matters: the session a sequence launches opens with an offer to name it. The Enter that ended the sequence
/// may still be down then, and its repeat used to accept the generated name, so the user saw a flash at most and lost
/// the offer (R-22S0V, R-GSGD4). Two guards stop it now: the sequence's own, and the general one against a key first
/// pressed elsewhere (R-TJPYT), since the editor takes focus. This pins the outcome; `armed_tests` pins the first alone.
///
/// Specified: a sequence's Enter launches `go`, and the created session opens with focus in the naming editor. The
/// Enter's repeats leave the editor open, and a fresh Enter closes it.
#[gpui::test]
fn a_sequences_held_enter_leaves_the_naming_editor_open(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} g o enter"));
    let [create]: [FakeCommand; 1] = creates(&mut helm, cx).try_into().expect("one create");
    launcher::launch_tests::created(&mut helm, cx, create.id, "b");
    assert!(
        test_support::focus_in(cx, "rename-title"),
        "the premise: the naming editor opened with focus in its field"
    );
    crate::focus_tests::held(cx, "enter");
    crate::focus_tests::held(cx, "enter");
    assert!(any_open(cx), "the held Enter left the editor open");
    keys(cx, "enter");
    assert!(!any_open(cx), "a fresh Enter accepts the name");
}

/// Outside the launcher, an incomplete sequence opens New "with a prominent banner saying 'This sequence doesn't make a
/// complete setup. Complete it above.'", which "follows the number-key banner's expiry", and a refused one "opens New
/// with that error" (R-KANNM, R-G97KT); neither may launch. Specified: the prefix, `partial` and Enter opens New with
/// the template's folder and the sequence banner, which is gone six seconds later, New still open; once that New is
/// closed, `zzz` and Enter opens New with "Not launched." and "No template matches"; neither sends a create.
#[gpui::test]
fn a_sequence_that_cannot_launch_opens_new(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} p a r t i a l enter"));
    assert!(
        creates(&mut helm, cx).is_empty(),
        "partial: nothing launched"
    );
    assert!(
        partial_applied(cx),
        "partial: New with the template applied"
    );
    assert_eq!(
        banner(cx).as_deref(),
        Some("This sequence is missing required fields. Fill them in above to launch.")
    );
    test_support::advance(cx, BANNER_SHOWS_FOR);
    assert_eq!(banner(cx), None, "the banner went on its own");
    assert!(partial_applied(cx), "and New stayed");
    keys(cx, "escape");
    assert!(!any_open(cx), "the premise: New closed");

    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} z z z enter"));
    assert!(creates(&mut helm, cx).is_empty(), "zzz: nothing launched");
    let shown = note(cx).expect("zzz: New opened with a refusal");
    assert!(
        shown.starts_with("Not launched. No template matches"),
        "{shown:?}"
    );
}

/// Give the sequence a choice of second agent. Codex owns gpt-x. OpenCode
/// loses both that model and Guarded, Claude only the model.
fn sequence_choices(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    push(
        helm,
        cx,
        templates_with_all(vec![
            template(
                "fresh",
                TemplateFields {
                    model: Some(Some("gpt-x".into())),
                    permissions: Some(Some(LaunchPermission::Guarded)),
                    name: Some("review".into()),
                    ..fresh_codex()
                },
            ),
            template(
                "repo",
                TemplateFields {
                    destination: Some(TemplateDestination::Github("acme/bar".into())),
                    ..TemplateFields::default()
                },
            ),
            template(
                "oc",
                TemplateFields {
                    agent: Some(LaunchHarness::OpenCode),
                    ..TemplateFields::default()
                },
            ),
            template(
                "claude",
                TemplateFields {
                    agent: Some(LaunchHarness::Claude),
                    ..TemplateFields::default()
                },
            ),
            template(
                "cmd",
                TemplateFields {
                    kind: Some(LauncherKind::Command),
                    ..TemplateFields::default()
                },
            ),
        ]),
    );
    assert!(!any_open(cx), "the sequence starts outside New");
}

/// The red banner already explains the permission change. The model loss needs
/// its own line, and this complete launch needs neither a refusal nor a hint.
fn assert_sequence_warning(cx: &mut VisualTestContext) {
    assert_eq!(
        launcher::escalation_tests::banner(cx).as_deref(),
        Some("Permissions changed: Guarded → YOLO - OpenCode doesn't support Guarded.")
    );
    assert_eq!(
        label(cx, "launcher-choice-notice").as_deref(),
        Some("Cleared model because a later template changed the setup.")
    );
    assert_eq!((note(cx), refusal(cx), banner(cx)), (None, None, None));
    assert!(cx.update(|_, cx| notices::posted(cx).is_empty()));
}

/// A complete sequence that dropped Guarded must show New before the first create.
/// Neither repeating the sequence's Enter nor dismissing the warning gives permission
/// to launch. Even Launch leaves the host's separate YOLO question unanswered.
#[gpui::test]
fn an_escalating_sequence_waits_for_a_fresh_launch(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    sequence_choices(&mut helm, cx);
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} f r e s h space o c enter"),
    );
    assert!(creates(&mut helm, cx).is_empty());
    assert_sequence_warning(cx);
    let draft = launcher::view_tests::shown_draft(cx);
    assert_eq!(draft.agent.harness, Some(LaunchHarness::OpenCode));
    assert_eq!(draft.name.value(), "review");
    assert!(launcher::view_tests::shown_search_focus_and_text(cx).0);
    crate::focus_tests::held(cx, "enter");
    assert!(creates(&mut helm, cx).is_empty());
    test_support::click(cx, "launcher-escalation-dismiss");
    assert!(creates(&mut helm, cx).is_empty());
    assert_eq!(launcher::escalation_tests::banner(cx), None);
    assert_eq!(launcher::view_tests::shown_draft(cx), draft);

    test_support::click(cx, "launcher-launch");
    let [create]: [FakeCommand; 1] = creates(&mut helm, cx).try_into().expect("one fresh launch");
    assert!(!unseen(cx));
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["launch"]["harness"], "open_code");
    assert_eq!(body["launch"]["permissions"], "yolo");
    assert_ne!(body["confirm_yolo"], true);
    refuse_for_yolo(&mut helm, cx, create.id);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(label(cx, "yolo-reason").is_some());
    assert!(creates(&mut helm, cx).is_empty());
}

/// Undo must go all the way back past Codex. A fresh ordinary New here would
/// inherit the remote session's folder and a previous launch's YOLO choice.
/// Replaying the same sequence inside New compares against that restored
/// draft. There was no agent or explicit permission on it to warn about.
#[gpui::test]
fn undo_restores_the_intrinsic_draft_before_the_sequence(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, fixture_hosts(&[0, 8]));
    remember_codex(&mut helm, cx, "yolo", "last-wrapper");
    open_listed(&mut helm, cx, "remote", (9, "identity9", "/srv/remote"));
    sequence_choices(&mut helm, cx);
    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} 1 space o c enter"));
    let (sent, reads) = creates_and_history_reads(&mut helm, cx);
    assert!(sent.is_empty());
    assert!(reads > 0, "the revealed form refreshed recent setups");
    assert_sequence_warning(cx);
    let draft = launcher::view_tests::shown_draft(cx);
    assert_eq!(draft.host, Some(1));
    assert_eq!(draft.folder.value(), "~");
    assert!(draft.agent.wrapper.is_empty());
    assert_eq!(draft.name.value(), "review");
    test_support::click(cx, "launcher-escalation-undo");
    assert!(creates(&mut helm, cx).is_empty());
    assert_eq!(
        launcher::view_tests::shown_draft(cx),
        launcher::draft::LaunchDraft::new(Some(1), "~".into(), None)
    );
    assert_eq!(launcher::escalation_tests::banner(cx), None);
    assert_eq!(label(cx, "launcher-choice-notice"), None);

    assert!(launcher::view_tests::shown_search_focus_and_text(cx).0);
    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} 1 space o c enter"));
    assert!(creates(&mut helm, cx).is_empty());
    assert_eq!(
        launcher::view_tests::shown_draft(cx).agent.harness,
        Some(LaunchHarness::OpenCode)
    );
    assert_eq!(launcher::escalation_tests::banner(cx), None);
    assert_eq!(label(cx, "launcher-choice-notice"), None);
    assert!(cx.update(|_, cx| notices::posted(cx).is_empty()));
}

/// The eight seconds to undo start when the user can see New. An unrelated
/// keystroke during preparation must leave the form behind a review notice.
#[gpui::test]
fn a_parked_sequence_warns_when_revealed(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    sequence_choices(&mut helm, cx);
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} f r e s h space o c enter"),
    );
    let held = held_catalog(&mut helm, cx);
    keys(cx, "x");
    answer_from_catalog(&mut helm, held, 1);
    assert!(creates(&mut helm, cx).is_empty());
    assert!(!any_open(cx));
    assert_eq!(
        cx.update(|_, cx| notices::waiting_launch(cx).unwrap().reason),
        notices::WaitingReason::Review
    );
    test_support::advance(cx, Duration::from_secs(9));
    assert!(text(cx).contains("Review permissions"));
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert!(creates(&mut helm, cx).is_empty());
    assert_sequence_warning(cx);
    test_support::advance(cx, Duration::from_secs(7));
    assert_sequence_warning(cx);
}

/// A second Enter can reach New before the user sees the warning. Supply
/// an explicit folder so the default folder's presentation guard cannot
/// mask a missing launch guard. Only the press after presentation may send.
#[gpui::test]
fn a_sequence_requires_a_presented_warning(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    sequence_choices(&mut helm, cx);
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} p a r t i a l space f r e s h space o c enter"),
    );
    let held = held_catalog(&mut helm, cx);
    keys(cx, "x");
    answer_from_catalog(&mut helm, held, 1);
    assert!(creates(&mut helm, cx).is_empty());
    assert!(cx.update(|window, cx| launcher::launch::open_behind(
        notices::LaunchNotice::NotStarted,
        notices::waiting_launch(cx).expect("waiting New").form,
        window,
        cx
    )));
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert!(creates(&mut helm, cx).is_empty());
    assert_sequence_warning(cx);
    keys(cx, "enter");
    assert_eq!(creates(&mut helm, cx).len(), 1);
}

/// A checkout preview may never answer. Report the dropped choice while
/// it is outstanding, without waiting for a create or claiming success.
#[gpui::test]
fn a_sequence_reports_loss_while_waiting_for_preview(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    sequence_choices(&mut helm, cx);
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} f r e s h space c l a u d e space r e p o enter"),
    );
    let (titles, sent) = run_checkout_traffic(
        &mut helm,
        cx,
        20,
        |_, _| None,
        |_, _, titles, _| !titles.is_empty(),
    );
    assert_eq!(titles, ["review"]);
    assert!(sent.is_empty() && !any_open(cx));
    let posted = cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [notices::Notice::TemplateChoices(words)] if words.contains("Cleared model"))
    );
}

/// When a complete sequence cannot start, the refusal and the loss
/// belong on the returned form. No window notice should repeat it.
#[gpui::test]
fn a_sequence_refused_at_launch_keeps_the_loss_on_command(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    sequence_choices(&mut helm, cx);
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} f r e s h space c l a u d e space o f f l i n e enter"),
    );
    assert!(creates(&mut helm, cx).is_empty());
    assert!(refusal(cx).unwrap().contains("connected host"));
    assert!(
        label(cx, "launcher-choice-notice")
            .unwrap()
            .contains("Cleared model")
    );
    assert!(cx.update(|_, cx| notices::posted(cx).is_empty()));
}

/// Losing just the model must leave quick launch and naming intact. The window
/// announces the loss before a reply and doesn't report it again on success.
#[gpui::test]
fn an_unseen_sequence_reports_the_lost_model(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    sequence_choices(&mut helm, cx);
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} f r e s h space c l a u d e enter"),
    );
    let [create]: [FakeCommand; 1] = creates(&mut helm, cx).try_into().expect("one create");
    assert!(unseen(cx) && !any_open(cx));
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["launch"]["harness"], "claude");
    assert!(body["launch"]["model"].is_null());
    let posted = cx.update(|_, cx| notices::posted_with_sequence(cx));
    let [(sequence, _)] = posted.as_slice() else {
        panic!("expected one notice, got {posted:?}")
    };
    assert_eq!(
        test_support::announced(cx, &format!("notice-words-{sequence}")),
        Some((
            "Launch sequence — Cleared model because a later template changed the setup.".into(),
            gpui::accesskit::Live::Polite
        ))
    );
    launcher::launch_tests::created(&mut helm, cx, create.id, "b");
    assert!(test_support::focus_in(cx, "rename-title"));
    let after = cx.update(|_, cx| notices::posted_with_sequence(cx));
    assert!(
        matches!(after.as_slice(), [(id, _)] if id == sequence),
        "{after:?}"
    );
}

/// An incomplete Command has to explain the loss where it opens. The
/// hidden Agent tab's YOLO mode cannot turn it into an escalating launch.
#[gpui::test]
fn a_sequence_ending_on_command_shows_lost_choices(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    sequence_choices(&mut helm, cx);
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} f r e s h space o c space c m d enter"),
    );
    assert!(creates(&mut helm, cx).is_empty());
    let draft = launcher::view_tests::shown_draft(cx);
    assert_eq!(draft.tab, launcher::draft::Tab::Command);
    assert!(banner(cx).is_some());
    assert_eq!(launcher::escalation_tests::banner(cx), None);
    let loss = label(cx, "launcher-choice-notice").expect("loss visible on Command");
    assert!(loss.starts_with("Agent tab — Cleared model"), "{loss}");
    assert!(cx.update(|_, cx| notices::posted(cx).is_empty()));
}

/// The last template's bad host refuses the whole sequence. Neither the
/// earlier name nor warnings about choices that never applied may survive.
#[gpui::test]
fn a_refused_sequence_leaves_no_changes_or_warnings(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    sequence_choices(&mut helm, cx);
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} f r e s h space o c space n o w h e r e enter"),
    );
    assert!(creates(&mut helm, cx).is_empty());
    let reason = note(cx).expect("refusal visible");
    assert!(
        reason.contains("nowhere") && reason.contains("host"),
        "{reason}"
    );
    assert_eq!(
        launcher::view_tests::shown_draft(cx),
        launcher::draft::LaunchDraft::new(Some(1), "~".into(), None)
    );
    assert_eq!(launcher::escalation_tests::banner(cx), None);
    assert_eq!(label(cx, "launcher-choice-notice"), None);
    assert!(cx.update(|_, cx| notices::posted(cx).is_empty()));
}

/// Whether the sidebar shows its Hosts panel in place of the session list.
fn hosts_panel(cx: &mut VisualTestContext) -> bool {
    node(&frame(cx), "hosts-panel").is_some()
}

/// Show the sidebar's Hosts panel, as its rail button does.
fn show_hosts_panel(cx: &mut VisualTestContext) {
    test_support::click(cx, "hosts-panel-toggle");
    assert!(hosts_panel(cx), "the premise: the Hosts panel shows");
}

/// R-84SW3: "All or a host avatar returns to Sessions, as does an accepted quick-switcher pick or New handoff". In the
/// old app every quick launch from the page went through the list's New, which hid the panel, so a session the user
/// started from the panel showed up in the list. The dispatcher hides it where a page quick launch starts preparing and
/// where a refusal opens New; the ⚡ chord's launch and Templates with a hint are pinned through the switcher's Quick
/// launch row (`session_list::quick_switcher::tests`). Specified, each from the Hosts panel: number key 2 on `partial`
/// opens New and the panel goes; a sequence of `zzz` opens New with its refusal and the panel goes.
#[gpui::test]
fn a_quick_launch_from_the_page_leaves_the_hosts_panel(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(None, &[("2", "partial")]));
    show_hosts_panel(cx);
    number_key(cx, 2);
    assert!(
        creates(&mut helm, cx).is_empty(),
        "the premise: nothing launched"
    );
    assert!(partial_applied(cx), "the premise: New with partial");
    assert!(!hosts_panel(cx), "number key: the panel went");
    keys(cx, "escape");

    show_hosts_panel(cx);
    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} z z z enter"));
    assert!(
        creates(&mut helm, cx).is_empty(),
        "the premise: nothing launched"
    );
    assert!(
        note(cx).is_some(),
        "the premise: New with the sequence's refusal"
    );
    assert!(!hosts_panel(cx), "sequence: the panel went");
}

// ---- The open launcher ----

/// R-Y78T9: "With only the launcher open, the chord applies the template to its draft and leaves Launch to the user;
/// presses apply in order", and "A refusal applies nothing from that press's templates and does not discard a later press".
/// Launching from an open launcher would discard what the user was preparing. Specified: with New open, the chord with
/// `partial` marked puts its folder in the draft and sends nothing; with ⚡ moved to `nowhere`, the next press shows its
/// refusal, leaves the folder and applies none of its own fields; with ⚡ on `go`, the next applies the command
/// (the Command tab showing `true`), takes the refusal away, and still sends no create, the launcher staying open.
#[gpui::test]
fn presses_apply_to_the_open_launcher_in_order(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    open_new(&mut helm, cx);
    chord(cx);
    assert!(partial_applied(cx), "partial applied");
    assert_eq!((banner(cx), note(cx)), (None, None), "and said nothing");

    push(&mut helm, cx, marked(Some("nowhere")));
    chord(cx);
    let shown = note(cx).expect("nowhere refused");
    assert!(
        shown.contains("nowhere") && !shown.starts_with("Not launched."),
        "{shown:?}"
    );
    assert!(
        partial_applied(cx),
        "the refused press left partial's folder"
    );
    assert_nothing_of_nowhere_applied(cx);

    push(&mut helm, cx, marked(Some("go")));
    chord(cx);
    assert_eq!(note(cx), None, "the applied press took the refusal away");
    assert!(text(cx).contains("true"), "go's command applied");
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(any_open(cx), "Launch is left to the user");
}

/// Text typed in the model field is an older choice than the template picked after it, whatever becomes of the
/// template, so the press settles it first; the press leaves focus alone (R-ESBSE), so nothing else would (R-Y78T9).
/// Specified, with New open on Codex and `my-model` typed in the focused model field: with `nowhere` marked the chord
/// chooses `my-model`, shows the template's refusal and leaves focus in the field; with `model-only` marked instead,
/// the template's own `gpt-x` is what stays chosen.
#[gpui::test]
fn a_template_press_first_settles_a_typed_model(cx: &mut TestAppContext) {
    for (template, chosen) in [("nowhere", "my-model"), ("model-only", "gpt-x")] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window(&mut app, Some(template));
        open_new(&mut helm, cx);
        test_support::click(cx, "launcher-harness-Codex");
        launcher::view_tests::click_in_body(cx, "launcher-model");
        cx.simulate_input("my-model");
        settle(cx);
        chord(cx);
        assert_eq!(
            launcher::view_tests::draft(cx).agent.model.as_deref(),
            Some(chosen),
            "{template}"
        );
        assert_eq!(
            note(cx).is_some_and(|shown| shown.contains("nowhere")),
            template == "nowhere",
            "only nowhere is refused: {:?}",
            note(cx)
        );
        assert!(
            launcher::view_tests::focused(cx, launcher::view_tests::Field::Model),
            "{template}: focus stays in the field"
        );
        assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    }
}

/// A template picked by shortcut can set the model while the user sits in the emptied field, which has to show it: the
/// field said "Agent default" only as its placeholder, and Launch would otherwise use a model the user cannot see.
/// Specified, with New open on Codex and the field's list closed by Escape: the chord with `model-only` shows `gpt-x`,
/// and a click that empties the field for typing leaves `gpt-x` painted there, not "Agent default".
#[gpui::test]
fn a_templates_model_shows_in_the_emptied_field(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("model-only"));
    open_new(&mut helm, cx);
    test_support::click(cx, "launcher-harness-Codex");
    launcher::view_tests::click_in_body(cx, "launcher-model");
    keys(cx, "escape");
    assert_eq!(launcher::view_tests::model_text(cx), "", "the premise");
    chord(cx);
    assert_eq!(launcher::view_tests::model_text(cx), "gpt-x");
    launcher::view_tests::click_in_body(cx, "launcher-model");
    assert_eq!(launcher::view_tests::model_text(cx), "");
    assert_eq!(launcher::view_tests::field_words(cx), ["gpt-x"]);
}

/// A shortcut leaves focus in the open Model field. Once it changes the model, the next keystroke must replace
/// the template's custom id or start in an empty field showing its catalog choice as a placeholder.
#[gpui::test]
fn a_template_replaces_a_kept_custom_id_in_the_open_list(cx: &mut TestAppContext) {
    use launcher::view_tests::{Field, click_in_body, draft, field_words, focused, model_text};

    for (id, editable) in [("gpt-x", ""), ("other-id", "other-id")] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window(&mut app, Some("replacement"));
        push(
            &mut helm,
            cx,
            templates_with(template(
                "replacement",
                TemplateFields {
                    model: Some(Some(id.into())),
                    ..Default::default()
                },
            )),
        );
        open_new(&mut helm, cx);
        test_support::click(cx, "launcher-harness-Codex");
        click_in_body(cx, "launcher-model");
        assert!(focused(cx, Field::Model));
        cx.simulate_input("mine");
        settle(cx);
        keys(cx, "enter");
        assert_eq!(draft(cx).agent.model.as_deref(), Some("mine"));
        click_in_body(cx, "launcher-model");
        assert!(cx.debug_bounds("launcher-model-list").is_some());
        assert_eq!(model_text(cx), "mine");
        chord(cx);
        assert!(focused(cx, Field::Model));
        assert!(cx.debug_bounds("launcher-model-list").is_some());
        assert_eq!(draft(cx).agent.model.as_deref(), Some(id));
        assert_eq!(field_words(cx), [id]);
        assert_eq!(model_text(cx), editable);
        cx.simulate_input("next");
        settle(cx);
        assert_eq!(model_text(cx), "next");
    }
}

/// Choosing a custom agent by template gives it the model text that had no agent to go to (R-VBXRE, R-BFTM7).
/// Specified, in New with `my-model` typed, refused for want of an
/// agent type: a template that only names a registered custom agent gives that agent `my-model`; one that also names a
/// model brings its own.
#[gpui::test]
fn a_templates_custom_agent_takes_a_typed_model(cx: &mut TestAppContext) {
    let acme = launcher::view_tests::acme_agent();
    for (model, chosen) in [(None, "my-model"), (Some("own-model"), "own-model")] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window(&mut app, Some("acme"));
        push(
            &mut helm,
            cx,
            CollectionState {
                collection: Collection::CustomAgents,
                meta: meta(&[&acme.id]),
                entries: vec![KeyedEntry {
                    key: acme.id.clone(),
                    value: json!(acme),
                }],
            },
        );
        push(
            &mut helm,
            cx,
            templates_with(template(
                "acme",
                TemplateFields {
                    agent: Some(LaunchHarness::Custom),
                    custom_agent: Some(Some(acme.id.clone())),
                    model: model.map(|model| Some(model.into())),
                    ..TemplateFields::default()
                },
            )),
        );
        open_new(&mut helm, cx);
        launcher::view_tests::click_in_body(cx, "launcher-model");
        cx.simulate_input("my-model");
        keys(cx, "tab");
        assert!(
            label(cx, "launcher-model-error").is_some(),
            "the premise: the text was refused"
        );
        chord(cx);
        assert_eq!(note(cx), None, "the premise: the template applied");
        let agent = launcher::view_tests::draft(cx).agent;
        assert_eq!(agent.custom_agent.as_deref(), Some(acme.id.as_str()));
        assert_eq!(agent.model.as_deref(), Some(chosen));
    }
}

/// The template rules need the catalog, so a press that lands while the open launcher's catalog read is out must wait
/// for it rather than apply against nothing or be lost (the old app held shortcut batches while its catalog loaded).
/// Specified: with `partial` marked and New just opened, its catalog read unanswered, the chord changes nothing yet;
/// once the read answers, the folder is applied.
#[gpui::test]
fn a_press_waits_for_the_open_launchers_catalog(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    assert!(
        cx.update(launcher::entry::open_new),
        "the premise: New opened"
    );
    settle(cx);
    chord(cx);
    assert!(!partial_applied(cx), "nothing applied before the catalog");
    assert!(
        creates(&mut helm, cx).is_empty(),
        "answering the read sent no create"
    );
    assert!(
        partial_applied(cx),
        "the press applied once the catalog answered"
    );
}

/// R-Y78T9: in the launcher, "A missing mark or failed read shows its refusal where `tl:` does, without opening
/// Templates". Opening Templates over the launcher would bury the draft. Specified: with New open and nothing marked,
/// the chord shows "No template is marked ⚡ for quick launch" in the launcher and opens no Templates; with the
/// templates unavailable ("busy"), it shows "Couldn't load templates: busy".
#[gpui::test]
fn a_missing_mark_or_failed_read_refuses_in_the_launcher(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    open_new(&mut helm, cx);
    chord(cx);
    assert_eq!(
        note(cx).as_deref(),
        Some("No template is marked ⚡ for quick launch")
    );
    assert!(
        !text(cx).contains("Mark a template with ⚡"),
        "Templates did not open"
    );

    push(&mut helm, cx, marked(Some("go")));
    push(
        &mut helm,
        cx,
        templates(Availability::Unavailable {
            error: "busy".into(),
        }),
    );
    chord(cx);
    assert_eq!(note(cx).as_deref(), Some("Couldn't load templates: busy"));
}

/// A shortcut's refusal answers what the user did last, so it must show while the launcher has something else in its
/// alert (a press's reason, the helm's words, which can say a launch may still start), and must hide none of it; hidden,
/// the press would seem to do nothing, and hiding the alert could hide a warning. Specified: with New open and nothing
/// marked, Launch pressed on the incomplete draft shows its "Not launched." reason; the chord then shows "No template is
/// marked ⚡ for quick launch" as the note, above the reason, which still shows.
#[gpui::test]
fn a_shortcut_refusal_shows_over_a_press_reason(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    open_new(&mut helm, cx);
    test_support::click(cx, "launcher-launch");
    let reason = refusal(cx).expect("the press shows its reason");
    assert!(
        reason.starts_with("Not launched."),
        "the premise: {reason:?}"
    );
    chord(cx);
    assert_eq!(
        note(cx).as_deref(),
        Some("No template is marked ⚡ for quick launch")
    );
    assert_eq!(refusal(cx), Some(reason), "the press's reason still shows");
    let (top, under) = (
        test_support::bounds(cx, "launcher-note"),
        test_support::bounds(cx, "launcher-refusal"),
    );
    assert!(
        top.bottom() <= under.top(),
        "the note is above the alert: {top:?}, {under:?}"
    );
}

/// R-KP0KP and R-KQ634: inside the launcher Enter "applies to the draft without launching", each completed sequence is
/// one refusal unit and the pill says "apply" instead of "launch"; an unbound key shows a refusal there, and "the draft
/// does not change". With New open and focus moved to the host button, the prefix arms the "Apply sequence:" pill;
/// `partial` and Enter put its folder in the draft and send nothing; `zzz` and Enter show "No template matches"; the
/// unbound key 9 and Enter name the platform shortcut and open no Templates.
#[gpui::test]
fn a_sequence_in_the_launcher_applies_or_refuses_there(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    open_new(&mut helm, cx);
    // Focus starts in the search box; Tab walks on to the host button, after any destination choice drawn before it
    // (the Where row's and the Runs on switch's segments).
    for _ in 0..8 {
        if focused_id(cx).as_deref() == Some("launcher-host") {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-host"),
        "the premise: focus is on the host button, not a text field"
    );
    keys(cx, SEQUENCE_PREFIX_CHORD);
    assert!(text(cx).contains("Apply sequence:"), "the launcher's pill");
    keys(cx, "p a r t i a l enter");
    assert!(partial_applied(cx), "partial applied");
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");

    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} z z z enter"));
    let shown = note(cx).expect("zzz refused");
    assert!(shown.starts_with("No template matches"), "{shown:?}");

    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} 9 enter"));
    assert_eq!(
        note(cx),
        Some(format!(
            "No template is assigned to {}",
            super::number_key_name("9")
        ))
    );
    assert!(
        !text(cx).contains("Use the key button next to ⚡"),
        "Templates did not open"
    );
    assert!(partial_applied(cx), "the refusals changed nothing");
}

/// The pill disappears at Enter. Both destinations must still identify which shortcut broke the sequence,
/// and New must leave the draft untouched even though the first key would have changed the folder.
#[gpui::test]
fn a_three_item_sequence_names_the_unbound_middle_shortcut_on_the_page_and_in_new(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(None, &[("1", "partial"), ("2", "go")]));
    let cases = [
        ("9", "No template is assigned to key 9 in this sequence"),
        (
            QUICK_LAUNCH_CHORD,
            "This sequence uses ⚡, but no template is marked for quick launch",
        ),
    ];
    for (key, reason) in cases {
        assert!(!any_open(cx));
        keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} 1 {key} 2 enter"));
        let hint = label(cx, "templates-hint").unwrap();
        assert!(hint.starts_with(&format!("{reason}. ")), "{hint}");
        keys(cx, "escape");
    }
    open_new(&mut helm, cx);
    assert!(!partial_applied(cx));
    for (key, reason) in cases {
        keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} 1 {key} 2 enter"));
        assert_eq!(note(cx).as_deref(), Some(reason));
        assert_eq!(label(cx, "templates-hint"), None);
        assert!(!partial_applied(cx));
    }
    assert!(creates(&mut helm, cx).is_empty());
}

/// A refusal is about the press it answered, and a later press of Launch must say its own
/// reason rather than leave an older refusal standing (the refusal note is cleared on submit). Specified: with New open
/// and nothing marked, the chord shows "No template is marked ⚡ for quick launch" as the note; Launch pressed on the
/// incomplete draft then shows its own "Not launched." reason in the alert, and the note is gone.
#[gpui::test]
fn a_press_after_a_shortcut_refusal_shows_its_own_reason(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    open_new(&mut helm, cx);
    chord(cx);
    assert_eq!(
        note(cx).as_deref(),
        Some("No template is marked ⚡ for quick launch"),
        "the premise: the shortcut refused"
    );
    test_support::click(cx, "launcher-launch");
    let reason = refusal(cx).expect("the press shows its reason");
    assert!(reason.starts_with("Not launched."), "{reason:?}");
    assert_eq!(note(cx), None, "the press took the note away");
}

/// R-KD04V: drafts do not survive a reset, and a hidden quick-launch preparation
/// starts over too. A preparation that outlived the reset would keep New refused, or open a launcher over the new
/// session. Specified: with `partial` marked, the chord starts a preparation; the channel breaks before the catalog read
/// answers and a new UI session connects; nothing opens, and New opens again.
#[gpui::test]
fn a_reset_drops_a_preparation(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    chord(cx);
    assert!(
        !cx.update(launcher::entry::open_new),
        "the premise: the preparation holds New"
    );
    helm.break_channel();
    helm.connect(vec![
        listing(&[], &[]),
        fixture_hosts(&[0, 1]),
        marked(Some("partial")),
        templates(Availability::Available),
    ]);
    settle(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(!any_open(cx), "nothing of the preparation came back");
    assert!(cx.update(launcher::entry::open_new), "New opens again");
}

/// What Launch says while a template waits for the model list.
const WAIT_TO_LAUNCH: &str = "Not launched. Wait for the model list to load before launching";

/// New open on a complete Command draft (`true` in `~`), its catalog read unanswered: Launch would send it as it is.
fn open_complete_draft(cx: &mut VisualTestContext) {
    let mut draft = launcher::draft::LaunchDraft::new(Some(1), "~".into(), None);
    draft.choose_tab(launcher::draft::Tab::Command);
    draft.edit_command("true".into());
    draft.choose_command_yolo(false);
    cx.update(|window, cx| {
        let mark = focus::Mark::take(cx);
        launcher::view::open(draft, &mark, window, cx)
    })
    .expect("the premise: New opened");
    settle(cx);
}

/// The commands the window sent since the last call, with the catalog read taken out and left unanswered: its id, for
/// [`answer_catalog_read`]. The fake answers in order, so nothing sent after the read can be answered before it.
fn held_catalog_read(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> (u64, Vec<FakeCommand>) {
    cx.run_until_parked();
    let (reads, others): (Vec<_>, Vec<_>) = helm
        .commands()
        .into_iter()
        .partition(|command| command.path.ends_with("launch-catalog"));
    let [read] = &reads[..] else {
        panic!("the premise: one catalog read is out, not {}", reads.len());
    };
    (read.id, others)
}

/// A launch the user presses for right after picking a template must carry it: the template may be what makes the
/// session Guarded. Launching without it, silently, was the defect (R-4VP47). Specified, on a complete New draft whose
/// catalog read is unanswered: with `partial` picked by the chord, Launch sends nothing and says to wait for the model
/// list; once the read answers, or fails, the template's folder is in the draft, the reason is gone, and Launch sends
/// one create in that folder.
#[gpui::test]
fn launch_waits_for_a_picked_template(cx: &mut TestAppContext) {
    for answers in [true, false] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window(&mut app, Some("partial"));
        open_complete_draft(cx);
        chord(cx);
        assert!(
            !partial_applied(cx),
            "the premise: the press waits for the catalog"
        );
        test_support::click(cx, "launcher-launch");
        assert!(any_open(cx), "the launcher stays");
        assert_eq!(refusal(cx).as_deref(), Some(WAIT_TO_LAUNCH));
        let (read, sent) = held_catalog_read(&mut helm, cx);
        assert!(
            sent.iter().all(|command| command.path != "/api/sessions"),
            "nothing was launched: {sent:?}"
        );
        if answers {
            helm.reply(read, 200, Some(catalog()));
        } else {
            helm.reply(read, 500, None);
        }
        for command in sent {
            helm.reply(command.id, 200, None);
        }
        settle(cx);
        assert!(partial_applied(cx), "the template applied");
        assert_eq!(refusal(cx), None, "the reason went with its cause");
        test_support::click(cx, "launcher-launch");
        let sent = creates(&mut helm, cx);
        let [create] = &sent[..] else {
            panic!("Launch sent one create, not {}", sent.len());
        };
        assert_eq!(
            create.body.clone().unwrap_or_default()["cwd"],
            json!("/srv/partial")
        );
    }
}

/// A shortcut changes nothing else on screen while its template waits, so the launcher has to redraw for the wait
/// itself, or it goes on showing an answer that no longer holds. Specified, in New without a command, with the reason
/// for that on show beside Launch, the catalog read out and the keyboard in use: the quick-launch chord alone changes
/// the reason to waiting for the model list, with no frame asked for by the test.
#[gpui::test]
fn picking_a_template_shows_the_wait_at_once(cx: &mut TestAppContext) {
    let (_helm, cx) = window(cx, Some("partial"));
    let mut draft = launcher::draft::LaunchDraft::new(Some(1), "~".into(), None);
    draft.choose_tab(launcher::draft::Tab::Command);
    cx.update(|window, cx| {
        let mark = focus::Mark::take(cx);
        launcher::view::open(draft, &mark, window, cx)
    })
    .expect("the premise: New opened");
    settle(cx);
    test_support::click(cx, "launcher-launch");
    // The first key after a click redraws the window by itself, which would hide the defect.
    keys(cx, "tab");
    let before = refusal(cx).expect("the premise: a draft without a command is refused");
    assert_ne!(before, WAIT_TO_LAUNCH);
    chord(cx);
    assert_eq!(
        test_support::last_label(cx, "launcher-refusal").as_deref(),
        Some(WAIT_TO_LAUNCH)
    );
}

/// The wait ends for a template that turns out not to apply, too, and Launch is the user's again (R-94924). Specified,
/// on a complete New draft: `nowhere` picked while the catalog read is out holds Launch back; once the read answers,
/// its own refusal shows and Launch sends the draft as it was.
#[gpui::test]
fn a_waiting_template_that_is_refused_frees_launch(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("nowhere"));
    open_complete_draft(cx);
    chord(cx);
    test_support::click(cx, "launcher-launch");
    assert_eq!(refusal(cx).as_deref(), Some(WAIT_TO_LAUNCH));
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(
        note(cx).is_some_and(|shown| shown.contains("nowhere")),
        "{:?}",
        note(cx)
    );
    assert_eq!(refusal(cx), None);
    test_support::click(cx, "launcher-launch");
    assert_eq!(creates(&mut helm, cx).len(), 1, "Launch works again");
}

/// A model typed before the pick is the older choice, and leaving the model field to press Launch must not cost the
/// user the template. Specified, in New on Codex with the catalog read out: `my-model` typed, `partial` picked, Launch
/// pressed and refused; the answer leaves `my-model` chosen and the template's folder in the draft.
#[gpui::test]
fn a_model_typed_before_a_waiting_pick_keeps_the_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    assert!(
        cx.update(launcher::entry::open_new),
        "the premise: New opened"
    );
    settle(cx);
    test_support::click(cx, "launcher-harness-Codex");
    launcher::view_tests::click_in_body(cx, "launcher-model");
    cx.simulate_input("my-model");
    settle(cx);
    chord(cx);
    test_support::click(cx, "launcher-launch");
    assert_eq!(refusal(cx).as_deref(), Some(WAIT_TO_LAUNCH));
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert_eq!(
        launcher::view_tests::draft(cx).agent.model.as_deref(),
        Some("my-model")
    );
    assert!(partial_applied(cx), "the template applied");
}

/// Launch without, the one-off answer to the Restart setup question, is a press of Launch, so it must not swallow the
/// reason when the launcher refuses it. Specified, in New with Grok chosen and its setup question open: `partial`
/// picked while the catalog read is out, Launch without sends no create and shows the reason beside Launch.
#[gpui::test]
fn launch_without_says_that_a_template_still_waits(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    assert!(
        cx.update(launcher::entry::open_new),
        "the premise: New opened"
    );
    settle(cx);
    // Only a read that failed leaves the setup question answerable before the catalog is there: the fake helm answers
    // in order. Retry then puts a new read out.
    let (read, others) = held_catalog_read(&mut helm, cx);
    helm.reply(read, 500, None);
    for command in others {
        helm.reply(command.id, 200, None);
    }
    settle(cx);
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    let setup = helm
        .commands()
        .into_iter()
        .find(|command| command.path == "/api/agent-hook-setup/grok")
        .expect("the premise: Grok's setup is read");
    helm.reply(setup.id, 200, Some(json!({"enabled": false})));
    settle(cx);
    assert_eq!(
        label(cx, "prompt-alternative-1").as_deref(),
        Some("Launch without"),
        "the premise: the question is open"
    );
    launcher::view_tests::click_in_body(cx, "launcher-catalog-retry");
    chord(cx);
    assert!(
        !partial_applied(cx),
        "the premise: the press waits for the catalog"
    );
    test_support::click(cx, "prompt-alternative-1");
    assert_eq!(refusal(cx).as_deref(), Some(WAIT_TO_LAUNCH));
    let (_, sent) = held_catalog_read(&mut helm, cx);
    assert!(sent.is_empty(), "nothing was launched: {sent:?}");
}

/// What the launcher says once an edit dropped a waiting template.
const DROPPED: &str = "Template not applied because you changed the setup.";

/// `draft` open with `history` read and the launcher's catalog read out. The fake answers in order, so nothing sent
/// after the first read could be answered while it waited: that one fails instead, and Retry sends the one left out.
fn open_with_the_catalog_out(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    draft: launcher::draft::LaunchDraft,
    history: &serde_json::Value,
) {
    cx.update(|window, cx| {
        let mark = focus::Mark::take(cx);
        launcher::view::open(draft, &mark, window, cx)
    })
    .expect("the premise: New opened");
    settle(cx);
    for command in helm.commands() {
        if command.path.ends_with("launch-catalog") {
            helm.reply(command.id, 500, None);
        } else if command.path.starts_with("/api/launch-history") {
            helm.reply(command.id, 200, Some(history.clone()));
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    settle(cx);
    launcher::view_tests::click_in_body(cx, "launcher-catalog-retry");
    settle(cx);
}

/// New on host1 in `/tmp`, on Codex.
fn codex_draft() -> launcher::draft::LaunchDraft {
    let mut draft = launcher::draft::LaunchDraft::new(Some(1), "/tmp".into(), None);
    draft.choose_harness(LaunchHarness::Codex, None, None);
    draft
}

/// The user's latest choice wins: a template applied over an edit made after it was picked could undo that edit, YOLO
/// over a deliberate Guarded included. What went must be said, and stay said while the user types on (R-4VP47).
///
/// Specified, in New with the catalog read out: `partial` picked, then two characters typed in the name field one at a
/// time. The line shows after each. Picking `partial` again takes it away, and typing once more brings it back. When
/// the read answers, the name is what was typed and the template's folder is not in the draft. The same pick then
/// applies and the line goes.
#[gpui::test]
fn an_edit_drops_a_waiting_template_and_says_so(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    open_complete_draft(cx);
    launcher::view_tests::click_in_body(cx, "launcher-name");
    chord(cx);
    assert_eq!(note(cx), None, "the premise: the template waits");
    for typed in ["m", "i"] {
        cx.simulate_input(typed);
        settle(cx);
        assert_eq!(note(cx).as_deref(), Some(DROPPED), "after {typed:?}");
        assert_eq!(refusal(cx), None);
    }
    chord(cx);
    assert_eq!(note(cx), None, "another pick is the news now");
    cx.simulate_input("ne");
    settle(cx);
    assert_eq!(note(cx).as_deref(), Some(DROPPED));

    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert_eq!(launcher::view_tests::draft(cx).name.value(), "mine");
    assert!(!partial_applied(cx), "nothing was applied");
    assert_eq!(note(cx).as_deref(), Some(DROPPED), "the line stays");
    chord(cx);
    assert!(partial_applied(cx), "a later pick applies");
    assert_eq!(note(cx), None);
}

/// Comparing drafts misses a second paste of the same character over its code. The later paste
/// must still drop the waiting template and keep its folder out of the draft when the catalog arrives.
#[gpui::test]
fn an_identical_paste_drops_a_waiting_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    open_complete_draft(cx);
    launcher::view_tests::click_in_body(cx, "launcher-name");
    assert!(launcher::view_tests::shown_name_focus_and_selection(cx).0);
    launcher::view_tests::paste(cx, "\u{200b}");
    assert_eq!(launcher::view_tests::draft(cx).name.value(), "\u{200b}");
    chord(cx);
    assert_eq!(note(cx), None);
    assert!(!partial_applied(cx));
    cx.update(|window, cx| {
        window.dispatch_action(crate::components::EditCommand::SelectAll.action(), cx)
    });
    settle(cx);
    assert_eq!(note(cx), None, "selection alone keeps the template");
    assert_eq!(
        launcher::view_tests::shown_name_focus_and_selection(cx),
        (true, true)
    );
    launcher::view_tests::paste(cx, "\u{200b}");
    assert_eq!(note(cx).as_deref(), Some(DROPPED));
    assert!(creates(&mut helm, cx).is_empty());
    let draft = launcher::view_tests::draft(cx);
    assert_eq!(draft.name.value(), "\u{200b}");
    assert_eq!(draft.folder.value(), "~");
}

/// Templates build on each other, so a second pick is no reason to drop the first (R-TZDNA). Specified, in New on Codex
/// with the catalog read out: `partial` and then `model-only` picked, and once the read answers the draft has the first
/// one's folder and the second one's model, with nothing said about a dropped template.
#[gpui::test]
fn templates_picked_one_after_the_other_both_apply(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(
        &mut helm,
        cx,
        bound(Some("partial"), &[("1", "model-only")]),
    );
    open_with_the_catalog_out(&mut helm, cx, codex_draft(), &json!({}));
    chord(cx);
    number_key(cx, 1);
    assert_eq!(launcher::view_tests::draft(cx).agent.model, None);
    assert!(creates(&mut helm, cx).is_empty());
    let draft = launcher::view_tests::draft(cx);
    assert_eq!(draft.folder.value(), "/srv/partial");
    assert_eq!(draft.agent.model.as_deref(), Some("gpt-x"));
    assert_eq!(note(cx), None);
}

/// Picking a template first applies the model text left in the field, which must not cost the user the templates they
/// picked before (R-4VP47). Specified, in New on Codex and `gpt-old` with the catalog read out: `opus`, which has to
/// wait for the list, typed in the model field; `partial` picked; Down, which highlights the default model; `nowhere`
/// picked. That changes the model to the default, nothing is said, and once the read answers `partial`'s folder is in
/// the draft beside `nowhere`'s own refusal. The draft must start with a model: with the default already chosen,
/// applying the highlighted row changes nothing and would not put the first template at risk.
#[gpui::test]
fn a_second_pick_that_settles_the_model_keeps_the_first(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(Some("partial"), &[("1", "nowhere")]));
    let mut draft = codex_draft();
    draft.agent.model = Some("gpt-old".into());
    open_with_the_catalog_out(&mut helm, cx, draft, &json!({}));
    launcher::view_tests::click_in_body(cx, "launcher-model");
    cx.simulate_input("opus");
    settle(cx);
    chord(cx);
    keys(cx, "down");
    number_key(cx, 1);
    assert_eq!(
        launcher::view_tests::draft(cx).agent.model,
        None,
        "the premise: the second pick applied the highlighted default"
    );
    assert_eq!(note(cx), None, "nothing was dropped");
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(
        note(cx).is_some_and(|shown| shown.contains("nowhere")),
        "the premise: the second pick was refused by itself"
    );
    assert!(partial_applied(cx), "the first pick was applied");
}

/// A choice button reports every press, one on the value already shown included. That changes nothing, so it must not
/// cost the user the template, nor say that they changed the setup (R-4VP47). Specified, in New on Codex with the
/// catalog read out and focus on the Codex chip: `partial` picked, and Enter there sends nothing, says to wait for the
/// model list, and leaves the template to apply once the read answers.
#[gpui::test]
fn enter_on_the_choice_already_made_keeps_a_waiting_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    open_with_the_catalog_out(&mut helm, cx, codex_draft(), &json!({}));
    launcher::view_tests::click_in_body(cx, "launcher-harness-Codex");
    keys(cx, "space");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-harness-Codex"));
    assert_eq!(
        launcher::view_tests::draft(cx).agent.harness,
        Some(LaunchHarness::Codex),
        "the premise: the key is for the choice already made"
    );
    chord(cx);
    keys(cx, "enter");
    assert_eq!(note(cx), None, "nothing was dropped");
    assert_eq!(refusal(cx).as_deref(), Some(WAIT_TO_LAUNCH));
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(partial_applied(cx), "the template applied");
}

/// Accepting a typed name again marks its text as loaded, so a literal code in it stays text until the next edit
/// (R-YQCPT). The name itself is the same, so that is no edit and must not cost the user the template (R-4VP47).
/// Specified, in New with the catalog read out: a name typed, `partial` picked, then `name:` with the same name taken
/// in search. Nothing is dropped, and the template applies once the read answers.
#[gpui::test]
fn taking_the_typed_name_again_keeps_a_waiting_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    open_with_the_catalog_out(&mut helm, cx, codex_draft(), &json!({}));
    launcher::view_tests::click_in_body(cx, "launcher-name");
    cx.simulate_input("same");
    settle(cx);
    chord(cx);
    assert_eq!(note(cx), None, "the premise: the template waits");
    let typed = launcher::view_tests::draft(cx);
    test_support::click(cx, "launcher-search-row");
    cx.simulate_input("name:same");
    settle(cx);
    keys(cx, "enter");
    let taken = launcher::view_tests::draft(cx);
    assert_eq!(taken.name.value(), "same");
    assert_ne!(
        taken.origins, typed.origins,
        "the premise: taking the name reloaded the field"
    );
    assert_eq!(note(cx), None, "nothing was dropped");
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(partial_applied(cx), "the template applied");
}

/// Farhelm changes the draft too while a template waits: New's folder is filled in when the host's launch history
/// answers. That is no edit of the user's, so it must not make their next press on a choice already made look like one
/// (R-4VP47). Specified, in New on Codex with its folder and the model list still being read and focus on the Codex
/// chip: `partial` picked, the history then fills the folder in, and Enter on the chip drops nothing, says to wait for
/// the model list, and leaves the template to apply once the list is read.
#[gpui::test]
fn a_folder_filled_in_during_the_wait_keeps_a_waiting_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    let mut draft = codex_draft();
    draft.folder_default = launcher::draft::FolderDefault::Pending;
    cx.update(|window, cx| {
        let mark = focus::Mark::take(cx);
        launcher::view::open(draft, &mark, window, cx)
    })
    .expect("the premise: New opened");
    settle(cx);
    // The fake answers in order, so the first read of the model list fails and Retry sends the one that stays out.
    let mut history = None;
    for command in helm.commands() {
        if command.path.ends_with("launch-catalog") {
            helm.reply(command.id, 500, None);
        } else if command.path.starts_with("/api/launch-history") {
            history = Some(command.id);
            break;
        } else {
            helm.reply(command.id, 200, None);
        }
    }
    let history = history.expect("the premise: New reads the host's history");
    settle(cx);
    launcher::view_tests::click_in_body(cx, "launcher-catalog-retry");
    launcher::view_tests::click_in_body(cx, "launcher-harness-Codex");
    keys(cx, "space");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-harness-Codex"));
    chord(cx);
    helm.reply(
        history,
        200,
        Some(json!({
            "launches": [{
                "host": 1, "github_repo": null, "canonical_cwd": "/srv/last-work", "cwd": "/srv/last-work",
                "selection": { "harness": "codex" }, "created_at": 1, "creation_seq": null,
            }],
            "folders": [],
            "checkout_config_revision": 1,
        })),
    );
    settle(cx);
    assert_eq!(
        launcher::view_tests::draft(cx).folder.value(),
        "/srv/last-work",
        "the premise: Farhelm filled the folder in after the pick"
    );
    keys(cx, "enter");
    assert_eq!(note(cx), None, "nothing was dropped");
    assert_eq!(refusal(cx).as_deref(), Some(WAIT_TO_LAUNCH));
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(partial_applied(cx), "the template applied");
}

/// Text in the model field changes the draft only once it is applied, so a template applied first would replace the
/// newer model (R-4VP47). Specified, in New on Codex with the catalog read out: `model-only` picked, then `my-model`
/// typed. The line shows at once, and when the read answers and the user leaves the field, `my-model` is chosen.
#[gpui::test]
fn typing_a_model_drops_a_waiting_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("model-only"));
    open_with_the_catalog_out(&mut helm, cx, codex_draft(), &json!({}));
    launcher::view_tests::click_in_body(cx, "launcher-model");
    chord(cx);
    cx.simulate_input("my-model");
    settle(cx);
    assert_eq!(note(cx).as_deref(), Some(DROPPED));
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    keys(cx, "tab");
    assert_eq!(
        launcher::view_tests::draft(cx).agent.model.as_deref(),
        Some("my-model")
    );
}

/// Press Enter on what holds focus, an edit that also launches, with a template waiting. Launching would hide the
/// launcher and with it the news that the template is gone (R-4VP47). So that Enter only edits. Neither does a second
/// one sent before the line's frame is on screen launch: GPUI may draw a frame just to dispatch a key, so drawn is not
/// shown (R-TS3VJ). The next press launches. After a recent setup the search box also holds that second Enter back by a
/// guard of its own, so only the choice button's test shows that the line does.
fn enter_edits_first_and_launches_once_the_line_was_shown(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
) -> FakeCommand {
    keys(cx, "enter");
    assert!(any_open(cx), "the launcher stays");
    assert_eq!(note(cx).as_deref(), Some(DROPPED));
    cx.simulate_keystrokes("enter");
    settle(cx);
    let (_, sent) = held_catalog_read(helm, cx);
    assert!(
        sent.iter().all(|command| command.path != "/api/sessions"),
        "nothing was launched: {sent:?}"
    );
    assert!(any_open(cx), "the launcher still stays");
    keys(cx, "enter");
    let sent = helm.commands();
    let [create] = &sent
        .iter()
        .filter(|command| command.path == "/api/sessions")
        .collect::<Vec<_>>()[..]
    else {
        panic!("the next press sent one create, not {sent:?}");
    };
    (*create).clone()
}

/// R-YPHS5's exception. Specified, in New on Codex with the catalog read out and focus on the Guarded button: `partial`
/// picked, and Enter chooses Guarded, says that the template was not applied and sends nothing
/// ([`enter_edits_first_and_launches_once_the_line_was_shown`]). The launch then sent is Guarded in the form's folder.
#[gpui::test]
fn enter_on_a_choice_that_drops_a_template_launches_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    open_with_the_catalog_out(&mut helm, cx, codex_draft(), &json!({}));
    launcher::view_tests::click_in_body(cx, "launcher-permissions-YOLO");
    keys(cx, "shift-tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-permissions-Guarded"),
        "the premise: the key is for Guarded"
    );
    chord(cx);
    let create = enter_edits_first_and_launches_once_the_line_was_shown(&mut helm, cx);
    let body = create.body.unwrap_or_default();
    assert_eq!(body["launch"]["permissions"], json!("guarded"), "{body}");
    assert_eq!(body["cwd"], json!("/tmp"));
}

/// R-Q6GC6's exception. Specified, in New with the catalog read out and the first recent setup highlighted in the empty
/// command field: `partial` picked, and Enter fills the form from the setup, says that the template was not applied and
/// sends nothing ([`enter_edits_first_and_launches_once_the_line_was_shown`]). The launch then sent is the setup's.
#[gpui::test]
fn enter_on_a_recent_setup_that_drops_a_template_launches_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    open_with_the_catalog_out(
        &mut helm,
        cx,
        codex_draft(),
        &launcher::recents_view_tests::two_setups(),
    );
    test_support::click(cx, "launcher-search-box");
    keys(cx, "down");
    assert_eq!(
        launcher::view_tests::recent_selected(cx, 0),
        Some(true),
        "the premise: the key is for the setup"
    );
    chord(cx);
    let create = enter_edits_first_and_launches_once_the_line_was_shown(&mut helm, cx);
    let body = create.body.unwrap_or_default();
    assert_eq!(body["launch"]["model"], json!("enter-model"), "{body}");
    assert_eq!(body["cwd"], json!("/tmp"));
}

/// `draft` open with `history` and the catalog read, so that a template applies the moment it is picked, and with the
/// last frame shown.
fn open_with_the_catalog_read(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    draft: launcher::draft::LaunchDraft,
    history: &serde_json::Value,
) {
    open_with_the_catalog_out(helm, cx, draft, history);
    assert!(creates(helm, cx).is_empty());
    test_support::show_next_frame(cx);
}

/// Apply the marked template and hand over `key` before the frame that shows the template is on screen. GPUI draws a
/// changed window before it dispatches a key, so the frame is drawn by then, which is not enough (R-TS3VJ).
fn key_before_the_template_shows(cx: &mut VisualTestContext, key: &str) {
    cx.update(crate::templates::quick_launch);
    cx.simulate_keystrokes(key);
    settle(cx);
}

/// A template applies when the model list answers, which can be just before a press the user aimed at the settings they
/// still saw. That press must not launch the template's, a YOLO one's least of all (R-TZDNA). Specified, in New and in
/// Clone, complete and with the catalog read: `model-only` applied and Launch clicked before any redraw sends nothing and
/// leaves the launcher open; the next click, on a frame that shows the template, sends one create with its model. The
/// template must leave the folder alone, since a changed default folder stops such a click by a guard of its own.
#[gpui::test]
fn a_click_on_the_form_before_a_template_launches_nothing(cx: &mut TestAppContext) {
    for mode in [
        launcher::draft::Mode::New,
        launcher::draft::Mode::Clone { source: "a".into() },
    ] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window(&mut app, Some("model-only"));
        let mut draft = codex_draft();
        draft.mode = mode;
        open_with_the_catalog_read(&mut helm, cx, draft, &json!({}));
        let at = test_support::center(cx, "launcher-launch");
        cx.update(|window, cx| {
            crate::templates::quick_launch(window, cx);
            test_support::click_before_redraw(at, window, cx);
        });
        settle(cx);
        assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
        assert!(any_open(cx), "the launcher stays");
        assert_eq!(
            launcher::view_tests::draft(cx).agent.model.as_deref(),
            Some("gpt-x"),
            "the premise: the template had applied"
        );
        test_support::click(cx, "launcher-launch");
        let sent = creates(&mut helm, cx);
        assert_eq!(sent.len(), 1, "{sent:?}");
        assert_eq!(
            sent[0].body.clone().unwrap_or_default()["launch"]["model"],
            json!("gpt-x")
        );
    }
}

/// A click acts when the mouse button comes up, by which time a template that applied under the held button may already
/// be on screen. The press was still aimed at the form without it (R-TZDNA). Specified, in New, Clone and Replace with:
/// the button goes down on Launch, `model-only` applies and its frame is shown, and the button comes up; nothing is
/// sent. A whole click after that sends one request with the template's model.
#[gpui::test]
fn a_click_held_while_a_template_appears_launches_nothing(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    for mode in [
        launcher::draft::Mode::New,
        launcher::draft::Mode::Clone { source: "a".into() },
        launcher::draft::Mode::ReplaceWith { source: "a".into() },
    ] {
        let path = match mode {
            launcher::draft::Mode::ReplaceWith { .. } => "/api/sessions/a/replace",
            _ => "/api/sessions",
        };
        let mut app = cx.new_app();
        let (mut helm, cx) = window(&mut app, Some("model-only"));
        let mut draft = codex_draft();
        draft.mode = mode;
        open_with_the_catalog_read(&mut helm, cx, draft, &json!({}));
        let mut launches = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            let mut sent = helm.commands();
            sent.retain(|command| command.path == path);
            sent
        };
        let at = test_support::center(cx, "launcher-launch");
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.update(crate::templates::quick_launch);
        settle(cx);
        let at = test_support::nudge_held_pointer(cx, at);
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(cx);
        assert!(launches(cx).is_empty(), "nothing was launched: {path}");
        assert_eq!(
            launcher::view_tests::draft(cx).agent.model.as_deref(),
            Some("gpt-x"),
            "the premise: the template had applied"
        );
        test_support::click(cx, "launcher-launch");
        let sent = launches(cx);
        assert_eq!(sent.len(), 1, "{sent:?}");
        let body = sent[0].body.clone().unwrap_or_default();
        assert!(body.to_string().contains("gpt-x"), "{body}");
    }
}

/// The same for Enter, which goes by the launcher's last frame and not by a button's own (R-TZDNA). Specified, in New
/// with focus on the harness already chosen: `partial` applied and Enter sent before its frame is on screen sends
/// nothing; the next Enter sends one create in the template's folder.
#[gpui::test]
fn enter_before_the_template_shows_launches_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    open_with_the_catalog_read(&mut helm, cx, codex_draft(), &json!({}));
    launcher::view_tests::click_in_body(cx, "launcher-harness-Codex");
    keys(cx, "space");
    assert_eq!(focused_id(cx).as_deref(), Some("launcher-harness-Codex"));
    assert!(
        creates(&mut helm, cx).is_empty(),
        "the premise: only chosen"
    );
    test_support::show_next_frame(cx);
    key_before_the_template_shows(cx, "enter");
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert_eq!(
        launcher::view_tests::draft(cx).folder.value(),
        "/srv/partial",
        "the premise: the template had applied"
    );
    keys(cx, "enter");
    let sent = creates(&mut helm, cx);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(
        sent[0].body.clone().unwrap_or_default()["cwd"],
        json!("/srv/partial")
    );
}

/// What the template that [`mark_a_prompt_template`] marks fills in.
const PROMPT: &str = "Describe the project";

/// Mark a template that sets an initial prompt and nothing else, for the presses that other guards refuse as soon as a
/// template changes the folder or the agent.
fn mark_a_prompt_template(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    push(
        helm,
        cx,
        templates_with(template(
            "prompted",
            TemplateFields {
                prompt: Some(PROMPT.into()),
                ..TemplateFields::default()
            },
        )),
    );
    push(helm, cx, marked(Some("prompted")));
}

/// A recent setup keeps the form's initial prompt, so an Enter on one could send a prompt that a template set just now
/// and nobody had seen (R-TZDNA). Specified, in New with the first recent setup highlighted in the empty command field:
/// a template with a prompt applied and Enter sent before its frame is on screen neither fills the form nor sends
/// anything; the next Enter launches the setup with that prompt.
#[gpui::test]
fn enter_on_a_recent_setup_before_the_template_shows_does_nothing(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    mark_a_prompt_template(&mut helm, cx);
    let setups = launcher::recents_view_tests::two_setups();
    open_with_the_catalog_out(&mut helm, cx, codex_draft(), &setups);
    // A failed read ends the wait too, and does not refuse the setup's model, which no catalog here offers.
    let (read, _) = held_catalog_read(&mut helm, cx);
    helm.reply(read, 500, None);
    settle(cx);
    test_support::click(cx, "launcher-search-box");
    keys(cx, "down");
    test_support::show_next_frame(cx);
    key_before_the_template_shows(cx, "enter");
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    let draft = launcher::view_tests::draft(cx);
    assert_eq!(
        (draft.active_prompt(), draft.agent.model.as_deref()),
        (Some(PROMPT), None),
        "the template had applied, and the setup had not"
    );
    keys(cx, "enter");
    let sent = creates(&mut helm, cx);
    assert_eq!(sent.len(), 1, "{sent:?}");
    let body = sent[0].body.clone().unwrap_or_default();
    assert_eq!(body["prompt"], json!(PROMPT), "{body}");
    assert_eq!(body["launch"]["model"], json!("enter-model"), "{body}");
}

/// The hook-setup question's answers launch too, by a snapshot of their own (R-TZDNA). Specified, in New with Grok
/// chosen and the question on screen: a template with a prompt applied and "Launch without" clicked before any redraw
/// sends nothing; once the template's frame has been shown, Launch without sends one create with that prompt. The
/// template must leave the folder alone, since the answer refuses a changed destination by itself.
#[gpui::test]
fn a_hook_setup_answer_before_the_template_shows_launches_nothing(cx: &mut TestAppContext) {
    const ANSWER: &str = "prompt-alternative-1";
    let (mut helm, cx) = window(cx, None);
    mark_a_prompt_template(&mut helm, cx);
    open_with_the_catalog_read(&mut helm, cx, codex_draft(), &json!({}));
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    let setup = helm
        .commands()
        .into_iter()
        .find(|command| command.path == "/api/agent-hook-setup/grok")
        .expect("the premise: Grok's setup is read");
    helm.reply(setup.id, 200, Some(json!({"enabled": false})));
    settle(cx);
    assert_eq!(label(cx, ANSWER).as_deref(), Some("Launch without"));
    test_support::show_next_frame(cx);
    let at = test_support::center(cx, ANSWER);
    cx.update(|window, cx| {
        crate::templates::quick_launch(window, cx);
        test_support::click_before_redraw(at, window, cx);
    });
    settle(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert_eq!(
        launcher::view_tests::draft(cx).active_prompt(),
        Some(PROMPT),
        "the premise: the template had applied"
    );
    test_support::click(cx, ANSWER);
    let sent = creates(&mut helm, cx);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(
        sent[0].body.clone().unwrap_or_default()["prompt"],
        json!(PROMPT)
    );
}

/// Open Grok's question after the initial catalog read failed. Retry can now leave a template waiting
/// without the fake helm's ordered replies also holding back the read that opens the question.
fn setup_question(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    new_with_unread_models(helm, cx);
    test_support::click(cx, "launcher-harness-Grok Build 2.x");
    let setup = helm
        .commands()
        .into_iter()
        .find(|command| command.path == "/api/agent-hook-setup/grok")
        .expect("the premise: the agent's setup is read");
    helm.reply(setup.id, 200, Some(json!({"enabled": false})));
    settle(cx);
    assert_eq!(
        label(cx, "prompt-alternative-1").as_deref(),
        Some("Launch without"),
        "the premise: the question is open"
    );
}

/// The two answers write different settings. Check which one went out before testing the hold or replying.
fn setup_write(helm: &mut FakeHelm, answer: &str) -> u64 {
    let sent = helm.commands();
    let [write] = &sent[..] else {
        panic!("the premise: only the setting's write, not {sent:?}");
    };
    assert_eq!(write.method, farhelm_helm_client::Method::Put);
    if answer == "prompt-confirm" {
        assert_eq!(write.path, "/api/agent-hook-setup/grok");
        assert_eq!(write.body, Some(json!({"enabled": true})));
    } else {
        assert_eq!(write.path, "/api/preferences");
        assert_eq!(write.body, Some(json!({"grok_hook_hint_dismissed": true})));
    }
    write.id
}

/// Open New on Codex with everything its opening sent answered and the model list unread.
fn new_with_unread_models(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let mark = focus::Mark::take(cx);
        launcher::view::open(codex_draft(), &mark, window, cx)
    })
    .expect("the premise: New opened");
    settle(cx);
    let (read, others) = held_catalog_read(helm, cx);
    helm.reply(read, 500, None);
    for command in others {
        helm.reply(command.id, 200, None);
    }
    settle(cx);
}

/// A press that itself dropped a waiting template launches nothing (R-YPHS5), and must not be kept for later either.
/// Specified, with `partial` waiting for the model list: Enter on Grok Build 2.x says that the template was dropped, and
/// nothing is sent when its setup setting is read; the next press launches once.
#[gpui::test]
fn enter_that_drops_a_template_is_not_remembered(cx: &mut TestAppContext) {
    use launcher::view_tests::{GROK, answer_read, grok_read};
    let (mut helm, cx) = window(cx, Some("partial"));
    new_with_unread_models(&mut helm, cx);
    launcher::view_tests::click_in_body(cx, "launcher-catalog-retry");
    chord(cx);
    let (models, others) = held_catalog_read(&mut helm, cx);
    assert!(others.is_empty(), "{others:?}");
    launcher::replace_with_tests::tab_to_chip(cx, GROK);
    keys(cx, "enter");
    assert_eq!(note(cx).as_deref(), Some(DROPPED));
    // The fake helm answers in order, so the model list has to come first.
    helm.reply(models, 200, Some(json!([])));
    let read = grok_read(&mut helm, cx);
    answer_read(&mut helm, cx, read, Some(true));
    assert!(helm.commands().is_empty(), "nothing was launched");
    assert_eq!(note(cx).as_deref(), Some(DROPPED));
    test_support::click(cx, "launcher-launch");
    assert_eq!(creates(&mut helm, cx).len(), 1);
}

/// A template picked during the read is the user's edit, so it cancels the launch, and its own message must not hide
/// that. Specified: Enter on Grok Build 2.x, then a template that sets the prompt: the canceled line shows and stays when
/// the setting is read, and nothing is sent.
#[gpui::test]
fn a_template_applied_while_the_setup_setting_is_read_cancels_the_launch(cx: &mut TestAppContext) {
    use launcher::view_tests::{answer_read, enter_on_grok};
    let (mut helm, cx) = window(cx, None);
    mark_a_prompt_template(&mut helm, cx);
    new_with_unread_models(&mut helm, cx);
    let read = enter_on_grok(&mut helm, cx);
    chord(cx);
    assert_eq!(
        launcher::view_tests::draft(cx).active_prompt(),
        Some(PROMPT),
        "the premise: the template applied"
    );
    let canceled = |cx: &mut VisualTestContext| label(cx, "launcher-canceled");
    assert_eq!(
        canceled(cx).as_deref(),
        Some(launcher::view::LAUNCH_CANCELED)
    );
    answer_read(&mut helm, cx, read, Some(true));
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert_eq!(
        canceled(cx).as_deref(),
        Some(launcher::view::LAUNCH_CANCELED)
    );
}

/// One Enter can end both a waiting launch and a waiting template. Two lines would say "because you changed the setup"
/// twice. Specified: with a launch waiting for Grok Build 2.x's setup setting and `partial` waiting for the model list,
/// Enter on Antigravity sends nothing and shows the one line about both.
#[gpui::test]
fn enter_that_drops_a_template_and_a_launch_says_both_on_one_line(cx: &mut TestAppContext) {
    use launcher::view_tests::enter_on_grok;
    let (mut helm, cx) = window(cx, Some("partial"));
    new_with_unread_models(&mut helm, cx);
    let grok = enter_on_grok(&mut helm, cx);
    launcher::view_tests::click_in_body(cx, "launcher-catalog-retry");
    chord(cx);
    launcher::replace_with_tests::tab_to_chip(cx, "launcher-harness-Antigravity");
    keys(cx, "enter");
    assert_eq!(
        note(cx).as_deref(),
        Some(launcher::view::TEMPLATE_AND_LAUNCH_DROPPED)
    );
    assert_eq!(label(cx, "launcher-canceled"), None);
    launcher::view_tests::answer_read(&mut helm, cx, grok, Some(true));
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
}

/// Launching hides the launcher, and with it the news that a template was dropped, so an answer that launches waits until
/// that line was on screen (R-5BEXS). Its question has to stay, or the press would take it away and do nothing. Specified,
/// with `partial` waiting for the model list and the setup question open: Guarded chosen and "Launch without" clicked with
/// no frame between sends nothing and leaves the question open beside the line; the next click launches once, Guarded and
/// without the template's folder.
#[gpui::test]
fn launch_without_waits_until_a_dropped_template_was_shown(cx: &mut TestAppContext) {
    const ANSWER: &str = "prompt-alternative-1";
    let (mut helm, cx) = window(cx, Some("partial"));
    setup_question(&mut helm, cx);
    launcher::view_tests::click_in_body(cx, "launcher-catalog-retry");
    // Also brings the permission buttons into view, for the click below.
    launcher::view_tests::click_in_body(cx, "launcher-permissions-YOLO");
    chord(cx);
    assert!(!partial_applied(cx), "the premise: the template waits");
    test_support::show_next_frame(cx);
    let guarded = test_support::center(cx, "launcher-permissions-Guarded");
    let answer = test_support::center(cx, ANSWER);
    cx.update(|window, cx| {
        test_support::click_before_redraw(guarded, window, cx);
        test_support::click_before_redraw(answer, window, cx);
    });
    settle(cx);
    let (_, sent) = held_catalog_read(&mut helm, cx);
    assert!(sent.is_empty(), "nothing was launched: {sent:?}");
    assert_eq!(note(cx).as_deref(), Some(DROPPED));
    assert_eq!(
        label(cx, ANSWER).as_deref(),
        Some("Launch without"),
        "the question is still open"
    );
    test_support::click(cx, ANSWER);
    let sent = helm.commands();
    let [create] = &sent[..] else {
        panic!("the next click sent one create, not {sent:?}");
    };
    assert_eq!(create.path, "/api/sessions");
    let body = create.body.clone().unwrap_or_default();
    assert_eq!(body["launch"]["permissions"], json!("guarded"), "{body}");
    assert_eq!(body["cwd"], json!("/tmp"), "{body}");
}

/// A shortcut reaches the main view even when the setup question holds focus. Neither write allows the
/// draft to change, a sequence to arm or an unavailable-template refusal to replace the launcher's note.
/// A refusal drawn but not yet shown still holds the draft. A fresh chord after presentation works again.
#[gpui::test]
fn template_shortcuts_do_nothing_during_either_setup_save(cx: &mut TestAppContext) {
    for answer in ["prompt-confirm", "prompt-alternative-0"] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window(&mut app, Some("partial"));
        push(&mut helm, cx, bound(Some("partial"), &[("1", "partial")]));
        setup_question(&mut helm, cx);
        test_support::show_next_frame(cx);
        let at = test_support::center(cx, answer);
        let panel = test_support::center(cx, "launcher-save-template");
        cx.update(|window, cx| {
            test_support::click_before_redraw(at, window, cx);
            crate::templates::quick_launch(window, cx);
            test_support::click_before_redraw(panel, window, cx);
        });
        settle(cx);
        let write = setup_write(&mut helm, answer);
        assert!(!panel_open(cx));
        chord(cx);
        number_key(cx, 1);
        keys(cx, SEQUENCE_PREFIX_CHORD);
        assert!(!cx.update(|_, cx| super::armed::is_armed(cx)));
        assert_eq!(launcher::view_tests::draft(cx).folder.value(), "/tmp");
        push(
            &mut helm,
            cx,
            templates(Availability::Unavailable {
                error: "busy".into(),
            }),
        );
        chord(cx);
        assert_eq!(note(cx), None);
        push(&mut helm, cx, templates(Availability::Available));
        assert!(helm.commands().is_empty());

        helm.reply(write, 503, Some(json!("setup refused")));
        settle(cx);
        // Reading the drawn frame doesn't present it. The ordinary chord helper presents first.
        assert!(text(cx).contains("setup refused"));
        cx.update(crate::templates::quick_launch);
        assert_eq!(launcher::view_tests::draft(cx).folder.value(), "/tmp");
        chord(cx);
        assert_eq!(
            launcher::view_tests::draft(cx).folder.value(),
            "/srv/partial"
        );
    }
}

/// Both setup writes must yield to an earlier template action even when the click reaches the old button.
/// The panel stays open or the picked template applies, both answers say why they are disabled, and only
/// a fresh press after the hold sends the write.
#[gpui::test]
fn either_setup_save_waits_for_the_template_panel_or_a_picked_template(cx: &mut TestAppContext) {
    for panel in [true, false] {
        for answer in ["prompt-confirm", "prompt-alternative-0"] {
            let mut app = cx.new_app();
            let (mut helm, cx) = window(&mut app, Some("partial"));
            setup_question(&mut helm, cx);
            if !panel {
                launcher::view_tests::click_in_body(cx, "launcher-catalog-retry");
            }
            test_support::show_next_frame(cx);
            assert!(!node(&frame(cx), answer).unwrap().disabled);
            let at = test_support::center(cx, answer);
            let save = test_support::center(cx, "launcher-save-template");
            cx.update(|window, cx| {
                if panel {
                    test_support::click_before_redraw(save, window, cx);
                } else {
                    crate::templates::quick_launch(window, cx);
                }
                test_support::click_before_redraw(at, window, cx);
            });
            settle(cx);
            let reason = if panel {
                assert!(panel_open(cx));
                "finish or cancel saving the template first."
            } else {
                assert_eq!(launcher::view_tests::draft(cx).folder.value(), "/tmp");
                "wait for the model list to load first."
            };
            for (id, name) in [
                ("prompt-confirm", "Set up and launch"),
                ("prompt-alternative-0", "Don't ask again"),
            ] {
                assert!(node(&frame(cx), id).unwrap().disabled);
                assert_eq!(label(cx, id), Some(format!("{name}: {reason}")));
                test_support::click(cx, id);
            }
            if panel {
                assert!(helm.commands().is_empty());
                launcher::view_tests::click_in_body(cx, "save-template-cancel");
                assert!(!panel_open(cx));
            } else {
                let (read, sent) = held_catalog_read(&mut helm, cx);
                assert!(sent.is_empty(), "{sent:?}");
                helm.reply(read, 200, Some(catalog()));
                settle(cx);
                assert_eq!(
                    launcher::view_tests::draft(cx).folder.value(),
                    "/srv/partial"
                );
            }
            test_support::show_next_frame(cx);
            assert!(helm.commands().is_empty(), "no replay");
            test_support::click(cx, answer);
            settle(cx);
            setup_write(&mut helm, answer);
        }
    }
}

// ---- Number keys ----

/// R-Q0EMW: a key "starts its template through the same direct launch path as quick
/// launch", so a bound key gives a session without the launcher, through the real handler. That a held key acts once
/// is the actions module's guard, tested there
/// (`actions_tests::a_held_number_key_acts_once_and_a_held_text_size_chord_repeats`). Specified: with number key 1 on
/// `go`, the chord sends one create, of `go`'s command, opens no layer and leaves the launch marked as a quick launch
/// New never showed.
#[gpui::test]
fn a_number_key_launches_its_template_unseen(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(None, &[("1", "go")]));
    number_key(cx, 1);
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one press sent one create, not {}", sent.len());
    };
    assert_eq!(
        create.body.clone().unwrap_or_default()["command"]["command"],
        json!("true"),
        "the template's command"
    );
    assert!(!any_open(cx), "the launcher was never shown");
    assert!(unseen(cx), "a quick launch New never showed");
}

/// The old app's "container template quick launch retains its saved place" (`podman-environments.spec.ts` at the
/// reference commit): a number key bound to a container template launches it out of sight into a new container at the
/// stored place, through the environment route only, since an ordinary create would start the session on the Host
/// row's host instead. Specified: with the recipe catalog listing `web` and number key 1 on `container-go` (a command
/// of `true`, not YOLO, in a container of `web` on host1), the key sends exactly one `POST /api/environment-sessions`
/// and no ordinary create, with that recipe and place, while no layer opens; the helm's refusal brings the launcher back
/// with the stored place still chosen and shown in its Recipe and Container host rows. Here host1's check has passed; the
/// old test's wait for the place answer is the launcher's, tested in `environment_launch_tests`.
#[gpui::test]
fn a_container_template_on_a_number_key_launches_at_its_place(cx: &mut TestAppContext) {
    let stored = LaunchTarget::Environment {
        recipe: "web".into(),
        place: Place::PodmanHost(1),
    };
    let hosts = fixture_hosts(&[0, 1]);
    let host1: HostView = serde_json::from_value(hosts.entries[0].value.clone()).unwrap();
    assert_eq!(
        (host1.id, container_reason(&host1)),
        (1, None),
        "the premise: host1's Podman check passed"
    );
    // [`window`]'s snapshot with the recipe catalog added: a collection the snapshot did not install cannot be pushed
    // later.
    let (mut helm, _connection) = started(cx);
    helm.connect(vec![
        listing(&[], &[]),
        hosts,
        bound(None, &[("1", "container-go")]),
        templates_with(template(
            "container-go",
            TemplateFields {
                target: Some(stored.clone()),
                ..runs_true()
            },
        )),
        environment_launch_tests::catalog(),
    ]);
    cx.run_until_parked();
    let (_, cx) = test_support::open_view(cx, MainView::new);
    settle(cx);
    number_key(cx, 1);
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == "/api/environment-sessions" || command.path == "/api/sessions"
    });
    let [create] = &sent[..] else {
        panic!("one press sent one create, not {sent:?}");
    };
    assert_eq!(
        create.path, "/api/environment-sessions",
        "not an ordinary create"
    );
    let body = create.body.clone().unwrap_or_default();
    assert_eq!(body["recipe"], json!("web"), "{body}");
    assert_eq!(
        body["place"],
        json!({ "kind": "podman_host", "host": 1 }),
        "{body}"
    );
    assert_eq!(
        body["request"]["command"]["command"],
        json!("true"),
        "the template's command"
    );
    assert!(!any_open(cx), "the launcher was never shown");

    helm.reply(create.id, 409, Some(json!("container template refused")));
    settle(cx);
    assert!(any_open(cx), "the refusal brought the launcher back");
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).target,
        Some(stored),
        "with the stored place still chosen"
    );
    assert!(
        label(cx, "launcher-recipe").is_some() && label(cx, "launcher-container-host").is_some(),
        "and shows it in its Recipe and Container host rows"
    );
    assert_eq!(
        label(cx, "launcher-host").as_deref(),
        Some("Host: New container"),
        "the picker names the retained container placement"
    );
}

/// The old app's "a recipe template quick launch asks before one recipe request" (`tensorlake-sandbox-sessions.spec.ts`
/// at the reference commit): a quick launch that would create a billed sandbox without the launcher on screen reveals
/// the launcher with "Create a sandbox for this session?" instead of creating, and its answer sends the one create,
/// confirmed. Until the launcher asked, the key's create went out unconfirmed and the helm refused it. Specified: with
/// the catalog listing `ready` (built) and number key 1 on `sandbox-go` (a command of `true` in a new sandbox of
/// `ready`), and an account with an API key, Farhelm's SSH key and the setting that skips the question off, the key
/// sends no create and brings the launcher back with the question naming `ready`, focus on Cancel; Create and launch
/// sends exactly one `POST /api/environment-sessions` and no ordinary create, for `ready` on the Tensorlake account,
/// with the session scope and no permission to build. The helm's refusal brings the launcher back with
/// "Not launched." and its words.
#[gpui::test]
fn a_sandbox_template_on_a_number_key_comes_back_to_ask_before_creating(cx: &mut TestAppContext) {
    let stored = LaunchTarget::Environment {
        recipe: "ready".into(),
        place: Place::TensorlakeAccount,
    };
    let usable = account(
        true,
        ready_key("tl sbx ssh keys add --name fixture key.pub"),
    );
    let catalog = CollectionState {
        collection: Collection::Recipes,
        meta: meta(&["ready"]),
        entries: vec![KeyedEntry {
            key: "ready".into(),
            value: built_json("ready"),
        }],
    };
    let (mut helm, _connection) = started(cx);
    helm.connect(vec![
        listing(&[], &[]),
        fixture_hosts(&[0, 1]),
        bound(None, &[("1", "sandbox-go")]),
        templates_with(template(
            "sandbox-go",
            TemplateFields {
                target: Some(stored),
                ..runs_true()
            },
        )),
        catalog,
        sandbox_place("ready", 2, false),
    ]);
    cx.run_until_parked();
    let (_, cx) = test_support::open_view(cx, MainView::new);
    settle(cx);
    let keep = |command: &FakeCommand| {
        command.path == "/api/environment-sessions" || command.path == "/api/sessions"
    };
    number_key(cx, 1);
    let sent = answer_with(&mut helm, cx, Some(&usable), keep);
    assert_eq!(sent, [], "nothing is created before the answer");
    assert!(any_open(cx), "the launcher came back to ask");
    assert_eq!(
        label(cx, "prompt").as_deref(),
        Some("Create a sandbox for this session?")
    );
    assert_eq!(
        label(cx, "sandbox-question-recipe").as_deref(),
        Some("Recipe ready")
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));

    test_support::click(cx, "prompt-confirm");
    let sent = answer_with(&mut helm, cx, Some(&usable), keep);
    let [create] = &sent[..] else {
        panic!("the answer sent one create, not {sent:?}");
    };
    assert_eq!(
        create.path, "/api/environment-sessions",
        "not an ordinary create"
    );
    let body = create.body.clone().unwrap_or_default();
    assert_eq!(body["recipe"], json!("ready"), "{body}");
    assert_eq!(
        body["place"],
        json!({ "kind": "tensorlake_account" }),
        "{body}"
    );
    assert_eq!(body["confirmed"], json!(true), "{body}");
    assert_eq!(body["confirmed_scope"]["recipe"], "ready");
    assert_eq!(body["confirmed_scope"]["ownership"], "session");
    assert_eq!(body["confirmed_scope"]["allow_build"], false);
    assert!(!any_open(cx), "the launcher hid while its create is out");
    assert!(!unseen(cx), "the launch revealed New, so no naming follows");

    helm.reply(
        create.id,
        409,
        Some(json!("template recipe fixture refused")),
    );
    settle(cx);
    assert!(any_open(cx), "the refusal brought the launcher back");
    assert_eq!(
        label(cx, "launcher-refusal").as_deref(),
        Some("Not launched. template recipe fixture refused")
    );
}

/// The templates collection of [`templates`], available, with `yolo-go` added last: a command launch of `true` asserted
/// YOLO, which launches on its own and which a host that asks first refuses until the user answers.
fn with_yolo_go() -> CollectionState {
    templates_with(template(
        "yolo-go",
        TemplateFields {
            yolo: Some(true),
            ..runs_true()
        },
    ))
}

/// The templates collection of [`templates`], available, with `extra` added last.
fn templates_with(extra: LaunchTemplate) -> CollectionState {
    templates_with_all(vec![extra])
}

/// [`templates_with`] several added, in order.
fn templates_with_all(extra: Vec<LaunchTemplate>) -> CollectionState {
    let mut state = templates(Availability::Available);
    state
        .entries
        .extend(extra.into_iter().map(|extra| KeyedEntry {
            key: extra.name.clone(),
            value: serde_json::to_value(&extra).unwrap(),
        }));
    let keys: Vec<String> = state
        .entries
        .iter()
        .map(|entry| entry.key.clone())
        .collect();
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    state.meta = meta(&keys);
    state
}

/// Check that the launcher shows the ordinary YOLO question over `yolo-go`'s draft: focus on Cancel, the asserted
/// command's reason, the one-off answer, and no helm sentence.
fn the_yolo_question_is_up(cx: &mut VisualTestContext) {
    assert!(any_open(cx), "the launcher is shown");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(
        label(cx, "yolo-reason").as_deref(),
        Some("You marked this command as running in YOLO mode (bypassing safety checks).")
    );
    assert_eq!(
        label(cx, "prompt-confirm").as_deref(),
        Some("Start YOLO session anyway")
    );
    assert_eq!(
        label(cx, "launcher-refusal"),
        None,
        "the helm's own sentence is not shown"
    );
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).command.command,
        "true",
        "over the template's draft"
    );
}

/// The ordinary YOLO question, revealed by a quick launch the helm refused for YOLO, through each of its answers: press
/// `press` with `yolo-go` behind it and refuse its create as a host that asks first does; Cancel then keeps the draft
/// and sends nothing; Launch asks again; "Start YOLO session anyway" retries once with consent, and that retry is no
/// longer a quick launch New never showed.
fn a_refused_yolo_quick_launch_asks(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    press: impl FnOnce(&mut VisualTestContext),
) {
    press(cx);
    let sent = creates(helm, cx);
    let [create] = &sent[..] else {
        panic!("one press sent one create, not {}", sent.len());
    };
    assert!(!any_open(cx), "the premise: the launch went out unseen");
    assert!(
        unseen(cx),
        "the premise: the create is an unseen quick launch"
    );
    assert_ne!(
        create.body.clone().unwrap_or_default()["confirm_yolo"],
        json!(true),
        "the premise: the first create carries no consent"
    );
    refuse_for_yolo(helm, cx, create.id);
    the_yolo_question_is_up(cx);

    test_support::click(cx, "prompt-cancel");
    assert!(creates(helm, cx).is_empty(), "Cancel sends nothing");
    assert!(any_open(cx), "and keeps the launcher");
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).command.command,
        "true",
        "with the template's draft"
    );
    test_support::click(cx, "launcher-launch");
    let sent = creates(helm, cx);
    let [again] = &sent[..] else {
        panic!("Launch sent one create, not {}", sent.len());
    };
    assert_ne!(
        again.body.clone().unwrap_or_default()["confirm_yolo"],
        json!(true),
        "Launch after Cancel asks again rather than carrying consent"
    );
    refuse_for_yolo(helm, cx, again.id);
    the_yolo_question_is_up(cx);

    test_support::click(cx, "prompt-confirm");
    let sent = creates(helm, cx);
    let [retry] = &sent[..] else {
        panic!("the answer sent one create, not {}", sent.len());
    };
    assert_eq!(
        retry.body.clone().unwrap_or_default()["confirm_yolo"],
        json!(true),
        "the retry carries the consent"
    );
    assert_eq!(
        retry.body.clone().unwrap_or_default()["command"]["command"],
        json!("true"),
        "of the same draft"
    );
    assert!(
        !unseen(cx),
        "a revealed launch is no longer unseen while its retry is out"
    );
}

/// R-RH01T and R-12PKE: a quick launch goes through New's submission path, and a refusal "reveals New with the
/// same draft"; the ordinary path's YOLO refusal is answered by the YOLO question, which "retries with
/// the override only when the user confirms" (R-1QBY8). A hidden launch that swallowed the question, or retried on its
/// own, would either never start or start YOLO without consent. Specified: with ⚡ on `yolo-go`, the chord sends one
/// create without consent; the helm's YOLO refusal reveals the launcher with the question (focus on Cancel, the
/// asserted command's reason, no helm sentence) over the template's draft; Cancel keeps that draft and sends nothing,
/// and Launch asks again; "Start YOLO session anyway" sends one create of the same command with `confirm_yolo`, no
/// longer an unseen quick launch.
#[gpui::test]
fn the_chords_yolo_refusal_reveals_the_ordinary_question_over_its_draft(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, with_yolo_go());
    push(&mut helm, cx, marked(Some("yolo-go")));
    a_refused_yolo_quick_launch_asks(&mut helm, cx, chord);
}

/// The number key's twin of the case above: a number key launches through the same path as the ⚡ chord, so its YOLO
/// refusal must reach the same question (the old spec ran both). Specified: with key 1 on `yolo-go`, the key's create,
/// refused for YOLO, reveals the same question over the template's draft, with the same Cancel and the same answer.
#[gpui::test]
fn a_number_keys_yolo_refusal_reveals_the_ordinary_question_over_its_draft(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, with_yolo_go());
    push(&mut helm, cx, bound(None, &[("1", "yolo-go")]));
    a_refused_yolo_quick_launch_asks(&mut helm, cx, |cx| number_key(cx, 1));
}

/// The template the pill cases launch: [`runs_true`] whose session name is its own name, `named-go`, so that the pill
/// has a template-supplied name to show.
const NAMED_GO: &str = "named-go";

/// A held quick launch of [`NAMED_GO`] through `press`, with `bindings` holding the key, followed through its progress
/// pill, a quick switcher opened and closed meanwhile, and the helm's refusal. The press sends one create titled
/// `named-go` and opens nothing; nothing shows at 1.9 seconds, and at 2.1 the launcher's own pill is a status named
/// "Launching “named-go” on host1…" painting "2 s" (`launcher::pill`). The switcher then opens over the hidden launch
/// and Escape closes it, with the pill up throughout. The refusal takes the pill down and, since those key presses
/// count as moving on (R-8E0C9, R-V4P1S; the old test, run before that rule, saw the
/// launcher come back), opens nothing and leaves the notice; its Open launcher brings back the launcher with "Not
/// launched. hidden launch refused".
fn a_held_named_quick_launch_shows_its_pill(
    cx: &mut TestAppContext,
    bindings: CollectionState,
    press: impl FnOnce(&mut VisualTestContext),
) {
    let (mut helm, cx) = window(cx, None);
    let named_go = TemplateFields {
        name: Some(NAMED_GO.into()),
        ..runs_true()
    };
    push(&mut helm, cx, templates_with(template(NAMED_GO, named_go)));
    push(&mut helm, cx, bindings);
    let pill = |cx: &mut VisualTestContext| label(cx, "launch-progress");
    press(cx);
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one press sent one create, not {}", sent.len());
    };
    assert_eq!(
        create.body.clone().unwrap_or_default()["title"],
        json!(NAMED_GO),
        "the premise: the template names the session"
    );
    assert!(!any_open(cx), "the premise: the launch went out unseen");

    test_support::advance(cx, Duration::from_millis(1_900));
    assert_eq!(pill(cx), None, "nothing before two seconds");
    test_support::advance(cx, Duration::from_millis(200));
    let words = Some("Launching “named-go” on host1…".to_owned());
    assert_eq!(pill(cx), words, "the pill names the session and its host");
    assert!(is_status(cx, "launch-progress"));
    assert!(
        painted(&frame(cx)).iter().any(|line| line == "2 s"),
        "it counts from the press"
    );

    // R-WTM2M, on the quick switcher: it "works during a pending launch, whose hidden launcher
    // is no longer modal". The switcher's one read (`/api/sessions?sort=activity`) stays unanswered until the create's
    // reply: the fake helm answers in command order, as the helm does, and the create went first. The switcher draws
    // while its read loads, which is all this step needs.
    keys(cx, QUICK_SWITCHER_CHORD);
    let reads = helm.commands();
    let [read] = &reads[..] else {
        panic!("opening the switcher sent one read, not {reads:?}");
    };
    assert!(
        cx.debug_bounds("quick-switcher").is_some(),
        "the switcher opened over the hidden launch"
    );
    assert_eq!(pill(cx), words, "with the pill still up");
    keys(cx, "escape");
    assert!(
        cx.debug_bounds("quick-switcher").is_none(),
        "Escape closed it"
    );
    assert_eq!(pill(cx), words, "and the pill is still up");

    helm.reply(create.id, 409, Some(json!("hidden launch refused")));
    // The closed switcher's read, answered now that it is first in line; nothing is left to read it.
    helm.reply(
        read.id,
        200,
        Some(json!({ "sessions": [], "total": 0, "truncated": false })),
    );
    settle(cx);
    assert_eq!(pill(cx), None, "the refusal took the pill down");
    assert!(
        !any_open(cx),
        "the user moved on, so the launcher did not come back"
    );
    assert!(
        cx.update(
            |_, cx| notices::waiting_launch(cx).map(|launch| launch.reason)
                == Some(notices::WaitingReason::Refused)
        ),
        "the notice offers the launcher"
    );
    assert_eq!(
        test_support::notice_words(cx),
        Some(format!("“{NAMED_GO}” didn't start."))
    );
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    assert!(any_open(cx), "Open launcher brought it back");
    assert_eq!(
        refusal(cx).as_deref(),
        Some("Not launched. hidden launch refused")
    );
}

/// The old app's "quick launch shows a named pending pill" (`launch-progress.spec.ts` at the reference commit). A quick
/// launch is a launch whose launcher was never drawn, so the progress pill is the user's only sign that it is still
/// out (R-E733N: the pill shows "the captured host's name and elapsed seconds ..., plus the session name when
/// supplied"), and the session name here comes from the template, not from anything the user typed. Specified: with ⚡
/// on `named-go`, the walk of [`a_held_named_quick_launch_shows_its_pill`]. Its switcher step stays, as in the old
/// test, because the switcher opening over a real pending launch is tested nowhere else (the switcher's own test of
/// that uses a host probe as the stand-in).
#[gpui::test]
fn the_chords_held_launch_names_its_session_and_host_in_the_pill(cx: &mut TestAppContext) {
    a_held_named_quick_launch_shows_its_pill(cx, marked(Some(NAMED_GO)), chord);
}

/// The number key's twin of the case above (the old spec's "template shortcut shows a named pending pill"): a number
/// key launches through the same path as ⚡, so a held one must show the same named pill and end the same way.
/// Specified: with key 1 on `named-go`, the walk of [`a_held_named_quick_launch_shows_its_pill`].
#[gpui::test]
fn a_number_keys_held_launch_names_its_session_and_host_in_the_pill(cx: &mut TestAppContext) {
    let bindings = bound(None, &[("1", NAMED_GO)]);
    a_held_named_quick_launch_shows_its_pill(cx, bindings, |cx| number_key(cx, 1));
}

/// The creates the window sent, unanswered, and the launch-history reads it made, every other command answered (the
/// catalog with [`catalog`], each history read with one whose only launch went into `/srv/last-work` on host1), round
/// after round until a round sends nothing but creates.
fn creates_and_history_reads(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
) -> (Vec<FakeCommand>, usize) {
    creates_answering_with(helm, cx, &catalog(), &last_work_history(1))
}

/// An omitted folder means home even with a previous plain-folder launch. A read would make an
/// unrelated history failure able to hold up this launch (R-JAC03).
#[gpui::test]
fn a_quick_launch_without_a_folder_starts_at_home(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("go"));
    chord(cx);
    let (sent, reads) = creates_and_history_reads(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    assert_eq!(reads, 0, "home needs no history");
    assert_eq!(create.body.as_ref().unwrap()["cwd"], "~");
    assert!(!any_open(cx), "the launcher was never shown");
}

/// The other half of the case above. Specified: with no session open, ⚡ on `go-here`, `go` with its own folder
/// `/srv/here`, sends one create in `/srv/here` and reads no history.
#[gpui::test]
fn a_quick_launch_of_a_template_with_a_folder_reads_no_history(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    assert_eq!(
        cx.update(|_, cx| local_state::selected(cx)),
        None,
        "the premise: no session is open, so New's folder default is the host's"
    );
    assert!(!any_open(cx), "the premise: nothing is open");
    let go_here = TemplateFields {
        destination: Some(TemplateDestination::Folder("/srv/here".into())),
        ..runs_true()
    };
    push(&mut helm, cx, templates_with(template("go-here", go_here)));
    push(&mut helm, cx, marked(Some("go-here")));
    chord(cx);
    let (sent, reads) = creates_and_history_reads(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    assert_eq!(reads, 0, "the template's folder needs no history");
    assert_eq!(
        create.body.clone().unwrap_or_default()["cwd"],
        json!("/srv/here")
    );
}

/// Open the session `key` in `folder` on `host`, listed under `identity`, beside the sessions already listed.
fn open_listed(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    key: &'static str,
    (host, identity, folder): (i64, &str, &str),
) {
    let mut sessions = listing(&[key], &[session(key).host(host).cwd(folder)]);
    sessions.entries[0].value["host_identity"] = json!(identity);
    push(helm, cx, sessions);
    let row: &'static str = format!("session-row-{key}").leak();
    test_support::click(cx, row);
    assert_eq!(
        cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some(key),
        "the premise: {key} is open"
    );
    let default = cx.update(|_, cx| {
        let store = crate::session::current_store(cx).expect("the test opened a helm");
        let open = launcher::entry::open_session(cx);
        launcher::entry::session_folder(store.read(cx).collections(), open.as_ref(), host)
    });
    assert_eq!(
        default.as_deref(),
        Some(folder),
        "the premise: New beside {key} would start in its folder"
    );
}

/// The folder of the one create a quick launch sends once everything it still waits for is answered, each history read
/// naming `/srv/last-work` on `host`.
fn quick_launched_in(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    host: i64,
) -> serde_json::Value {
    let (sent, _) = creates_answering_with(helm, cx, &catalog(), &last_work_history(host));
    let [create] = &sent[..] else {
        panic!("one create, not {sent:?}");
    };
    assert!(!any_open(cx), "the launcher was never shown");
    let body = create.body.clone().unwrap_or_default();
    assert_eq!(
        body["host"],
        json!(host),
        "the launch kept its host: {body}"
    );
    body["cwd"].clone()
}

/// Even on the helm's own host a selection made during the catalog read cannot supply the missing folder.
#[gpui::test]
fn a_session_opened_after_the_press_does_not_move_a_quick_launch(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("go"));
    assert_eq!(cx.update(|_, cx| local_state::selected(cx)), None);
    chord(cx);
    let held = held_catalog(&mut helm, cx);
    open_listed(&mut helm, cx, "other", (1, "identity1", "/srv/other"));
    answer_from_catalog(&mut helm, held, 1);
    assert_eq!(quick_launched_in(&mut helm, cx, 1), json!("~"));
}

/// Changing host during application also used to pick up that host's folder. Neither a session
/// opened there during the catalog read nor the destination's recent setups get a say.
#[gpui::test]
fn a_session_opened_before_the_template_applies_does_not_move_a_quick_launch(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx) = window(cx, None);
    list_away_and_back(&mut helm, cx);
    push(&mut helm, cx, marked(Some("away")));
    chord(cx);
    let held = held_catalog(&mut helm, cx);
    open_listed(&mut helm, cx, "other", (9, "identity9", "/srv/other"));
    answer_from_catalog(&mut helm, held, 9);
    assert_eq!(quick_launched_in(&mut helm, cx, 9), json!("~"));
}

/// Returning to the original host must not restore the folder of the session open at the press.
/// Drop its row while the catalog is out to distinguish a captured folder from a fresh lookup.
#[gpui::test]
fn a_sequence_back_to_the_pressed_sessions_host_starts_at_home(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    list_away_and_back(&mut helm, cx);
    open_listed(&mut helm, cx, "first", (1, "identity1", "/srv/first"));
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} a w a y space b a c k enter"),
    );
    let held = held_catalog(&mut helm, cx);
    open_listed(&mut helm, cx, "other", (1, "identity1", "/srv/other"));
    helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing(&["other"], &[session("other")]).meta,
        upsert: Vec::new(),
        remove: vec!["first".into()],
    });
    settle(cx);
    let listed = cx.update(|_, cx| {
        let store = crate::session::current_store(cx).expect("the test opened a helm");
        let collections = store.read(cx).collections();
        collections.get::<SessionRow>("first").is_some()
    });
    assert!(!listed, "the premise: the hidden session left the listing");
    answer_from_catalog(&mut helm, held, 1);
    assert_eq!(quick_launched_in(&mut helm, cx, 1), json!("~"));
}

/// List host9 (connected) beside host1, and the templates `away` and `back`, which run `true` on host9 and on host1.
fn list_away_and_back(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    push(helm, cx, fixture_hosts(&[0, 8]));
    let on = |name: &str, identity: &str| {
        template(
            name,
            TemplateFields {
                host: Some(identity.into()),
                ..runs_true()
            },
        )
    };
    let mut listed = templates_with(on("away", "identity9"));
    let back = on("back", "identity1");
    listed.meta.order.push(back.name.clone());
    listed.entries.push(KeyedEntry {
        key: back.name.clone(),
        value: serde_json::to_value(back).unwrap(),
    });
    push(helm, cx, listed);
}

/// Hold the model catalog read a quick launch out of sight waits for, and every command after it, since the fake helm
/// answers in order. Answer them with [`answer_from_catalog`].
fn held_catalog(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    let reached = std::cell::Cell::new(false);
    let held = answer_except(helm, cx, |command| {
        reached.set(reached.get() || command.path.ends_with("launch-catalog"));
        reached.get()
    });
    assert!(reached.get(), "the premise: the catalog read is out");
    assert!(!any_open(cx), "the premise: the launch is out of sight");
    held
}

/// Answer what [`held_catalog`] kept, in order: the catalog, any history read with [`last_work_history`] of `host`, and
/// the rest without a body.
fn answer_from_catalog(helm: &mut FakeHelm, held: Vec<FakeCommand>, host: i64) {
    for command in held {
        let body = if command.path.ends_with("launch-catalog") {
            Some(catalog())
        } else if command.path.starts_with("/api/launch-history") {
            Some(last_work_history(host))
        } else {
            None
        };
        helm.reply(command.id, 200, body);
    }
}

/// The other side of the promise above: a New the user can see follows the session they open (R-FB2G4), because its
/// folder shows before anything launches. Specified: New opened with no session waits for host1's history; a session on
/// host1 in `/srv/other` is opened before the answer, and New's folder becomes `/srv/other`.
#[gpui::test]
fn an_open_new_follows_a_session_opened_while_its_folder_waits(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    assert!(
        cx.update(launcher::entry::open_new),
        "the premise: New opened"
    );
    settle(cx);
    assert!(launcher::view_tests::draft(cx).folder_default_waiting());
    let mut sessions = listing(&["other"], &[session("other").host(1).cwd("/srv/other")]);
    sessions.entries[0].value["host_identity"] = json!("identity1");
    push(&mut helm, cx, sessions);
    assert_eq!(
        cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("other"),
        "the premise: with none open, the window opened the first session it was told of"
    );
    assert!(!launcher::view_tests::draft(cx).folder_default_waiting());
    assert_eq!(launcher::view_tests::draft(cx).folder.value(), "/srv/other");
}

/// Give ordinary New a different answer for every omitted field. The shortcut used to load the
/// permission at draft creation and the wrapper later, when the template chose Codex.
fn remember_codex(helm: &mut FakeHelm, cx: &mut VisualTestContext, mode: &str, wrapper: &str) {
    push(
        helm,
        cx,
        preferences_state(Preferences {
            quick_launch_template: Some("fresh".into()),
            template_shortcuts: [("1".into(), "fresh".into())].into(),
            remembered_permissions: Some(mode.into()),
            remembered_wrapper_prefixes: [(LaunchHarness::Codex, vec![wrapper.into()])].into(),
            ..Preferences::default()
        }),
    );
}

/// A complete agent template that leaves placement, folder, permission and wrapper to the draft.
fn fresh_codex() -> TemplateFields {
    TemplateFields {
        kind: Some(LauncherKind::Agent),
        agent: Some(LaunchHarness::Codex),
        ..TemplateFields::default()
    }
}

/// R-JAC03. The same template must send the same create through every direct shortcut. In particular,
/// an earlier explicit YOLO must not silently turn the next launch into one. Compare with a visible
/// New in the same window so a missing preference push cannot make this test pass.
#[gpui::test]
fn every_direct_shortcut_ignores_previous_launch_choices(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, fixture_hosts(&[0, 8]));
    push(
        &mut helm,
        cx,
        templates_with(template("fresh", fresh_codex())),
    );
    for (key, destination, mode, permission, wrapper) in [
        (
            "remote",
            (9, "identity9", "/srv/remote"),
            "yolo",
            LaunchPermission::Yolo,
            "first-wrapper",
        ),
        (
            "local",
            (1, "identity1", "/srv/local"),
            "approve",
            LaunchPermission::Guarded,
            "second-wrapper",
        ),
    ] {
        remember_codex(&mut helm, cx, mode, wrapper);
        open_listed(&mut helm, cx, key, destination);
        open_new(&mut helm, cx);
        // Codex can keep YOLO. It replaces the other launch's unsupported Approve with Guarded.
        assert_eq!(
            launcher::view_tests::shown_draft(cx).agent.permissions,
            launcher::draft::remembered_permission(Some(mode))
        );
        chord(cx);
        assert!(creates(&mut helm, cx).is_empty());
        let shown = launcher::view_tests::shown_draft(cx);
        assert_eq!(shown.host, Some(destination.0));
        assert_eq!(shown.folder.value(), destination.2);
        assert_eq!(shown.agent.permissions, Some(permission));
        assert_eq!(shown.agent.wrapper, wrapper);
        keys(cx, "escape");

        for origin in [
            Origin::TemplateList,
            Origin::Sequence,
            Origin::Mark,
            Origin::NumberKey,
            Origin::Switcher,
        ] {
            assert!(!any_open(cx), "{origin:?} starts on the page");
            assert_eq!(
                cx.update(|_, cx| local_state::selected(cx)).as_deref(),
                Some(key)
            );
            match origin {
                Origin::TemplateList => {
                    keys(cx, crate::actions::TEMPLATE_LIST_CHORD);
                    test_support::click(cx, "quick-switcher-template-fresh");
                }
                Origin::Sequence => keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} f r e s h enter")),
                Origin::Mark => chord(cx),
                Origin::NumberKey => number_key(cx, 1),
                Origin::Switcher => {
                    keys(cx, QUICK_SWITCHER_CHORD);
                    test_support::click(cx, crate::session_list::quick_switcher::QUICK_ROW_ID);
                }
            }
            let (sent, reads) = creates_and_history_reads(&mut helm, cx);
            let [create] = &sent[..] else {
                panic!("{origin:?} expected one create, got {sent:?}");
            };
            assert_eq!(reads, 0, "{origin:?}");
            let body = create.body.as_ref().unwrap();
            assert_eq!(body["host"], 1, "{origin:?}");
            assert_eq!(body["cwd"], "~", "{origin:?}");
            assert_eq!(body["launch"]["harness"], "codex", "{origin:?}");
            assert_eq!(body["launch"]["permissions"], "guarded", "{origin:?}");
            assert!(
                body["launch"]["wrapper_prefix"].is_null(),
                "{origin:?}: {body}"
            );
            assert!(unseen(cx));

            // Refuse the create so each shortcut sees the same last successful launch. Revealing
            // the draft, including refreshing recent setups, must leave the attempted choices alone.
            helm.reply(create.id, 409, Some(json!("test refusal")));
            settle(cx);
            assert!(creates_and_history_reads(&mut helm, cx).0.is_empty());
            let shown = launcher::view_tests::shown_draft(cx);
            assert_eq!(shown.host, Some(1));
            assert_eq!(shown.folder.value(), "~");
            assert!(shown.agent.wrapper.is_empty());
            keys(cx, "escape");
        }
    }
}

/// The catalog can infer Codex before the user finishes an incomplete launch. That inference must
/// not load Codex's remembered wrapper, and showing the draft must not import a recent folder.
#[gpui::test]
fn an_incomplete_shortcut_still_starts_at_home(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    remember_codex(&mut helm, cx, "yolo", "last-wrapper");
    push(
        &mut helm,
        cx,
        templates_with(template(
            "fresh",
            TemplateFields {
                model: Some(Some("gpt-x".into())),
                ..TemplateFields::default()
            },
        )),
    );
    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} 1 enter"));
    let (sent, reads) = creates_and_history_reads(&mut helm, cx);
    assert!(sent.is_empty());
    assert!(reads > 0, "the revealed form refreshed recent setups");
    assert!(banner(cx).is_some());
    let shown = launcher::view_tests::shown_draft(cx);
    assert_eq!(shown.agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(shown.folder.value(), "~");
    assert_eq!(shown.agent.permissions, Some(LaunchPermission::Guarded));
    assert!(shown.agent.wrapper.is_empty());
}

/// The second template replaces the agent and folder. Its omissions must preserve both the
/// explicit YOLO and the first template's wrapper, even across the switch to Codex.
#[gpui::test]
fn an_agent_switch_in_a_sequence_keeps_the_explicit_wrapper(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    remember_codex(&mut helm, cx, "approve", "last-wrapper");
    let first = TemplateFields {
        agent: Some(LaunchHarness::Claude),
        permissions: Some(Some(LaunchPermission::Yolo)),
        wrapper_prefix: Some(Some(vec!["template-wrapper".into()])),
        destination: Some(TemplateDestination::Folder("/srv/first".into())),
        ..fresh_codex()
    };
    let second = TemplateFields {
        destination: Some(TemplateDestination::Folder("/srv/second".into())),
        ..fresh_codex()
    };
    push(
        &mut helm,
        cx,
        templates_with_all(vec![template("first", first), template("second", second)]),
    );
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} f i r s t space s e c o n d enter"),
    );
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("expected one create, got {sent:?}");
    };
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["cwd"], "/srv/second");
    assert_eq!(body["launch"]["harness"], "codex");
    assert_eq!(body["launch"]["permissions"], "yolo");
    assert_eq!(
        body["launch"]["wrapper_prefix"],
        json!(["template-wrapper"])
    );
}

/// An explicit template prefix reaches the submitted launch even though the chord skips New.
#[gpui::test]
fn the_chord_launches_a_templates_wrapper_prefix(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    let wrapped = TemplateFields {
        kind: Some(LauncherKind::Agent),
        agent: Some(LaunchHarness::Codex),
        wrapper_prefix: Some(Some(vec!["env".into(), "A=1".into()])),
        ..TemplateFields::default()
    };
    push(&mut helm, cx, templates_with(template("wrapped", wrapped)));
    push(&mut helm, cx, marked(Some("wrapped")));
    chord(cx);
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    assert_eq!(
        create.body.clone().unwrap_or_default()["launch"]["wrapper_prefix"],
        json!(["env", "A=1"])
    );
    assert!(unseen(cx), "a quick launch New never showed");
}

/// R-KP0KP: Enter launches a complete sequence directly when no permission escalates,
/// even if one template alone is incomplete (the old "launch sequence stacks a number
/// template and bolt without showing New"; the pieces are `sequence_tests` and `a_sequences_enter_launches_unseen`).
/// Specified: with key 1 on `partial` (a folder only) and ⚡ on `go`, the prefix, 1, the ⚡ chord and Enter send one
/// create of `true` in `/srv/partial`, unseen.
#[gpui::test]
fn a_sequence_of_a_partial_key_and_the_mark_launches_the_stacked_setup(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(Some("go"), &[("1", "partial")]));
    keys(
        cx,
        &format!("{SEQUENCE_PREFIX_CHORD} 1 {QUICK_LAUNCH_CHORD} enter"),
    );
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    let body = create.body.clone().unwrap_or_default();
    assert_eq!(body["cwd"], json!("/srv/partial"), "partial's folder");
    assert_eq!(body["command"]["command"], json!("true"), "go's command");
    assert!(!any_open(cx) && unseen(cx), "launched without showing New");
}

/// The old "a template shortcut preserves editor focus when clearing a quick-launch YOLO question": a press that
/// applies a template to the draft the question was about takes the question away (it would answer for another launch),
/// and must not also move the user's focus or drop their selection, since applying by shortcut "leaves focus and search
/// text alone" (R-ESBSE). Specified: the chord's launch of `yolo-named` (YOLO, with the session name `keep this name`)
/// refused for YOLO; with the question up, focus put in the Name field and its whole text selected, and the question
/// still up, key 1 (`partial`) applies the folder, the question goes, and the Name field keeps focus, its text and the
/// selection over all of it (typing then replaces the whole name).
#[gpui::test]
fn a_shortcut_clearing_the_yolo_question_keeps_focus_and_selection(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    let named = TemplateFields {
        yolo: Some(true),
        name: Some("keep this name".into()),
        ..runs_true()
    };
    push(&mut helm, cx, templates_with(template("yolo-named", named)));
    push(
        &mut helm,
        cx,
        bound(Some("yolo-named"), &[("1", "partial")]),
    );
    chord(cx);
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    refuse_for_yolo(&mut helm, cx, create.id);
    assert!(
        label(cx, "yolo-reason").is_some(),
        "the premise: the question is up"
    );
    test_support::click(cx, "launcher-name");
    cx.update(|window, cx| {
        window.dispatch_action(crate::components::EditCommand::SelectAll.action(), cx)
    });
    settle(cx);
    assert_eq!(
        crate::launcher::view_tests::shown_name_focus_and_selection(cx),
        (true, true),
        "the premise: the name is focused and selected"
    );
    assert!(
        label(cx, "yolo-reason").is_some(),
        "the premise: the click and the selection left the question up"
    );
    number_key(cx, 1);
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).folder.value(),
        "/srv/partial",
        "the template applied"
    );
    assert_eq!(label(cx, "yolo-reason"), None, "the question went");
    assert_eq!(
        crate::launcher::view_tests::shown_name_focus_and_selection(cx),
        (true, true),
        "focus and a selection stayed in the Name field"
    );
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).name.value(),
        "keep this name",
        "the name is unchanged"
    );
    // Typing replaces exactly the selection, so a whole name replaced by one letter shows the selection still covered
    // all of it.
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).name.value(),
        "x",
        "the selection still covered the whole name"
    );
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
}

/// R-ESBSE and R-VYHXV: when a shortcut's edits remove the control that holds focus, "focus returns to the launcher's
/// search, so typing continues there". Left to the coordinator's general recovery (R-KR9GC), focus would land on
/// whichever launcher control was drawn closest to the removed one, a place the user never chose and that changes with
/// the layout. Specified: `yolo-go`'s quick launch refused for YOLO brings the launcher back with its question, focus
/// on the question's Cancel; key 1 (`partial`) applies the folder, which retires the question and so removes Cancel;
/// focus is then in the launcher's search, whose text is still empty, and nothing launched.
#[gpui::test]
fn a_shortcut_removing_the_focused_control_moves_focus_to_the_search(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, with_yolo_go());
    push(&mut helm, cx, bound(Some("yolo-go"), &[("1", "partial")]));
    chord(cx);
    let sent = creates(&mut helm, cx);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    refuse_for_yolo(&mut helm, cx, create.id);
    // Checks focus on the question's Cancel, among the rest of the question.
    the_yolo_question_is_up(cx);
    number_key(cx, 1);
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).folder.value(),
        "/srv/partial",
        "the template applied"
    );
    assert_eq!(
        label(cx, "yolo-reason"),
        None,
        "the question, and its focused Cancel, went"
    );
    let (search_focused, search_text) =
        crate::launcher::view_tests::shown_search_focus_and_text(cx);
    assert!(
        search_focused,
        "focus went to the search, not to the control closest to Cancel (focused: {:?})",
        focused_id(cx)
    );
    assert_eq!(search_text, "", "the search text was left alone");
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
}

/// Why this matters: the permission warning comes and goes by itself around a control the user may be on. If focus went
/// elsewhere then, their next Enter would choose something they were not looking at (R-1AA63). A shortcut would send it
/// to the search box although the option it was on is still there (R-ESBSE).
///
/// Specified: in New on Codex with Guarded chosen, focus is on YOLO, which is not chosen. Key 1 applies a template for
/// OpenCode, which cannot run Guarded, so the warning shows. It runs out. Key 2 applies one for Codex with Guarded, and
/// key 1 brings the warning back. Key 2 takes it away again while it shows. YOLO is offered throughout, and it has
/// focus after every step, under the same handle: a new one would mean that focus was lost and found again. Nothing is
/// launched.
#[gpui::test]
fn a_permission_option_keeps_focus_while_the_warning_comes_and_goes(cx: &mut TestAppContext) {
    use crate::launcher::escalation_tests::banner as warning;

    const YOLO: &str = "launcher-permissions-YOLO";
    let (mut helm, cx) = window(cx, None);
    let guarded = TemplateFields {
        agent: Some(LaunchHarness::Codex),
        permissions: Some(Some(LaunchPermission::Guarded)),
        ..TemplateFields::default()
    };
    let opencode = TemplateFields {
        agent: Some(LaunchHarness::OpenCode),
        ..TemplateFields::default()
    };
    push(
        &mut helm,
        cx,
        templates_with_all(vec![
            template("guarded", guarded),
            template("opencode", opencode),
        ]),
    );
    push(
        &mut helm,
        cx,
        bound(None, &[("1", "opencode"), ("2", "guarded")]),
    );
    open_with_the_catalog_read(&mut helm, cx, codex_draft(), &json!({}));
    launcher::view_tests::click_in_body(cx, "launcher-permissions-Guarded");
    keys(cx, "tab");
    let held = cx.update(|window, cx| window.focused(cx));

    let steps: [(&str, Press, bool); 6] = [
        ("the start", |_| (), false),
        ("a warning", |cx| number_key(cx, 1), true),
        (
            "its time runs out",
            |cx| test_support::advance(cx, Duration::from_secs(9)),
            false,
        ),
        ("back to Guarded", |cx| number_key(cx, 2), false),
        ("another warning", |cx| number_key(cx, 1), true),
        ("taken away", |cx| number_key(cx, 2), false),
    ];
    for (step, act, warned) in steps {
        act(cx);
        assert!(creates(&mut helm, cx).is_empty(), "{step}");
        assert_eq!(warning(cx).is_some(), warned, "{step}: the premise");
        assert_eq!(focused_id(cx).as_deref(), Some(YOLO), "{step}");
        assert!(cx.update(|window, cx| window.focused(cx)) == held, "{step}");
    }
}

/// R-DBAH9: "Outside the launcher an unbound number key opens Templates with a binding hint", and a key bound to a name
/// no template has is as unusable (the old dispatcher fell back to the hint for both). A key that did nothing would
/// leave the user guessing how to give it a template. Specified: with 1 on `deleted` and 0 unbound, each key sends no
/// create and opens Templates with the number-key hint.
#[gpui::test]
fn an_unbound_number_key_opens_templates_with_its_hint(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(None, &[("1", "deleted")]));
    for digit in [0, 1] {
        assert!(!any_open(cx), "{digit}: the premise: nothing is open");
        number_key(cx, digit);
        assert!(
            creates(&mut helm, cx).is_empty(),
            "{digit}: nothing launched"
        );
        assert!(
            label(cx, "templates-hint").unwrap().starts_with(&format!(
                "No template is assigned to {}. Use the key button next to ⚡",
                super::number_key_name(&digit.to_string())
            )),
            "{digit}: Templates with its hint"
        );
        keys(cx, "escape");
    }
}

/// R-S53ZM: "Any template can hold a number key, even a partial one", and "Pressing such a key alone opens New with the
/// template applied and a prominent alert banner below the launcher actions, explaining that the template cannot launch
/// on its own and how to combine it with the sequence prefix. The banner goes about six seconds after application
/// finishes". Counting from the press instead would let a slow catalog read spend the time the banner is there to be
/// read in. Specified: with 1 on `partial` and the catalog read left unanswered for longer than the banner lasts,
/// nothing is drawn; once it answers, New shows the folder and the banner naming `partial` and the prefix, sends no
/// create, keeps the banner until just before six seconds have passed, and drops it at six, New staying open.
#[gpui::test]
fn a_partial_number_key_opens_new_with_the_prefix_banner_for_six_seconds(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(None, &[("1", "partial")]));
    number_key(cx, 1);
    test_support::advance(cx, BANNER_SHOWS_FOR + Duration::from_secs(1));
    assert!(!any_open(cx), "the premise: the catalog read is still out");
    // This answers the catalog read, the templates apply, and the banner's six seconds start now.
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(partial_applied(cx), "New, with the template applied");
    let expected = format!(
        "partial can't launch on its own. Fill in the remaining fields above, or press {SEQUENCE_PREFIX_NAME} to \
         combine it with other templates."
    );
    assert_eq!(banner(cx), Some(expected));
    test_support::advance(cx, BANNER_SHOWS_FOR - Duration::from_millis(100));
    assert!(
        banner(cx).is_some(),
        "the banner is still there just before six seconds"
    );
    test_support::advance(cx, Duration::from_millis(100));
    assert_eq!(banner(cx), None, "and gone at six");
    assert!(partial_applied(cx), "New stayed, with its draft");
}

/// The rest of the old "model-only number key opens New with a temporary composition explanation". R-S53ZM has the
/// banner go "when the user starts editing": reading it is not an edit, so a click on it must leave it up, while a
/// choice made with a button is an edit as much as typing is. Specified: with 1 on `model-only`, key 1 opens New with
/// the number key's banner; a click on the banner leaves it, and a click on the Command tab takes it away, New
/// staying open.
#[gpui::test]
fn a_click_on_the_banner_keeps_it_and_a_tab_choice_takes_it_away(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(None, &[("1", "model-only")]));
    number_key(cx, 1);
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(
        banner(cx).is_some_and(|shown| shown.starts_with("model-only can't launch on its own")),
        "the premise: New with the number key's banner"
    );
    test_support::click(cx, "launcher-banner");
    assert!(banner(cx).is_some(), "reading the banner is not an edit");
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).tab,
        crate::launcher::draft::Tab::Agent,
        "the premise: the Command tab is a change"
    );
    test_support::click(cx, "launcher-tabs-Command");
    assert_eq!(banner(cx), None, "a button choice is an edit");
    assert!(any_open(cx), "New stays");
}

/// R-Q0EMW: a number key "applies it to an open session launcher draft under the same focus, ordering and refusal rules
/// as the ⚡ chord", and a partial template there needs no banner, since the user is already completing the draft;
/// launching from there would discard what they were preparing. Specified: with New open, 1 on `partial` and 2 on
/// `nowhere`, 1 puts the folder in the draft and says nothing; 2 shows its refusal, leaves the folder and applies none
/// of its own fields; 3, unbound, refuses there by its key without opening Templates; nothing is sent and New stays
/// open.
#[gpui::test]
fn number_keys_apply_to_the_open_launcher(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(
        &mut helm,
        cx,
        bound(None, &[("1", "partial"), ("2", "nowhere")]),
    );
    open_new(&mut helm, cx);
    number_key(cx, 1);
    assert!(partial_applied(cx), "partial applied");
    assert_eq!((banner(cx), note(cx)), (None, None), "and said nothing");

    number_key(cx, 2);
    let shown = note(cx).expect("nowhere refused");
    assert!(shown.contains("nowhere"), "{shown:?}");
    assert!(
        partial_applied(cx),
        "the refused press left partial's folder"
    );
    assert_nothing_of_nowhere_applied(cx);

    number_key(cx, 3);
    assert_eq!(
        note(cx),
        Some(format!(
            "No template is assigned to {}",
            super::number_key_name("3")
        ))
    );
    assert!(
        !text(cx).contains("Use the key button next to ⚡"),
        "Templates did not open"
    );
    assert!(creates(&mut helm, cx).is_empty(), "nothing was launched");
    assert!(any_open(cx), "Launch is left to the user");
}

// ---- Save as template's panel ----------------------------------------------------------------------------------------

/// Save as template captures the draft when the panel opens. A shortcut that edited the draft
/// underneath the panel could later launch something the user did not see while saving (R-Y78T9).
/// Specified: with New open and Save as template's panel open, focus in its name field, the ⚡ chord and number key 1
/// (both on `partial`) leave the draft without `partial`'s folder and send nothing; with the templates then unavailable,
/// the chord says nothing either; the sequence prefix's action arms no sequence, from the panel's name field and, after
/// a click into New's folder field that leaves the panel open, from there.
#[gpui::test]
fn template_shortcuts_change_nothing_while_save_as_template_is_open(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("partial"));
    push(&mut helm, cx, bound(Some("partial"), &[("1", "partial")]));
    open_new(&mut helm, cx);
    test_support::click(cx, "launcher-save-template");
    assert!(panel_open(cx), "the premise: the panel is open");
    assert!(
        panel_name_focused(cx),
        "the premise: focus starts in the panel's name field"
    );
    chord(cx);
    number_key(cx, 1);
    assert!(creates(&mut helm, cx).is_empty(), "nothing was sent");
    assert!(!partial_applied(cx), "the draft is unchanged");
    push(
        &mut helm,
        cx,
        templates(Availability::Unavailable {
            error: "busy".into(),
        }),
    );
    chord(cx);
    assert_eq!(note(cx), None, "an unavailable read is not said either");
    push(&mut helm, cx, templates(Availability::Available));

    let armed = |cx: &mut VisualTestContext| cx.update(|_, cx| super::armed::is_armed(cx));
    let begin = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.dispatch_action(Box::new(crate::actions::BeginSequence), cx));
        settle(cx);
    };
    begin(cx);
    assert!(
        !armed(cx),
        "from the panel's name field the prefix arms nothing"
    );
    test_support::click(cx, "launcher-folder-row");
    assert!(
        crate::launcher::view_tests::focused(cx, crate::launcher::view_tests::Field::Folder),
        "the premise: the click landed in the folder field"
    );
    assert!(panel_open(cx), "the premise: the panel is still open");
    keys(cx, SEQUENCE_PREFIX_CHORD);
    begin(cx);
    assert!(!armed(cx), "nor from New's folder field");
}

/// Whether Save as template's panel is drawn in the open launcher.
fn panel_open(cx: &mut VisualTestContext) -> bool {
    text(cx).contains("Choose what to include in this template")
}

/// Save as template captures the draft as it opens, so opened beside a waiting template it would save a setup without
/// it (R-4VP47, R-B589R). Specified, in New with its catalog read unanswered and `partial` picked: Save as template
/// opens no panel and says to wait for the model list; once the read answers the template is in the draft, the line is
/// gone, and the panel opens. A template that is then refused takes the line away too.
#[gpui::test]
fn save_as_template_waits_for_a_picked_template(cx: &mut TestAppContext) {
    const WAIT_TO_SAVE: &str = "Wait for the model list to load before saving a template";
    for (template, applied) in [("partial", true), ("nowhere", false)] {
        let mut app = cx.new_app();
        let (mut helm, cx) = window(&mut app, Some(template));
        open_complete_draft(cx);
        chord(cx);
        test_support::click(cx, "launcher-save-template");
        assert!(!panel_open(cx), "{template}: no panel over a waiting press");
        assert!(text(cx).contains(WAIT_TO_SAVE), "{template}: it says why");
        assert!(creates(&mut helm, cx).is_empty(), "nothing was sent");
        assert_eq!(partial_applied(cx), applied, "{template}");
        assert!(
            !text(cx).contains(WAIT_TO_SAVE),
            "{template}: the wait is over"
        );
        test_support::click(cx, "launcher-save-template");
        assert!(panel_open(cx), "{template}: the panel opens now");
    }
}

// ---- Bindings that cannot be read ------------------------------------------------------------------------------------

/// The preferences collection as the helm pushes it when it cannot read them: unavailable, with `error` as its words,
/// and no entries, so the store keeps the last preferences it had (stale, not cleared).
pub(super) fn unreadable(error: &str) -> CollectionState {
    CollectionState {
        collection: Collection::Preferences,
        meta: CollectionMeta {
            availability: Availability::Unavailable {
                error: error.into(),
            },
            ..meta(&[farhelm_proto::ui_channel::PREFERENCES_KEY])
        },
        entries: Vec::new(),
    }
}

/// One thing a test does to the window: usually a template shortcut press, the ⚡ chord or one number key.
type Press = fn(&mut VisualTestContext);

/// The real main view over a fake helm that has pushed no preferences at all: the sessions, hosts and templates of
/// [`window`], but no ⚡ mark or number keys, known or unknown.
pub(super) fn window_without_preferences(
    cx: &mut TestAppContext,
) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, _connection) = started(cx);
    helm.connect(vec![
        listing(&[], &[]),
        fixture_hosts(&[0, 1]),
        templates(Availability::Available),
    ]);
    cx.run_until_parked();
    let (_, window) = test_support::open_view(cx, MainView::new);
    settle(window);
    (helm, window)
}

/// The old app read the preferences afresh for every press and refused when the read failed ("Couldn't prepare quick
/// launch:" with its words). Acting on the bindings the store last held instead launches whatever they named before
/// the helm lost them, and acting on none opens Templates to mark a template that may already be marked. Specified:
/// with ⚡ and key 1 on `go` and then the preferences unavailable ("database is locked"), the chord and key 1 each
/// send no create, open no Templates, and open New with "Not launched. Couldn't prepare quick launch: database is
/// locked", on the helm's own host. A history refresh in the revealed launcher must preserve both the refusal
/// and the home folder chosen for this press.
#[gpui::test]
fn unreadable_bindings_refuse_the_chord_and_number_keys_on_the_page(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(Some("go"), &[("1", "go")]));
    push(&mut helm, cx, unreadable("database is locked"));
    let presses: [(&str, Press); 2] = [("chord", chord), ("key 1", |cx| number_key(cx, 1))];
    for (what, press) in presses {
        assert!(!any_open(cx), "{what}: the premise: nothing is open");
        press(cx);
        let error = Some("Not launched. Couldn't prepare quick launch: database is locked");
        assert_eq!(note(cx).as_deref(), error, "{what}");
        let shown = crate::launcher::view_tests::shown_draft(cx);
        assert_eq!(shown.host, Some(1), "{what}: on host1");
        assert_eq!(shown.folder.value(), "~");
        let (sent, history_reads) = creates_and_history_reads(&mut helm, cx);
        assert!(sent.is_empty(), "{what}: nothing launched");
        assert!(history_reads >= 1, "{what}: the premise: a history read");
        assert_eq!(
            crate::launcher::view_tests::shown_draft(cx).folder.value(),
            "~"
        );
        assert_eq!(note(cx).as_deref(), error, "{what}: the error survived it");
        assert!(
            !text(cx).contains("Mark a template with ⚡"),
            "{what}: Templates did not open"
        );
        keys(cx, "escape");
    }
}

/// Before the preferences have arrived the store holds no bindings, and an empty mark is no evidence that nothing is
/// marked: opening Templates with the ⚡ hint would tell the user to mark a template that may hold ⚡ already.
/// Specified: over a helm that pushed no preferences, the chord sends no create and opens New with "Not launched.
/// Couldn't prepare quick launch: the shortcut bindings have not arrived yet", not Templates.
#[gpui::test]
fn bindings_that_never_arrived_refuse_the_chord_on_the_page(cx: &mut TestAppContext) {
    let (mut helm, cx) = window_without_preferences(cx);
    chord(cx);
    assert!(creates(&mut helm, cx).is_empty(), "nothing launched");
    assert_eq!(
        note(cx).as_deref(),
        Some("Not launched. Couldn't prepare quick launch: shortcuts are still loading")
    );
    assert!(
        !text(cx).contains("Mark a template with ⚡"),
        "Templates did not open"
    );
}

/// In the open launcher a press with unknown bindings must change nothing, like any refused press there, and say why
/// where the launcher says a shortcut's refusal; the old launcher said "Couldn't load templates:" with the failed
/// read's words, since it read the preferences and the templates as one step. Specified: with ⚡ and key 1 on
/// `partial` and then the preferences unavailable ("database is locked"), the chord and key 1, each in a New of its
/// own that says nothing when it opens, show "Couldn't load templates: database is locked", leave the draft without
/// `partial`'s folder, and send nothing.
#[gpui::test]
fn unreadable_bindings_refuse_a_press_in_the_launcher(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(Some("partial"), &[("1", "partial")]));
    push(&mut helm, cx, unreadable("database is locked"));
    let presses: [(&str, Press); 2] = [("chord", chord), ("key 1", |cx| number_key(cx, 1))];
    for (what, press) in presses {
        // A fresh New for each press, so the note read below is this press's and not one an earlier press left.
        open_new(&mut helm, cx);
        press(cx);
        assert_eq!(
            note(cx).as_deref(),
            Some("Couldn't load templates: database is locked"),
            "{what}"
        );
        assert!(!partial_applied(cx), "{what}: the draft is unchanged");
        assert!(
            creates(&mut helm, cx).is_empty(),
            "{what}: nothing was launched"
        );
        assert!(any_open(cx), "{what}: the launcher stays open");
        keys(cx, "escape");
        assert!(!any_open(cx), "{what}: the premise: Escape closed New");
    }
}

/// A sequence copies the bindings when its prefix is accepted, so a copy taken while they could not be read cannot say
/// what its number keys and ⚡ name; resolving through it would call a bound key unbound. A sequence of words names its
/// templates itself and reads no binding, so refusing it too would refuse more than the failure explains. Specified:
/// with key 1 on `go` and then the preferences unavailable ("database is locked"), the prefix, 1 and Enter send no
/// create and open New with "Not launched. Couldn't prepare quick launch: database is locked"; once that New is closed,
/// the prefix, `go` and Enter send one create.
#[gpui::test]
fn a_sequence_on_unreadable_bindings_refuses_its_keys_but_not_its_words(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, None);
    push(&mut helm, cx, bound(None, &[("1", "go")]));
    push(&mut helm, cx, unreadable("database is locked"));
    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} 1 enter"));
    assert!(creates(&mut helm, cx).is_empty(), "key 1: nothing launched");
    assert_eq!(
        note(cx).as_deref(),
        Some("Not launched. Couldn't prepare quick launch: database is locked")
    );
    keys(cx, "escape");
    assert!(!any_open(cx), "the premise: New closed");

    keys(cx, &format!("{SEQUENCE_PREFIX_CHORD} g o enter"));
    assert_eq!(creates(&mut helm, cx).len(), 1, "`go` launched by its word");
}

// ---- Quick launch into a managed checkout ----------------------------------------------------------------------------

/// The helm's route for a managed checkout's preview.
const PREVIEW: &str = "/api/github-checkout-preview";
/// Keep an older supervisor's wording here. Templates must still advance
/// the name when the host does not include the occupied path.
const TAKEN: &str = "a directory with that checkout name already exists; choose another title";
/// The helm's words refusing a create whose preview another create took meanwhile.
const LOST: &str =
    "the checkout preview is no longer current; obtain a new preview before resubmitting";

/// The helm's ready preview of a checkout of `acme/bar` in `/work/<basename>`, from host1's installation.
fn ready(basename: &str) -> serde_json::Value {
    json!({
        "canonical_root": "/work", "basename": basename, "cwd": format!("/work/{basename}"),
        "config_revision": 3, "host": "1", "incarnation": 4, "installation_identity": "identity1",
    })
}

/// Add `repo-go` to the helm's templates: the `go` command into a managed checkout of `acme/bar`, with the session name
/// `base` as a template base name.
fn push_repo_template(helm: &mut FakeHelm, cx: &mut VisualTestContext, base: &str) {
    let mut all = templates(Availability::Available);
    let repo_go = template(
        "repo-go",
        TemplateFields {
            destination: Some(TemplateDestination::Github("acme/bar".into())),
            name: Some(base.to_owned()),
            ..runs_true()
        },
    );
    all.meta.order.push(repo_go.name.clone());
    all.entries.push(KeyedEntry {
        key: repo_go.name.clone(),
        value: serde_json::to_value(&repo_go).unwrap(),
    });
    push(helm, cx, all);
}

/// What one round of a checkout quick launch's traffic does with each preview, by the name it asks for: answer it
/// ready, answer it taken, or hold it.
type PreviewAnswer = fn(&str, usize) -> Option<(u16, serde_json::Value)>;

/// Run the window's traffic for `rounds` rounds: each preview answered as `answer` says for its title and how many
/// previews of that title came before, each create collected unanswered, everything else answered plainly (the catalog
/// with [`catalog`]) while no preview is held. `between` runs after each round with the titles and creates so far, and
/// ends the run by returning `true`. Returns the preview titles in order and the creates.
fn run_checkout_traffic(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    rounds: usize,
    answer: PreviewAnswer,
    mut between: impl FnMut(&mut FakeHelm, &mut VisualTestContext, &[String], &[FakeCommand]) -> bool,
) -> (Vec<String>, Vec<FakeCommand>) {
    let mut titles: Vec<String> = Vec::new();
    let mut created = Vec::new();
    let mut holding = false;
    for _ in 0..rounds {
        cx.run_until_parked();
        for command in helm.commands() {
            if command.path == PREVIEW {
                let title = command.body.as_ref().unwrap()["title"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned();
                let before = titles.iter().filter(|seen| **seen == title).count();
                titles.push(title.clone());
                match answer(&title, before) {
                    Some((status, body)) if !holding => helm.reply(command.id, status, Some(body)),
                    _ => holding = true,
                }
            } else if command.path == "/api/sessions" {
                created.push(command);
            } else if !holding {
                let body = command.path.ends_with("launch-catalog").then(catalog);
                helm.reply(command.id, 200, body);
            }
        }
        settle(cx);
        if between(helm, cx, &titles, &created) {
            break;
        }
    }
    (titles, created)
}

/// ⚡ on `repo-go` named by the base `review`, with the preview of `review` answered taken and `review-2` ready: the
/// previews it asked for and its one create, nothing shown at any point. `press` runs once, after the round that asked
/// for the preview of `review-2`.
fn numbered_quick_launch(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    mut press: impl FnMut(&mut VisualTestContext),
) -> FakeCommand {
    push_repo_template(helm, cx, "review");
    chord(cx);
    let mut pressed = false;
    let (titles, created) = run_checkout_traffic(
        helm,
        cx,
        8,
        |title, _| match title {
            "review" => Some((409, json!(TAKEN))),
            "review-2" => Some((200, ready("bar-review-2"))),
            _ => None,
        },
        |_, cx, titles, created| {
            assert!(!any_open(cx), "nothing is shown while it numbers and waits");
            if !pressed && titles.iter().any(|title| title == "review-2") {
                pressed = true;
                press(cx);
            }
            !created.is_empty()
        },
    );
    assert_eq!(titles, ["review", "review-2"]);
    let [create] = &created[..] else {
        panic!("one create, not {}", created.len());
    };
    let body = create.body.as_ref().unwrap();
    assert_eq!(body["title"], json!("review-2"), "{body}");
    assert_eq!(body["cwd"], json!("/work/bar-review-2"), "{body}");
    create.clone()
}

/// R-M7QSN and R-97RXT: a template base name "uses its first free candidate", and a shortcut "launches without
/// showing the path first"; the old app's case "quick launch numbers a template base name when its checkout is taken",
/// which went on to name the session. A hidden quick launch must follow its own base name's numbering rather than open
/// New. Specified: the preview of `review` answered taken, the launch goes on to preview `review-2` and sends one create
/// titled `review-2` into its folder, nothing shown; its success opens the session with the naming editor over it, as
/// any quick launch New never showed.
#[gpui::test]
fn a_taken_base_name_is_numbered_and_launched_out_of_sight(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("repo-go"));
    let create = numbered_quick_launch(&mut helm, cx, |_| {});
    push(
        &mut helm,
        cx,
        listing(&["n"], &[session("n").title("review-2")]),
    );
    helm.reply(
        create.id,
        200,
        Some(session("n").title("review-2").entry().value),
    );
    settle(cx);
    assert_eq!(
        cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("n")
    );
    assert!(
        any_open(cx),
        "the naming editor opened over the new session"
    );
}

/// R-V4P1S: a result the user moved on from "moves no focus, opens no dialog". Numbering keeps the ⚡
/// press as the launch's moment, so a key pressed after the next candidate's preview went out still counts. Specified:
/// a key pressed once the preview of `review-2` was asked for; the launch still starts `review-2`, and its success says
/// "Started" in the launcher's report instead of opening the session or the naming editor.
#[gpui::test]
fn a_numbered_quick_launch_the_user_moved_on_from_starts_quietly(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("repo-go"));
    let create = numbered_quick_launch(&mut helm, cx, |cx| keys(cx, "x"));
    push(
        &mut helm,
        cx,
        listing(&["n"], &[session("n").title("review-2")]),
    );
    helm.reply(
        create.id,
        200,
        Some(session("n").title("review-2").entry().value),
    );
    settle(cx);
    assert!(
        label(cx, "launch-started-report").is_some(),
        "the success took the moved-on path"
    );
    assert!(!any_open(cx), "and opened nothing");
}

/// The old app's case "quick launch waits for a managed preview and reveals its path race", for a template base name: a
/// create that loses its previewed folder to another one must not quietly try another folder (R-M7QSN: "A lost-race
/// base-name launch obtains a new preview and may advance to a later candidate", but "a lost race needs another Launch
/// click"). Specified: ⚡ on `repo-go` named `review`, its preview of `review` ready and its create refused as never
/// accepted; the refreshed preview of `review` is now taken, and `review-2` ready; the launcher is shown with the
/// helm's words and "Nothing was created" beside `review-2`'s folder, and no second create goes out.
#[gpui::test]
fn a_base_name_quick_launch_that_loses_its_folder_is_shown(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx, Some("repo-go"));
    push_repo_template(&mut helm, cx, "review");
    chord(cx);
    let mut refused = false;
    let (titles, created) = run_checkout_traffic(
        &mut helm,
        cx,
        10,
        |title, before| match (title, before) {
            ("review", 0) => Some((200, ready("bar-review"))),
            ("review", _) => Some((409, json!(TAKEN))),
            ("review-2", _) => Some((200, ready("bar-review-2"))),
            _ => None,
        },
        |helm, _, _, created| {
            if let Some(create) = created.first()
                && !refused
            {
                refused = true;
                helm.reply_marked(
                    create.id,
                    409,
                    vec![farhelm_proto::ui_channel::HelmMarker::CreateUnaccepted],
                    Some(json!(LOST)),
                );
            }
            false
        },
    );
    assert!(refused, "the premise: the create went out and was refused");
    assert_eq!(titles, ["review", "review", "review-2"]);
    assert_eq!(created.len(), 1, "no second create");
    assert!(any_open(cx), "the quick launch is shown");
    let shown = text(cx);
    assert!(
        shown.contains(LOST) && shown.contains("Nothing was created"),
        "{shown}"
    );
    assert!(shown.contains("/work/bar-review-2"), "{shown}");
}
