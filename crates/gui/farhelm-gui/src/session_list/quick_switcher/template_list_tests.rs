//! Tests of the template list, Cmd+J: the quick switcher in its templates-only mode, in the real main view over the
//! helm client's fake, ported from the old app's `template-list-shortcut.spec.ts` at reference commit `24bc0580`.
//!
//! The fleet is the switcher tests' sessions a, b and c, with a open, the helm's own host, and three templates in this
//! order: `redeploy` and `deploy`, which both launch on their own (commands `redeploy-cmd` and `deploy-cmd`), so that a
//! query of `deploy` finds an earlier row containing the exact name, and `partial`, which only sets a folder and so
//! needs more choices. ⚡ and number key 1 are on `deploy`, number key 8 on `partial`. The switcher's own helpers
//! (`super::tests`) read the open list and its rows.
//!
//! What a pick then does inside the dispatcher (the catalog wait, the launch, the banner's expiry) is the templates
//! area's, tested in `templates::dispatch_tests`; these stop at the create sent or New opened.

use farhelm_proto::launcher::{LaunchTemplate, LauncherKind, TemplateDestination, TemplateFields};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionState, KeyedEntry, Preferences,
};
use gpui::{TestAppContext, VisualTestContext};

use super::tests::{
    HOST_CHANGE, Main, creates, drawn_templates, field_focused, refusal, set_query, switcher_drawn,
    type_query,
};
use super::{TEMPLATE_LIST_ROW_HELP, TEMPLATE_ROW_ID};
use crate::actions::{self, QUICK_LAUNCH_CHORD, SEQUENCE_PREFIX_CHORD, TEMPLATE_LIST_CHORD};
use crate::launcher::launch_tests::{HostChange, start_host_change};
use crate::launcher::view_tests::fixture_hosts;
use crate::session_list::host_rail::tests::{hover_help, node, texts_within};
use crate::session_list::tests::{launcher_drawn, listing, preferences_state, session};
use crate::templates::{QUICK_LAUNCH_SHORTCUT_NAME, number_key_name};
use crate::test_support::{
    self, any_open, click, frame, keys, label, open_main, settle, terminal_focused,
};
use crate::{layers, local_state};

/// The chord on this platform (R-2F5EB: Cmd+J on macOS, Ctrl+Shift+J on Linux).
const CHORD: &str = TEMPLATE_LIST_CHORD;

/// The switcher's session read, which the template list must never send.
const READ: &str = "/api/sessions?sort=activity";

// ---- The fleet -----------------------------------------------------------------------------------------------------

/// A command launch of `command`, answered not YOLO, which launches on its own.
fn runs(command: &str) -> TemplateFields {
    TemplateFields {
        kind: Some(LauncherKind::Command),
        command: Some(command.into()),
        yolo: Some(false),
        ..TemplateFields::default()
    }
}

/// The templates collection of `templates`, in that order, as the helm pushes it.
fn collection(templates: &[LaunchTemplate]) -> CollectionState {
    let names: Vec<&str> = templates
        .iter()
        .map(|template| template.name.as_str())
        .collect();
    CollectionState {
        collection: Collection::Templates,
        meta: test_support::meta(&names),
        entries: templates
            .iter()
            .map(|template| KeyedEntry {
                key: template.name.clone(),
                value: serde_json::to_value(template).unwrap(),
            })
            .collect(),
    }
}

/// The module docs' templates: `redeploy`, `deploy` and `partial`.
fn templates() -> Vec<LaunchTemplate> {
    vec![
        LaunchTemplate {
            name: "redeploy".into(),
            fields: runs("redeploy-cmd"),
        },
        LaunchTemplate {
            name: "deploy".into(),
            fields: runs("deploy-cmd"),
        },
        LaunchTemplate {
            name: "partial".into(),
            fields: TemplateFields {
                destination: Some(TemplateDestination::Folder("/srv/partial".into())),
                ..TemplateFields::default()
            },
        },
    ]
}

/// The module docs' fleet: sessions a, b and c with a the last visited, the helm's own host, the templates, ⚡ and
/// number key 1 on `deploy`, number key 8 on `partial`.
fn fleet() -> Vec<CollectionState> {
    vec![
        listing(
            &["a", "b", "c"],
            &[session("a"), session("b"), session("c")],
        ),
        preferences_state(Preferences {
            visit_history: vec!["a".into()],
            quick_launch_template: Some("deploy".into()),
            template_shortcuts: [("1", "deploy"), ("8", "partial")]
                .into_iter()
                .map(|(key, name)| (key.to_owned(), name.to_owned()))
                .collect(),
            welcome_seen: Some(true),
            ..Preferences::default()
        }),
        fixture_hosts(&[0]),
        collection(&templates()),
    ]
}

/// Push `templates` as the helm pushes a change to the collection: the order its meta gives, `removed` taken out.
fn push_templates(main: &mut Main<'_>, templates: &[LaunchTemplate], removed: &[&str]) {
    let state = collection(templates);
    main.helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: removed.iter().map(|name| (*name).to_owned()).collect(),
    });
    settle(main.cx);
}

/// Push that the helm cannot read the templates right now ("busy"). A failed read deletes nothing (R-YAEY1), so this
/// changes only the availability and the store still holds the rows. [`push_templates`] makes them readable again.
fn push_unreadable(main: &mut Main<'_>) {
    let mut state = collection(&templates());
    state.meta.availability = Availability::Unavailable {
        error: "busy".into(),
    };
    main.helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: Vec::new(),
        remove: Vec::new(),
    });
    settle(main.cx);
    assert_eq!(
        label(main.cx, "quick-switcher-templates-failure").as_deref(),
        Some("Couldn't load templates: busy"),
        "the premise: the templates cannot be listed"
    );
}

impl Main<'_> {
    /// Press the template list's chord, which must open the list without sending the switcher's session read.
    fn open_list(&mut self) {
        keys(self.cx, CHORD);
        assert!(switcher_drawn(self.cx), "the premise: the list opened");
        assert_eq!(
            self.session_reads(),
            0,
            "the template list reads no sessions"
        );
    }

    /// How many session reads the window sent since the last call, every other command answered at once.
    fn session_reads(&mut self) -> usize {
        let mut reads = 0;
        for command in self.helm.commands() {
            if command.path == READ {
                reads += 1;
            } else {
                self.helm.reply(command.id, 200, None);
            }
        }
        reads
    }
}

/// Painted words of one row, so the launch cues cannot be mistaken for the header hints.
fn row_texts(cx: &mut VisualTestContext, name: &str) -> Vec<String> {
    texts_within(&frame(cx), &format!("{TEMPLATE_ROW_ID}{name}"))
        .into_iter()
        .map(|text| text.text.to_string())
        .collect()
}

/// The numeric shortcut chips drawn in the row. Including the ⚡ chord as a possible match catches the old
/// full chord returning beside today's bolt.
fn chips(cx: &mut VisualTestContext, name: &str) -> Vec<String> {
    let chord_prefix = number_key_name("");
    row_texts(cx, name)
        .into_iter()
        .filter(|text| text == QUICK_LAUNCH_SHORTCUT_NAME || text.starts_with(&chord_prefix))
        .collect()
}

/// The command of the one create the window sent since the last call.
fn launched(main: &mut Main<'_>) -> String {
    let sent = creates(main);
    let [create] = &sent[..] else {
        panic!("one create, not {}", sent.len());
    };
    let body = create.body.clone().unwrap_or_default();
    body["command"]["command"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

// ---- Opening -------------------------------------------------------------------------------------------------------

/// R-2F5EB: Cmd+J on macOS, Ctrl+Shift+J on Linux "opens a template-only list when no dialog is open, following the
/// quick switcher's focus, Escape, loading and modal rules", and R-42F0M: rows show the template name and summary, with
/// the bolt or number chip when assigned. A list that mixed in sessions or the New row would let Enter do something
/// other than start a template. Specified: from a's live, focused terminal the chord opens the dialog named "Template
/// launcher" with focus in its field (named "Search templates", showing "Start a template") and sends no session read;
/// it lists redeploy, deploy and partial under "Templates" in the helm's order, redeploy selected, with no session, New
/// or Quick launch row. Help describes either starting a session or opening New. Deploy has the ⚡ mark and number key
/// 1, partial's number key 8 and an "opens New" tag, redeploy's neither. The empty field shows how to quick launch or use
/// number keys, and the footer names Enter's action as "start".
#[gpui::test]
fn the_chord_opens_the_template_list_from_a_terminal(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.terminal_live();
    main.session_reads();

    main.open_list();
    assert!(field_focused(main.cx), "focus starts in the search field");
    let nodes = frame(main.cx);
    assert_eq!(
        node(&nodes, "quick-switcher").and_then(|card| card.label.as_deref()),
        Some("Template launcher")
    );
    assert!(
        nodes
            .iter()
            .any(|node| node.label.as_deref() == Some("Search templates")),
        "the field is named for templates"
    );
    assert_eq!(
        drawn_templates(main.cx),
        (
            vec!["redeploy".into(), "deploy".into(), "partial".into()],
            Some("redeploy".into())
        )
    );
    let shown: Vec<String> = texts_within(&nodes, "quick-switcher")
        .into_iter()
        .map(|text| text.text.to_string())
        .collect();
    assert_eq!(
        label(main.cx, "quick-switcher-summary-partial").as_deref(),
        Some("/srv/partial")
    );
    for words in [
        "Start a template…",
        "TEMPLATES",
        "3",
        "quick launch",
        "number keys",
        "start",
    ] {
        assert!(
            shown.iter().any(|line| line == words),
            "{words:?} in {shown:?}"
        );
    }
    assert!(
        !nodes.iter().any(|node| {
            node.element_id.as_deref().is_some_and(|id| {
                id.starts_with("quick-switcher-row-")
                    || id == super::NEW_ROW_ID
                    || id == super::QUICK_ROW_ID
            })
        }),
        "no session, New or Quick launch row"
    );
    assert_eq!(chips(main.cx, "deploy"), [number_key_name("1")]);
    assert_eq!(chips(main.cx, "partial"), [number_key_name("8")]);
    assert_eq!(chips(main.cx, "redeploy"), Vec::<String>::new());
    assert_eq!(
        node(&nodes, "quick-switcher-bolt-deploy").and_then(|mark| mark.label.as_deref()),
        Some("Quick launch")
    );
    assert!(node(&nodes, "quick-switcher-bolt-partial").is_none());
    assert!(node(&nodes, "quick-switcher-bolt-redeploy").is_none());
    for (name, partial) in [("partial", true), ("deploy", false), ("redeploy", false)] {
        assert_eq!(
            row_texts(main.cx, name)
                .iter()
                .any(|text| text == "opens New"),
            partial,
            "the preparation cue describes {name}'s template"
        );
    }
    assert_eq!(
        hover_help(main.cx, "quick-switcher-template-deploy").as_deref(),
        Some(TEMPLATE_LIST_ROW_HELP)
    );
    assert_eq!(
        hover_help(main.cx, "quick-switcher-template-partial").as_deref(),
        Some(super::TEMPLATE_ROW_HELP)
    );
}

/// R-4TAWW: the chord "does nothing while any modal is open, including New, Clone, Replace with and hidden quick-launch
/// preparation, or before preferences finish loading". The old spec's second case: a list opened over a quick launch
/// being prepared out of sight would take the keyboard from the launch about to start, or let the user start a second
/// one. A dialog is refused by the switcher's shared gate (`a_partial_template_opens_new_with_its_choices_applied`
/// checks it over New); a launcher held out of sight is the template list's own refusal. Specified: with the ⚡ chord's
/// launch of deploy waiting on its catalog read the chord opens no list, and the launch then goes ahead with one create.
#[gpui::test]
fn the_chord_does_nothing_during_a_hidden_preparation(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.session_reads();
    keys(main.cx, QUICK_LAUNCH_CHORD);
    // The helm answers in order, so what came before the catalog read is answered now and the rest once it is.
    let sent = main.helm.commands();
    let catalog = sent
        .iter()
        .position(|command| command.path == "/api/launch-catalog")
        .expect("the premise: the quick launch reads the catalog");
    for command in &sent[..catalog] {
        main.helm.reply(command.id, 200, None);
    }
    keys(main.cx, CHORD);
    assert!(!switcher_drawn(main.cx), "no list over the preparation");
    main.helm
        .reply(sent[catalog].id, 200, Some(serde_json::json!([])));
    for command in &sent[catalog + 1..] {
        main.helm.reply(command.id, 200, None);
    }
    settle(main.cx);
    assert_eq!(launched(&mut main), "deploy-cmd", "the launch went ahead");
}

/// While a refused New form waits for the user, every pick in the list would only bring that form back, so the list
/// stays closed (R-BSNBS). The chord did nothing then, even once the only notice that says why was dismissed (R-G2CDR).
/// Specified: with the notice dismissed the chord opens no list and brings the form back with its draft and error; once
/// that is closed, the chord opens the list.
#[gpui::test]
fn the_chord_brings_back_a_waiting_new_form(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    crate::launcher::entry_tests::a_new_form_waits(&mut main.helm, main.cx);
    click(main.cx, "notice-dismiss-LaunchNotStarted");
    keys(main.cx, CHORD);
    assert!(!switcher_drawn(main.cx), "no list");
    crate::launcher::entry_tests::assert_new_form_is_back(main.cx);
    keys(main.cx, "escape");
    main.session_reads();
    main.open_list();
}

// ---- Choosing and starting -----------------------------------------------------------------------------------------

/// Typing a whole name picks it over an earlier substring (R-PZRJ5). Arrows can override
/// that choice until the next edit. The list also starts from an armed sequence, as the old case did: the
/// sequence pill is not a modal, and the chord ends the sequence and still opens the list. Specified: with the prefix
/// and `2` typed, the chord opens the list and the sequence is no longer armed; `deploy` lists redeploy then deploy
/// with deploy selected; Up selects redeploy and Down deploy again; after Up, retyping the last letter selects deploy
/// again; `Deploy`, which no name equals, selects redeploy; `deploy` again selects deploy; Enter closes the list and
/// sends one create of deploy's command with no dialog open and focus back in a's terminal.
#[gpui::test]
fn an_exact_name_is_started_over_an_earlier_match_until_the_arrows_move(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.terminal_live();
    main.session_reads();
    keys(main.cx, &format!("{SEQUENCE_PREFIX_CHORD} 2"));
    assert!(
        main.cx.update(|_, cx| actions::key_capture_armed(cx)),
        "the premise: a sequence is armed"
    );
    main.open_list();
    assert!(
        !main.cx.update(|_, cx| actions::key_capture_armed(cx)),
        "the chord ended the sequence"
    );

    type_query(main.cx, "deploy");
    assert_eq!(
        drawn_templates(main.cx),
        (
            vec!["redeploy".into(), "deploy".into()],
            Some("deploy".into())
        )
    );
    keys(main.cx, "up");
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some("redeploy"));
    keys(main.cx, "down");
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some("deploy"));
    keys(main.cx, "up backspace y");
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("deploy"),
        "an edit gives the exact name back its preference"
    );
    set_query(main.cx, "Deploy");
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("redeploy"),
        "the exact name is matched case-sensitively"
    );
    set_query(main.cx, "deploy");
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some("deploy"));

    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx), "the list closed");
    assert_eq!(launched(&mut main), "deploy-cmd");
    assert!(!any_open(main.cx), "the launch was unseen");
    assert!(terminal_focused(main.cx), "focus stayed in a's terminal");
}

/// An empty catalog offers a way to create the first template in both searches. The link must never take Enter
/// from the search field, and opening Templates through it must preserve the original terminal as the opener.
#[gpui::test]
fn an_empty_catalog_offers_open_templates_without_taking_enter(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.terminal_live();
    push_templates(&mut main, &[], &["redeploy", "deploy", "partial"]);
    for chord in [CHORD, actions::QUICK_SWITCHER_CHORD] {
        assert!(terminal_focused(main.cx));
        keys(main.cx, chord);
        assert!(field_focused(main.cx));
        if chord == actions::QUICK_SWITCHER_CHORD {
            set_query(main.cx, "tl:deploy");
        }
        assert_eq!(drawn_templates(main.cx), (Vec::new(), None));
        assert_eq!(
            label(main.cx, "quick-switcher-templates-empty").as_deref(),
            Some("No templates yet")
        );
        let link = "quick-switcher-open-templates";
        assert_eq!(label(main.cx, link).as_deref(), Some("Open Templates"));
        assert!(field_focused(main.cx));
        keys(main.cx, "enter");
        assert!(switcher_drawn(main.cx) && field_focused(main.cx));
        assert_eq!(
            hover_help(main.cx, link).as_deref(),
            Some("Open the Templates dialog to create one")
        );
        click(main.cx, link);
        assert!(!switcher_drawn(main.cx));
        assert_eq!(
            test_support::focused_id(main.cx).as_deref(),
            Some("templates-new")
        );
        keys(main.cx, "escape");
        assert!(!any_open(main.cx) && terminal_focused(main.cx));
    }
}

/// The old spec's third case, its first half: "An empty result must leave Enter inert; Escape still returns to the
/// terminal", and R-3Q5QY's switcher rule that a press outside closes it the same way. Starting whatever happened to be
/// first would launch a template the user did not ask for. Specified: from a's focused terminal, `zzz` says "No
/// templates match" with no row selected, and Enter leaves the list open and sends no create; Escape closes it with
/// focus back in the terminal; opened again, a press on b's sidebar row, outside the card, closes it with focus back in
/// the terminal and a still the open session.
#[gpui::test]
fn with_no_match_enter_does_nothing_and_escape_or_a_press_outside_closes(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.terminal_live();
    main.session_reads();
    main.open_list();
    type_query(main.cx, "zzz");
    assert_eq!(drawn_templates(main.cx), (Vec::new(), None));
    assert_eq!(
        label(main.cx, "quick-switcher-templates-empty").as_deref(),
        Some("No templates match")
    );
    assert!(node(&frame(main.cx), "quick-switcher-open-templates").is_none());
    keys(main.cx, "enter");
    assert!(switcher_drawn(main.cx), "Enter left the list open");
    assert!(creates(&mut main).is_empty(), "and launched nothing");
    keys(main.cx, "escape");
    assert!(!any_open(main.cx));
    assert!(terminal_focused(main.cx), "Escape gave focus back");

    main.open_list();
    let card = test_support::bounds(main.cx, "quick-switcher");
    let row = test_support::bounds(main.cx, "session-row-b");
    let outside = gpui::point(row.left() + gpui::px(8.), row.center().y);
    assert!(
        row.contains(&outside) && !card.contains(&outside),
        "the premise: {outside:?} is on b's row and outside the card {card:?}"
    );
    main.cx.simulate_click(outside, gpui::Modifiers::none());
    settle(main.cx);
    assert!(!any_open(main.cx), "the press closed the list");
    assert!(terminal_focused(main.cx), "and gave focus back");
    assert_eq!(
        main.cx.update(|_, cx| local_state::selected(cx)).as_deref(),
        Some("a")
    );
}

/// The old spec's third case, its second half, and R-EYW5X: a partial template "opens New with its choices applied",
/// with the needs-more-choices banner, which for a list pick does not recommend the sequence prefix (R-4FH5Z: "The
/// banner for an incomplete Cmd+J or quick-switcher pick does not recommend the sequence prefix"). Launching it would
/// only be refused. Specified: `partial` and Enter close the list, send no create, and open New with focus inside it,
/// the template's folder and the banner "partial needs more choices before it can launch. Complete it above." The chord
/// then opens no list over New.
#[gpui::test]
fn a_partial_template_opens_new_with_its_choices_applied(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.session_reads();
    main.open_list();
    type_query(main.cx, "partial");
    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx), "the list closed");
    assert!(creates(&mut main).is_empty(), "nothing launched");
    assert!(launcher_drawn(main.cx), "New opened");
    assert!(
        main.cx
            .update(|window, cx| layers::focus_layer_open(window, cx)),
        "focus is inside New"
    );
    assert_eq!(
        crate::launcher::view_tests::shown_draft(main.cx)
            .folder
            .value(),
        "/srv/partial"
    );
    assert_eq!(
        label(main.cx, "launcher-banner").as_deref(),
        Some("partial needs a few more settings before it can launch. Fill them in above.")
    );
    keys(main.cx, CHORD);
    assert!(!switcher_drawn(main.cx), "no list over New");
}

/// R-2ECM7: a click starts the clicked row as Enter does, and R-84SW3: "All or a host avatar returns to Sessions, as
/// does an accepted quick-switcher pick or New handoff"; the old list's pick went through the list's New, which left
/// the Hosts panel. A launch started from the panel would otherwise leave its new session out of sight. Specified: with
/// the Hosts panel shown, a click on deploy's row (not the selected one) closes the list and sends one create of
/// deploy's command, and the list's column shows in place of the panel.
#[gpui::test]
fn a_click_starts_the_clicked_template_and_leaves_the_hosts_panel(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.session_reads();
    click(main.cx, "hosts-panel-toggle");
    assert!(
        node(&frame(main.cx), "hosts-panel").is_some(),
        "the premise: the Hosts panel shows"
    );
    main.open_list();
    click(main.cx, "quick-switcher-template-deploy");
    assert!(!switcher_drawn(main.cx), "the list closed");
    assert_eq!(launched(&mut main), "deploy-cmd");
    let nodes = frame(main.cx);
    assert!(node(&nodes, "hosts-panel").is_none(), "the panel went");
    assert!(
        node(&nodes, "session-list").is_some(),
        "Sessions shows again"
    );
}

/// The old spec's fourth case: "Enter must not give authority to a template captured before another window removed
/// it" (R-CD1K3: "A pick uses the template currently holding that name (even if edited or recreated since the list
/// opened); a name gone from the catalog shows a preparation error in New"). The rows here follow the helm's pushes
/// while the list is open and a pick launches unseen, so a choice kept by row, or worked out again on each frame, would
/// start a template the user never chose. Specified, deploy's command pushed as `edited-cmd` throughout:
///
/// - with deploy chosen by Down, a template pushed ahead of it leaves deploy chosen;
/// - with `deploy` typed (redeploy also listed), a push deleting deploy leaves redeploy drawn and no row selected, and
///   Down then selects redeploy;
/// - with `deploy` typed while deploy is deleted (redeploy selected), Down chooses the returning deploy and a
///   second push deleting it again leaves no row selected; Enter closes the list, sends no create and opens New saying
///   "Not launched. Template deploy is no longer available";
/// - with `deploy` typed while deploy is deleted, a push that brings deploy back and edits redeploy leaves redeploy
///   selected. Enter must use its new command even though the highlight predates the edit.
#[gpui::test]
fn a_pick_uses_the_template_as_the_store_holds_it_now(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.session_reads();
    main.open_list();
    keys(main.cx, "down");
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("deploy"),
        "the premise"
    );
    let mut edited = templates();
    edited[1].fields = runs("edited-cmd");
    let mut with_alpha = vec![LaunchTemplate {
        name: "alpha".into(),
        fields: runs("alpha-cmd"),
    }];
    with_alpha.extend(edited);
    push_templates(&mut main, &with_alpha, &[]);
    assert_eq!(
        drawn_templates(main.cx),
        (
            vec![
                "alpha".into(),
                "redeploy".into(),
                "deploy".into(),
                "partial".into()
            ],
            Some("deploy".into())
        ),
        "a row pushed ahead did not move the choice"
    );
    keys(main.cx, "escape");

    let mut without_deploy = with_alpha.clone();
    without_deploy.retain(|template| template.name != "deploy");
    main.open_list();
    type_query(main.cx, "deploy");
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("deploy"),
        "the premise"
    );
    push_templates(&mut main, &without_deploy, &["deploy"]);
    assert_eq!(
        drawn_templates(main.cx),
        (vec!["redeploy".into()], None),
        "deploy's row went, and the choice did not move to redeploy"
    );
    keys(main.cx, "down");
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("redeploy"),
        "Down from no row"
    );
    keys(main.cx, "escape");

    main.open_list();
    type_query(main.cx, "deploy");
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("redeploy"),
        "the premise"
    );
    push_templates(&mut main, &with_alpha, &[]);
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some("redeploy"));
    keys(main.cx, "down");
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("deploy"),
        "the user chose the returning name"
    );
    push_templates(&mut main, &without_deploy, &["deploy"]);
    assert_eq!(
        drawn_templates(main.cx),
        (vec!["redeploy".into()], None),
        "deploy stayed chosen"
    );
    keys(main.cx, "enter");
    assert!(!switcher_drawn(main.cx), "the list closed");
    assert!(creates(&mut main).is_empty(), "nothing launched");
    assert_eq!(
        label(main.cx, "launcher-note").as_deref(),
        Some("Not launched. Template deploy is no longer available")
    );
    keys(main.cx, "escape");
    assert!(!any_open(main.cx), "the premise: New closed");

    main.open_list();
    type_query(main.cx, "deploy");
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("redeploy"),
        "the premise"
    );
    with_alpha[1].fields = runs("edited-redeploy-cmd");
    push_templates(&mut main, &with_alpha, &[]);
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some("redeploy"));
    keys(main.cx, "enter");
    assert_eq!(launched(&mut main), "edited-redeploy-cmd");
}

/// R-WN9TW: a read of the templates that fails for a moment must not cost the user their choice. The list then shows
/// the failure in place of the rows, and if it forgot what was chosen, the first template would be highlighted once
/// they returned and a waiting finger on Enter would start it unseen. Specified: with deploy chosen by Down, a failed
/// read draws no row and Enter starts nothing and leaves the list open; when the templates return, deploy is selected
/// and Enter launches it. An edit made during the failure chooses afresh: with `r` typed then, redeploy is selected.
#[gpui::test]
fn a_failed_template_read_keeps_the_choice(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.session_reads();
    main.open_list();
    keys(main.cx, "down");
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("deploy"),
        "the premise"
    );
    push_unreadable(&mut main);
    assert_eq!(drawn_templates(main.cx), (Vec::new(), None));
    keys(main.cx, "enter");
    assert!(switcher_drawn(main.cx), "Enter left the list open");
    assert!(creates(&mut main).is_empty(), "and launched nothing");

    push_templates(&mut main, &templates(), &[]);
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some("deploy"));

    push_unreadable(&mut main);
    type_query(main.cx, "r");
    push_templates(&mut main, &templates(), &[]);
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("redeploy"),
        "an edit chose afresh"
    );
    keys(main.cx, "backspace down");
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some("deploy"));
    push_unreadable(&mut main);
    push_templates(&mut main, &templates(), &[]);
    keys(main.cx, "enter");
    assert_eq!(launched(&mut main), "deploy-cmd");
}

/// An unseen quick launch can start a command. Neither an implicit nor an arrow choice
/// may move to a new exact match. Editing explicitly reopens that choice (R-PZRJ5).
#[gpui::test]
fn a_pushed_exact_name_waits_for_an_edit(cx: &mut TestAppContext) {
    check_pushed_exact(cx, false, false, "rebuild");
}

/// A launch after an arrow must also use the name chosen before the push.
#[gpui::test]
fn a_pushed_exact_name_keeps_the_arrow_choice(cx: &mut TestAppContext) {
    check_pushed_exact(cx, true, false, "build-all");
}

/// Editing after a push gives the new exact name its first chance to win.
#[gpui::test]
fn editing_after_a_push_selects_the_exact_name(cx: &mut TestAppContext) {
    check_pushed_exact(cx, true, true, "build");
}

/// Use a separate window and launch per test. A previous create would keep the launcher busy.
fn check_pushed_exact(cx: &mut TestAppContext, arrow: bool, edit: bool, expected: &str) {
    let named = |name: &str| LaunchTemplate {
        name: name.into(),
        fields: runs(&format!("{name}-cmd")),
    };
    let without = [named("rebuild"), named("build-all")];
    let with = [named("rebuild"), named("build-all"), named("build")];
    let mut main = open_main(cx, fleet());
    push_templates(&mut main, &without, &["redeploy", "deploy", "partial"]);
    main.session_reads();
    main.open_list();
    type_query(main.cx, "build");
    if arrow {
        keys(main.cx, "down");
    }
    let before = if arrow { "build-all" } else { "rebuild" };
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some(before));
    push_templates(&mut main, &with, &[]);
    assert_eq!(
        drawn_templates(main.cx),
        (
            vec!["rebuild".into(), "build-all".into(), "build".into()],
            Some(before.into())
        )
    );
    if edit {
        keys(main.cx, "backspace d");
    }
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some(expected));
    keys(main.cx, "enter");
    assert_eq!(launched(&mut main), format!("{expected}-cmd"));
}

/// A busy launcher keeps the list open. Give Enter its first match and then
/// push an exact match in the same update, so no frame can save the first
/// choice on Enter's behalf. Once the wait ends, Enter must still launch it.
#[gpui::test]
fn a_busy_enter_keeps_the_first_result_before_repaint(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.session_reads();
    push_templates(&mut main, &[], &["redeploy", "deploy", "partial"]);
    main.open_list();
    type_query(main.cx, "deploy");
    assert_eq!(drawn_templates(main.cx), (vec![], None));
    start_host_change(main.cx, HostChange::Probe);
    assert!(field_focused(main.cx));
    let dialog = super::tests::switcher(main.cx);
    let additions = |count: usize| {
        let state = collection(&templates()[..count]);
        farhelm_helm_client::collections::decode_changes(CollectionChanges {
            collection: state.collection,
            meta: state.meta,
            upsert: state.entries,
            remove: vec![],
        })
        .unwrap()
    };
    main.cx.update(|window, cx| {
        let store = crate::session::current_store(cx).unwrap();
        store.update(cx, |store, cx| store.apply(&additions(1), cx));
        dialog.update(cx, |view, cx| {
            assert_eq!(view.chosen(&view.rows(cx)).as_deref(), Some("redeploy"));
            view.pick_selected(window, cx);
            assert_eq!(view.refused, Some(super::Refused::LauncherBusy));
        });
        store.update(cx, |store, cx| store.apply(&additions(2), cx));
    });
    settle(main.cx);
    assert_eq!(
        drawn_templates(main.cx),
        (
            vec!["redeploy".into(), "deploy".into()],
            Some("redeploy".into())
        )
    );
    assert!(creates(&mut main).is_empty(), "the probe held the launch");
    settle(main.cx);
    assert_eq!(refusal(main.cx), None);
    keys(main.cx, "enter");
    assert_eq!(launched(&mut main), "redeploy-cmd");
}

/// R-SETXJ for the template list, which can already be open when the launcher becomes busy, although it does not open
/// then (R-BSNBS). Closing on Enter would look like a launch that started unseen, since that is how a real one looks.
/// Specified: with the list open on deploy and a host probe started, the row's help is the wait, and Enter keeps the
/// list on deploy, says the wait and sends no create; once the probe is answered the words go and Enter launches
/// deploy.
#[gpui::test]
fn an_open_list_waits_while_the_launcher_is_busy(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.session_reads();
    main.open_list();
    keys(main.cx, "down");
    start_host_change(main.cx, HostChange::Probe);
    assert_eq!(
        hover_help(main.cx, "quick-switcher-template-deploy").as_deref(),
        Some(HOST_CHANGE)
    );
    keys(main.cx, "enter");
    assert!(switcher_drawn(main.cx), "the list stayed");
    assert_eq!(refusal(main.cx).as_deref(), Some(HOST_CHANGE));
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some("deploy"));
    // Answers the probe, along with everything else the window sent.
    assert!(creates(&mut main).is_empty(), "nothing was launched");
    settle(main.cx);
    assert_eq!(refusal(main.cx), None, "the wait is over");
    keys(main.cx, "enter");
    assert_eq!(launched(&mut main), "deploy-cmd");
}

// ---- The switcher's `tl:` section -----------------------------------------------------------------------------------

/// Open the quick switcher, not the template list, with `tl:` typed and Down pressed, so that deploy, the second
/// template, is highlighted. The session read stays unanswered, which templates never wait for (R-08XQZ); the next
/// [`creates`] answers it.
fn open_tl_on_deploy(main: &mut Main<'_>) {
    keys(main.cx, crate::actions::QUICK_SWITCHER_CHORD);
    assert!(switcher_drawn(main.cx), "the premise: the switcher opened");
    set_query(main.cx, "tl:");
    keys(main.cx, "down");
    assert_eq!(
        drawn_templates(main.cx).1.as_deref(),
        Some("deploy"),
        "the premise"
    );
}

/// R-3MAZA and R-WN9TW: the `tl:` rows follow the templates the helm pushes, and the highlight was kept as a row's
/// place, so a template added or removed by another window moved it, and Enter, to a neighbor the user had not chosen.
/// Specified, with deploy, the second of three, highlighted: a push that adds one above it, and one that then removes
/// both above it, each leave deploy highlighted, and Enter opens New with deploy's command. With deploy itself removed,
/// no row is highlighted, and Enter opens New saying that no template named deploy was found, with neither
/// neighbor's command.
#[gpui::test]
fn a_tl_choice_stays_with_its_template_when_another_changes(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    open_tl_on_deploy(&mut main);
    let mut more = vec![LaunchTemplate {
        name: "alpha".into(),
        fields: runs("alpha-cmd"),
    }];
    more.extend(templates());
    push_templates(&mut main, &more, &[]);
    assert_eq!(
        drawn_templates(main.cx),
        (
            vec![
                "alpha".into(),
                "redeploy".into(),
                "deploy".into(),
                "partial".into()
            ],
            Some("deploy".into())
        ),
        "one added above"
    );
    push_templates(&mut main, &templates()[1..], &["alpha", "redeploy"]);
    assert_eq!(
        drawn_templates(main.cx),
        (
            vec!["deploy".into(), "partial".into()],
            Some("deploy".into())
        ),
        "those above removed"
    );
    keys(main.cx, "enter");
    assert!(launcher_drawn(main.cx), "New opened");
    // Answers the model catalog too, which New waits for before it applies a template.
    assert!(creates(&mut main).is_empty(), "and launched nothing");
    let draft = crate::launcher::view_tests::draft(main.cx);
    assert_eq!(draft.command.command, "deploy-cmd");
    keys(main.cx, "escape");
    assert!(!any_open(main.cx), "the premise: New closed");

    push_templates(&mut main, &templates(), &[]);
    open_tl_on_deploy(&mut main);
    let mut without = templates();
    without.remove(1);
    push_templates(&mut main, &without, &["deploy"]);
    assert_eq!(
        drawn_templates(main.cx),
        (vec!["redeploy".into(), "partial".into()], None),
        "the choice did not move to a neighbor"
    );
    keys(main.cx, "enter");
    assert!(launcher_drawn(main.cx), "New opened");
    // Answers the model catalog too, which New waits for before it applies a template.
    assert!(creates(&mut main).is_empty(), "and launched nothing");
    assert_eq!(
        label(main.cx, "launcher-note").as_deref(),
        Some("No template named \"deploy\" was found. It may have been deleted.")
    );
    let draft = crate::launcher::view_tests::draft(main.cx);
    assert_eq!(draft.command.command, "", "no template was applied");
}

/// R-WN9TW for the `tl:` section: as in the Cmd+J list, a moment in which the templates cannot be read keeps the
/// choice, and an edit starts it afresh. Specified: with deploy highlighted, a failed read draws no row and Enter
/// leaves the switcher open; when the templates return deploy is highlighted. A query edited meanwhile, to sessions and
/// back to `tl:`, highlights the first template when they return.
#[gpui::test]
fn a_failed_template_read_keeps_the_tl_choice(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    open_tl_on_deploy(&mut main);
    push_unreadable(&mut main);
    assert_eq!(drawn_templates(main.cx), (Vec::new(), None));
    keys(main.cx, "enter");
    assert!(switcher_drawn(main.cx), "Enter left the switcher open");
    push_templates(&mut main, &templates(), &[]);
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some("deploy"));

    push_unreadable(&mut main);
    set_query(main.cx, "t");
    set_query(main.cx, "tl:");
    push_templates(&mut main, &templates(), &[]);
    assert_eq!(drawn_templates(main.cx).1.as_deref(), Some("redeploy"));
}

/// A `tl:` pick always opens New and never invokes a shortcut, so the list omits Cmd+J's launch cues for both
/// complete and partial templates. Deploy's row keeps the section's own hover help.
#[gpui::test]
fn the_switchers_tl_rows_draw_no_launch_cues(cx: &mut TestAppContext) {
    let mut main = open_main(cx, fleet());
    main.session_reads();
    keys(main.cx, crate::actions::QUICK_SWITCHER_CHORD);
    assert!(switcher_drawn(main.cx), "the premise: the switcher opened");
    set_query(main.cx, "tl:");
    assert_eq!(drawn_templates(main.cx).0.len(), 3, "the premise: the rows");
    assert_eq!(chips(main.cx, "deploy"), Vec::<String>::new());
    assert_eq!(chips(main.cx, "partial"), Vec::<String>::new());
    assert!(node(&frame(main.cx), "quick-switcher-bolt-deploy").is_none());
    assert!(
        !row_texts(main.cx, "partial")
            .iter()
            .any(|text| text == "opens New")
    );
    assert_eq!(
        hover_help(main.cx, "quick-switcher-template-deploy").as_deref(),
        Some(super::TEMPLATE_ROW_HELP)
    );
}
