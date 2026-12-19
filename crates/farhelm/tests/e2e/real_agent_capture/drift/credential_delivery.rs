//! The real CLI must send the right credentials on a model request. A correct-looking profile or a
//! successful request to a startup endpoint proves too little. The local endpoint never serves a turn.

use super::*;
use anyhow::{Context as _, ensure};
use farhelm_supervisor::{
    files::{RealFs, overwrite_private_file_sync, write_private_file_sync},
    recipe_credentials::{self, CODEX_ENDPOINT_TOKEN_ENV, CodexEndpoint, RecipeCredentials},
};

drift_cases!(execute; drift_claude => Claude, drift_codex => Codex);

/// The two supported formats have different credential files and request paths.
#[derive(Clone, Copy)]
enum Endpoint {
    Messages,
    Responses,
}

/// Make the choice explicit even for agents without endpoint configuration.
#[warn(clippy::wildcard_enum_match_arm)]
fn endpoint(harness: LaunchHarness) -> Option<Endpoint> {
    use LaunchHarness::*;
    match harness {
        Claude => Some(Endpoint::Messages),
        Codex => Some(Endpoint::Responses),
        Antigravity | AntigravityAcp | Bash | Cursor | Custom | Goose | Grok | GrokBuild | Muse
        | Omp | OpenCode | Pi | Zsh => None,
    }
}

impl Endpoint {
    /// Build the fixture at the supervisor's input boundary (R-ZCNA5) so the second
    /// launch exercises how the agent handles a missing token.
    fn snapshot(self, base_url: String, token: Option<&str>) -> RecipeCredentials {
        match self {
            Self::Messages => RecipeCredentials {
                env: [
                    ("ANTHROPIC_BASE_URL".into(), base_url),
                    (
                        "ANTHROPIC_AUTH_TOKEN".into(),
                        token.unwrap_or_default().into(),
                    ),
                ]
                .into(),
                codex_endpoint: None,
            },
            Self::Responses => RecipeCredentials {
                env: token
                    .map(|value| (CODEX_ENDPOINT_TOKEN_ENV.into(), value.into()))
                    .into_iter()
                    .collect(),
                codex_endpoint: Some(CodexEndpoint {
                    base_url,
                    has_token: token.is_some(),
                }),
            },
        }
    }

    /// Only the path under the configured base counts. Claude can add a beta query parameter.
    fn path(self) -> &'static str {
        match self {
            Self::Messages => "/v1/messages",
            Self::Responses => "/responses",
        }
    }
}

/// Keep the launch shell outside the empty home and config directories. Python's isolated mode and
/// disabled site initialization let us start with an allowlist before running even a noninteractive
/// shell (BASH_ENV). In particular, no 'env NAME=value' command puts a token on argv.
///
/// The home probe runs before Codex reads the profile. Disable background requests and give clients
/// that honor proxy settings a dead end for any nonlocal traffic, including Git's plugin lookups.
/// The proxy settings are a precaution, not a network sandbox.
fn clean_shell(scratch: &Path) -> anyhow::Result<String> {
    // Claude Code 2.1.353 also tries SSH at startup, outside the HTTP proxy.
    std::os::unix::fs::symlink("/bin/false", scratch.join("ssh"))?;
    let path = scratch.join("credential-shell");
    let shell = utf8(&path)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o700)
        .open(&path)?;
    file.write_all(
        br#"#!/usr/bin/python3 -IS
import os, sys
if len(sys.argv) != 5 or sys.argv[1:4] != ["-l", "-i", "-c"]:
    sys.exit(64)
keep = """
HOME PATH TERM COLORTERM TERM_PROGRAM TERM_PROGRAM_VERSION XDG_RUNTIME_DIR DBUS_SESSION_BUS_ADDRESS
CLAUDE_CONFIG_DIR CODEX_HOME ANTHROPIC_BASE_URL ANTHROPIC_AUTH_TOKEN FARHELM_CODEX_ENDPOINT_TOKEN
""".split()
env = {key: os.environ[key] for key in keep if key in os.environ}
env["PATH"] = os.path.dirname(__file__) + os.pathsep + env.get("PATH", os.defpath)
env.update(SHELL="/bin/sh", LANG="C.UTF-8", GIT_CONFIG_NOSYSTEM="1", GIT_ALLOW_PROTOCOL="file",
           DISABLE_AUTOUPDATER="1",
           DISABLE_TELEMETRY="1", CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1",
           NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost")
for key in ("HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy"):
    env[key] = os.environ["HTTP_PROXY"]
os.execve("/bin/sh", ["sh", "-c", sys.argv[4]], env)
"#,
    )?;
    Ok(shell.into())
}

/// A replacement character could send the vendor to a different home.
fn utf8(path: &Path) -> anyhow::Result<&str> {
    path.to_str()
        .with_context(|| format!("private drift path is not UTF-8: {}", path.display()))
}

/// Only the supervisor's snapshot may supply credentials. Shadow the caller's Anthropic variables
/// before injection so that a missed injection cannot forward them. The recorder strips FARHELM_*,
/// but refuse a direct invocation with an inherited Codex bearer too.
fn isolated_launch(
    scratch: &Path,
    home: &Path,
    config: &Path,
    proxy: &tokio::net::TcpSocket,
) -> anyhow::Result<SupervisorSeams> {
    ensure!(
        std::env::var_os(CODEX_ENDPOINT_TOKEN_ENV).is_none(),
        "run without an inherited Codex endpoint token"
    );
    let dead_end = format!("http://{}", proxy.local_addr()?);
    Ok(SupervisorSeams {
        user_home: Some(home.to_owned()),
        launch_shell: Some(clean_shell(scratch)?),
        launch_env: vec![
            ("HOME".into(), utf8(home)?.into()),
            ("CLAUDE_CONFIG_DIR".into(), utf8(config)?.into()),
            codex_home_launch_env(config)?,
            ("HTTP_PROXY".into(), dead_end.clone()),
            ("ANTHROPIC_BASE_URL".into(), dead_end),
            (
                "ANTHROPIC_AUTH_TOKEN".into(),
                "unexpected-inherited-token".into(),
            ),
        ],
        ..SupervisorSeams::default()
    })
}

/// Rotate the snapshot on the same supervisor and private home. Reusing the home exposes any bearer
/// the first run persisted. A new listener per launch keeps a late retry from answering the next check.
async fn execute(harness: LaunchHarness) -> DriftResult {
    let api = endpoint(harness).expect("registered endpoint");
    let profile = profile(harness).expect("registered drift profile");
    let mut selection = ordinary_selection(harness, &profile);
    // An unanswered trust dialog would keep the initial prompt from reaching the endpoint.
    selection.workspace_trust = Some(true);
    let scratch = farhelm_teststate::tempdir().context("create private launch shell directory")?;
    let home = farhelm_teststate::tempdir().context("create empty HOME")?;
    let config = farhelm_teststate::tempdir().context("create empty agent config")?;
    let config = config.path();
    // Reserve the proxy port for both launches without ever listening on it.
    let proxy = tokio::net::TcpSocket::new_v4().context("create proxy socket")?;
    proxy
        .bind(([127, 0, 0, 1], 0).into())
        .context("reserve proxy port")?;
    let seams = isolated_launch(scratch.path(), home.path(), config, &proxy)?;
    match api {
        Endpoint::Messages => write_private_file_sync(
            &config.join(".claude.json"),
            br#"{"hasCompletedOnboarding":true}"#,
            &RealFs,
        )
        .context("seed Claude onboarding")?,
        Endpoint::Responses => prepare_private_codex_home_without_auth(config)?,
    }
    let bearer = uuid::Uuid::new_v4().to_string();
    with_drift_supervisor_using(&profile, selection, None, seams, async |env, launch| {
        for token in [Some(bearer.as_str()), None] {
            let mut stub = capture::Stub::start().await;
            let snapshot = api.snapshot(stub.base_url(), token);
            let path = recipe_credentials::host_file(env.state);
            overwrite_private_file_sync(
                &path,
                &serde_json::to_vec(&snapshot).context("encode snapshot")?,
                &RealFs,
            )
            .context("publish agent-credentials")?;
            if let Endpoint::Responses = api
                && config
                    .join("auth.json")
                    .try_exists()
                    .context("check for Codex auth.json")?
            {
                return Err(anyhow::anyhow!("Codex home already has auth.json").into());
            }
            let extras = farhelm_helm::CreateExtras {
                prompt: Some("Reply OK. No tools.".into()),
                ..Default::default()
            };
            env.with_session(launch.clone(), extras, async |id| {
                let terminal = Terminal::attach(env.sup, env.client, id, true).await?;
                check_request(&mut stub, api, token, &terminal).await?;
                Ok(())
            })
            .await?;
        }
        Ok(())
    })
    .await
}

/// Startup probes may omit the bearer but must never leak another one. Require an exact match
/// on the first model POST, since a retry after a 401 could hide the mistake.
/// Claude Code 2.1.353 asked for a login with an empty token on 2026-12-19.
/// Keep failing in that case. Without a request there's no way to check the headers.
async fn check_request(
    stub: &mut capture::Stub,
    api: Endpoint,
    token: Option<&str>,
    terminal: &Terminal<'_>,
) -> anyhow::Result<()> {
    let path = api.path();
    let expected = token.map(|token| format!("Bearer {token}"));
    let request = tokio::time::timeout(START_LIMIT, async {
        loop {
            let request = tokio::select! {
                biased;
                request = stub.next() => request?,
                _ = pace() => {
                    // A generic 401 or signed-out footer can be normal here. Only the explicit
                    // refusal of the prompt establishes that Claude won't send the request.
                    let screen = terminal.host.screen_tail(SCREEN_BYTES).to_lowercase();
                    if screen.contains("not logged in · please run /login") {
                        if let (Endpoint::Messages, None) = (api, token) {
                            anyhow::bail!(
                                "Claude asked for login before POST {path} with an empty token. \
                                 This matches known Claude Code 2.1.353 behavior observed on 2026-12-19."
                            );
                        }
                        anyhow::bail!("agent requested login before POST {path} (token configured: {})", token.is_some());
                    }
                    continue;
                }
            };
            ensure!(!request.duplicate, "duplicate credential header");
            ensure!(request.api_key.is_none(), "unexpected x-api-key");
            ensure!(request.authorization.is_none() || request.authorization == expected,
                "unexpected Authorization (token configured: {})", token.is_some());
            if request.method == "POST" && request.path == path {
                break Ok::<_, anyhow::Error>(request);
            }
        }
    })
    .await
    .with_context(|| {
        format!(
            "no POST {path}, agent {:?}\n{}",
            terminal.host.liveness(),
            terminal.diagnostics()
        )
    })??;
    ensure!(
        request.authorization == expected,
        "POST {path} had unexpected Authorization (token configured: {})",
        token.is_some()
    );
    println!(
        "POST {path} confirmed {}, no x-api-key",
        if token.is_some() {
            "Authorization: Bearer <synthetic token>"
        } else {
            "no Authorization"
        }
    );
    Ok(())
}

/// A new endpoint format needs both a live case and a decision about how to recognize its request.
#[farhelm_testtrace::test]
fn every_endpoint_has_a_drift_case() {
    for &kind in LaunchHarness::ALL {
        assert_eq!(
            HARNESSES.contains(&kind),
            endpoint(kind).is_some(),
            "{kind:?}"
        );
    }
}

/// An ordinary login shell could load credentials from an rc file even after the runner scrubbed its
/// environment. Exercise both sources of interference and preserve empty as distinct from absent.
#[farhelm_testtrace::test]
fn clean_shell_passes_only_managed_credentials() -> anyhow::Result<()> {
    let scratch = farhelm_teststate::tempdir()?;
    let path = scratch.path();
    let shell = clean_shell(path)?;
    let rc = path.join(".profile");
    std::fs::write(&rc, "exit 42\n")?;
    for token in ["synthetic", ""] {
        let result = std::process::Command::new(&shell)
            .env_clear()
            .env("HOME", path)
            .env("HTTP_PROXY", "dead-end")
            .env("BASH_ENV", &rc)
            .env("ENV", &rc)
            .env("ANTHROPIC_API_KEY", "ambient")
            .env("OPENAI_API_KEY", "ambient")
            .env("OPENAI_BASE_URL", "ambient")
            .env("ANTHROPIC_BASE_URL", "loopback")
            .env("ANTHROPIC_AUTH_TOKEN", token)
            .env(CODEX_ENDPOINT_TOKEN_ENV, "codex")
            .args(["-l", "-i", "-c", r#"test -z "$ENV$BASH_ENV$ANTHROPIC_API_KEY$OPENAI_API_KEY$OPENAI_BASE_URL" &&
printf '%s|%s|%s' "$ANTHROPIC_BASE_URL" "${ANTHROPIC_AUTH_TOKEN-unset}" "$FARHELM_CODEX_ENDPOINT_TOKEN""#])
            .output()?;
        assert!(
            result.status.success(),
            "clean shell failed: {:?}",
            result.status
        );
        assert_eq!(result.stdout, format!("loopback|{token}|codex").as_bytes());
    }
    Ok(())
}

/// One loopback endpoint per launch. Nothing here forwards a request or needs a
/// successful model response. By the time the client gets a 401 we have the
/// evidence we need.
mod capture {
    use std::net::SocketAddr;
    use std::time::Duration;

    use futures_util::stream::{self, StreamExt};
    use tokio::io::{self, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::mpsc;
    use tokio::task::JoinSet;
    use tokio::time::timeout;

    /// Keep the two credential headers separate. An empty header still counts
    /// as present. Deliberately no Debug, even with synthetic tokens.
    pub(super) struct Request {
        pub(super) method: String,
        pub(super) path: String,
        pub(super) authorization: Option<String>,
        pub(super) api_key: Option<String>,
        pub(super) duplicate: bool,
    }

    /// Dropping the set cancels the listener and all in-flight connections,
    /// including when a drift assertion unwinds.
    pub(super) struct Stub {
        address: SocketAddr,
        requests: mpsc::Receiver<io::Result<Request>>,
        _server: JoinSet<()>,
    }

    impl Stub {
        /// Bind before returning so even a request during CLI startup reaches us.
        pub(super) async fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let (tx, requests) = mpsc::channel(32);
            let mut server = JoinSet::new();
            server.spawn(async move {
                // A client may open an idle connection before sending the
                // interesting request on a second one. Keep both in this task.
                stream::unfold(Some(listener), |listener| async move {
                    let listener = listener?;
                    match listener.accept().await {
                        Ok((socket, _)) => Some((Ok(socket), Some(listener))),
                        Err(error) => Some((Err(error), None)),
                    }
                })
                .for_each_concurrent(8, |socket| async {
                    let result = match socket {
                        Ok(socket) => match timeout(Duration::from_secs(10), capture(socket)).await
                        {
                            Ok(Some(request)) => Ok(request),
                            _ => return,
                        },
                        Err(error) => Err(error),
                    };
                    let _ = tx.send(result).await;
                })
                .await;
            });
            Self {
                address,
                requests,
                _server: server,
            }
        }

        pub(super) fn base_url(&self) -> String {
            format!("http://{}", self.address)
        }

        /// The caller sets one deadline across startup traffic and the API request.
        pub(super) async fn next(&mut self) -> io::Result<Request> {
            self.requests
                .recv()
                .await
                .ok_or_else(|| io::Error::other("loopback listener stopped"))?
        }
    }

    /// Only complete HTTP/1.1 headers count. Ignore abandoned connections,
    /// and never interpret a line in the prompt as a credential header.
    async fn capture(socket: TcpStream) -> Option<Request> {
        let mut input = BufReader::new(socket).take(64 * 1024);
        let mut line = String::new();
        input.read_line(&mut line).await.ok()?;
        let mut words = line.split_ascii_whitespace();
        let method = words.next()?.to_owned();
        // The CLI may add query parameters to the API path. Keep just
        // the route the caller needs to distinguish it from startup probes.
        let path = words.next()?.split('?').next()?.to_owned();
        if words.next()? != "HTTP/1.1" || words.next().is_some() {
            return None;
        }
        let mut request = Request {
            method,
            path,
            authorization: None,
            api_key: None,
            duplicate: false,
        };
        let mut length = 0;
        loop {
            line.clear();
            input.read_line(&mut line).await.ok()?;
            let line = line.strip_suffix("\r\n")?;
            if line.is_empty() {
                break;
            }
            let (name, value) = line.split_once(':')?;
            let value = value.trim_ascii();
            let field = if name.eq_ignore_ascii_case("authorization") {
                &mut request.authorization
            } else if name.eq_ignore_ascii_case("x-api-key") {
                &mut request.api_key
            } else {
                if name.eq_ignore_ascii_case("content-length") {
                    length = value.parse::<u64>().ok()?;
                }
                continue;
            };
            request.duplicate |= field.replace(value.to_owned()).is_some();
        }

        // Closing with unread bytes can reset the connection and cost the
        // client the reply. Drain ordinary fixed-length bodies without storing
        // them. For other framing or oversized bodies the reply is best effort.
        input.set_limit(length.min(8 * 1024 * 1024));
        let _ = io::copy(&mut input, &mut io::sink()).await;
        let _ = input
            .into_inner()
            .into_inner()
            .write_all(
                b"HTTP/1.1 401 Unauthorized\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
            )
            .await;
        Some(request)
    }

    /// Exercise the same listener twice. The second request has a header-like
    /// body but must carry neither the first request's token nor the body's.
    #[farhelm_testtrace::test]
    async fn credentials_belong_to_one_request() {
        let mut stub = Stub::start().await;
        timeout(Duration::from_secs(15), async {
            for headers in ["aUtHoRiZaTiOn: Bearer test\r\nX-Api-Key: key\r\n", ""] {
                let mut socket = TcpStream::connect(stub.address).await.unwrap();
                let body = "Authorization: from body\r\n";
                let wire = format!(
                    "POST /v1/messages?beta=true HTTP/1.1\r\nHost: {}\r\n{headers}Content-Length: {}\r\n\r\n{body}",
                    stub.address, body.len()
                );
                socket.write_all(wire.as_bytes()).await.unwrap();
                let mut response = String::new();
                socket.take(1024).read_to_string(&mut response).await.unwrap();
                assert!(response.starts_with("HTTP/1.1 401 "));
                let request = stub.next().await.unwrap();
                assert!(!request.duplicate);
                assert_eq!(request.method, "POST");
                assert_eq!(request.path, "/v1/messages");
                if headers.is_empty() {
                    assert!(request.authorization.is_none() && request.api_key.is_none());
                } else {
                    assert!(request.authorization.as_deref() == Some("Bearer test"));
                    assert!(request.api_key.as_deref() == Some("key"));
                }
            }
        }).await.expect("loopback request did not complete");
    }

    /// A detached accept loop would hold the sender forever. Observe its
    /// release directly so another test reusing the port cannot affect us.
    #[farhelm_testtrace::test]
    async fn dropping_the_stub_stops_the_listener() {
        let mut requests = {
            let stub = Stub::start().await;
            assert!(stub.requests.is_empty() && !stub.requests.is_closed());
            stub.requests
        };
        assert!(
            timeout(Duration::from_secs(5), requests.recv())
                .await
                .expect("listener still running")
                .is_none()
        );
    }
}
