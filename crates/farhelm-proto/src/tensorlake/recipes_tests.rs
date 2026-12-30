//! Validation tables for recipes. The helm and the UI both run these checks,
//! so a regression here is a regression on both sides of the wire.

use super::*;

/// A masked field hides a paste error. Distinguish it from a length error without revealing the input.
#[test]
fn token_errors_explain_the_limit_without_quoting_the_token() {
    assert_eq!(check_token(&"x".repeat(TOKEN_CAP)), Ok(()));
    assert_eq!(check_token(""), Err("a token is required"));
    assert_eq!(
        check_token(&"x".repeat(TOKEN_CAP + 1)),
        Err("a token can contain at most 4096 visible ASCII characters")
    );
    for token in ["Bearer abc", "abc\ndef", "abc\tdef"] {
        assert_eq!(
            check_token(token),
            Err("a token can't contain spaces, tabs or line breaks. Paste only the token.")
        );
    }
    assert_eq!(
        check_token("abcé"),
        Err("a token can contain only visible ASCII characters")
    );
}

/// Renaming Rust variants must preserve recipe, template and snapshot JSON.
/// The compatibility import names the same type, so old callers can read the
/// shared catalog without a second model or translation step.
#[test]
fn shared_bases_preserve_stored_tags_and_provider_compatibility() {
    let cases = [
        (
            serde_json::json!({"kind":"tensorlake_ubuntu"}),
            RecipeBase::ManagedUbuntu,
            true,
            true,
        ),
        (
            serde_json::json!({"kind":"image","image":"team/base"}),
            RecipeBase::TensorlakeImage {
                image: "team/base".into(),
            },
            true,
            false,
        ),
        (
            serde_json::json!({"kind":"snapshot","snapshot_id":"abc123"}),
            RecipeBase::TensorlakeSnapshot {
                snapshot_id: "abc123".into(),
            },
            true,
            false,
        ),
        (
            serde_json::json!({"kind":"container_image","reference":"example.test/team/base@sha256:abc","user":"dev"}),
            RecipeBase::ContainerImage {
                reference: "example.test/team/base@sha256:abc".into(),
                user: "dev".into(),
            },
            false,
            true,
        ),
    ];
    for (json, expected, tensorlake, podman) in cases {
        let base: crate::tensorlake::recipes::RecipeBase =
            serde_json::from_value(json.clone()).unwrap();
        assert_eq!(base, expected);
        assert_eq!(serde_json::to_value(&base).unwrap(), json);
        assert_eq!(base.supports(ProviderKind::Tensorlake), tensorlake);
        assert_eq!(base.requires_size(), tensorlake);
        assert_eq!(base.supports(ProviderKind::Podman), podman);
        let mut save = serde_json::to_value(recipe()).unwrap();
        save["base"] = json;
        let decoded: RecipeSave = serde_json::from_value(save.clone()).unwrap();
        assert_eq!(decoded.base, expected);
        assert!(check_recipe(&decoded).is_ok());
        save["base"]["unrecognized"] = true.into();
        assert!(serde_json::from_value::<RecipeSave>(save).is_err());
    }
}

/// Container bases preserve literal provider inputs, including IPv6 registries
/// and account spellings outside the recipe-name grammar. Required fields and
/// process-argument NUL exclusion are the catalog's structural contract. Podman
/// and image inspection decide whether those values resolve at runtime.
#[test]
fn container_base_validation_preserves_literal_inputs() {
    let mut save = recipe();
    for (reference, user) in [
        (
            "example.test:5000/team/dev@sha256:abc123".to_string(),
            "dev_user-2".to_string(),
        ),
        (
            "[2001:db8::1]:5000/team/dev:latest".into(),
            "Dev.User".into(),
        ),
        ("example.test/team/dev:latest".into(), "_dev".into()),
        ("example.test/team/dev:latest".into(), "1001".into()),
        ("literal-reference".repeat(40), "literal-user".repeat(4)),
        (
            "-provider-validates-this".into(),
            "literal account spelling".into(),
        ),
    ] {
        let base = RecipeBase::ContainerImage { reference, user };
        save.base = base.clone();
        assert!(check_recipe(&save).is_ok());
        let decoded: RecipeSave =
            serde_json::from_value(serde_json::to_value(&save).unwrap()).unwrap();
        assert_eq!(decoded.base, base);
    }
    for (reference, user) in [
        ("", "dev"),
        ("image", ""),
        ("image\0suffix", "dev"),
        ("image", "dev\0suffix"),
    ] {
        save.base = RecipeBase::ContainerImage {
            reference: reference.into(),
            user: user.into(),
        };
        assert!(check_recipe(&save).is_err(), "{reference:?} {user:?}");
    }
}

/// A place carries provider identity durably, while its host remains a registry
/// reference that the helm validates when resolving a launch target.
#[test]
fn places_round_trip_with_their_provider() {
    for (place, json, provider) in [
        (
            crate::Place::TensorlakeAccount,
            serde_json::json!({"kind":"tensorlake_account"}),
            ProviderKind::Tensorlake,
        ),
        (
            crate::Place::PodmanHost(7),
            serde_json::json!({"kind":"podman_host","host":7}),
            ProviderKind::Podman,
        ),
    ] {
        assert_eq!(serde_json::to_value(place).unwrap(), json);
        assert_eq!(serde_json::from_value::<crate::Place>(json).unwrap(), place);
        assert_eq!(place.provider(), provider);
    }
    assert!(
        serde_json::from_value::<crate::Place>(serde_json::json!({"kind":"future_provider"}))
            .is_err()
    );
}

/// A valid managed recipe that each test varies in one field.
fn recipe() -> RecipeSave {
    RecipeSave {
        label: None,
        size: Some(RecipeSize {
            cpus: 2,
            memory_gb: 4,
            disk_gb: 20,
        }),
        base: RecipeBase::ManagedUbuntu,
        packages: vec!["ripgrep".into()],
        claude: None,
        codex: None,
        github_token_credential: None,
        tunnels: vec![],
    }
}

/// Spec: names are `^[a-z][a-z0-9-]*$`, not ending in `-`, 1 to 32 bytes.
///
/// Why: the name goes verbatim into the builder sandbox's name and into URL
/// paths. A name outside the grammar would either need sanitizing (letting
/// two recipes share a builder) or break the path.
#[test]
fn recipe_names_follow_the_sandbox_name_grammar() {
    for good in ["rust-dev", "a", "py3", "a-b-c", &"x".repeat(32)] {
        assert_eq!(check_recipe_name(good), Ok(()), "{good:?}");
    }
    for bad in [
        "",
        "Rust",
        "-x",
        "x-",
        "9x",
        ".",
        "..",
        "rust dev",
        "rust_dev",
        "rüst",
        &"x".repeat(33),
    ] {
        assert!(check_recipe_name(bad).is_err(), "{bad:?}");
    }
}

/// Spec: a label is one line of at most 64 Unicode scalar values, counted
/// without surrounding blanks. Control characters and the line and paragraph
/// separators are refused wherever they stand; right-to-left text and
/// invisible format characters are not.
///
/// Why: labels are drawn inside menu rows that hold one line, and the
/// separators break a line without being control characters. The limit counts
/// characters so a label in a non-Latin script is not cut to a third of the
/// length. Hidden characters are the display's job (R-07RYQ).
#[test]
fn recipe_labels_are_one_short_line_in_any_script() {
    let longest = "語".repeat(RECIPE_LABEL_CAP);
    for good in [
        "",
        "   ",
        "Rust and web tools",
        "כלי פיתוח",
        "hidden\u{202e}mark",
        &longest,
        &format!("  {longest}  "),
    ] {
        assert_eq!(check_recipe_label(good), Ok(()), "{good:?}");
    }
    for bad in [
        "two\nlines",
        "tab\there",
        "trailing\n",
        "nul\0",
        "next\u{85}line",
        "line\u{2028}separator",
        "paragraph\u{2029}separator",
        &"語".repeat(RECIPE_LABEL_CAP + 1),
    ] {
        assert!(check_recipe_label(bad).is_err(), "{bad:?}");
        let mut save = recipe();
        save.label = Some(bad.into());
        assert!(check_recipe(&save).is_err(), "a save is refused: {bad:?}");
    }
    assert_eq!(recipe_label("  Web tools "), Some("Web tools".into()));
    assert_eq!(recipe_label(" \u{a0} "), None, "only blanks is no label");
}

/// Spec: a save or view without a label carries no `label` field, and one
/// that never had the field decodes to no label. The save's other fields stay
/// strict.
///
/// Why: recipes stored, exported or pushed before labels existed must keep
/// loading, and a helm that predates labels refuses unknown save fields, so
/// an unlabeled recipe must not send one.
#[test]
fn a_missing_label_stays_missing_on_the_wire() {
    let unlabeled = serde_json::to_value(recipe()).unwrap();
    assert!(unlabeled.get("label").is_none());
    let decoded: RecipeSave = serde_json::from_value(unlabeled.clone()).unwrap();
    assert_eq!(decoded.label, None);
    let mut labeled = unlabeled.clone();
    labeled["label"] = "Web tools".into();
    let decoded: RecipeSave = serde_json::from_value(labeled.clone()).unwrap();
    assert_eq!(decoded.label.as_deref(), Some("Web tools"));
    assert_eq!(serde_json::to_value(&decoded).unwrap(), labeled);

    let mut view = unlabeled;
    view["name"] = "web".into();
    let decoded: RecipeView = serde_json::from_value(view.clone()).unwrap();
    assert_eq!(decoded.label, None);
    assert!(
        serde_json::to_value(&decoded)
            .unwrap()
            .get("label")
            .is_none()
    );
    view["label"] = "Web tools".into();
    let decoded: RecipeView = serde_json::from_value(view).unwrap();
    assert_eq!(decoded.label.as_deref(), Some("Web tools"));
}

/// Spec: package text splits on any ASCII whitespace, keeps order, and drops
/// exact duplicates.
///
/// Why: the editor is one text box where people paste lists separated by
/// spaces or newlines; the stored order is what apt receives.
#[test]
fn package_text_splits_on_whitespace_and_drops_duplicates() {
    assert_eq!(
        parse_packages("  git\tripgrep\n\njq git  ripgrep\r\nclang "),
        vec!["git", "ripgrep", "jq", "clang"]
    );
    assert!(parse_packages(" \n\t").is_empty());
}

/// Spec: package words are Debian names with an optional `:arch` and
/// `=version`; anything starting with `-` or carrying shell punctuation is
/// refused.
///
/// Why: the build passes these to apt-get. Quoting stops the shell, but
/// apt-get still reads a quoted `-o...` word as an option, so the leading
/// character rule is the actual boundary.
#[test]
fn package_words_are_debian_names_only() {
    for good in [
        "ripgrep",
        "g++",
        "libssl-dev",
        "python3.12",
        "pkg:amd64",
        "pkg=1.2-3ubuntu1",
        "pkg:arm64=1:2.0~rc1+dfsg",
        "0ad",
    ] {
        let mut save = recipe();
        save.packages = vec![good.into()];
        assert_eq!(check_recipe(&save), Ok(()), "{good:?}");
    }
    for bad in [
        "-oAPT::Get::foo",
        "a;b",
        "a b",
        "$(id)",
        "Ripgrep",
        "x",
        "pkg:",
        "pkg=",
        "pkg=1 2",
        "",
        &"a".repeat(129),
    ] {
        let mut save = recipe();
        save.packages = vec![bad.into()];
        assert!(check_recipe(&save).is_err(), "{bad:?}");
    }
    let mut save = recipe();
    save.packages = (0..=PACKAGES_CAP).map(|n| format!("pkg{n}")).collect();
    assert!(check_recipe(&save).is_err(), "more than the cap");
}

/// The wire decoder and the in-process validator must agree even when a
/// client hides the size card. A later base switch can revive a dormant size.
#[test]
fn recipe_size_follows_base_support() {
    let mut save = recipe();
    let original = save.size.take().unwrap();
    for base in [
        RecipeBase::ManagedUbuntu,
        RecipeBase::TensorlakeImage {
            image: "team/dev".into(),
        },
        RecipeBase::TensorlakeSnapshot {
            snapshot_id: "abc123".into(),
        },
    ] {
        save.base = base;
        assert!(check_recipe(&save).is_err());
        assert!(
            serde_json::from_value::<RecipeSave>(serde_json::to_value(&save).unwrap()).is_err()
        );
    }
    save.base = RecipeBase::ContainerImage {
        reference: "example.test/team/dev".into(),
        user: "dev".into(),
    };
    let mut json = serde_json::to_value(&save).unwrap();
    assert!(json.get("size").is_none());
    let decoded: RecipeSave = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(check_recipe(&decoded), Ok(()));
    assert_eq!(decoded.size, None);
    json["name"] = "dev".into();
    let view: RecipeView = serde_json::from_value(json).unwrap();
    assert_eq!(view.size, None);
    assert_eq!(view.applicable_size(), None);

    save.size = Some(RecipeSize {
        cpus: 0,
        ..original
    });
    assert!(check_recipe(&save).is_err());
    assert!(serde_json::from_value::<RecipeSave>(serde_json::to_value(&save).unwrap()).is_err());
}

/// Spec: sizes are whole numbers within loose sanity bounds, never zero.
///
/// Why: a zero size can only be a form mistake; the real plan limits are
/// Tensorlake's to enforce, so the bounds are deliberately wide.
#[test]
fn sizes_are_bounded_and_non_zero() {
    for (cpus, memory_gb, disk_gb) in [
        (0, 4, 20),
        (2, 0, 20),
        (2, 4, 0),
        (65, 4, 20),
        (2, 513, 20),
        (2, 4, 4097),
    ] {
        let mut save = recipe();
        save.size = Some(RecipeSize {
            cpus,
            memory_gb,
            disk_gb,
        });
        assert!(check_recipe(&save).is_err(), "{cpus}/{memory_gb}/{disk_gb}");
    }
    let mut save = recipe();
    save.size = Some(RecipeSize {
        cpus: 64,
        memory_gb: 512,
        disk_gb: 4096,
    });
    assert_eq!(check_recipe(&save), Ok(()));
}

/// Spec: image names are 1 to 200 bytes of `[A-Za-z0-9._/:-]` not starting
/// with `-`; snapshot IDs are 1 to 64 lowercase letters and digits.
///
/// Why: both reach Tensorlake's API and the UI verbatim; refusing punctuation
/// early gives a clearer message than a create failure minutes later.
#[test]
fn reused_images_and_snapshots_have_narrow_shapes() {
    let check = |base: RecipeBase| {
        let mut save = recipe();
        save.base = base;
        check_recipe(&save)
    };
    for good in ["team-base", "tensorlake/ubuntu-systemd", "org/img:v1.2_3"] {
        assert_eq!(
            check(RecipeBase::TensorlakeImage { image: good.into() }),
            Ok(()),
            "{good:?}"
        );
    }
    for bad in ["", "-x", "a b", "a;b", &"a".repeat(201)] {
        assert!(
            check(RecipeBase::TensorlakeImage { image: bad.into() }).is_err(),
            "{bad:?}"
        );
    }
    assert_eq!(
        check(RecipeBase::TensorlakeSnapshot {
            snapshot_id: "ov8u0zj19vjgt1n66pnid".into()
        }),
        Ok(())
    );
    for bad in ["", "ABC", "a-b", &"a".repeat(65)] {
        assert!(
            check(RecipeBase::TensorlakeSnapshot {
                snapshot_id: bad.into()
            })
            .is_err(),
            "{bad:?}"
        );
    }
}

/// Optional packages have the same apt argument boundary for every base.
/// Image and snapshot choices must not bypass package validation, including an
/// option-looking package word that shell quoting alone would not make safe.
#[test]
fn every_base_accepts_optional_packages_and_refuses_apt_options() {
    for base in [
        RecipeBase::ManagedUbuntu,
        RecipeBase::TensorlakeImage {
            image: "team/base".into(),
        },
        RecipeBase::TensorlakeSnapshot {
            snapshot_id: "usersnapshot".into(),
        },
    ] {
        let mut save = recipe();
        save.base = base;
        save.packages = vec![];
        assert!(check_recipe(&save).is_ok());
        save.packages = vec!["jq".into()];
        assert!(check_recipe(&save).is_ok());
        save.packages = vec!["-oAPT::Get::foo".into()];
        assert!(check_recipe(&save).is_err());
    }
}

/// Spec: an endpoint's base URL is http(s) with a host, optional port and
/// path, and no credentials, query or fragment; named endpoint credentials
/// use the same immutable-name grammar as recipes.
///
/// Why: credentials belong to the separate catalog. An at-sign introduces
/// credentials in the authority and is a literal character in the path.
/// A user fixing a typo needs to know which part failed. Check the entire
/// refusal because repeating even part of a pasted URL can expose a secret.
#[test]
fn endpoint_urls_and_credential_names_are_checked() {
    for good in [
        "http://127.0.0.1:8080",
        "https://lb.internal/v1",
        "HTTP://Example.COM:443/",
        "http://[::1]:8080/path",
        "https://api.example.com/@team/v1",
        "http://ollama-server:1/v1",
        "https://[::1]:65535",
    ] {
        assert_eq!(check_base_url(good), Ok(()), "{good:?}");
    }
    assert_eq!(check_base_url(""), Err("enter a base URL"));
    for bad in [
        "ftp://host",
        "http://user:pw@host",
        "http://user@host/path",
        "http://host?x=1",
        "http://host#frag",
        "http://host\\path",
        "http://host/\0",
        "http://host/é",
        "127.0.0.1:8080",
        &format!("http://host/{}", "x".repeat(BASE_URL_CAP)),
    ] {
        assert_eq!(
            check_base_url(bad),
            Err("use an http or https base URL without credentials, query or fragment"),
            "{bad:?}"
        );
    }
    for bad in [
        "http://",
        "http://:11434/v1",
        "http://ollama_server:11434/v1",
        "http://[]",
        "http://[bad]:8080",
        "http://[::1",
        "http://[::1]x",
        "http://-host",
    ] {
        assert_eq!(
            check_base_url(bad),
            Err(
                "use a valid host name (letters, digits, dots and hyphens), IPv4 address or bracketed IPv6 address"
            ),
            "{bad:?}"
        );
    }
    for bad in [
        "http://host:114340/v1",
        "http://host:0",
        "http://host:65536",
        "http://host:/v1",
        "http://host:abc",
        "http://[::1]:000001",
    ] {
        assert_eq!(
            check_base_url(bad),
            Err("port must be a whole number from 1 to 65535"),
            "{bad:?}"
        );
    }
    for bad in [
        "http://ho st",
        "http://host/\t",
        "http://host\n",
        "http://host/\u{a0}",
    ] {
        assert_eq!(
            check_base_url(bad),
            Err("base URL can't contain spaces, tabs or line breaks"),
            "{bad:?}"
        );
    }
    let with_token = |name: Option<&str>| {
        let mut save = recipe();
        save.claude = Some(EndpointSave {
            base_url: "http://127.0.0.1:8080".into(),
            token_credential: name.map(str::to_string),
        });
        check_recipe(&save)
    };
    assert_eq!(with_token(None), Ok(()));
    assert!(
        with_token(Some("")).is_err(),
        "None is explicit; an empty identity is invalid"
    );
    assert_eq!(with_token(Some("work-endpoint")), Ok(()));
    assert!(with_token(Some("has space")).is_err());
    assert!(with_token(Some(&"t".repeat(RECIPE_NAME_CAP + 1))).is_err());
    let mut save = recipe();
    save.codex = Some(EndpointSave {
        base_url: "http://user@host".into(),
        token_credential: None,
    });
    assert!(check_recipe(&save).unwrap_err().starts_with("Codex: "));
}

/// Give the two ports independent values so a test can tell which one
/// triggered a refusal.
fn tunnel(sandbox_port: u16, host: &str, port: u16) -> Tunnel {
    Tunnel {
        sandbox_port,
        host: host.into(),
        port,
    }
}

/// Both save paths accept DNS names, IPv4 and bracketed IPv6. At the
/// 32-tunnel limit all listeners may reach the same SSH service.
/// Only the listening side needs a distinct port and reserves 22 for SSH.
/// Spaces and option-shaped names fall outside the accepted host
/// spelling even though the relay no longer builds an SSH command (R-EAETN).
#[test]
fn tunnels_are_checked() {
    let mut save = recipe();
    for host in [
        "lb.internal",
        "127.0.0.1",
        "[::1]",
        "LB-1.Example.com",
        "localhost",
    ] {
        save.tunnels = vec![tunnel(8080, host, 8080)];
        assert_eq!(check_recipe(&save), Ok(()), "{host:?}");
    }
    for host in [
        "",
        "-x",
        "a b",
        "a..b",
        "999.1.1.1",
        "::1",
        "[::1",
        "a_b",
        "-oProxyCommand=x",
    ] {
        save.tunnels = vec![tunnel(8080, host, 8080)];
        assert!(check_recipe(&save).is_err(), "{host:?}");
    }
    save.tunnels = (1000..1032).map(|p| tunnel(p, "[::1]", 22)).collect();
    assert_eq!(check_tunnels(&save.tunnels), Ok(()));
    assert_eq!(check_recipe(&save), Ok(()));
    save.tunnels.push(tunnel(1032, "[::1]", 22));
    let issue = TunnelIssue::TooMany;
    assert_eq!(check_tunnels_detailed(&save.tunnels), Err(issue.clone()));
    assert_eq!(
        check_recipe_detailed(&save),
        Err(RecipeIssue::Tunnel(issue))
    );
    assert_eq!(
        check_recipe(&save).unwrap_err(),
        "you can configure at most 32 tunnels"
    );
}

/// The editors need the exact input even when the helm's words are the
/// same for two fields. Check those words independently so adding a row
/// number to an editor cannot change a refusal for another caller.
#[test]
fn tunnel_errors_identify_the_input_and_keep_the_plain_message() {
    use TunnelField::{Host, Listener, Port};
    use TunnelReason::{DuplicateListener, InvalidHost, ReservedListener, ZeroPort};

    let range = "tunnel ports must be from 1 to 65535";
    for (bad, field, reason, message) in [
        (tunnel(0, "h", 1), Listener, ZeroPort, range),
        (tunnel(1, "h", 0), Port, ZeroPort, range),
        (
            tunnel(22, "h", 22),
            Listener,
            ReservedListener,
            "choose a different listening port because 22 is reserved for SSH",
        ),
        (
            tunnel(8080, "b", 2),
            Listener,
            DuplicateListener(8080),
            "listening port 8080 is used by two tunnels",
        ),
        (
            tunnel(8081, "", 2),
            Host,
            InvalidHost(String::new()),
            r#""" is not a host name, IPv4 address or bracketed IPv6 address"#,
        ),
        (
            tunnel(8081, "::1", 2),
            Host,
            InvalidHost("::1".into()),
            r#""::1" is not a host name, IPv4 address or bracketed IPv6 address"#,
        ),
    ] {
        let mut save = recipe();
        save.tunnels = vec![tunnel(8080, "a", 1), bad];
        let issue = TunnelIssue::Row {
            index: 1,
            field,
            reason,
        };
        assert_eq!(check_tunnels_detailed(&save.tunnels), Err(issue.clone()));
        assert_eq!(
            check_recipe_detailed(&save),
            Err(RecipeIssue::Tunnel(issue))
        );
        assert_eq!(check_tunnels(&save.tunnels).unwrap_err(), message);
        assert_eq!(check_recipe(&save).unwrap_err(), message);
    }
}

/// Even the last non-tunnel check takes precedence. An editor should never
/// send the user to a tunnel while a credential selection blocks the save.
#[test]
fn recipe_credentials_are_checked_before_tunnels() {
    let mut save = recipe();
    save.tunnels = vec![tunnel(22, "h", 1)];
    assert!(matches!(
        check_recipe_detailed(&save),
        Err(RecipeIssue::Tunnel(_))
    ));
    save.github_token_credential = Some("invalid name".into());
    let message = "select a valid GitHub credential name";
    assert_eq!(
        check_recipe_detailed(&save),
        Err(RecipeIssue::Other(message.into()))
    );
    assert_eq!(check_recipe(&save).unwrap_err(), message);
}

/// Spec: the source's JSON is tagged by `kind` in snake case, and a save
/// refuses unknown fields at every level (top, size, source, tunnel,
/// endpoint, and inside a create) while a view tolerates them, nested ones
/// included.
///
/// Why: the UI and helm share these types, but a browser tab can outlive a
/// helm upgrade; reads must stay tolerant, while a save must not silently
/// drop a field the user set.
#[test]
fn wire_shapes_are_tagged_and_saves_are_strict() {
    assert_eq!(
        serde_json::to_value(RecipeBase::TensorlakeSnapshot {
            snapshot_id: "abc".into()
        })
        .unwrap(),
        serde_json::json!({"kind": "snapshot", "snapshot_id": "abc"})
    );
    let strict = |edit: &dyn Fn(&mut serde_json::Value)| {
        let mut save = serde_json::to_value(recipe()).unwrap();
        save["claude"] =
            serde_json::json!({"base_url": "http://127.0.0.1:8080", "token_credential": null});
        save["tunnels"] = serde_json::json!([{"sandbox_port": 8080, "host": "h", "port": 8080}]);
        assert!(
            serde_json::from_value::<RecipeSave>(save.clone()).is_ok(),
            "premise: the unedited save decodes"
        );
        edit(&mut save);
        serde_json::from_value::<RecipeSave>(save).is_err()
    };
    assert!(
        strict(&|save| save["surprise"] = serde_json::json!(true)),
        "top level"
    );
    assert!(
        strict(&|save| save["size"]["gpus"] = serde_json::json!(1)),
        "size"
    );
    assert!(
        strict(&|save| save["base"]["base_image"] = serde_json::json!("team-base")),
        "base"
    );
    assert!(
        strict(&|save| save["source"] = serde_json::json!({"kind":"packages", "packages":[]})),
        "legacy source is never silently accepted on save"
    );
    for base in [
        serde_json::json!({"kind":"image", "image":"team/base", "later":true}),
        serde_json::json!({"kind":"snapshot", "snapshot_id":"usersnapshot", "later":true}),
    ] {
        assert!(
            strict(&|save| save["base"] = base.clone()),
            "each base variant refuses unknown fields"
        );
    }
    assert!(
        strict(&|save| save["tunnels"][0]["bind"] = serde_json::json!("0.0.0.0")),
        "tunnel"
    );
    assert!(
        strict(&|save| save["claude"]["model"] = serde_json::json!("x")),
        "endpoint"
    );
    let mut create = serde_json::to_value(CreateRecipe {
        name: "a".into(),
        recipe: recipe(),
    })
    .unwrap();
    create["recipe"]["size"]["gpus"] = serde_json::json!(1);
    assert!(
        serde_json::from_value::<CreateRecipe>(create).is_err(),
        "a create's nested recipe is just as strict"
    );
    let view = serde_json::json!({
        "name": "a", "size": {"cpus": 1, "memory_gb": 1, "disk_gb": 1},
        "base": {"kind": "image", "image": "x", "later": 1}, "packages": [], "claude": null, "codex": null,
        "tunnels": [{"sandbox_port": 1, "host": "h", "port": 2, "later": 1}],
        "snapshot": {"id": "s1", "built_at": 1, "base_image": "b", "disk_gb": 1, "packages": [],
            "claude_version": null, "codex_version": null, "later": 1},
        "build": {"state": "building", "step": "codex", "started_at": 1, "later": 1},
        "cleanup_pending": false, "added_later": {"id": "later"}
    });
    let view = serde_json::from_value::<RecipeView>(view).expect("unknown fields are tolerated");
    assert_eq!(
        view.snapshot.as_ref().unwrap().base,
        RecipeBase::ManagedUbuntu,
        "older snapshot metadata describes the standard base"
    );
    assert_eq!(
        view.snapshot.map(|snapshot| snapshot.id).as_deref(),
        Some("s1")
    );
    assert_eq!(
        view.build,
        BuildView::Building {
            step: BuildStep::Codex,
            started_at: 1
        }
    );
    let older = serde_json::json!({
        "name": "a", "size": {"cpus": 1, "memory_gb": 1, "disk_gb": 1},
        "base": {"kind": "image", "image": "x"}, "packages": [], "claude": null, "codex": null, "tunnels": []
    });
    let older = serde_json::from_value::<RecipeView>(older).expect("build fields may be absent");
    assert_eq!(older.prepared, None);
    assert_eq!(older.preparation, PrepareView::Idle);
    assert_eq!(
        (older.snapshot, older.build, older.cleanup_pending),
        (None, BuildView::Idle, false),
        "a reply without build fields reads as nothing built and nothing running"
    );
}

const WAIT_NOTE: &str = "This can take several minutes when Tensorlake is busy.";

/// Lazy preparation is separate from Build and preserves strict request shapes.
/// Stable phase numbers let setup and recipe status use the same five-step text.
/// Only the first two steps can still be waiting for a preparer sandbox.
#[test]
fn preparation_status_is_tagged_and_steps_are_numbered() {
    let phases = [
        PrepareStep::Creating,
        PrepareStep::Starting,
        PrepareStep::Installing,
        PrepareStep::Snapshotting,
        PrepareStep::Finishing,
    ];
    assert_eq!(phases.len(), usize::from(PrepareStep::COUNT));
    for (index, step) in phases.into_iter().enumerate() {
        assert_eq!(usize::from(step.number()), index + 1);
        assert!(!step.label().is_empty());
        assert_eq!(
            step.wait_note(),
            matches!(step, PrepareStep::Creating | PrepareStep::Starting).then_some(WAIT_NOTE),
            "{step:?}"
        );
        let view = PrepareView::Preparing {
            step,
            started_at: 42,
        };
        let wire = serde_json::to_value(&view).unwrap();
        assert_eq!(wire["state"], "preparing");
        assert_eq!(serde_json::from_value::<PrepareView>(wire).unwrap(), view);
    }
    for (reason, wire) in [
        (PreparedStaleReason::Expired, "expired"),
        (PreparedStaleReason::FarhelmUpdated, "farhelm_updated"),
        (PreparedStaleReason::SnapshotRebuilt, "snapshot_rebuilt"),
    ] {
        assert_eq!(serde_json::to_value(reason).unwrap(), wire);
    }
    let failure = PrepareView::Failed {
        step: PrepareStep::Installing,
        message: "refused".into(),
        at: 44,
    };
    assert_eq!(
        serde_json::to_value(failure).unwrap(),
        serde_json::json!({"state":"failed", "step":"installing", "message":"refused", "at":44})
    );
    let mut save = serde_json::to_value(recipe()).unwrap();
    save["prepared"] = serde_json::json!({"id":"not-user-owned"});
    assert!(serde_json::from_value::<RecipeSave>(save).is_err());
}

/// Spec: recipe saves refuse the removed `claude_login_credential` and
/// `codex_login_credential` fields, at the top level of a bare save and inside
/// a create request, whatever their value (a name or null); a recipe view that
/// an older helm sends with those fields still reads.
///
/// Why: Farhelm no longer stores or ships subscription logins, so a stale
/// client selecting one must get a clear refusal instead of a save that
/// silently drops its choice. The view half only pins that the removal did
/// not tighten `RecipeView`, whose readers tolerate unknown fields by design
/// (see its doc).
#[test]
fn removed_login_selections_are_refused_on_save() {
    for field in ["claude_login_credential", "codex_login_credential"] {
        for value in [serde_json::json!("work-login"), serde_json::Value::Null] {
            let mut save = serde_json::to_value(recipe()).unwrap();
            assert!(
                serde_json::from_value::<RecipeSave>(save.clone()).is_ok(),
                "premise: the unedited save decodes"
            );
            assert!(
                serde_json::from_value::<CreateRecipe>(
                    serde_json::json!({"name": "rust-dev", "recipe": save.clone()})
                )
                .is_ok(),
                "premise: a create request carrying the unedited save decodes"
            );
            save[field] = value.clone();
            assert!(
                serde_json::from_value::<RecipeSave>(save.clone()).is_err(),
                "{field} = {value} decoded in a save"
            );
            let create = serde_json::json!({"name": "rust-dev", "recipe": save});
            assert!(
                serde_json::from_value::<CreateRecipe>(create).is_err(),
                "{field} = {value} decoded in a create request"
            );
        }
    }
    let view = serde_json::json!({
        "name": "rust-dev",
        "size": {"cpus": 2, "memory_gb": 4, "disk_gb": 20},
        "base": {"kind": "tensorlake_ubuntu"},
        "packages": [],
        "claude": null,
        "codex": null,
        "claude_login_credential": "claude-work",
        "codex_login_credential": null,
        "github_token_credential": null,
        "tunnels": [],
    });
    assert_eq!(
        serde_json::from_value::<RecipeView>(view).unwrap().name,
        "rust-dev"
    );
}

/// Spec: build status is tagged by `state` in snake case, steps are numbered
/// 1 to 9 in build order, and every step has a label.
///
/// Why: the list shows "step n of 9" from these numbers and builds its
/// sentences from the labels; a renumbered or unlabeled step would show a
/// wrong or empty progress line. Cleaning precedes the two steps that
/// wait for a build sandbox, so the note starts at step two.
#[test]
fn build_status_is_tagged_and_steps_are_numbered_in_order() {
    assert_eq!(
        serde_json::to_value(BuildView::Building {
            step: BuildStep::ClaudeCode,
            started_at: 7
        })
        .unwrap(),
        serde_json::json!({"state": "building", "step": "claude_code", "started_at": 7})
    );
    let steps = [
        BuildStep::Cleaning,
        BuildStep::Creating,
        BuildStep::Starting,
        BuildStep::Connecting,
        BuildStep::Packages,
        BuildStep::ClaudeCode,
        BuildStep::Codex,
        BuildStep::Snapshotting,
        BuildStep::Finishing,
    ];
    assert_eq!(steps.len(), usize::from(BuildStep::COUNT));
    for (index, step) in steps.iter().enumerate() {
        assert_eq!(usize::from(step.number()), index + 1, "{step:?}");
        assert!(!step.label().is_empty(), "{step:?}");
        assert_eq!(
            step.wait_note(),
            matches!(step, BuildStep::Creating | BuildStep::Starting).then_some(WAIT_NOTE),
            "{step:?}"
        );
    }
}
