//! Contract tests use private marker values and the real protected router.
//! Catalog replies are checked recursively by shape as well as by marker:
//! a new response field must not accidentally turn a write-only value readable.

use super::*;
use crate::rest_harness::{FleetBuilder, Harness};
use axum::{body::Body, http::Request};
use tower::ServiceExt as _;

const FIRST: &str = "private-credential-marker-first";
const SECOND: &str = "private-credential-marker-second";

/// Keep the database directory alive for the whole store contract test.
async fn store() -> (tempfile::TempDir, HelmStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    (dir, store)
}

/// One globally named identity; callers vary only its consumer and value.
fn create(kind: CredentialKind, secret: &str) -> CreateCredential {
    CreateCredential {
        name: "work".into(),
        kind,
        secret: secret.into(),
    }
}

/// Observe persistence privately without adding any product secret-read API.
async fn raw_secret(store: &HelmStore) -> String {
    store
        .conn()
        .call("test credential contents", |conn| {
            Ok(conn.query_row(
                "SELECT secret FROM credentials WHERE name = 'work'",
                [],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap()
}

/// Creation identity stays private; metadata and recipes continue naming the
/// credential while delivery can distinguish a later reuse of the same name.
async fn incarnation(store: &HelmStore) -> String {
    store
        .conn()
        .call("test credential incarnation", |conn| {
            Ok(conn.query_row(
                "SELECT incarnation FROM credentials WHERE name = 'work'",
                [],
                |row| row.get(0),
            )?)
        })
        .await
        .unwrap()
}

/// A recreated name can have revision1 again, but must never masquerade as
/// the earlier credential a host remembers. Replacement keeps its incarnation.
#[farhelm_testtrace::test]
async fn recreation_changes_private_incarnation_while_replacement_keeps_it() {
    let (_dir, store) = store().await;
    store
        .create_credential(create(CredentialKind::GithubToken, FIRST))
        .await
        .unwrap();
    let first = incarnation(&store).await;
    uuid::Uuid::parse_str(&first).unwrap();
    store
        .save_credential(
            "work".into(),
            SaveCredential {
                secret: Some(SECOND.into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(incarnation(&store).await, first);
    store.delete_credential("work".into()).await.unwrap();
    let recreated = store
        .create_credential(create(CredentialKind::GithubToken, SECOND))
        .await
        .unwrap();
    assert_eq!(recreated.revision, 1);
    let second = incarnation(&store).await;
    uuid::Uuid::parse_str(&second).unwrap();
    assert_ne!(first, second);
    let public = serde_json::to_string(&store.credentials().await.unwrap()).unwrap();
    assert!(!public.contains(&first) && !public.contains(&second));
}

/// Fixed identities survive replacement and blank saves; concurrent creates
/// cannot overwrite one another, and missing saves cannot resurrect deletions.
/// Revisions distinguish replacements within the same timestamp second.
#[farhelm_testtrace::test]
async fn replacement_keeps_identity_and_blank_keeps_revision() {
    let (_dir, store) = store().await;
    let row = store
        .create_credential(create(CredentialKind::GithubToken, FIRST))
        .await
        .unwrap();
    assert_eq!(row.revision, 1);
    assert!(matches!(
        store
            .create_credential(create(CredentialKind::EndpointToken, SECOND))
            .await,
        Err(Refusal::Exists)
    ));
    assert_eq!(raw_secret(&store).await, FIRST);
    for secret in [None, Some(" \n ".into())] {
        assert_eq!(
            store
                .save_credential("work".into(), SaveCredential { secret })
                .await
                .unwrap(),
            row
        );
    }
    let changed = store
        .save_credential(
            "work".into(),
            SaveCredential {
                secret: Some(format!(" {SECOND} ")),
            },
        )
        .await
        .unwrap();
    assert_eq!(changed.revision, 2);
    assert_eq!(changed.created_at, row.created_at);
    assert_eq!(changed.kind, CredentialKind::GithubToken);
    assert_eq!(raw_secret(&store).await, SECOND);
    assert!(
        store
            .save_credential(
                "work".into(),
                SaveCredential {
                    secret: Some("bad\0value".into())
                }
            )
            .await
            .is_err()
    );
    assert_eq!(store.credentials().await.unwrap(), vec![changed]);
    store.delete_credential("work".into()).await.unwrap();
    assert!(matches!(
        store
            .save_credential("work".into(), SaveCredential::default())
            .await,
        Err(Refusal::Missing)
    ));
    assert!(matches!(
        store.delete_credential("work".into()).await,
        Err(Refusal::Missing)
    ));
}

/// Every writer must acknowledge its own committed revision. A second metadata
/// read after releasing the write transaction could instead acknowledge a later
/// writer's value, defeating host-delivery revision comparisons.
#[farhelm_testtrace::test]
async fn concurrent_replacements_acknowledge_distinct_revisions() {
    let (_dir, store) = store().await;
    store
        .create_credential(create(CredentialKind::GithubToken, FIRST))
        .await
        .unwrap();
    let saves = (0..16).map(|index| {
        store.save_credential(
            "work".into(),
            SaveCredential {
                secret: Some(format!("fictional-parallel-token-{index}")),
            },
        )
    });
    let replies = futures_util::future::join_all(saves).await;
    let revisions: std::collections::BTreeSet<_> = replies
        .into_iter()
        .map(|reply| reply.unwrap().revision)
        .collect();
    assert_eq!(revisions, (2..=17).collect());
    assert_eq!(store.credentials().await.unwrap()[0].revision, 17);
}

/// Specified: a replacement that is not 1 to 4096 visible ASCII bytes is
/// refused as invalid, and a replacement after the revision reached the signed
/// integer maximum is refused as a storage failure; neither changes the saved
/// value.
///
/// Why: every catalog value is now a token, and a refused replacement that
/// still overwrote the value (or wrapped the revision) would leave hosts
/// comparing revisions against a value they never received.
#[farhelm_testtrace::test]
async fn token_bounds_and_revision_overflow_leave_the_value_unchanged() {
    let (_dir, store) = store().await;
    store
        .create_credential(create(CredentialKind::EndpointToken, FIRST))
        .await
        .unwrap();
    assert_eq!(raw_secret(&store).await, FIRST);
    for bad in [
        format!("{SECOND} with spaces"),
        format!("{SECOND}\u{7f}"),
        "x".repeat(4097),
    ] {
        assert!(matches!(
            store
                .save_credential("work".into(), SaveCredential { secret: Some(bad) })
                .await,
            Err(Refusal::Invalid(_))
        ));
        assert_eq!(raw_secret(&store).await, FIRST);
    }
    store
        .conn()
        .call("exhaust revision", |conn| {
            conn.execute("UPDATE credentials SET revision = ?1", [i64::MAX])?;
            Ok(())
        })
        .await
        .unwrap();
    assert!(matches!(
        store
            .save_credential(
                "work".into(),
                SaveCredential {
                    secret: Some(SECOND.into())
                }
            )
            .await,
        Err(Refusal::Storage)
    ));
    assert_eq!(raw_secret(&store).await, FIRST);
}

/// Why it matters: R-KYHFQ promises that a stored host choice that does not
/// decode shows as nothing selected. The reference query reads every host's
/// choices with `json_extract`, which raises on malformed JSON, so one
/// hand-edited row used to fail the whole catalog listing and every credential
/// deletion, on every host, until someone found and fixed the row.
///
/// Specified: with one ordinary SSH host whose `credentials_json` is malformed
/// (planted with CHECK enforcement off, as a hand edit would be) and another
/// that selects GitHub token `work`, the catalog lists `work` as used by the
/// valid host alone, an unused credential can still be deleted, and `work`
/// is still refused as in use.
#[farhelm_testtrace::test]
async fn a_malformed_host_choice_names_nothing_and_blocks_no_catalog_operation() {
    let (_dir, store) = store().await;
    store
        .create_credential(create(CredentialKind::GithubToken, FIRST))
        .await
        .unwrap();
    store
        .create_credential(CreateCredential {
            name: "spare".into(),
            kind: CredentialKind::GithubToken,
            secret: SECOND.into(),
        })
        .await
        .unwrap();
    let valid = store
        .add_ssh_host("valid@hosts.example", None, None)
        .await
        .unwrap();
    let malformed = store
        .add_ssh_host("malformed@hosts.example", None, None)
        .await
        .unwrap();
    assert!(
        store
            .save_host_credentials(
                valid,
                StoredHostCredentials {
                    github_token_credential: Some("work".into()),
                    ..Default::default()
                },
                None,
            )
            .await
            .unwrap()
    );
    let planted = store
        .conn()
        .call("plant malformed host choices", move |conn| {
            // The CHECK refuses malformed JSON; turned off only for this
            // write, so later writes in the test are checked again.
            conn.pragma_update(None, "ignore_check_constraints", true)?;
            let written = conn.execute(
                "UPDATE hosts SET credentials_json = '{\"github_token_credential\": \"work\"' \
                 WHERE id = ?1",
                [malformed],
            );
            conn.pragma_update(None, "ignore_check_constraints", false)?;
            Ok((
                written?,
                conn.query_row(
                    "SELECT json_valid(credentials_json) FROM hosts WHERE id = ?1",
                    [malformed],
                    |row| row.get::<_, bool>(0),
                )?,
            ))
        })
        .await
        .unwrap();
    assert_eq!(planted, (1, false), "premise: the planted row is malformed");

    let listed = store.credentials().await.unwrap();
    let work = listed.iter().find(|row| row.name == "work").unwrap();
    assert_eq!(work.used_by_hosts, ["valid@hosts.example"]);
    assert!(
        listed
            .iter()
            .find(|row| row.name == "spare")
            .unwrap()
            .used_by_hosts
            .is_empty()
    );
    assert!(matches!(
        store.delete_credential("spare".into()).await,
        Ok(())
    ));
    assert!(matches!(
        store.delete_credential("work".into()).await,
        Err(Refusal::InUse)
    ));
}

/// Upgrade a real schema-74-shaped database, then reopen the new catalog. This
/// also pins idempotence for the version-rewind migration fixtures elsewhere.
#[farhelm_testtrace::test]
async fn schema_74_upgrade_creates_a_durable_catalog() {
    let (dir, store) = store().await;
    store
        .conn()
        .call("rewind credential schema", |conn| {
            conn.execute_batch("DROP TABLE credentials; PRAGMA user_version = 74;")?;
            Ok(())
        })
        .await
        .unwrap();
    drop(store);
    let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    assert!(store.credentials().await.unwrap().is_empty());
    store
        .create_credential(create(CredentialKind::EndpointToken, FIRST))
        .await
        .unwrap();
    drop(store);
    let reopened = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    assert_eq!(reopened.credentials().await.unwrap()[0].revision, 1);
    assert_eq!(raw_secret(&reopened).await, FIRST);
}

/// Every credential column, for byte-level comparison across an upgrade.
type CatalogRow = (String, String, String, i64, i64, i64, String);

/// Every recipe column the schema 107 step could reach, keyed by name.
type RecipeRow = (String, String, String, i64, i64);

/// The raw catalog, recipe and host delivery columns, read without any
/// product decoding so an upgrade test sees exactly what is stored.
async fn raw_upgrade_state(
    store: &HelmStore,
) -> (Vec<CatalogRow>, Vec<RecipeRow>, Vec<(i64, Option<String>)>) {
    store
        .conn()
        .call("test raw upgrade state", |conn| {
            let catalog = conn
                .prepare(
                    "SELECT name, kind, secret, created_at, updated_at, revision, incarnation
                     FROM credentials ORDER BY name",
                )?
                .query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                    ))
                })?
                .collect::<Result<_, _>>()?;
            let recipes = conn
                .prepare(
                    "SELECT name, spec_json, state_json, created_at, updated_at
                     FROM tensorlake_recipes ORDER BY name",
                )?
                .query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                })?
                .collect::<Result<_, _>>()?;
            let hosts = conn
                .prepare("SELECT id, tensorlake_credential_delivery FROM hosts ORDER BY id")?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<_, _>>()?;
            Ok((catalog, recipes, hosts))
        })
        .await
        .unwrap()
}

/// Why it matters: the upgrade is the one place Farhelm forgets subscription
/// logins it already stored, and it must forget exactly those: a migration
/// that touched a GitHub token, an endpoint, a tunnel or a recipe's billed
/// build state would break working hosts, and one that kept a Subscription
/// stamp would leave a delivery record that no longer decodes.
/// Specified: opening a database at schema 106 deletes the `claude_login`
/// and `codex_login` catalog rows and keeps every other row byte for byte;
/// strips `claude_login_credential` and `codex_login_credential` from recipe
/// definitions (null-valued ones included, which is how a schema 106 helm
/// saved every recipe without a login), keeping their other fields, and
/// leaves recipes without them, malformed definitions and every `state_json`
/// byte for byte. In delivery records schema 107 drops `codex_auth` (even
/// when null), turns launch Subscription stamps into null and legacy
/// Subscription stamps into `"Absent"`. Schema 109 also invalidates Cleared
/// and Endpoint Claude launch stamps on recipe hosts, since either could
/// predate an unrecorded subscription delivery, and schema 115 forgets every
/// known GitHub stamp there (R-FZTH7). Unrelated fields survive,
/// and records needing no change, null and malformed records stay byte for
/// byte. Replaying the steps through a version-only rewind changes nothing.
#[farhelm_testtrace::test]
async fn schema_107_drops_subscription_logins_and_preserves_everything_else() {
    let (dir, store) = store().await;
    for (name, kind, secret) in [
        ("api-work", CredentialKind::EndpointToken, FIRST),
        ("git-work", CredentialKind::GithubToken, SECOND),
    ] {
        store
            .create_credential(CreateCredential {
                name: name.into(),
                kind,
                secret: secret.into(),
            })
            .await
            .unwrap();
    }

    // Recipe definitions as a schema 106 helm stored them: the shared recipe
    // fields every test recipe carries, the fields the upgrade must keep, and
    // each recipe's own agent choices.
    let with = |choices: serde_json::Value| {
        let mut spec =
            serde_json::to_value(crate::environment::recipes::tests_support::save()).unwrap();
        let fields = spec.as_object_mut().unwrap();
        fields.extend(
            serde_json::json!({
                "github_token_credential": "git-work",
                "tunnels": [{"sandbox_port": 8080, "host": "db.internal", "port": 5432}],
                "future_setting": {"keep": true},
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        fields.extend(choices.as_object().unwrap().clone());
        spec
    };
    let claude_subscribed = with(serde_json::json!({
        "claude": null,
        "codex": {"base_url": "https://codex.example/v1", "token_credential": "api-work"},
        "claude_login_credential": "claude-work",
        "codex_login_credential": null,
    }));
    let codex_subscribed = with(serde_json::json!({
        "claude": {"base_url": "https://claude.example/v1", "token_credential": "api-work"},
        "codex": null,
        "claude_login_credential": null,
        "codex_login_credential": "codex-work",
    }));
    // The most common real row: an endpoint-only recipe that a schema 106
    // helm saved with both login selections present but null.
    let endpoint_only = with(serde_json::json!({
        "claude": {"base_url": "https://claude.example/v1", "token_credential": "api-work"},
        "codex": null,
        "claude_login_credential": null,
        "codex_login_credential": null,
    }));
    let plain = format!(
        "{}\n",
        serde_json::to_string_pretty(&with(serde_json::json!({}))).unwrap()
    );
    let broken = "{\"claude_login_credential\": not JSON".to_string();
    let state =
        r#"{ "builder_sandbox_id": "stillowned", "claude_login_credential": "kept-in-state" }"#;
    let specs = [
        ("claude-subscribed", claude_subscribed.to_string()),
        ("codex-subscribed", codex_subscribed.to_string()),
        ("endpoint-only", endpoint_only.to_string()),
        ("plain", plain.clone()),
        ("broken", broken.clone()),
    ];
    store
        .conn()
        .call("plant schema 106 recipes", move |conn| {
            for (name, spec) in specs {
                conn.execute(
                    "INSERT INTO tensorlake_recipes (name, spec_json, state_json, created_at, updated_at)
                     VALUES (?1, ?2, ?3, 7, 8)",
                    rusqlite::params![name, spec, state],
                )?;
            }
            Ok(())
        })
        .await
        .unwrap();

    // Delivery records: every Subscription shape, an endpoint-only record as a
    // schema 106 helm wrote it (with a null `codex_auth`), the same record
    // without that key, two already unknown Claude launch stamps (null and
    // missing), a host never delivered to, and a corrupt record.
    let subscription = serde_json::json!({"Subscription": {"name": "claude-work", "revision": 2, "incarnation": "fixture-claude"}});
    let endpoint = serde_json::json!({"Endpoint": {"base_url": "https://codex.example/v1", "credential": ["api-work", 1, "fixture-api"]}});
    let subscribed_record = serde_json::json!({
        "home": "/home/fixture",
        "claude": subscription,
        "claude_environment": subscription,
        "claude_onboarding_seeded": true,
        "codex": "Cleared",
        "codex_environment": endpoint,
        "codex_auth": ["codex-work", 3, "fixture-codex"],
        "github": {"Token": {"name": "git-work", "revision": 1, "incarnation": "fixture-git"}},
    });
    let codex_shaped_record = serde_json::json!({
        "home": null,
        "claude": "Absent",
        "claude_environment": "Cleared",
        "codex": subscription,
        "codex_environment": subscription,
        "codex_auth": null,
        "github": null,
    });
    let modern_record = r#"{ "home": "/home/fixture", "claude": "Cleared", "claude_environment": {"Endpoint": {"base_url": "https://claude.example/v1", "credential": null}}, "codex": "Absent", "codex_environment": null, "github": "Absent" }"#;
    let mut endpoint_record = serde_json::from_str::<serde_json::Value>(modern_record).unwrap();
    endpoint_record
        .as_object_mut()
        .unwrap()
        .insert("codex_auth".into(), serde_json::Value::Null);
    let records = [
        Some(subscribed_record.to_string()),
        Some(codex_shaped_record.to_string()),
        Some(endpoint_record.to_string()),
        Some(modern_record.to_string()),
        Some(r#"{ "claude_environment": null, "claude": "Cleared" }"#.into()),
        Some(r#"{ "claude": "Cleared" }"#.into()),
        None,
        Some("{\"codex_auth\": not JSON".to_string()),
    ];
    let mut hosts = Vec::new();
    for (index, record) in records.iter().enumerate() {
        let host = crate::tensorlake::hosts::test_support::plant(
            &store,
            &format!("fixture host {index}"),
            &format!("sandbox{index}"),
            "claude-subscribed",
            None,
        )
        .await;
        hosts.push((host, record.clone()));
    }
    let planted = hosts.clone();
    store
        .conn()
        .call("plant schema 106 subscription logins", move |conn| {
            conn.execute_batch(
                r#"INSERT INTO credentials (name, kind, secret, created_at, updated_at, revision, incarnation)
                   VALUES ('claude-work', '"claude_login"', 'sk-ant-oat01-fictional-login', 5, 6, 2, 'fixture-claude'),
                          ('codex-work', '"codex_login"', '{"tokens":{}}', 5, 6, 3, 'fixture-codex');"#,
            )?;
            for (host, record) in planted {
                conn.execute(
                    "UPDATE hosts SET tensorlake_credential_delivery = ?2 WHERE id = ?1",
                    rusqlite::params![host, record],
                )?;
            }
            conn.execute_batch("PRAGMA user_version = 106;")?;
            Ok(())
        })
        .await
        .unwrap();
    let (catalog_before, recipes_before, hosts_before) = raw_upgrade_state(&store).await;
    for host in &hosts {
        assert!(
            hosts_before.contains(host),
            "premise: record for host {}",
            host.0
        );
    }
    assert_eq!(
        catalog_before.len(),
        4,
        "premise: both login rows were planted"
    );
    drop(store);

    let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    let (catalog, recipes, records_after) = raw_upgrade_state(&store).await;
    assert_eq!(
        catalog,
        catalog_before
            .iter()
            .filter(|row| !matches!(row.1.as_str(), r#""claude_login""# | r#""codex_login""#))
            .cloned()
            .collect::<Vec<_>>()
    );

    let recipe = |name: &str| recipes.iter().find(|row| row.0 == name).unwrap().clone();
    let parsed = |name: &str| serde_json::from_str::<serde_json::Value>(&recipe(name).1).unwrap();
    for (name, mut expected) in [
        ("claude-subscribed", claude_subscribed),
        ("codex-subscribed", codex_subscribed),
        ("endpoint-only", endpoint_only),
    ] {
        let fields = expected.as_object_mut().unwrap();
        fields.remove("claude_login_credential");
        fields.remove("codex_login_credential");
        assert_eq!(parsed(name), expected);
    }
    assert_eq!(recipe("plain").1, plain);
    assert_eq!(recipe("broken").1, broken);
    for row in &recipes {
        let before = recipes_before.iter().find(|old| old.0 == row.0).unwrap();
        assert_eq!(
            (&row.2, row.3, row.4),
            (&before.2, before.3, before.4),
            "{}",
            row.0
        );
    }
    let (migrated, _) = store
        .tensorlake_recipe_row("claude-subscribed")
        .await
        .unwrap()
        .unwrap();
    assert!(migrated.claude.is_none());
    assert_eq!(
        migrated.codex.unwrap().token_credential.as_deref(),
        Some("api-work")
    );
    assert_eq!(
        migrated.github_token_credential.as_deref(),
        Some("git-work")
    );
    assert_eq!(migrated.tunnels.len(), 1);

    let record = |index: usize| {
        records_after
            .iter()
            .find(|row| row.0 == hosts[index].0)
            .unwrap()
            .1
            .clone()
    };
    let mut expected = subscribed_record;
    let fields = expected.as_object_mut().unwrap();
    fields.remove("codex_auth");
    fields.insert("claude".into(), "Absent".into());
    fields.insert("claude_environment".into(), serde_json::Value::Null);
    fields.insert("github".into(), serde_json::Value::Null);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&record(0).unwrap()).unwrap(),
        expected
    );
    let mut expected = codex_shaped_record;
    let fields = expected.as_object_mut().unwrap();
    fields.remove("codex_auth");
    fields.insert("codex".into(), "Absent".into());
    fields.insert("codex_environment".into(), serde_json::Value::Null);
    fields.insert("claude_environment".into(), serde_json::Value::Null);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&record(1).unwrap()).unwrap(),
        expected
    );
    let mut expected = serde_json::from_str::<serde_json::Value>(modern_record).unwrap();
    expected["claude_environment"] = serde_json::Value::Null;
    expected["github"] = serde_json::Value::Null;
    for index in [2, 3] {
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&record(index).unwrap()).unwrap(),
            expected,
            "record {index}"
        );
    }
    for (index, planted) in records.iter().enumerate().skip(4) {
        assert_eq!(&record(index), planted, "record {index}");
    }
    assert_eq!(records_after.len(), hosts_before.len());

    // A version-only rewind replays the step over the migrated rows.
    let migrated_state = raw_upgrade_state(&store).await;
    store
        .conn()
        .call("rewind to schema 106", |conn| {
            conn.execute_batch("PRAGMA user_version = 106;")?;
            Ok(())
        })
        .await
        .unwrap();
    drop(store);
    let store = HelmStore::open(&dir.path().join("helm.db")).await.unwrap();
    assert_eq!(raw_upgrade_state(&store).await, migrated_state);
}

/// Exercise the production request decoder and protected mutation routes. No
/// stand-in HTTP handler can establish that rejected JSON is content-free.
async fn call(harness: &Harness, method: &str, path: &str, body: &str) -> (StatusCode, String) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(
        !text.contains(FIRST) && !text.contains(SECOND),
        "secret-free response"
    );
    (status, text)
}

/// A missing catalog table is actionable in the local log. A malformed
/// settings row must have its own diagnosis without quoting the token
/// as the decoder can. All three routes still answer fixed 500s (R-TD045).
#[farhelm_testtrace::test]
async fn storage_warnings_include_sqlite_errors_but_never_secret_json() {
    let capture = crate::test_capture::current();
    let harness = FleetBuilder::new().await.start().await;
    let bad_config =
        serde_json::json!({"api_key": FIRST, "create_without_asking": SECOND}).to_string();
    let decoder = serde_json::from_str::<crate::tensorlake::config::Config>(&bad_config)
        .err()
        .expect("invalid boolean");
    assert!(decoder.to_string().contains(SECOND));
    let bad_ntfy = serde_json::json!({"token": FIRST, "settings": SECOND}).to_string();
    let decoder = serde_json::from_str::<crate::ntfy::Config>(&bad_ntfy)
        .err()
        .expect("invalid ntfy settings");
    assert!(decoder.to_string().contains(SECOND));
    harness
        .store
        .conn()
        .call("break local settings", move |conn| {
            conn.execute_batch("DROP TABLE credentials")?;
            assert_eq!(
                conn.execute("UPDATE ntfy_alerts SET config = ?1", [bad_ntfy])?,
                1
            );
            assert_eq!(
                conn.execute("UPDATE tensorlake_account SET config = ?1", [bad_config])?,
                1
            );
            Ok(())
        })
        .await
        .unwrap();

    for (path, message) in [
        (
            "/api/credentials",
            "Farhelm could not access the credential catalog",
        ),
        ("/api/tensorlake", "could not read Tensorlake settings"),
        ("/api/ntfy-alerts", "could not read ntfy alert settings"),
    ] {
        let (status, text) = call(&harness, "GET", path, "").await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(text, message);
    }
    let warnings = capture
        .matching_events(|event| event.level == "WARN")
        .expect("complete trace evidence");
    // The fleet can log other storage failures against the same broken
    // database. Each operation must report its own cause.
    for (operation, reason) in [
        (
            "could not access the credential catalog",
            "no such table: credentials",
        ),
        (
            "could not read Tensorlake settings",
            "invalid stored Tensorlake settings",
        ),
        (
            "could not read ntfy alert settings",
            "invalid stored ntfy settings",
        ),
    ] {
        assert!(
            warnings.iter().any(|event| {
                event.fields.get("message").map(String::as_str) == Some(operation)
                    && event
                        .fields
                        .get("error")
                        .is_some_and(|value| value.contains(reason))
            }),
            "missing warning for {operation} with {reason} in {warnings:?}"
        );
    }
    assert!(warnings.iter().all(|event| {
        event
            .fields
            .values()
            .all(|value| !value.contains(FIRST) && !value.contains(SECOND))
    }));
}

/// Successful reads and writes return exactly metadata; collisions, malformed
/// bodies, kind changes and missing identities cannot disclose submitted text.
#[farhelm_testtrace::test]
async fn routes_never_return_secrets_and_refuse_identity_changes() {
    let harness = FleetBuilder::new().await.start().await;
    let body = serde_json::to_string(&create(CredentialKind::EndpointToken, FIRST)).unwrap();
    let (status, text) = call(&harness, "POST", "/api/credentials", &body).await;
    assert_eq!(status, StatusCode::CREATED);
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let keys: std::collections::BTreeSet<_> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "created_at",
            "kind",
            "name",
            "revision",
            "updated_at",
            "used_by",
            "used_by_hosts"
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(
        call(&harness, "POST", "/api/credentials", &body).await.0,
        StatusCode::CONFLICT
    );
    for bad in [
        format!(r#"{{"kind":"{FIRST}","secret":"{SECOND}"}}"#),
        format!(r#"{{"secret":"{FIRST}""#),
    ] {
        assert_eq!(
            call(&harness, "PUT", "/api/credentials/work", &bad).await.0,
            StatusCode::BAD_REQUEST
        );
    }
    let (status, text) = call(&harness, "GET", "/api/credentials", "").await;
    assert_eq!(status, StatusCode::OK);
    let list: Vec<Credential> = serde_json::from_str(&text).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].revision, 1);
    let replacement = serde_json::to_string(&SaveCredential {
        secret: Some(SECOND.into()),
    })
    .unwrap();
    let (status, text) = call(&harness, "PUT", "/api/credentials/work", &replacement).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_str::<farhelm_proto::credentials::SavedCredential>(&text)
            .unwrap()
            .credential
            .revision,
        2
    );
    assert_eq!(
        call(&harness, "DELETE", "/api/credentials/work", "")
            .await
            .0,
        StatusCode::OK
    );
    assert_eq!(
        call(&harness, "PUT", "/api/credentials/work", &replacement)
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&harness, "DELETE", "/api/credentials/work", "")
            .await
            .0,
        StatusCode::NOT_FOUND
    );
}

/// Credentials must be behind the real authentication boundary even for reads.
/// An oversized authenticated paste must likewise receive fixed refusal text,
/// rather than a decoder diagnostic quoting a fragment of its contents.
#[farhelm_testtrace::test]
async fn authentication_and_body_limit_refuse_without_echoing_contents() {
    let harness = FleetBuilder::new().await.start().await;
    for (method, path) in [
        ("GET", "/api/credentials"),
        ("POST", "/api/credentials"),
        ("PUT", "/api/credentials/work"),
        ("DELETE", "/api/credentials/work"),
    ] {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(format!(r#"{{"secret":"{FIRST}"}}"#)))
            .unwrap();
        let response = harness
            .unauthenticated_router()
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains(FIRST));
    }
    let oversized = format!(
        r#"{{"name":"work","kind":"github_token","secret":"{FIRST}{}"}}"#,
        "x".repeat(BODY_LIMIT)
    );
    let (status, body) = call(&harness, "POST", "/api/credentials", &oversized).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, "could not read the credential request");
    let (_, rows) = call(&harness, "GET", "/api/credentials", "").await;
    assert_eq!(rows, "[]");
}
