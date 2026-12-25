//! Real loopback sockets through the production supervisor connection. These
//! tests keep requests open while waiting for replies, so filling a file-size
//! frame or treating TCP EOF as a required request delimiter cannot pass.

use crate::harness::*;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio::time::timeout;

/// Read exactly the HTTP header boundary without swallowing the first
/// websocket frame. The cap and deadline retain bounded evidence on failure.
async fn headers(socket: &mut TcpStream) -> Vec<u8> {
    timeout(Duration::from_secs(10), async {
        let mut header = Vec::new();
        while !header.ends_with(b"\r\n\r\n") {
            assert!(header.len() < 8192, "fixture HTTP header exceeded its cap");
            let mut byte = [0];
            socket
                .read_exact(&mut byte)
                .await
                .expect("peer closed before header boundary");
            header.extend(byte);
        }
        header
    })
    .await
    .expect("live TCP peer did not complete its HTTP header")
}

/// Listen on an owned random port, with one accepted socket routed through
/// the production client. JoinSet cancels socket tasks if an assertion panics.
async fn forwarded_listener(
    tasks: &mut JoinSet<()>,
    client: Arc<SupervisorClient>,
    session: String,
    address: Option<IpAddr>,
    port: u16,
) -> SocketAddr {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let local = listener.local_addr().unwrap();
    assert!(local.ip().is_loopback() && local.port() != 0);
    tasks.spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        client
            .relay_tcp(&session, address, port, socket)
            .await
            .unwrap();
    });
    local
}

/// Join only owned tasks and retain their panic diagnostics. A stalled socket
/// fails within the test's observation budget rather than hanging the suite.
async fn finish(tasks: &mut JoinSet<()>) {
    timeout(Duration::from_secs(10), async {
        while let Some(result) = tasks.join_next().await {
            result.expect("owned relay/socket fixture task failed");
        }
    })
    .await
    .expect("owned relay/socket tasks did not terminate");
}

/// A short GET must reach a real HTTP server before either side closes its
/// request stream. The HTTP client parses the reply through the same channel.
#[farhelm_testtrace::test]
async fn short_http_request_receives_response_without_half_closing() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let remote = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = remote.local_addr().unwrap().port();
    let mut tasks = JoinSet::new();
    tasks.spawn(async move {
        let (mut socket, _) = remote.accept().await.unwrap();
        assert!(
            headers(&mut socket)
                .await
                .starts_with(b"GET /through-relay HTTP/1.1\r\n")
        );
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello")
            .await
            .unwrap();
    });
    let local = forwarded_listener(&mut tasks, Arc::clone(&h.client), session.id, None, port).await;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap();
    let response = client
        .get(format!("http://{local}/through-relay"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    assert_eq!(response.text().await.unwrap(), "hello");
    finish(&mut tasks).await;
}

/// A valid websocket handshake and masked text exchange use a server bound
/// only to ::1. Failure of IPv4 on the exact chosen port establishes that
/// success came from the supervisor's fallback, not a second IPv4 listener.
#[farhelm_testtrace::test]
async fn websocket_round_trip_uses_ipv6_loopback_fallback() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let remote = TcpListener::bind((Ipv6Addr::LOCALHOST, 0)).await.unwrap();
    let remote_address = remote.local_addr().unwrap();
    assert_eq!(remote_address.ip(), IpAddr::V6(Ipv6Addr::LOCALHOST));
    assert!(
        TcpStream::connect((Ipv4Addr::LOCALHOST, remote_address.port()))
            .await
            .is_err(),
        "the IPv6-only fixture unexpectedly has an IPv4 listener"
    );
    let mut tasks = JoinSet::new();
    tasks.spawn(async move {
        let (mut socket, _) = remote.accept().await.unwrap();
        let request = headers(&mut socket).await;
        assert!(request.starts_with(b"GET /socket HTTP/1.1\r\n"));
        assert!(String::from_utf8_lossy(&request).contains("Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ=="));
        // RFC 6455's published key/accept pair avoids a second websocket
        // dependency. This fixture speaks a real masked client text frame.
        socket.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n\r\n").await.unwrap();
        let mut frame = [0; 11];
        socket.read_exact(&mut frame).await.unwrap();
        assert_eq!(&frame[..6], &[0x81, 0x85, 1, 2, 3, 4]);
        let decoded: Vec<u8> = frame[6..].iter().enumerate().map(|(i, byte)| byte ^ frame[2 + i % 4]).collect();
        assert_eq!(decoded, b"hello");
        socket.write_all(b"\x81\x05hello").await.unwrap();
    });
    let local = forwarded_listener(
        &mut tasks,
        Arc::clone(&h.client),
        session.id,
        None,
        remote_address.port(),
    )
    .await;
    let mut socket = TcpStream::connect(local).await.unwrap();
    socket.write_all(b"GET /socket HTTP/1.1\r\nHost: relay\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n").await.unwrap();
    assert!(
        headers(&mut socket)
            .await
            .starts_with(b"HTTP/1.1 101 Switching Protocols\r\n")
    );
    socket
        .write_all(&[
            0x81,
            0x85,
            1,
            2,
            3,
            4,
            b'h' ^ 1,
            b'e' ^ 2,
            b'l' ^ 3,
            b'l' ^ 4,
            b'o' ^ 1,
        ])
        .await
        .unwrap();
    let mut frame = [0; 7];
    timeout(Duration::from_secs(10), socket.read_exact(&mut frame))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&frame, b"\x81\x05hello");
    drop(socket);
    finish(&mut tasks).await;
}

/// Both directions exceed the initial credit window. A reader and writer run
/// concurrently at each socket, so a stopped direction cannot hide behind
/// buffering an entire test payload in the protocol demultiplexer.
#[farhelm_testtrace::test]
async fn bidirectional_tcp_bytes_cross_more_than_one_credit_window() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let remote = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = remote.local_addr().unwrap().port();
    let size = farhelm_proto::UPLOAD_WINDOW_BYTES as usize + 12345;
    let mut tasks = JoinSet::new();
    tasks.spawn(async move {
        let (mut socket, _) = remote.accept().await.unwrap();
        let (mut read, mut write) = socket.split();
        let mut received = vec![0; size];
        let reply = vec![0x42; size];
        tokio::try_join!(read.read_exact(&mut received), write.write_all(&reply)).unwrap();
        assert_eq!(received, vec![0x41; size]);
        // A final byte proves the server read all forward bytes before EOF.
        write.write_all(b"!").await.unwrap();
    });
    let local = forwarded_listener(
        &mut tasks,
        Arc::clone(&h.client),
        session.id,
        Some(IpAddr::V4(Ipv4Addr::LOCALHOST)),
        port,
    )
    .await;
    let mut socket = TcpStream::connect(local).await.unwrap();
    timeout(Duration::from_secs(15), async {
        let (mut read, mut write) = socket.split();
        let payload = vec![0x41; size];
        let mut received = vec![0; size];
        tokio::try_join!(read.read_exact(&mut received), write.write_all(&payload)).unwrap();
        assert_eq!(received, vec![0x42; size]);
        let mut confirmation = [0];
        read.read_exact(&mut confirmation).await.unwrap();
        assert_eq!(confirmation, [b'!']);
    })
    .await
    .expect("bidirectional credit windows did not advance");
    drop(socket);
    finish(&mut tasks).await;
}

/// Target validation happens on the supervisor, even for a peer bypassing
/// the helm API. Refusals preserve request correlation and leave other
/// operations on the same multiplexed connection usable.
#[farhelm_testtrace::test]
async fn supervisor_refuses_non_loopback_zero_port_and_missing_session() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;
    for (req_id, session_id, address, port, expected) in [
        (
            1,
            session.id.as_str(),
            Some(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1))),
            1234,
            ErrorKind::InvalidRequest,
        ),
        (2, session.id.as_str(), None, 0, ErrorKind::InvalidRequest),
        (3, "missing-session", None, 1234, ErrorKind::NotFound),
    ] {
        peer.control(&ControlMsg::BeginTcpRelay {
            req_id,
            session_id: session_id.into(),
            channel: req_id as u32,
            address,
            port,
        })
        .await;
        assert!(matches!(peer.next_control(5).await, ControlMsg::Error {
            req_id: id, kind, ..
        } if id == req_id && kind == expected));
    }
    peer.control(&ControlMsg::ListSessions { req_id: 4 }).await;
    assert!(
        matches!(peer.next_control(5).await, ControlMsg::SessionList { req_id: 4, sessions, .. }
        if sessions.iter().any(|row| row.id == session.id))
    );
}

/// Cancellation closes the actual host socket. Its id remains reserved for
/// every channel type, because data already queued before close can outlive
/// the task which produced it. Late data is discarded without becoming input.
///
/// Each refusal has to name the relay. The error kind alone doesn't show
/// that the reservation held: without it, the missing download file is an
/// invalid request too, and that failed download then reserves the channel
/// against the requests after it.
#[farhelm_testtrace::test]
async fn cancelled_tcp_channel_cannot_become_a_file_or_terminal_stream() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let remote = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = remote.local_addr().unwrap().port();
    let mut peer = RawPeer::connect(&h.sup).await;
    peer.control(&ControlMsg::BeginTcpRelay {
        req_id: 1,
        session_id: session.id.clone(),
        channel: 7,
        address: None,
        port,
    })
    .await;
    assert!(matches!(
        peer.next_control(5).await,
        ControlMsg::TcpRelayStarted {
            req_id: 1,
            channel: 7
        }
    ));
    let (mut socket, _) = timeout(Duration::from_secs(5), remote.accept())
        .await
        .unwrap()
        .unwrap();
    peer.control(&ControlMsg::CloseTcpRelay { channel: 7 })
        .await;
    let mut byte = [0];
    assert_eq!(
        timeout(Duration::from_secs(5), socket.read(&mut byte))
            .await
            .unwrap()
            .unwrap(),
        0
    );
    peer.data(7, b"late data".to_vec()).await;
    for request in [
        ControlMsg::BeginTcpRelay {
            req_id: 2,
            session_id: session.id.clone(),
            channel: 7,
            address: None,
            port,
        },
        ControlMsg::BeginDownload {
            req_id: 3,
            session_id: session.id.clone(),
            path: "unused".into(),
            channel: 7,
        },
        ControlMsg::BeginUpload {
            req_id: 4,
            session_id: session.id.clone(),
            filename: "unused".into(),
            size: 0,
            channel: 7,
        },
        ControlMsg::Attach {
            req_id: 5,
            session_id: session.id.clone(),
            channel: 7,
            cols: 80,
            rows: 24,
            terminal: TerminalSelector::Agent,
            lease: "".into(),
            if_unowned: false,
            stream: farhelm_proto::StreamKind::Grid,
        },
    ] {
        let req_id = request.request_req_id().unwrap();
        peer.control(&request).await;
        let reply = peer.next_control(5).await;
        assert!(
            matches!(&reply, ControlMsg::Error {
                req_id: id, kind: ErrorKind::InvalidRequest, message, ..
            } if *id == req_id && message.contains("TCP relay")),
            "{request:?} must be refused for the relay's reservation, got: {reply:?}"
        );
    }
    peer.control(&ControlMsg::ListSessions { req_id: 6 }).await;
    assert!(matches!(
        peer.next_control(5).await,
        ControlMsg::SessionList { req_id: 6, .. }
    ));
}

// Outbound tunnels on an ordinary SSH host.

/// Give the helm a recorded identity that the real supervisor won't report.
/// This puts adoption on the real SSH path without having to kill a supervisor
/// and replace its database under a running helm.
async fn register_old_install(state: &std::path::Path, remote: &std::path::Path) -> i64 {
    use farhelm_helm::store::{DialedAs, HelmStore};
    use std::os::unix::fs::{PermissionsExt, symlink};

    // Record the actual watchdog arguments before handing the connection
    // to the built binary. A symlink keeps the build path out of shell code.
    let proxy = state.join("proxy");
    symlink(farhelm_bin(), state.join("proxy.bin")).unwrap();
    std::fs::write(
        &proxy,
        r#"#!/bin/sh
printf '%s\n' "$*" >> "$0.log" || exit 1
exec "$0.bin" "$@"
"#,
    )
    .unwrap();
    std::fs::set_permissions(&proxy, std::fs::Permissions::from_mode(0o700)).unwrap();
    let store = HelmStore::open(&state.join("helm.db")).await.unwrap();
    let id = store
        .add_ssh_host(
            "localhost",
            Some(proxy.to_str().unwrap()),
            Some(remote.to_str().unwrap()),
        )
        .await
        .unwrap();
    let row = store
        .list_hosts()
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == id)
        .unwrap();
    store
        .record_first_contact(id, &DialedAs::of(&row), "old-install")
        .await
        .unwrap();
    id
}

/// Wait for the host and its live lease together. The saved list alone can
/// already reflect a new configuration while the old connection retires.
async fn wait_for_ssh_host(
    helm: &EmbeddedHelm,
    id: i64,
    what: &str,
    ready: impl Fn(&serde_json::Value) -> bool,
) -> serde_json::Value {
    let client = helm.client();
    let url = format!("{}/api/hosts", helm.base);
    wait_for_listing_with(
        || async {
            let listing = get_json(&client, &url).await;
            Ok(listing["hosts"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == id)
                .expect("registered SSH host")
                .clone())
        },
        REAL_STACK_SETTLE.as_secs(),
        what,
        ready,
    )
    .await
}

/// Send the identity the editor opened on, which can be stale after adoption.
async fn save_tunnels(
    helm: &EmbeddedHelm,
    id: i64,
    identity: &str,
    tunnels: &[farhelm_proto::recipes::Tunnel],
    expected: reqwest::StatusCode,
) {
    use farhelm_proto::ui_channel::{ApiPath, SaveHostTunnels};
    let path = ApiPath::api(&["hosts", &id.to_string(), "tunnels"]).unwrap();
    let response = helm
        .client()
        .put(format!("{}{}", helm.base, path.as_str()))
        .timeout(REAL_STACK_SETTLE)
        .json(&SaveHostTunnels {
            expected_identity: Some(identity.into()),
            tunnels: tunnels.to_vec(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(
        response.status(),
        expected,
        "{}",
        response.text().await.unwrap()
    );
}

/// A new install must never inherit access to local services. Once granted
/// afresh, that access belongs to the supervisor connection.
/// A no-op save keeps even an accepted stream alive, and clearing the list
/// closes both the stream and listener. The stdio process tests exercise
/// expiry itself with a shorter budget. Here every production dial must
/// select 120 seconds, with and without mappings (R-D7275).
#[farhelm_testtrace::test]
async fn ssh_host_tunnels_follow_identity_and_the_live_connection() {
    use reqwest::StatusCode;
    use serde_json::json;

    if !crate::host_connection::self_ssh_available().await {
        eprintln!(
            "SKIPPED ssh_host_tunnels_follow_identity_and_the_live_connection: passwordless ssh localhost unavailable"
        );
        return;
    }
    let _slot = SLOTS.acquire().await.unwrap();
    let state = farhelm_teststate::tempdir().unwrap();
    let remote = supervisor_process().await;
    wait_for_supervisor_ready(remote.state.path()).await;
    let id = register_old_install(state.path(), remote.state.path()).await;
    let helm = start_helm(state.path()).await;
    let dials = || std::fs::read_to_string(state.path().join("proxy.log")).unwrap();
    let command = format!(
        "internal stdio --state-dir {} --stdin-idle-limit-secs 120",
        remote.state.path().display()
    );
    // A dial that leaves the deadline out would show as another line.
    let count_dials = || {
        let log = dials();
        assert!(log.lines().all(|line| line == command), "{log}");
        log.lines().count()
    };
    let mismatch = wait_for_ssh_host(&helm, id, "install mismatch", |row| {
        row["state"]["phase"] == "identity-mismatch"
    })
    .await;
    assert_eq!(mismatch["identity"], "old-install");
    let identity = mismatch["state"]["reported"].as_str().unwrap();
    assert_ne!(identity, "old-install");
    assert!(count_dials() > 0);

    // Keep the port reserved through adoption. Only the fresh grant is
    // supposed to need it, and an early claim would show up as a failure.
    let service = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let reservation = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let address = reservation.local_addr().unwrap();
    let mappings = [farhelm_proto::recipes::Tunnel {
        sandbox_port: address.port(),
        host: Ipv4Addr::LOCALHOST.to_string(),
        port: service.local_addr().unwrap().port(),
    }];
    save_tunnels(&helm, id, "old-install", &mappings, StatusCode::OK).await;
    let frozen = wait_for_ssh_host(&helm, id, "saved while frozen", |row| {
        row["outbound_tunnels"] == json!(mappings)
    })
    .await;
    assert_eq!(frozen["state"]["phase"], "identity-mismatch");
    assert!(frozen["tunnels"].is_null());

    let (status, body) = timeout(
        REAL_STACK_SETTLE,
        post(
            &helm.client(),
            &format!("{}/api/hosts/{id}/adopt", helm.base),
            json!({"reported": identity}),
        ),
    )
    .await
    .unwrap();
    assert_eq!(status, StatusCode::OK, "{body}");
    let adopted = wait_for_ssh_host(&helm, id, "connected after adoption", |row| {
        row["state"]["phase"] == "connected" && row["identity"] == identity
    })
    .await;
    assert_eq!(adopted["outbound_tunnels"], json!([]));
    assert!(adopted["tunnels"].is_null());
    let without_tunnels = count_dials();
    save_tunnels(&helm, id, "old-install", &mappings, StatusCode::CONFLICT).await;
    let unchanged = wait_for_ssh_host(&helm, id, "host after refused save", |_| true).await;
    assert_eq!(unchanged["outbound_tunnels"], json!([]));

    drop(reservation);
    save_tunnels(&helm, id, identity, &mappings, StatusCode::OK).await;
    let active = wait_for_ssh_host(&helm, id, "outbound tunnel up", |row| {
        row["state"]["phase"] == "connected" && row["tunnels"]["state"]["phase"] == "up"
    })
    .await;
    assert_eq!(active["outbound_tunnels"], json!(mappings));
    assert_eq!(active["tunnels"]["tunnels"], json!(mappings));
    let with_tunnels = count_dials();
    assert!(
        with_tunnels > without_tunnels,
        "a changed list reconnects the host"
    );

    // A fresh connect after the second save could hide a reconnect. Use
    // the same pair of sockets for both halves of the exchange.
    let (mut caller, mut target) = timeout(Duration::from_secs(10), async {
        let mut caller = TcpStream::connect(address).await.unwrap();
        let (mut target, _) = service.accept().await.unwrap();
        caller.write_all(b"ping").await.unwrap();
        let mut bytes = [0; 4];
        target.read_exact(&mut bytes).await.unwrap();
        assert_eq!(&bytes, b"ping");
        (caller, target)
    })
    .await
    .expect("remote listener did not relay to the local service");
    save_tunnels(&helm, id, identity, &mappings, StatusCode::OK).await;
    timeout(Duration::from_secs(10), async {
        target.write_all(b"pong").await.unwrap();
        let mut bytes = [0; 4];
        caller.read_exact(&mut bytes).await.unwrap();
        assert_eq!(&bytes, b"pong");
    })
    .await
    .expect("accepted stream stalled after a no-op save");
    assert_eq!(count_dials(), with_tunnels);

    save_tunnels(&helm, id, identity, &[], StatusCode::OK).await;
    let cleared = wait_for_ssh_host(&helm, id, "reconnected without tunnels", |row| {
        row["state"]["phase"] == "connected" && count_dials() > with_tunnels
    })
    .await;
    assert_eq!(cleared["outbound_tunnels"], json!([]));
    assert!(cleared["tunnels"].is_null());
    timeout(Duration::from_secs(10), async {
        assert_eq!(caller.read(&mut [0]).await.unwrap(), 0);
        assert_eq!(target.read(&mut [0]).await.unwrap(), 0);
        assert_eq!(
            TcpStream::connect(address).await.unwrap_err().kind(),
            io::ErrorKind::ConnectionRefused
        );
    })
    .await
    .expect("clearing tunnels left an accepted relay open");
}
