//! Tests of `/api/config/*` through the real router (R-TV26A).
//!
//! The store's own tests (`store/config_bundle.rs`) cover what a bundle holds and how the database is replaced. These
//! cover authentication, the digest check before any lock, the version check before locking live state (R-TV26A),
//! the live blockers, the lock order against other holders of the same locks, the route's ownership, and the
//! reconciliation after a commit, observed on the connection manager the router drives. Each test builds its own helm
//! with a scripted fleet, so no supervisor or network is involved. The recipe-admission barrier an import closes is
//! tested with a live snapshot build (`tensorlake/build_tests.rs`).

use std::io::Read as _;
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use farhelm_proto::gui_api::config_bundle::{
    ConfigBundleInspection, ConfigImportBlocker, ConfigImportResult,
};
use tokio::time::Instant;
use tower::ServiceExt as _;

use crate::manager::HostState;
use crate::rest_harness::{self, FleetBuilder, Harness, HostScript};
use crate::store::config_bundle::ConfigBundleError;
use crate::store::{HostId, SessionKey};

/// How long a test waits for an import or a lock holder before calling it stuck. Generous, because a deadlock is the
/// failure these bounds exist to report, not a slow machine.
const STUCK: Duration = Duration::from_secs(30);

/// OS errors from local scratch space belong in the log. Even a cause
/// wrapped with private context must leave the import refusal fixed.
#[farhelm_testtrace::test]
async fn local_bundle_io_errors_reach_only_the_log() {
    let capture = crate::test_capture::current();
    let io = std::io::Error::from_raw_os_error(libc::EACCES);
    let cause = io.to_string();
    let error = anyhow::Error::new(io).context("private-context-marker");
    let response = super::refusal(ConfigBundleError::Storage(error));
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let bytes = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    assert_eq!(
        &bytes[..],
        b"the configuration could not be read or written"
    );
    let warnings = capture
        .matching_events(|event| event.level == "WARN")
        .expect("complete trace evidence");
    assert!(warnings.iter().any(|event| {
        event
            .fields
            .get("error")
            .is_some_and(|value| value.contains(&cause))
    }));
    assert!(warnings.iter().all(|event| {
        event
            .fields
            .values()
            .all(|value| !value.contains("private-context-marker"))
    }));
}

// ---- Fixtures ---------------------------------------------------------------

/// The identity this machine's own host reports in [`this_machine`].
const THIS_MACHINE: &str = "this-machine";

/// This machine's own host as an import needs it: its supervisor reports an identity, which the helm then records. The
/// harness's default reports none, and an import is refused until there is one (R-CC2S1).
fn this_machine() -> HostScript {
    HostScript {
        identity: Some(THIS_MACHINE.to_string()),
        ..HostScript::default()
    }
}

/// `builder` started, once the helm has recorded the identity its own host reports as [`THIS_MACHINE`].
async fn started_and_identified(builder: FleetBuilder) -> Harness {
    let harness = builder.start().await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed_as(local, THIS_MACHINE, 0).await;
    harness
}

/// A started helm with this machine's host, its identity recorded, and one ordinary SSH host at `destination`, and that
/// host's ID.
async fn helm_with_ssh_host(destination: &str) -> (Harness, HostId) {
    let (builder, ssh) = FleetBuilder::new()
        .await
        .local(this_machine())
        .await
        .ssh(destination, HostScript::default())
        .await;
    (started_and_identified(builder).await, ssh)
}

/// POST `body` to `uri` through the authenticated router, answering the status and the body.
async fn post(
    harness: &Harness,
    uri: &str,
    content_type: &str,
    body: Vec<u8>,
) -> (StatusCode, Vec<u8>) {
    let request = Request::builder()
        .method("POST")
        .uri(uri)
        .header("host", "127.0.0.1:7433")
        .header("content-type", content_type)
        .body(Body::from(body))
        .unwrap();
    let response = harness.router().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, bytes.to_vec())
}

/// The helm's export, without credentials.
async fn export(harness: &Harness) -> Vec<u8> {
    let (status, bundle) = post(
        harness,
        "/api/config/export",
        "application/json",
        br#"{"include_credentials":false}"#.to_vec(),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&bundle)
    );
    bundle
}

/// The helm's inspection of `bundle`.
async fn inspect(harness: &Harness, bundle: &[u8]) -> ConfigBundleInspection {
    let (status, body) = post(
        harness,
        "/api/config/import/inspect",
        "application/gzip",
        bundle.to_vec(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    serde_json::from_slice(&body).expect("an inspection")
}

/// Import `bundle` with `sha256` as the confirmed digest, answering the status and the body's text.
async fn import(
    harness: &Harness,
    bundle: &[u8],
    sha256: &str,
    allow_version_mismatch: bool,
) -> (StatusCode, String) {
    let (status, body) = post(
        harness,
        &format!(
            "/api/config/import?expected_sha256={sha256}&allow_version_mismatch={allow_version_mismatch}"
        ),
        "application/gzip",
        bundle.to_vec(),
    )
    .await;
    (
        status,
        String::from_utf8(body).expect("a text or JSON answer"),
    )
}

/// The import request for `bundle` with `sha256` as the confirmed digest, for tests that drive the router themselves.
fn import_request(bundle: &[u8], sha256: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(format!(
            "/api/config/import?expected_sha256={sha256}&allow_version_mismatch=false"
        ))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/gzip")
        .body(Body::from(bundle.to_vec()))
        .unwrap()
}

/// The text the import route answers for a refusal naming exactly `blockers`.
fn blocked_text(blockers: Vec<ConfigImportBlocker>) -> String {
    super::refusal_message(&ConfigBundleError::Blocked(blockers))
}

/// The registered row with ID `host`.
async fn row(harness: &Harness, host: HostId) -> crate::store::HostRow {
    harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == host)
        .expect("the host is registered")
}

/// Poll `observed` until it holds or [`STUCK`] passes, answering whether it held. For lock states, which publish no
/// event to wait on.
async fn poll_until(mut observed: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + STUCK;
    loop {
        if observed() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        // sleep-ok: bounded polling of a lock's holder, which no event announces.
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// The registered SSH host at `destination`, if any.
async fn host_at(harness: &Harness, destination: &str) -> Option<HostId> {
    harness
        .store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.destination.as_deref() == Some(destination))
        .map(|row| row.id)
}

/// `bundle` with its manifest's `farhelm_version` replaced, repacked the way an export packs it: a bundle from
/// another Farhelm version, which no export of this build writes.
fn from_version(bundle: &[u8], version: &str) -> Vec<u8> {
    let mut unpacked = Vec::new();
    flate2::read::GzDecoder::new(bundle)
        .read_to_end(&mut unpacked)
        .unwrap();
    let mut archive = tar::Archive::new(unpacked.as_slice());
    let mut members = Vec::new();
    for entry in archive.entries().unwrap() {
        let mut entry = entry.unwrap();
        let name = entry.path().unwrap().to_string_lossy().into_owned();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        if name == "manifest.json" {
            let mut manifest: serde_json::Value = serde_json::from_slice(&data).unwrap();
            manifest["farhelm_version"] = serde_json::Value::from(version);
            data = serde_json::to_vec_pretty(&manifest).unwrap();
        }
        members.push((name, data));
    }
    let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::default(),
    ));
    for (name, data) in members {
        let mut header = tar::Header::new_ustar();
        header.set_entry_type(tar::EntryType::Regular);
        header.set_mode(0o600);
        header.set_size(data.len() as u64);
        header.set_path(&name).unwrap();
        header.set_cksum();
        builder.append(&header, data.as_slice()).unwrap();
    }
    builder.into_inner().unwrap().finish().unwrap()
}

// ---- Access -------------------------------------------------------------------

/// Why: a bundle can carry every saved secret, and an import replaces the whole configuration, so only the desktop
/// app's own session may reach these routes; supervisors and the agent CLI hold no device credential (R-GTD84).
/// Specifies: all three routes answer 401 to a request without the device credential, and nothing is replaced.
#[farhelm_testtrace::test]
async fn the_configuration_routes_need_the_desktop_apps_session() {
    let (harness, ssh) = helm_with_ssh_host("dev@build.example").await;
    for uri in [
        "/api/config/export",
        "/api/config/import/inspect",
        "/api/config/import?expected_sha256=00&allow_version_mismatch=false",
    ] {
        let request = Request::builder()
            .method("POST")
            .uri(uri)
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"include_credentials":true}"#))
            .unwrap();
        let response = harness
            .unauthenticated_router()
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{uri}");
    }
    assert_eq!(host_at(&harness, "dev@build.example").await, Some(ssh));
}

// ---- Consent ------------------------------------------------------------------

/// Why: the user's confirmation covers only the file the dialog summarized (R-D49ES), and a request that does not
/// match it must not stall host setups or recipe work by taking locks first (R-TV26A).
/// Specifies: with a host's provisioning lock held, an import whose `expected_sha256` is not the bundle's digest is
/// refused with 409 and the digest refusal alone (not the busy host), and nothing is replaced.
#[farhelm_testtrace::test]
async fn an_import_of_a_file_other_than_the_inspected_one_is_refused_before_any_lock() {
    let (harness, ssh) = helm_with_ssh_host("dev@build.example").await;
    let bundle = export(&harness).await;
    let _busy = harness
        .manager
        .try_host_provision_lock(ssh)
        .expect("the host is idle");

    let (status, body) = import(&harness, &bundle, &"0".repeat(64), false).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, ConfigBundleError::DigestMismatch.to_string());
    assert_eq!(host_at(&harness, "dev@build.example").await, Some(ssh));
}

/// Why: only an import into the version that exported the file is guaranteed (R-CC2S1); any other is the user's
/// explicit choice behind a warning (R-D49ES), so the helm must not apply one the request did not accept.
/// Specifies: the inspection reports the bundle's version; an import of a bundle from another version is refused with
/// 409 and the version refusal naming the bundle's version unless `allow_version_mismatch` is set, and with it the
/// import goes through.
#[farhelm_testtrace::test]
async fn a_version_mismatch_imports_only_when_the_request_accepts_it() {
    let (harness, ssh) = helm_with_ssh_host("dev@build.example").await;
    let bundle = from_version(&export(&harness).await, "0.0.1-other");
    let inspection = inspect(&harness, &bundle).await;
    assert_eq!(inspection.exported_version, "0.0.1-other");
    assert!(!inspection.version_matches());

    let (status, body) = import(&harness, &bundle, &inspection.bundle_sha256, false).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(
        body,
        ConfigBundleError::VersionMismatchNotAccepted {
            exported_version: "0.0.1-other".into()
        }
        .to_string()
    );
    assert_eq!(host_at(&harness, "dev@build.example").await, Some(ssh));

    let (status, body) = import(&harness, &bundle, &inspection.bundle_sha256, true).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

// ---- Blockers -----------------------------------------------------------------

/// Why: an import deletes every ordinary SSH host, and one whose setup, update or uninstall is running would have
/// that work go on against a row that no longer exists (R-DRTZS).
/// Specifies: while a host's provisioning lock is held, the inspection and the import both name exactly that host as
/// busy (the import with 409) and the host stays registered; once the lock is released the same import goes
/// through. Only the import that commits is counted for recipe work that began before it (R-DRTZS). That the inspection's probe never takes the lock is the manager's own test
/// (`the_provision_lock_probe_sees_holders_and_waiters_without_taking_the_lock`); this one cannot tell a probe from a
/// try that is released at once.
#[farhelm_testtrace::test]
async fn an_import_is_refused_while_a_host_is_being_set_up() {
    let (harness, ssh) = helm_with_ssh_host("dev@build.example").await;
    let bundle = export(&harness).await;
    let busy = harness
        .manager
        .try_host_provision_lock(ssh)
        .expect("the host is idle");
    let expected = vec![super::busy_host(&row(&harness, ssh).await)];
    let imports = harness.state.recipe_builds().import_generation();

    let inspection = inspect(&harness, &bundle).await;
    assert_eq!(inspection.blockers, expected);

    let (status, body) = import(&harness, &bundle, &inspection.bundle_sha256, false).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, blocked_text(expected));
    assert_eq!(host_at(&harness, "dev@build.example").await, Some(ssh));
    assert_eq!(harness.state.recipe_builds().import_generation(), imports);

    drop(busy);
    let (status, body) = import(&harness, &bundle, &inspection.bundle_sha256, false).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        harness.state.recipe_builds().import_generation(),
        imports + 1
    );
}

/// Why: an import finds an SSH host that is in fact this machine by comparing it with the recorded identity. Once this
/// machine's supervisor reports another one, that comparison looks for the wrong machine, and the host would arrive
/// with the permission grants it had on the exporting helm (R-CC2S1, R-YQD2C).
/// Specifies: with this machine's own host in identity-mismatch and a bundle whose SSH host has the identity it now
/// reports, inspection names the identity blocker once, and the import answers 409 with exactly that and replaces
/// nothing. The same bundle is refused with that blocker beside a busy host's too, since an early refusal names
/// everything (R-DRTZS).
#[farhelm_testtrace::test]
async fn an_import_is_refused_while_this_machine_reports_another_identity() {
    const REINSTALLED: &str = "this-machine-reinstalled";
    let (builder, ssh) = FleetBuilder::new()
        .await
        .local(HostScript::default())
        .await
        .ssh(
            "me@this-machine.example",
            HostScript {
                identity: Some(REINSTALLED.to_string()),
                ..HostScript::default()
            },
        )
        .await;
    let source = builder.start().await;
    source.await_refreshed_as(ssh, REINSTALLED, 0).await;
    let bundle = export(&source).await;

    let (harness, old) = helm_with_ssh_host("old@destination.example").await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.fleet.edit(local, |script| {
        script.identity = Some(REINSTALLED.to_string());
    });
    harness.fleet.kill_connection(local);
    harness
        .await_state(local, |state| {
            matches!(state, HostState::IdentityMismatch { reported, .. } if reported == REINSTALLED)
        })
        .await;

    let expected = vec![ConfigImportBlocker::LocalHostUnidentified];
    let inspection = inspect(&harness, &bundle).await;
    assert_eq!(inspection.blockers, expected);
    let (status, body) = import(&harness, &bundle, &inspection.bundle_sha256, false).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body, blocked_text(expected.clone()));

    let busy = super::busy_host(&row(&harness, old).await);
    let _busy = harness
        .manager
        .try_host_provision_lock(old)
        .expect("the host is idle");
    let (status, body) = import(&harness, &bundle, &inspection.bundle_sha256, false).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body, blocked_text([vec![busy], expected].concat()));
    assert_eq!(
        host_at(&harness, "old@destination.example").await,
        Some(old)
    );
    assert_eq!(host_at(&harness, "me@this-machine.example").await, None);
}

/// Start with an identity learned by the running actor, so its original
/// registry row still lacks the identity the next dial contradicts.
async fn local_mismatch() -> (Harness, HostId, Vec<u8>) {
    let (harness, _) = helm_with_ssh_host("dev@build.example").await;
    let bundle = export(&harness).await;
    let local = rest_harness::local_id(&harness.store).await;
    assert_eq!(harness.fleet.dialed_rows(local)[0].host_identity, None);
    harness.fleet.edit(local, |script| {
        script.identity = Some("replacement".into());
    });
    harness.fleet.kill_connection(local);
    harness
        .await_state(local, |state| {
            matches!(
                state,
                HostState::IdentityMismatch { recorded, reported }
                    if recorded == THIS_MACHINE && reported == "replacement"
            )
        })
        .await;
    (harness, local, bundle)
}

/// Retry a frozen or retired actor and wait for the failure to replace
/// that state. A retry of an already unreachable host needs a fresh
/// publication instead (see the duplicate test).
async fn failed_retry(harness: &Harness, local: HostId) {
    assert!(matches!(
        harness.manager.state(local),
        Some(
            HostState::IdentityMismatch { .. }
                | HostState::Duplicate { .. }
                | HostState::Retired { .. }
        )
    ));
    assert!(harness.manager.retry_now(local).await.unwrap());
    harness
        .await_state(local, |state| {
            matches!(state, HostState::Unreachable { .. })
        })
        .await;
}

/// Both the question and a previously confirmed import have to stop.
/// A reimport of the helm's own file can look unchanged, so check the
/// generation that advances on every committed import.
async fn assert_conflict_blocks_import(harness: &Harness, bundle: &[u8]) {
    let before = harness.state.recipe_builds().import_generation();
    let inspection = inspect(harness, bundle).await;
    let expected = vec![ConfigImportBlocker::LocalHostUnidentified];
    assert_eq!(inspection.blockers, expected);
    let (status, body) = import(harness, bundle, &inspection.bundle_sha256, false).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body, blocked_text(expected));
    assert_eq!(harness.state.recipe_builds().import_generation(), before);
}

/// Once the identity is usable the same file must pass both checks.
async fn assert_import_allowed(harness: &Harness, bundle: &[u8]) {
    let inspection = inspect(harness, bundle).await;
    assert_eq!(inspection.blockers, []);
    let (status, body) = import(harness, bundle, &inspection.bundle_sha256, false).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// Reconnecting under the recorded identity resolves either kind of
/// conflict without adopting the identity the host briefly reported.
async fn reconnect_local(harness: &Harness, local: HostId) {
    harness.fleet.edit(local, |script| *script = this_machine());
    assert!(harness.manager.retry_now(local).await.unwrap());
    harness.await_refreshed_as(local, THIS_MACHINE, 0).await;
}

/// A failed Retry supplies no evidence that the recorded identity is
/// usable again. Both routes must wait for a successful reconnect.
#[farhelm_testtrace::test]
async fn a_failed_retry_keeps_an_import_blocked_after_a_local_mismatch() {
    let (harness, local, bundle) = local_mismatch().await;
    harness.fleet.take_down(local);
    failed_retry(&harness, local).await;
    assert_conflict_blocks_import(&harness, &bundle).await;
    reconnect_local(&harness, local).await;
    assert_import_allowed(&harness, &bundle).await;
}

/// Adoption replaces the identity used to recognize this machine in a
/// bundle. Import can use it even when the subsequent dial fails.
#[farhelm_testtrace::test]
async fn adopting_the_local_identity_allows_an_import_before_reconnection() {
    let (harness, local, bundle) = local_mismatch().await;
    harness.fleet.take_down(local);
    harness.manager.adopt(local, "replacement").await.unwrap();
    harness
        .await_state(local, |state| {
            matches!(state, HostState::Unreachable { .. })
        })
        .await;
    assert_eq!(
        row(&harness, local).await.host_identity.as_deref(),
        Some("replacement")
    );
    assert_import_allowed(&harness, &bundle).await;
}

/// A replacement actor inherits the conflict even when its predecessor
/// learned the recorded identity after it started. Comparing the two
/// actors' initial rows would let this import through.
#[farhelm_testtrace::test]
async fn reviving_the_local_actor_keeps_an_import_blocked_after_a_mismatch() {
    let (harness, local, bundle) = local_mismatch().await;
    harness
        .fleet
        .edit(local, |script| script.panic_on_dial = true);
    assert!(harness.manager.retry_now(local).await.unwrap());
    harness
        .await_state(local, |state| matches!(state, HostState::Retired { .. }))
        .await;
    assert_conflict_blocks_import(&harness, &bundle).await;
    harness.fleet.edit(local, |script| {
        script.panic_on_dial = false;
        script.reachable = false;
    });
    failed_retry(&harness, local).await;
    assert_conflict_blocks_import(&harness, &bundle).await;
}

/// A skewed hello cannot confirm which machine answered. Even if the
/// mismatched identity is repeated, the earlier conflict must stand.
#[farhelm_testtrace::test]
async fn a_skewed_retry_keeps_an_import_blocked_after_a_local_mismatch() {
    let (harness, local, bundle) = local_mismatch().await;
    harness.fleet.edit(local, |script| {
        script.protocol = farhelm_proto::PROTOCOL_VERSION + 1;
    });
    assert!(harness.manager.retry_now(local).await.unwrap());
    harness
        .await_state(local, |state| {
            matches!(
                state,
                HostState::VersionSkew {
                    identity_unexpected: true,
                    ..
                }
            )
        })
        .await;
    assert_conflict_blocks_import(&harness, &bundle).await;
}

/// A different identity on another protocol version is unconfirmed
/// (R-NEN0F), so both import checks must still accept the file.
#[farhelm_testtrace::test]
async fn a_skewed_local_identity_does_not_block_import() {
    let (harness, _) = helm_with_ssh_host("dev@build.example").await;
    let bundle = export(&harness).await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.fleet.edit(local, |script| {
        script.protocol = farhelm_proto::PROTOCOL_VERSION + 1;
        script.identity = Some("replacement".into());
    });
    harness.fleet.kill_connection(local);
    harness
        .await_state(local, |state| {
            matches!(
                state,
                HostState::VersionSkew {
                    identity_unexpected: true,
                    ..
                }
            )
        })
        .await;
    assert_import_allowed(&harness, &bundle).await;
}

/// Why: when an SSH entry already holds the identity that this machine's supervisor now reports, the helm calls this
/// machine's host a duplicate rather than a changed one. It is the case where that entry certainly is this same
/// machine, so an import that went on would leave exactly that entry its trust (R-CC2S1, R-YQD2C).
/// Specifies: with an SSH host recorded under the identity this machine's own host starts to report, that host is a
/// duplicate. A failed Retry and removing the SSH entry leave both routes blocked until this machine reconnects.
#[farhelm_testtrace::test]
async fn an_import_is_refused_while_this_machine_is_a_duplicate_of_an_ssh_host() {
    const REINSTALLED: &str = "this-machine-reinstalled";
    let (builder, ssh) = FleetBuilder::new()
        .await
        .local(this_machine())
        .await
        .ssh(
            "me@this-machine.example",
            HostScript {
                identity: Some(REINSTALLED.to_string()),
                ..HostScript::default()
            },
        )
        .await;
    let harness = started_and_identified(builder).await;
    harness.await_refreshed_as(ssh, REINSTALLED, 0).await;
    let bundle = export(&harness).await;

    let local = rest_harness::local_id(&harness.store).await;
    harness.fleet.edit(local, |script| {
        script.identity = Some(REINSTALLED.to_string());
    });
    harness.fleet.kill_connection(local);
    harness
        .await_state(
            local,
            |state| matches!(state, HostState::Duplicate { twin, .. } if *twin == ssh),
        )
        .await;
    assert_conflict_blocks_import(&harness, &bundle).await;
    harness.fleet.take_down(local);
    failed_retry(&harness, local).await;
    assert_conflict_blocks_import(&harness, &bundle).await;

    harness.store.remove_ssh_host(ssh).await.unwrap();
    harness.manager.sync_registry().await.unwrap();
    assert_eq!(host_at(&harness, "me@this-machine.example").await, None);
    // The second Retry leaves Unreachable on screen and publishes it
    // again when the dial fails. Subscribe before Retry and reject the
    // old value so even an identical failure has to be published.
    assert!(matches!(
        harness.manager.state(local),
        Some(HostState::Unreachable { .. })
    ));
    let before = harness.fleet.dials(local);
    let next_failure = harness.await_state(local, |state| {
        matches!(state, HostState::Unreachable { .. }) && harness.fleet.dials(local) > before
    });
    tokio::pin!(next_failure);
    assert!(futures_util::poll!(next_failure.as_mut()).is_pending());
    assert!(harness.manager.retry_now(local).await.unwrap());
    next_failure.await;
    assert_conflict_blocks_import(&harness, &bundle).await;
    reconnect_local(&harness, local).await;
    assert_import_allowed(&harness, &bundle).await;
}

/// Why: refusing an import whenever this machine's own host is not connected would keep someone whose supervisor is
/// down from importing at all, though nothing has called the recorded identity into question (R-CC2S1).
/// Specifies: with an identity recorded and this machine's own host unreachable, inspection names no blocker and the
/// import goes through.
#[farhelm_testtrace::test]
async fn an_import_goes_through_while_this_machine_is_only_unreachable() {
    let (harness, _) = helm_with_ssh_host("dev@build.example").await;
    let bundle = export(&harness).await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.fleet.take_down(local);
    harness
        .await_state(local, |state| {
            matches!(state, HostState::Unreachable { .. })
        })
        .await;
    assert_import_allowed(&harness, &bundle).await;
}

/// Why: a second import would otherwise meet the hosts the first one holds and be refused as a setup of this
/// machine, which tells the user something untrue.
/// Specifies: while an import runs, the inspection names only another configuration import, and a second import is
/// refused with 409 naming exactly that, leaving the hosts registered.
#[farhelm_testtrace::test]
async fn a_second_import_is_refused_as_another_import() {
    let (harness, ssh) = helm_with_ssh_host("dev@build.example").await;
    let bundle = export(&harness).await;
    let running = harness
        .state
        .config_imports
        .begin()
        .expect("no import is running yet");

    let inspection = inspect(&harness, &bundle).await;
    assert_eq!(inspection.blockers, [super::another_import()]);
    let (status, body) = import(&harness, &bundle, &inspection.bundle_sha256, false).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, blocked_text(vec![super::another_import()]));
    assert_eq!(host_at(&harness, "dev@build.example").await, Some(ssh));
    drop(running);
}

/// Why: a session's Delete holds the tunnel mutation gate while it forgets the session from its host's cache
/// (`sessions::forget_deleted_session`). An import that took the cache-write locks before that gate would wait on
/// the Delete while the Delete waits on it, and since the import is owned nothing would ever end that wait; the helm
/// would hang until restarted. The module docs' lock order puts the gate first to rule that out.
/// Specifies: with a host's cache-write lock held elsewhere, an import takes the tunnel gate before it waits for that
/// lock; a holder that then takes the gate and the same cache-write lock, in a Delete's order, waits for the import,
/// and once the cache-write lock is released both finish, the import with 200.
#[farhelm_testtrace::test]
async fn an_import_and_a_session_delete_never_wait_on_each_other() {
    let (harness, ssh) = helm_with_ssh_host("dev@build.example").await;
    harness.await_refreshed(ssh).await;
    let bundle = export(&harness).await;
    let inspection = inspect(&harness, &bundle).await;
    let cache = harness
        .manager
        .host_write_lock(ssh)
        .await
        .expect("the host's actor has a cache-write lock");

    let importing = tokio::spawn(
        harness
            .router()
            .oneshot(import_request(&bundle, &inspection.bundle_sha256)),
    );
    if !poll_until(|| harness.state.tunnels.mutation.try_lock().is_err()).await {
        // Say whether the import was still waiting (the lock order is wrong) or had already ended (the premise
        // that it needs the held cache-write lock did not hold), and how it ended.
        let ended = if importing.is_finished() {
            // The router's error type is `Infallible`.
            let Ok(response) = importing.await.unwrap();
            let status = response.status();
            let body = axum::body::to_bytes(response.into_body(), 64 * 1024)
                .await
                .unwrap_or_default();
            format!(
                "the import had already ended with {status}: {}",
                String::from_utf8_lossy(&body)
            )
        } else {
            "the import was still running".to_string()
        };
        panic!(
            "the import never took the tunnel gate while a cache-write lock it needs was held elsewhere; {ended}"
        );
    }

    let state = Arc::clone(&harness.state);
    let deleting = tokio::spawn(async move {
        let _gate = state.tunnels.mutation.lock().await;
        // `None` once the import has removed the host: its lock went with it.
        let _cache = state.manager.host_write_lock(ssh).await;
    });
    drop(cache);

    let response = tokio::time::timeout(STUCK, importing)
        .await
        .expect("the import finished")
        .unwrap()
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    tokio::time::timeout(STUCK, deleting)
        .await
        .expect("the gate holder finished")
        .unwrap();
}

// ---- Reconciliation -----------------------------------------------------------

/// Why: the store only rewrites rows. A removed host whose connection actor kept running would keep dialing a host
/// this machine no longer lists, its credential delivery state would keep a warning or a push alive for it (R-GNCXH),
/// a tunnel it served would keep a local port open past the consent the import reset (R-Z0J91), and an imported host
/// without an actor would never connect (R-74XK6, R-VW8VG).
/// Specifies: importing another helm's export answers what was imported and removed; the removed host's actor is
/// stopped, its cache-write lock and credential delivery state are forgotten (which the registry sync alone would
/// not do), and the tunnel open on its session is closed with its local port free again; the imported host gets an
/// actor. Every host that can have a tunnel is an ordinary SSH host the import removes, so this cannot tell the
/// removed host's own tunnel close from the import's close of every tunnel; either is correct here.
#[farhelm_testtrace::test]
async fn an_import_replaces_the_hosts_the_running_helm_connects_to() {
    let (source, _) = helm_with_ssh_host("dev@source.example").await;
    let bundle = export(&source).await;
    let (builder, old) = FleetBuilder::new()
        .await
        .link_opener(Arc::new(|_| Ok(())))
        .local(this_machine())
        .await
        .ssh(
            "old@destination.example",
            HostScript {
                sessions: vec![rest_harness::session("remote-session", 1)],
                ..HostScript::default()
            },
        )
        .await;
    let harness = started_and_identified(builder).await;
    harness.await_refreshed(old).await;
    harness
        .store
        .conn()
        .lock()
        .execute_batch(
            "INSERT OR IGNORE INTO preferences (singleton) VALUES (1);
             UPDATE preferences SET tunnel_consent = 1;",
        )
        .unwrap();
    let tunnel = crate::tunnels::open_url(
        &harness.state,
        &SessionKey::new(old, "remote-session"),
        "http://localhost:5173/",
    )
    .await
    .expect("a tunnel opens on the host the import removes")
    .tunnel;
    assert!(
        tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, tunnel.local_port))
            .await
            .is_err(),
        "premise: the tunnel holds its local port"
    );
    let delivery = harness.state.provisioning.credential_delivery();
    assert!(
        delivery.hold_delivery_lock(old).await.is_some(),
        "premise: the connected host has credential delivery state"
    );

    let inspection = inspect(&harness, &bundle).await;
    assert!(inspection.blockers.is_empty(), "{:?}", inspection.blockers);
    let (status, body) = import(&harness, &bundle, &inspection.bundle_sha256, false).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let result: ConfigImportResult = serde_json::from_str(&body).unwrap();
    assert_eq!(result.removed_ssh_hosts, 1);
    assert_eq!(result.imported.ssh_hosts, 1);

    assert_eq!(host_at(&harness, "old@destination.example").await, None);
    assert!(
        harness.manager.status(old).is_none(),
        "the removed host's actor still runs"
    );
    assert!(harness.manager.host_write_lock(old).await.is_none());
    assert!(
        delivery.hold_delivery_lock(old).await.is_none(),
        "the removed host's credential delivery state was kept"
    );
    tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, tunnel.local_port))
        .await
        .expect("the removed host's tunnel released its local port");
    let imported = host_at(&harness, "dev@source.example")
        .await
        .expect("the imported host is registered");
    assert!(
        harness.manager.status(imported).is_some(),
        "the imported host has no actor"
    );
}

/// Why: the machine being moved to is often already registered as a remote host on the old one. What the user granted it
/// there must not land on a row no identity pins, and the question must not announce tunnels the import drops.
/// Specifies: when the bundle's only SSH host has the identity this helm's own supervisor reported, inspection and import
/// both count the host but no tunnels, and the imported row has no tunnels.
#[farhelm_testtrace::test]
async fn an_import_neither_announces_nor_keeps_tunnels_on_a_host_that_is_this_machine() {
    let script = || HostScript {
        identity: Some("the-new-laptop".to_string()),
        ..HostScript::default()
    };
    let (builder, ssh) = FleetBuilder::new()
        .await
        .local(HostScript::default())
        .await
        .ssh("me@new-laptop.example", script())
        .await;
    let source = builder.start().await;
    source.await_refreshed_as(ssh, "the-new-laptop", 0).await;
    source
        .store
        .conn()
        .lock()
        .execute(
            r#"UPDATE hosts SET tunnels_json = '[{"sandbox_port":8080,"host":"localhost","port":80}]' WHERE id = ?1"#,
            [ssh],
        )
        .unwrap();
    let (status, bundle) = post(
        &source,
        "/api/config/export",
        "application/json",
        br#"{"include_credentials":false,"include_ssh_host_tunnels":true}"#.to_vec(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // A helm on another machine matches nothing, which shows that the bundle does carry the tunnel.
    let (elsewhere, _) = helm_with_ssh_host("old@destination.example").await;
    let counts = inspect(&elsewhere, &bundle).await.counts;
    assert_eq!(
        (counts.ssh_host_tunnels, counts.ssh_hosts_with_tunnels),
        (1, 1)
    );

    let harness = FleetBuilder::new()
        .await
        .local(script())
        .await
        .start()
        .await;
    let local = rest_harness::local_id(&harness.store).await;
    harness.await_refreshed_as(local, "the-new-laptop", 0).await;
    let inspection = inspect(&harness, &bundle).await;
    assert_eq!(inspection.counts.ssh_hosts, 1);
    assert_eq!(inspection.counts.ssh_host_tunnels, 0);
    assert_eq!(inspection.counts.ssh_hosts_with_tunnels, 0);
    let (status, body) = import(&harness, &bundle, &inspection.bundle_sha256, false).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let result: ConfigImportResult = serde_json::from_str(&body).unwrap();
    assert_eq!(result.imported, inspection.counts);
    let tunnels: Option<String> = harness
        .store
        .conn()
        .lock()
        .query_row(
            "SELECT tunnels_json FROM hosts WHERE destination = 'me@new-laptop.example'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(tunnels, None);
}

/// Why: an import that commits but is cut off before its reconciliation would leave the removed hosts' actors
/// dialing hosts the registry no longer has, so the route is owned (R-97TAW, R-S6GA7): a desktop app that goes away
/// once the body is sent must not stop it.
/// Specifies: when the caller is dropped after the whole body has been handed over but before the answer, the import
/// still commits and reconciles: the old host's row and actor are gone and the imported host is registered with an
/// actor.
#[farhelm_testtrace::test]
async fn an_import_finishes_after_its_caller_leaves() {
    use axum::body::Bytes;
    use tokio::sync::{mpsc, oneshot};

    let (source, _) = helm_with_ssh_host("dev@source.example").await;
    let bundle = export(&source).await;
    let (harness, old) = helm_with_ssh_host("old@destination.example").await;
    harness.await_refreshed(old).await;
    let inspection = inspect(&harness, &bundle).await;
    let mut events = harness.manager.events().subscribe();
    events.borrow_and_update();

    // The body is the whole bundle followed by an end the test controls, so the caller can be dropped at a point
    // where the import has every byte but cannot have answered yet.
    let (send, receive) = mpsc::channel::<Result<Bytes, std::io::Error>>(1);
    send.send(Ok(Bytes::from(bundle.clone()))).await.unwrap();
    let (at_end, delivered) = oneshot::channel();
    let stream = futures_util::stream::unfold(
        (receive, Some(at_end), false),
        |(mut receive, mut at_end, sent)| async move {
            if sent && let Some(at_end) = at_end.take() {
                let _ = at_end.send(());
            }
            receive
                .recv()
                .await
                .map(|bytes| (bytes, (receive, at_end, true)))
        },
    );
    let request = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/config/import?expected_sha256={}&allow_version_mismatch=false",
            inspection.bundle_sha256
        ))
        .header("host", "127.0.0.1:7433")
        .header("content-type", "application/gzip")
        .body(Body::from_stream(stream))
        .unwrap();
    let caller = tokio::spawn(harness.router().oneshot(request));
    tokio::time::timeout(STUCK, delivered)
        .await
        .expect("the helm read the whole body")
        .unwrap();
    assert_eq!(
        host_at(&harness, "old@destination.example").await,
        Some(old),
        "premise: the body has not ended, so nothing is imported yet"
    );
    caller.abort();
    assert!(caller.await.unwrap_err().is_cancelled());
    drop(send);

    let finished = tokio::time::timeout(STUCK, async {
        loop {
            if harness.manager.status(old).is_none()
                && let Some(imported) = host_at(&harness, "dev@source.example").await
                && harness.manager.status(imported).is_some()
            {
                return;
            }
            events.changed().await.unwrap();
        }
    })
    .await;
    assert!(
        finished.is_ok(),
        "the abandoned import did not finish: old host registered = {}",
        host_at(&harness, "old@destination.example").await.is_some()
    );
    assert_eq!(host_at(&harness, "old@destination.example").await, None);
}

/// Why: export, inspect and import are one flow in the desktop app; the inspection's digest is what the import binds
/// to, so the three must agree on the file as it travels (R-TV26A).
/// Specifies: an export is a gzip file whose inspection names its own SHA-256, counts its SSH host and reports this
/// build's version on both sides, and importing it back with that digest succeeds and keeps the host registered with
/// a running actor.
#[farhelm_testtrace::test]
async fn an_export_round_trips_through_inspect_and_import() {
    use sha2::Digest as _;
    let (harness, _) = helm_with_ssh_host("dev@build.example").await;
    let bundle = export(&harness).await;
    assert_eq!(&bundle[..2], &[0x1f, 0x8b], "the export is gzip");

    let inspection = inspect(&harness, &bundle).await;
    let digest: String = sha2::Sha256::digest(&bundle)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(inspection.bundle_sha256, digest);
    assert!(inspection.version_matches());
    assert!(!inspection.includes_credentials);
    assert_eq!(inspection.counts.ssh_hosts, 1);

    let (status, body) = import(&harness, &bundle, &digest, false).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let imported = host_at(&harness, "dev@build.example")
        .await
        .expect("the host came back");
    assert!(harness.manager.status(imported).is_some());
}

/// Why: the 32 MiB cap on a configuration only protects the app if what it counts is never less than what a helm
/// really sends (R-5CAC5). A field the helm starts adding to an entry would otherwise eat into the app's limit unseen.
/// Specifies: for a configuration with every kind of pushed entry (plain and aliased hosts, tunnels, templates with
/// control characters, recipes of each base, custom agents, wrappers), each collection's measured size is at least its
/// size in the snapshot the app gets on connecting (without the state of the hosts' open tunnels, which is not part of a
/// configuration), and, its fixed allowances aside, less than twice that. Tunnels, wrappers and commands are longer than
/// those allowances, so a measurement that forgot one of them would fail.
#[farhelm_testtrace::test]
async fn the_measured_configuration_size_covers_the_real_snapshot() {
    use farhelm_proto::ui_channel::{Collection, ServerMessage};
    // The production Podman provider lists container places without running a command.
    let mut builder = FleetBuilder::new()
        .await
        .production_podman()
        .local(HostScript::default())
        .await;
    for index in 0..12 {
        let destination = format!("user{index}@{}.example", "long-host-name".repeat(6));
        (builder, _) = builder.ssh(&destination, HostScript::default()).await;
    }
    let tunnels: Vec<_> = (0..16)
        .map(|index| serde_json::json!({"sandbox_port": 9000 + index, "host": format!("{}.example", "service".repeat(8)), "port": 80}))
        .collect();
    let tunnels = serde_json::to_string(&tunnels).unwrap();
    // A quote takes two bytes in JSON, so two of these are well over the preferences' allowance.
    let wrapper = serde_json::to_string(&["\"".repeat(16_000)]).unwrap();
    let command = "c".repeat(3_000);
    {
        let conn = builder.store().conn();
        let conn = conn.lock();
        conn.execute_batch(&r#"UPDATE hosts SET alias = 'Builder "' || id || '"', yolo_without_asking = 1, icon = 'rocket'
                   WHERE kind = 'ssh' AND id % 2 = 0;
               UPDATE hosts SET tunnels_json = '@tunnels' WHERE kind = 'ssh';
               INSERT OR IGNORE INTO preferences (singleton) VALUES (1);
               UPDATE preferences SET remembered_wrapper_prefixes = '{"claude":@wrapper,"codex":@wrapper}',
                   last_selected = 'selected', visit_history = '["visited"]' WHERE singleton = 1;
               INSERT INTO custom_agents (id, spec_json, created_at, updated_at, remembered_wrapper_prefix) VALUES
                   ('acme', '{"id":"acme","display_name":"Acme","command":"@command","supports_resumption":false,"supports_reporting":false}', 7, 7, '["nice"]');
               INSERT INTO launch_templates (name, fields_json, updated_at) VALUES
                   ('plain', '{"command":"make test"}', 1),
                   ('old "name"', '{"name":"a\u0001b","command":"make\u0007"}', 1),
                   ('sandbox', '{"target":{"kind":"environment","recipe":"managed","place":{"kind":"tensorlake_account"}}}', 1);
               WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 8)
               INSERT INTO tensorlake_recipes (name, spec_json, state_json, created_at, updated_at)
                   SELECT 'managed', '{"size":{"cpus":2,"memory_gb":4,"disk_gb":20},"base":{"kind":"tensorlake_ubuntu"},"packages":["git"],"claude":null,"codex":null,"github_token_credential":null,"tunnels":@tunnels}', '{}', 1, 1
                   UNION ALL
                   SELECT 'sandbox', '{"size":{"cpus":2,"memory_gb":4,"disk_gb":20},"base":{"kind":"image","image":"example/systemd"},"packages":["git"],"claude":null,"codex":null,"github_token_credential":null,"tunnels":[]}', '{}', 1, 1
                   UNION ALL
                   SELECT 'container-' || i, '{"base":{"kind":"container_image","reference":"docker.io/library/debian:12","user":"dev"},"packages":[],"claude":null,"codex":null,"github_token_credential":null,"tunnels":[]}', '{}', 1, 1 FROM n;"#
            .replace("@tunnels", &tunnels)
            .replace("@wrapper", &wrapper)
            .replace("@command", &command))
        .expect("plant the configuration");
    }
    let mut harness = builder.start().await;

    let bundle = harness
        .store
        .export_config_bundle(farhelm_proto::gui_api::config_bundle::ExportConfigRequest {
            include_ssh_host_tunnels: true,
            ..Default::default()
        })
        .await
        .expect("export");
    let measured = harness
        .store
        .load_config_bundle(bundle.bytes, None)
        .await
        .unwrap_or_else(|error| panic!("load: {error}"))
        .pushed_bytes_for_tests();

    let addr = harness.serve().await;
    let mut ws =
        rest_harness::WsTestClient::connect(addr, farhelm_proto::ui_channel::UI_CHANNEL_PATH).await;
    let snapshot = tokio::time::timeout(STUCK, async {
        loop {
            match ws.recv().await.expect("the channel stays open") {
                (1, payload) => break payload,
                (9 | 10, _) => continue,
                (other, _) => panic!("unexpected frame opcode {other}"),
            }
        }
    })
    .await
    .expect("the snapshot arrives");
    let ServerMessage::Snapshot { collections } = serde_json::from_slice(&snapshot).unwrap() else {
        panic!("the first message is the snapshot");
    };
    // Each row: the collection, its entries, what was measured for it, and how much of that is a fixed allowance.
    const KIB: u64 = 1024;
    for (collection, entries, measured, allowance) in [
        (Collection::Hosts, 13, measured.hosts, 14 * KIB),
        (Collection::Preferences, 1, measured.preferences, 17 * KIB),
        // Two of them are counted with the longest possible host identity.
        (Collection::Templates, 3, measured.templates, 2 * KIB),
        (Collection::CustomAgents, 1, measured.custom_agents, KIB),
        (Collection::Recipes, 10, measured.recipes, KIB),
        // The container recipes at each host, and the sandbox recipe at the account. The managed one can run at
        // either, so the helm leaves it out while none of those places is usable. The measurement counts it.
        (
            Collection::RecipePlaces,
            8 * 13 + 1,
            measured.recipe_places,
            2 * (9 * 13 + 2) * KIB + KIB,
        ),
    ] {
        let state = collections
            .iter()
            .find(|state| state.collection == collection)
            .expect("a pushed collection");
        assert_eq!(state.entries.len(), entries, "premise: {collection:?}");
        let mut state = serde_json::to_value(state).unwrap();
        if collection == Collection::Hosts {
            // The state of a connected host's open tunnels is text a running helm adds, which the measurement leaves to
            // the other half of the app's limit on purpose (`pushed_bytes`). Whether it is in the first snapshot
            // depends only on how fast the hosts connect, so it is taken out here.
            for host in state["entries"].as_array_mut().expect("entries") {
                host["value"]["tunnels"] = serde_json::Value::Null;
            }
        }
        let sent = serde_json::to_vec(&state).unwrap().len() as u64;
        assert!(
            measured >= sent,
            "{collection:?}: measured {measured} bytes for {sent} sent"
        );
        assert!(
            measured < 2 * sent + allowance,
            "{collection:?}: the bound is loose, {measured} bytes for {sent} sent"
        );
    }
}
