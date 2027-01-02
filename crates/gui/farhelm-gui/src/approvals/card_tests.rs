//! Tests of the expanded approval card's drawing: what it paints and names, that its answer buttons answer only their
//! own request and only while not busy, that Copy copies the raw reference, that a refused answer's reason is
//! announced, that a narrow card stacks its labels, that it cuts the requester's title to one line with the whole title
//! on hover, and that a screen reader gets who is asking and every row in Farhelm's own words.
//!
//! These matter because the card is all the user sees of an agent's request: a value painted as the app's words, a
//! button named for the wrong host, a busy button that still answered, or a copy of the escaped spelling instead of
//! the reference would each let an approval cover something other than what was shown. A refusal arrives away from
//! the button the user pressed, so unannounced it goes unnoticed. Pixel layout is pinned by the card's screenshot
//! goldens; these tests read the frame's driver record.

use std::cell::RefCell;
use std::rc::Rc;

use farhelm_helm_client::Collections;
use farhelm_proto::approvals::{
    ApprovalAction, ApprovalAnswer, ApprovalSession, LaunchVerb, PendingApproval, StopFacts,
    StopStatus,
};
use farhelm_proto::environment::{CreationOwnership, CreationScope};
use farhelm_proto::launcher::TemplateFields;
use farhelm_proto::recipes::RecipeSize;
use farhelm_proto::{
    CommandLaunch, LaunchHarness, LaunchPermission, LaunchSelection, Place, SessionLaunch,
    SessionRef,
};
use gpui::{
    DriverNode, DriverText, IntoElement as _, Modifiers, Role, TestAppContext, VisualTestContext,
    px,
};

use super::card::{CardState, NARROW_WIDTH, card};
use super::model::{Card, Fact, TRUSTED_WORKSPACE, TunnelOffer, sentence_case};
use super::model_tests::{catalog, environment_catalog, facts};
use crate::host_text::HostText;
use crate::host_text::tests::{painted_words, paints_isolated};
use crate::layers;
use crate::session_list::environment_tests::Provider;
use crate::test_support::{self, frame};

// ---- Fixtures -------------------------------------------------------------------------------------------------------

/// A full session reference under a fixed entry, built with the protocol's own formatter.
fn reference(bare: &str) -> String {
    SessionRef::new("7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d", bare)
        .expect("a fixture bare ID within bounds")
        .to_string()
}

/// A Claude create in guarded mode from host `host`, which the helm marks eligible for the narrow grant.
fn launch(host: &str) -> PendingApproval {
    PendingApproval {
        id: "req-1".to_owned(),
        host_id: 3,
        host_name: host.to_owned(),
        session: ApprovalSession {
            agent_instance: None,
            id: reference("1234567890abcdefghijkl"),
            title: Some("asker title".to_owned()),
            host_name: Some(host.to_owned()),
            launch_kind: None,
        },
        action: ApprovalAction::Launch {
            verb: LaunchVerb::Create,
            host_name: "box".to_owned(),
            cwd: "/work/project".to_owned(),
            repo: None,
            title: Some("child".to_owned()),
            launch: SessionLaunch::Agent {
                custom_reporting: None,
                selection: LaunchSelection {
                    custom_agent: None,
                    harness: LaunchHarness::Claude,
                    model: None,
                    effort: None,
                    permissions: Some(LaunchPermission::Guarded),
                    permission_flags: None,
                    wrapper_prefix: None,
                    container: None,
                    guarded_reviewer: None,
                    workspace_trust: None,
                },
                start: vec!["claude".to_owned()],
                resume: None,
            },
            source: None,
        },
        own_host_session_action: true,
        expires_at_ms: 1,
    }
}

/// What a test's window draws: the card for `approval` at `width`, busy or not, recording every answer pressed.
struct Drawn {
    approval: PendingApproval,
    width: f32,
    busy: bool,
    refusal: Option<HostText>,
    pressed: Rc<RefCell<Vec<ApprovalAnswer>>>,
}

/// Open a window that draws `drawn`'s card, re-reading `drawn` on every frame.
fn open(cx: &mut TestAppContext, drawn: Rc<RefCell<Drawn>>) -> &mut VisualTestContext {
    open_with_catalog(cx, drawn, Collections::default())
}

/// Supply host and custom agent registrations separately. Both can change while a request waits.
fn open_with_catalog(
    cx: &mut TestAppContext,
    drawn: Rc<RefCell<Drawn>>,
    collections: Collections,
) -> &mut VisualTestContext {
    test_support::open(cx, move |_, cx| {
        let drawn = drawn.borrow();
        let model = Card::of(&drawn.approval, TunnelOffer::NotOffered, &collections);
        let pressed = drawn.pressed.clone();
        let state = CardState {
            width: px(drawn.width),
            waiting: 2,
            busy: drawn.busy,
            refusal: drawn.refusal.clone(),
            measure: None,
            bar_watch: None,
            stop_summary_bounds: None,
            body_scroll: None,
            region_scroll: None,
            copy_id: None,
            reveal_refusal: false,
        };
        card(
            &model,
            &state,
            Rc::new(move |answer, _, _| pressed.borrow_mut().push(answer)),
            cx,
        )
        .into_any_element()
    })
}

/// The strings painted inside the element with id `id`, in paint order. The region's tests read a card's buttons
/// through it too.
pub(super) fn texts_within(nodes: &[DriverNode], id: &str) -> Vec<DriverText> {
    let Some(top) = nodes
        .iter()
        .position(|node| node.element_id.as_deref() == Some(id))
    else {
        panic!("{id} was not drawn");
    };
    let inside = |mut index: usize| loop {
        if index == top {
            return true;
        }
        match nodes[index].parent {
            Some(parent) => index = parent,
            None => return false,
        }
    };
    (0..nodes.len())
        .filter(|&index| inside(index))
        .flat_map(|index| nodes[index].texts.iter().cloned())
        .collect()
}

/// The painted strings inside `id`, as plain strings.
fn painted(nodes: &[DriverNode], id: &str) -> Vec<String> {
    texts_within(nodes, id)
        .into_iter()
        .map(|text| text.text.to_string())
        .collect()
}

/// The painted strings inside `id` as words on screen: a value drawn as a sentence of its own is painted between a pair
/// of isolates, which draw as nothing and are left out here.
fn painted_as_words(nodes: &[DriverNode], id: &str) -> Vec<String> {
    painted(nodes, id)
        .iter()
        .map(|line| painted_words(line))
        .collect()
}

/// The node with id `id`.
fn node<'a>(nodes: &'a [DriverNode], id: &str) -> &'a DriverNode {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("{id} was not drawn"))
}

/// A drawn fact is one label named `expected`, the row's label and all its words, and a screen reader reads the same
/// text, which it takes from the value.
pub(super) fn assert_fact_label(nodes: &[DriverNode], expected: &str) {
    let label = nodes
        .iter()
        .find(|node| node.role == Some(Role::Label) && node.label.as_deref() == Some(expected))
        .unwrap_or_else(|| panic!("missing fact label {expected:?}"));
    assert_eq!(label.value.as_deref(), Some(expected));
}

/// The accessible names of the card's answer buttons, in drawing order. Where an answer names a host, the sentence drawn
/// inside the button gives the button this name and has none of its own.
fn answer_names(nodes: &[DriverNode]) -> Vec<String> {
    nodes
        .iter()
        .filter(|node| node.role == Some(Role::Button))
        .filter(|node| {
            node.element_id
                .as_deref()
                .is_some_and(|id| id.starts_with("approval-req-1-answer-"))
        })
        .filter_map(|node| node.label.as_ref().map(ToString::to_string))
        .collect()
}

/// The recorded nodes of `approval`'s card, wide and unanswered, in a window of its own.
fn drawn_nodes(cx: &mut TestAppContext, approval: PendingApproval) -> Vec<DriverNode> {
    let drawn = Rc::new(RefCell::new(Drawn {
        approval,
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    frame(open(cx, drawn))
}

/// What a screen reader must get for each of `action`'s rows that hold Farhelm's own words.
///
/// The match has no wildcard on purpose: a new kind of row does not compile here until someone says whether it holds
/// Farhelm's words, so it cannot be left silent unnoticed.
fn own_words(action: &ApprovalAction) -> Vec<String> {
    facts(action)
        .iter()
        .filter_map(|fact| match fact {
            Fact::Words(_, words) => Some(format!("{}: {}", fact.label(), sentence_case(words))),
            Fact::Composed(_, words) => Some(format!("{}: {words}", fact.label())),
            // Host values and identities, and the Permissions row, whose label other tests check.
            Fact::Value(..)
            | Fact::Box(..)
            | Fact::Identity(..)
            | Fact::CopyIdentity(..)
            | Fact::Permission(_) => None,
        })
        .collect()
}

/// How the host-text element spells `raw`, read from its debug form, after checking the premise every caller relies on:
/// that `raw` holds a character the escape table spells out, so the spelling differs from the raw text.
fn escaped(raw: &str) -> String {
    let debug = format!("{:?}", HostText::from_host(raw));
    let spelled = debug
        .trim_start_matches("HostText(\"")
        .trim_end_matches("\")")
        .to_owned();
    assert!(
        spelled.contains("<U+") && spelled != raw,
        "premise: the escape table spells a control in {raw:?}: {spelled}"
    );
    spelled
}

// ---- What the card paints -------------------------------------------------------------------------------------------

/// A narrow card still has to tell a screen reader what the user would interrupt. An untrusted
/// exit annotation stays separate from the tab count and from Farhelm's own explanation.
#[gpui::test]
fn stop_exposes_the_target_status_and_tabs(cx: &mut TestAppContext) {
    let mut approval = launch("box");
    let note = "stopped by user\u{202e}";
    approval.action = ApprovalAction::Stop {
        target: ApprovalSession {
            agent_instance: None,
            id: reference("target"),
            title: Some("target".into()),
            host_name: Some("box".into()),
            launch_kind: None,
        },
        facts: Some(StopFacts {
            status: Some(StopStatus::Exited {
                exit_code: None,
                annotation: Some(note.into()),
            }),
            open_tabs: Some(0),
            stale: true,
        }),
    };
    let drawn = Rc::new(RefCell::new(Drawn {
        approval,
        width: 320.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let nodes = frame(open(cx, drawn));
    for label in [
        "Status: Exited (code unknown) — last known",
        "Open terminal tabs: 0 — last known",
        "What Stop does: Stops the session's main program, even if it starts again while you decide.",
        "Tab check: For this request, Farhelm won't stop anything in this session unless it can verify that no terminal tabs are open.",
    ] {
        assert_fact_label(&nodes, label);
    }
    assert_eq!(
        painted_as_words(&nodes, "approval-req-1-fact-exit note"),
        [escaped(note)]
    );
}

/// A screen reader must reach the same tab warning as a sighted user before reaching Allow,
/// including when the card switches to its narrow layout. Each request owns its label.
#[gpui::test]
fn stop_reads_the_tab_summary_before_allow(cx: &mut TestAppContext) {
    let words = "1 open terminal tab (last known) — Stop will close all open tabs.";
    for (id, width) in [("narrow", 320.), ("wide", 660.)] {
        let mut approval = launch("box");
        approval.id = id.into();
        approval.action = ApprovalAction::Stop {
            target: ApprovalSession {
                agent_instance: None,
                id: reference("target"),
                title: None,
                host_name: Some("box".into()),
                launch_kind: None,
            },
            facts: Some(StopFacts {
                status: None,
                open_tabs: Some(1),
                stale: true,
            }),
        };
        let nodes = frame(open(
            cx,
            Rc::new(RefCell::new(Drawn {
                approval,
                width,
                busy: false,
                refusal: None,
                pressed: Rc::default(),
            })),
        ));
        let allow = nodes
            .iter()
            .position(|node| {
                node.role == Some(Role::Button) && node.label.as_deref() == Some("Allow")
            })
            .expect("Stop offers Allow");
        let summary_id = format!("approval-{id}-stop-tab-summary");
        let summary = node(&nodes[..allow], &summary_id);
        assert_eq!(summary.role, Some(Role::Label));
        assert_eq!(summary.label.as_deref(), Some(words));
        assert_eq!(summary.value.as_deref(), Some(words));
        assert_eq!(painted_as_words(&nodes, &summary_id), [words]);
    }
}

/// Saving permission can change what happens on a retry even if nothing stopped. Each offer
/// must say so on screen and to a screen reader, including when only the broader offer appears.
/// A nonzero or unavailable count must never promise the protection of a displayed zero.
#[gpui::test]
fn each_stop_grant_explains_what_a_retry_can_close(cx: &mut TestAppContext) {
    for own_host in [false, true] {
        for tabs in [Some(0), Some(2), None] {
            let mut approval = launch("box");
            approval.own_host_session_action = own_host;
            approval.action = ApprovalAction::Stop {
                target: ApprovalSession {
                    agent_instance: None,
                    id: reference("target"),
                    title: None,
                    host_name: Some(if own_host { "box" } else { "other" }.into()),
                    launch_kind: None,
                },
                facts: Some(StopFacts {
                    status: None,
                    open_tabs: tabs,
                    stale: false,
                }),
            };
            let nodes = drawn_nodes(cx, approval);
            let allow = nodes
                .iter()
                .position(|node| node.label.as_deref() == Some("Allow"))
                .unwrap();
            let before = &nodes[..allow];
            for (part, offered) in [("local-grant", own_host), ("grant", true)] {
                let id = format!("approval-req-1-{part}");
                if !offered {
                    assert!(
                        nodes
                            .iter()
                            .all(|node| node.element_id.as_deref() != Some(id.as_str()))
                    );
                    continue;
                }
                let words = node(before, &id).label.as_deref().unwrap();
                assert_fact_label(before, words);
                assert_eq!(painted_as_words(&nodes, &id), [words]);
                for consequence in [
                    "If this dialog shows zero tabs when you answer, Farhelm checks for open tabs only for this request.",
                    "Once saved, this permission stays on even if Farhelm refuses this Stop.",
                    "Later Stop requests it covers can close tabs without asking.",
                    "Requests already waiting still need an answer.",
                ] {
                    assert!(words.contains(consequence), "{part}, {tabs:?}: {words}");
                }
            }
        }
    }
}

/// R-FAE6X: the card shows the "Agent request" badge, the action as its heading, the waiting count, the compact From
/// line, the labelled facts and the answers. Assistive technology gets the full folder name, the Permissions
/// warning and the consequences of both lasting choices before the answer buttons.
#[gpui::test]
fn the_card_paints_its_badge_heading_count_from_line_facts_and_answers(cx: &mut TestAppContext) {
    let mut approval = launch("build");
    let ApprovalAction::Launch {
        launch: SessionLaunch::Agent { selection, .. },
        ..
    } = &mut approval.action
    else {
        panic!("expected a structured launch approval");
    };
    selection.workspace_trust = Some(true);
    let drawn = Rc::new(RefCell::new(Drawn {
        approval,
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let cx = open(cx, drawn);
    let nodes = frame(cx);
    let texts = painted_as_words(&nodes, "approval-req-1-card");
    for expected in [
        "Agent request",
        "Start a new session",
        "1 of 2 waiting",
        "From",
        "asker title",
        "On host",
        "box",
        "Folder",
        "/work/project",
        "Title",
        "child",
        "Permissions",
        "Guarded",
        "Guarded · Claude auto mode",
        "Trusted workspace",
        "Agent",
        "Command",
    ] {
        assert!(
            texts.iter().any(|text| text == expected),
            "{expected:?} painted in {texts:?}"
        );
    }
    assert_fact_label(&nodes, "Folder: /work/project");
    let permissions = nodes
        .iter()
        .position(|node| {
            node.label
                .as_deref()
                .is_some_and(|label| label.starts_with("Permissions."))
        })
        .expect("the drawn Permissions fact has an accessible name");
    let expected = format!(
        "Permissions. Guarded. Guarded · Claude auto mode. Trusted workspace. {TRUSTED_WORKSPACE}"
    );
    let permission_node = &nodes[permissions];
    assert_eq!(permission_node.role, Some(Role::Label));
    assert_eq!(permission_node.label.as_deref(), Some(expected.as_str()));
    assert_eq!(permission_node.value.as_deref(), Some(expected.as_str()));
    let allow = nodes
        .iter()
        .position(|node| node.label.as_deref() == Some("Allow"))
        .unwrap();
    assert!(
        permissions < allow,
        "consent details precede the first answer"
    );
    // The two buttons can sit beside each other. Both scopes must be readable without hovering before Allow.
    for (part, scope, setting) in [
        (
            "local-grant",
            "doesn't cover other hosts or launch templates",
            "Manage sessions on this host without asking",
        ),
        (
            "grant",
            "sessions on any host and change or delete launch templates",
            "Run farhelm commands without asking",
        ),
    ] {
        let id = format!("approval-req-1-{part}");
        let label = node(&nodes[..allow], &id).label.as_deref().unwrap();
        assert!(!label.contains("Stop"), "{label}");
        assert!(
            label.contains(scope) && label.contains(setting) && label.contains("Permissions"),
            "{label}"
        );
        assert_fact_label(&nodes, label);
        assert_eq!(painted_as_words(&nodes, &id), [label]);
    }
    assert!(
        texts.iter().any(|text| text == "12345678…ijkl"),
        "the From line shows the bare ID shortened: {texts:?}"
    );
    assert_eq!(
        painted_as_words(&nodes, "approval-req-1-box-0"),
        ["claude"],
        "the command's box holds the command"
    );
    // The box is a named tab stop the keyboard scrolls (the old labelled box), named for its label.
    let command = node(&nodes, "approval-req-1-box-0");
    assert_eq!(
        (command.role, command.label.as_deref()),
        (Some(Role::Region), Some("Command"))
    );
    assert_eq!(
        painted(&nodes, "approval-req-1-fact-agent"),
        ["Claude Code"]
    );
    assert_fact_label(&nodes, "Agent: Claude Code");
    // The old markup's roles: the heading was an `h2`, and the From line's parts are labelled values.
    assert_eq!(
        node(&nodes, "approval-req-1-heading").role,
        Some(Role::Heading)
    );
    for part in ["host", "title", "id"] {
        assert_eq!(
            node(&nodes, &format!("approval-req-1-from-{part}")).role,
            Some(Role::Label),
            "the From line's {part}"
        );
    }
    assert_eq!(
        answer_names(&nodes),
        [
            "Allow",
            "Always allow on build only",
            "Always allow from build",
            "Deny"
        ]
    );
}

/// The command box paints the carriage return after a backslash and starts a new line at the LF. Hiding the CR would
/// make Bash source with a separate command look like a line continuation to the person answering the card.
#[gpui::test]
fn the_command_box_shows_a_carriage_return_before_a_newline(cx: &mut TestAppContext) {
    let mut approval = launch("build");
    let ApprovalAction::Launch { launch, .. } = &mut approval.action else {
        panic!("expected a launch approval");
    };
    let command = CommandLaunch {
        custom_agent: None,
        command: "echo A \\\r\necho B".to_owned(),
        yolo: true,
        agent: None,
        resume: None,
    };
    assert!(
        command.validate().is_ok(),
        "premise: the helm admits the command"
    );
    *launch = SessionLaunch::Command(command);
    let drawn = Rc::new(RefCell::new(Drawn {
        approval,
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let cx = open(cx, drawn);
    assert_eq!(
        painted_as_words(&frame(cx), "approval-req-1-box-0"),
        [r"echo A \<U+000D>", "echo B"]
    );
}

/// A remote host must not be able to reorder the Linux warning with a direction control.
/// The spoken text must identify the same host, port and destination as the painted note.
#[gpui::test]
fn remote_loopback_warning_names_the_host_in_the_card_and_accessible_text(cx: &mut TestAppContext) {
    let host = "remote\u{202e}box";
    let mut approval = launch(host);
    approval.own_host_session_action = false;
    approval.action = ApprovalAction::OpenUrl {
        url: "https://localhost/preview".into(),
        local_network: true,
        preapproved: false,
        tunnel_available: true,
    };
    let nodes = drawn_nodes(cx, approval);
    let id = "approval-req-1-loopback-note";
    let host = escaped(host);
    let warning = node(&nodes, id);
    let spoken = warning.value.as_deref().expect("accessible warning");
    assert!(spoken.contains(&format!("port 443 on {host}")), "{spoken}");
    assert!(spoken.contains("this computer"), "{spoken}");
    let drawn = painted(&nodes, id).join("");
    assert!(paints_isolated(&drawn, &host), "{drawn}");
    assert_eq!(painted_words(&drawn), spoken);
    assert_eq!(answer_names(&nodes), ["Open", "Deny"]);
}

/// A display name can change or be shared. The separate ID must remain legible and unambiguous.
/// Feed the renderer characters the registration form refuses so ordinary escaping and identity
/// spelling visibly differ, both on screen and for a screen reader.
#[gpui::test]
fn custom_agent_names_are_escaped_and_ids_use_identity_spelling(cx: &mut TestAppContext) {
    let mut approval = launch("build");
    let ApprovalAction::Launch { launch, .. } = &mut approval.action else {
        unreachable!()
    };
    *launch = SessionLaunch::Command(CommandLaunch {
        command: "saved-agent".into(),
        resume: None,
        yolo: true,
        agent: Some(LaunchHarness::Custom),
        custom_agent: Some("acme code".into()),
    });
    let drawn = Rc::new(RefCell::new(Drawn {
        approval,
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let name = "Acme \u{202e}Code";
    let nodes = frame(open_with_catalog(cx, drawn, catalog("acme code", name)));
    assert_fact_label(&nodes, "Declared agent: Custom agent");
    let id = "approval-req-1-fact-custom agent";
    let shown = escaped(name);
    let drawn = painted(&nodes, id).join("");
    assert!(paints_isolated(&drawn, &shown), "{drawn}");
    assert_fact_label(&nodes, &format!("Custom agent: {shown}"));
    assert_eq!(
        painted(&nodes, "approval-req-1-fact-custom agent ID"),
        ["acme<U+0020>code"]
    );
    assert_fact_label(&nodes, "Custom agent ID: acme<U+0020>code");
}

/// Host names in answer labels and the From line are host text: escaped where shown and in the button's accessible
/// name, so a host named with direction controls cannot reorder the app's words around it.
#[gpui::test]
fn host_names_on_the_card_are_escaped_host_text(cx: &mut TestAppContext) {
    let drawn = Rc::new(RefCell::new(Drawn {
        approval: launch("ev\u{202e}il"),
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let cx = open(cx, drawn);
    let nodes = frame(cx);
    let escaped = escaped("ev\u{202e}il");
    assert_eq!(
        answer_names(&nodes),
        [
            "Allow".to_owned(),
            format!("Always allow on {escaped} only"),
            format!("Always allow from {escaped}"),
            "Deny".to_owned()
        ]
    );
    for button in [
        "approval-req-1-answer-always-allow",
        "approval-req-1-answer-always-allow-own-host",
    ] {
        assert!(
            painted(&nodes, button)
                .iter()
                .any(|line| paints_isolated(line, &escaped)),
            "{button} paints the escaped host, isolated"
        );
    }
    assert!(
        painted(&nodes, "approval-req-1-from-host").contains(&escaped),
        "the From line paints the escaped host"
    );
}

/// Two instances of one recipe can differ only at the end of the host name. Neither the
/// ordinary From slot nor its narrow version can afford to ellipsize that difference.
#[test]
fn the_from_line_keeps_the_end_of_each_sandbox_name_visible() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let drawn = Rc::new(RefCell::new(Drawn {
            approval: launch("initial"),
            width: 660.,
            busy: false,
            refusal: None,
            pressed: Rc::default(),
        }));
        let cx = open_with_catalog(cx, drawn.clone(), environment_catalog(Provider::Sandbox));
        let id = "approval-req-1-from-host";
        for width in [660., 296.] {
            for suffix in ["a12f", "b34c"] {
                let exact = format!("farhelm-sess-abcd-1234567890{suffix}");
                let mut request = launch(&exact);
                request.host_id = 2;
                drawn.borrow_mut().approval = request;
                drawn.borrow_mut().width = width;
                test_support::redraw(cx);
                let nodes = frame(cx);
                let card = node(&nodes, "approval-req-1-card").bounds;
                assert_eq!(card.size.width, px(width));
                let name = format!("dev sandbox ({exact})");
                assert_eq!(
                    test_support::label(cx, id),
                    Some(format!("From host: {name}"))
                );
                let texts = texts_within(&nodes, id);
                assert_eq!(texts.len(), 1);
                let text = &texts[0];
                assert_eq!(painted_words(&text.text), name);
                assert!(paints_isolated(&text.text, &exact));
                assert_eq!(text.bounds, text.visible_bounds);
                assert!(text.bounds.left() >= card.left() && text.bounds.right() <= card.right());
                if width < 300. {
                    assert!(
                        text.bounds.size.height > px(20.),
                        "premise: narrow host wraps"
                    );
                }
            }
        }
    });
}

/// A legal alias or session ID can expand beyond eight lines when escaped. Check what the tooltip
/// paints, since its accessible name would still contain the suffix after a visual cut.
#[test]
fn the_from_tooltips_keep_the_end_of_escaped_aliases_and_ids() {
    use crate::theme::metrics;

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let alias = format!("A{}Z", "\u{202e}".repeat(62));
        let mut approval = launch(&alias);
        approval.host_id = 2;
        approval.session.id = reference(&format!("{}Z", "(".repeat(39)));
        let expected_id = approval.session.id.replace('(', "<U+0028>");
        let drawn = Rc::new(RefCell::new(Drawn {
            approval,
            width: 660.,
            busy: false,
            refusal: None,
            pressed: Rc::default(),
        }));
        let cx = open_with_catalog(cx, drawn, environment_catalog(Provider::Sandbox));
        for (id, expected) in [
            (
                "approval-req-1-from-host",
                format!("dev sandbox (A{}Z)", "<U+202E>".repeat(62)),
            ),
            ("approval-req-1-from-id", expected_id),
        ] {
            let at = test_support::center(cx, id);
            cx.simulate_mouse_move(at, None, Modifiers::none());
            test_support::settle(cx);
            test_support::advance(cx, layers::HOVER_DELAY);
            let lines = texts_within(&frame(cx), &format!("{id}-help"));
            let [text] = lines.as_slice() else {
                panic!("expected one tooltip for {id}, got {lines:?}");
            };
            assert_eq!(painted_words(&text.text), expected);
            let cap = metrics::TOOLTIP_LINE_HEIGHT * metrics::TOOLTIP_MAX_LINES as f32;
            // The complete ID can fit in eight lines at paragraph width. Either
            // dimension distinguishes that layout from clamped short help.
            let wide_id = id == "approval-req-1-from-id"
                && text.bounds.size.width > metrics::TOOLTIP_MAX_WIDTH;
            assert!(wide_id || text.bounds.size.height > cap, "{text:?}");
            assert!(text.visible_bounds.bottom() >= text.bounds.bottom() - px(0.5));
        }
    });
}

/// The permission's limits come after both copies of the requesting host. Check the painted
/// height and clip as well as the words. Short help keeps the full string in the driver record
/// even when the user can't see the end.
#[test]
fn the_own_host_grant_shows_its_limits_after_both_escaped_names() {
    use crate::theme::metrics;

    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut approval = launch(&format!("A{}Z", "\u{202e}".repeat(32)));
        approval.host_id = 2;
        let drawn = Rc::new(RefCell::new(Drawn {
            approval,
            width: 660.,
            busy: false,
            refusal: None,
            pressed: Rc::default(),
        }));
        let cx = open_with_catalog(cx, drawn, environment_catalog(Provider::Container));
        let id = "approval-req-1-answer-always-allow-own-host";
        let at = test_support::center(cx, id);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        test_support::settle(cx);
        test_support::advance(cx, layers::HOVER_DELAY);

        let lines = texts_within(&frame(cx), &format!("{id}-help"));
        let [text] = lines.as_slice() else {
            panic!("expected one grant tooltip, got {lines:?}");
        };
        let name = format!(
            "dev container on Build machine (A{}Z)",
            "<U+202E>".repeat(32)
        );
        assert_eq!(
            painted_words(&text.text),
            super::model::OWN_HOST_HELP.join(&name)
        );
        let cap = metrics::TOOLTIP_LINE_HEIGHT * metrics::TOOLTIP_MAX_LINES as f32;
        assert!(text.bounds.size.height > cap, "{text:?}");
        assert!(
            text.visible_bounds.size.height >= text.bounds.size.height - px(0.5)
                && text.visible_bounds.size.width >= text.bounds.size.width - px(0.5),
            "{text:?}"
        );
    });
}

/// The grant and its help must name the same machine the user sees on the From line.
/// A loopback card has no grants, so check its destination warning separately.
#[gpui::test]
fn environment_names_reach_grants_help_and_loopback_warnings(cx: &mut TestAppContext) {
    for (provider, label) in [
        (Provider::Sandbox, "dev sandbox"),
        (Provider::Container, "dev container on Build machine"),
    ] {
        let mut approval = launch("original\u{202e}");
        approval.host_id = 2;
        let drawn = Rc::new(RefCell::new(Drawn {
            approval,
            width: 660.,
            busy: false,
            refusal: None,
            pressed: Rc::default(),
        }));
        let cx = open_with_catalog(cx, drawn.clone(), environment_catalog(provider));
        let name = format!("{label} (original<U+202E>)");
        let nodes = frame(cx);
        assert_eq!(
            answer_names(&nodes),
            [
                "Allow".to_owned(),
                format!("Always allow on {name} only"),
                format!("Always allow from {name}"),
                "Deny".to_owned()
            ]
        );
        let own = "approval-req-1-answer-always-allow-own-host";
        for id in [
            "approval-req-1-from-host",
            own,
            "approval-req-1-answer-always-allow",
        ] {
            let text = painted(&nodes, id).join("");
            assert!(painted_words(&text).contains(&name), "{text}");
            assert!(paints_isolated(&text, "dev") && paints_isolated(&text, "original<U+202E>"));
        }
        let at = test_support::center(cx, own);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        test_support::settle(cx);
        test_support::advance(cx, layers::HOVER_DELAY);
        let help = cx
            .update(|window, cx| layers::shown_tooltip(window, cx))
            .unwrap();
        assert_eq!(help.text.matches(name.as_str()).count(), 2);
        drawn.borrow_mut().approval.action = ApprovalAction::OpenUrl {
            url: "https://localhost/".into(),
            local_network: true,
            preapproved: false,
            tunnel_available: true,
        };
        test_support::redraw(cx);
        let nodes = frame(cx);
        let warning = "approval-req-1-loopback-note";
        let painted = painted_as_words(&nodes, warning).join("");
        assert!(
            painted.contains(&format!("port 443 on {name}")),
            "{painted}"
        );
        assert_eq!(
            test_support::spoken(node(&nodes, warning)),
            Some(painted.as_str())
        );
    }
}

/// A requester whose title the helm does not know still has its From line read sensibly: the old card's "title unknown"
/// stand-in, with no quotation marks on screen or in its name, "From session: title unknown", because these are
/// Farhelm's words and not a title.
#[gpui::test]
fn an_untitled_requester_reads_as_title_unknown(cx: &mut TestAppContext) {
    let mut approval = launch("build");
    approval.session.title = None;
    let drawn = Rc::new(RefCell::new(Drawn {
        approval,
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let cx = open(cx, drawn);
    let nodes = frame(cx);
    let title = node(&nodes, "approval-req-1-from-title");
    assert_eq!(title.role, Some(Role::Label));
    assert_eq!(
        test_support::spoken(title),
        Some("From session: title unknown")
    );
    assert_eq!(
        painted(&nodes, "approval-req-1-from-title"),
        ["title unknown"]
    );
}

/// Why this matters: who is asking decides whether to allow it (R-FAE6X). The From line's labels used to be named only
/// "From host" and "From session", so a screen reader got the fields and not the answers. The title is text an agent
/// controls (R-V4DS0): one that reads "title unknown", or reorders the line around it, must not pass for Farhelm's own
/// words.
///
/// Specified: with a right-to-left override in both, the host's label reads "From host: " and the escaped host, and the
/// title's reads "From session: " and the escaped title in quotation marks. A session titled "title unknown" reads with
/// the quotation marks too, unlike one whose title is not known.
#[gpui::test]
fn the_from_line_reads_out_the_host_and_the_quoted_title(cx: &mut TestAppContext) {
    let mut approval = launch("bu\u{202E}ild");
    approval.session.title = Some("ask\u{202E}er".to_owned());
    let nodes = drawn_nodes(cx, approval);
    let read = |nodes: &[DriverNode], part: &str| {
        let part = node(nodes, &format!("approval-req-1-from-{part}"));
        assert_eq!(part.role, Some(Role::Label));
        test_support::spoken(part).map(str::to_owned)
    };
    assert_eq!(
        read(&nodes, "host").as_deref(),
        Some("From host: bu<U+202E>ild")
    );
    assert_eq!(
        read(&nodes, "title").as_deref(),
        Some("From session: “ask<U+202E>er”")
    );

    let mut titled = launch("build");
    titled.session.title = Some("title unknown".to_owned());
    assert_eq!(
        read(&drawn_nodes(cx, titled), "title").as_deref(),
        Some("From session: “title unknown”")
    );
    let mut untitled = launch("build");
    untitled.session.title = None;
    assert_eq!(
        read(&drawn_nodes(cx, untitled), "title").as_deref(),
        Some("From session: title unknown")
    );
}

/// Why this matters: the card for a new sandbox is the only place an agent's sandbox is confirmed (R-VC2HW), and what
/// Allow costs is in rows of Farhelm's own words. They were drawn as bare strings, which are in no accessibility tree, so
/// someone using a screen reader could allow it without learning that it bills (R-R6TZG). Template cards run through the
/// same check because only they draw such a row as a chip, which is a separate path.
///
/// Specified: on the card for a new Tensorlake sandbox and on one that writes a template claiming YOLO, every row the
/// model gives in Farhelm's own words is a label that reads "<label>: <words>", the words as drawn. The sandbox card's
/// "What this does" sentence, its machine size and the template card's "Claimed YOLO: Yes" are also checked as literal
/// text, so the check does not rest on the model alone.
#[gpui::test]
fn every_row_in_farhelms_own_words_is_read_with_its_label(cx: &mut TestAppContext) {
    let sandbox = ApprovalAction::LaunchEnvironment {
        verb: LaunchVerb::Create,
        scope: CreationScope::new(
            "dev",
            Place::TensorlakeAccount,
            CreationOwnership::Session,
            Some(RecipeSize {
                cpus: 2,
                memory_gb: 4,
                disk_gb: 20,
            }),
        ),
        place_name: None,
        cwd: "~".to_owned(),
        repo: None,
        title: None,
        launch: SessionLaunch::Command(CommandLaunch {
            custom_agent: None,
            command: "agent --go".to_owned(),
            yolo: false,
            agent: None,
            resume: None,
        }),
        source: None,
        prompt: None,
    };
    let template = ApprovalAction::TemplateWrite {
        name: "quick fix".to_owned(),
        replaces_existing: false,
        fields: TemplateFields {
            command: Some("agent --go".to_owned()),
            yolo: Some(true),
            ..TemplateFields::default()
        },
        host_name: None,
    };
    for (action, literals) in [
        (
            sandbox,
            &[
                "What this does: Allow creates a new Tensorlake sandbox for this session. It bills while running; \
                 Suspend stops CPU and memory billing, and deleting its last session removes the sandbox and its files.",
                "Machine size: 2 CPUs · 4 GB memory · 20 GB disk",
            ][..],
        ),
        (template, &["Claimed YOLO: Yes"][..]),
    ] {
        let own_words = own_words(&action);
        assert!(
            !own_words.is_empty(),
            "the premise: the card has rows in Farhelm's own words"
        );
        let approval = PendingApproval {
            action,
            ..launch("build")
        };
        let nodes = drawn_nodes(cx, approval);
        for row in &own_words {
            assert_fact_label(&nodes, row);
        }
        for literal in literals {
            assert_fact_label(&nodes, literal);
        }
    }
}

/// A host removal's card paints the model's notes, in order, after its facts, and offers only Allow and Deny (R-P0GA9:
/// host changes get no "Always allow"). The notes carry what the facts cannot: that removing forgets the host without
/// stopping it, and why a host change asks even where commands run without asking.
#[gpui::test]
fn a_host_removal_paints_its_notes_and_only_allow_and_deny(cx: &mut TestAppContext) {
    let mut approval = launch("build");
    approval.own_host_session_action = false;
    approval.action = ApprovalAction::HostRemove {
        host_name: "build-box".to_owned(),
        destination: "ops@build-box.example".to_owned(),
    };
    let notes = Card::of(&approval, TunnelOffer::NotOffered, &Collections::default()).notes;
    assert_eq!(notes.len(), 2, "premise: a host removal has two notes");
    let drawn = Rc::new(RefCell::new(Drawn {
        approval,
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let cx = open(cx, drawn);
    let nodes = frame(cx);
    // GPUI paints each paragraph separately, including an empty line between paragraphs.
    // Reassemble the note so a missing paragraph still fails the whole-note check.
    let texts = painted(&nodes, "approval-req-1-card").join("\n");
    let at = |note: &str| {
        texts
            .find(note)
            .unwrap_or_else(|| panic!("{note:?} painted in {texts:?}"))
    };
    assert!(
        at(notes[0]) < at(notes[1]),
        "the notes keep the model's order"
    );
    assert_eq!(answer_names(&nodes), ["Allow", "Deny"]);
}

// ---- Answers --------------------------------------------------------------------------------------------------------

/// Each answer button answers its own choice, and a busy card (the answer bar paused, or an answer in flight) answers
/// nothing: the press must not reach the request even though the button is still drawn where the user aimed. A button
/// sending another choice's answer would grant more or less than the user chose: the fleet-wide Always allow must send
/// Always allow, which the old spawn test pressed ("a fake agent spawns children that appear without refreshing the
/// observer"); the answer's body on the wire is `answers_tests`'.
#[gpui::test]
fn answer_buttons_answer_their_choice_and_nothing_while_busy(cx: &mut TestAppContext) {
    let pressed = Rc::new(RefCell::new(Vec::new()));
    let drawn = Rc::new(RefCell::new(Drawn {
        approval: launch("build"),
        width: 660.,
        busy: true,
        refusal: None,
        pressed: pressed.clone(),
    }));
    let cx = open(cx, drawn.clone());
    test_support::click(cx, "approval-req-1-answer-deny");
    assert_eq!(*pressed.borrow(), [], "a busy button answers nothing");
    drawn.borrow_mut().busy = false;
    test_support::redraw(cx);
    test_support::click(cx, "approval-req-1-answer-deny");
    test_support::click(cx, "approval-req-1-answer-always-allow-own-host");
    test_support::click(cx, "approval-req-1-answer-always-allow");
    assert_eq!(
        *pressed.borrow(),
        [
            ApprovalAnswer::Deny,
            ApprovalAnswer::AlwaysAllowOwnHost,
            ApprovalAnswer::AlwaysAllow
        ]
    );
}

/// Copy ID puts the complete raw reference on the clipboard, entry prefix and every character included, never the
/// shortened or escaped spelling the line shows.
#[gpui::test]
fn copy_id_copies_the_raw_full_reference(cx: &mut TestAppContext) {
    let mut approval = launch("build");
    approval.session.id = reference("peer\u{200b} id");
    let drawn = Rc::new(RefCell::new(Drawn {
        approval,
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let cx = open(cx, drawn);
    let nodes = frame(cx);
    assert_eq!(
        node(&nodes, "approval-req-1-from-copy").label.as_deref(),
        Some("Copy from session ID")
    );
    test_support::click(cx, "approval-req-1-from-copy");
    let copied = cx
        .update(|_, cx| cx.read_from_clipboard())
        .and_then(|item| item.text());
    assert_eq!(copied, Some(reference("peer\u{200b} id")));
}

/// An answer the helm refused leaves the request waiting, and the card says why where a screen reader announces it (the
/// old card's `role="alert"`): the refusal arrives after the press, away from the button the user is looking at. The
/// reason is the helm's text, drawn as host text, never as the app's words.
#[gpui::test]
fn a_refused_answer_shows_its_reason_as_an_alert(cx: &mut TestAppContext) {
    let drawn = Rc::new(RefCell::new(Drawn {
        approval: launch("build"),
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let cx = open(cx, drawn.clone());
    assert!(
        !frame(cx).iter().any(|node| node.role == Some(Role::Alert)),
        "no alert before a refusal"
    );
    drawn.borrow_mut().refusal = Some(HostText::from_host("setting not\u{202e} saved"));
    test_support::redraw(cx);
    let nodes = frame(cx);
    assert_eq!(
        node(&nodes, "approval-req-1-refusal").role,
        Some(Role::Alert)
    );
    assert_eq!(
        painted_as_words(&nodes, "approval-req-1-refusal"),
        [escaped("setting not\u{202e} saved")]
    );
}

/// Why this matters: a flag or a command that starts with a Hebrew or Arabic letter would run from right to left as bare
/// text, and the user would read its parts in another order than they run in (R-V21EK). A sentence of its own keeps it
/// left to right, and it also gives the value a name, without which a screen reader got nothing of what these parts say
/// (R-R6TZG). Real glyph positions are checked beside the shaper, in [`crate::host_text`]'s tests.
///
/// Specified, on a launch with Hebrew and a hidden character in each: the title, the permission flags, every line of the
/// message's box and the refusal's reason are each painted escaped inside an isolate and exposed as one label with the
/// same escaped text. The flags' isolate runs left to right, and those of the words an agent wrote to be read go by
/// their first letter, so that a sentence keeps its order around a file name. An empty line of the message is drawn as
/// space only and exposes nothing.
#[gpui::test]
fn every_value_that_can_wrap_is_isolated_and_read_out(cx: &mut TestAppContext) {
    let value = |word: &str| format!("\u{5e9}\u{5dc}\u{5d5}\u{5dd} {word}\u{202e}");
    let mut approval = launch("build");
    let ApprovalAction::Launch {
        verb,
        host_name,
        cwd,
        mut launch,
        ..
    } = approval.action
    else {
        panic!("expected a launch approval");
    };
    let SessionLaunch::Agent { selection, .. } = &mut launch else {
        panic!("expected a structured launch approval");
    };
    selection.permissions = Some(LaunchPermission::Custom);
    selection.permission_flags = Some(vec![value("flag")]);
    approval.action = ApprovalAction::LaunchWithPrompt {
        verb,
        host_name,
        cwd,
        repo: None,
        title: Some(value("title")),
        launch,
        source: None,
        prompt: format!("{}\n\n{}", value("first"), value("last")),
    };
    // The flags are shown as shell words, so the expected text is the row's own.
    let flags = facts(&approval.action)
        .iter()
        .find_map(|fact| match fact {
            Fact::Value("permission flags", text) => Some(text.raw().to_owned()),
            _ => None,
        })
        .expect("premise: custom flags have a row");
    let drawn = Rc::new(RefCell::new(Drawn {
        approval,
        width: 660.,
        busy: false,
        refusal: Some(HostText::from_host(value("refused"))),
        pressed: Rc::default(),
    }));
    let nodes = frame(open(cx, drawn));
    let (left_to_right, first_letter) = ('\u{2066}', '\u{2068}');
    for (id, raw, isolate) in [
        ("approval-req-1-fact-title", value("title"), first_letter),
        ("approval-req-1-fact-permission flags", flags, left_to_right),
        ("approval-req-1-box-1-line-0", value("first"), first_letter),
        ("approval-req-1-box-1-line-2", value("last"), first_letter),
        (
            "approval-req-1-refusal-reason",
            value("refused"),
            first_letter,
        ),
    ] {
        let shown = escaped(&raw);
        let texts = painted(&nodes, id);
        assert_eq!(texts.len(), 1, "{id} is one text: {texts:?}");
        assert!(paints_isolated(&texts[0], &shown), "{id}: {texts:?}");
        assert!(texts[0].starts_with(isolate), "{id}: {texts:?}");
        let label = node(&nodes, id);
        assert_eq!(label.role, Some(Role::Label), "{id}");
        assert_eq!(label.label.as_deref(), Some(shown.as_str()), "{id}");
    }
    assert!(
        !nodes
            .iter()
            .any(|node| node.element_id.as_deref() == Some("approval-req-1-box-1-line-1")),
        "an empty line has nothing to read out"
    );
}

// ---- Layout ---------------------------------------------------------------------------------------------------------

/// R-TV19V: labels may stack above values in a narrow pane. At the narrow width a fact's label sits above its value;
/// in a wide card it sits to the value's left. A clipped value gets named keyboard entry so the user can read its end.
#[gpui::test]
fn a_narrow_card_stacks_labels_above_values(cx: &mut TestAppContext) {
    let drawn = Rc::new(RefCell::new(Drawn {
        approval: launch("build"),
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let cx = open(cx, drawn.clone());
    let place = |cx: &mut VisualTestContext| {
        let nodes = frame(cx);
        let texts = texts_within(&nodes, "approval-req-1-card");
        let at = |wanted: &str| {
            texts
                .iter()
                .find(|text| text.text.as_ref() == wanted)
                .map(|text| text.bounds.origin)
                .unwrap_or_else(|| panic!("{wanted} painted"))
        };
        (at("Folder"), at("/work/project"))
    };
    let (label, value) = place(cx);
    assert!(
        value.x > label.x && (value.y - label.y).abs() < px(4.),
        "wide: value beside its label"
    );
    drawn.borrow_mut().width = f32::from(NARROW_WIDTH) - 60.;
    test_support::redraw(cx);
    let (label, value) = place(cx);
    assert!(
        value.y > label.y && (value.x - label.x).abs() < px(4.),
        "narrow: value under its label"
    );
    let id = "approval-req-1-fact-folder";
    assert!(!node(&frame(cx), id).flags.focusable, "short folders fit");
    if let ApprovalAction::Launch { cwd, .. } = &mut drawn.borrow_mut().approval.action {
        *cwd = format!("/work/{}/last", "directory/".repeat(16));
    }
    let text = |cx: &mut VisualTestContext| texts_within(&frame(cx), id).remove(0);
    let before = text(cx);
    assert!(before.visible_bounds.right() < before.bounds.right());
    assert_eq!(node(&frame(cx), id).label.as_deref(), Some("Folder"));
    test_support::keys(cx, "tab tab");
    assert_eq!(test_support::focused_id(cx).as_deref(), Some(id));
    test_support::keys(cx, "end");
    let after = text(cx);
    assert!(after.bounds.left() < before.bounds.left());
    assert_eq!(after.bounds.right(), after.visible_bounds.right());
}

/// R-3PVQA: the compact From line shows "the session title, quoted and ellipsized, with its text on hover". The old app
/// checked an ordinary title at the usual card width and in a narrow card ("a requester session title stays on one line
/// with its full hover text"): a narrow card must cut the title short rather than spend the answers' room on wrapped
/// requester words, and the whole title must stay reachable on hover. Specified: a card from devbox's session "migrate
/// authentication tokens", 660 pixels wide, paints the whole title on one line; 296 pixels wide (a 320-pixel pane's
/// card) it paints it on one line still, cut short with "…" and inside the card; and the pointer resting on it then
/// shows the whole title.
#[gpui::test]
fn a_requester_title_is_cut_to_one_line_in_a_narrow_card_with_the_whole_title_on_hover(
    cx: &mut TestAppContext,
) {
    const TITLE: &str = "migrate authentication tokens";
    let mut approval = launch("devbox");
    approval.session.title = Some(TITLE.to_owned());
    let drawn = Rc::new(RefCell::new(Drawn {
        approval,
        width: 660.,
        busy: false,
        refusal: None,
        pressed: Rc::default(),
    }));
    let cx = open(cx, drawn.clone());
    // One line is the height the From line's own "From" paints at, the title sharing its line height; the title is one
    // painted text, whose height counts its lines.
    let title = |cx: &mut VisualTestContext| {
        let nodes = frame(cx);
        let painted = texts_within(&nodes, "approval-req-1-from-title");
        assert_eq!(
            painted.len(),
            1,
            "the title is one painted text: {painted:?}"
        );
        let line = texts_within(&nodes, "approval-req-1-card")
            .into_iter()
            .find(|text| text.text.as_ref() == "From")
            .expect("the From line paints From")
            .bounds
            .size
            .height;
        let card = node(&nodes, "approval-req-1-card").bounds;
        (painted[0].clone(), line, card)
    };
    let (wide, line, _) = title(cx);
    assert_eq!(
        wide.text.as_ref(),
        TITLE,
        "the usual width shows the whole title"
    );
    assert!(
        wide.bounds.size.height <= line + px(0.5),
        "on one line: {:?} against a line of {line:?}",
        wide.bounds
    );

    drawn.borrow_mut().width = 296.;
    test_support::redraw(cx);
    let (narrow, line, card) = title(cx);
    let kept = narrow
        .text
        .strip_suffix('…')
        .unwrap_or_else(|| panic!("cut short with an ellipsis: {:?}", narrow.text));
    assert!(
        !kept.is_empty() && kept.len() < TITLE.len() && TITLE.starts_with(kept),
        "the cut keeps the title's start: {:?}",
        narrow.text
    );
    assert!(
        narrow.bounds.size.height <= line + px(0.5),
        "still on one line: {:?} against a line of {line:?}",
        narrow.bounds
    );
    assert!(
        narrow.bounds.right() <= card.right(),
        "the cut title stays inside the card: {:?} in {card:?}",
        narrow.bounds
    );

    let at = test_support::center(cx, "approval-req-1-from-title");
    cx.simulate_mouse_move(at, None, Modifiers::none());
    test_support::settle(cx);
    test_support::advance(cx, layers::HOVER_DELAY);
    assert_eq!(
        cx.update(|window, cx| layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string())
            .as_deref(),
        Some(TITLE),
        "the hover help is the whole title"
    );
}

/// An approval is only worth something if the card shows what is being approved (R-07RYQ), and a selector draws as
/// nothing: a folder or command holding one would look exactly like the ordinary folder or command it is not.
///
/// Specified: a command launch whose folder ends in an emoji selector after a letter, whose command holds a Mongolian
/// selector and a second emoji selector after an emoji's own, and whose first message holds a text selector paints each
/// of them as `<U+...>`; the folder's row gives assistive technology the same spelling. The heart and the keycap in the
/// same command and message are painted as the emoji they are.
#[gpui::test]
fn hidden_selectors_on_the_card_are_spelled_out_and_emoji_are_not(cx: &mut TestAppContext) {
    let command = CommandLaunch {
        custom_agent: None,
        command: "deploy a\u{180b}b \u{2764}\u{fe0f}\u{fe0f}".to_owned(),
        yolo: true,
        agent: None,
        resume: None,
    };
    assert!(
        command.validate().is_ok(),
        "premise: the helm admits the command, so the card is where the user can notice"
    );
    let mut approval = launch("build");
    approval.action = ApprovalAction::LaunchWithPrompt {
        verb: LaunchVerb::Create,
        host_name: "box".to_owned(),
        cwd: "/work/project\u{fe0f}".to_owned(),
        repo: None,
        title: None,
        launch: SessionLaunch::Command(command),
        source: None,
        prompt: "step 1\u{fe0f}\u{20e3} then \u{2764}\u{fe0e}".to_owned(),
    };
    let nodes = drawn_nodes(cx, approval);
    let lines: Vec<String> = painted(&nodes, "approval-req-1-card")
        .iter()
        .map(|line| crate::host_text::tests::painted_words(line))
        .collect();
    for shown in [
        "/work/project<U+FE0F>",
        "deploy a<U+180B>b \u{2764}\u{fe0f}<U+FE0F>",
        "step 1\u{fe0f}\u{20e3} then \u{2764}<U+FE0E>",
    ] {
        assert!(
            lines.iter().any(|line| line == shown),
            "{shown:?} is painted: {lines:?}"
        );
    }
    assert_fact_label(&nodes, "Folder: /work/project<U+FE0F>");
}
