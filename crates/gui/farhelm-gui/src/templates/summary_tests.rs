//! Tests of the Templates list's one-line summaries.
//!
//! Every list uses this line to tell similar templates apart. Check both the words and which values the
//! renderer will escape and isolate.

use farhelm_proto::launcher::{LauncherKind, TemplateDestination, TemplateFields};
use farhelm_proto::{LaunchEffort, LaunchHarness, LaunchPermission, LaunchTarget, Place};

use super::summary::{Part, parts, plain};

/// A template that sets nothing says so, rather than drawing an empty line under its name.
#[test]
fn a_template_that_sets_nothing_says_so() {
    assert_eq!(plain(&TemplateFields::default()), "Sets nothing yet");
}

/// The launch and its destination get the start of the line, where a narrow list has room to show them.
/// Prompts and commands still get a mention without their potentially long contents.
#[test]
fn fields_are_named_in_the_fixed_order() {
    let fields = TemplateFields {
        name: Some("review".into()),
        destination: Some(TemplateDestination::Folder("/src/app".into())),
        host: Some("install-one".into()),
        resume_command: Some(Some("tool --resume {conversation} {farhelm_args}".into())),
        yolo: Some(false),
        command: Some("tool {farhelm_args}".into()),
        wrapper_prefix: Some(Some(vec!["env".into(), "FOO='a b'".into()])),
        permission_flags: Some(vec!["--sandbox".into(), "read only".into()]),
        permissions: Some(Some(LaunchPermission::Custom)),
        effort: Some(Some(LaunchEffort::High.into())),
        model: Some(Some("gpt-6-luna".into())),
        agent: Some(LaunchHarness::Codex),
        kind: Some(LauncherKind::Agent),
        prompt: Some("hello".into()),
        ..TemplateFields::default()
    };
    assert_eq!(
        plain(&fields),
        "Agent launch · Codex · Unavailable host · /src/app · Initial prompt · gpt-6-luna · Effort High · \
         Approvals Custom · --sandbox 'read only' · Wrapper prefix env FOO='a b' · Command · Not YOLO · \
         Resume command · Name review"
    );
}

/// A saved identity follows alias changes. A session-owned host or a row reaching a different installation
/// cannot take its place, even if the recorded identity still matches.
#[test]
fn a_host_summary_names_only_the_installation_the_template_can_use() {
    use crate::hosts::tests::{aliased, connecting, host};
    use farhelm_proto::ui_channel::HostStateView;

    let fields = TemplateFields {
        host: Some("install-one".into()),
        destination: Some(TemplateDestination::Folder("/src/אב".into())),
        prompt: Some("hello".into()),
        ..TemplateFields::default()
    };
    // The recorded installation is enough to name a host even when it isn't connected.
    let mut other = host(1, "local", connecting(1, None));
    other.identity = Some("install-two".into());
    let mut listed = host(2, "ssh", connecting(1, None));
    listed.identity = fields.host.clone();
    for alias in ["build", "אב\u{200B}"] {
        listed = aliased(listed, alias, "build.invalid");
        assert_eq!(
            parts(&fields, &[&other, &listed]),
            vec![
                Part::Host(alias.into()),
                Part::Words(" · ".into()),
                Part::Mono("/src/אב".into()),
                Part::Words(" · ".into()),
                Part::Words("Initial prompt".into()),
            ]
        );
    }
    let unavailable = parts(&fields, &[]);
    assert_eq!(unavailable[0], Part::Words("Unavailable host".into()));
    assert_eq!(parts(&fields, &[&other]), unavailable);
    listed.is_session_owned = true;
    assert_eq!(parts(&fields, &[&listed]), unavailable);
    listed.is_session_owned = false;
    listed.state = HostStateView::IdentityMismatch {
        recorded: "install-one".into(),
        reported: "install-two".into(),
    };
    assert_eq!(parts(&fields, &[&listed]), unavailable);
}

/// A repository identifies the checkout. An empty destination still needs a label so the row doesn't
/// imply that the template leaves the destination alone.
#[test]
fn a_destination_shows_its_value_or_names_the_empty_field() {
    for (destination, expected) in [
        (
            TemplateDestination::Github("org/repo".into()),
            Part::Host("org/repo".into()),
        ),
        (
            TemplateDestination::Github(String::new()),
            Part::Words("Destination".into()),
        ),
        (
            TemplateDestination::Folder(String::new()),
            Part::Words("Folder".into()),
        ),
    ] {
        let fields = TemplateFields {
            destination: Some(destination),
            ..TemplateFields::default()
        };
        assert_eq!(parts(&fields, &[]), vec![expected]);
    }
}

/// Values a template carries are host-supplied text and come back as host parts, shell words in the monospace face,
/// so the list draws them escaped; the app's own words around them stay words.
#[test]
fn template_values_are_host_text() {
    let fields = TemplateFields {
        model: Some(Some("model\u{200B}x".into())),
        wrapper_prefix: Some(Some(vec!["nice".into()])),
        name: Some("review".into()),
        ..TemplateFields::default()
    };
    assert_eq!(
        parts(&fields, &[]),
        vec![
            Part::Host("model\u{200B}x".into()),
            Part::Words(" · ".into()),
            Part::Words("Wrapper prefix ".into()),
            Part::Mono("nice".into()),
            Part::Words(" · ".into()),
            Part::Words("Name ".into()),
            Part::Host("review".into()),
        ]
    );
}

/// Explicit resets read as defaults, and the permission names what the launch would request: with no agent type a
/// reset depends on the agent; with Claude it is Claude's guarded mode by its own name; with Cursor, which has no
/// guarded mode, it is YOLO.
#[test]
fn resets_and_permissions_read_as_the_launch_would_request() {
    let reset = |agent| TemplateFields {
        agent,
        model: Some(None),
        effort: Some(None),
        permissions: Some(None),
        wrapper_prefix: Some(None),
        resume_command: Some(None),
        ..TemplateFields::default()
    };
    assert_eq!(
        plain(&reset(None)),
        "Model default · Effort default · Approvals Agent default · Wrapper prefix none · Resume default"
    );
    assert_eq!(
        plain(&reset(Some(LaunchHarness::Claude))),
        "Claude · Model default · Effort default · Approvals Guarded · Claude auto mode · Wrapper prefix none · \
         Resume default"
    );
    assert!(
        plain(&reset(Some(LaunchHarness::Cursor))).contains("Approvals YOLO"),
        "Cursor defaults to YOLO"
    );
    let yolo = TemplateFields {
        permissions: Some(Some(LaunchPermission::Yolo)),
        yolo: Some(true),
        ..TemplateFields::default()
    };
    assert_eq!(plain(&yolo), "Approvals YOLO · YOLO");
}

/// An explicit unavailable mode is part of the stored template. Presenting the default instead misdescribes what a
/// user would edit or approve.
#[test]
fn explicit_unavailable_modes_keep_their_names() {
    for (agent, permission, expected) in [
        (
            LaunchHarness::Claude,
            LaunchPermission::Approve,
            "Approve (not supported) · Claude",
        ),
        (
            LaunchHarness::Pi,
            LaunchPermission::Custom,
            "Custom (not supported) · Pi",
        ),
    ] {
        assert_eq!(
            plain(&TemplateFields {
                agent: Some(agent),
                permissions: Some(Some(permission)),
                ..TemplateFields::default()
            }),
            expected
        );
    }
}

/// A container template should name the same machine as the launcher. A removed host and a template
/// disabled by Adopt both need a new choice. Neither ID is a name. Keep each name isolated so a
/// right-to-left value cannot move the app's words or the other name. A legacy recipe-only template
/// describes the same sandbox as an explicit target.
#[test]
fn a_placement_reads_as_the_environment_it_makes() {
    use crate::hosts::tests::reference_hosts;

    let placed = |place| TemplateFields {
        target: Some(LaunchTarget::Environment {
            recipe: "web".into(),
            place,
        }),
        ..TemplateFields::default()
    };
    let listed = reference_hosts();
    let hosts = listed.iter().collect::<Vec<_>>();
    let prefix = vec![
        Part::Words("New ".into()),
        Part::Host("web".into()),
        Part::Words(" ".into()),
    ];
    let mut container = prefix.clone();
    container.push(Part::Words("container".into()));
    let mut named = container.clone();
    named.extend([Part::Words(" on ".into()), Part::Host("build-box".into())]);
    assert_eq!(parts(&placed(Place::PodmanHost(2)), &hosts), named);
    container.push(Part::Words(" on an unavailable host".into()));
    for id in [0, 7] {
        assert_eq!(parts(&placed(Place::PodmanHost(id)), &hosts), container);
    }
    assert_eq!(plain(&placed(Place::TensorlakeAccount)), "New web sandbox");
    let mut sandbox = prefix;
    sandbox.push(Part::Words("sandbox".into()));
    assert_eq!(parts(&placed(Place::TensorlakeAccount), &hosts), sandbox);
    let legacy = TemplateFields {
        recipe: Some("web".into()),
        ..TemplateFields::default()
    };
    assert_eq!(parts(&legacy, &hosts), sandbox);
}

/// The retired workspace-trust field is never mentioned, since applying a template ignores it, and a retired container
/// field is named so the user can find and remove it.
#[test]
fn retired_fields_are_named_only_where_they_still_matter() {
    let fields = TemplateFields {
        workspace_trust: Some(Some(true)),
        container: Some(None),
        ..TemplateFields::default()
    };
    assert_eq!(plain(&fields), "Old container reset");
}
