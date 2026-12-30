//! Checkout previews must explain refusals without changing the name,
//! reserving the path or altering an existing working directory.

use super::*;

/// The binding cannot choose a different name than the requested intent,
/// and a newly occupied preview may never allocate an alternative. Dangling
/// links occupy names too. These refusals leave every fixture object intact.
#[farhelm_testtrace::test]
async fn checkout_binding_rejects_forged_names_and_changed_occupancy() {
    let state = StateDir::new();
    let root = tempfile::tempdir().unwrap();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    for name in ["bar", "bar-2", "../escaped", "unrelated"] {
        let mut checkout = checkout_fixture(root.path());
        checkout.preview.basename = name.into();
        checkout.preview.cwd = root
            .path()
            .canonicalize()
            .unwrap()
            .join(name)
            .to_str()
            .unwrap()
            .into();
        let error = sup
            .validate_destination(&checkout, None)
            .await
            .err()
            .expect("forged name refused");
        assert_eq!(
            error.downcast_ref::<RequestError>().unwrap().kind,
            ErrorKind::Conflict
        );
    }
    let checkout = checkout_fixture(root.path());
    std::fs::write(root.path().join("bar-1"), "foreign-file").unwrap();
    assert!(root.path().join("bar-1").is_file());
    let error = sup
        .validate_destination(&checkout, None)
        .await
        .err()
        .expect("stale binding refused");
    assert_eq!(
        error.downcast_ref::<RequestError>().unwrap().kind,
        ErrorKind::Conflict
    );
    assert_eq!(
        std::fs::read_to_string(root.path().join("bar-1")).unwrap(),
        "foreign-file"
    );
    let missing = root.path().join("missing-target");
    assert!(!missing.exists());
    std::os::unix::fs::symlink(&missing, root.path().join("bar-fix")).unwrap();
    assert!(
        std::fs::symlink_metadata(root.path().join("bar-fix"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(
        Supervisor::github_checkout_preview(
            &sup,
            "acme/bar",
            Some("Fix"),
            Some(root.path().to_str().unwrap().into()),
            Some(1)
        )
        .await
        .is_err()
    );
    let mut titled = checkout_fixture(root.path());
    titled.preview.basename = "bar-fix".into();
    titled.preview.cwd = format!("{}/bar-fix", titled.root);
    let error = sup
        .validate_destination(&titled, Some("Fix"))
        .await
        .err()
        .expect("occupied title refused");
    assert_eq!(
        error.downcast_ref::<RequestError>().unwrap().kind,
        ErrorKind::Conflict
    );
    assert_eq!(
        std::fs::read_link(root.path().join("bar-fix")).unwrap(),
        missing
    );
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 2);
    assert!(sup.store.working_copy_rows().await.unwrap().is_empty());
}

/// Older apps advance an occupied default name by recognizing this exact
/// phrase. Failure to list a folder must never make them try another name.
#[farhelm_testtrace::test]
async fn checkout_preview_distinguishes_a_taken_name_from_an_unreadable_folder() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let path = root.path().canonicalize().unwrap().join("bar-fix");
    std::fs::create_dir(&path).unwrap();
    assert!(path.is_dir());
    let error = Supervisor::github_checkout_preview(
        &sup,
        "acme/bar",
        Some("Fix"),
        Some(root.path().to_str().unwrap().to_owned()),
        Some(1),
    )
    .await
    .unwrap_err();
    let refusal = error.downcast_ref::<RequestError>().unwrap();
    assert_eq!(refusal.kind, ErrorKind::Conflict);
    assert_eq!(
        refusal.message,
        format!(
            "The checkout name is taken at {}. Either a directory with that checkout name already exists, a file or link uses it, or Farhelm has reserved it. Choose another name.",
            path.display()
        )
    );

    // Simulate the directory becoming a file between resolution and
    // listing. Permission bits alone cannot force an error as root.
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, b"file").unwrap();
    assert!(path.is_file());
    let refusal = preview_occupied_names(path.to_str().unwrap(), "repo")
        .await
        .unwrap_err();
    assert_eq!(refusal.kind, ErrorKind::InvalidRequest);
    assert!(refusal.message.contains(path.to_str().unwrap()));
    assert!(refusal.message.ends_with(CHANGE_THE_FOLDER));

    // A second race can remove the resolved ancestor before metadata.
    std::fs::remove_file(&path).unwrap();
    assert!(!path.try_exists().unwrap());
    let refusal = check_checkout_ancestor("/configured", &path)
        .await
        .unwrap_err();
    assert_eq!(refusal.kind, ErrorKind::InvalidRequest);
    assert!(refusal.message.contains("checkout folder /configured"));
    assert!(refusal.message.ends_with(CHANGE_THE_FOLDER));
}

/// A missing home concerns the target host's checkout settings. Paths
/// beyond the limit must leave the remedy visible in bounded CLI output.
#[farhelm_testtrace::test]
fn checkout_folder_advice_does_not_blame_the_working_directory() {
    let error = expand_checkout_folder("~/work", None).unwrap_err();
    let refusal = error.downcast_ref::<RequestError>().unwrap();
    assert_eq!(refusal.kind, ErrorKind::InvalidRequest);
    assert!(refusal.message.contains("Checkout folder ~/work"));
    assert!(
        refusal
            .message
            .contains("absolute path. Change the Default")
    );
    assert!(refusal.message.ends_with(CHANGE_THE_FOLDER));
    assert!(!refusal.message.contains("working directory"));
    let message = checkout_path_too_long();
    assert!(message.contains("shorter name") && message.ends_with(CHANGE_THE_FOLDER));
    // A long, undecodable resolved path must never reach display
    // conversion. Construct it in memory to avoid the OS path limit.
    use std::os::unix::ffi::OsStringExt;
    let oversized = PathBuf::from(std::ffi::OsString::from_vec(vec![0xff; 4097]));
    let refusal = checkout_folder_text("/alias", &oversized).unwrap_err();
    assert!(refusal.message.contains("4096-byte"));
    assert!(!refusal.message.contains('�') && !refusal.message.contains("/alias"));
}

/// Root resolution must never replace invalid UTF-8 with a different path,
/// or interpret a relative root against the supervisor process. Preview
/// bounds and label validation must refuse before scanning or allocation.
/// Only the invalid-name fixture is omitted on macOS: APFS cannot create
/// that name, but relative-root, bounds and label refusals remain portable.
#[farhelm_testtrace::test]
async fn checkout_roots_and_preview_fields_fail_closed() {
    let state = StateDir::new();
    let root = tempfile::tempdir().unwrap();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    #[cfg(not(target_os = "macos"))]
    {
        use std::os::unix::ffi::OsStringExt;
        let invalid = root
            .path()
            .join(std::ffi::OsString::from_vec(vec![b'x', 0xff]));
        std::fs::create_dir(&invalid).unwrap();
        let alias = root.path().join("valid-alias");
        std::os::unix::fs::symlink(&invalid, &alias).unwrap();
        assert!(alias.canonicalize().unwrap().to_str().is_none());
        let error = sup
            .resolve_checkout_root(alias.to_str().unwrap())
            .await
            .unwrap_err();
        let message = error.to_string();
        assert!(message.contains("not valid UTF-8"));
        assert!(message.contains(alias.to_str().unwrap()));
        assert!(message.contains(&invalid.canonicalize().unwrap().display().to_string()));
        assert!(message.ends_with(CHANGE_THE_FOLDER));
    }
    assert!(
        sup.resolve_checkout_root("relative-root")
            .await
            .unwrap_err()
            .to_string()
            .contains("absolute")
    );
    let long = "x".repeat(4097);
    let message = sup
        .resolve_checkout_root(&long)
        .await
        .unwrap_err()
        .to_string();
    assert!(message.contains("4096-byte") && !message.contains(&long));
    assert!(message.ends_with(CHANGE_THE_FOLDER));
    for title in ["\n".to_string(), "x".repeat(65537)] {
        assert!(
            Supervisor::github_checkout_preview(
                &sup,
                "acme/bar",
                Some(&title),
                Some(root.path().to_str().unwrap().into()),
                Some(1)
            )
            .await
            .is_err()
        );
    }
    let checkout = checkout_fixture(root.path());
    let error = sup
        .validate_destination(&checkout, Some("\n"))
        .await
        .err()
        .expect("control-only title refused");
    assert_eq!(
        error.downcast_ref::<RequestError>().unwrap().kind,
        ErrorKind::InvalidRequest
    );
    assert_eq!(
        std::fs::read_dir(root.path()).unwrap().count(),
        if cfg!(target_os = "macos") { 0 } else { 2 }
    );
    assert!(sup.store.working_copy_rows().await.unwrap().is_empty());
}

/// An absolute path can pass the default setting's syntax check and
/// still name a file. A failed sandbox launch can remove the host, so
/// preview must point to the default and qualify the host override.
#[farhelm_testtrace::test]
async fn checkout_preview_names_the_default_when_a_file_is_configured() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("file");
    std::fs::write(&file, "existing file").unwrap();
    assert!(file.is_file());
    let message = Supervisor::github_checkout_preview(
        &sup,
        "acme/bar",
        None,
        Some(file.to_str().unwrap().into()),
        Some(1),
    )
    .await
    .unwrap_err()
    .to_string();
    assert!(message.contains(&format!("{} doesn't point to a folder", file.display())));
    assert!(
        message.contains("unless this host has its own Checkout folder"),
        "{message}"
    );
    assert!(
        message.contains("Default checkout folder in Settings → Checkouts"),
        "{message}"
    );
}
