//! Recovery has only the stored checkout reservation to reconstruct the accepted launch.
use super::*;

/// A fresh-checkout reservation keeps the whole resolved launch, with
/// its directory and title inputs, so recovery rebuilds the accepted create
/// without a catalog lookup, and two launches differing only in a
/// choice their commands do not show (agent selection or spare policy) never
/// share a fingerprint. The `parent` member is always written as null,
/// and a reservation that still holds one decodes and is written back
/// byte for byte.
///
/// Why: reconciliation after a lost reply recovers the create from this
/// stored value alone; a fingerprint that dropped the selection would let
/// a reused key replay a different saved setup. Dropping or clearing the
/// old `parent` member would strand a checkout that was interrupted
/// before parent tracking was removed (R-3DX2F).
#[farhelm_testtrace::test]
fn fresh_fingerprint_binds_and_recovers_the_resolved_launch() {
    let root = tempfile::tempdir().unwrap();
    let checkout = checkout_fixture(root.path());
    let agent = |model: Option<&str>| SessionLaunch::Agent {
        custom_reporting: None,
        selection: farhelm_proto::LaunchSelection {
            guarded_reviewer: None,
            custom_agent: None,
            permission_flags: None,
            harness: LaunchHarness::Codex,
            model: model.map(str::to_string),
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
        start: vec!["same-command".into(), "{farhelm_args}".into()],
        resume: None,
    };
    let original = create_fingerprint(Some(&checkout), "", &agent(None), None, None);
    let mut with_spare = checkout.clone();
    with_spare.keep_spare = true;
    assert_ne!(
        original,
        create_fingerprint(Some(&with_spare), "", &agent(None), None, None),
        "prepared checkout policy is part of the accepted create even when argv is identical"
    );
    let old_wire = serde_json::to_value(&checkout).unwrap();
    assert!(old_wire.get("keep_spare").is_none());
    let old: farhelm_proto::ResolvedGithubCheckout = serde_json::from_value(old_wire).unwrap();
    assert!(!old.keep_spare);
    assert_eq!(
        original,
        create_fingerprint(Some(&old), "", &agent(None), None, None),
        "a pre-field resolved snapshot must retain its exact fingerprint bytes"
    );
    assert_ne!(
        original,
        create_fingerprint(Some(&checkout), "", &agent(Some("explicit")), None, None),
        "the selection is bound even when the commands are identical"
    );
    let launch = declared_command(
        "accepted-command {farhelm_args}",
        LaunchHarness::Codex,
        Some("accepted-resume {conversation} {farhelm_args}"),
    );
    for input in [None, Some(("same text", false)), Some(("same text", true))] {
        let encoded = create_fingerprint(
            Some(&checkout),
            "requested-cwd",
            &launch,
            Some("accepted-title"),
            input,
        );
        let FreshCreateFingerprint::GithubCheckout {
            prompt,
            synthetic_prompt,
            parent,
            requested_cwd,
            launch: recovered,
            title,
            checkout: resolved,
        } = serde_json::from_str(&encoded).unwrap()
        else {
            panic!("a launch fingerprint must retain its resolved snapshot");
        };
        assert!(encoded.contains(r#""parent":null"#), "{encoded}");
        assert_eq!(parent, None);
        assert_eq!(requested_cwd, "requested-cwd");
        assert_eq!(title.as_deref(), Some("accepted-title"));
        assert_eq!(*resolved, checkout);
        assert_eq!(*recovered, launch);
        assert_eq!(prompt.as_deref(), input.map(|(text, _)| text));
        assert_eq!(
            synthetic_prompt,
            input.is_some_and(|(_, synthetic)| synthetic)
        );
        // Old reservations have no source field. Re-encoding one must leave its bytes alone.
        assert_eq!(encoded.contains(r#""synthetic_prompt":"#), synthetic_prompt);
        assert_eq!(
            encoded,
            create_fingerprint(
                Some(&resolved),
                &requested_cwd,
                &recovered,
                title.as_deref(),
                prompt.as_deref().map(|text| (text, synthetic_prompt)),
            ),
            "recovery must reconstruct all accepted inputs"
        );

        let with_parent = encoded.replace(r#""parent":null"#, r#""parent":"parent-id""#);
        assert_ne!(with_parent, encoded, "premise: the stored parent was set");
        let stored: FreshCreateFingerprint = serde_json::from_str(&with_parent)
            .expect("a reservation made with a parent must still decode");
        assert_eq!(
            serde_json::to_string(&stored).unwrap(),
            with_parent,
            "wrapper approval writes a decoded reservation back, so nothing in it may change"
        );
    }
}

/// A fresh-checkout reservation in any other encoding does not decode:
/// an unknown future version, an existing-directory fingerprint, and a
/// `github_checkout_v3` reservation written before launch kinds.
///
/// Why: R-3DX2F and R-TWG51 have the retry of such
/// a key refused explicitly rather than treated as unknown, which would
/// allocate a second checkout for one intended create; reconciliation
/// turns this decode failure into that refusal.
#[farhelm_testtrace::test]
fn fresh_fingerprint_rejects_other_versions() {
    let root = tempfile::tempdir().unwrap();
    let checkout = checkout_fixture(root.path());
    let launch = SessionLaunch::plain_command("accepted-command");
    let encoded = create_fingerprint(Some(&checkout), "", &launch, None, None);
    let mut unknown: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    unknown["kind"] = serde_json::json!("github_checkout_future");
    assert!(serde_json::from_value::<FreshCreateFingerprint>(unknown).is_err());
    let existing = create_fingerprint(None, "/work", &launch, None, None);
    assert!(serde_json::from_str::<FreshCreateFingerprint>(&existing).is_err());
    let mut v3: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    let object = v3.as_object_mut().unwrap();
    object.remove("launch");
    object.insert("kind".into(), serde_json::json!("github_checkout_v3"));
    object.insert(
        "mode".into(),
        serde_json::json!({"Raw": {
            "invocation": "accepted-command",
            "agent_kind": null,
            "resume_template": null,
            "launch": null,
        }}),
    );
    assert!(serde_json::from_value::<FreshCreateFingerprint>(v3).is_err());
}
