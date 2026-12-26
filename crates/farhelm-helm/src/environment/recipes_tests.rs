//! Recipe compatibility, store transactions and the protected catalog routes.
//! Route tests use offline host actors and distinct marker values so a leaked
//! credential in any response shows up in a substring check.

use super::tests_support::save;
use super::*;
use crate::rest_harness::{FleetBuilder, Harness};
use axum::body::Body;
use axum::http::Request;
use tower::ServiceExt as _;

/// Missing Podman state must load as empty, and Tensorlake-only writes retain
/// their historical fields without introducing a new provider wrapper.
#[test]
fn old_tensorlake_state_loads_without_a_podman_map() {
    let legacy = serde_json::json!({
        "snapshot": {"id": "built", "built_at": 7, "disk_gb": 20},
        "pending_create_at": 9,
        "builder_sandbox_id": "builder",
        "retired_snapshots": ["retired"]
    });
    let state: RecipeState = serde_json::from_value(legacy).unwrap();
    assert!(state.podman.is_empty());
    assert!(state.needs_cleanup());
    assert_eq!(
        state.snapshot.as_ref().unwrap().base,
        RecipeBase::ManagedUbuntu
    );
    let encoded = serde_json::to_value(&state).unwrap();
    assert!(encoded.get("podman").is_none());
    assert_eq!(
        encoded["snapshot"]["base"],
        serde_json::json!({"kind":"tensorlake_ubuntu"})
    );
    assert_eq!(encoded["pending_create_at"], 9);
    assert_eq!(encoded["builder_sandbox_id"], "builder");
    assert_eq!(
        serde_json::from_value::<RecipeState>(encoded).unwrap(),
        state
    );
    assert_eq!(
        serde_json::from_str::<RecipeState>("{}").unwrap(),
        RecipeState::default()
    );
}

/// A write for either provider must retain every other place's owned IDs. Host
/// IDs are numeric map keys on disk, keeping a place independent of its label.
#[test]
fn podman_places_round_trip_independently_of_tensorlake_state() {
    let json = serde_json::json!({
        "snapshot": {"id": "tensorlake-built"},
        "podman": {
            "7": {
                "image": {
                    "id": "sha256:built", "built_at": 10,
                    "base": {"kind":"container_image", "reference":"example.test/team/dev:latest", "user":"dev"},
                    "packages": ["git"]
                },
                "prepared": {
                    "id": "sha256:prepared", "prepared_at": 11,
                    "farhelm_version":"test-version", "source_image":"sha256:built",
                    "login": {"name":"dev", "home":"/home/dev", "uid":1000},
                    "facts": {"home":"/home/dev", "farhelm_path":"/home/dev/bin/farhelm", "state_dir":"/home/dev/state", "farhelm_version":"test-version"}
                },
                "retired_images": ["sha256:old"]
            },
            "8": {"builder_container_id":"builder-eight", "build_started_at":12}
        }
    });
    let mut state: RecipeState = serde_json::from_value(json).unwrap();
    let places = state.podman.clone();
    assert_eq!(places.len(), 2);
    assert_eq!(
        places[&7].prepared.as_ref().unwrap().source_image,
        "sha256:built"
    );
    assert!(state.needs_cleanup());
    state.pending_create_at = Some(13);
    let encoded = serde_json::to_value(&state).unwrap();
    assert_eq!(
        encoded["podman"]["8"]["builder_container_id"],
        "builder-eight"
    );
    let decoded: RecipeState = serde_json::from_value(encoded).unwrap();
    assert_eq!(decoded.podman, places);
    assert_eq!(decoded.snapshot.unwrap().id, "tensorlake-built");
    assert_eq!(decoded.pending_create_at, Some(13));
}

/// Forgetting a recipe must never lose an image, a container or interrupted
/// work. Empty place records themselves hold no cleanup obligation.
#[test]
fn every_owned_podman_resource_blocks_recipe_removal() {
    assert!(!RecipeState::default().needs_cleanup());
    for resource in [
        serde_json::json!({"image":{"id":"built","built_at":10,"base":{"kind":"tensorlake_ubuntu"},"packages":[]}}),
        serde_json::json!({"prepared":{"id":"prepared","prepared_at":11,"farhelm_version":"test","source_image":"built","facts":{"home":"/home/dev","farhelm_path":"/home/dev/bin/farhelm","state_dir":"/home/dev/state","farhelm_version":"test"},"login":{"name":"dev","home":"/home/dev","uid":1000}}}),
        serde_json::json!({"builder_container_id":"builder"}),
        serde_json::json!({"preparer_container_id":"preparer"}),
        serde_json::json!({"build_started_at":10}),
        serde_json::json!({"prepare_started_at":11}),
        serde_json::json!({"retired_images":["retired"]}),
    ] {
        let mut state = RecipeState::default();
        state
            .podman
            .insert(7, serde_json::from_value(resource).unwrap());
        assert!(state.needs_cleanup());
    }
    let mut empty = RecipeState::default();
    empty.podman.insert(7, PodmanRecipeState::default());
    assert!(!empty.needs_cleanup());
}

const TOKEN: &str = "private-endpoint-token-marker";
const OTHER_TOKEN: &str = "private-replacement-token-marker";
const ENDPOINT: &str = "work-endpoint";
const OTHER_ENDPOINT: &str = "other-endpoint";

/// Saved values live outside recipes. Distinct names and marker values let
/// route assertions distinguish a valid reference from accidental disclosure.
async fn seed_credentials(store: &HelmStore) {
    for (name, secret) in [(ENDPOINT, TOKEN), (OTHER_ENDPOINT, OTHER_TOKEN)] {
        store
            .create_credential(farhelm_proto::credentials::CreateCredential {
                name: name.into(),
                kind: farhelm_proto::credentials::CredentialKind::EndpointToken,
                secret: secret.into(),
            })
            .await
            .unwrap();
    }
}

/// A fresh store in its own temporary directory. The directory is returned so
/// it outlives the store.
async fn store() -> (tempfile::TempDir, HelmStore) {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = HelmStore::open(&dir.path().join("helm.db"))
        .await
        .expect("open a fresh store");
    seed_credentials(&store).await;
    (dir, store)
}

/// A Claude endpoint selecting a credential name, with no secret in its request.
fn with_claude(base_url: &str, credential: Option<&str>) -> RecipeSave {
    let mut recipe = save();
    recipe.claude = Some(EndpointSave {
        base_url: base_url.into(),
        token_credential: credential.map(str::to_string),
    });
    recipe
}

/// Observe setup's resolved value privately; recipe storage contains only names.
async fn claude_token(store: &HelmStore, name: &str) -> Option<String> {
    let endpoint = store
        .tensorlake_recipes()
        .await
        .unwrap()
        .into_iter()
        .find(|(stored, _)| stored == name)
        .expect("the recipe exists")
        .1
        .claude?;
    store.resolve_endpoint(endpoint).await.unwrap().token
}

/// Read `(spec_json, state_json, created_at)` of a row straight from the table.
async fn raw_row(store: &HelmStore, name: &str) -> (String, String, i64) {
    let name = name.to_string();
    store
        .conn()
        .call("test read", move |conn| {
            Ok(conn.query_row(
                "SELECT spec_json, state_json, created_at FROM tensorlake_recipes WHERE name = ?1",
                [&name],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?)
        })
        .await
        .unwrap()
}

/// Spec: creating a recipe whose name exists is refused and leaves the stored
/// recipe exactly as it was; an invalid name or definition is refused before
/// anything is stored.
///
/// Why: "New recipe" must never overwrite a recipe (the same name may have
/// been created meanwhile), and an overwrite would also silently replace the
/// other recipe's endpoint choices.
#[farhelm_testtrace::test]
async fn create_refuses_an_existing_name_and_invalid_input() {
    let (_dir, store) = store().await;
    store
        .create_tensorlake_recipe(
            "rust-dev".into(),
            with_claude("http://127.0.0.1:8080", Some(ENDPOINT)),
        )
        .await
        .unwrap()
        .unwrap_or_else(|_| panic!("first create succeeds"));
    let before = raw_row(&store, "rust-dev").await;
    let mut other = save();
    other.size.as_mut().unwrap().cpus = 4;
    assert_eq!(
        store
            .create_tensorlake_recipe("rust-dev".into(), other)
            .await
            .unwrap()
            .err(),
        Some(Refusal::Exists)
    );
    assert_eq!(raw_row(&store, "rust-dev").await, before);
    assert!(matches!(
        store
            .create_tensorlake_recipe("Rust Dev".into(), save())
            .await
            .unwrap(),
        Err(Refusal::Invalid(_))
    ));
    let mut bad = save();
    bad.size.as_mut().unwrap().cpus = 0;
    assert!(matches!(
        store
            .create_tensorlake_recipe("py-data".into(), bad)
            .await
            .unwrap(),
        Err(Refusal::Invalid(_))
    ));
    assert_eq!(store.tensorlake_recipes().await.unwrap().len(), 1);
}

/// The final check must name only the providers with outstanding work,
/// once each. In particular, two outstanding container cleanups alone
/// must not turn into a request for a Tensorlake key.
#[farhelm_testtrace::test]
async fn final_recipe_delete_names_remaining_providers() {
    let (_dir, store) = store().await;
    super::tests_support::create(&store, "dev").await;
    for with_account in [false, true] {
        store
            .update_tensorlake_recipe_state("dev", move |_, state| {
                for host in [7, 8] {
                    state.podman.entry(host).or_default().builder_container_id =
                        Some("builder".into());
                }
                state.pending_create_at = with_account.then_some(1);
            })
            .await
            .unwrap()
            .unwrap();
        let (_, before) = store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
        assert_eq!(before.podman.len(), 2);
        assert_eq!(before.pending_create_at.is_some(), with_account);
        let refusal = store
            .delete_tensorlake_recipe("dev".into())
            .await
            .unwrap()
            .unwrap_err();
        let response = refusal_response("dev", refusal);
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let bytes = axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert_eq!(text.matches("Podman").count(), 1, "{text}");
        assert_eq!(text.contains("Tensorlake"), with_account, "{text}");
        let (_, after) = store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
        assert_eq!(after, before);
    }
}

/// A hidden size field cannot erase a saved choice or silently authorize a
/// return to a sandbox-capable base. Both the edit reply and reload keep it.
#[farhelm_testtrace::test]
async fn recipe_edits_preserve_dormant_size() {
    let harness = helm().await;
    let store = &harness.store;
    let put = |edit: &RecipeSave| {
        call(
            &harness,
            "PUT",
            "/api/tensorlake/recipes/dev",
            Some(serde_json::to_string(edit).unwrap()),
        )
    };
    let mut edit = save();
    let original = edit.size.unwrap();
    store
        .create_tensorlake_recipe("dev".into(), edit.clone())
        .await
        .unwrap()
        .unwrap();
    edit.base = RecipeBase::ContainerImage {
        reference: "example.test/team/dev".into(),
        user: "dev".into(),
    };
    edit.size = None;
    let (status, body) = put(&edit).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let view: RecipeView = serde_json::from_str(&body).unwrap();
    assert_eq!(view.size, Some(original));
    assert_eq!(view.applicable_size(), None);
    let (stored, _) = store.tensorlake_recipe_row("dev").await.unwrap().unwrap();
    assert_eq!(stored.size, Some(original));
    edit.base = RecipeBase::ManagedUbuntu;
    let (status, body) = put(&edit).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        body.contains("enter a sandbox size for this base"),
        "{body}"
    );
    assert!(matches!(
        store
            .update_tensorlake_recipe("dev".into(), edit.clone())
            .await
            .unwrap(),
        Err(Refusal::Invalid(_))
    ));
    assert!(decode_spec("dev", &serde_json::to_string(&edit).unwrap()).is_err());
    edit.size = stored.size;
    let (status, body) = put(&edit).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let restored: RecipeView = serde_json::from_str(&body).unwrap();
    assert_eq!(restored.applicable_size(), Some(original));
}

/// Spec: an update that keeps the recipe a package recipe writes only
/// `spec_json` (and `updated_at`); the row's `state_json` and `created_at`
/// survive byte for byte. An update or delete
/// of a missing name is refused as missing and creates nothing.
///
/// Why: `state_json` holds the only record of Tensorlake resources and each
/// Podman place's owned artifacts. A user's save racing a build must
/// never drop it, which is why the two live in separate columns with separate
/// writers; this pins the user-save side of that split.
#[farhelm_testtrace::test]
async fn updates_write_the_spec_and_never_the_build_state() {
    let (_dir, store) = store().await;
    super::tests_support::create(&store, "rust-dev").await;
    // What a build records, planted directly.
    let state = r#"{"snapshot":{"id":"snap123"},"builder_sandbox_id":"sbx456","podman":{"7":{"builder_container_id":"builder-owned","prepare_started_at":20}}}"#;
    {
        let state = state.to_string();
        store
            .conn()
            .call("plant state", move |conn| {
                conn.execute(
                    "UPDATE tensorlake_recipes SET state_json = ?1 WHERE name = 'rust-dev'",
                    [state],
                )?;
                Ok(())
            })
            .await
            .unwrap();
    }
    let (spec_before, state_before, created_before) = raw_row(&store, "rust-dev").await;
    assert_eq!(state_before, state, "premise: the build state is planted");
    // The definition changes while both providers retain their owned resources.
    let mut edited = save();
    edited.size.as_mut().unwrap().disk_gb = 77;
    store
        .update_tensorlake_recipe("rust-dev".into(), edited)
        .await
        .unwrap()
        .unwrap_or_else(|_| panic!("update succeeds"));
    let (spec_after, state_after, created_after) = raw_row(&store, "rust-dev").await;
    assert_ne!(spec_after, spec_before, "the spec changed");
    assert!(spec_after.contains("77"));
    assert_eq!(state_after, state, "the build state is untouched");
    assert_eq!(created_after, created_before);

    assert_eq!(
        store
            .update_tensorlake_recipe("missing".into(), save())
            .await
            .unwrap()
            .err(),
        Some(Refusal::Missing)
    );
    assert_eq!(
        store
            .delete_tensorlake_recipe("missing".into())
            .await
            .unwrap(),
        Err(Refusal::Missing)
    );
    assert_eq!(store.tensorlake_recipes().await.unwrap().len(), 1);
    // The planted state records billed resources, so the store keeps the row
    // until they are gone (pinned in `tensorlake/build_tests.rs`).
    assert_eq!(
        store
            .delete_tensorlake_recipe("rust-dev".into())
            .await
            .unwrap(),
        Err(Refusal::Cleanup(vec![
            farhelm_proto::ProviderKind::Tensorlake,
            farhelm_proto::ProviderKind::Podman
        ]))
    );
    store
        .conn()
        .call("clear state", |conn| {
            conn.execute(
                "UPDATE tensorlake_recipes SET state_json = '{}' WHERE name = 'rust-dev'",
                [],
            )?;
            Ok(())
        })
        .await
        .unwrap();
    assert_eq!(
        store
            .delete_tensorlake_recipe("rust-dev".into())
            .await
            .unwrap(),
        Ok(())
    );
    assert!(store.tensorlake_recipes().await.unwrap().is_empty());
}

/// A named choice survives a server change, and replacing that catalog entry
/// changes setup's resolved value without editing any recipe. A used entry is
/// undeletable until the recipe explicitly stops referring to it.
#[farhelm_testtrace::test]
async fn endpoint_references_survive_url_changes_and_track_replacements() {
    let (_dir, store) = store().await;
    let name = "rust-dev";
    let update = |recipe: RecipeSave| {
        let store = store.clone();
        async move {
            store
                .update_tensorlake_recipe(name.into(), recipe)
                .await
                .unwrap()
                .unwrap_or_else(|_| panic!("update succeeds"));
        }
    };
    store
        .create_tensorlake_recipe(
            name.into(),
            with_claude("http://127.0.0.1:8080", Some(ENDPOINT)),
        )
        .await
        .unwrap()
        .unwrap_or_else(|_| panic!("create succeeds"));
    assert_eq!(claude_token(&store, name).await.as_deref(), Some(TOKEN));

    update(with_claude("https://another.example/v1", Some(ENDPOINT))).await;
    let before = raw_row(&store, name).await;
    assert!(!before.0.contains(TOKEN));
    assert!(before.0.contains(ENDPOINT));
    let metadata = store
        .credentials()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.name == ENDPOINT)
        .unwrap();
    assert_eq!(metadata.used_by, vec![name]);
    assert!(matches!(
        store.delete_credential(ENDPOINT.into()).await,
        Err(crate::credentials::Refusal::InUse)
    ));
    store
        .save_credential(
            ENDPOINT.into(),
            farhelm_proto::credentials::SaveCredential {
                secret: Some(OTHER_TOKEN.into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(
        raw_row(&store, name).await,
        before,
        "replacement does not edit the recipe"
    );
    assert_eq!(
        claude_token(&store, name).await.as_deref(),
        Some(OTHER_TOKEN)
    );
    update(with_claude("http://127.0.0.1:8080", None)).await;
    assert_eq!(claude_token(&store, name).await, None);
    store.delete_credential(ENDPOINT.into()).await.unwrap();
}

/// Missing and wrong-kind names cannot enter either a new or an existing
/// recipe. Checking only the picker would let stale or external clients save
/// an unusable definition, while resolving secret bytes is unnecessary here.
#[farhelm_testtrace::test]
async fn missing_and_wrong_kind_references_are_refused_atomically() {
    let (_dir, store) = store().await;
    store
        .create_credential(farhelm_proto::credentials::CreateCredential {
            name: "github-only".into(),
            kind: farhelm_proto::credentials::CredentialKind::GithubToken,
            secret: TOKEN.into(),
        })
        .await
        .unwrap();
    super::tests_support::create(&store, "existing").await;
    let before = raw_row(&store, "existing").await;
    for name in ["missing", "github-only"] {
        let recipe = with_claude("https://proxy.example/v1", Some(name));
        assert!(matches!(
            store
                .create_tensorlake_recipe("new".into(), recipe.clone())
                .await
                .unwrap(),
            Err(Refusal::Invalid(_))
        ));
        assert!(matches!(
            store
                .update_tensorlake_recipe("existing".into(), recipe)
                .await
                .unwrap(),
            Err(Refusal::Invalid(_))
        ));
        assert_eq!(raw_row(&store, "existing").await, before);
    }
    assert_eq!(store.tensorlake_recipes().await.unwrap().len(), 1);
}

/// A GitHub selection is a catalog identity, never a token copy. Admission and
/// deletion use the same transaction as their writes, so stale pickers cannot
/// create dangling references or delete a credential another recipe just used.
#[farhelm_testtrace::test]
async fn github_references_require_the_right_kind_and_guard_deletion() {
    use crate::credentials::Refusal as CredentialRefusal;
    use farhelm_proto::credentials::{CreateCredential, CredentialKind, SaveCredential};
    let (_dir, store) = store().await;
    store
        .create_credential(CreateCredential {
            name: "git-work".into(),
            kind: CredentialKind::GithubToken,
            secret: TOKEN.into(),
        })
        .await
        .unwrap();
    super::tests_support::create(&store, "existing").await;
    let before = raw_row(&store, "existing").await;
    for bad in ["missing", ENDPOINT] {
        let mut recipe = save();
        recipe.github_token_credential = Some(bad.into());
        assert!(matches!(
            store
                .create_tensorlake_recipe("new".into(), recipe.clone())
                .await
                .unwrap(),
            Err(Refusal::Invalid(_))
        ));
        assert!(matches!(
            store
                .update_tensorlake_recipe("existing".into(), recipe)
                .await
                .unwrap(),
            Err(Refusal::Invalid(_))
        ));
        assert_eq!(raw_row(&store, "existing").await, before);
    }
    let mut recipe = save();
    recipe.github_token_credential = Some("git-work".into());
    store
        .update_tensorlake_recipe("existing".into(), recipe)
        .await
        .unwrap()
        .unwrap();
    let selected = raw_row(&store, "existing").await;
    assert!(selected.0.contains("git-work") && !selected.0.contains(TOKEN));
    assert_eq!(
        store
            .credentials()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.name == "git-work")
            .unwrap()
            .used_by,
        vec!["existing"]
    );
    assert!(matches!(
        store.delete_credential("git-work".into()).await,
        Err(CredentialRefusal::InUse)
    ));
    store
        .save_credential(
            "git-work".into(),
            SaveCredential {
                secret: Some(OTHER_TOKEN.into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(
        raw_row(&store, "existing").await,
        selected,
        "value replacement leaves the reference unchanged"
    );
    store
        .update_tensorlake_recipe("existing".into(), save())
        .await
        .unwrap()
        .unwrap();
    store.delete_credential("git-work".into()).await.unwrap();
}

/// Independent SQLite connections race admission against deletion. Exactly
/// one operation can succeed: no committed recipe may reference the deleted
/// identity. Exercise create and update, which historically had different
/// transaction boundaries, without timing sleeps or process-global state.
#[farhelm_testtrace::test]
async fn recipe_reference_admission_and_credential_delete_have_one_winner() {
    for creating in [true, false] {
        let (dir, writer) = store().await;
        if !creating {
            super::tests_support::create(&writer, "racing").await;
        }
        let deleter = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
        assert!(
            writer
                .credentials()
                .await
                .unwrap()
                .iter()
                .any(|row| row.name == ENDPOINT)
        );
        let write = async {
            let recipe = with_claude("https://proxy.example/v1", Some(ENDPOINT));
            if creating {
                writer
                    .create_tensorlake_recipe("racing".into(), recipe)
                    .await
            } else {
                writer
                    .update_tensorlake_recipe("racing".into(), recipe)
                    .await
            }
        };
        let (written, deleted) = tokio::join!(write, deleter.delete_credential(ENDPOINT.into()));
        let written = written.unwrap();
        assert_ne!(
            written.is_ok(),
            deleted.is_ok(),
            "exactly one competing write succeeds"
        );
        let catalog = writer.credentials().await.unwrap();
        if written.is_ok() {
            assert!(matches!(deleted, Err(crate::credentials::Refusal::InUse)));
            assert_eq!(
                catalog
                    .iter()
                    .find(|row| row.name == ENDPOINT)
                    .unwrap()
                    .used_by,
                vec!["racing"]
            );
        } else {
            assert!(matches!(written, Err(Refusal::Invalid(_))));
            assert!(!catalog.iter().any(|row| row.name == ENDPOINT));
            for (_, recipe) in writer.tensorlake_recipes().await.unwrap() {
                assert!(
                    recipe
                        .claude
                        .as_ref()
                        .and_then(|endpoint| endpoint.token_credential.as_deref())
                        != Some(ENDPOINT)
                );
            }
        }
    }
}

/// Upgrade drops embedded tokens instead of inventing catalog identities. All
/// other definition fields and the build's billed-resource record survive;
/// a database version change must not silently lose ownership of a sandbox.
#[farhelm_testtrace::test]
async fn schema_75_drops_embedded_tokens_and_preserves_recipe_and_build_state() {
    let (dir, store) = store().await;
    let catalog_before = store.credentials().await.unwrap();
    let mut spec = serde_json::to_value(save()).unwrap();
    spec["claude"] = serde_json::json!({"base_url":"https://claude.example/v1", "token":"legacy-claude-private-value"});
    spec["codex"] = serde_json::json!({"base_url":"https://codex.example/v1", "token":"legacy-codex-private-value"});
    spec["future_setting"] = serde_json::json!({"keep":true});
    let json = serde_json::to_string(&spec).unwrap();
    let state = "{ \"builder_sandbox_id\": \"sbx456\" }";
    store.conn().call("plant schema75 recipe", move |conn| {
        conn.execute("INSERT INTO tensorlake_recipes (name, spec_json, state_json, created_at, updated_at) VALUES ('legacy', ?1, ?2, 7, 8)", rusqlite::params![json, state])?;
        conn.execute_batch("PRAGMA user_version = 75;")?;
        Ok(())
    }).await.unwrap();
    drop(store);
    let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    let (migrated, build_state, created) = raw_row(&store, "legacy").await;
    assert!(!migrated.contains("legacy-claude-private-value"));
    assert!(!migrated.contains("legacy-codex-private-value"));
    spec["claude"].as_object_mut().unwrap().remove("token");
    spec["codex"].as_object_mut().unwrap().remove("token");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&migrated).unwrap(),
        spec
    );
    assert_eq!(build_state, state);
    assert_eq!(created, 7);
    assert_eq!(store.credentials().await.unwrap(), catalog_before);
    let recipes = store.tensorlake_recipes().await.unwrap();
    assert!(
        recipes[0]
            .1
            .claude
            .as_ref()
            .unwrap()
            .token_credential
            .is_none()
    );
}

/// Upgrade separates the base from packages without rewriting ownership or
/// timestamps. Old package snapshots remain current (with Ubuntu provenance),
/// while old image and snapshot recipes still have nothing built.
#[farhelm_testtrace::test]
async fn schema_78_migrates_all_recipe_sources_without_changing_build_state() {
    let (dir, store) = store().await;
    let sources = [
        (
            "packages",
            serde_json::json!({"kind":"packages", "packages":["git", "ripgrep"]}),
        ),
        (
            "image",
            serde_json::json!({"kind":"image", "image":"team/base"}),
        ),
        (
            "snapshot",
            serde_json::json!({"kind":"snapshot", "snapshot_id":"usersnapshot"}),
        ),
    ];
    let package_state = r#"{ "snapshot": {"id":"built1", "built_at":11, "base_image":"tensorlake/ubuntu-systemd", "disk_gb":20, "packages":["git","ripgrep"], "claude_version":"claude old", "codex_version":"codex old"}, "builder_sandbox_id":"pendingbuilder", "pending_create_at":12, "build_started_at":10, "retired_snapshots":["retired1"], "last_failure":{"step":"packages", "message":"old failure", "at":9} }"#;
    for (name, source) in sources {
        let mut spec = serde_json::to_value(save()).unwrap();
        spec.as_object_mut().unwrap().remove("base");
        spec.as_object_mut().unwrap().remove("packages");
        spec["source"] = source;
        spec["future_setting"] = serde_json::json!({"preserve":true});
        let state = if name == "packages" {
            package_state
        } else {
            "{}"
        };
        store.conn().call("plant old recipe source", move |conn| {
            conn.execute("INSERT INTO tensorlake_recipes (name, spec_json, state_json, created_at, updated_at) VALUES (?1, ?2, ?3, 7, 8)", rusqlite::params![name, spec.to_string(), state])?;
            Ok(())
        }).await.unwrap();
    }
    store
        .conn()
        .call("rewind base migration", |conn| {
            conn.execute_batch("PRAGMA user_version = 77;")?;
            Ok(())
        })
        .await
        .unwrap();
    drop(store);
    let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    for (name, base, packages) in [
        (
            "packages",
            RecipeBase::ManagedUbuntu,
            vec!["git", "ripgrep"],
        ),
        (
            "image",
            RecipeBase::TensorlakeImage {
                image: "team/base".into(),
            },
            vec![],
        ),
        (
            "snapshot",
            RecipeBase::TensorlakeSnapshot {
                snapshot_id: "usersnapshot".into(),
            },
            vec![],
        ),
    ] {
        let (json, state_json, created) = raw_row(&store, name).await;
        let spec: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(spec.get("source").is_none());
        assert_eq!(spec["future_setting"], serde_json::json!({"preserve":true}));
        assert_eq!(created, 7);
        assert_eq!(
            state_json,
            if name == "packages" {
                package_state
            } else {
                "{}"
            }
        );
        let (recipe, state) = store.tensorlake_recipe_row(name).await.unwrap().unwrap();
        assert_eq!(recipe.base, base);
        assert_eq!(recipe.packages, packages);
        if name == "packages" {
            let snapshot = state.snapshot.unwrap();
            assert_eq!(snapshot.id, "built1");
            assert_eq!(snapshot.base, RecipeBase::ManagedUbuntu);
            assert_eq!(snapshot.packages, vec!["git", "ripgrep"]);
            assert_eq!(snapshot.claude_version.as_deref(), Some("claude old"));
            assert_eq!(snapshot.codex_version.as_deref(), Some("codex old"));
        } else {
            assert!(state.snapshot.is_none());
        }
    }
}

/// Skipping an unreadable row would leave its name taken and invisible.
/// The desktop listing names the row and shows why it failed to decode.
/// A caller printing the error chain (including the agent relay) only
/// gets the row name and the part that failed.
#[farhelm_testtrace::test]
async fn an_unreadable_row_fails_the_listing_with_its_decode_diagnostic() {
    let harness = helm().await;
    let planted = r#"{"size":"wrong-size"}"#;
    harness
        .store
        .conn()
        .call("plant row", move |conn| {
            conn.execute(
                "INSERT INTO tensorlake_recipes (name, spec_json, created_at, updated_at)
                 VALUES ('broken', ?1, 0, 0)",
                [planted],
            )?;
            Ok(())
        })
        .await
        .unwrap();
    let error = format!(
        "{:#}",
        harness
            .store
            .tensorlake_recipe_rows()
            .await
            .err()
            .expect("refused")
    );
    assert!(error.contains("broken"), "{error}");
    assert!(!error.contains("wrong-size"), "{error}");
    let (status, text) = call(&harness, "GET", "/api/tensorlake/recipes", None).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        text.contains("broken") && text.contains("wrong-size") && text.contains("line 1 column"),
        "{text}"
    );

    // The same listing reads a second JSON column. Falling back to
    // empty state here could hide a billed resource from cleanup.
    let valid = serde_json::to_string(&save()).unwrap();
    harness
        .store
        .conn()
        .call("break only recipe state", move |conn| {
            let updated = conn.execute(
                "UPDATE tensorlake_recipes SET spec_json = ?1, state_json = ?2 WHERE name = 'broken'",
                [valid.as_str(), r#"{"build_started_at":"wrong-time"}"#],
            )?;
            assert_eq!(updated, 1);
            Ok(())
        })
        .await
        .unwrap();
    let (status, text) = call(&harness, "GET", "/api/tensorlake/recipes", None).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        text.contains("broken") && text.contains("build state") && text.contains("wrong-time"),
        "{text}"
    );
}

/// One poisoned recipe must not stop schema upgrade or erase its billed state.
/// Healthy rows still migrate and the shared storage error names the bad
/// row without quoting its bytes to callers outside the desktop listing.
#[farhelm_testtrace::test]
async fn schema_78_preserves_malformed_recipe_json_for_safe_listing_refusal() {
    let (dir, store) = store().await;
    let poisoned = format!("{{{TOKEN}: not JSON");
    let original = poisoned.clone();
    let state = r#"{ "builder_sandbox_id":"stillowned" }"#;
    let mut healthy = serde_json::to_value(save()).unwrap();
    healthy.as_object_mut().unwrap().remove("base");
    healthy.as_object_mut().unwrap().remove("packages");
    healthy["source"] = serde_json::json!({"kind":"image", "image":"team/base"});
    store.conn().call("plant schema77 poison and healthy recipe", move |conn| {
        conn.execute("INSERT INTO tensorlake_recipes (name, spec_json, state_json, created_at, updated_at) VALUES ('broken', ?1, ?2, 7, 8)", rusqlite::params![poisoned, state])?;
        conn.execute("INSERT INTO tensorlake_recipes (name, spec_json, state_json, created_at, updated_at) VALUES ('healthy', ?1, '{}', 9, 10)", [healthy.to_string()])?;
        conn.execute_batch("PRAGMA user_version = 77;")?;
        Ok(())
    }).await.unwrap();
    assert!(
        serde_json::from_str::<serde_json::Value>(&original).is_err(),
        "premise: the planted row is malformed JSON"
    );
    drop(store);
    let store = HelmStore::open(&dir.path().join("helm.db"))
        .await
        .expect("poisoned row does not abort upgrade");
    assert_eq!(raw_row(&store, "broken").await, (original, state.into(), 7));
    let (healthy, _) = store
        .tensorlake_recipe_row("healthy")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        healthy.base,
        RecipeBase::TensorlakeImage {
            image: "team/base".into()
        }
    );
    assert!(healthy.packages.is_empty());
    let error = format!(
        "{:#}",
        store
            .tensorlake_recipes()
            .await
            .err()
            .expect("listing refuses poison")
    );
    assert!(error.contains("broken"), "{error}");
    assert!(!error.contains(TOKEN), "{error}");
}

// ---------------------------------------------------------------------------
// Routes
// ---------------------------------------------------------------------------

/// A helm with offline host actors; recipes need nothing else.
async fn helm() -> Harness {
    let harness = FleetBuilder::new().await.start().await;
    seed_credentials(&harness.store).await;
    harness
}

/// One request through the real protected router.
async fn call(
    harness: &Harness,
    method: &str,
    path: &str,
    body: Option<String>,
) -> (StatusCode, String) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, Body::from))
        .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

/// The JSON body of a create.
fn create_body(name: &str, recipe: RecipeSave) -> String {
    serde_json::to_string(&CreateRecipe {
        name: name.into(),
        recipe,
    })
    .unwrap()
}

/// Delete must check for users after the registration already in progress
/// commits. The final DELETE transaction also checks for users, but by then
/// cleanup could have removed the new host's snapshots.
///
/// Spec: the refusal is a 409 carrying the recipe-in-use marker, and its body
/// lists the host whose registration was still running when Delete arrived.
#[farhelm_testtrace::test]
async fn recipe_delete_waits_for_registration_before_checking_for_users() {
    let harness = helm().await;
    let name = "race";
    tests_support::create(&harness.store, name).await;
    let registration = harness.state.provisioning.exclude_registration().await;
    assert_eq!(
        harness
            .store
            .recipe_delete_refusal(name.into())
            .await
            .unwrap(),
        None
    );
    let mut delete = std::pin::pin!(delete_recipe_owned(
        Arc::clone(&harness.state),
        name.into(),
        RecipeDeleteQuery {
            forget_missing_captures: false
        },
        Vec::new(),
    ));
    assert!(futures_util::poll!(delete.as_mut()).is_pending());
    let host = crate::environment::ProviderHandle::register_session(
        &harness.store,
        "farhelm-sess-test-race".into(),
        name.into(),
        farhelm_proto::Place::TensorlakeAccount,
        save().size,
        None,
    )
    .await
    .unwrap();
    drop(registration);

    // Tokio mutexes are FIFO. Before polling Delete again, prove its
    // first wait was on registration. A pending database read alone
    // would have left this next caller free to take the lock.
    let mut next = std::pin::pin!(harness.state.provisioning.exclude_registration());
    assert!(futures_util::poll!(next.as_mut()).is_pending());
    let response = delete.await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(
        in_use(response).await,
        RecipeInUse {
            hosts: vec![RecipeHost {
                id: host,
                name: "farhelm-sess-test-race".into(),
            }]
        }
    );
    assert!(
        harness
            .store
            .tensorlake_recipe_row(name)
            .await
            .unwrap()
            .is_some()
    );
}

/// Spec: a recipe Delete that is still in its early checks when a
/// configuration import commits is refused with 409 in the import's words. The
/// recipe now under that name stays, with the snapshot it records, and no
/// cleanup starts. A Delete overlapped only by a refused import goes ahead.
///
/// Why: the import may have put another installation's recipe under the name,
/// which is not the one the user asked to delete. The Delete looks normal from
/// there on, because the import has reopened admission by the time it arrives.
#[farhelm_testtrace::test]
async fn an_import_committed_while_a_delete_is_checked_refuses_the_delete() {
    use crate::environment::build::{CONFIG_IMPORT_OVERLAP, with_import_during};
    let harness = helm().await;
    let builds = harness.state.recipe_builds();
    for name in ["kept", "gone"] {
        tests_support::create(&harness.store, name).await;
    }
    // Something for a cleanup to work on: one that started would answer for
    // this snapshot instead of the import.
    harness
        .store
        .update_tensorlake_recipe_state("kept", |_, state| {
            state.snapshot = Some(crate::tensorlake::build::BuiltSnapshot {
                id: "kept-snapshot".into(),
                ..Default::default()
            });
        })
        .await
        .unwrap()
        .unwrap();
    let delete = |name: &str| {
        delete_recipe_owned(
            Arc::clone(&harness.state),
            name.into(),
            RecipeDeleteQuery {
                forget_missing_captures: false,
            },
            Vec::new(),
        )
    };

    let refused = with_import_during(builds, true, delete("kept")).await;
    assert_eq!(refused.status(), StatusCode::CONFLICT);
    let body = axum::body::to_bytes(refused.into_body(), 4096)
        .await
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&body), CONFIG_IMPORT_OVERLAP);
    let (_, state) = harness
        .store
        .tensorlake_recipe_row("kept")
        .await
        .unwrap()
        .expect("the recipe stays");
    assert_eq!(state.snapshot.unwrap().id, "kept-snapshot");

    let deleted = with_import_during(builds, false, delete("gone")).await;
    assert_eq!(deleted.status(), StatusCode::OK);
    assert!(
        harness
            .store
            .tensorlake_recipe_row("gone")
            .await
            .unwrap()
            .is_none()
    );
}

/// Spec: a label can be set, repeated on another recipe, changed and cleared
/// (blank, or left out of the save) through the ordinary routes, trimmed on
/// the way in. A save that changes only the label leaves the build state and
/// the rest of the definition as they were, and a label that is not one short
/// line is refused with 400.
///
/// Why: the name is what hosts, templates and builds refer to, so changing
/// how a recipe is described must never look like a change to the recipe.
/// Rows stored before labels existed have no such field and must still load.
#[farhelm_testtrace::test]
async fn labels_change_nothing_but_themselves() {
    let harness = helm().await;
    for name in ["web", "api"] {
        tests_support::create(&harness.store, name).await;
    }
    let state = r#"{"snapshot":{"id":"snap123"},"builder_sandbox_id":"sbx456"}"#;
    harness
        .store
        .conn()
        .call("plant state", move |conn| {
            conn.execute("UPDATE tensorlake_recipes SET state_json = ?1", [state])?;
            Ok(())
        })
        .await
        .unwrap();
    let before = raw_row(&harness.store, "web").await;
    assert!(
        !before.0.contains("label"),
        "premise: an unlabeled row has no label field, as rows stored before labels had none"
    );
    let put = async |name: &str, label: Option<&str>| {
        let mut edit = save();
        edit.label = label.map(str::to_owned);
        let (status, body) = call(
            &harness,
            "PUT",
            &format!("/api/tensorlake/recipes/{name}"),
            Some(serde_json::to_string(&edit).unwrap()),
        )
        .await;
        (status, body)
    };
    for (name, label, stored) in [
        ("web", Some("  Shared tools "), Some("Shared tools")),
        ("api", Some("Shared tools"), Some("Shared tools")),
        ("web", Some("Web only"), Some("Web only")),
        ("web", Some("  "), None),
        ("web", Some("Back"), Some("Back")),
        ("web", None, None),
    ] {
        let (status, body) = put(name, label).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let view: RecipeView = serde_json::from_str(&body).unwrap();
        assert_eq!((view.name.as_str(), view.label.as_deref()), (name, stored));
        assert_eq!(raw_row(&harness.store, name).await.1, state);
    }
    assert_eq!(
        raw_row(&harness.store, "web").await,
        before,
        "clearing the label restores the row as it was"
    );
    let (_, body) = call(&harness, "GET", "/api/tensorlake/recipes", None).await;
    let listed: RecipesView = serde_json::from_str(&body).unwrap();
    assert_eq!(
        listed
            .recipes
            .iter()
            .map(|recipe| (recipe.name.as_str(), recipe.label.as_deref()))
            .collect::<Vec<_>>(),
        [("api", Some("Shared tools")), ("web", None)]
    );
    let (status, body) = put("web", Some("two\nlines")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(raw_row(&harness.store, "web").await, before);
}

/// Spec: POST creates (200 with the view) and refuses an existing name with
/// 409; PUT updates (200) and answers 404 for a missing name without creating
/// it; DELETE answers `{}` and then 404; GET lists by name.
///
/// Why: these are the editor's contract. "New recipe" relies on the 409 to
/// never overwrite, and Save on an existing recipe relies on the 404 to never
/// resurrect one deleted meanwhile.
#[farhelm_testtrace::test]
async fn routes_create_update_and_delete_with_distinct_refusals() {
    let harness = helm().await;
    let (status, body) = call(
        &harness,
        "POST",
        "/api/tensorlake/recipes",
        Some(create_body("rust-dev", save())),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let view: RecipeView = serde_json::from_str(&body).unwrap();
    assert_eq!(view.name, "rust-dev");
    assert_eq!(view.base, RecipeBase::ManagedUbuntu);
    assert_eq!(view.packages, vec!["git", "ripgrep"]);

    let (status, body) = call(
        &harness,
        "POST",
        "/api/tensorlake/recipes",
        Some(create_body("rust-dev", save())),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, "a recipe named rust-dev already exists");

    let mut edited = save();
    edited.size.as_mut().unwrap().disk_gb = 50;
    let edited = serde_json::to_string(&edited).unwrap();
    let (status, body) = call(
        &harness,
        "PUT",
        "/api/tensorlake/recipes/rust-dev",
        Some(edited.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        serde_json::from_str::<RecipeView>(&body)
            .unwrap()
            .size
            .unwrap()
            .disk_gb,
        50
    );

    let (status, body) = call(
        &harness,
        "PUT",
        "/api/tensorlake/recipes/py-data",
        Some(edited),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, "no recipe has that name");

    let (status, body) = call(&harness, "GET", "/api/tensorlake/recipes", None).await;
    assert_eq!(status, StatusCode::OK);
    let listed: RecipesView = serde_json::from_str(&body).unwrap();
    assert_eq!(
        listed
            .recipes
            .iter()
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>(),
        ["rust-dev"],
        "the refused PUT created nothing"
    );

    let (status, body) = call(&harness, "DELETE", "/api/tensorlake/recipes/rust-dev", None).await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "{}"));
    // A missing row must be refused locally, even while the import
    // barrier would turn any attempt at deletion admission into a 409.
    let _import = harness.state.recipe_builds().admit_config_import().unwrap();
    let (status, _) = call(&harness, "DELETE", "/api/tensorlake/recipes/rust-dev", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// A recipe selects a token by name. No reply may resolve it to its saved
/// value. Even the diagnostic for a legacy embedded token must reject the
/// field before reading its value.
#[farhelm_testtrace::test]
async fn tokens_never_appear_in_replies() {
    let harness = helm().await;
    let recipe = with_claude("http://127.0.0.1:8080", Some(ENDPOINT));
    let (status, body) = call(
        &harness,
        "POST",
        "/api/tensorlake/recipes",
        Some(create_body("rust-dev", recipe)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.contains(TOKEN), "{body}");
    let view: RecipeView = serde_json::from_str(&body).unwrap();
    assert_eq!(
        view.claude,
        Some(EndpointView {
            base_url: "http://127.0.0.1:8080".into(),
            token_credential: Some(ENDPOINT.into())
        })
    );
    assert_eq!(view.codex, None);

    let (_, body) = call(&harness, "GET", "/api/tensorlake/recipes", None).await;
    assert!(!body.contains(TOKEN), "{body}");
    assert!(body.contains(ENDPOINT), "{body}");

    // An unrelated edit carries the same name and never a secret value.
    let mut edited = with_claude("http://127.0.0.1:8080", Some(ENDPOINT));
    edited.size.as_mut().unwrap().cpus = 4;
    let (status, body) = call(
        &harness,
        "PUT",
        "/api/tensorlake/recipes/rust-dev",
        Some(serde_json::to_string(&edited).unwrap()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.contains(TOKEN));
    assert!(body.contains(ENDPOINT), "{body}");
    assert_eq!(
        claude_token(&harness.store, "rust-dev").await.as_deref(),
        Some(TOKEN),
        "premise: setup can resolve the saved value, while API replies cannot"
    );

    // An invalid credential name and an obsolete embedded token.
    let bad = with_claude(
        "http://127.0.0.1:8080",
        Some(&format!("{OTHER_TOKEN} with space")),
    );
    let (status, body) = call(
        &harness,
        "PUT",
        "/api/tensorlake/recipes/rust-dev",
        Some(serde_json::to_string(&bad).unwrap()),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(!body.contains(OTHER_TOKEN), "{body}");
    let mut legacy = serde_json::to_value(CreateRecipe {
        name: "legacy".into(),
        recipe: with_claude("http://127.0.0.1:8080", None),
    })
    .unwrap();
    legacy["recipe"]["claude"]["token"] = serde_json::json!(OTHER_TOKEN);
    let (status, body) = call(
        &harness,
        "POST",
        "/api/tensorlake/recipes",
        Some(legacy.to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        body.contains("unknown field `token`") && !body.contains(OTHER_TOKEN),
        "{body}"
    );
}

/// Both recipe writers reject a malformed definition before checking its
/// name against the catalog. The editor needs the decoder's explanation
/// so the user can find the offending field.
#[farhelm_testtrace::test]
async fn recipe_writes_report_the_json_error() {
    let harness = helm().await;
    for (method, path, malformed) in [
        (
            "POST",
            "/api/tensorlake/recipes",
            r#"{"name":"x","recipe":{"size":"wrong-size"}}"#,
        ),
        (
            "PUT",
            "/api/tensorlake/recipes/x",
            r#"{"size":"wrong-size"}"#,
        ),
    ] {
        let (status, body) = call(&harness, method, path, Some(malformed.into())).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(
            body.contains("wrong-size") && body.contains("line 1 column"),
            "{body}"
        );
    }
}

/// The hosts an in-use refusal lists, after checking the marker that tells a
/// client the body is that list and not prose.
async fn in_use(response: Response) -> RecipeInUse {
    assert_eq!(
        response
            .headers()
            .get(farhelm_proto::http::RECIPE_IN_USE_HEADER)
            .map(|value| value.as_bytes()),
        Some(farhelm_proto::http::RECIPE_IN_USE.as_bytes())
    );
    let body = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    serde_json::from_slice(&body).unwrap()
}

/// A builder sweep can claim a retired layer. While the owner still
/// records it, both save transactions must say which recipe owns it
/// (R-REK0H), even though the deletion alone would also refuse the save.
#[farhelm_testtrace::test]
async fn a_claimed_retired_snapshot_still_names_its_owner() {
    let (_dir, store) = store().await;
    tests_support::create(&store, "owner").await;
    tests_support::create(&store, "other").await;
    store
        .update_tensorlake_recipe_state("owner", |_, state| {
            state.retired_snapshots.push("retired".into());
        })
        .await
        .unwrap()
        .unwrap();
    let claims = SnapshotDeletionClaims::default();
    let SnapshotClaim::Claimed(guard) = store
        .claim_tensorlake_snapshot_for_delete(
            &claims,
            "retired",
            SnapshotProtection::BasesAndCurrent,
        )
        .await
        .unwrap()
    else {
        panic!("a retired layer must be eligible for cleanup");
    };
    assert!(claims.refusal("retired").is_some());
    let recipe = RecipeSave {
        base: RecipeBase::TensorlakeSnapshot {
            snapshot_id: "retired".into(),
        },
        ..save()
    };
    for result in [
        store
            .create_tensorlake_recipe_with_claims("new".into(), recipe.clone(), &claims)
            .await,
        store
            .update_tensorlake_recipe_with_claims("other".into(), recipe, &claims)
            .await,
    ] {
        let Err(Refusal::Invalid(reason)) = result.unwrap() else {
            panic!("expected the ownership refusal");
        };
        assert!(reason.contains("recipe owner"), "{reason}");
    }
    guard.settle(&Ok(()));
}

/// Spec: each refusal maps to its status. A delete refused because hosts use
/// the recipe answers 409 with the recipe-in-use marker and every host in the
/// body, 200 of them included; no other refusal carries the marker.
///
/// Why: the user has to delete each host first, so a list cut short would
/// send them back for another refusal. The desktop app reads the body as that
/// list only because of the marker (R-S8BCN).
#[farhelm_testtrace::test]
async fn refusals_map_to_statuses() {
    for (refusal, status) in [
        (Refusal::Exists, StatusCode::CONFLICT),
        (Refusal::Missing, StatusCode::NOT_FOUND),
        (Refusal::Invalid("x".into()), StatusCode::BAD_REQUEST),
        (Refusal::SnapshotDeleting("x"), StatusCode::CONFLICT),
        (Refusal::Cleanup(Vec::new()), StatusCode::CONFLICT),
    ] {
        let response = refusal_response("rust-dev", refusal);
        assert_eq!(response.status(), status);
        assert!(
            !response
                .headers()
                .contains_key(farhelm_proto::http::RECIPE_IN_USE_HEADER)
        );
    }
    let hosts: Vec<_> = (1..=200)
        .map(|id| RecipeHost {
            id,
            name: format!("sandbox-{id}"),
        })
        .collect();
    let response = refusal_response("rust-dev", Refusal::InUse(hosts.clone()));
    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(in_use(response).await, RecipeInUse { hosts });
}
