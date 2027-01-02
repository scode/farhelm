//! The shipped `farhelm agent` commands, answered by a real helm through
//! the real assembly — a supervisor process, the helm run through the helm
//! library's embedded entry, the one the desktop app starts its helm with
//! (in the test process, without the app's link opener, Downloads or payload
//! directory), a real socket, and no terminal open on the asking session.
//!
//! # What this covers that nothing else can
//!
//! Every other test of the agent relay bypasses at least one of the seams
//! that make the feature work in production. `farhelm-helm`'s
//! `agent_requests` tests call the production handler directly with an
//! origin the test built. Its `client` tests construct the handler slot
//! themselves. The supervisor's relay tests (`agent_relay`, next door)
//! install a scripted handler. The process-level CLI tests
//! (`tests/agent_cli.rs`) answer the built command from a mock supervisor.
//!
//! So the STARTUP wiring — the helm installing `HelmAgentRequests` into
//! its connection manager, the manager handing that slot to every
//! connection it dials, and each connection minting the `AgentOrigin` from
//! its own host id and connection id — is exercised by none of them.
//! Delete the installation, reorder it past the manager's start, or build
//! the origin from the wrong host, and every existing test stays green
//! while every shipped `farhelm agent` command fails or marks the wrong
//! row as the asker's own.
//!
//! The ordinary cases start the products (the
//! helm through `run_embedded`, whose startup sequence is the one the
//! desktop app's helm runs), creates
//! a session (or two) through the helm's own API, and runs the built
//! `farhelm agent` commands as child processes carrying only the credentials a real session's agent is
//! given — both the two read-only listings (`hosts`/`sessions`) and, in
//! this file's second test, the three lifecycle verbs
//! (`rename`/`stop`), each verified against the real,
//! post-mutation state the desktop app's own REST call would see. The
//! upgrade cases restore previous releases' launches before starting the
//! same real stack on that state. Grok's old type is decode-only, so that
//! case restores it on disk between supervisors.
//!
//! # Why no terminal is opened on the asking session
//!
//! The supervisor forwards an upcall to the newest connection that
//! declared itself the owning helm (`service::agent_relay`), whatever is on
//! screen. Until protocol 73 it asked the connection holding a terminal
//! attachment to the asking session instead, and these tests opened one
//! (and retried their first command until the attachment had landed). They
//! now leave none open during the relay, so every command here is also a real-stack check that an
//! agent in a session nobody is looking at gets answered. No readiness wait
//! is needed after the asking session is created through the helm's own
//! API or seen live in its listing after adoption. Both travel on the
//! helm's host connection, so that connection has declared itself and
//! registered before any agent command runs.

use crate::harness::*;
use crate::structured_launches::{fake_harness, observed_argv_in_state};
use farhelm_proto::{
    LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection, STOP_ANNOTATION, SessionInfo,
    SessionStatus,
};

/// Convert a fixture's full REST identity only at a supervisor, store or terminal boundary.
/// These callers already know the owning supervisor; bare input is a fixture bug, not a lookup hint.
pub(crate) fn bare_session_id(reference: &str) -> String {
    reference
        .parse::<farhelm_proto::SessionRef>()
        .expect("the helm returned a full session reference")
        .bare_id()
        .to_string()
}

/// Hold one authenticated GUI channel for as long as the guard lives.
///
/// Hand-rolled down to the upgrade request because no WebSocket client is a
/// dependency of this test crate and these tests need little from one: that
/// the upgrade SUCCEEDS, and that the channel stays up. The UI channel holds
/// the helm's seat, which is what establishes the approval-window premise (a
/// card needs a connected GUI); routing does not depend on any GUI channel.
/// The credential rides `Sec-WebSocket-Protocol` rather than a header
/// because a WebSocket handshake from a browser could not set headers, and
/// the helm authenticates every UI socket that way (`farhelm-helm`'s `auth`).
///
/// The helm closes a UI channel that sends nothing for about a minute (a real
/// GUI heartbeats every 5 seconds), which would give the seat up mid-test, so
/// the guard's task sends a heartbeat every few seconds and reads and discards
/// everything the helm sends (snapshots, changes, pongs), so that the helm's
/// writes never stall on a full socket.
async fn hold_gui_socket(helm: &EmbeddedHelm, secret: &str, path: &str) -> GuiSocket {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let addr = helm.addr();
    let mut stream = tokio::net::TcpStream::connect(addr)
        .await
        .expect("connect to the helm");
    // A fixed key is fine: the accept hash defends against caching proxies,
    // and nothing here verifies it.
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: Upgrade\r\n\
         Upgrade: websocket\r\nSec-WebSocket-Version: 13\r\n\
         Sec-WebSocket-Key: AAAAAAAAAAAAAAAAAAAAAA==\r\n\
         Sec-WebSocket-Protocol: farhelm, farhelm-device-{secret}\r\n\r\n"
    );
    stream
        .write_all(request.as_bytes())
        .await
        .expect("send the upgrade request");
    // Read exactly to the end of the response headers, leaving anything
    // that followed them in the socket.
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        let n = stream
            .read(&mut byte)
            .await
            .expect("read the upgrade response");
        assert!(n > 0, "the helm closed during the WebSocket upgrade");
        head.push(byte[0]);
    }
    let response = String::from_utf8_lossy(&head).into_owned();
    assert!(
        response.starts_with("HTTP/1.1 101"),
        "the GUI upgrade for {path} was refused: {response}"
    );
    GuiSocket(tokio::spawn(heartbeat(stream)))
}

/// A held GUI channel; dropping it closes the channel and gives the seat up.
struct GuiSocket(tokio::task::JoinHandle<()>);

impl Drop for GuiSocket {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// How often the held channel sends a heartbeat: well inside the helm's
/// one-minute silence close, like a real GUI's 5 seconds.
const GUI_HEARTBEAT: std::time::Duration = std::time::Duration::from_secs(5);

/// Keep a held GUI channel alive until the helm closes it: send a heartbeat
/// (`{"type":"ping"}`, answered by a pong nobody reads) every
/// [`GUI_HEARTBEAT`], and drain whatever the helm sends.
async fn heartbeat(stream: tokio::net::TcpStream) {
    use tokio::io::AsyncWriteExt;

    let (mut read, mut write) = stream.into_split();
    let drain = async move {
        let _ = tokio::io::copy(&mut read, &mut tokio::io::sink()).await;
    };
    let beat = async move {
        for n in 0u64.. {
            let ping = format!(r#"{{"type":"ping","n":{n}}}"#);
            if write.write_all(&client_text_frame(&ping)).await.is_err() {
                return;
            }
            // sleep-ok: the held channel's heartbeat interval, standing in for a real GUI's.
            tokio::time::sleep(GUI_HEARTBEAT).await;
        }
    };
    tokio::select! {
        () = drain => {}
        () = beat => {}
    }
}

/// One WebSocket text frame as a client must send it: masked, here with an
/// all-zero mask, which is valid and leaves the payload as it is. Heartbeats
/// are short, so the one-byte length form always fits.
fn client_text_frame(text: &str) -> Vec<u8> {
    let len = u8::try_from(text.len())
        .ok()
        .filter(|len| *len < 126)
        .expect("a heartbeat fits the short frame form");
    let mut frame = vec![0x81, 0x80 | len, 0, 0, 0, 0];
    frame.extend_from_slice(text.as_bytes());
    frame
}

/// Read one session's credential out of the supervisor's own store.
///
/// This is the credential the supervisor injects into the agent's
/// environment at launch (`launch::SESSION_TOKEN_ENV_VAR`), and reading it
/// from the store is how a test can hand it to a child process without
/// racing the launch shim, which consumes and deletes its spec file as soon
/// as it has read it.
///
/// `session` is the full REST reference; the credential store remains supervisor-local.
/// Polled rather than read once: the store is a live database another
/// process is writing, and a create that has returned over HTTP may still
/// be a moment away from being readable by a second connection.
pub(crate) async fn session_token(state_dir: &std::path::Path, session: &str) -> String {
    let session = bare_session_id(session);
    let deadline = tokio::time::Instant::now() + REAL_STACK_SETTLE;
    loop {
        if let Ok(store) = SessionStore::open(&state_dir.join("supervisor.db"), false).await
            && let Ok(Some(token)) = store.session_token(&session).await
        {
            return token;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the supervisor never published a credential for session {session}"
        );
        // sleep-ok: poll the session's stored credential, checking the deadline between reads.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Spawn one built `farhelm agent <verb...>` as an agent inside `session`
/// would, and hand back its raw output without judging success.
///
/// Refusal tests need a failed command's stderr rather than
/// [`agent_command_args`]'s success-or-panic contract. The shared builder
/// also supplies the deadline-bounded rename probe, so every path uses
/// the same identity and the three environment variables injected by the
/// production launch shim. The supplied full reference is stripped for that
/// child credential; public verb targets in `args` remain full. Only the child
/// environment is changed.
///
/// Takes a whole ARGV slice rather than a single verb word, because the
/// lifecycle verbs need two or three elements (a title positional, a
/// `--session` flag and its value) while the two read-only verbs need one.
/// A single-verb wrapper would cover only the shorter half and be exactly
/// as long as the slice literal it replaced.
pub(crate) async fn spawn_agent_command_args(
    args: &[&str],
    session: &str,
    token: &str,
    socket: &std::path::Path,
) -> std::process::Output {
    tokio::process::Command::from(agent_command_builder(args, session, token, socket))
        .output()
        .await
        .expect("run the agent command")
}

/// Build the same authenticated child for ordinary invocations and bounded probes.
/// Keeping launch inputs shared prevents readiness retries from exercising a
/// different agent identity or environment than the command being tested.
fn agent_command_builder(
    args: &[&str],
    session: &str,
    token: &str,
    socket: &std::path::Path,
) -> std::process::Command {
    let mut command = session_command(session, token, socket);
    command.arg("agent").args(args);
    command
}

/// `spawn` and `agent` authenticate with the same session-local credentials.
/// Only the child sees the supervisor's socket and the bare session id.
fn session_command(session: &str, token: &str, socket: &std::path::Path) -> std::process::Command {
    let mut command = std::process::Command::new(farhelm_bin());
    command
        .env(
            farhelm_supervisor::launch::SESSION_ID_ENV_VAR,
            bare_session_id(session),
        )
        .env(farhelm_supervisor::launch::SESSION_TOKEN_ENV_VAR, token)
        .env(farhelm_supervisor::launch::SUPERVISOR_SOCK_ENV_VAR, socket);
    command
}

/// Observe the real approval table while the owned command is still waiting.
///
/// A command that exits without a card is a fixture failure, not a successful
/// wait. Keep the command and GUI alive through the caller's card assertions
/// so those assertions describe an approval that can still be answered. The
/// deadline bounds each HTTP response and its body too, as in
/// `await_local_host`: a helm that stalls mid-reply fails here with this
/// helper's diagnostic instead of hanging until the outer runner kills the test.
async fn await_cli_approval(
    client: &reqwest::Client,
    base: &str,
    child: &mut tokio::process::Child,
    deadline: tokio::time::Instant,
) -> serde_json::Value {
    let mut last_cards = None;
    loop {
        assert!(
            tokio::time::Instant::now() < deadline,
            "live CLI never produced a card; last approvals (None means no response): {last_cards:?}"
        );
        let cards =
            tokio::time::timeout_at(deadline, get_json(client, &format!("{base}/api/approvals")))
                .await
                .unwrap_or_else(|_| {
                    let waiting = child.try_wait().expect("inspect the owned CLI").is_none();
                    panic!(
                        "approval poll exceeded the deadline before the helm answered; CLI still waiting: {waiting}; last approvals (None means no response): {last_cards:?}"
                    )
                });
        assert!(
            child.try_wait().expect("inspect the owned CLI").is_none(),
            "CLI ended before its approval appeared: {cards}"
        );
        if let Some(card) = cards["approvals"].as_array().unwrap().first() {
            return card.clone();
        }
        last_cards = Some(cards);
        // sleep-ok: poll the named approval-table oracle while checking the owned CLI's liveness.
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// The real host-add CLI waits through both relay hops and reports the
/// user's edited destination as accepted, never installed. Deny is a
/// nonzero declined result. Approval itself does not contact/install a host;
/// the ordinary GUI continuation is covered by the desktop app's end-to-end
/// smoke (its `farhelm agent host add` card step).
#[farhelm_testtrace::test]
async fn host_add_cli_reports_accepted_edited_destination_and_declined() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let supervisor = supervisor_process().await;
    let helm = start_helm(supervisor.state.path()).await;
    let secret = helm.secret.clone();
    let client = client_with_secret(&secret);
    await_local_host(&client, &helm.base).await;
    let work = farhelm_teststate::tempdir().unwrap();
    let (status, body) = post(&client, &format!("{}/api/sessions", helm.base),
        serde_json::json!({"cwd":work.path(), "command":{"command":fixture_cmd("fake-agent --script basic"), "yolo":false}, "title":"host add requester"})).await;
    assert!(status.is_success(), "create requester: {body}");
    let session: SessionInfo = serde_json::from_str(&body).unwrap();
    let _gui = hold_gui_socket(&helm, &secret, "/api/ui").await;
    let token = session_token(supervisor.state.path(), &session.id).await;
    let socket = supervisor.state.path().join("supervisor.sock");
    allow_agents_without_asking(&client, &helm.base).await;
    let before = get_json(&client, &format!("{}/api/hosts", helm.base)).await;
    for answer in ["allow", "deny"] {
        let mut command = tokio::process::Command::from(agent_command_builder(
            &["host", "add", "user@original.invalid", "--alias", "builder"],
            &session.id,
            &token,
            &socket,
        ));
        command
            .kill_on_drop(true)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        let mut child = command.spawn().unwrap();
        let deadline = tokio::time::Instant::now() + REAL_STACK_SETTLE;
        let card = await_cli_approval(&client, &helm.base, &mut child, deadline).await;
        assert_eq!(card["action"]["kind"], "host_add");
        assert_eq!(card["action"]["alias"], "builder");
        assert!(
            child.try_wait().unwrap().is_none(),
            "premise: CLI still held"
        );
        let body = if answer == "allow" {
            serde_json::json!({"answer":"allow", "host_add":{"destination":"user@approved.invalid", "tailscale":false}})
        } else {
            serde_json::json!({"answer":"deny"})
        };
        let (status, body) = post(
            &client,
            &format!(
                "{}/api/approvals/{}",
                helm.base,
                card["id"].as_str().unwrap()
            ),
            body,
        )
        .await;
        assert!(status.is_success(), "answer add: {body}");
        let output = tokio::time::timeout_at(deadline, child.wait_with_output())
            .await
            .unwrap()
            .unwrap();
        if answer == "allow" {
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            let text = String::from_utf8(output.stdout).unwrap();
            assert!(
                text.contains("accepted; Farhelm is adding \"user@approved.invalid\""),
                "{text}"
            );
            assert!(
                text.contains("not installed")
                    && text.contains("cancelled")
                    && text.contains("farhelm agent hosts"),
                "{text}"
            );
        } else {
            assert!(!output.status.success());
            assert!(String::from_utf8_lossy(&output.stderr).contains("declined"));
        }
        let after = get_json(&client, &format!("{}/api/hosts", helm.base)).await;
        assert_eq!(
            after["hosts"].as_array().unwrap().len(),
            before["hosts"].as_array().unwrap().len(),
            "approval alone performs no host installation or registration"
        );
        assert!(
            !after["hosts"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["destination"] == "user@approved.invalid"
                    || row["destination"] == "user@original.invalid")
        );
    }
}

/// The link CLI must wait for approval without fencing other commands from its session.
/// Exercise both relay hops and the shipped CLI's exit status: Allow succeeds; Deny,
/// the preapproved card's Dismiss (the same wire answer), and absence of a GUI fail.
#[farhelm_testtrace::test]
async fn browser_link_cli_waits_without_fencing_and_reports_each_answer() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let supervisor = supervisor_process().await;
    let helm = start_helm(supervisor.state.path()).await;
    let secret = helm.secret.clone();
    let client = client_with_secret(&secret);
    await_local_host(&client, &helm.base).await;
    let work = farhelm_teststate::tempdir().expect("link requester workdir");
    let (status, body) = post(
        &client,
        &format!("{}/api/sessions", helm.base),
        serde_json::json!({
            "cwd": work.path(),
            "command": {"command": fixture_cmd("fake-agent --script basic"), "yolo": false},
            "title": "link requester",
        }),
    )
    .await;
    assert!(status.is_success(), "session creation failed: {body}");
    let session: SessionInfo = serde_json::from_str(&body).unwrap();
    let token = session_token(supervisor.state.path(), &session.id).await;
    let socket = supervisor.state.path().join("supervisor.sock");
    let url = "https://example.test/path?full=1#part";
    let mut command = tokio::process::Command::from(agent_command_builder(
        &["open-url", "--", url],
        &session.id,
        &token,
        &socket,
    ));
    command.kill_on_drop(true);
    let refused = tokio::time::timeout(REAL_STACK_SETTLE, command.output())
        .await
        .unwrap()
        .unwrap();
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("no Farhelm window"));
    assert_eq!(
        get_json(&client, &format!("{}/api/approvals", helm.base)).await["approvals"],
        serde_json::json!([])
    );

    // The UI channel takes the helm's seat before it answers 101, so the
    // upgrade completing is enough for the approval premise.
    let _gui = hold_gui_socket(&helm, &secret, "/api/ui").await;
    let hosts = get_json(&client, &format!("{}/api/hosts", helm.base)).await;
    let host = hosts["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|h| h["kind"] == "local")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    for (answer, preapproved) in [("allow", false), ("deny", false), ("deny", true)] {
        if preapproved {
            let (status, body) = post(
                &client,
                &format!("{}/api/hosts/{host}/links-without-asking", helm.base),
                serde_json::json!({"allowed": true}),
            )
            .await;
            assert!(status.is_success(), "grant public links: {body}");
        }
        let mut command = tokio::process::Command::from(agent_command_builder(
            &["open-url", "--", url],
            &session.id,
            &token,
            &socket,
        ));
        command
            .kill_on_drop(true)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        let mut child = command.spawn().expect("spawn link CLI");
        let deadline = tokio::time::Instant::now() + REAL_STACK_SETTLE;
        let pending = await_cli_approval(&client, &helm.base, &mut child, deadline).await;
        assert_eq!(pending["action"]["url"], url);
        assert_eq!(pending["action"]["preapproved"], preapproved);
        assert!(
            child.try_wait().unwrap().is_none(),
            "premise: approval holds the CLI"
        );
        // Rename takes the per-session mutation lock. It must finish while the link
        // remains pending, which distinguishes a non-fencing request from a fast reply.
        allow_agents_without_asking(&client, &helm.base).await;
        let current = get_json(
            &client,
            &format!("{}/api/sessions/{}", helm.base, session.id),
        )
        .await;
        let expected_title = current["title"].as_str().unwrap();
        let rename = command_output_before_deadline(
            agent_command_builder(
                &[
                    "rename",
                    "--session",
                    &session.id,
                    "--expected-title",
                    expected_title,
                    "--",
                    "renamed while waiting",
                ],
                &session.id,
                &token,
                &socket,
            ),
            deadline,
        )
        .await
        .expect("rename blocked by a waiting link");
        assert!(
            rename.status.success(),
            "rename failed: {}",
            String::from_utf8_lossy(&rename.stderr)
        );
        assert!(
            child.try_wait().unwrap().is_none(),
            "rename must not settle the link"
        );
        let (status, body) = post(
            &client,
            &format!(
                "{}/api/approvals/{}",
                helm.base,
                pending["id"].as_str().unwrap()
            ),
            serde_json::json!({"answer": answer}),
        )
        .await;
        assert!(status.is_success(), "answer failed: {body}");
        let output = tokio::time::timeout_at(deadline, child.wait_with_output())
            .await
            .expect("answered CLI did not finish")
            .unwrap();
        assert_eq!(
            output.status.success(),
            answer == "allow",
            "stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        if answer == "deny" {
            assert!(
                String::from_utf8_lossy(&output.stderr).contains("declined"),
                "denial must preserve the helm's refusal: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}

/// Run one built `farhelm agent <verb...>` as an agent inside `session`
/// would, and return its stdout — the lifecycle verbs' extra positional and
/// `--session` arguments fit the same `args` slice `hosts`/`sessions` pass
/// as a single element.
pub(crate) async fn agent_command_args(
    args: &[&str],
    session: &str,
    token: &str,
    socket: &std::path::Path,
) -> String {
    let output = spawn_agent_command_args(args, session, token, socket).await;
    assert!(
        output.status.success(),
        "`farhelm agent {args:?}` failed ({}): {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("the command's stdout is UTF-8")
}

/// A command that declared Cursor can still raise the advisory YOLO warning.
/// Leave the fake agent's echo above its prompt where the footer reader looks,
/// so the next supervisor can sample it even if this one never did.
async fn saved_cursor_command(h: &Harness, cwd: &str) -> SessionInfo {
    let launch = declared_command(
        &fixture_cmd("fake-agent --script basic {farhelm_args}"),
        LaunchHarness::Cursor,
        None,
    );
    let command = h
        .client
        .create_session_with_extras(
            cwd,
            launch.clone(),
            Some("saved command".into()),
            80,
            ROWS,
            Default::default(),
        )
        .await
        .unwrap();
    assert_eq!(command.launch, launch);
    assert_eq!(command.launch.yolo(), Some(false));
    assert!(!command.screen_yolo);
    wait_for_agent_ready(h, &command.id).await;
    let (channel, _, mut stream) = h.client.attach_live(&command.id, 80, ROWS).await.unwrap();
    crate::structured_launches::assert_live_exchange(&h.client, channel, &mut stream, &command.id)
        .await;
    h.client
        .send_keys(channel, b"Run Everything\r".to_vec())
        .await;
    wait_for(
        &mut stream,
        &mut Vec::new(),
        &agent_echo("Run Everything"),
        20,
    )
    .await;
    command
}

/// Older rows omit permissions entirely. The wire round trip in the first
/// supervisor writes null for an absent choice. Restore the older spelling
/// while neither supervisor owns the store so adoption tests the disk reader too.
fn omit_saved_permission(state: &std::path::Path, session: &str) {
    let db = farhelm_supervisor::db::open_private_existing(
        &state.join("supervisor.db"),
        "saved Cursor launch",
    )
    .unwrap();
    assert_eq!(
        db.execute(
            "UPDATE sessions SET session_launch = json_remove(session_launch, '$.selection.permissions')
             WHERE id = ?1 AND json_type(session_launch, '$.selection.permissions') = 'null'",
            [session],
        ).unwrap(),
        1,
    );
}

/// Older instructions can still reach a running agent. Refuse with a remedy
/// even if a GUI is available and nobody answers its approval cards.
async fn assert_cli_refusal(
    state: &std::path::Path,
    session: &str,
    args: &[&str],
    reason: &str,
    remedy: &str,
) {
    let token = session_token(state, session).await;
    let mut command = session_command(session, &token, &state.join("supervisor.sock"));
    command.args(args);
    let output =
        command_output_before_deadline(command, tokio::time::Instant::now() + REAL_STACK_SETTLE)
            .await
            .expect("CLI child started before the deadline");
    let refusal = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success()
            && output.stdout.is_empty()
            && refusal.contains(reason)
            && refusal.contains(remedy),
        "{args:?}: {output:?}",
    );
}

/// Cursor has one refusal across all verbs. Grok's Restart refusal also
/// has to distinguish an unverified conversation from a retired choice.
async fn assert_cursor_cli_refusal(
    state: &std::path::Path,
    session: &str,
    args: &[&str],
    remedy: &str,
) {
    assert_cli_refusal(state, session, args, "Cursor is no longer offered", remedy).await;
}

/// An old helm could start either kind of Cursor session. After the supervisor
/// adopts their terminals, both must remain usable alongside unrelated rows.
/// The upgraded helm may neither copy these launches nor admit them afresh.
/// Only a replacement the user explicitly edits may remove the source.
#[farhelm_testtrace::test]
async fn retired_cursor_sessions_survive_adoption_without_permitting_new_launches() {
    use farhelm_proto::{AgentKind, RestartOffer, SessionLaunch, ui_channel::SessionList};
    use serde_json::json;

    let fixture = fake_harness();
    let cwd = fixture.work().to_str().unwrap();
    // The production supervisor must be able to adopt an unscoped launch.
    // Seed unscoped rows explicitly so their later deletion never depends
    // on a second systemd availability probe.
    let h = harness_with_seams(SupervisorTimeouts::default(), scopeless_seams()).await;
    let agent = crate::structured_launches::launch_saved_cursor(&h, &fixture).await;
    let command = saved_cursor_command(&h, cwd).await;
    let (ordinary, _work) = basic_session(&h).await;

    let Harness {
        client,
        sup,
        state,
        _slot,
    } = h;
    retire_supervisor(state.path(), sup, client).await;
    omit_saved_permission(state.path(), &agent.id);
    let supervisor = supervisor_process_on_state(
        state,
        [
            ("HOME", fixture.login_home_with_fake_path()),
            ("SHELL", fixture.bash_shell()),
        ],
    )
    .await;
    let state = supervisor.state.path();
    let helm = start_helm(state).await;
    let client = helm.client();
    await_local_host(&client, &helm.base).await;
    let sessions = format!("{}/api/sessions", helm.base);
    let listing = wait_for_listing_with(
        || async { Ok(serde_json::from_value(get_json(&client, &sessions).await)?) },
        45,
        "all three adopted terminals idle and the command's permission footer recognized",
        |list: &SessionList| {
            list.sessions.len() == 3
                && list
                    .sessions
                    .iter()
                    .all(|row| row.info.status == SessionStatus::Idle)
                && list
                    .sessions
                    .iter()
                    .any(|row| bare_session_id(&row.info.id) == command.id && row.info.screen_yolo)
        },
    )
    .await;
    let adopted = |id: &str| {
        &listing
            .sessions
            .iter()
            .find(|row| bare_session_id(&row.info.id) == id)
            .unwrap()
            .info
    };
    assert_eq!(adopted(&ordinary.id).launch, ordinary.launch);
    let asker = &adopted(&ordinary.id).id;
    let store = SessionStore::open(&state.join("supervisor.db"), false)
        .await
        .unwrap();
    let before = store.known_session_ids().await.unwrap();
    let history_url = format!(
        "{}/api/launch-history?host={}",
        helm.base, listing.sessions[0].host
    );
    let templates_url = format!("{}/api/templates", helm.base);
    let history = get_json(&client, &history_url).await;
    let templates = get_json(&client, &templates_url).await;
    let _gui = hold_gui_socket(&helm, &helm.secret, "/api/ui").await;

    for saved in [&agent, &command] {
        let source = adopted(&saved.id);
        assert_eq!(source.launch, saved.launch);
        assert_eq!(source.launch.agent_kind(), AgentKind::Generic);
        assert_eq!(source.restart_offer, RestartOffer::NoConversationReporting);
        assert_cursor_cli_refusal(
            state,
            asker,
            &[
                "agent",
                "restart",
                "--session",
                &source.id,
                "--stop-if-running",
            ],
            "another agent",
        )
        .await;
        assert_cursor_cli_refusal(
            state,
            &source.id,
            &[
                "agent",
                "clone",
                "--source-session",
                &source.id,
                "--host",
                "this machine",
            ],
            "Clone, which chooses a launch",
        )
        .await;
        assert_cursor_cli_refusal(
            state,
            &source.id,
            &["spawn", "--cwd", cwd, "--inherit-agent"],
            "--agent",
        )
        .await;
        for (verb, body) in [
            ("replace", json!({"confirm_yolo": true})),
            ("restart", json!({"stop_if_running": true})),
        ] {
            let url = format!("{sessions}/{}/{verb}", source.id);
            let (status, body) = post(&client, &url, body).await;
            assert!(
                status.is_client_error()
                    && body.contains("Cursor is no longer offered")
                    && body.contains("Replace with"),
                "{url}: {status} {body}"
            );
        }
        let live: SessionInfo =
            serde_json::from_value(get_json(&client, &format!("{sessions}/{}", source.id)).await)
                .unwrap();
        assert_eq!(live.launch, saved.launch);
        assert!(live.status.is_live());
    }

    // A caller can still name the retired type directly. A fresh intent key
    // must not bypass admission, and a declared command is subject to it too.
    for args in [
        &[
            "agent",
            "create",
            "--host",
            "this machine",
            "--cwd",
            cwd,
            "--agent",
            "cursor",
            "--idempotency-key",
            "cursor-attempt",
        ][..],
        &["spawn", "--cwd", cwd, "--agent", "cursor"],
    ] {
        assert_cursor_cli_refusal(state, asker, args, "agent type").await;
    }
    // An agent writing a template can change the field but cannot remove it.
    assert_cursor_cli_refusal(
        state,
        asker,
        &[
            "agent",
            "template",
            "create",
            "old-agent",
            "--agent",
            "cursor",
        ],
        "Choose another --agent",
    )
    .await;
    for body in [
        json!({"cwd": cwd, "launch": {"harness": "cursor"}, "confirm_yolo": true}),
        json!({"cwd": cwd, "command": {"agent": "cursor", "yolo": false,
            "command": "cursor-agent --model 'user choice' {farhelm_args}"}}),
    ] {
        let (status, body) = post(&client, &sessions, body).await;
        assert!(
            status.is_client_error() && body.contains("Cursor is no longer offered"),
            "{status}: {body}"
        );
    }
    assert_eq!(store.known_session_ids().await.unwrap(), before);
    assert_eq!(get_json(&client, &history_url).await, history);
    assert_eq!(get_json(&client, &templates_url).await, templates);
    let cards = get_json(&client, &format!("{}/api/approvals", helm.base)).await;
    assert_eq!(cards["approvals"], json!([]));

    // The old argv must still be in the terminal history and the same
    // generation must answer a fresh probe after all those refusals.
    let argv = observed_argv_in_state(state, &agent.id, 1).await;
    assert!(argv.contains("old-chat"), "{argv}");

    // The executable's name has no special meaning in a plain command, even
    // when its basename is `cursor-agent`. Generation two of this fixture
    // proves the edited command actually ran.
    // The command names the fixture's own `cursor-agent` by its absolute
    // path, as `launch_saved_cursor` does: a bare name is looked up on the
    // PATH the session's shell ends up with, which an inherited `BASH_ENV`
    // or a `cursor-agent` beside the farhelm binary can put ahead of the
    // fixture's wrapper, starting an installed Cursor instead of the fake.
    let source = adopted(&command.id);
    let program = fixture.cursor_program();
    let text = format!(
        "{} --model 'user choice'",
        shell_words::quote(program.to_str().unwrap())
    );
    let (status, body) = post(
        &client,
        &format!("{sessions}/{}/replace", source.id),
        json!({
            "with": {"cwd": cwd, "title": source.title, "cols": WIDE_COLS, "rows": ROWS,
                "command": {"command": &text, "yolo": false}}
        }),
    )
    .await;
    assert!(status.is_success(), "{body}");
    let replacement: SessionInfo = serde_json::from_str(&body).unwrap();
    assert_ne!(replacement.id, source.id);
    assert_eq!(replacement.title, source.title);
    assert_eq!(
        replacement.launch,
        SessionLaunch::plain_command(text.as_str())
    );
    assert!(!store.has_session_row(&command.id).await.unwrap());
    let argv = observed_argv_in_state(state, &bare_session_id(&replacement.id), 2).await;
    assert_eq!(
        shell_words::split(&argv).unwrap(),
        ["--model", "user choice"]
    );
}

/// Prepare three live terminals with the same executable and three
/// historical launches to restore between supervisors. Legacy rows have
/// only the integration kind, and an integrated legacy row requires a
/// resume template even though this release can't use it.
async fn saved_grok_sessions(
    h: &Harness,
    fixture: &crate::structured_launches::FakeHarness,
) -> Vec<SessionInfo> {
    use farhelm_proto::{AgentKind, SessionLaunch};
    use serde_json::json;

    let executable = fixture.grok_program();
    let program = shell_words::quote(executable.to_str().unwrap());
    let start = format!("{program} --no-leader --permission-mode auto");
    let authored = format!("SYNTHETIC_KEY=private-value {start}");
    let mut saved = Vec::new();
    for (invocation, launch) in [
        (
            &start,
            serde_json::from_value(json!({
                "kind": "agent", "selection": {"harness": "grok", "permissions": "guarded"},
                "start": [executable, "--no-leader", "--permission-mode", "auto", "{farhelm_args}"],
                "resume": [executable, "--no-leader", "--permission-mode", "auto",
                           "--resume", "{conversation}", "{farhelm_args}"],
            }))
            .unwrap(),
        ),
        (
            &authored,
            declared_command(
                &format!("{authored} {{farhelm_args}}"),
                LaunchHarness::Grok,
                Some(&format!(
                    "{authored} --resume {{conversation}} {{farhelm_args}}"
                )),
            ),
        ),
        (
            &start,
            SessionLaunch::Legacy {
                agent_kind: AgentKind::Grok,
                invocation: start.clone(),
                resume_template: Some(vec![
                    executable.to_str().unwrap().into(),
                    "--no-leader".into(),
                    "--permission-mode".into(),
                    "auto".into(),
                    "--resume".into(),
                    "{conversation}".into(),
                ]),
            },
        ),
    ] {
        let mut session = h
            .client
            .create_session_with_extras(
                fixture.work().to_str().unwrap(),
                SessionLaunch::plain_command(invocation),
                Some("saved".into()),
                WIDE_COLS,
                ROWS,
                Default::default(),
            )
            .await
            .unwrap();
        let argv =
            crate::structured_launches::observed_argv(h, &session.id, saved.len() as u32 + 1).await;
        assert_eq!(argv, "--no-leader --permission-mode auto");
        session.launch = launch;
        saved.push(session);
    }
    saved
}

/// Restore the pre-upgrade data only after the first supervisor has
/// released the state directory. The live hosts keep serving those IDs.
fn seed_grok_launches(state: &std::path::Path, saved: &[SessionInfo]) {
    let db = farhelm_supervisor::db::open_private_existing(
        &state.join("supervisor.db"),
        "saved Grok launches",
    )
    .unwrap();
    for session in saved {
        let launch = serde_json::to_string(&session.launch).unwrap();
        assert_eq!(
            db.execute(
                "UPDATE sessions SET session_launch = ?1 WHERE id = ?2",
                [&launch, &session.id]
            )
            .unwrap(),
            1
        );
    }
}

/// A registration predating the built-in is still distinct from it. A
/// template that chose old Grok also predates the switch and must remain
/// readable even though the current editor won't save it.
async fn seed_grok_catalog(state: &std::path::Path) {
    let path = state.join("helm.db");
    drop(farhelm_helm::store::HelmStore::open(&path).await.unwrap());
    let db = farhelm_supervisor::db::open_private_existing(&path, "saved Grok catalog").unwrap();
    db.execute_batch(r#"
        INSERT INTO custom_agents (id, spec_json, created_at, updated_at) VALUES
            ('grok-build', '{"id":"grok-build","display_name":"Earlier custom","command":"/bin/false",
             "supports_resumption":false,"supports_reporting":false}', 1, 1);
        INSERT INTO launch_templates (name, fields_json, updated_at) VALUES
            ('old', '{"kind":"agent","agent":"grok"}', 1),
            ('current', '{"kind":"agent","agent":"grok-build"}', 2);
    "#).unwrap();
}

/// Earlier instructions and stale clients can still ask for a retired
/// choice. Even with a GUI present for approvals, refuse copies before
/// asking and retain the original launch and terminal through the upgrade.
/// A choice made explicitly with the new CLI word must start the built-in
/// despite a registration with that ID.
#[farhelm_testtrace::test]
async fn grok_generations_survive_adoption_without_permitting_old_launches() {
    use farhelm_proto::{AgentKind, RestartOffer, ui_channel::SessionList};
    use serde_json::json;

    let fixture = fake_harness();
    let cwd = fixture.work().to_str().unwrap();
    let h = harness_with_seams(SupervisorTimeouts::default(), scopeless_seams()).await;
    let saved = saved_grok_sessions(&h, &fixture).await;
    let Harness {
        state,
        client,
        sup,
        _slot,
    } = h;
    retire_supervisor(state.path(), sup, client).await;
    seed_grok_launches(state.path(), &saved);
    seed_grok_catalog(state.path()).await;
    let supervisor = supervisor_process_on_state(state, fixture.grok_environment()).await;
    let state = supervisor.state.path();
    let helm = start_helm(state).await;
    let client = helm.client();
    await_local_host(&client, &helm.base).await;
    let sessions = format!("{}/api/sessions", helm.base);
    let listing = wait_for_listing_with(
        || async { Ok(serde_json::from_value(get_json(&client, &sessions).await)?) },
        45,
        "three adopted Grok terminals",
        |list: &SessionList| {
            list.sessions.len() == saved.len()
                && list.sessions.iter().all(|row| row.info.status.is_live())
        },
    )
    .await;
    let adopted = |id: &str| {
        &listing
            .sessions
            .iter()
            .find(|row| bare_session_id(&row.info.id) == id)
            .unwrap()
            .info
    };
    let asker = &adopted(&saved[2].id).id;
    let store = SessionStore::open(&state.join("supervisor.db"), false)
        .await
        .unwrap();
    let before = store.known_session_ids().await.unwrap();
    let _gui = hold_gui_socket(&helm, &helm.secret, "/api/ui").await;
    let retired = "Grok (old) is no longer offered";

    for (index, original) in saved.iter().enumerate() {
        let source = adopted(&original.id);
        assert_eq!(source.launch, original.launch);
        assert_eq!(source.launch.agent_kind(), AgentKind::Grok);
        assert!(source.launch.has_resume());
        assert_eq!(source.restart_offer, RestartOffer::NotCaptured);
        let generation = store
            .session(&original.id)
            .await
            .unwrap()
            .unwrap()
            .generation;
        // Legacy already refuses copies for a different reason. Require
        // the retirement remedy specifically for selections and declarations.
        if source.launch.agent_type().is_some() {
            assert_cli_refusal(
                state,
                asker,
                &[
                    "agent",
                    "restart",
                    "--session",
                    &source.id,
                    "--stop-if-running",
                ],
                "Grok Build 2.x",
                "saved command and permissions",
            )
            .await;
            assert_cli_refusal(
                state,
                &source.id,
                &[
                    "agent",
                    "clone",
                    "--source-session",
                    &source.id,
                    "--host",
                    "this machine",
                ],
                retired,
                "Clone, which chooses a launch",
            )
            .await;
            assert_cli_refusal(
                state,
                &source.id,
                &["spawn", "--cwd", cwd, "--inherit-agent"],
                retired,
                "--agent",
            )
            .await;
            let url = format!("{sessions}/{}/replace", source.id);
            let (status, body) = post(&client, &url, json!({"confirm_yolo":true})).await;
            assert!(
                status.is_client_error() && body.contains(retired),
                "{url}: {status} {body}"
            );
        }

        // The edit and selector are valid for a new launch. Even a named
        // Restart must refuse the saved launch for compatibility before it
        // can stop the old agent, including one with only a legacy kind.
        let url = format!("{sessions}/{}/restart", source.id);
        for request in [
            json!({"stop_if_running": true}),
            json!({
                "stop_if_running": true,
                "with": {"harness": "grok-build"},
                "conversation": "32dd66fe-4d16-44be-9aef-781504c2191d"
            }),
        ] {
            let (status, body) = post(&client, &url, request).await;
            assert_eq!(status, reqwest::StatusCode::CONFLICT, "{url}: {body}");
            assert_eq!(body, farhelm_proto::OLD_GROK_RESTART_UNAVAILABLE, "{url}");
        }
        let row = store.session(&original.id).await.unwrap().unwrap();
        assert_eq!(row.generation, generation);
        assert_eq!(row.launch, original.launch);
        observed_argv_in_state(state, &original.id, index as u32 + 1).await;
    }

    // A later template would override the field, but the whole sequence
    // has to fail on the first unavailable choice.
    let templates_url = format!("{}/api/templates", helm.base);
    let templates = get_json(&client, &templates_url).await;
    assert_eq!(templates["templates"][1]["fields"]["agent"], "grok");
    for (args, remedy) in [
        (
            &[
                "agent",
                "create",
                "--host",
                "this machine",
                "--cwd",
                cwd,
                "--agent",
                "grok",
                "--idempotency-key",
                "old-key",
            ][..],
            "--agent grok-build",
        ),
        (
            &["spawn", "--cwd", cwd, "--agent", "grok"],
            "--agent grok-build",
        ),
        (
            &["agent", "template", "create", "retired", "--agent", "grok"],
            "Choose another --agent",
        ),
        (
            &[
                "agent",
                "create",
                "--host",
                "this machine",
                "--cwd",
                cwd,
                "--template",
                "old",
                "--template",
                "current",
            ],
            "agent",
        ),
    ] {
        assert_cli_refusal(state, asker, args, retired, remedy).await;
    }
    for body in [
        json!({"cwd":cwd, "launch":{"harness":"grok"}, "confirm_yolo":true}),
        json!({"cwd":cwd, "command":{"agent":"grok","command":"grok --no-leader {farhelm_args}","yolo":false}}),
    ] {
        let (status, body) = post(&client, &sessions, body).await;
        assert!(
            status.is_client_error() && body.contains(retired),
            "{status}: {body}"
        );
    }
    assert_eq!(store.known_session_ids().await.unwrap(), before);
    assert_eq!(get_json(&client, &templates_url).await, templates);
    let cards = get_json(&client, &format!("{}/api/approvals", helm.base)).await;
    assert_eq!(cards["approvals"], json!([]));

    let token = session_token(state, asker).await;
    let socket = state.join("supervisor.sock");
    let agents = agent_command_args(&["agents"], asker, &token, &socket).await;
    assert!(!agents.contains("/bin/false"), "{agents}");
    let rows: Vec<_> = agents
        .lines()
        .filter(|line| line.starts_with("grok-build "))
        .collect();
    assert_eq!(rows.len(), 2, "{agents}");
    assert!(
        rows[0].contains("built-in") && rows[0].contains("Grok Build 2.x"),
        "{agents}"
    );
    assert!(
        rows[1].contains("custom") && rows[1].contains("Earlier custom"),
        "{agents}"
    );
    allow_agents_without_asking(&client, &helm.base).await;
    let target = "32dd66fe-4d16-44be-9aef-781504c2191d";
    let args = [
        "create",
        "--host",
        "this machine",
        "--cwd",
        cwd,
        "--agent",
        "grok-build",
        "--conversation",
        target,
        "--prompt=--literal prompt",
        "--idempotency-key",
        "new-key",
    ];
    let created = agent_command_args(&args, asker, &token, &socket).await;
    let id = created.trim();
    assert_eq!(
        agent_command_args(&args, asker, &token, &socket).await,
        created
    );
    let argv = observed_argv_in_state(state, &bare_session_id(id), 4).await;
    assert_eq!(
        shell_words::split(&argv).unwrap(),
        [
            "--no-leader",
            "--permission-mode",
            "auto",
            "--resume",
            target,
            "--rules",
            farhelm_supervisor::agent_kind::INSTRUCTIONS_POINTER,
            "--",
            "--literal prompt"
        ]
    );

    let (status, body) = post(
        &client,
        &sessions,
        json!({
            "cwd": cwd,
            "title": "declared",
            "command": {
                "command": "SYNTHETIC_KEY=private-value grok --no-leader {farhelm_args}",
                "agent": "grok-build",
                "yolo": false
            }
        }),
    )
    .await;
    assert!(status.is_success(), "{body}");
    let command: SessionInfo = serde_json::from_str(&body).unwrap();
    observed_argv_in_state(state, &bare_session_id(&command.id), 5).await;
    let table = agent_command_args(&["sessions"], asker, &token, &socket).await;
    let json = agent_command_args(&["sessions", "--json"], asker, &token, &socket).await;
    assert!(!table.contains("private-value") && !json.contains("private-value"));
    let listing: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(listing["schema_version"], 8);
    let rows = listing["reply"]["sessions"].as_array().unwrap();
    assert_eq!(rows.len(), 5);
    for (session, label) in saved
        .iter()
        .map(|s| (adopted(&s.id).id.as_str(), "grok"))
        .chain([(id, "grok-build"), (command.id.as_str(), "grok-build")])
    {
        let row = rows.iter().find(|row| row["id"] == session).unwrap();
        assert_eq!(row["agent"], label, "{row}");
        let line = table.lines().find(|line| line.contains(session)).unwrap();
        // The live local host has a single STATUS word, then OFFER.
        assert_eq!(line.split_whitespace().rev().nth(2), Some(label), "{line}");
        let offer = if session == command.id {
            "no-resume-command"
        } else {
            "not-captured"
        };
        assert_eq!(line.split_whitespace().next_back(), Some(offer), "{line}");
    }

    // The executable can change after a session starts. A named Restart
    // with needs no capture, so a refusal here has to come from the probe.
    let bare_id = bare_session_id(id);
    let initial = store.session(&bare_id).await.unwrap().unwrap();
    assert!(initial.launch.is_grok_build());
    let probe = fixture.downgrade_grok();
    let (status, body) = post(
        &client,
        &format!("{sessions}/{id}/restart"),
        json!({
            "stop_if_running":true,"with":{"harness":"grok-build"},"conversation":target,
        }),
    )
    .await;
    assert!(
        status.is_client_error() && body.contains("Grok Build 2.x"),
        "{status}: {body}"
    );
    assert!(
        probe.try_exists().unwrap(),
        "the replacement was never probed"
    );
    let retained = store.session(&bare_id).await.unwrap().unwrap();
    assert_eq!(retained.generation, initial.generation);
    assert_eq!(retained.launch, initial.launch);
    assert_eq!(observed_argv_in_state(state, &bare_id, 4).await, argv);
}

/// The catalog supplies both start commands and the reporting flag. A CLI named start follows the host's YOLO
/// rule, and after deletion only the already compiled session can restart on its reported conversation.
#[farhelm_testtrace::test]
async fn a_custom_named_start_uses_the_catalog_and_restarts_after_removal() {
    use std::os::unix::fs::PermissionsExt as _;

    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let supervisor = supervisor_process().await;
    let helm = start_helm(supervisor.state.path()).await;
    let client = client_with_secret(&helm.secret);
    await_local_host(&client, &helm.base).await;
    let work = farhelm_teststate::tempdir().expect("fixture work directory");
    let cwd = work.path().to_str().expect("UTF-8 fixture path");
    let command = work.path().join("acme-code");
    let observed = work.path().join("observed-starts");
    std::fs::write(
        &command,
        r#"#!/bin/sh
model= effort= conversation=
while [ "$#" -ne 0 ]; do
    [ "$#" -ge 2 ] || exit 91
    case "$1" in
        --model) model=$2 ;;
        --effort) effort=$2 ;;
        --resume) conversation=$2 ;;
        *) exit 92 ;;
    esac
    shift 2
done
printf '%s %s %s\n' "$model" "$effort" "$conversation" >> observed-starts
farhelm custom-agent report-conversation --id "$conversation" || exit 93
while read -r ignored; do :; done
"#,
    )
    .unwrap();
    std::fs::set_permissions(&command, std::fs::Permissions::from_mode(0o700)).unwrap();
    let catalog = format!("{}/api/custom-agents", helm.base);
    let (status, body) = post(
        &client,
        &catalog,
        serde_json::json!({
            "id": "acme-code", "display_name": "Acme Code", "command": command,
            "supports_resumption": true, "supports_reporting": true,
        }),
    )
    .await;
    assert_eq!(status, reqwest::StatusCode::CREATED, "{body}");
    let (status, body) = post(&client, &format!("{}/api/sessions", helm.base), serde_json::json!({
        "cwd": cwd, "command": {"command": fixture_cmd("fake-agent --script basic"), "yolo": false},
    })).await;
    assert!(status.is_success(), "create the asking session: {body}");
    let asker: SessionInfo = serde_json::from_str(&body).unwrap();
    let token = session_token(supervisor.state.path(), &asker.id).await;
    let socket = supervisor.state.path().join("supervisor.sock");

    // A registered executable is useful to discover by ID. Fetch both listings through the
    // real CLI relay and make sure neither exposes the registration's command path.
    let visible = agent_command_args(&["agents"], &asker.id, &token, &socket).await;
    assert!(
        visible
            .lines()
            .any(|line| line.starts_with("acme-code ") && line.contains("Acme Code"))
    );
    assert!(!visible.contains(command.to_str().unwrap()));
    assert!(!visible.to_lowercase().contains("cursor"), "{visible}");
    let json = agent_command_args(&["agents", "--json"], &asker.id, &token, &socket).await;
    let discovery: serde_json::Value = serde_json::from_str(&json).unwrap();
    let asking: farhelm_proto::SessionRef = asker.id.parse().unwrap();
    assert_eq!(discovery["schema_version"], 8);
    assert_eq!(discovery["caller"]["session_id"], asker.id);
    assert_eq!(discovery["caller"]["host_id"], asking.entry_uuid());
    assert_eq!(discovery["reply"]["caller_host_id"], asking.entry_uuid());
    assert_eq!(discovery["reply"]["reply"], "agents");
    let agents = discovery["reply"]["agents"].as_array().unwrap();
    let ids: Vec<_> = agents
        .iter()
        .map(|agent| agent["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "codex",
            "codex-direct",
            "claude",
            "claude-direct",
            "muse",
            "goose",
            "pi",
            "omp",
            "open_code",
            "grok-build",
            "antigravity",
            "antigravity-acp",
            "bash",
            "zsh",
            "acme-code"
        ]
    );
    let (custom, built_ins) = agents.split_last().unwrap();
    assert!(built_ins.iter().all(|agent| agent["kind"] == "built_in"));
    assert_eq!(built_ins[0]["supports_named_conversation"], true);
    assert_eq!(built_ins[0]["supports_initial_prompt"], true);
    assert_eq!(built_ins[1]["display_name"], "Codex (Farhelm)");
    assert_eq!(built_ins[1]["supports_named_conversation"], true);
    assert_eq!(built_ins[1]["supports_initial_prompt"], true);
    assert_eq!(built_ins[1]["supports_model"], true);
    assert_eq!(built_ins[1]["supports_effort"], true);
    assert_eq!(built_ins[9]["display_name"], "Grok Build 2.x");
    assert_eq!(built_ins[9]["supports_named_conversation"], true);
    assert_eq!(built_ins[9]["supports_initial_prompt"], true);
    assert_eq!(built_ins[9]["supports_model"], false);
    assert_eq!(built_ins[9]["supports_effort"], false);
    assert_eq!(
        custom,
        &serde_json::json!({
            "id": "acme-code", "kind": "custom", "display_name": "Acme Code",
            "supports_named_conversation": true, "supports_initial_prompt": false,
            "supports_model": true, "supports_effort": true,
        })
    );
    assert!(!json.contains(command.to_str().unwrap()));

    let response = client.put(format!("{}/api/templates/acme", helm.base)).json(&serde_json::json!({
        "kind": "agent", "agent": "custom", "custom_agent": "acme-code", "model": "test-model", "effort": "deep_work",
    })).send().await.unwrap();
    assert!(
        response.status().is_success(),
        "save the custom template: {}",
        response.text().await.unwrap()
    );
    let arguments = [
        "create",
        "--host",
        "this machine",
        "--cwd",
        cwd,
        "--template",
        "acme",
        "--effort",
        "high",
        "--conversation",
        "conv-1",
    ];
    let denied = spawn_agent_command_args(&arguments, &asker.id, &token, &socket).await;
    assert!(!denied.status.success());
    assert!(String::from_utf8_lossy(&denied.stderr).contains("asks before YOLO"));
    assert!(
        !observed.exists(),
        "the default host guard must refuse before execution"
    );

    allow_agents_without_asking(&client, &helm.base).await;
    let mut keyed_arguments = arguments.to_vec();
    keyed_arguments.extend(["--idempotency-key", "named-create"]);
    let created_id = agent_command_args(&keyed_arguments, &asker.id, &token, &socket).await;
    // Identical requests replay the named create. Changing only the conversation must refuse
    // the old key so the caller cannot mistake the original session for a different conversation.
    let replay = agent_command_args(&keyed_arguments, &asker.id, &token, &socket).await;
    assert_eq!(replay, created_id);
    let mut changed_arguments = arguments;
    *changed_arguments.last_mut().unwrap() = "conv-2";
    let mut changed_arguments = changed_arguments.to_vec();
    changed_arguments.extend(["--idempotency-key", "named-create"]);
    let changed = spawn_agent_command_args(&changed_arguments, &asker.id, &token, &socket).await;
    assert!(!changed.status.success());
    let error = String::from_utf8_lossy(&changed.stderr);
    assert!(error.contains("intent key"), "{error}");
    let session_url = format!("{}/api/sessions/{}", helm.base, created_id.trim());
    let observed_paths = |lines| {
        let observed = &observed;
        async move {
            let records = tokio::fs::read_to_string(observed)
                .await
                .unwrap_or_default();
            assert!(
                records.lines().count() <= lines,
                "unexpected wrapper invocation: {records}"
            );
            Ok(records)
        }
    };
    let first = wait_for_listing_with(
        || observed_paths(1),
        20,
        "named custom agent argv",
        |records| records.ends_with('\n'),
    )
    .await;
    assert_eq!(first, "test-model high conv-1\n");
    let read_session = || async {
        let session: SessionInfo = serde_json::from_value(get_json(&client, &session_url).await)?;
        Ok(session)
    };
    let live = wait_for_listing_with(
        read_session,
        20,
        "the named conversation is acknowledged",
        |session| session.restart_offer == farhelm_proto::RestartOffer::Resume,
    )
    .await;
    assert_eq!(live.launch.custom_agent(), Some("acme-code"));
    assert!(
        !live
            .launch
            .start_argv()
            .unwrap()
            .iter()
            .any(|arg| arg == "conv-1")
    );

    // The successful launch above proved that the template exists and the registered ID works.
    // Unknown selections must name that ID from both launch and template-write entry points.
    for args in [
        &[
            "create",
            "--host",
            "this machine",
            "--cwd",
            cwd,
            "--agent",
            "cluade",
        ][..],
        &["template", "create", "unknown-agent", "--agent", "cluade"],
        &["template", "edit", "acme", "--agent", "cluade"],
    ] {
        let result = spawn_agent_command_args(args, &asker.id, &token, &socket).await;
        assert!(!result.status.success(), "{args:?}");
        let refusal = String::from_utf8_lossy(&result.stderr);
        assert!(
            refusal.contains("\"cluade\"")
                && refusal.contains("built-in types are")
                && !refusal.contains("cursor")
                && refusal.contains("registered custom agents are acme-code"),
            "{args:?}: {refusal}"
        );
    }
    // The CLI must reach the helm's effort vocabulary even for a case typo. A custom
    // wrapper still refuses that same value under its own lowercase grammar.
    for (harness, expected) in [
        ("codex", "The choices are low, medium, high"),
        ("acme-code", "lowercase letters"),
    ] {
        let args = [
            "create",
            "--host",
            "this machine",
            "--cwd",
            cwd,
            "--agent",
            harness,
            "--effort",
            "HIGH",
        ];
        let result = spawn_agent_command_args(&args, &asker.id, &token, &socket).await;
        let refusal = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success(), "{args:?}");
        assert!(refusal.contains(expected), "{args:?}: {refusal}");
    }

    let removed = client
        .delete(format!("{catalog}/acme-code"))
        .send()
        .await
        .unwrap();
    assert_eq!(removed.status(), reqwest::StatusCode::NO_CONTENT);
    let missing = spawn_agent_command_args(&arguments, &asker.id, &token, &socket).await;
    assert!(!missing.status.success());
    let refusal = String::from_utf8_lossy(&missing.stderr);
    assert!(
        refusal.contains("not a built-in agent type or a custom agent registered")
            && refusal.contains("built-in types are")
            && refusal.contains("no custom agents are registered"),
        "a deleted ID is refused like any unknown one: {refusal}"
    );
    agent_command_args(
        &["restart", "--session", &live.id, "--stop-if-running"],
        &asker.id,
        &token,
        &socket,
    )
    .await;
    let repeated = wait_for_listing_with(
        || observed_paths(2),
        20,
        "stored custom resume argv",
        |records| records.lines().count() == 2 && records.ends_with('\n'),
    )
    .await;
    assert_eq!(repeated, "test-model high conv-1\ntest-model high conv-1\n");
}

/// The rows of `output` that the CLI marked with its current-row marker.
///
/// The marker is the one value in either listing that neither the CLI nor
/// the supervisor can reconstruct — only the helm knows which connection
/// the question arrived on — so it is what this test is really reading.
fn marked_rows(output: &str) -> Vec<&str> {
    output
        .lines()
        .filter(|line| line.starts_with('*'))
        .collect()
}

/// Wait until the helm reports its own machine connected.
///
/// Every later step depends on it: a create is routed to the local row, and
/// an upcall can only be answered by a connection that exists. Waiting here
/// turns "the supervisor was not up yet" into one clear failure instead of
/// an unrelated one three steps later.
/// The readiness deadline includes each HTTP response and its body, so a stuck
/// request cannot bypass the loop's time budget.
pub(crate) async fn await_local_host(client: &reqwest::Client, base: &str) {
    let deadline = tokio::time::Instant::now() + REAL_STACK_SETTLE;
    let mut last_completed = None;
    loop {
        assert!(
            tokio::time::Instant::now() < deadline,
            "local host never connected; last completed response (None means no response): {last_completed:?}"
        );
        let hosts =
            tokio::time::timeout_at(deadline, get_json(client, &format!("{base}/api/hosts")))
                .await
                .unwrap_or_else(|_| panic!(
                    "local-host HTTP probe exceeded readiness deadline; last completed response (None means no response): {last_completed:?}"
                ));
        let rows = hosts["hosts"].as_array().expect("hosts is an array");
        if rows
            .iter()
            .any(|row| row["kind"] == "local" && row["state"]["phase"] == "connected")
        {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the helm's own host never connected; last seen {hosts}"
        );
        last_completed = Some(hosts);
        // sleep-ok: poll the actual local-host connection state before routing requests to it.
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Let the helm's own host run agents' `farhelm` commands, and start YOLO
/// sessions, without asking, through the same REST routes the host settings
/// dialog uses.
///
/// These tests are about the relay reaching the real helm and acting, not
/// about the permission prompts: with the settings off, every acting verb
/// would wait for an approval card no window is open to show (and be refused
/// at once, with no GUI connected), and the agent YOLO rule would refuse every
/// command launch. Turning the real settings on, rather than any bypass, keeps
/// the production path under test (the plan's R4).
pub(crate) async fn allow_agents_without_asking(client: &reqwest::Client, base: &str) {
    let hosts = get_json(client, &format!("{base}/api/hosts")).await;
    let local = hosts["hosts"]
        .as_array()
        .expect("hosts is an array")
        .iter()
        .find(|row| row["kind"] == "local")
        .expect("the local host")["id"]
        .as_i64()
        .expect("a host id");
    for (route, field) in [
        ("commands-without-asking", "commands_without_asking"),
        ("yolo-without-asking", "yolo_without_asking"),
    ] {
        let (status, body) = post(
            client,
            &format!("{base}/api/hosts/{local}/{route}"),
            serde_json::json!({ field: true }),
        )
        .await;
        assert!(status.is_success(), "setting {field}: {body}");
    }
}

/// Spec: an agent inside a real session, running the shipped `farhelm agent
/// hosts` and `farhelm agent sessions`, is answered by the real helm — and
/// exactly its own host and its own session carry the current-row marker.
/// Its `farhelm agent notify` prints one confirmation line and marks that
/// session blocked in the helm's session list without writing a bell notice,
/// and the desktop app's switch to the session clears the mark.
///
/// The whole point is that nothing is injected. The handler reaches the
/// connection through the helm's own startup, the origin is minted by the
/// connection the manager dialled, the request travels the supervisor's
/// relay over a real unix socket, and the answer is the same listing the
/// UI's panels are built from. Each of those seams is invisible to every
/// other test in the stack (see this module's own docs), and each of them
/// would fail this test loudly.
///
/// The marker assertions show that the marker the helm computes reaches the command's output, on exactly one host row
/// and exactly one session row. With one host and one session here, they cannot show which rule picked the row: a helm
/// that always marked the first or the local row would pass. The helm's
/// `the_production_handler_marks_the_asking_hosts_row` checks which host is marked, by asking from two of them, and
/// `only_the_asking_session_on_the_asking_host_is_current` checks which session.
#[farhelm_testtrace::test]
async fn the_shipped_agent_commands_are_answered_by_the_real_helm() {
    // A supervisor with its own terminal hosts, plus a session's agent: one
    // harness slot, held for the whole test.
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");

    let supervisor = supervisor_process().await;
    let helm = start_helm(supervisor.state.path()).await;
    let secret = helm.secret.clone();
    let client = client_with_secret(&secret);
    await_local_host(&client, &helm.base).await;
    allow_agents_without_asking(&client, &helm.base).await;

    let work = farhelm_teststate::tempdir().expect("work dir");
    let (status, body) = post(
        &client,
        &format!("{}/api/sessions", helm.base),
        serde_json::json!({
            "cwd": work.path().to_string_lossy(),
            "command": {"command": fixture_cmd("fake-agent --script basic"), "yolo": false},
            "title": "the-asking-session",
        }),
    )
    .await;
    assert!(status.is_success(), "creating the session failed: {body}");
    let session: serde_json::Value = serde_json::from_str(&body).expect("created session JSON");
    let session_id = session["id"].as_str().expect("session id").to_string();

    let token = session_token(supervisor.state.path(), &session_id).await;
    let socket = supervisor.state.path().join("supervisor.sock");

    let hosts = agent_command_args(&["hosts"], &session_id, &token, &socket).await;
    assert!(
        hosts.contains("NAME") && hosts.contains("KIND") && hosts.contains("STATE"),
        "the hosts listing must be the CLI's table: {hosts:?}"
    );
    let marked = marked_rows(&hosts);
    assert_eq!(
        marked.len(),
        1,
        "exactly one host is the asking session's own: {hosts:?}"
    );
    assert!(
        marked[0].contains("this machine") && marked[0].contains("local"),
        "the marked host must be the helm's own machine: {hosts:?}"
    );

    let sessions = agent_command_args(&["sessions"], &session_id, &token, &socket).await;
    assert!(
        sessions.contains(&session_id),
        "the fleet listing must carry the session that asked: {sessions:?}"
    );
    assert!(
        sessions.contains("the-asking-session"),
        "the listing carries the title the create supplied: {sessions:?}"
    );
    let marked = marked_rows(&sessions);
    assert_eq!(
        marked.len(),
        1,
        "exactly one session is the asker's own: {sessions:?}"
    );
    assert!(
        marked[0].contains(&session_id),
        "the marked row must be the asking session: {sessions:?}"
    );

    let json = agent_command_args(&["sessions", "--json"], &session_id, &token, &socket).await;
    let envelope: serde_json::Value = serde_json::from_str(&json).expect("discovery JSON envelope");
    let reference: farhelm_proto::SessionRef = session_id.parse().expect("created full reference");
    assert_eq!(envelope["schema_version"], 8);
    assert_eq!(envelope["caller"]["session_id"], session_id);
    assert_eq!(envelope["caller"]["host_id"], reference.entry_uuid());
    assert_eq!(envelope["reply"]["caller_host_id"], reference.entry_uuid());
    let own = envelope["reply"]["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["current"] == true)
        .expect("the asking session is marked in JSON");
    assert_eq!(own["id"], session_id);
    assert_eq!(own["host_id"], reference.entry_uuid());
    let hosts = agent_command_args(&["hosts", "--json"], &session_id, &token, &socket).await;
    let hosts: serde_json::Value = serde_json::from_str(&hosts).expect("hosts JSON envelope");
    assert_eq!(hosts["schema_version"], 8);
    let own_host = hosts["reply"]["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["current"] == true)
        .expect("the asking host is marked in JSON");
    assert_eq!(own_host["id"], reference.entry_uuid());

    // `farhelm agent notify` through the same relay: the command confirms, the
    // helm's session list marks the asking session blocked (and only it), and
    // the notifications bell carries nothing for it.
    let row_blocked = || async {
        let list: serde_json::Value = client
            .get(format!("{}/api/sessions", helm.base))
            .send()
            .await
            .expect("session list read")
            .json()
            .await
            .expect("session list JSON");
        list["sessions"]
            .as_array()
            .expect("sessions array")
            .iter()
            .find(|row| row["id"] == session_id.as_str())
            .unwrap_or_else(|| panic!("the asking session is listed: {list}"))["blocked"]
            .as_bool()
            .expect("the row carries the blocked mark")
    };
    assert!(!row_blocked().await, "the premise: nothing is blocked yet");
    let notified = agent_command_args(
        &["notify", "tests:\n need a decision"],
        &session_id,
        &token,
        &socket,
    )
    .await;
    assert_eq!(notified.trim(), "Notified the user.", "{notified:?}");
    assert!(
        row_blocked().await,
        "notify marks the asking session blocked"
    );
    let notices: serde_json::Value = client
        .get(format!("{}/api/notices", helm.base))
        .send()
        .await
        .expect("notices read")
        .json()
        .await
        .expect("notices JSON");
    assert_eq!(
        notices["notices"].as_array().expect("notices array").len(),
        0,
        "notify writes no bell notice: {notices}"
    );
    // The desktop app's switch to the session is what clears the mark.
    let (status, body) = post(
        &client,
        &format!("{}/api/sessions/{session_id}/attention", helm.base),
        serde_json::json!({"kind": "switch"}),
    )
    .await;
    assert!(status.is_success(), "the switch is accepted: {body}");
    assert!(
        !row_blocked().await,
        "switching to the session clears the mark"
    );

    // The helm, supervisor and work directory are deliberately still alive here:
    // they hold the processes, the terminal hosts, and the directories both
    // are still using. See `merged_hosts` for why an explicit drop would
    // only invite someone to reorder them.
}

/// Spec: the shipped `farhelm agent rename/stop`, run against the
/// real stack, each produce the UI-visible effect `GET /api/sessions`
/// reports — a real rename and a real process kill —
/// through the exact assembly the desktop app's own REST call would use.
///
/// This is the lifecycle counterpart to
/// [`the_shipped_agent_commands_are_answered_by_the_real_helm`], and
/// exercises what that test cannot: `HelmAgentRequests::handle`'s `Rename`/
/// `Stop` arms calling the SAME `sessions.rs` functions
/// (`do_rename_session`/`do_stop_session`) the REST
/// routes call, through a real routed connection to a real supervisor
/// managing real (fake-agent) processes. A unit test driving the handler
/// directly cannot see a startup-wiring or routing regression that only
/// shows up once the whole assembly is running; this test starts the
/// products and drives them exactly as a session's agent would.
///
/// ## Two sessions, deliberately — a "controller" and a "target"
///
/// Every `farhelm agent` call here authenticates as the CONTROLLER, and
/// `stop` is pointed at the TARGET with an explicit `--session`
/// — which is also, on its own, the strongest evidence a fixture can offer
/// for the wide-authority half of `AgentVerb`'s contract ("act on the
/// asker OR any session the helm knows"): the reply names a session the
/// asking connection was never attached to at all.
///
/// This is not only a style choice. `stop` reaps the target's processes,
/// trusting confirmed scopes when sufficient and otherwise running the
/// portable process-tree sweep. That sweep claims every same-user process
/// on the machine whose environment carries the TARGET session's exact `FARHELM_SESSION_ID`
/// marker (`sweep.rs`'s intentionally host-wide environment-marker scan,
/// which catches a descendant that broke its PPID chain). A `farhelm agent`
/// process necessarily carries that marker FOR THE SESSION IT AUTHENTICATES
/// AS, so a command targeting that same session races its own cleanup and
/// may be SIGTERM'd before it can print a confirmation. This is a property
/// of a CLI process racing cleanup it started against itself, not a defect
/// in the relay or in `HelmAgentRequests`: the disposable invocation is part
/// of the tree it asked to end. Only the confirmation LINE is lost, and
/// only for a caller that both asked-as and acted-on one session. Routing
/// `stop` at a SEPARATE target avoids the race: the controller is outside
/// the target's scope and its marker never matches the target's sweep.
/// That makes this fixture deterministic. `rename` triggers no cleanup,
/// so it safely covers a deliberate self-action with the controller's
/// exact ID and observed title.
///
/// `GET /api/sessions/{id}` is the read used to observe each effect rather
/// than the listing table, because it is documented to answer LIVE for a
/// connected host (never the cache) — see `sessions::get_session`'s own
/// docs — so the assertion after `stop` cannot be racing the helm's
/// periodic refresh the way reading the cached list could.
#[farhelm_testtrace::test]
async fn the_shipped_agent_lifecycle_commands_act_through_the_real_helm() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");

    let supervisor = supervisor_process().await;
    let helm = start_helm(supervisor.state.path()).await;
    let secret = helm.secret.clone();
    let client = client_with_secret(&secret);
    await_local_host(&client, &helm.base).await;
    allow_agents_without_asking(&client, &helm.base).await;

    let work = farhelm_teststate::tempdir().expect("work dir");
    let create_session = |title: &'static str| {
        let client = client.clone();
        let base = helm.base.clone();
        let cwd = work.path().to_string_lossy().into_owned();
        async move {
            let (status, body) = post(
                &client,
                &format!("{base}/api/sessions"),
                serde_json::json!({
                    "cwd": cwd,
                    "command": {"command": fixture_cmd("fake-agent --script basic"), "yolo": false},
                    "title": title,
                }),
            )
            .await;
            assert!(status.is_success(), "creating {title} failed: {body}");
            let session: serde_json::Value =
                serde_json::from_str(&body).expect("created session JSON");
            session["id"].as_str().expect("session id").to_string()
        }
    };
    let controller_id = create_session("controller").await;
    let target_id = create_session("before-rename").await;

    // Every `farhelm agent` call below authenticates as the controller and
    // names the target by `--session`; see the module docs for why acting
    // on a different session than the asker matters here.
    let token = session_token(supervisor.state.path(), &controller_id).await;
    let socket = supervisor.state.path().join("supervisor.sock");
    let target_url = format!("{}/api/sessions/{target_id}", helm.base);

    // Deliberate self-targeting uses the id and old title from discovery;
    // rename itself triggers no sweep, so it is safe to run from the
    // controller's agent process.
    let renamed = agent_command_args(
        &[
            "rename",
            "renamed-controller",
            "--session",
            &controller_id,
            "--expected-title",
            "controller",
        ],
        &controller_id,
        &token,
        &socket,
    )
    .await;
    assert_eq!(
        renamed,
        format!("renamed {controller_id} to \"renamed-controller\"\n")
    );
    let controller_detail = get_json(
        &client,
        &format!("{}/api/sessions/{controller_id}", helm.base),
    )
    .await;
    assert_eq!(
        controller_detail["title"], "renamed-controller",
        "the rename must be visible through the same read a browser uses: {controller_detail}"
    );

    // The stop below must find a launched agent: creating a session returns
    // once its terminal exists, not once the agent has passed Farhelm's exec
    // shim. Even a live status can describe that pre-exec terminal, so it is
    // not a readiness oracle. The shared post-exec marker proves the fake
    // agent ran before Stop; otherwise stopping the wrapper legitimately
    // records "never started" rather than the exit this test must exercise.
    wait_for_agent_ready_at(supervisor.state.path(), &bare_session_id(&target_id)).await;

    // `stop`, with an explicit `--session` naming the
    // TARGET — see the module docs for why acting on a different session
    // than the asker is what keeps this fixture out of the sweep's way.
    let stopped = agent_command_args(
        &["stop", "--session", &target_id],
        &controller_id,
        &token,
        &socket,
    )
    .await;
    assert_eq!(stopped, format!("stopped {target_id}\n"));
    let target_detail = get_json(&client, &target_url).await;
    // `status` is `SessionStatus`'s own internally-tagged shape (a nested
    // object under an `state` field), not a bare word — so the ORIGINAL
    // form of this assertion, `assert_ne!(target_detail["status"],
    // "running")`, compared a JSON object against a string literal and
    // could never have failed no matter what `stop` actually did. Beyond
    // fixing that, `waiting`/`idle` are also "alive" the way `running` is,
    // so even a string-shaped comparison against just `"running"` would
    // pass on a no-op stop. Decoding into the typed `SessionInfo` and
    // asserting the SPECIFIC ended state — `Exited`, carrying the stop's
    // own annotation — is what actually proves the agent's process is
    // gone rather than merely not-currently-observed-as-running.
    let target_info: SessionInfo = serde_json::from_value(target_detail.clone())
        .expect("the session detail decodes as a SessionInfo");
    assert!(
        matches!(target_info.status, SessionStatus::Exited { .. }),
        "a stopped session's agent must have actually exited, not merely stopped reading as \
         running: {target_detail}"
    );
    assert_eq!(
        target_info.annotation.as_deref(),
        Some(STOP_ANNOTATION),
        "a stop through the agent relay must record the same annotation a REST stop would: \
         {target_detail}"
    );

    // `helm`, `supervisor` and `work` deliberately outlive this test's last
    // assertion — see the read-only test above for why an explicit drop
    // would only invite someone to reorder them.
}

/// Spec: the shipped `farhelm agent create` and `farhelm agent clone`, run
/// against the real stack, produce real sessions the helm's own REST
/// DETAIL route reports — the created one running the command line it was
/// given, and the cloned one carrying the source's directory, title and
/// command line.
///
/// The detail route (`GET /api/sessions/{id}`) rather than the listing, and
/// the choice is the assertion's whole strength: for a connected host that
/// route answers LIVE from the supervisor, so a row it returns is a session
/// that really exists over there. The listing is served from the helm's
/// cache, where a create that never happened could still appear for one
/// refresh interval if `record_session` seeded it optimistically.
///
/// ## What this covers that the unit tests cannot
///
/// `farhelm-helm`'s `agent_requests` tests drive the handler directly with
/// a scripted supervisor on the far end; `tests/agent_cli.rs` drives the
/// built CLI against a mock that answers whatever frame arrived. Neither
/// one runs the shipped create path: the request goes over a real
/// supervisor connection, the create is a real launch, and `record_session`
/// writes into a real helm.db. A regression in the wiring between those —
/// a host name resolved against the wrong registry, or a created session
/// that is not routable until the next refresh — is invisible everywhere
/// else and fails here loudly.
///
/// ## Same host only, and why
///
/// R-P3M2C covers a CROSS-host clone, and it is not
/// exercised here: a second host in this suite would have to be an ssh row, which
/// needs passwordless `ssh localhost` — a machine prerequisite this file
/// deliberately does not assume (see how every other test in this file
/// settles for the one local row). The cross-host case was covered end to
/// end by the browser suite, which is gone. This test covers everything
/// about the two verbs that does not need a second machine.
///
/// ## Templates and spawn's launch flags
///
/// A template stored through the helm's REST API is applied by
/// `create --template` and by `spawn --template`, the second of which goes
/// through the helm rather than being answered by the supervisor; both are
/// read back live. This is the one place the helm's own template catalog,
/// its resolution and the spawn relay run together.
///
/// ## The stdout/stderr split is asserted here, not only in the CLI tests
///
/// `create`/`clone` print the new session's id on stdout and their
/// confirmation on stderr, which is `farhelm spawn`'s contract rather than
/// the lifecycle verbs'. Pinning it against the REAL helm as well as the
/// mock matters because the id on stdout is the only thing that makes
/// these verbs composable — an agent captures it and passes it back as
/// `--session`.
#[farhelm_testtrace::test]
async fn the_shipped_agent_creating_commands_act_through_the_real_helm() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");

    let supervisor = supervisor_process().await;
    let helm = start_helm(supervisor.state.path()).await;
    let secret = helm.secret.clone();
    let client = client_with_secret(&secret);
    await_local_host(&client, &helm.base).await;
    allow_agents_without_asking(&client, &helm.base).await;

    let invocation = fixture_cmd("fake-agent --script basic");
    let work = farhelm_teststate::tempdir().expect("work dir");
    let cwd = work.path().to_string_lossy().into_owned();
    let (status, body) = post(
        &client,
        &format!("{}/api/sessions", helm.base),
        serde_json::json!({
            "cwd": cwd,
            "command": {"command": invocation, "yolo": false},
            "title": "the-asking-session",
        }),
    )
    .await;
    assert!(status.is_success(), "creating the session failed: {body}");
    let session: serde_json::Value = serde_json::from_str(&body).expect("created session JSON");
    let asker_id = session["id"].as_str().expect("session id").to_string();

    let token = session_token(supervisor.state.path(), &asker_id).await;
    let socket = supervisor.state.path().join("supervisor.sock");

    // `create`, naming the host by the DISPLAY NAME the hosts listing
    // reports — the value an agent can actually have read.
    let created_cwd = work.path().join("created");
    std::fs::create_dir(&created_cwd).expect("the create's target directory");
    let created_cwd = created_cwd.to_string_lossy().into_owned();
    let output = spawn_agent_command_args(
        &[
            "create",
            "--host",
            "this machine",
            "--cwd",
            &created_cwd,
            "--command",
            &invocation,
            "--no-yolo",
            "--title",
            "made-by-the-agent",
        ],
        &asker_id,
        &token,
        &socket,
    )
    .await;
    assert!(
        output.status.success(),
        "`farhelm agent create` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let created_id = String::from_utf8(output.stdout)
        .expect("stdout is UTF-8")
        .trim()
        .to_string();
    assert!(
        !created_id.is_empty() && !created_id.contains(' '),
        "stdout must be the new session's id and nothing else: {created_id:?}"
    );
    let confirmation = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert_eq!(
        confirmation,
        format!("created {created_id} \"made-by-the-agent\" on this machine in {created_cwd}\n"),
        "the confirmation belongs on stderr, in one line, naming what was made"
    );

    // Read back through `GET /api/sessions/{id}`, which answers LIVE for a
    // connected host — so this proves the session exists on the supervisor,
    // not merely that the helm cached a row (`sessions::get_session`).
    let created = get_json(&client, &format!("{}/api/sessions/{created_id}", helm.base)).await;
    assert_eq!(created["title"], "made-by-the-agent");
    assert_eq!(created["cwd"], created_cwd);
    assert_eq!(
        created["launch"]["command"], invocation,
        "the created session runs the command line it was given: {created}"
    );

    // Clone names its source and destination explicitly; the directory,
    // title, and launch definition inherit from that source.
    let output = spawn_agent_command_args(
        &[
            "clone",
            "--source-session",
            &asker_id,
            "--host",
            "this machine",
        ],
        &asker_id,
        &token,
        &socket,
    )
    .await;
    assert!(
        output.status.success(),
        "`farhelm agent clone` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let cloned_id = String::from_utf8(output.stdout)
        .expect("stdout is UTF-8")
        .trim()
        .to_string();
    assert_ne!(cloned_id, asker_id, "a clone is a NEW session");
    let cloned = get_json(&client, &format!("{}/api/sessions/{cloned_id}", helm.base)).await;
    assert_eq!(
        cloned["title"], "the-asking-session",
        "a clone copies the source's title verbatim rather than deriving one: {cloned}"
    );
    assert_eq!(cloned["cwd"], cwd, "a clone copies the source's directory");
    assert_eq!(
        cloned["launch"]["command"], invocation,
        "a same-host clone runs the source's command line: {cloned}"
    );

    // A template stored through the helm's API supplies the whole launch:
    // `create` then needs only a host and a folder, the templates listing
    // reports the command as set without its text, and a `spawn` naming the
    // template goes through the helm onto this host. It also passes
    // `--parent`, which does nothing any more but must still be accepted from
    // an agent that learned it before (R-WFSX2).
    let response = client
        .put(format!("{}/api/templates/e2e-fixture", helm.base))
        .json(&serde_json::json!({
            "kind": "command",
            "command": invocation,
            "yolo": false,
        }))
        .send()
        .await
        .expect("store a template");
    assert!(response.status().is_success(), "storing the template");
    let output = spawn_agent_command_args(
        &[
            "create",
            "--template",
            "e2e-fixture",
            "--host",
            "this machine",
            "--cwd",
            &created_cwd,
        ],
        &asker_id,
        &token,
        &socket,
    )
    .await;
    assert!(
        output.status.success(),
        "`farhelm agent create --template` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let templated_id = String::from_utf8(output.stdout)
        .expect("UTF-8")
        .trim()
        .to_string();
    let templated = get_json(
        &client,
        &format!("{}/api/sessions/{templated_id}", helm.base),
    )
    .await;
    assert_eq!(
        templated["launch"]["command"], invocation,
        "the template's command is what the session runs: {templated}"
    );
    let listing = spawn_agent_command_args(&["templates"], &asker_id, &token, &socket).await;
    assert!(
        listing.status.success(),
        "`farhelm agent templates` failed: {}",
        String::from_utf8_lossy(&listing.stderr)
    );
    let listing = String::from_utf8(listing.stdout).expect("UTF-8");
    assert!(
        listing.contains("e2e-fixture") && listing.contains("command (set)"),
        "{listing}"
    );
    assert!(
        !listing.contains(&invocation),
        "the listing withholds the command text: {listing}"
    );
    let spawned = tokio::process::Command::from({
        let mut command = std::process::Command::new(farhelm_bin());
        command
            .args([
                "spawn",
                "--template",
                "e2e-fixture",
                "--cwd",
                &created_cwd,
                "--parent",
                &bare_session_id(&asker_id),
            ])
            .env(
                farhelm_supervisor::launch::SESSION_ID_ENV_VAR,
                bare_session_id(&asker_id),
            )
            .env(farhelm_supervisor::launch::SESSION_TOKEN_ENV_VAR, &token)
            .env(farhelm_supervisor::launch::SUPERVISOR_SOCK_ENV_VAR, &socket);
        command
    })
    .output()
    .await
    .expect("run farhelm spawn");
    assert!(
        spawned.status.success(),
        "`farhelm spawn --template` failed: {}",
        String::from_utf8_lossy(&spawned.stderr)
    );
    let spawned_id = String::from_utf8(spawned.stdout)
        .expect("UTF-8")
        .trim()
        .to_string();
    let child = get_json(&client, &format!("{}/api/sessions/{spawned_id}", helm.base)).await;
    assert_eq!(child["launch"]["command"], invocation, "{child}");

    // A directory that does not exist is the TARGET supervisor's own
    // refusal, reported verbatim — R-K5YDV requires those
    // words rather than a paraphrase assembled on the way back.
    let absent = work.path().join("no-such-directory");
    let output = spawn_agent_command_args(
        &[
            "clone",
            "--source-session",
            &asker_id,
            "--host",
            "this machine",
            "--cwd",
            &absent.to_string_lossy(),
        ],
        &asker_id,
        &token,
        &socket,
    )
    .await;
    assert!(
        !output.status.success(),
        "a clone into a missing directory must fail"
    );
    assert!(
        output.stdout.is_empty(),
        "a refused clone prints no id: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let refusal = String::from_utf8_lossy(&output.stderr);
    assert!(
        refusal.contains(&format!(
            "working directory does not exist: {}",
            absent.display()
        )),
        "the target supervisor's own words must survive both hops: {refusal}"
    );

    // `helm`, `supervisor` and `work` deliberately outlive this test's last
    // assertion — see the read-only test above for why an explicit drop
    // would only invite someone to reorder them.
}

/// An authenticated agent clone preserves a structured parent's frozen bundle.
///
/// This starts the shipped supervisor and helm, then runs the shipped agent
/// CLI from the asking session without attaching it. The fake harness
/// directory is present only through the supervisor child's fixture-owned
/// login home; the test process neither finds nor runs a vendor executable.
/// Reading the successor's terminal, live HTTP row, and durable row
/// distinguishes a real inherited launch from a plausible JSON reply
/// assembled before the supervisor starts its process.
#[farhelm_testtrace::test]
async fn an_authenticated_agent_clone_starts_a_structured_successor() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let fixture = fake_harness();
    let supervisor = supervisor_process_with_env([
        ("HOME", fixture.login_home_with_fake_path()),
        ("SHELL", fixture.bash_shell()),
    ])
    .await;
    let helm = start_helm(supervisor.state.path()).await;
    let secret = helm.secret.clone();
    let client = client_with_secret(&secret);
    await_local_host(&client, &helm.base).await;
    allow_agents_without_asking(&client, &helm.base).await;

    let work = farhelm_teststate::tempdir().expect("structured clone workdir");
    let selection = LaunchSelection {
        custom_agent: None,
        guarded_reviewer: None,
        permission_flags: None,
        harness: LaunchHarness::Codex,
        model: Some("gpt-6-astra".to_string()),
        effort: Some(LaunchEffort::High.into()),
        permissions: Some(LaunchPermission::Yolo),
        wrapper_prefix: None,
        container: None,
        workspace_trust: None,
    };
    let (status, body) = post(
        &client,
        &format!("{}/api/sessions", helm.base),
        serde_json::json!({
            "cwd": work.path(),
            "title": "structured asking session",
            "launch": selection,
            "cols": WIDE_COLS,
            "rows": ROWS,
        }),
    )
    .await;
    assert!(
        status.is_success(),
        "creating structured parent failed: {body}"
    );
    let parent: SessionInfo = serde_json::from_str(&body).expect("structured create JSON");
    assert_eq!(parent.launch.agent_selection(), Some(&selection.clone()));
    let parent_argv =
        observed_argv_in_state(supervisor.state.path(), &bare_session_id(&parent.id), 1).await;
    assert!(
        parent_argv.contains("gpt-6-astra"),
        "the structured parent must reach the owned fake executable: {parent_argv}"
    );

    let token = session_token(supervisor.state.path(), &parent.id).await;
    let socket = supervisor.state.path().join("supervisor.sock");
    let output = spawn_agent_command_args(
        &[
            "clone",
            "--source-session",
            &parent.id,
            "--host",
            "this machine",
        ],
        &parent.id,
        &token,
        &socket,
    )
    .await;
    assert!(
        output.status.success(),
        "structured agent clone failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let child_id = String::from_utf8(output.stdout)
        .expect("clone stdout is UTF-8")
        .trim()
        .to_string();
    assert_ne!(child_id, parent.id, "clone must create a new session");
    let child = get_json(&client, &format!("{}/api/sessions/{child_id}", helm.base)).await;
    assert_eq!(child["launch"]["kind"], "agent");
    assert_eq!(child["launch"]["selection"], serde_json::json!(selection));
    let argv =
        observed_argv_in_state(supervisor.state.path(), &bare_session_id(&child_id), 2).await;
    assert!(
        argv.contains("gpt-6-astra"),
        "clone argv lost model: {argv}"
    );
    // Effort travels in the clone's per-session Codex profile, not on its
    // command line (R-46AQ9): the command names the profile, and the file in
    // the supervisor's private Codex home carries the selected effort.
    assert_codex_effort_in_profile(
        supervisor.state.path(),
        &bare_session_id(&child_id),
        0,
        &argv,
    );
    assert!(
        argv.contains("--yolo"),
        "clone argv lost permission: {argv}"
    );
    let stored = SessionStore::open(&supervisor.state.path().join("supervisor.db"), false)
        .await
        .expect("open supervisor store")
        .session(&bare_session_id(&child_id))
        .await
        .expect("read structured child")
        .expect("agent clone remains stored");
    assert_eq!(stored.launch.agent_selection(), Some(&selection));

    // Replace is not restart: the helm derives a fresh session from the
    // child's frozen structured bundle and only then removes that child.
    // Reading the successor independently makes a copied HTTP response
    // insufficient evidence that the replacement process inherited it.
    let (status, body) = post(
        &client,
        &format!("{}/api/sessions/{child_id}/replace", helm.base),
        serde_json::json!({}),
    )
    .await;
    assert!(status.is_success(), "structured replace failed: {body}");
    let replacement: SessionInfo = serde_json::from_str(&body).expect("replace JSON");
    assert_ne!(replacement.id, child_id, "replace must mint a new session");
    assert_eq!(replacement.launch, stored.launch);
    let replacement_argv = observed_argv_in_state(
        supervisor.state.path(),
        &bare_session_id(&replacement.id),
        3,
    )
    .await;
    assert!(
        replacement_argv.contains("gpt-6-astra") && replacement_argv.contains("--yolo"),
        "replacement argv lost structured choices: {replacement_argv}"
    );
    assert_codex_effort_in_profile(
        supervisor.state.path(),
        &bare_session_id(&replacement.id),
        0,
        &replacement_argv,
    );
    let live = get_json(
        &client,
        &format!("{}/api/sessions/{}", helm.base, replacement.id),
    )
    .await;
    assert_eq!(live["launch"], serde_json::json!(replacement.launch));
    let replacement_stored =
        SessionStore::open(&supervisor.state.path().join("supervisor.db"), false)
            .await
            .expect("reopen replacement store")
            .session(&bare_session_id(&replacement.id))
            .await
            .expect("read replacement")
            .expect("replacement remains stored");
    assert_eq!(replacement_stored.launch, replacement.launch);
}

/// A keyed agent create or clone needs new approval after its session is deleted.
///
/// The real CLI, relay, helm approval table and supervisor store all participate.
/// Delete makes the same request wait on a different card before creating a new identity.
/// Keeping only the asker stored during each approval proves the new launch did
/// not happen before the user answered.
#[farhelm_testtrace::test]
async fn keyed_agent_create_and_clone_need_fresh_approval_after_delete() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let supervisor = supervisor_process().await;
    let helm = start_helm(supervisor.state.path()).await;
    let secret = helm.secret.clone();
    let client = client_with_secret(&secret);
    await_local_host(&client, &helm.base).await;
    let hosts = get_json(&client, &format!("{}/api/hosts", helm.base)).await;
    let host = hosts["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["kind"] == "local")
        .expect("the connected local host")["id"]
        .as_i64()
        .unwrap();
    // Command launches need the host's YOLO permission even with --no-yolo.
    // Leave command approval enabled: the two cards are the boundary under test.
    let (status, body) = post(
        &client,
        &format!("{}/api/hosts/{host}/yolo-without-asking", helm.base),
        serde_json::json!({"yolo_without_asking": true}),
    )
    .await;
    assert!(
        status.is_success(),
        "allow the owned command fixture: {body}"
    );

    let work = farhelm_teststate::tempdir().expect("requester and launch workdir");
    let invocation = fixture_cmd("fake-agent --script basic");
    let cwd = work.path().to_string_lossy().into_owned();
    let (status, body) = post(
        &client,
        &format!("{}/api/sessions", helm.base),
        serde_json::json!({
            "cwd": cwd,
            "command": {"command": invocation, "yolo": false},
            "title": "keyed request asker",
        }),
    )
    .await;
    assert!(status.is_success(), "create the asking session: {body}");
    let asker: SessionInfo = serde_json::from_str(&body).expect("asking session JSON");
    wait_for_agent_ready_at(supervisor.state.path(), &bare_session_id(&asker.id)).await;
    let token = session_token(supervisor.state.path(), &asker.id).await;
    let socket = supervisor.state.path().join("supervisor.sock");
    let _gui = hold_gui_socket(&helm, &secret, "/api/ui").await;
    let store = SessionStore::open(&supervisor.state.path().join("supervisor.db"), false)
        .await
        .expect("inspect the supervisor's durable state");

    for verb in ["create", "clone"] {
        let key = format!("retry-after-delete-{verb}");
        let mut args = if verb == "create" {
            vec![
                "create",
                "--command",
                &invocation,
                "--no-yolo",
                "--cwd",
                &cwd,
            ]
        } else {
            vec!["clone", "--source-session", &asker.id]
        };
        args.extend(["--host", "this machine", "--idempotency-key", &key]);
        let mut deleted_id = None;
        let mut previous_card = None;

        for _ in 0..2 {
            assert_eq!(
                get_json(&client, &format!("{}/api/approvals", helm.base)).await["approvals"],
                serde_json::json!([]),
                "premise: no earlier approval remains"
            );
            let rows = store
                .load_all()
                .await
                .expect("stored sessions before the request");
            assert_eq!(rows.len(), 1, "premise: only the asking session remains");
            assert_eq!(rows[0].id, bare_session_id(&asker.id));
            let mut command = tokio::process::Command::from(agent_command_builder(
                &args, &asker.id, &token, &socket,
            ));
            command
                .kill_on_drop(true)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped());
            let mut child = command.spawn().expect("spawn the keyed agent command");
            let deadline = tokio::time::Instant::now() + REAL_STACK_SETTLE;
            let card = await_cli_approval(&client, &helm.base, &mut child, deadline).await;
            assert_eq!(card["action"]["verb"], verb);
            let card_id = card["id"].as_str().expect("approval id").to_string();
            assert_ne!(
                previous_card.as_ref(),
                Some(&card_id),
                "a retry needs fresh consent"
            );
            previous_card = Some(card_id.clone());
            assert_eq!(
                store
                    .load_all()
                    .await
                    .expect("sessions while approval waits")
                    .len(),
                1,
                "the request must not create a replacement before approval"
            );
            assert!(
                child.try_wait().unwrap().is_none(),
                "premise: the CLI is awaiting approval"
            );
            let (status, body) = post(
                &client,
                &format!("{}/api/approvals/{card_id}", helm.base),
                serde_json::json!({"answer": "allow"}),
            )
            .await;
            assert!(status.is_success(), "answer the launch card: {body}");
            let output = tokio::time::timeout_at(deadline, child.wait_with_output())
                .await
                .expect("the approved CLI must finish")
                .expect("collect the approved CLI");
            assert!(
                output.status.success(),
                "{verb}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            let id = String::from_utf8(output.stdout)
                .expect("session id is UTF-8")
                .trim()
                .to_string();
            assert_ne!(id, asker.id);
            assert_ne!(
                deleted_id.as_ref(),
                Some(&id),
                "the deleted identity must not return"
            );
            wait_for_agent_ready_at(supervisor.state.path(), &bare_session_id(&id)).await;
            let created = store
                .session(&bare_session_id(&id))
                .await
                .unwrap()
                .expect("the approved session must be stored");
            assert_eq!(created.cwd, cwd);

            let response = client
                .delete(format!("{}/api/sessions/{id}", helm.base))
                .send()
                .await
                .expect("Delete reaches the helm");
            let status = response.status();
            let body = response.text().await.unwrap();
            assert!(status.is_success(), "delete the {verb} result: {body}");
            assert!(
                store
                    .session(&bare_session_id(&id))
                    .await
                    .unwrap()
                    .is_none(),
                "premise: Delete removed the result before the next retry"
            );
            deleted_id = Some(id);
        }
    }
}

/// Assert that a structured Codex launch with effort `high` carried it in its
/// per-session profile rather than on its command line.
///
/// Why: since protocol 106 the helm no longer compiles `-c
/// model_reasoning_effort=…` into a Codex command; the supervisor writes the
/// selection's effort into `farhelm-<session>-<generation>.config.toml` in the
/// launch's Codex home and passes `--profile` (R-46AQ9). A clone or
/// Replace that dropped the selection would lose the effort from the profile,
/// which the command line alone can no longer show. The supervisor process
/// fixture gives its sessions the suite's private Codex home, so the file is
/// read there while the session is still live (Delete would unlink it).
/// `generation` is the session's own launch generation, which is 0 for the
/// first start of a clone or a Replace's successor (each is a new session).
fn assert_codex_effort_in_profile(
    state: &std::path::Path,
    session: &str,
    generation: u32,
    argv: &str,
) {
    let name = format!("farhelm-{session}-{generation}");
    assert!(
        !argv.contains("model_reasoning_effort"),
        "effort must not ride on the command line: {argv}"
    );
    assert!(
        argv.contains(&name),
        "the command must name the per-session profile {name}: {argv}"
    );
    let path = private_codex_home(state).join(format!("{name}.config.toml"));
    let profile = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read the profile {}: {error}", path.display()));
    assert!(
        profile.contains("model_reasoning_effort = \"high\""),
        "the profile lost the selected effort: {profile}"
    );
}
