//! The draft's rules without a window: turning a draft into a save request, reopening a saved recipe, and keeping each
//! base's and each agent mode's text. Ported from the old editor's own unit tests (`tensorlake/recipe_editor_tests.rs`
//! at reference commit `24bc0580`); the GPUI tests in `settings/recipe_editor_tests.rs` cover the drawn form.

use farhelm_proto::recipes::{BuildView, EndpointView, PrepareView, Tunnel};

use super::*;

/// A saved recipe as the list hands it to the editor, with a Claude Code endpoint that names a saved credential.
fn saved_view() -> RecipeView {
    RecipeView {
        label: None,
        name: "rust-dev".into(),
        size: Some(RecipeSize {
            cpus: 4,
            memory_gb: 8,
            disk_gb: 50,
        }),
        base: RecipeBase::ManagedUbuntu,
        packages: vec!["git".into(), "ripgrep".into()],
        claude: Some(EndpointView {
            base_url: "http://127.0.0.1:8080".into(),
            token_credential: Some("work-endpoint".into()),
        }),
        codex: None,
        github_token_credential: None,
        tunnels: vec![Tunnel {
            sandbox_port: 8080,
            host: "127.0.0.1".into(),
            port: 8080,
        }],
        snapshot: None,
        build: BuildView::Idle,
        prepared: None,
        preparation: PrepareView::Idle,
        cleanup_pending: false,
    }
}

/// The shared catalog holds Podman-only bases too, and an edit of another field must not silently change such a
/// recipe's image. Specified: a container base reopens as the container card with its reference and user, and a save
/// after a package edit sends the same base with the new packages.
#[test]
fn reopening_a_container_base_preserves_its_reference_and_user() {
    let mut view = saved_view();
    view.base = RecipeBase::ContainerImage {
        reference: "example.test/team/dev@sha256:abc123".into(),
        user: "dev".into(),
    };
    let mut draft = Draft::from_view(&view);
    assert_eq!(draft.base, Base::ContainerImage);
    draft.packages = "git jq".into();
    let save = draft.to_save().unwrap();
    assert_eq!(save.base, view.base);
    assert_eq!(save.packages, ["git", "jq"]);
}

/// Container edits must neither erase an earlier allocation choice nor turn the editor's
/// defaults into a stored choice. A switch to managed Ubuntu needs usable fields either way.
#[test]
fn container_sizes_survive_base_changes_without_inventing_one() {
    let mut view = saved_view();
    view.base = RecipeBase::ContainerImage {
        reference: "ubuntu:24.04".into(),
        user: "dev".into(),
    };
    for size in [view.size, Some(DEFAULT_SIZE), None] {
        view.size = size;
        let mut draft = Draft::from_view(&view);
        draft.packages = "jq".into();
        assert_eq!(draft.to_save().unwrap().size, size);
        draft.base = Base::TensorlakeUbuntu;
        assert_eq!(
            draft.to_save().unwrap().size,
            Some(size.unwrap_or(DEFAULT_SIZE))
        );
        draft.disk_gb = "70".into();
        draft.base = Base::ContainerImage;
        assert_eq!(draft.to_save().unwrap().size.unwrap().disk_gb, 70);
        draft.disk_gb = "0".into();
        assert_eq!(draft.to_save().unwrap().size, size);
        draft.base = Base::TensorlakeUbuntu;
        assert!(draft.to_save().is_err());
    }
}

/// Edit followed by Save must be a no-op on the helm: a draft that lost a field on the way in would silently stop
/// authenticating the endpoint. Specified: reopening a saved recipe and saving it unchanged sends the same definition
/// back, including the chosen credential's name, and reopening the same view gives an equal draft.
#[test]
fn an_unchanged_reopened_recipe_saves_back_unchanged() {
    let view = saved_view();
    let draft = Draft::from_view(&view);
    let save = draft.to_save().expect("a saved recipe is valid");
    assert_eq!(save.size, view.size);
    assert_eq!(save.base, view.base);
    assert_eq!(save.packages, view.packages);
    assert_eq!(save.tunnels, view.tunnels);
    let claude = save.claude.expect("the endpoint is kept");
    assert_eq!(claude.base_url, "http://127.0.0.1:8080");
    assert_eq!(claude.token_credential.as_deref(), Some("work-endpoint"));
    assert!(save.codex.is_none());
    assert_eq!(Draft::from_view(&view), draft, "reopening is stable");
}

/// The form is text, and a refusal it can explain locally is one the user sees at once instead of after a round trip.
/// Specified: package text splits on spaces and newlines with duplicates dropped; switching bases keeps each base's
/// text, and the request carries only the selected base plus packages; sizes and ports must be whole numbers in range;
/// the shared package rule applies to every base before anything is sent.
#[test]
fn drafts_become_requests_or_local_refusals() {
    let mut draft = Draft::new_recipe();
    draft.packages = "git ripgrep\njq  git".into();
    let save = draft.to_save().unwrap();
    assert_eq!(save.base, RecipeBase::ManagedUbuntu);
    assert_eq!(save.packages, vec!["git", "ripgrep", "jq"]);
    draft.base = Base::Image;
    draft.image = " team-base ".into();
    assert_eq!(
        draft.to_save().unwrap().base,
        RecipeBase::TensorlakeImage {
            image: "team-base".into()
        }
    );
    draft.base = Base::Snapshot;
    draft.snapshot_id = " snapshot1 ".into();
    let save = draft.to_save().unwrap();
    assert_eq!(
        save.base,
        RecipeBase::TensorlakeSnapshot {
            snapshot_id: "snapshot1".into()
        }
    );
    assert_eq!(save.packages, vec!["git", "ripgrep", "jq"]);
    draft.base = Base::TensorlakeUbuntu;
    assert_eq!(draft.image, " team-base ");
    assert_eq!(draft.snapshot_id, " snapshot1 ");
    assert_eq!(
        draft.packages, "git ripgrep\njq  git",
        "switching kept the text"
    );

    let mut bad = Draft::new_recipe();
    bad.cpus = "two".into();
    assert!(
        bad.to_save()
            .err()
            .expect("refused")
            .message
            .contains("CPUs")
    );
    let mut bad = Draft::new_recipe();
    bad.tunnels.push(TunnelDraft {
        sandbox_port: "70000".into(),
        host: "lb".into(),
        port: "1".into(),
    });
    assert!(bad.to_save().is_err());
    let mut bad = Draft::new_recipe();
    bad.packages = "-oAPT::x".into();
    assert!(bad.to_save().is_err(), "the shared package rule applies");
    bad.base = Base::Image;
    bad.image = "team-base".into();
    assert!(
        bad.to_save().is_err(),
        "custom bases still validate packages"
    );
}

/// A label is the one part of a saved recipe's naming the user may change, and an empty field is how they remove it.
/// Specified: a saved label reopens as typed text and saves back; a typed label is sent without surrounding blanks; a
/// blank field sends none; a label past the shared limit is a local refusal, and so is a line break or control
/// character anywhere in the typed text, the edges included, which trimming alone would hide (R-CC888).
#[test]
fn labels_reopen_change_and_clear() {
    let view = RecipeView {
        label: Some("Web tools".into()),
        ..saved_view()
    };
    let mut draft = Draft::from_view(&view);
    assert_eq!(draft.label, "Web tools");
    assert_eq!(draft.to_save().unwrap().label.as_deref(), Some("Web tools"));
    draft.label = "  כלי פיתוח ".into();
    assert_eq!(draft.to_save().unwrap().label.as_deref(), Some("כלי פיתוח"));
    draft.label = "  ".into();
    assert_eq!(draft.to_save().unwrap().label, None);
    draft.label = "x".repeat(65);
    assert!(draft.to_save().err().unwrap().message.contains("label"));
    for typed in ["Web\ntools", "Web\t", "\u{85}Web", "Web\u{2028}", "\n"] {
        draft.label = typed.into();
        assert!(
            draft
                .to_save()
                .err()
                .unwrap_or_else(|| panic!("{typed:?} is refused"))
                .message
                .contains("single line"),
            "{typed:?}"
        );
    }
}

/// An unchanged edit of a custom base must not silently remove its next build's packages. Specified: managed Ubuntu,
/// an image and a snapshot base each reopen with their packages one per line and save back the same base and packages.
#[test]
fn all_bases_reopen_with_their_packages() {
    for base in [
        RecipeBase::ManagedUbuntu,
        RecipeBase::TensorlakeImage {
            image: "team-base".into(),
        },
        RecipeBase::TensorlakeSnapshot {
            snapshot_id: "snapshot1".into(),
        },
    ] {
        let view = RecipeView {
            base,
            ..saved_view()
        };
        let draft = Draft::from_view(&view);
        assert_eq!(draft.packages, "git\nripgrep");
        let save = draft.to_save().expect("saved base stays valid");
        assert_eq!(save.base, view.base);
        assert_eq!(save.packages, view.packages);
    }
}

/// A stale draft carries a chosen name rather than an unseen saved secret, so changing servers must keep that explicit
/// choice (R-CNNSD: the endpoint picker "keeps the selected name across URL changes"), and only None or removing
/// the endpoint removes the reference, never the catalog entry. Specified: a new base URL keeps the token's name; an
/// empty token choice sends none; an empty URL in endpoint mode is a local refusal naming the base URL; None sends no
/// endpoint.
#[test]
fn named_endpoint_selection_survives_origin_changes_and_can_be_removed() {
    let mut draft = Draft::from_view(&saved_view());
    draft.claude.base_url = "https://another.example/v1".into();
    let selected = draft.to_save().unwrap().claude.unwrap();
    assert_eq!(selected.token_credential.as_deref(), Some("work-endpoint"));
    assert_eq!(selected.base_url, "https://another.example/v1");
    draft.claude.token_credential.clear();
    assert!(
        draft
            .to_save()
            .unwrap()
            .claude
            .unwrap()
            .token_credential
            .is_none()
    );
    draft.claude.token_credential = "work-endpoint".into();
    draft.claude.base_url.clear();
    assert!(draft.to_save().err().unwrap().message.contains("base URL"));
    draft.claude_mode = AgentMode::None;
    assert!(draft.to_save().unwrap().claude.is_none());
}

/// R-R7KJH: "switching between None and API endpoint retains the endpoint draft, but saving persists only the
/// currently selected choice". Sending a hidden endpoint would point the agent somewhere the user switched away from;
/// clearing the draft would lose what they typed. Specified: Claude's saved endpoint opens in endpoint mode and saves
/// it; None sends no endpoint while the typed URL stays; switching back sends it again.
#[test]
fn claude_modes_keep_the_endpoint_draft_and_submit_only_the_selected_choice() {
    let mut draft = Draft::from_view(&saved_view());
    assert_eq!(draft.claude_mode, AgentMode::Endpoint);
    assert!(draft.to_save().unwrap().claude.is_some());
    draft.claude_mode = AgentMode::None;
    assert!(draft.to_save().unwrap().claude.is_none());
    assert!(!draft.claude.base_url.is_empty());
    draft.claude_mode = AgentMode::Endpoint;
    assert!(draft.to_save().unwrap().claude.is_some());
}

/// The same rule for Codex, whose empty endpoint must fail locally rather than silently save None. Specified: endpoint
/// mode without a URL is refused; with one, the endpoint is sent; None sends none while the draft stays; a recipe saved
/// with a Codex endpoint reopens in API endpoint, and one saved without reopens in None.
#[test]
fn codex_modes_keep_the_endpoint_draft_and_submit_only_the_selected_choice() {
    let mut draft = Draft::new_recipe();
    draft.codex_mode = AgentMode::Endpoint;
    assert!(draft.to_save().err().unwrap().message.contains("base URL"));
    draft.codex.base_url = "https://codex.example/v1".into();
    draft.codex.token_credential = "endpoint-work".into();
    assert!(draft.to_save().unwrap().codex.is_some());
    draft.codex_mode = AgentMode::None;
    assert!(draft.to_save().unwrap().codex.is_none());
    assert_eq!(draft.codex.base_url, "https://codex.example/v1");
    let mut view = saved_view();
    assert!(view.codex.is_none(), "the fixture saves no Codex endpoint");
    assert_eq!(Draft::from_view(&view).codex_mode, AgentMode::None);
    view.codex = view.claude.clone();
    assert_eq!(Draft::from_view(&view).codex_mode, AgentMode::Endpoint);
}

/// A new recipe may select and edit its container base; reopening support alone would leave the provider impossible to
/// configure through Settings. Specified: a new draft on the container card saves the reference and user as typed.
#[test]
fn a_new_container_recipe_saves_edited_reference_and_user() {
    let mut draft = Draft::new_recipe();
    draft.name = "container-dev".into();
    draft.base = Base::ContainerImage;
    draft.container_reference = "registry.example.test/team/dev:stable".into();
    draft.container_user = "developer".into();
    let save = draft.to_save().unwrap();
    assert_eq!(
        save.base,
        RecipeBase::ContainerImage {
            reference: draft.container_reference,
            user: draft.container_user
        }
    );
}

/// The GitHub token is a catalog name like the endpoint's, so the same round trip must hold for it, and None must
/// remove the reference rather than send an empty name the helm would refuse as missing. Specified: a saved GitHub
/// token's name reopens and saves back; an empty choice sends none.
#[test]
fn the_github_token_choice_saves_back_and_none_sends_no_name() {
    let view = RecipeView {
        github_token_credential: Some("ci-token".into()),
        ..saved_view()
    };
    let mut draft = Draft::from_view(&view);
    assert_eq!(
        draft.to_save().unwrap().github_token_credential.as_deref(),
        Some("ci-token")
    );
    draft.github_token_credential.clear();
    assert!(draft.to_save().unwrap().github_token_credential.is_none());
}

/// The form parses text before checking recipe semantics. A malformed port
/// comes first, but a duplicate listener waits for a bad package to be fixed.
#[test]
fn tunnel_fields_follow_the_order_of_the_recipe_save_checks() {
    use farhelm_proto::recipes::TunnelField::{Host, Listener, Port};
    let mut draft = Draft::new_recipe();
    for (listener, host, port, field, remedy) in [
        ("", "localhost", "1", Listener, "enter the Inside port"),
        ("x", "localhost", "1", Listener, "enter a number"),
        ("22", "localhost", "1", Listener, "different Inside port"),
        ("8080", "localhost", "70000", Port, "1 to 65535"),
        ("8080", "localhost", "0", Port, "1 to 65535"),
        ("8080", " ", "1", Host, "enter the destination host"),
        ("8080", "bad host", "1", Host, "hostname"),
    ] {
        draft.tunnels = vec![TunnelDraft {
            sandbox_port: listener.into(),
            host: host.into(),
            port: port.into(),
        }];
        let error = draft.to_save().err().expect("invalid tunnel");
        assert_eq!(error.target, Some((0, field)));
        assert!(error.message.contains(remedy), "{error:?}");
    }
    draft.packages = "-bad".into();
    draft.tunnels = vec![
        TunnelDraft {
            sandbox_port: "8080".into(),
            host: "[::1]".into(),
            port: "22".into()
        };
        2
    ];
    draft.tunnels[1].port.clear();
    let error = draft.to_save().err().expect("unparsed port");
    assert_eq!(error.target, Some((1, Port)));
    draft.tunnels[1].port = "22".into();
    let error = draft.to_save().err().expect("invalid package");
    assert_eq!(error.target, None);
    assert!(error.message.contains("package"));
    draft.packages.clear();
    let error = draft.to_save().err().expect("duplicate listener");
    assert_eq!(error.target, Some((1, Listener)));
}

/// Add stays available at the limit. Save must explain how to shorten the list even if the
/// last row is empty. Once every port parses, other recipe checks still precede tunnel checks.
#[test]
fn excess_tunnels_need_a_list_remedy_even_before_typing() {
    use farhelm_proto::recipes::TUNNELS_CAP;
    let mut draft = Draft::new_recipe();
    draft.tunnels = (0..TUNNELS_CAP)
        .map(|index| TunnelDraft {
            sandbox_port: (8000 + index).to_string(),
            host: "localhost".into(),
            port: "22".into(),
        })
        .collect();
    assert!(draft.to_save().is_ok());
    draft.tunnels.push(TunnelDraft::default());
    let remedy = format!("Remove tunnels until at most {TUNNELS_CAP} remain");
    let error = draft.to_save().err().expect("empty excess row");
    assert_eq!(error.target, None);
    assert_eq!(error.message, remedy);
    draft.tunnels[TUNNELS_CAP] = TunnelDraft {
        sandbox_port: "9000".into(),
        host: "localhost".into(),
        port: "22".into(),
    };
    draft.packages = "-bad".into();
    assert!(
        draft
            .to_save()
            .err()
            .expect("invalid package")
            .message
            .contains("package")
    );
    draft.packages.clear();
    let error = draft.to_save().err().expect("filled excess row");
    assert_eq!(error.target, None);
    assert_eq!(error.message, remedy);
}
