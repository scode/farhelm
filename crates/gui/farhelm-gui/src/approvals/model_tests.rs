//! Tests of what an approval card shows and offers, for every request kind, without a window.
//!
//! These port the old app's card tests at the reference commit (re-expressed for the model, which the drawing only lays
//! out) and add one card per request kind with every fact and answer it must carry. They matter because a card is the
//! basis for the user's decision before an agent acts. A fact left out, a value shown as the app's own words, or an
//! Always allow offered where R-KWAT6 forbids it would let an approval cover something the user never saw.

use farhelm_helm_client::Collections;
use farhelm_proto::approvals::{
    ApprovalAction, ApprovalAnswer, ApprovalLaunchKind, ApprovalSession, HostFieldChange,
    LaunchVerb, PendingApproval, QuickLaunchCard, StopFacts, StopStatus, TemplateKeyCard,
    TemplateShortcutCard,
};
use farhelm_proto::environment::{CreationOwnership, CreationScope};
use farhelm_proto::host_appearance::{HostColor, HostIcon};
use farhelm_proto::launcher::{TemplateDestination, TemplateFields, TemplateNameKind};
use farhelm_proto::recipes::RecipeSize;
use farhelm_proto::ui_channel::{Collection, CollectionState, KeyedEntry};
use farhelm_proto::{
    AgentKind, CommandLaunch, DeleteGuard, LaunchHarness, LaunchPermission, LaunchSelection, Place,
    SessionLaunch, SessionRef,
};

use super::model::{
    ALLOW_HELP, Answer, AnswerHelp, AnswerLabel, COPY, COPY_HELP, COPY_ID, Card, ChipKind, Chips,
    DENY_HELP, FROM_COPY_NAME, FROM_HOST, FROM_ID_LABEL, Fact, LeadNote, ON_HOST_ONLY,
    OWN_HOST_HELP, Shape, TRUSTED_WORKSPACE, TUNNEL_HELP, TunnelOffer, count, custom_agent_name,
    kind, selected, summary, waiting_target,
};
use crate::host_text::HostText;
use crate::permission::Shield;
use crate::session_list::delete::MANAGED_CHECKOUT;
use crate::session_list::environment_tests::{Provider, connected, environment_host, registry};

// ---- Fixtures -------------------------------------------------------------------------------------------------------

/// A helm entry UUID for full session references.
const ENTRY: &str = "7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d";

/// A full session reference built with the protocol's own formatter, so every fixture also stays inside the helm's ID
/// bounds.
fn reference(bare: &str) -> String {
    SessionRef::new(ENTRY, bare)
        .expect("a fixture bare ID within bounds")
        .to_string()
}

/// A session the helm knows nothing about but its reference.
fn unknown(id: &str) -> ApprovalSession {
    ApprovalSession {
        id: id.to_owned(),
        title: None,
        host_name: None,
        launch_kind: None,
    }
}

/// What the helm sends for a new environment from a recipe sized for Tensorlake, whichever `place` it goes to.
fn environment_scope(place: Place) -> CreationScope {
    CreationScope::new(
        "dev",
        place,
        CreationOwnership::Session,
        Some(RecipeSize {
            cpus: 2,
            memory_gb: 4,
            disk_gb: 20,
        }),
    )
}

/// The fact that discloses the billed preparation of [`environment_scope`]'s sandbox.
fn preparation() -> Fact {
    Fact::Composed(
        "preparation",
        "If Farhelm needs to prepare a snapshot, Tensorlake bills for a temporary sandbox using 2 CPUs, 4 GB memory \
         and up to 20 GB disk. Farhelm won't build a missing snapshot."
            .into(),
    )
}

/// A waiting request from `host` asking for `action`, from a session titled "asker".
fn request(id: &str, host: &str, action: ApprovalAction) -> PendingApproval {
    PendingApproval {
        id: id.to_owned(),
        host_id: 7,
        host_name: host.to_owned(),
        session: ApprovalSession {
            id: reference("asker"),
            title: Some("asker".to_owned()),
            host_name: Some(host.to_owned()),
            launch_kind: None,
        },
        action,
        own_host_session_action: false,
        expires_at_ms: 1,
    }
}

/// Most requests carry everything the card needs, even with an empty catalog.
fn card_of(approval: &PendingApproval, tunnel: TunnelOffer) -> Card {
    Card::of(approval, tunnel, &Collections::default())
}

/// Facts before the card separates out its boxes, with no registrations to look up.
pub(super) fn facts(action: &ApprovalAction) -> Vec<Fact> {
    super::model::facts(action, &Collections::default())
}

/// The same registrations feed the window tests and the model. A different command in the catalog
/// lets the tests catch a card that substitutes it for the saved launch.
pub(super) fn custom_agents(entries: &[(&str, &str)]) -> CollectionState {
    CollectionState {
        collection: Collection::CustomAgents,
        meta: crate::test_support::meta(&entries.iter().map(|&(id, _)| id).collect::<Vec<_>>()),
        entries: entries
            .iter()
            .map(|&(id, name)| KeyedEntry {
                key: id.into(),
                value: serde_json::json!({
                    "id": id, "display_name": name, "command": "current-agent",
                    "supports_resumption": true, "supports_reporting": false,
                }),
            })
            .collect(),
    }
}

/// Use the client's ordinary decoder so the model sees the same lookup keys as the region.
pub(super) fn catalog(id: &str, name: &str) -> Collections {
    let mut collections = Collections::default();
    collections.install(&[
        farhelm_helm_client::collections::decode_state(custom_agents(&[(id, name)])).unwrap(),
    ]);
    collections
}

/// A host value fact, written the way the tests expect it.
fn value(key: &'static str, raw: &str) -> Fact {
    Fact::Value(key, HostText::from_host(raw))
}

/// A boxed host value fact.
fn boxed(key: &'static str, raw: &str) -> Fact {
    Fact::Box(key, HostText::from_host(raw))
}

/// An agent launch selection with nothing chosen beyond the agent type.
fn selection(harness: LaunchHarness) -> LaunchSelection {
    LaunchSelection {
        custom_agent: None,
        harness,
        model: None,
        effort: None,
        permissions: None,
        permission_flags: None,
        wrapper_prefix: None,
        container: None,
        guarded_reviewer: None,
        workspace_trust: None,
    }
}

/// An agent launch with no separate resume command. A direct agent can still resume over its protocol.
fn agent(selection: LaunchSelection, start: &[&str]) -> SessionLaunch {
    SessionLaunch::Agent {
        custom_reporting: None,
        selection,
        start: start.iter().map(|word| (*word).to_owned()).collect(),
        resume: None,
    }
}

/// A command launch with its assertion and optional resume.
fn command(command: &str, yolo: bool, resume: Option<&str>) -> SessionLaunch {
    SessionLaunch::Command(CommandLaunch {
        custom_agent: None,
        command: command.to_owned(),
        yolo,
        agent: None,
        resume: resume.map(str::to_owned),
    })
}

/// An ordinary create of `launch` on host "box" in `/w`.
fn create(launch: SessionLaunch) -> ApprovalAction {
    ApprovalAction::Launch {
        verb: LaunchVerb::Create,
        host_name: "box".to_owned(),
        cwd: "/w".to_owned(),
        repo: None,
        title: None,
        launch,
        source: None,
    }
}

/// The Permissions row of a list of facts.
fn chips(facts: &[Fact]) -> Vec<&Chips> {
    facts
        .iter()
        .filter_map(|fact| match fact {
            Fact::Permission(chips) => Some(chips),
            _ => None,
        })
        .collect()
}

/// The answers a card offers, in order.
fn offered(card: &Card) -> Vec<ApprovalAnswer> {
    card.answers.iter().map(|answer| answer.answer).collect()
}

// ---- The waiting list -----------------------------------------------------------------------------------------------

/// R-8H1WV: the oldest request opens first; a chosen header stays expanded until it is answered or expires, after
/// which the oldest remaining request opens. Keeping the choice by identity is what stops an answer elsewhere in the
/// list from putting another request under the user's pointer in its place.
#[test]
fn the_oldest_request_opens_until_the_user_chooses_another_while_it_waits() {
    let stop = |id: &str| {
        request(
            id,
            "host",
            ApprovalAction::Stop {
                facts: None,
                target: unknown("t"),
            },
        )
    };
    let waiting = vec![stop("old"), stop("middle"), stop("new")];
    assert_eq!(selected(&waiting, None).map(|a| a.id.as_str()), Some("old"));
    assert_eq!(
        selected(&waiting, Some("new")).map(|a| a.id.as_str()),
        Some("new")
    );
    let answered_elsewhere = vec![stop("middle"), stop("new")];
    assert_eq!(
        selected(&answered_elsewhere, Some("new")).map(|a| a.id.as_str()),
        Some("new")
    );
    assert_eq!(
        selected(&answered_elsewhere, Some("old")).map(|a| a.id.as_str()),
        Some("middle"),
        "a chosen request that left gives way to the oldest remaining one, never its old position"
    );
    assert!(selected(&[], Some("old")).is_none());
    assert_eq!(count(3), "1 of 3 waiting");
}

// ---- Facts and their layout -----------------------------------------------------------------------------------------

/// Security-relevant URL and flag tails wrap in full, and only technical destinations scroll sideways; long texts
/// leave the fact list for boxes of their own, so the layout can shrink them before the fact list scrolls (R-NXJE0,
/// R-ZGZWJ).
#[test]
fn facts_keep_their_layout_contracts() {
    for key in [
        "folder",
        "managed checkout of",
        "ssh destination",
        "destination",
    ] {
        assert_eq!(value(key, "v").shape(), Shape::OneLine, "{key}");
    }
    for key in ["URL", "permission flags"] {
        assert_eq!(value(key, "v").shape(), Shape::WrappedMono, "{key}");
    }
    for key in ["title", "host", "new session on host"] {
        assert_eq!(value(key, "v").shape(), Shape::Wrapped, "{key}");
    }
    assert_eq!(value("permissions", "Guarded").shape(), Shape::Chip);
    assert_eq!(Fact::Words("claimed YOLO", "yes").shape(), Shape::Chip);
    assert_eq!(
        Fact::CopyIdentity("session id", "full".into()).shape(),
        Shape::OneLine
    );

    let card = card_of(
        &request("r", "host", create(command("agent --go", false, None))),
        TunnelOffer::NotOffered,
    );
    assert!(card.boxes.iter().all(|fact| matches!(fact, Fact::Box(..))));
    assert!(card.facts.iter().all(|fact| !matches!(fact, Fact::Box(..))));
    assert_eq!(card.boxes, vec![boxed("command", "agent --go")]);
    // A prompt is prose in the interface face; a command, a resume command and wrapper words are read character by
    // character in the monospace face (the card draws a box's face from its shape).
    for key in ["initial prompt", "prompt"] {
        assert_eq!(boxed(key, "v").shape(), Shape::Wrapped, "{key}");
    }
    for key in [
        "command",
        "resume command",
        "wrapper prefix",
        "agent-supplied wrapper",
    ] {
        assert_eq!(boxed(key, "v").shape(), Shape::WrappedMono, "{key}");
    }
}

/// Labels are the app's words in sentence case; the requester's and the new session's redundant context is dropped,
/// and copy buttons name what they copy with the noun kept lowercase, so a card acting on another session never shows
/// two facts or two Copy buttons that say the same thing.
#[test]
fn labels_and_copy_names_follow_the_old_cards_words() {
    assert_eq!(
        Fact::CopyIdentity("session id", String::new()).label(),
        "Session ID"
    );
    assert_eq!(
        Fact::CopyIdentity("copied session id", String::new()).label(),
        "Copied session ID"
    );
    assert_eq!(value("ssh destination", "d").label(), "SSH destination");
    assert_eq!(value("new session on host", "h").label(), "On host");
    assert_eq!(value("URL", "u").label(), "URL");
    assert_eq!(
        Fact::Words("⚡ quick launch", "w").label(),
        "⚡ Quick launch"
    );
    assert_eq!(Fact::Words("resume command", "none").label(), "Resume");
    assert_eq!(
        boxed("resume command", "r").label(),
        "Resume command",
        "a box keeps every word"
    );
    assert_eq!(
        Fact::CopyIdentity("session id", String::new())
            .copy_name()
            .as_deref(),
        Some("Copy session ID")
    );
    assert_eq!(value("folder", "f").copy_name(), None);
}

/// Literal escape text, formatting characters and spaces used to share one visible spelling. Every target and source
/// reference stays a copyable identity carrying its complete raw reference, which the strict identity spelling then
/// draws distinctly; a target that came out as ordinary host text could pose as another session.
#[test]
fn session_references_stay_raw_copyable_identities() {
    for bare in [
        "peer<U+200B>",
        "peer\u{200b}",
        " peer ",
        "peer  id",
        reference("x").as_str(),
    ] {
        let id = reference(bare);
        let target = ApprovalSession {
            id: id.clone(),
            title: Some("a session title".into()),
            host_name: Some("a host".into()),
            launch_kind: None,
        };
        for action in [
            ApprovalAction::Stop {
                facts: None,
                target: target.clone(),
            },
            ApprovalAction::Rename {
                target: target.clone(),
                title: "t".into(),
            },
            ApprovalAction::Delete {
                target: target.clone(),
                guard: DeleteGuard::Unconditional,
                managed_checkout: Some(false),
            },
            ApprovalAction::Restart {
                folder: None,
                target: target.clone(),
                stop_if_running: false,
                launch: None,
            },
        ] {
            let identities: Vec<_> = facts(&action)
                .into_iter()
                .filter_map(|fact| match fact {
                    Fact::CopyIdentity(key, raw) => Some((key, raw)),
                    _ => None,
                })
                .collect();
            assert_eq!(
                identities,
                vec![("session id", id.clone())],
                "{}",
                kind(&action)
            );
        }
    }
}

/// The From line keeps host, title and ID apart, and keeps the complete raw reference for its hover, accessible name
/// and Copy ID; a session the helm does not know by title says so in the app's words.
#[test]
fn the_from_line_keeps_its_parts_apart_and_the_full_reference_raw() {
    let mut approval = request(
        "r",
        "build\u{202e}host",
        ApprovalAction::Stop {
            facts: None,
            target: unknown("t"),
        },
    );
    approval.session = ApprovalSession {
        id: reference("1234567\u{200b}middle\u{202e}"),
        title: Some("“quoted” title".into()),
        host_name: None,
        launch_kind: None,
    };
    let from = card_of(&approval, TunnelOffer::NotOffered).from;
    assert_eq!(from.host.accessible_name().as_ref(), "build<U+202E>host");
    assert_eq!(from.title, Some(HostText::from_host("“quoted” title")));
    assert_eq!(from.id, reference("1234567\u{200b}middle\u{202e}"));

    approval.session = unknown("not a reference");
    let from = card_of(&approval, TunnelOffer::NotOffered).from;
    assert_eq!((from.title, from.id.as_str()), (None, "not a reference"));
}

/// The header has room for one target. Use the existing session title even for Rename,
/// and prefer a launch's intended title to the checkout or folder it will use.
#[test]
fn waiting_targets_distinguish_every_kind_of_request() {
    for request in super::region_tests::every_kind() {
        let expected = match request.id.as_str() {
            "launch" => value("title", "child"),
            "launch-with-prompt"
            | "launch-with-agent-wrapper"
            | "launch-with-goal"
            | "launch-with-conversation" => {
                value("folder", &format!("/srv/{}", "nested-folder/".repeat(12)))
            }
            "launch-environment-v2" => value("recipe", "dev"),
            "rename" | "stop" | "prompt" | "delete" | "replace" | "restart"
            | "restart-with-goal" => value("session", "target title"),
            "template-write" | "template-write-with-shortcuts" | "template-delete" => {
                value("template", "t")
            }
            "host-add" => value("host", "new"),
            "host-edit" | "host-remove" => value("host", "build-box"),
            "open-url" => Fact::Identity("site", "example.com".into()),
            other => panic!("missing expected target for {other}"),
        };
        assert_eq!(
            waiting_target(&request.action),
            Some(expected),
            "{}",
            request.id
        );
    }
    let mut launch = create(command("build", false, None));
    if let ApprovalAction::Launch { repo, title, .. } = &mut launch {
        *title = None;
        *repo = Some("owner/project".into());
    }
    assert_eq!(
        waiting_target(&launch),
        Some(value("checkout", "owner/project"))
    );
    assert_eq!(
        waiting_target(&ApprovalAction::HostAdd {
            alias: None,
            destination: "builder".into(),
            tailscale: false
        }),
        Some(value("host", "builder"))
    );
    let mut target = unknown(&reference("bare"));
    target.title = Some(String::new());
    assert_eq!(
        waiting_target(&ApprovalAction::Stop {
            target,
            facts: None
        }),
        Some(Fact::Identity("session ID", reference("bare")))
    );
}

/// Decode the live registry independently of a card's frozen request name. In particular, a new
/// alias in the registry must not replace the one carried by the request.
pub(super) fn environment_catalog(provider: Provider) -> Collections {
    let host = environment_host(provider, connected());
    let mut collections = Collections::default();
    collections
        .install(&[farhelm_helm_client::collections::decode_state(registry(&host)).unwrap()]);
    collections
}

/// Only the requesting host has a registry ID. Even when a target's alias matches,
/// the target fact must keep the exact name alone.
#[test]
fn environment_requests_keep_their_exact_name_and_target_facts() {
    let mut target = unknown(&reference("target"));
    target.host_name = Some("original alias".into());
    let mut approval = request(
        "r",
        "original alias",
        ApprovalAction::Stop {
            target,
            facts: None,
        },
    );
    approval.host_id = 2;
    for (provider, expected) in [
        (Provider::Sandbox, "dev sandbox (original alias)"),
        (
            Provider::Container,
            "dev container on Build machine (original alias)",
        ),
    ] {
        let card = Card::of(
            &approval,
            TunnelOffer::NotOffered,
            &environment_catalog(provider),
        );
        assert_eq!(card.from.host.accessible_name().as_ref(), expected);
        assert!(
            card.facts
                .contains(&value("session's host", "original alias"))
        );
    }
}

// ---- Permission chips -----------------------------------------------------------------------------------------------

/// The chip's description says what Farhelm does not know: a command launch's YOLO claim is the launcher's unchecked
/// assertion, a saved agent mode can be treated as YOLO, and an unclassified launch predates launch kinds. Losing
/// these words would make a claim or an unknown read like Farhelm's verdict. The asserted chips' own words say
/// "Asserted" for the same reason.
#[test]
fn permission_chips_say_what_farhelm_did_not_check() {
    for asserted in [ChipKind::AssertedYolo, ChipKind::AssertedNotYolo] {
        assert!(asserted.description().contains("not verified by Farhelm"));
    }
    assert!(
        ChipKind::Unknown
            .description()
            .contains("permissions weren't recorded")
    );
    assert_eq!(ChipKind::AssertedYolo.label(), "Claimed YOLO");
    assert_eq!(ChipKind::AssertedNotYolo.label(), "Claimed not YOLO");
}

/// A launch's chip comes from the session list's own shield, for every agent type and mode it offers: custom flags
/// stay YOLO, guarded carries the agent's own name for the mode, the flags stay an inspectable fact, and the chip warns
/// exactly when the session list draws a YOLO shield. Start and Resume cards agree.
#[test]
fn launch_chips_follow_the_session_lists_shield_for_every_mode() {
    for &harness in LaunchHarness::ALL {
        for permission in LaunchPermission::ALL {
            if !harness.offers_permission(permission) {
                continue;
            }
            let expected = match permission {
                LaunchPermission::Guarded => ChipKind::Guarded,
                LaunchPermission::Yolo | LaunchPermission::Custom => ChipKind::Yolo,
                LaunchPermission::Approve => ChipKind::Approve,
                LaunchPermission::SmartApprove => ChipKind::SmartApprove,
                LaunchPermission::Chat => ChipKind::Chat,
            };
            let launch = agent(
                LaunchSelection {
                    permissions: Some(permission),
                    // Only Custom carries flags: the helm refuses flags on any other mode.
                    permission_flags: (permission == LaunchPermission::Custom)
                        .then(|| vec!["--example-mode".into()]),
                    ..selection(harness)
                },
                &["agent"],
            );
            let restart = ApprovalAction::Restart {
                folder: None,
                target: unknown("s"),
                stop_if_running: false,
                launch: Some(launch.clone()),
            };
            for facts in [facts(&create(launch.clone())), facts(&restart)] {
                let rows = chips(&facts);
                assert_eq!(rows.len(), 1, "{harness:?} {permission:?}");
                let row = rows[0];
                assert_eq!(row.kind, expected, "{harness:?} {permission:?}");
                assert_eq!(
                    Some(row.shield()),
                    crate::permission::permission(&launch, false)
                );
                assert_eq!(row.warning(), row.shield() == Shield::Yolo);
                assert_eq!(
                    row.guarded.is_some(),
                    permission == LaunchPermission::Guarded
                );
                assert_eq!(
                    facts.contains(&value("permission flags", "--example-mode")),
                    permission == LaunchPermission::Custom,
                    "custom flags stay an inspectable fact"
                );
            }
        }
    }
}

/// The wire words can be unfamiliar or ambiguous, in particular for the two generations of Grok.
/// Pin the names a user recognizes from the rest of the app (R-PQBQ7).
#[test]
fn launch_cards_name_agents_by_product() {
    for (harness, product) in [
        (LaunchHarness::AntigravityAcp, "Antigravity (Farhelm)"),
        (LaunchHarness::CodexDirect, "Codex (Farhelm)"),
        (LaunchHarness::Grok, "Grok (old)"),
        (LaunchHarness::GrokBuild, "Grok Build 2.x"),
        (LaunchHarness::Claude, "Claude Code"),
        (LaunchHarness::Muse, "Muse Code"),
    ] {
        let action = create(agent(selection(harness), &["agent"]));
        assert!(
            facts(&action).contains(&Fact::Words("agent", product)),
            "{harness:?}"
        );
    }
}

/// The ID distinguishes registrations that share a name. Check the exact rows on either side of
/// deletion and the name that controls the pause, since missing either update could leave a stale offer.
fn assert_custom_agent(action: ApprovalAction, label: &'static str) {
    let approval = request("r", "box", action);
    let registered = catalog("acme-code", "Acme Code");
    let missing = Collections::default();
    let saved = Card::of(&approval, TunnelOffer::NotOffered, &missing);
    let named = Card::of(&approval, TunnelOffer::NotOffered, &registered);
    assert_eq!(
        named.boxes, saved.boxes,
        "a registration cannot change the commands"
    );
    for (card, collections, name) in [
        (named, &registered, Some("Acme Code")),
        (saved, &missing, None),
    ] {
        assert!(card.facts.contains(&Fact::Words(label, "Custom agent")));
        let mut expected = Vec::new();
        if let Some(name) = name {
            expected.push(value("custom agent", name));
        }
        expected.push(Fact::Identity("custom agent ID", "acme-code".into()));
        let rows: Vec<_> = card
            .facts
            .into_iter()
            .filter(|row| matches!(row.key(), "custom agent" | "custom agent ID"))
            .collect();
        assert_eq!(rows, expected, "{}", card.heading);
        assert_eq!(
            custom_agent_name(&approval.action, collections).as_deref(),
            name
        );
    }
}

/// Both an agent selection and a command declaration name a registration. Restart can still
/// run the saved launch after that registration disappears, so it needs the same ID fallback.
#[test]
fn custom_launch_and_restart_cards_keep_the_registration_id() {
    let structured = agent(
        LaunchSelection {
            custom_agent: Some("acme-code".into()),
            ..selection(LaunchHarness::Custom)
        },
        &["saved-agent"],
    );
    let declared = SessionLaunch::Command(CommandLaunch {
        command: "saved-agent".into(),
        resume: Some("saved-agent --resume {conversation}".into()),
        agent: Some(LaunchHarness::Custom),
        custom_agent: Some("acme-code".into()),
        yolo: true,
    });
    assert_custom_agent(
        ApprovalAction::LaunchEnvironment {
            verb: LaunchVerb::Create,
            scope: environment_scope(Place::TensorlakeAccount),
            place_name: None,
            cwd: "~".into(),
            repo: None,
            title: None,
            launch: structured.clone(),
            source: None,
            prompt: None,
        },
        "agent",
    );
    for (launch, label) in [(structured, "agent"), (declared, "declared agent")] {
        assert_custom_agent(create(launch.clone()), label);
        assert_custom_agent(
            ApprovalAction::Restart {
                target: unknown(&reference("target")),
                stop_if_running: false,
                folder: None,
                launch: Some(launch),
            },
            label,
        );
    }
}

/// A saved launch with no recorded mode warns as YOLO. Guarded names the
/// agent's mode in one line.
#[test]
fn an_agent_launch_names_its_permission_in_one_line() {
    let row = |permissions| {
        chips(&facts(&create(agent(
            LaunchSelection {
                permissions,
                ..selection(LaunchHarness::Claude)
            },
            &["claude"],
        ))))
        .into_iter()
        .next()
        .cloned()
        .expect("a launch card has a Permissions row")
    };
    let guarded = row(Some(LaunchPermission::Guarded));
    assert_eq!(
        (
            guarded.kind,
            guarded.guarded,
            guarded.trust,
            guarded.warning()
        ),
        (
            ChipKind::Guarded,
            Some("Guarded · Claude auto mode"),
            None,
            false
        )
    );
    assert_eq!(guarded.description(), "Guarded · Claude auto mode");
    let unclassified = row(None);
    assert_eq!(
        (
            unclassified.kind,
            unclassified.guarded,
            unclassified.warning()
        ),
        (ChipKind::Yolo, None, true)
    );
    assert_eq!(unclassified.description(), ChipKind::Yolo.description());
}

/// Launch and Restart cards explain trust without making the user interpret command flags. Only Codex (Farhelm)
/// needs the same warning for false and unset, since either can let Codex save folder trust.
/// Claude (Farhelm) needs the current switch even on Restart. Resuming can
/// also cost money, so the warning belongs above the command. Other Restart cards
/// explain the original launch even if the current switch has changed.
#[test]
fn launch_and_restart_cards_explain_stored_workspace_trust() {
    for &harness in LaunchHarness::ALL {
        let choices: &[Option<bool>] = if harness.offers_workspace_trust() {
            &[Some(true), Some(false), None]
        } else {
            &[None]
        };
        for &workspace_trust in choices {
            let launch = agent(
                LaunchSelection {
                    workspace_trust,
                    ..selection(harness)
                },
                &["agent"],
            );
            for (action, explanation, codex_warning) in [
                (
                    create(launch.clone()),
                    if crate::harness::codex_can_save_trust(harness) {
                        super::model::CODEX_TRUSTED_WORKSPACE
                    } else if harness == LaunchHarness::GrokBuild {
                        super::model::REMEMBERED_TRUSTED_WORKSPACE
                    } else {
                        TRUSTED_WORKSPACE
                    },
                    "Farhelm leaves folder trust to Codex for this session. If the project has no saved trust choice, \
                     Codex (Farhelm) can save trust automatically before your first message when it has write access. \
                     Later Codex sessions can then load the project's settings.",
                ),
                (
                    ApprovalAction::Restart {
                        folder: harness
                            .requires_claude_consent()
                            .then(|| "/bound\nfolder".into()),
                        target: unknown("s"),
                        stop_if_running: false,
                        launch: Some(launch.clone()),
                    },
                    if harness == LaunchHarness::GrokBuild {
                        "Saved when this session was started. Repository hooks, settings, and commands can run without asking. \
                         Grok keeps trusting the folder, or its whole git repository, after the session ends and outside Farhelm."
                    } else {
                        "Saved when this session was started. Repository hooks, settings, and commands can run without asking."
                    },
                    "Farhelm left folder trust to Codex when this session started. If the project has no saved trust choice, \
                     Codex (Farhelm) can save trust automatically before your first message when it has write access. \
                     Later Codex sessions can then load the project's settings.",
                ),
            ] {
                let card = facts(&action);
                if matches!(action, ApprovalAction::Restart { .. }) {
                    assert_eq!(
                        card.contains(&value("folder", "/bound\nfolder")),
                        harness.requires_claude_consent()
                    );
                }
                assert_eq!(
                    card.first()
                        == Some(&Fact::Words(
                            "risk",
                            crate::session_list::restart::CLAUDE_WARNING
                        )),
                    harness.requires_claude_consent()
                        && matches!(action, ApprovalAction::Restart { .. })
                );
                let trust: Vec<_> = chips(&card)
                    .into_iter()
                    .map(|row| (row.trust, row.trust_description()))
                    .collect();
                if harness.is_shell() {
                    assert!(trust.is_empty(), "shells have no permissions row");
                } else {
                    let expected = match workspace_trust {
                        Some(true) if harness.requires_claude_consent() => (
                            Some("Trusted workspace"),
                            Some(
                                "Requires folder trust in Settings → Agents → Claude Code, even on Restart. Project hooks, commands and servers can run without asking.",
                            ),
                        ),
                        Some(true) => (Some("Trusted workspace"), Some(explanation)),
                        Some(false) | None if crate::harness::codex_can_save_trust(harness) => {
                            (Some("Codex decides"), Some(codex_warning))
                        }
                        Some(false) => (Some("Not trusted"), None),
                        None => (None, None),
                    };
                    assert_eq!(trust, vec![expected], "{harness:?}");
                }
            }
        }
    }
    assert!(
        TRUSTED_WORKSPACE.starts_with(
            "Enabled in Settings, or automatically for sandbox and container sessions."
        )
    );
    // Allowing one Grok session changes later ones, which no other agent's card has to say.
    assert_eq!(
        super::model::REMEMBERED_TRUSTED_WORKSPACE,
        "Enabled in Settings → Agents → Grok Build 2.x, or automatically in the session's own sandbox or container. \
         Repository hooks, settings, and commands can run without asking. Grok keeps trusting the folder, or its whole git repository, after the session ends and outside Farhelm."
    );
}

/// Grok trusts a folder for good because of `--trust`, whoever wrote it. With Farhelm's switch off, a `--trust` in the
/// user's Custom permission flags used to show only as a flag, so an Allow could change later Grok sessions unannounced.
/// The card must not point at the switch then, because turning it off wouldn't help.
///
/// Spec: Start and Restart cards explain the user's own flag unless Farhelm's choice already explains the same trust. A
/// word Grok reads as prompt text, and another agent's flag that lasts for one run, get no chip.
#[test]
fn cards_explain_the_users_own_lasting_trust_flag() {
    let own = (
        Some("Trusted workspace"),
        Some(
            "Set by a trust flag in this launch's Custom permission flags, not Settings. Repository hooks, \
             settings, and commands can run without asking. Grok keeps trusting the folder, or its whole git repository, after the session ends and outside Farhelm.",
        ),
    );
    for (harness, flags, workspace_trust, expected) in [
        (LaunchHarness::GrokBuild, &["--trust"][..], None, own),
        (LaunchHarness::GrokBuild, &["--trust"][..], Some(false), own),
        (LaunchHarness::GrokBuild, &["--trust-folder"][..], None, own),
        (
            LaunchHarness::GrokBuild,
            &["--", "--trust"][..],
            None,
            (None, None),
        ),
        (
            LaunchHarness::Muse,
            &["--trust-workspace"][..],
            None,
            (None, None),
        ),
    ] {
        let launch = agent(
            LaunchSelection {
                permissions: Some(LaunchPermission::Custom),
                permission_flags: Some(flags.iter().map(ToString::to_string).collect()),
                workspace_trust,
                ..selection(harness)
            },
            &["agent"],
        );
        for action in [
            create(launch.clone()),
            ApprovalAction::Restart {
                folder: None,
                target: unknown("s"),
                stop_if_running: false,
                launch: Some(launch.clone()),
            },
        ] {
            let card = facts(&action);
            let chip = chips(&card)[0];
            assert_eq!(
                (chip.trust, chip.trust_description()),
                expected,
                "{harness:?} {flags:?}"
            );
        }
    }
    let both = agent(
        LaunchSelection {
            permissions: Some(LaunchPermission::Custom),
            permission_flags: Some(vec!["--trust".into()]),
            workspace_trust: Some(true),
            ..selection(LaunchHarness::GrokBuild)
        },
        &["agent"],
    );
    assert_eq!(
        chips(&facts(&create(both)))[0].trust_description(),
        Some(super::model::REMEMBERED_TRUSTED_WORKSPACE)
    );
}

/// Grok trusts the folder in its own `--cwd`, for good. Farhelm no longer accepts that flag, but a session saved with it
/// restarts as it was, and its card would otherwise let the user think that the session's folder gets the trust.
///
/// Spec: a Restart card for a saved launch with trust, from Settings or the user's own flag, and `--cwd` among its
/// options says that the folder in that flag is the one trusted. Without trust there is nothing to say, and a `--cwd`
/// after a bare `--` is prompt text.
#[test]
fn a_restart_card_says_when_saved_flags_name_the_trusted_folder() {
    const ELSEWHERE: &str = "Grok trusts the folder given by --cwd in the flags shown, or its whole git repository, \
                             which may not be the session's folder.";
    for (flags, workspace_trust, source, elsewhere) in [
        (
            &["--cwd", "../b"][..],
            Some(true),
            Some("Saved when this session was started."),
            true,
        ),
        (
            &["--trust", "--cwd=/b"][..],
            None,
            Some("Set by a trust flag in this launch's Custom permission flags, not Settings."),
            true,
        ),
        (
            &["--trust", "--", "--cwd"][..],
            None,
            Some("Set by a trust flag in this launch's Custom permission flags, not Settings."),
            false,
        ),
        (&["--cwd", "/b"][..], None, None, false),
    ] {
        let launch = agent(
            LaunchSelection {
                permissions: Some(LaunchPermission::Custom),
                permission_flags: Some(flags.iter().map(ToString::to_string).collect()),
                workspace_trust,
                ..selection(LaunchHarness::GrokBuild)
            },
            &["agent"],
        );
        let card = facts(&ApprovalAction::Restart {
            folder: None,
            target: unknown("s"),
            stop_if_running: false,
            launch: Some(launch),
        });
        let description = chips(&card)[0].trust_description();
        match source {
            Some(source) => {
                let description = description.expect("trust is explained");
                assert!(description.starts_with(source), "{flags:?}: {description}");
                assert_eq!(
                    description.contains(ELSEWHERE),
                    elsewhere,
                    "{flags:?}: {description}"
                );
                assert_eq!(
                    description.contains("Grok keeps trusting the folder,"),
                    !elsewhere,
                    "{flags:?}: {description}"
                );
            }
            None => assert_eq!(description, None, "{flags:?}"),
        }
    }
}

/// An ordinary Codex launch leaves the choice to the terminal. Only its direct counterpart can save the choice
/// automatically before a prompt, so its approval must disclose the risk even with no override on the command.
#[test]
fn codex_direct_warns_before_starting_without_a_trust_override() {
    for (harness, expected) in [
        (LaunchHarness::Codex, None),
        (LaunchHarness::CodexDirect, Some("Codex decides")),
    ] {
        let launch = agent(
            LaunchSelection {
                permissions: Some(LaunchPermission::Guarded),
                ..selection(harness)
            },
            &["codex"],
        );
        let rows = facts(&create(launch));
        let chip = chips(&rows)[0];
        assert!(chip.guarded.is_some());
        assert_eq!(chip.trust, expected);
        assert_eq!(
            chip.trust_description()
                .is_some_and(|s| s.contains("before your first message")),
            expected.is_some()
        );
    }
}

// ---- Launch cards ---------------------------------------------------------------------------------------------------

/// An approval for Bash or Zsh tells the user which shell would start and shows its full wrapped command.
/// A shell lacks an agent permission mode, so the same card must omit its permissions row.
#[test]
fn a_shell_launch_card_names_the_shell_and_its_full_command() {
    for (harness, program, label) in [
        (LaunchHarness::Bash, "bash", "Bash"),
        (LaunchHarness::Zsh, "zsh", "Zsh"),
    ] {
        let selection = LaunchSelection {
            wrapper_prefix: Some(vec!["env".into(), "PROFILE=work".into()]),
            ..selection(harness)
        };
        let placeholder = farhelm_proto::session_launch::FARHELM_ARGS_PLACEHOLDER;
        let launch = agent(selection, &["env", "PROFILE=work", program, placeholder]);
        let facts = facts(&create(launch));
        assert!(facts.contains(&value("shell", label)));
        assert!(facts.contains(&boxed("command", &format!("env PROFILE=work {program}"))));
        assert!(chips(&facts).is_empty());
    }
}

/// A command launch's card shows the command and the resume command in full and calls the YOLO assertion the agent's
/// unchecked claim, never the app's verdict. Why: a later plain Restart runs the resume command without another YOLO
/// check, on the grounds that the user approved it here.
#[test]
fn a_command_launch_card_shows_both_commands_and_its_claim() {
    let facts = facts(&create(command(
        "agent --go",
        false,
        Some("agent --resume {conversation}"),
    )));
    assert!(facts.contains(&boxed("command", "agent --go")));
    assert!(facts.contains(&boxed("resume command", "agent --resume {conversation}")));
    let rows = chips(&facts);
    assert_eq!(
        (rows[0].kind, rows[0].guarded, rows[0].trust),
        (ChipKind::AssertedNotYolo, None, None)
    );
    assert!(facts.contains(&Fact::Words("title", "generated")));
    let yolo = create(command("agent --yolo", true, None));
    let yolo_facts = self::facts(&yolo);
    let rows = chips(&yolo_facts);
    assert_eq!(
        (rows[0].kind, rows[0].warning()),
        (ChipKind::AssertedYolo, true)
    );
    assert!(yolo_facts.contains(&Fact::Words("resume command", "none")));
}

/// A wrapped launch shows the agent's exact prefix, labelled as the agent's, beside the full start and resume commands;
/// only the raw prefix keeps its shell spelling, and the card needs the user's own Allow with no Always allow.
#[test]
fn an_agent_wrapper_card_names_the_agents_prefix() {
    let words = ["with-endpoint", "\"$PROFILE\"", "--"];
    let placeholder = farhelm_proto::session_launch::FARHELM_ARGS_PLACEHOLDER;
    let launch = SessionLaunch::Agent {
        custom_reporting: None,
        selection: LaunchSelection {
            wrapper_prefix: Some(words.iter().map(|word| (*word).to_owned()).collect()),
            ..selection(LaunchHarness::Claude)
        },
        start: [&words[..], &["claude", placeholder]]
            .concat()
            .into_iter()
            .map(str::to_owned)
            .collect(),
        resume: Some(
            [
                &words[..],
                &["claude", "--resume", "two words", placeholder],
            ]
            .concat()
            .into_iter()
            .map(str::to_owned)
            .collect(),
        ),
    };
    let action = ApprovalAction::LaunchWithAgentWrapper {
        verb: LaunchVerb::Create,
        host_name: "host".into(),
        cwd: "/work".into(),
        repo: None,
        title: None,
        launch,
        source: None,
        prompt: Some("first".into()),
    };
    let card = card_of(&request("r", "host", action), TunnelOffer::NotOffered);
    assert_eq!(card.kind, "launch_with_agent_wrapper");
    assert_eq!(
        card.boxes,
        vec![
            boxed("agent-supplied wrapper", "with-endpoint \"$PROFILE\" --"),
            boxed("command", "with-endpoint \"$PROFILE\" -- claude"),
            boxed(
                "resume command",
                "with-endpoint \"$PROFILE\" -- claude --resume 'two words'"
            ),
            boxed("initial prompt", "first"),
        ]
    );
    assert_eq!(
        offered(&card),
        vec![ApprovalAnswer::Allow, ApprovalAnswer::Deny]
    );
    assert!(card.notes[0].starts_with("The agent supplied this wrapper."));
}

/// One Allow can delete a session and start a different agent. Even without a session listing,
/// the card must name the old session, the loss and the full launch. A template prefix and an
/// agent prefix can have identical commands but only the latter can force a direct Allow.
#[test]
fn replace_shows_the_deletion_and_the_whole_new_launch() {
    let launch = agent(
        LaunchSelection {
            wrapper_prefix: Some(vec!["wrap".into()]),
            permissions: Some(LaunchPermission::Guarded),
            workspace_trust: Some(true),
            ..selection(LaunchHarness::Claude)
        },
        &["wrap", "claude"],
    );
    let mut target = unknown(&reference("source"));
    target.launch_kind = Some(ApprovalLaunchKind::Agent);
    target.title = Some("old".into());
    target.host_name = Some("box".into());
    let standalone = facts(&create(launch.clone()));
    assert_eq!(chips(&standalone).len(), 1);
    for (managed_checkout, resumable, agent_wrapper) in [
        (Some(true), true, true),
        (Some(false), false, false),
        (None, true, false),
    ] {
        let mut approval = request(
            "a",
            "box",
            ApprovalAction::Replace {
                target: target.clone(),
                guard: DeleteGuard::NoTabs,
                managed_checkout,
                resumable,
                host_name: "box".into(),
                cwd: "/work".into(),
                title: Some("new".into()),
                launch: launch.clone(),
                prompt: Some("first\nmessage".into()),
                agent_wrapper,
            },
        );
        approval.own_host_session_action = true;
        let card = card_of(&approval, TunnelOffer::NotOffered);
        assert_eq!(card.heading, "Replace a session and send a first message");
        assert!(card.facts.starts_with(&[
            value("session", "old"),
            Fact::CopyIdentity("session id", target.id.clone()),
            value("session's host", "box"),
            Fact::Words(
                "what deletion stops",
                "the agent (cancels if any terminal tab is open)"
            ),
        ]));
        assert!(card.facts.contains(&value("folder", "/work")));
        assert!(card.facts.contains(&value("title", "new")));
        assert_eq!(chips(&card.facts), chips(&standalone));
        assert!(card.facts.contains(&Fact::Words("resume command", "none")));
        assert_eq!(
            card.facts
                .iter()
                .find(|fact| fact.key() == "managed checkout"),
            match managed_checkout {
                Some(true) => Some(&Fact::Words(
                    "managed checkout",
                    "The new session keeps working in the same checkout with your changes."
                )),
                Some(false) => None,
                None => Some(&Fact::Words(
                    "managed checkout",
                    "Farhelm can't verify whether the new session will use the same checkout."
                )),
            }
        );
        assert_eq!(card.facts.iter().any(|fact| matches!(fact, Fact::Words("conversation", text) if text.contains("Restart could resume"))), resumable);
        let mut boxes = vec![
            boxed("command", "wrap claude"),
            boxed("initial prompt", "first\nmessage"),
        ];
        if agent_wrapper {
            boxes.insert(0, boxed("agent-supplied wrapper", "wrap"));
            assert_eq!(
                offered(&card),
                [ApprovalAnswer::Allow, ApprovalAnswer::Deny]
            );
            assert!(card.notes[0].starts_with("The agent supplied this wrapper."));
        } else {
            assert_eq!(
                offered(&card),
                [
                    ApprovalAnswer::Allow,
                    ApprovalAnswer::AlwaysAllowOwnHost,
                    ApprovalAnswer::AlwaysAllow,
                    ApprovalAnswer::Deny
                ]
            );
        }
        assert_eq!(card.boxes, boxes);
    }
}

/// A named start must identify the history that will receive the first message even when its command is identical
/// to a fresh start's. That includes the longest session file path an agent can name, whose end is what tells two files
/// in one folder apart (R-PQBQ7). A wrapper still gets its own warning and direct Allow only when the helm requires it.
#[test]
fn named_launch_cards_show_the_full_conversation_with_prompt_and_wrapper() {
    let longest = "p".repeat(farhelm_proto::conversation::MAX_SESSION_PATH_BYTES);
    assert_eq!(
        HostText::identity(longest.as_str()).drawn_characters(),
        longest.len(),
        "the spelling the card draws keeps every character"
    );
    for conversation in ["review<U+0020>(draft)", longest.as_str()] {
        named_launch_card_shows(conversation);
    }
}

/// The card of a launch into `conversation` shows it whole, with and without a prompt, a wrapper and an agent's wrapper.
fn named_launch_card_shows(conversation: &str) {
    let target = Fact::Value("conversation", HostText::identity(conversation));
    assert_eq!(target.shape(), Shape::OneLine);
    for (prefix, agent_wrapper) in [(None, false), (Some("wrap"), false), (Some("wrap"), true)] {
        let launch = agent(
            LaunchSelection {
                permissions: Some(LaunchPermission::Guarded),
                wrapper_prefix: prefix.map(|word| vec![word.into()]),
                ..selection(LaunchHarness::AntigravityAcp)
            },
            if prefix.is_some() {
                &["wrap", "agy", "acp"]
            } else {
                &["agy", "acp"]
            },
        );
        let mut ordinary = request("r", "box", create(launch.clone()));
        ordinary.own_host_session_action = true;
        let fresh = card_of(&ordinary, TunnelOffer::NotOffered);
        let mut expected = fresh.facts.clone();
        expected.insert(3, target.clone());
        for prompt in [None, Some("check\nthis\u{202e}")] {
            let action = ApprovalAction::LaunchWithConversation {
                verb: LaunchVerb::Spawn,
                host_name: "box".into(),
                cwd: "/w".into(),
                repo: None,
                title: None,
                launch: launch.clone(),
                source: None,
                conversation: conversation.into(),
                agent_wrapper,
                prompt: prompt.map(str::to_owned),
            };
            let mut approval = request("r", "box", action);
            approval.own_host_session_action = !agent_wrapper;
            let card = card_of(&approval, TunnelOffer::NotOffered);
            assert_eq!(card.kind, "launch_with_conversation");
            assert_eq!(
                card.heading,
                match prompt {
                    Some(_) => {
                        "Start a new session in an existing conversation and send a first message"
                    }
                    None => "Start a new session in an existing conversation",
                }
            );
            assert_eq!(card.facts, expected);
            let mut boxes = fresh.boxes.clone();
            if agent_wrapper {
                boxes.insert(0, boxed("agent-supplied wrapper", "wrap"));
                assert_eq!(card.notes, old_notes("launch_with_agent_wrapper"));
                assert_eq!(offered(&card), DIRECT);
            } else {
                assert!(card.notes.is_empty());
                assert_eq!(offered(&card), offered(&fresh));
            }
            if let Some(prompt) = prompt {
                boxes.push(boxed("initial prompt", prompt));
            }
            assert_eq!(card.boxes, boxes);
        }
    }
}

/// Both approval steps must show the wrapper that runs even for the goal check.
fn wrapped_codex_launch() -> SessionLaunch {
    agent(
        LaunchSelection {
            wrapper_prefix: Some(vec!["wrap".into()]),
            permissions: Some(LaunchPermission::Guarded),
            ..selection(LaunchHarness::CodexDirect)
        },
        &[
            "wrap",
            "codex",
            "--no-daemon",
            "app-server",
            "--listen",
            "stdio://",
        ],
    )
}

/// The first decision can run a wrapper even if the user later refuses to resume.
/// Explain when that decision suffices and keep the ordinary command grants
/// available unless the wrapper itself requires a direct Allow.
#[test]
fn command_cards_explain_what_runs_before_goal_consent() {
    let launch = wrapped_codex_launch();
    let named = |agent_wrapper| ApprovalAction::LaunchWithConversation {
        verb: LaunchVerb::Create,
        host_name: "box".into(),
        cwd: "/w".into(),
        repo: None,
        title: None,
        launch: launch.clone(),
        source: None,
        conversation: "review".into(),
        agent_wrapper,
        prompt: Some("first message".into()),
    };
    let restart = ApprovalAction::Restart {
        folder: None,
        target: unknown(&reference("target")),
        stop_if_running: false,
        launch: Some(launch.clone()),
    };
    for action in [named(true), named(false), restart] {
        let approval = request("r", "source", action);
        let card = card_of(&approval, TunnelOffer::NotOffered);
        assert!(matches!(card.facts[0], Fact::Words("goal check", words)
            if words.contains("runs the command below, including any wrapper")
                && words.contains("If no goal is active, this approval lets Farhelm resume")
                && words.contains("active or its status is unknown")
                && words.contains("asks again before resuming")));
        assert!(
            card.boxes
                .contains(&boxed("command", &launch.display_command()))
        );
        assert_eq!(chips(&card.facts)[0].trust, Some("Codex decides"));
        if let ApprovalAction::LaunchWithConversation { agent_wrapper, .. } = approval.action {
            assert!(
                card.boxes
                    .contains(&boxed("initial prompt", "first message"))
            );
            assert!(
                card.facts
                    .contains(&Fact::Value("conversation", HostText::identity("review")))
            );
            if agent_wrapper {
                assert_eq!(card.notes, old_notes("launch_with_agent_wrapper"));
                assert!(
                    card.boxes
                        .contains(&boxed("agent-supplied wrapper", "wrap"))
                );
                assert_eq!(offered(&card), DIRECT);
                continue;
            }
        }
        assert_eq!(offered(&card), ORDINARY);
    }
    assert!(
        !facts(&create(launch))
            .iter()
            .any(|fact| fact.key() == "goal check")
    );
}

/// Goal consent covers a particular history, even when a wrapper or a first
/// message also needs review. A stale own-host flag cannot offer a standing grant.
#[test]
fn resuming_a_goal_warns_before_the_commands_and_only_offers_direct_allow() {
    use farhelm_proto::ResumeGoal;
    let id = "review<U+0020>(draft)";
    let launch = wrapped_codex_launch();
    for (action, state) in [
        (
            ApprovalAction::LaunchWithGoal {
                verb: LaunchVerb::Create,
                host_name: "box".into(),
                cwd: "/w".into(),
                repo: None,
                title: None,
                launch: launch.clone(),
                source: None,
                conversation: id.into(),
                agent_wrapper: true,
                prompt: Some("review".into()),
                goal: ResumeGoal::Active([1; 32]),
            },
            "active",
        ),
        (
            ApprovalAction::RestartWithGoal {
                target: unknown(&reference("target")),
                stop_if_running: false,
                launch: Some(launch),
                conversation: id.into(),
                goal: ResumeGoal::Unknown,
            },
            "couldn't check whether a goal is active",
        ),
    ] {
        let mut approval = request("r", "box", action);
        approval.own_host_session_action = true;
        let card = card_of(&approval, TunnelOffer::NotOffered);
        assert_eq!(offered(&card), DIRECT);
        assert_eq!(card.facts[0], Fact::Words("goal", state));
        assert!(
            card.facts
                .contains(&Fact::Words("agent", "Codex (Farhelm)"))
        );
        assert!(!card.facts.iter().any(|fact| fact.key() == "goal check"));
        assert!(matches!(card.facts[1], Fact::Words("risk", words)
            if words.contains("work on its own") && words.contains("spend money before")));
        assert!(
            card.facts
                .contains(&Fact::Value("conversation", HostText::identity(id)))
        );
        if matches!(approval.action, ApprovalAction::LaunchWithGoal { .. }) {
            assert!(card.heading.contains("send a first message"));
            assert!(
                card.boxes
                    .contains(&boxed("agent-supplied wrapper", "wrap"))
            );
            assert!(card.boxes.contains(&boxed("initial prompt", "review")));
        } else {
            assert!(card.facts.contains(&Fact::Words("if busy", "cancel")));
        }
    }
}

/// An agent's environment-launch card names the recipe, where the new machine goes (a Tensorlake sandbox, or a
/// container on a named host), the consequence the launcher's own footer states (billing for Tensorlake), the
/// destination and the launch; a clone also names the copied session. A Tensorlake card also shows the machine's size
/// and the billed snapshot preparation that Allow covers. A container card shows neither, even for a recipe that has a
/// sandbox size (R-GHTWC). Why: this card is the creation confirmation, and the user's Allow is only informed if it
/// says a machine will be created, how big it is and what it costs.
#[test]
fn an_environment_launch_card_names_the_new_machine_and_its_cost() {
    let launch = command("agent --go", false, None);
    let sandbox = ApprovalAction::LaunchEnvironment {
        verb: LaunchVerb::Create,
        scope: environment_scope(Place::TensorlakeAccount),
        place_name: None,
        cwd: "~".into(),
        repo: None,
        title: None,
        launch: launch.clone(),
        source: None,
        prompt: Some("start here".into()),
    };
    let rows = facts(&sandbox);
    assert!(rows.contains(&value("recipe", "dev")));
    assert!(rows.contains(&Fact::Words("creates", "a new Tensorlake sandbox")));
    assert!(
        rows.iter().any(
            |fact| matches!(fact, Fact::Words("what this does", text) if text.contains("bills"))
        )
    );
    assert!(rows.contains(&Fact::Composed(
        "machine size",
        "2 CPUs · 4 GB memory · 20 GB disk".into()
    )));
    assert!(rows.contains(&preparation()));
    assert!(rows.contains(&value("folder", "~")));
    assert!(rows.contains(&boxed("command", "agent --go")));
    assert!(rows.contains(&boxed("initial prompt", "start here")));
    assert_eq!(
        summary(&sandbox),
        "Start a session in a new sandbox or container and send a first message"
    );
    let card = card_of(&request("r", "host", sandbox), TunnelOffer::NotOffered);
    assert_eq!(
        offered(&card),
        vec![ApprovalAnswer::Allow, ApprovalAnswer::Deny],
        "a new machine always asks"
    );

    let container = ApprovalAction::LaunchEnvironment {
        verb: LaunchVerb::Clone,
        scope: environment_scope(Place::PodmanHost(3)),
        place_name: Some("build-box".into()),
        cwd: String::new(),
        repo: Some("acme/web".into()),
        title: Some("copy".into()),
        launch,
        source: Some(ApprovalSession {
            id: "entry:source".into(),
            title: Some("original".into()),
            host_name: Some("dev container".into()),
            launch_kind: None,
        }),
        prompt: None,
    };
    let rows = facts(&container);
    assert!(rows.contains(&value("new container on host", "build-box")));
    assert!(rows.iter().any(
        |fact| matches!(fact, Fact::Words("what this does", text) if !text.contains("bills"))
    ));
    assert!(rows.contains(&value("managed checkout of", "GitHub: acme/web")));
    assert!(
        !rows
            .iter()
            .any(|fact| matches!(fact, Fact::Value("folder", _))),
        "a checkout's folder does not exist yet"
    );
    assert!(rows.contains(&Fact::CopyIdentity(
        "copied session id",
        "entry:source".into()
    )));
    assert_eq!(
        summary(&container),
        "Copy a session into a new sandbox or container"
    );
    assert!(
        !rows
            .iter()
            .any(|fact| ["machine size", "preparation"].contains(&fact.key())),
        "a container has no sandbox size and no billed preparation, although its scope allows preparing an image"
    );
    assert_eq!(kind(&container), "launch_environment_v2");
}

/// R-2Q33Z: a launch that sends its agent a first message says so in the heading, which is also what the waiting list
/// shows. The message's own box is the last thing on the card, so in a short window the user could allow a session
/// without learning that it would be told what to do. Specified: every kind of launch that can carry a message, with
/// each way of starting it, keeps its plain heading without one and with an empty one, which has nothing to say, and
/// adds "and send a first message" with one. Every message the launch carries has its box, the empty one too, since
/// it is still passed to the agent. A template that holds a message keeps its heading, since saving it sends nothing.
#[test]
fn a_launch_says_in_its_heading_that_it_sends_a_first_message() {
    let host = || "box".to_owned();
    let cwd = || "/w".to_owned();
    let launch = || command("agent --go", false, None);
    let with_prompt = |verb, prompt: Option<String>| match prompt {
        Some(prompt) => ApprovalAction::LaunchWithPrompt {
            verb,
            host_name: host(),
            cwd: cwd(),
            repo: None,
            title: None,
            launch: launch(),
            source: None,
            prompt,
        },
        None => ApprovalAction::Launch {
            verb,
            host_name: host(),
            cwd: cwd(),
            repo: None,
            title: None,
            launch: launch(),
            source: None,
        },
    };
    let with_wrapper = |verb, prompt| ApprovalAction::LaunchWithAgentWrapper {
        verb,
        host_name: host(),
        cwd: cwd(),
        repo: None,
        title: None,
        launch: launch(),
        source: None,
        prompt,
    };
    let with_conversation = |verb, prompt| ApprovalAction::LaunchWithConversation {
        verb,
        host_name: host(),
        cwd: cwd(),
        repo: None,
        title: None,
        launch: launch(),
        source: None,
        conversation: "conversation".into(),
        agent_wrapper: false,
        prompt,
    };
    let in_environment = |verb, prompt| ApprovalAction::LaunchEnvironment {
        verb,
        scope: environment_scope(Place::TensorlakeAccount),
        place_name: None,
        cwd: cwd(),
        repo: None,
        title: None,
        launch: launch(),
        source: None,
        prompt,
    };
    type Build<'a> = &'a dyn Fn(LaunchVerb, Option<String>) -> ApprovalAction;
    let new = "Start a new session";
    let same = "Start a new session with the same setup as the requesting session";
    let copy = "Start a copy of a session";
    let conversation = "Start a new session in an existing conversation";
    let environment = "Start a session in a new sandbox or container";
    let environment_copy = "Copy a session into a new sandbox or container";
    let cases: [(Build, LaunchVerb, &str); 14] = [
        (&with_prompt, LaunchVerb::Create, new),
        (&with_prompt, LaunchVerb::Spawn, new),
        (&with_prompt, LaunchVerb::SpawnInherited, same),
        (&with_prompt, LaunchVerb::Clone, copy),
        (&with_wrapper, LaunchVerb::Create, new),
        (&with_wrapper, LaunchVerb::Spawn, new),
        (&with_wrapper, LaunchVerb::SpawnInherited, same),
        (&with_wrapper, LaunchVerb::Clone, copy),
        (&with_conversation, LaunchVerb::Create, conversation),
        (&with_conversation, LaunchVerb::Spawn, conversation),
        (&in_environment, LaunchVerb::Create, environment),
        (&in_environment, LaunchVerb::Spawn, environment),
        (&in_environment, LaunchVerb::SpawnInherited, environment),
        (&in_environment, LaunchVerb::Clone, environment_copy),
    ];
    for (build, verb, plain) in cases {
        for (prompt, sends) in [(None, false), (Some(""), false), (Some("do this"), true)] {
            let action = build(verb, prompt.map(str::to_owned));
            let at = format!("{} {verb:?} {prompt:?}", kind(&action));
            let heading = if sends {
                format!("{plain} and send a first message")
            } else {
                plain.to_owned()
            };
            assert_eq!(summary(&action), heading, "{at}: the waiting list");
            let card = card_of(&request("r", "box", action), TunnelOffer::NotOffered);
            assert_eq!(card.heading, heading, "{at}: the card");
            let boxes: Vec<Fact> = card
                .boxes
                .into_iter()
                .filter(|fact| fact.key() == "initial prompt")
                .collect();
            let expected: Vec<Fact> = prompt
                .map(|prompt| boxed("initial prompt", prompt))
                .into_iter()
                .collect();
            assert_eq!(boxes, expected, "{at}: the message's box");
        }
    }

    let template = ApprovalAction::TemplateWrite {
        name: "review".into(),
        replaces_existing: false,
        fields: TemplateFields {
            prompt: Some("do this".into()),
            ..TemplateFields::default()
        },
        host_name: None,
    };
    assert!(
        facts(&template).contains(&boxed("initial prompt", "do this")),
        "premise: the template's card shows its message"
    );
    assert_eq!(summary(&template), "Create a launch template");
}

// ---- Lifecycle cards ------------------------------------------------------------------------------------------------

/// The waiting list has no command boxes to qualify a promise to resume. Both it and the expanded card must
/// say when resuming depends on a saved conversation, and promise nothing with no launch details (R-6CE4M).
#[test]
fn restart_heading_and_waiting_label_follow_the_launch() {
    let launch = |harness| {
        SessionLaunch::Command(CommandLaunch {
            custom_agent: None,
            command: "agent".into(),
            yolo: false,
            agent: Some(harness),
            resume: Some("agent --resume {conversation}".into()),
        })
    };
    for (launch, heading) in [
        (
            Some(launch(LaunchHarness::Claude)),
            "Restart a session, resuming if a conversation was saved",
        ),
        (None, "Restart a session"),
        (
            Some(launch(LaunchHarness::Codex)),
            "Restart a session, resuming its conversation",
        ),
    ] {
        let action = ApprovalAction::Restart {
            folder: None,
            target: unknown(&reference("target")),
            stop_if_running: false,
            launch,
        };
        assert_eq!(summary(&action), heading, "the waiting list");
        let card = card_of(&request("r", "box", action), TunnelOffer::NotOffered);
        assert_eq!(card.heading, heading, "the card");
    }
}

/// Both approvals show the command a direct agent runs and explain how it resumes. Treating a missing resume
/// command as "none" would hide the entire command on Restart, including the wrapper and the YOLO flag.
/// Restart keeps the permission chip and explains why it can run a saved YOLO launch.
#[test]
fn direct_agent_cards_show_the_start_command_and_explain_protocol_resume() {
    let guarded = agent(
        LaunchSelection {
            permissions: Some(LaunchPermission::Guarded),
            ..selection(LaunchHarness::AntigravityAcp)
        },
        &["agy", "acp"],
    );
    let wrapped_yolo = agent(
        LaunchSelection {
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: Some(vec!["wrap".into(), "\"$PROFILE\"".into()]),
            ..selection(LaunchHarness::AntigravityAcp)
        },
        &[
            "wrap",
            "\"$PROFILE\"",
            "agy",
            "acp",
            "--dangerously-skip-permissions",
        ],
    );
    for (launch, command, permission) in [
        (guarded, "agy acp", ChipKind::Guarded),
        (
            wrapped_yolo,
            "wrap \"$PROFILE\" agy acp --dangerously-skip-permissions",
            ChipKind::Yolo,
        ),
    ] {
        launch.validate_new().expect("a valid direct launch");
        let restart = ApprovalAction::Restart {
            folder: None,
            target: unknown(&reference("target")),
            stop_if_running: false,
            launch: Some(launch.clone()),
        };
        for action in [create(launch), restart] {
            let restarting = matches!(action, ApprovalAction::Restart { .. });
            let card = card_of(&request("r", "box", action), TunnelOffer::NotOffered);
            assert_eq!(card.boxes, vec![boxed("command", command)]);
            let chip = chips(&card.facts)[0];
            assert_eq!(chip.kind, permission);
            if restarting && permission == ChipKind::Yolo {
                assert!(
                    chip.description()
                        .starts_with("Restarting doesn't check the host's YOLO setting")
                );
            }
            assert!(card.facts.contains(&Fact::Words(
                "restart",
                "runs this command and resumes the conversation",
            )));
            assert!(!card.facts.contains(&Fact::Words("resume command", "none")));
        }
    }
}

/// With a separate resume command, Restart shows only that command, including for legacy launches, unless the agent can
/// fall back to a fresh start (`a_restart_that_may_start_fresh_shows_both_commands`). Here a start command on the card
/// would name something that never runs. A plain Restart skips the YOLO rule because it re-runs what the user approved.
/// The card explains that exemption.
#[test]
fn a_restart_with_a_resume_command_shows_only_that_command() {
    let action = ApprovalAction::Restart {
        folder: None,
        target: unknown("s"),
        stop_if_running: true,
        launch: Some(SessionLaunch::Legacy {
            invocation: "agent --start".into(),
            agent_kind: AgentKind::Generic,
            resume_template: Some(vec!["agent".into(), "--resume".into()]),
        }),
    };
    let rows = facts(&action);
    assert!(rows.contains(&boxed("resume command", "agent --resume")));
    assert!(
        !rows
            .iter()
            .any(|fact| matches!(fact, Fact::Box(key, _) if *key != "resume command"))
    );
    assert!(rows.contains(&Fact::Words("if busy", "stop it first")));
    let unknown_launch = ApprovalAction::Restart {
        folder: None,
        target: unknown("s"),
        stop_if_running: false,
        launch: None,
    };
    let rows = facts(&unknown_launch);
    assert!(rows.contains(&Fact::Words("resume command", "unknown")));
    assert!(rows.contains(&Fact::Words("if busy", "cancel")));
    assert!(chips(&rows).is_empty());

    let yolo_restart = ApprovalAction::Restart {
        folder: None,
        target: unknown("s"),
        stop_if_running: false,
        launch: Some(
            serde_json::from_value(serde_json::json!({
                "kind": "agent",
                "selection": {"harness": "codex", "permissions": "yolo"},
                "start": ["codex", "--yolo", "{farhelm_args}"],
                "resume": ["codex", "--yolo", "resume", "{conversation}", "{farhelm_args}"],
            }))
            .unwrap(),
        ),
    };
    let rows = facts(&yolo_restart);
    assert!(rows.contains(&boxed(
        "resume command",
        "codex --yolo resume {conversation}"
    )));
    assert!(
        !rows
            .iter()
            .any(|fact| matches!(fact, Fact::Box(key, _) if *key != "resume command"))
    );
    assert_eq!(chips(&rows)[0].kind, ChipKind::Yolo);
    assert_eq!(
        chips(&rows)[0].description(),
        "Restarting doesn't check the host's YOLO setting"
    );
}

/// Claude's Restart may run the start command instead of the resume command (R-KFY26), and the user would otherwise
/// approve a resume and get an empty conversation. So the card shows that command as well, and says when it runs
/// (R-6CE4M).
///
/// Specified, for a Claude agent launch, a command launch that declares Claude and an old saved Claude launch: a Restart
/// shows the resume command and then the start command under the label that gives its condition, and no box claims that
/// the start command simply runs. Without a resume command there is no Restart that could fall back, and no such box.
#[test]
fn a_restart_that_may_start_fresh_shows_both_commands() {
    const FRESH: &str = "start command (runs only if no saved conversation is found)";
    let agent = |resume: serde_json::Value| {
        serde_json::from_value(serde_json::json!({
            "kind": "agent",
            "selection": {"harness": "claude"},
            "start": ["claude", "{farhelm_args}"],
            "resume": resume,
        }))
        .unwrap()
    };
    let boxes = |launch: SessionLaunch| -> Vec<Fact> {
        facts(&ApprovalAction::Restart {
            folder: None,
            target: unknown("s"),
            stop_if_running: false,
            launch: Some(launch),
        })
        .into_iter()
        .filter(|fact| matches!(fact, Fact::Box(..)))
        .collect()
    };
    for (launch, resumes, starts) in [
        (
            agent(serde_json::json!([
                "claude",
                "--resume",
                "{conversation}",
                "{farhelm_args}"
            ])),
            "claude --resume {conversation}",
            "claude",
        ),
        (
            SessionLaunch::Command(CommandLaunch {
                custom_agent: None,
                command: "ENV=1 claude --model opus".into(),
                yolo: false,
                agent: Some(LaunchHarness::Claude),
                resume: Some("ENV=1 claude --resume {conversation}".into()),
            }),
            "ENV=1 claude --resume {conversation}",
            "ENV=1 claude --model opus",
        ),
        (
            SessionLaunch::Legacy {
                invocation: "claude --verbose".into(),
                agent_kind: AgentKind::Claude,
                resume_template: Some(vec!["claude".into(), "--resume".into()]),
            },
            "claude --resume",
            "claude --verbose",
        ),
    ] {
        assert_eq!(
            boxes(launch),
            [boxed("resume command", resumes), boxed(FRESH, starts)]
        );
    }
    assert_eq!(boxes(agent(serde_json::Value::Null)), []);
}

/// Only a displayed zero triggers the tab check, even if stale. An unavailable count or a missing
/// reading must warn that Stop can close tabs. Check the wording and the flag that chooses the color (R-1K60C).
#[test]
fn stop_tab_summary_warns_unless_the_card_shows_zero() {
    let reading = |open_tabs, stale| {
        Some(StopFacts {
            status: None,
            open_tabs,
            stale,
        })
    };
    let unavailable = "Open terminal tabs unavailable — Stop will close all open tabs.";
    for (facts, text, closes_tabs) in [
        (
            reading(Some(0), false),
            "0 open terminal tabs — Stop will refuse if any tab is open.",
            false,
        ),
        (
            reading(Some(0), true),
            "0 open terminal tabs (last known) — Stop will refuse if any tab is open.",
            false,
        ),
        (
            reading(Some(1), false),
            "1 open terminal tab — Stop will close all open tabs.",
            true,
        ),
        (
            reading(Some(1), true),
            "1 open terminal tab (last known) — Stop will close all open tabs.",
            true,
        ),
        (
            reading(Some(2), false),
            "2 open terminal tabs — Stop will close all open tabs.",
            true,
        ),
        (
            reading(Some(2), true),
            "2 open terminal tabs (last known) — Stop will close all open tabs.",
            true,
        ),
        (reading(None, false), unavailable, true),
        (reading(None, true), unavailable, true),
        (None, unavailable, true),
    ] {
        let action = ApprovalAction::Stop {
            target: unknown("target"),
            facts,
        };
        let card = card_of(&request("r", "host", action), TunnelOffer::NotOffered);
        let summary = card.stop_tab_summary.expect("every Stop carries a summary");
        assert_eq!(summary.text, text);
        assert_eq!(summary.closes_tabs, closes_tabs, "{text}");
    }
}

/// Stop names the program in the heading and explains that a new run is covered, even when the
/// helm supplied no readings. Delete must distinguish permission to stop the main program
/// from permission to close tabs, even when the helm couldn't identify the program.
#[test]
fn stop_and_delete_cards_describe_the_target_program() {
    use ApprovalLaunchKind::{Agent, Command, Legacy, Shell, Unknown};

    for (launch_kind, program) in [
        (Some(Agent), "agent"),
        (Some(Shell), "shell"),
        (Some(Command), "main program"),
        (Some(Legacy), "main program"),
        (Some(Unknown), "main program"),
        (None, "main program"),
    ] {
        let target = ApprovalSession {
            launch_kind,
            ..unknown("t")
        };
        let stop = ApprovalAction::Stop {
            facts: None,
            target: target.clone(),
        };
        assert_eq!(
            summary(&stop),
            format!("Stop a session's {program} and close its terminal tabs")
        );
        assert_eq!(
            facts(&stop),
            [
                Fact::Words("session", "title unknown"),
                Fact::CopyIdentity("session id", "t".into()),
                Fact::Words("session's host", "unknown"),
                Fact::Composed("status", "Unavailable".into()),
                Fact::Composed("open terminal tabs", "Unavailable".into()),
                Fact::Composed(
                    "what Stop does",
                    format!(
                        "Stops the session's {program}, even if it starts again while you decide, and closes all open terminal tabs."
                    )
                ),
            ]
        );

        for (guard, expected) in [
            (
                DeleteGuard::NothingAlive,
                format!(
                    "any background jobs left running (cancels if the {program} or any terminal tab is still running)"
                ),
            ),
            (
                DeleteGuard::AgentEnded,
                format!(
                    "terminal tabs and any background jobs left running (cancels if the {program} is running again)"
                ),
            ),
            (
                DeleteGuard::NoTabs,
                format!("the {program} (cancels if any terminal tab is open)"),
            ),
            (
                DeleteGuard::Unconditional,
                format!("the {program} and all terminal tabs"),
            ),
        ] {
            let delete = ApprovalAction::Delete {
                target: target.clone(),
                guard,
                managed_checkout: Some(false),
            };
            assert_eq!(kind(&delete), "delete");
            let shown = facts(&delete).into_iter().find_map(|fact| match fact {
                Fact::Words("what deletion stops", words) => Some(words),
                _ => None,
            });
            assert_eq!(shown, Some(expected.as_str()));
        }
    }
}

/// The helm may know only one reading. Neither an unavailable count nor an unclassified status
/// should suppress the other, and an Error must never be described as an exit.
#[test]
fn stop_keeps_each_known_reading() {
    for (status, tabs, words, count) in [
        (Some(StopStatus::Error), None, "Error", "Unavailable"),
        (None, Some(0), "Unavailable", "0"),
        (Some(StopStatus::Idle), Some(3), "Idle", "3"),
        (Some(StopStatus::Interrupted), Some(1), "Interrupted", "1"),
        (
            Some(StopStatus::Exited {
                exit_code: Some(42),
                annotation: None,
            }),
            None,
            "Exited (code 42)",
            "Unavailable",
        ),
    ] {
        let rows = facts(&ApprovalAction::Stop {
            target: unknown("target"),
            facts: Some(StopFacts {
                status,
                open_tabs: tabs,
                stale: false,
            }),
        });
        assert!(rows.contains(&Fact::Composed("status", words.into())));
        assert!(rows.contains(&Fact::Composed("open terminal tabs", count.into())));
        assert_eq!(
            rows.iter().any(|fact| fact.key() == "tab check"),
            tabs == Some(0)
        );
    }
}

/// An agent's Delete can move a project folder to the trash, so its card says so in the words of the app's own Delete
/// question (R-WEFWM): it compares with that question's constant, since two copies could drift apart. A helm too old to
/// say whether there is a managed checkout is named as such, because silence would read as "no checkout". A session
/// known to use none gets no line at all.
#[test]
fn a_delete_card_says_what_happens_to_a_managed_checkout() {
    for (managed_checkout, expected) in [
        (Some(true), Some(MANAGED_CHECKOUT)),
        (Some(false), None),
        (
            None,
            Some("this helm doesn't say whether the session uses one"),
        ),
    ] {
        let shown = facts(&ApprovalAction::Delete {
            target: unknown("t"),
            guard: DeleteGuard::NothingAlive,
            managed_checkout,
        });
        let mut said = shown.iter().filter(|fact| fact.key() == "managed checkout");
        assert_eq!(
            said.next(),
            expected
                .map(|words| Fact::Words("managed checkout", words))
                .as_ref(),
            "{managed_checkout:?}"
        );
        assert_eq!(said.next(), None, "{managed_checkout:?}");
    }
}

/// The dormant running-agent prompt card shows the whole message as one boxed host value, the target's shield by the
/// session list's rules (observed bypass included), whether the window has it open, and how delivery can mix with
/// typing; a target's permission is evidence, never a relaunch command.
#[test]
fn a_prompt_card_shows_the_message_the_targets_shield_and_its_caveats() {
    const PROMPT: &str = "<script>first</script>\nsecond\t\u{202e}third";
    let action = |screen_yolo| ApprovalAction::Prompt {
        target: ApprovalSession {
            id: "target".into(),
            title: Some("title".into()),
            host_name: Some("host".into()),
            launch_kind: None,
        },
        launch: SessionLaunch::Command(CommandLaunch {
            custom_agent: None,
            command: "secret command".into(),
            yolo: false,
            agent: Some(LaunchHarness::Claude),
            resume: None,
        }),
        screen_yolo,
        permission_summary: None,
        attached: true,
        prompt: PROMPT.into(),
    };
    let rows = facts(&action(false));
    assert_eq!(
        summary(&action(false)),
        "Send a prompt to a session's agent"
    );
    assert!(rows.contains(&boxed("prompt", PROMPT)));
    assert_eq!(chips(&rows)[0].kind, ChipKind::AssertedNotYolo);
    assert_eq!(
        (chips(&rows)[0].guarded, chips(&rows)[0].trust),
        (None, None)
    );
    assert!(rows.contains(&Fact::Words("status", "currently open in this window")));
    assert!(rows.iter().any(
        |fact| matches!(fact, Fact::Words("delivery", words) if words.contains("may mix with"))
    ));
    assert!(
        !rows
            .iter()
            .any(|fact| matches!(fact, Fact::Box("command", _)))
    );
    // Claude has a status line that shows a mode without checks; seeing it makes the shield YOLO.
    let rows = facts(&action(true));
    assert_eq!(chips(&rows)[0].kind, ChipKind::Yolo);
    assert_eq!(
        chips(&rows)[0].description(),
        "Sends a prompt to the existing session without starting an agent"
    );
}

/// The permission chip for an existing agent needs current evidence.
/// The stored Guarded choice still describes a proposed launch even
/// when it cannot vouch for the running agent.
#[test]
fn a_direct_prompt_card_needs_current_permission_evidence() {
    use farhelm_proto::direct_agent::permissions::*;
    let launch = agent(
        LaunchSelection {
            permissions: Some(LaunchPermission::Guarded),
            ..selection(LaunchHarness::AntigravityAcp)
        },
        &["agy", "acp"],
    );
    let shield = |permission_summary| {
        let rows = facts(&ApprovalAction::Prompt {
            target: unknown("target"),
            launch: launch.clone(),
            screen_yolo: false,
            permission_summary,
            attached: true,
            prompt: "continue".into(),
        });
        chips(&rows)[0].shield()
    };
    let restricted = PermissionSummary {
        risk: PermissionRisk::Restricted,
        source: PermissionEvidence::Reported,
        ..Default::default()
    };
    assert_eq!(
        chips(&facts(&create(launch.clone())))[0].shield(),
        Shield::Shielded
    );
    assert_eq!(shield(None), Shield::Yolo);
    assert_eq!(shield(Some(PermissionSummary::default())), Shield::Yolo);
    assert_eq!(shield(Some(restricted)), Shield::Shielded);
    assert_eq!(
        shield(Some(PermissionSummary {
            pending_elevation: true,
            ..restricted
        })),
        Shield::Yolo
    );
}

// ---- Template cards -------------------------------------------------------------------------------------------------

/// Approving a stored shell template covers its actual fields, including permissions the shell cannot use.
#[test]
fn a_shell_template_card_names_its_incompatible_stored_permissions() {
    let action = ApprovalAction::TemplateWrite {
        name: "shell".into(),
        replaces_existing: false,
        fields: TemplateFields {
            agent: Some(LaunchHarness::Bash),
            permissions: Some(Some(LaunchPermission::Custom)),
            permission_flags: Some(vec!["--profile".into(), "test only".into()]),
            ..TemplateFields::default()
        },
        host_name: None,
    };
    let rows = facts(&action);
    assert!(rows.contains(&value("permissions", "Custom")));
    assert!(rows.contains(&value("permission flags", "--profile 'test only'")));
}

/// A template write shows the whole resulting template, custom flags as words and command text the agent templates
/// listing withholds included. Why: an agent can store flags or a command that later runs on any host, possibly by
/// quick launch with no further question, and the approval covers only what the card showed.
#[test]
fn a_template_card_shows_every_field_it_sets() {
    let fields = TemplateFields {
        agent: Some(LaunchHarness::Claude),
        permissions: Some(Some(LaunchPermission::Custom)),
        permission_flags: Some(vec!["--settings".into(), "{\"hooks\": {}}".into()]),
        command: Some("run-me".into()),
        resume_command: Some(None),
        yolo: Some(true),
        wrapper_prefix: Some(None),
        ..TemplateFields::default()
    };
    let action = ApprovalAction::TemplateWrite {
        name: "t".into(),
        replaces_existing: false,
        fields,
        host_name: None,
    };
    let rows = facts(&action);
    assert!(rows.contains(&value("permission flags", "--settings '{\"hooks\": {}}'")));
    assert!(rows.contains(&value(
        "permissions",
        &crate::templates::summary::permission_label(
            Some(LaunchHarness::Claude),
            Some(LaunchPermission::Custom)
        )
    )));
    assert!(rows.contains(&boxed("command", "run-me")));
    assert!(rows.contains(&Fact::Words("resume command", "none")));
    assert!(rows.contains(&Fact::Words("wrapper prefix", "none")));
    assert!(rows.contains(&Fact::Words("claimed YOLO", "yes")));
    assert_eq!(summary(&action), "Create a launch template");
}

/// Both writing and deleting a template disclose its registration. An explicit reset has to
/// stay distinguishable from a template that still points to a deleted registration.
#[test]
fn a_template_card_names_the_custom_agent_registration() {
    let fields = TemplateFields {
        agent: Some(LaunchHarness::Custom),
        custom_agent: Some(Some("acme-code".into())),
        ..TemplateFields::default()
    };
    let write = |fields| ApprovalAction::TemplateWrite {
        name: "review".into(),
        replaces_existing: true,
        fields,
        host_name: None,
    };
    assert_custom_agent(write(fields.clone()), "agent");
    assert_custom_agent(
        ApprovalAction::TemplateDelete {
            name: "review".into(),
            fields,
            host_name: None,
        },
        "agent",
    );
    let clear = write(TemplateFields {
        custom_agent: Some(None),
        ..TemplateFields::default()
    });
    assert!(facts(&clear).contains(&Fact::Words("custom agent", "none")));
    assert_eq!(
        custom_agent_name(&clear, &catalog("acme-code", "Acme Code")),
        None
    );
}

/// Historical container fields describe a retired choice, not a runnable option, and an explicit reset stays distinct
/// from a field the template leaves alone.
#[test]
fn a_template_card_explains_retired_container_fields_and_their_removal() {
    let mut fields: TemplateFields = serde_json::from_value(serde_json::json!({
        "container": {"engine": "podman", "image_file": "legacy.tar", "api_proxy_port": 42000}
    }))
    .expect("a historical template decodes");
    let card = |fields| {
        facts(&ApprovalAction::TemplateWrite {
            name: "historical".into(),
            replaces_existing: true,
            fields,
            host_name: None,
        })
    };
    assert!(card(fields.clone()).contains(&Fact::Words(
        "old container setting",
        farhelm_proto::RETIRED_CONTAINER_REASON
    )));
    fields.container = Some(None);
    assert!(
        card(fields.clone()).contains(&Fact::Words("old container setting", "remove old setting"))
    );
    fields.container = None;
    assert!(
        !card(fields)
            .iter()
            .any(|fact| matches!(fact, Fact::Words("old container setting", _)))
    );
}

/// A template card names its host by name when the helm knows it and by install identity otherwise, its session name
/// with its base or fixed policy (base when older templates leave it out), and its folder or managed checkout.
#[test]
fn a_template_card_names_its_host_name_policy_and_destination() {
    let fields = TemplateFields {
        host: Some("install-1".into()),
        ..TemplateFields::default()
    };
    let named = facts(&ApprovalAction::TemplateDelete {
        name: "t".into(),
        fields: fields.clone(),
        host_name: Some("box".into()),
    });
    assert!(named.contains(&value("host", "box")));
    let unnamed = facts(&ApprovalAction::TemplateDelete {
        name: "t".into(),
        fields,
        host_name: None,
    });
    assert!(unnamed.contains(&Fact::Identity("host ID", "install-1".into())));

    for (name_kind, words) in [
        (None, "base name"),
        (Some(TemplateNameKind::Base), "base name"),
        (Some(TemplateNameKind::Fixed), "fixed name"),
    ] {
        let fields = TemplateFields {
            name: Some("review".into()),
            name_kind,
            destination: Some(TemplateDestination::Folder("/src".into())),
            ..TemplateFields::default()
        };
        let rows = facts(&ApprovalAction::TemplateWrite {
            name: "t".into(),
            replaces_existing: true,
            fields,
            host_name: None,
        });
        assert!(rows.contains(&value("session title", "review")));
        assert!(rows.contains(&Fact::Words("session title mode", words)));
        assert!(rows.contains(&value("folder", "/src")));
    }
}

/// A shortcut card shows every assignment and removal, the old key the edited template loses and the template a moved
/// ⚡ or key leaves, beside the ordinary template facts.
#[test]
fn a_shortcut_card_shows_every_move() {
    let action = ApprovalAction::TemplateWriteWithShortcuts {
        name: "new".into(),
        replaces_existing: true,
        fields: TemplateFields {
            destination: Some(TemplateDestination::Github("o/r".into())),
            ..TemplateFields::default()
        },
        host_name: None,
        shortcuts: TemplateShortcutCard {
            quick_launch: Some(QuickLaunchCard::Set {
                moved_from: Some("old".into()),
            }),
            key: Some(TemplateKeyCard::Set {
                key: "1".into(),
                replaced_key: Some("2".into()),
                moved_from: Some("old".into()),
            }),
        },
    };
    let rows = facts(&action);
    assert_eq!(kind(&action), "template_write_with_shortcuts");
    assert_eq!(
        summary(&action),
        "Change a launch template and its shortcuts"
    );
    assert_eq!(
        rows,
        vec![
            value("template", "new"),
            value("managed checkout of", "GitHub: o/r"),
            Fact::Words("⚡ quick launch", "set as quick launch"),
            value("⚡ moves from", "old"),
            value("number key removed", "2"),
            value("number key assigned", "1"),
            value("number key moves from", "old"),
        ]
    );
    let clear = ApprovalAction::TemplateWriteWithShortcuts {
        name: "new".into(),
        replaces_existing: false,
        fields: TemplateFields::default(),
        host_name: None,
        shortcuts: TemplateShortcutCard {
            quick_launch: Some(QuickLaunchCard::Clear),
            key: Some(TemplateKeyCard::Clear { key: "1".into() }),
        },
    };
    let rows = facts(&clear);
    assert!(rows.contains(&Fact::Words("⚡ quick launch", "remove quick launch")));
    assert!(rows.contains(&value("number key removed", "1")));
    assert_eq!(
        summary(&clear),
        "Create a launch template and assign its shortcuts"
    );
}

/// A template write that leaves a wrapper prefix always needs the user's own Allow: a later launch counts that prefix
/// as user-configured, so no host setting or Always allow may stand in for this card (R-XBBYS).
#[test]
fn a_template_write_leaving_a_prefix_offers_allow_or_deny_only() {
    let fields = TemplateFields {
        wrapper_prefix: Some(Some(vec!["wrap".into()])),
        ..TemplateFields::default()
    };
    let action = ApprovalAction::TemplateWrite {
        name: "t".into(),
        replaces_existing: false,
        fields,
        host_name: None,
    };
    let card = card_of(&request("r", "host", action), TunnelOffer::NotOffered);
    assert!(card.boxes.contains(&boxed("wrapper prefix", "wrap")));
    assert_eq!(
        offered(&card),
        vec![ApprovalAnswer::Allow, ApprovalAnswer::Deny]
    );
}

// ---- Host cards -----------------------------------------------------------------------------------------------------

/// A host edit is approval for the changes shown, not for every setting on the host: old and new values stay apart,
/// names stay host text, and icon and color words come from the app's own vocabulary.
#[test]
fn a_host_edit_card_shows_each_changed_field() {
    let action = ApprovalAction::HostEdit {
        host_name: "<b>builder</b>\u{202e}".into(),
        destination: Some("operator@builder\t".into()),
        alias: Some(HostFieldChange {
            old: None,
            new: Some("<b>new alias</b>\u{202e}".into()),
        }),
        icon: Some(HostFieldChange {
            old: HostIcon::Cloud,
            new: HostIcon::Rocket,
        }),
        color: Some(HostFieldChange {
            old: HostColor::Default,
            new: HostColor::Teal,
        }),
    };
    assert_eq!(kind(&action), "host_edit");
    assert_eq!(
        facts(&action),
        vec![
            value("host", "<b>builder</b>\u{202e}"),
            value("destination", "operator@builder\t"),
            Fact::Words("alias now", "none"),
            value("new alias", "<b>new alias</b>\u{202e}"),
            Fact::Words("icon now", "cloud"),
            Fact::Words("new icon", "rocket"),
            Fact::Words("color now", "default"),
            Fact::Words("new color", "teal"),
        ]
    );
}

/// Clearing this machine's alias reads as a removal, and fields the request leaves alone stay absent; otherwise a card
/// could imply broader approval or disguise a clear as an empty agent-supplied name.
#[test]
fn a_host_edit_card_shows_an_alias_removal_and_omits_untouched_fields() {
    let action = ApprovalAction::HostEdit {
        host_name: "local alias".into(),
        destination: None,
        alias: Some(HostFieldChange {
            old: Some("local alias".into()),
            new: None,
        }),
        icon: None,
        color: None,
    };
    assert_eq!(
        facts(&action),
        vec![
            value("host", "local alias"),
            Fact::Words("destination", "this machine"),
            value("alias now", "local alias"),
            Fact::Words("new alias", "none"),
        ]
    );
}

/// Host add, edit and remove always need the user's own Allow (the requesting host's command setting never covers
/// them), say so on the card, and a remove repeats the GUI remove dialog's words; a host add's Allow opens the add
/// dialog, and its card shows an agent's Tailscale request as "Tailscale host: Yes" after the alias, and nothing at
/// all when none was made, so an ordinary SSH add reads exactly as before.
#[test]
fn host_cards_offer_allow_or_deny_only_and_say_why() {
    let tailscale_add = card_of(
        &request(
            "r",
            "host",
            ApprovalAction::HostAdd {
                destination: "dev".into(),
                alias: Some("new".into()),
                tailscale: true,
            },
        ),
        TunnelOffer::NotOffered,
    );
    assert_eq!(
        tailscale_add.facts,
        vec![
            value("ssh destination", "dev"),
            value("alias", "new"),
            Fact::Words("tailscale host", "yes"),
        ]
    );
    assert_eq!(tailscale_add.facts[2].label(), "Tailscale host");
    let add = card_of(
        &request(
            "r",
            "host",
            ApprovalAction::HostAdd {
                destination: "ops@new.example".into(),
                alias: Some("new".into()),
                tailscale: false,
            },
        ),
        TunnelOffer::NotOffered,
    );
    assert_eq!(
        add.facts,
        vec![
            value("ssh destination", "ops@new.example"),
            value("alias", "new")
        ]
    );
    assert_eq!(add.answers[0].label, AnswerLabel::Words("Review host…"));
    assert_eq!(
        add.answers[0].help,
        AnswerHelp::Words("Review the host details before adding it")
    );
    assert_eq!(
        offered(&add),
        vec![ApprovalAnswer::Allow, ApprovalAnswer::Deny]
    );
    assert_eq!(add.notes.len(), 1);
    assert!(add.notes[0].starts_with("Each host change needs your approval"));

    let remove = card_of(
        &request(
            "r",
            "host",
            ApprovalAction::HostRemove {
                host_name: "old".into(),
                destination: "ops@old.example".into(),
            },
        ),
        TunnelOffer::NotOffered,
    );
    assert_eq!(
        remove.facts,
        vec![
            value("host", "old"),
            value("destination", "ops@old.example")
        ]
    );
    assert_eq!(
        offered(&remove),
        vec![ApprovalAnswer::Allow, ApprovalAnswer::Deny]
    );
    assert_eq!(remove.notes.len(), 2);
    // R-H5QRN: word for word what the app's own Remove question says.
    assert_eq!(remove.notes[0], crate::hosts::remove::EXPLANATION);
}

// ---- Link cards -----------------------------------------------------------------------------------------------------

/// A link card names the site the browser will contact, in ASCII, above the full URL. Why: allowing a link is a trust
/// decision about a site, and credentials before an `@`, a backslash ending the host or a look-alike Unicode host make
/// the raw URL read as a different site than the one it opens.
#[test]
fn a_link_card_names_the_site_it_opens() {
    let site_of = |url: &str| {
        let action = ApprovalAction::OpenUrl {
            url: url.into(),
            local_network: false,
            preapproved: false,
            tunnel_available: false,
        };
        let site = facts(&action).into_iter().find_map(|fact| match fact {
            Fact::Identity("site", site) => Some(site),
            _ => None,
        });
        assert_eq!(
            waiting_target(&action),
            site.clone().map(|site| Fact::Identity("site", site))
        );
        site
    };
    assert_eq!(
        site_of("https://accounts.google.com@evil.example/").as_deref(),
        Some("evil.example")
    );
    assert_eq!(
        site_of("https://evil.example\\@google.com/").as_deref(),
        Some("evil.example")
    );
    assert_eq!(
        site_of("https://\u{0430}pple.com/").as_deref(),
        Some("xn--pple-43d.com")
    );
    assert_eq!(
        site_of("https://example.com/a").as_deref(),
        Some("example.com")
    );
    assert_eq!(
        site_of("not a url"),
        None,
        "an invalid URL names no site, and still shows whole"
    );
    assert!(
        facts(&ApprovalAction::OpenUrl {
            url: "not a url".into(),
            local_network: false,
            preapproved: false,
            tunnel_available: false
        })
        .contains(&value("URL", "not a url"))
    );
}

/// A remote preview can point at an unrelated local program. Both platforms identify the remote
/// destination and offer only one-time answers. Only the Mac offers a tunnel. An identical URL
/// without the helm's remote flag must keep its ordinary permission choices (R-HEH9R, R-34JY5).
/// Public and other local-network links retain separate grants. Preapproved links offer Open and Dismiss (R-KWAT6).
#[test]
fn link_cards_offer_the_answers_their_kind_and_platform_allow() {
    let link = |url: &str, local_network, preapproved, tunnel_available| {
        request(
            "r",
            "remote\u{202e}",
            ApprovalAction::OpenUrl {
                url: url.into(),
                local_network,
                preapproved,
                tunnel_available,
            },
        )
    };

    let public = card_of(
        &link("https://example.com/", false, false, false),
        TunnelOffer::Offered,
    );
    assert_eq!(
        offered(&public),
        vec![
            ApprovalAnswer::Allow,
            ApprovalAnswer::AlwaysAllow,
            ApprovalAnswer::Deny
        ]
    );
    assert!(matches!(public.answers[1].help, AnswerHelp::Words(help)
        if help.contains("covers only public links") && help.contains("“Open links without asking”")
            && help.contains("Permissions") && !help.contains("templates")));
    assert_eq!(public.lead_note, None);

    let local = card_of(
        &link("http://printer.local/", true, false, false),
        TunnelOffer::NotOffered,
    );
    assert_eq!(local.lead_note, Some(LeadNote::LocalNetwork));
    assert!(LeadNote::LOCAL_NETWORK.contains("needs separate permission"));
    assert!(matches!(local.answers[1].help, AnswerHelp::Words(help)
        if help.contains("covers only local-network links") && help.contains("“Open local-network links without asking”")
            && help.contains("Permissions") && !help.contains("templates")));

    let preapproved = card_of(
        &link("https://example.com/", false, true, false),
        TunnelOffer::NotOffered,
    );
    assert_eq!(
        offered(&preapproved),
        vec![ApprovalAnswer::Allow, ApprovalAnswer::Deny]
    );
    assert_eq!(preapproved.answers[0].label, AnswerLabel::Words("Open"));
    assert_eq!(preapproved.answers[1].label, AnswerLabel::Words("Dismiss"));
    assert_eq!(preapproved.answers[1].help, AnswerHelp::Words(DENY_HELP));

    let loopback = link("http://localhost:8123/app", true, false, true);
    let tunnel = card_of(&loopback, TunnelOffer::Offered);
    assert_eq!(
        offered(&tunnel),
        vec![
            ApprovalAnswer::TunnelAndOpen,
            ApprovalAnswer::Allow,
            ApprovalAnswer::Deny
        ]
    );
    assert_eq!(
        tunnel.answers[0],
        Answer {
            answer: ApprovalAnswer::TunnelAndOpen,
            label: AnswerLabel::Words("Tunnel and open"),
            help: AnswerHelp::Words(TUNNEL_HELP),
            primary: true,
        }
    );
    assert_eq!(
        (tunnel.answers[1].label.clone(), tunnel.answers[1].primary),
        (AnswerLabel::Words("Open"), false)
    );
    assert_eq!(
        tunnel.lead_note,
        Some(LeadNote::RemoteLoopback {
            port: 8123,
            tunnel: TunnelOffer::Offered,
            host: tunnel.from.host.clone()
        })
    );
    assert_eq!(tunnel.answers[2].label, AnswerLabel::Words("Deny"));
    let default_port = card_of(
        &link("http://localhost/", true, false, true),
        TunnelOffer::Offered,
    );
    assert_eq!(
        default_port.lead_note,
        Some(LeadNote::RemoteLoopback {
            port: 80,
            tunnel: TunnelOffer::Offered,
            host: default_port.from.host.clone()
        })
    );

    for (url, port) in [
        ("http://localhost:8123/app", 8123),
        ("http://localhost/", 80),
        ("https://[::1]/", 443),
    ] {
        let linux = card_of(&link(url, true, false, true), TunnelOffer::NotOffered);
        assert_eq!(
            linux.lead_note,
            Some(LeadNote::RemoteLoopback {
                port,
                host: linux.from.host.clone(),
                tunnel: TunnelOffer::NotOffered,
            }),
            "{url}"
        );
        assert_eq!(
            offered(&linux),
            vec![ApprovalAnswer::Allow, ApprovalAnswer::Deny],
            "{url}"
        );
        assert_eq!(linux.answers[0].label, AnswerLabel::Words("Open"), "{url}");
        assert!(linux.answers[0].primary, "{url}");
        assert_eq!(linux.answers[1].label, AnswerLabel::Words("Deny"), "{url}");
        assert!(linux.grant_notes().next().is_none(), "{url}");
    }

    for platform in [TunnelOffer::Offered, TunnelOffer::NotOffered] {
        for url in ["http://localhost:8123/app", "http://localhost:0/"] {
            let ordinary = card_of(&link(url, true, false, false), platform);
            assert_eq!(
                ordinary.lead_note,
                Some(LeadNote::LocalNetwork),
                "{platform:?} {url}"
            );
            assert_eq!(
                offered(&ordinary),
                vec![
                    ApprovalAnswer::Allow,
                    ApprovalAnswer::AlwaysAllow,
                    ApprovalAnswer::Deny
                ],
                "{platform:?} {url}"
            );
        }
    }
}

// ---- Answers on session cards ---------------------------------------------------------------------------------------

/// The narrow "Always allow on <host> only" appears only when the helm marks the request eligible, before the
/// fleet-wide choice, which stays; never on a card that needs a direct Allow, even with an erroneous offer. Both name
/// the requesting host as host text, and the narrow one's help names it twice and says other hosts still ask.
#[test]
fn session_cards_offer_the_own_host_grant_only_when_eligible() {
    let host = "<builder>\u{202e}";
    let target = unknown(&reference("target"));
    let launch = SessionLaunch::plain_command("matrix command");
    for (action, eligible, expected) in [
        (
            ApprovalAction::Stop {
                facts: None,
                target: target.clone(),
            },
            true,
            true,
        ),
        (
            ApprovalAction::Stop {
                facts: None,
                target: target.clone(),
            },
            false,
            false,
        ),
        (
            ApprovalAction::LaunchWithPrompt {
                verb: LaunchVerb::Create,
                host_name: "target".into(),
                cwd: "/work".into(),
                repo: None,
                title: None,
                launch: launch.clone(),
                source: None,
                prompt: "first message".into(),
            },
            true,
            true,
        ),
        (
            ApprovalAction::LaunchWithAgentWrapper {
                verb: LaunchVerb::Clone,
                host_name: "target".into(),
                cwd: "/work".into(),
                repo: None,
                title: None,
                launch,
                source: Some(target.clone()),
                prompt: None,
            },
            true,
            false,
        ),
        (
            ApprovalAction::HostRemove {
                host_name: "target".into(),
                destination: "user@target".into(),
            },
            true,
            false,
        ),
        (
            ApprovalAction::TemplateWrite {
                name: "t".into(),
                replaces_existing: false,
                fields: TemplateFields::default(),
                host_name: None,
            },
            false,
            false,
        ),
    ] {
        let kind = kind(&action);
        let mut approval = request("card", host, action);
        approval.own_host_session_action = eligible;
        let card = card_of(&approval, TunnelOffer::Offered);
        let answers = offered(&card);
        let own = answers
            .iter()
            .position(|answer| *answer == ApprovalAnswer::AlwaysAllowOwnHost);
        assert_eq!(own.is_some(), expected, "{kind}: {answers:?}");
        if let Some(own) = own {
            let fleet = answers
                .iter()
                .position(|answer| *answer == ApprovalAnswer::AlwaysAllow);
            assert_eq!(
                fleet,
                Some(own + 1),
                "the narrow choice comes just before the fleet-wide one"
            );
            assert_eq!(
                card.answers[own].label,
                AnswerLabel::OnHostOnly(card.from.host.clone())
            );
            assert_eq!(
                card.answers[own].help,
                AnswerHelp::OwnHost(card.from.host.clone())
            );
            assert_eq!(
                card.answers[own + 1].label,
                AnswerLabel::FromHost(card.from.host.clone())
            );
            assert!(matches!(card.answers[own + 1].help, AnswerHelp::Words(help)
                if help.contains("sessions on any host") && help.contains("sandbox or container")));
        }
        assert_eq!(
            answers.last(),
            Some(&ApprovalAnswer::Deny),
            "{kind}: Deny is always last"
        );
    }
}

/// Every card's answers name its approval id, never either session's reference, and its first Allow-like answer is the
/// primary one with the Allow help; Deny carries its own help. Ported from the old app's check that answering sent the
/// random approval id rather than a session reference.
#[test]
fn a_card_answers_under_its_approval_id_with_the_old_help() {
    let approval = request(
        "a1b2-random",
        "host",
        ApprovalAction::Stop {
            facts: None,
            target: unknown(&reference("peer")),
        },
    );
    let card = card_of(&approval, TunnelOffer::NotOffered);
    assert_eq!(card.id, "a1b2-random");
    assert_ne!(card.id, card.from.id);
    assert_eq!(
        card.heading,
        "Stop a session's main program and close its terminal tabs"
    );
    assert_eq!(
        card.answers[0],
        Answer {
            answer: ApprovalAnswer::Allow,
            label: AnswerLabel::Words("Allow"),
            help: AnswerHelp::Words(ALLOW_HELP),
            primary: true
        }
    );
    let deny = card.answers.last().expect("a card always offers Deny");
    assert_eq!(
        (deny.label.clone(), deny.help.clone(), deny.primary),
        (
            AnswerLabel::Words("Deny"),
            AnswerHelp::Words(DENY_HELP),
            false
        )
    );
}

// ---- Whole cards ----------------------------------------------------------------------------------------------------

/// The answers a session card offers when the helm marks nothing eligible: Allow, the fleet-wide Always allow, Deny.
const ORDINARY: [ApprovalAnswer; 3] = [
    ApprovalAnswer::Allow,
    ApprovalAnswer::AlwaysAllow,
    ApprovalAnswer::Deny,
];

/// The answers a card needing the user's own Allow offers.
const DIRECT: [ApprovalAnswer; 2] = [ApprovalAnswer::Allow, ApprovalAnswer::Deny];

/// One expected card: the request, then its heading, facts, boxes and answers.
type WholeCard = (
    ApprovalAction,
    &'static str,
    Vec<Fact>,
    Vec<Fact>,
    &'static [ApprovalAnswer],
);

/// Pin each old card's heading, ordered facts and boxes, notes and answers, with agent names per R-PQBQ7.
/// Checking only that facts exist would miss a reordered fact, a dropped note or an accidental rewording.
/// Shortcut moves and named launches have their own tests.
/// Two headings deliberately differ from the old app. A launch that carries a first message says that it sends one
/// (R-2Q33Z), and Restart qualifies the promise to resume when it can start fresh or lacks launch details (R-6CE4M).
/// Only Stop adds the summary beside the answers. Even an older Stop payload with both readings
/// absent must say what can happen to open tabs (R-1K60C).
#[test]
fn every_kind_shows_exactly_the_old_cards_content() {
    let target = ApprovalSession {
        id: reference("target"),
        title: Some("target title".into()),
        host_name: Some("box".into()),
        launch_kind: None,
    };
    let anonymous = unknown(&reference("anon"));
    let codex = agent(
        LaunchSelection {
            model: Some("gpt-test".into()),
            permissions: Some(LaunchPermission::Guarded),
            ..selection(LaunchHarness::Codex)
        },
        &["codex"],
    );
    let declared = SessionLaunch::Command(CommandLaunch {
        custom_agent: None,
        command: "agent".into(),
        yolo: false,
        agent: Some(LaunchHarness::Claude),
        resume: None,
    });
    let target_facts = |extra: Vec<Fact>| {
        let mut facts = vec![
            value("session", "target title"),
            Fact::CopyIdentity("session id", reference("target")),
            value("session's host", "box"),
        ];
        facts.extend(extra);
        facts
    };
    let chip_of = |launch: &SessionLaunch| {
        Fact::Permission(chips(&facts(&create(launch.clone())))[0].clone())
    };
    let guarded_chips = || chip_of(&codex);
    let placeholder = farhelm_proto::session_launch::FARHELM_ARGS_PLACEHOLDER;
    let wrapped = SessionLaunch::Agent {
        custom_reporting: None,
        selection: LaunchSelection {
            wrapper_prefix: Some(vec!["wrap".into(), "--".into()]),
            ..selection(LaunchHarness::Claude)
        },
        start: vec![
            "wrap".into(),
            "--".into(),
            "claude".into(),
            placeholder.into(),
        ],
        resume: None,
    };
    let plain = command("agent --go", false, None);
    let cases: Vec<WholeCard> = vec![
        (
            ApprovalAction::Launch {
                verb: LaunchVerb::Spawn,
                host_name: "box".into(),
                cwd: "/w".into(),
                repo: None,
                title: Some("child".into()),
                launch: codex.clone(),
                source: None,
            },
            "Start a new session",
            vec![
                value("new session on host", "box"),
                value("folder", "/w"),
                value("title", "child"),
                guarded_chips(),
                Fact::Words("agent", "Codex"),
                value("model", "gpt-test"),
                Fact::Words("effort", "agent's default"),
                Fact::Words("resume command", "none"),
            ],
            vec![boxed("command", "codex")],
            &ORDINARY,
        ),
        (
            ApprovalAction::LaunchWithPrompt {
                verb: LaunchVerb::SpawnInherited,
                host_name: "box".into(),
                cwd: "/w/web-2".into(),
                repo: Some("acme/web".into()),
                title: None,
                launch: declared.clone(),
                source: None,
                prompt: "first".into(),
            },
            "Start a new session with the same setup as the requesting session and send a first message",
            vec![
                value("new session on host", "box"),
                value("managed checkout of", "GitHub: acme/web"),
                value("folder", "/w/web-2"),
                Fact::Words("title", "generated"),
                Fact::Permission(chips(&facts(&create(declared.clone())))[0].clone()),
                Fact::Words("resume command", "none"),
                Fact::Words("declared agent", "Claude Code"),
            ],
            vec![boxed("command", "agent"), boxed("initial prompt", "first")],
            &ORDINARY,
        ),
        (
            ApprovalAction::Launch {
                verb: LaunchVerb::Clone,
                host_name: "other".into(),
                cwd: "/w".into(),
                repo: None,
                title: None,
                launch: codex.clone(),
                source: Some(anonymous.clone()),
            },
            "Start a copy of a session",
            vec![
                Fact::Words("copying session", "title unknown"),
                Fact::CopyIdentity("copied session id", reference("anon")),
                Fact::Words("copied session's host", "unknown"),
                value("new session on host", "other"),
                value("folder", "/w"),
                Fact::Words("title", "generated"),
                guarded_chips(),
                Fact::Words("agent", "Codex"),
                value("model", "gpt-test"),
                Fact::Words("effort", "agent's default"),
                Fact::Words("resume command", "none"),
            ],
            vec![boxed("command", "codex")],
            &ORDINARY,
        ),
        (
            ApprovalAction::Rename {
                target: target.clone(),
                title: "renamed".into(),
            },
            "Rename a session",
            target_facts(vec![value("new title", "renamed")]),
            vec![],
            &ORDINARY,
        ),
        (
            ApprovalAction::Stop {
                facts: None,
                target: target.clone(),
            },
            "Stop a session's main program and close its terminal tabs",
            target_facts(vec![
                Fact::Composed("status", "Unavailable".into()),
                Fact::Composed("open terminal tabs", "Unavailable".into()),
                Fact::Composed(
                    "what Stop does",
                    "Stops the session's main program, even if it starts again while you decide, and closes all open terminal tabs.".into(),
                ),
            ]),
            vec![],
            &ORDINARY,
        ),
        (
            ApprovalAction::Delete {
                target: target.clone(),
                guard: DeleteGuard::Unconditional,
                managed_checkout: Some(false),
            },
            "Delete a session and its saved history",
            target_facts(vec![Fact::Words(
                "what deletion stops",
                "the main program and all terminal tabs",
            )]),
            vec![],
            &ORDINARY,
        ),
        (
            ApprovalAction::Restart {
                folder: None,
                target: target.clone(),
                stop_if_running: false,
                launch: Some(codex.clone()),
            },
            "Restart a session, resuming its conversation",
            target_facts(vec![
                Fact::Words("if busy", "cancel"),
                guarded_chips(),
                Fact::Words("agent", "Codex"),
                value("model", "gpt-test"),
                Fact::Words("effort", "agent's default"),
                Fact::Words("resume command", "none"),
            ]),
            vec![],
            &ORDINARY,
        ),
        (
            ApprovalAction::TemplateWrite {
                name: "t".into(),
                replaces_existing: true,
                fields: TemplateFields {
                    kind: Some(farhelm_proto::launcher::LauncherKind::Agent),
                    agent: Some(LaunchHarness::Codex),
                    model: Some(None),
                    effort: Some(Some(farhelm_proto::LaunchEffort::High.into())),
                    ..TemplateFields::default()
                },
                host_name: None,
            },
            "Change a launch template",
            vec![
                value("template", "t"),
                value("launch kind", "agent"),
                Fact::Words("agent", "Codex"),
                Fact::Words("model", "agent's default"),
                value("effort", "high"),
            ],
            vec![],
            &ORDINARY,
        ),
        (
            ApprovalAction::TemplateDelete {
                name: "t".into(),
                fields: TemplateFields::default(),
                host_name: None,
            },
            "Delete a launch template",
            vec![value("template", "t")],
            vec![],
            &ORDINARY,
        ),
        (
            ApprovalAction::HostAdd {
                destination: "ops@new.example".into(),
                alias: None,
                tailscale: false,
            },
            "Add a host",
            vec![value("ssh destination", "ops@new.example")],
            vec![],
            &DIRECT,
        ),
        (
            ApprovalAction::HostEdit {
                host_name: "box".into(),
                destination: None,
                alias: None,
                icon: None,
                color: None,
            },
            "Change a host's alias, icon or color",
            vec![
                value("host", "box"),
                Fact::Words("destination", "this machine"),
            ],
            vec![],
            &DIRECT,
        ),
        (
            ApprovalAction::HostRemove {
                host_name: "box".into(),
                destination: "ops@box.example".into(),
            },
            "Remove a host",
            vec![
                value("host", "box"),
                value("destination", "ops@box.example"),
            ],
            vec![],
            &DIRECT,
        ),
        (
            ApprovalAction::OpenUrl {
                url: "https://example.com/".into(),
                local_network: false,
                preapproved: false,
                tunnel_available: false,
            },
            "Open a link in your browser",
            vec![
                Fact::Identity("site", "example.com".into()),
                value("URL", "https://example.com/"),
            ],
            vec![],
            &ORDINARY,
        ),
        (
            ApprovalAction::LaunchWithAgentWrapper {
                verb: LaunchVerb::Create,
                host_name: "box".into(),
                cwd: "/w".into(),
                repo: None,
                title: None,
                launch: wrapped.clone(),
                source: None,
                prompt: None,
            },
            "Start a new session",
            vec![
                value("new session on host", "box"),
                value("folder", "/w"),
                Fact::Words("title", "generated"),
                chip_of(&wrapped),
                Fact::Words("agent", "Claude Code"),
                Fact::Words("model", "agent's default"),
                Fact::Words("effort", "agent's default"),
                Fact::Words("resume command", "none"),
            ],
            vec![
                boxed("agent-supplied wrapper", "wrap --"),
                boxed("command", "wrap -- claude"),
            ],
            &DIRECT,
        ),
        (
            ApprovalAction::LaunchEnvironment {
                verb: LaunchVerb::Create,
                scope: environment_scope(Place::TensorlakeAccount),
                place_name: None,
                cwd: "~".into(),
                repo: None,
                title: None,
                launch: plain.clone(),
                source: None,
                prompt: Some("start".into()),
            },
            "Start a session in a new sandbox or container and send a first message",
            vec![
                value("recipe", "dev"),
                Fact::Words("creates", "a new Tensorlake sandbox"),
                Fact::Words(
                    "what this does",
                    "Allow creates a new Tensorlake sandbox for this session. It bills while running; Suspend stops \
                     CPU and memory billing, and deleting its last session removes the sandbox and its files.",
                ),
                Fact::Composed("machine size", "2 CPUs · 4 GB memory · 20 GB disk".into()),
                preparation(),
                value("folder", "~"),
                Fact::Words("title", "generated"),
                chip_of(&plain),
                Fact::Words("resume command", "none"),
            ],
            vec![
                boxed("command", "agent --go"),
                boxed("initial prompt", "start"),
            ],
            &DIRECT,
        ),
        (
            ApprovalAction::LaunchEnvironment {
                verb: LaunchVerb::Clone,
                scope: environment_scope(Place::PodmanHost(3)),
                place_name: Some("build-box".into()),
                cwd: String::new(),
                repo: Some("acme/web".into()),
                title: Some("copy".into()),
                launch: plain.clone(),
                source: Some(target.clone()),
                prompt: None,
            },
            "Copy a session into a new sandbox or container",
            vec![
                value("copying session", "target title"),
                Fact::CopyIdentity("copied session id", reference("target")),
                value("copied session's host", "box"),
                value("recipe", "dev"),
                value("new container on host", "build-box"),
                Fact::Words(
                    "what this does",
                    "Allow creates a new container for this session on the container host. Deleting its last \
                     session removes the container and its files.",
                ),
                value("managed checkout of", "GitHub: acme/web"),
                value("title", "copy"),
                chip_of(&plain),
                Fact::Words("resume command", "none"),
            ],
            vec![boxed("command", "agent --go")],
            &DIRECT,
        ),
        (
            ApprovalAction::Prompt {
                target: target.clone(),
                launch: declared.clone(),
                screen_yolo: false,
                permission_summary: None,
                attached: false,
                prompt: "p".into(),
            },
            "Send a prompt to a session's agent",
            target_facts(vec![
                chip_of(&declared),
                Fact::Words(
                    "delivery",
                    "may mix with what you're typing or append to text already in the input",
                ),
            ]),
            vec![boxed("prompt", "p")],
            &ORDINARY,
        ),
    ];
    let mut kinds = std::collections::BTreeSet::new();
    for (action, heading, facts, boxes, answers) in cases {
        let stop = matches!(action, ApprovalAction::Stop { .. });
        let card = card_of(&request("r", "host", action), TunnelOffer::Offered);
        assert_eq!(card.stop_tab_summary.is_some(), stop, "{heading}");
        assert_eq!(card.heading, heading, "{}", card.kind);
        assert_eq!(card.facts, facts, "{}", card.kind);
        assert_eq!(card.boxes, boxes, "{}", card.kind);
        assert_eq!(card.notes, old_notes(card.kind), "{}", card.kind);
        assert_eq!(offered(&card), answers, "{}", card.kind);
        kinds.insert(card.kind);
    }
    assert_eq!(
        kinds.len(),
        15,
        "every old kind except the separately tested shortcut card has a case: {kinds:?}"
    );
}

/// The notes the old app drew after any refusal on a card of `kind`, in order.
fn old_notes(kind: &str) -> Vec<&'static str> {
    const WRAPPER: &str = "The agent supplied this wrapper. Farhelm can't inspect what it runs, so you need to allow it explicitly.";
    const HOST_CHANGE: &str = "Each host change needs your approval, even when the requesting host can run Farhelm \
                               commands without asking.";
    match kind {
        "launch_with_agent_wrapper" => vec![WRAPPER],
        "host_add" | "host_edit" => vec![HOST_CHANGE],
        // Not the old app's words: the card repeats today's Remove question (R-H5QRN).
        "host_remove" => vec![crate::hosts::remove::EXPLANATION, HOST_CHANGE],
        _ => vec![],
    }
}

/// Pin the wording around host values so the drawing cannot retype it. This covers the
/// narrow grant's label and help (the host named twice in the help, so it is clear the grant covers that host alone),
/// the fleet-wide label, the tunnel note, the From line's ID label and Copy ID, and every copy button's help, which
/// says the raw reference is what gets copied.
#[test]
fn the_wording_around_host_values_is_the_old_apps() {
    assert_eq!(ON_HOST_ONLY, ("Always allow on ", " only"));
    assert_eq!(FROM_HOST, "Always allow from ");
    assert_eq!(
        OWN_HOST_HELP.join("<host>"),
        "Let agents on <host> start, stop, restart, rename, replace, and delete sessions on <host> \
         without asking. This doesn't cover other hosts or launch templates. Some session actions still need approval."
    );
    let (before, after) = LeadNote::loopback_words(8123, TunnelOffer::Offered);
    assert_eq!(
        format!("{before}<host>{after}"),
        "This is port 8123 on <host>. Opening it directly would reach this Mac instead."
    );
    let (before, after) = LeadNote::loopback_words(443, TunnelOffer::NotOffered);
    assert_eq!(
        format!("{before}<host>{after}"),
        "This is port 443 on <host>. Opening this link would reach this computer instead. \
         Allowing public links doesn't cover local-network links."
    );
    assert_eq!(
        (FROM_ID_LABEL, FROM_COPY_NAME),
        ("From session ID", "Copy from session ID")
    );
    assert_eq!((COPY_ID, COPY), ("Copy ID", "Copy"));
    assert_eq!(
        COPY_HELP,
        "Copy the full session ID, including any escaped characters"
    );
}
