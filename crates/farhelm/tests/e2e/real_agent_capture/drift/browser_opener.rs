//! Exercise browser login up to the owning helm. We never visit the URL, answer the login prompt or wait for
//! the OAuth callback. Delete owns the listener even if the check fails. Keep the URL (including OAuth state)
//! out of diagnostics, including the usual drift terminal dumps.

use super::*;
use crate::agent_relay::{ScriptedHandler, connect_helm};
use crate::host_creates::script;
use farhelm_proto::{AgentReply, AgentVerb};
use std::fs;

drift_cases!(execute; drift_codex => Codex, drift_claude => Claude);

/// Give both Claude runs the same time to reach the relay after the login link appears. The control has to
/// succeed within this window for the missing template request to mean anything.
const REQUEST_WINDOW: Duration = Duration::from_secs(10);

/// Only Claude needs a control. A missing request alone can't tell us whether Claude tried BROWSER at all.
#[derive(Clone, Copy, Debug)]
enum Opener {
    Template,
    /// The synthetic login starts no callback listener and needs no free port.
    Synthetic,
    ClaudeTemplate,
    ClaudeControl,
}

/// Keep the coverage decision next to the login invocation. These are login subcommands. We want no model,
/// hook or daemon options from a composed agent launch. Plain commands still use the real launch shim.
#[warn(clippy::wildcard_enum_match_arm)]
fn login(harness: LaunchHarness) -> Option<(&'static str, Opener)> {
    use LaunchHarness::*;
    match harness {
        Codex => Some(("codex login", Opener::Template)),
        Claude => Some(("claude auth login", Opener::ClaudeTemplate)),
        Antigravity | AntigravityAcp | ClaudeDirect | CodexDirect | Bash | Cursor | Custom
        | Goose | Grok | GrokBuild | Muse | Omp | OpenCode | Pi | Zsh => None,
    }
}

/// Give the control its own home and listener, after deleting the template session.
async fn execute(harness: LaunchHarness) -> DriftResult {
    let profile = profile(harness).expect("a browser case has a CLI");
    let (command, opener) = login(harness).expect("a browser case has a login command");
    check_login(harness, &profile, command, opener).await?;
    if let Opener::ClaudeTemplate = opener {
        check_login(harness, &profile, command, Opener::ClaudeControl).await?;
    }
    Ok(())
}

/// Start the shim without startup files, inherited credentials or vendor configuration. The scope wrapper still
/// needs the user bus. The command drops that access and limits PATH before login so a CLI falling back to a
/// desktop opener can't find one. npm-installed CLIs may need node via /usr/bin/env.
fn isolated_launch(
    root: &Path,
    binary: &str,
    opener: Opener,
    command: &str,
) -> anyhow::Result<(SupervisorSeams, String)> {
    let home = root.join("home");
    let bin = root.join("bin");
    fs::create_dir(&home)?;
    fs::create_dir(home.join(".codex"))?;
    fs::create_dir(home.join(".claude"))?;
    fs::create_dir(&bin)?;
    for name in [binary, "node", "sh"] {
        if let Some(path) = which_binary(name) {
            std::os::unix::fs::symlink(std::path::absolute(path)?, bin.join(name))?;
        }
    }

    let (browser, expected) = match opener {
        Opener::Template | Opener::Synthetic | Opener::ClaudeTemplate => (
            "unset BROWSER",
            format!("{} agent open-url -- %s", farhelm_bin()),
        ),
        Opener::ClaudeControl => {
            // Use the very same route to observe the single argument. Only the syntax of BROWSER differs.
            // Claude can ignore the exit status. Leave a marker for argument errors without recording the URL.
            let control = script(
                &root.join("control"),
                &format!(
                    r#"[ "$#" = 1 ] || {{ : > "$HOME/bad-argument-count"; exit 68; }}
exec {} agent open-url -- "$1""#,
                    shell_words::quote(farhelm_bin())
                ),
            );
            (
                r#"export BROWSER="$root/control""#,
                control.to_str().expect("private path is UTF-8").to_owned(),
            )
        }
    };
    let shell = script(
        &root.join("login-shell"),
        &format!(
            r#"[ "$#" = 4 ] && [ "$1" = -l ] && [ "$2" = -i ] && [ "$3" = -c ] || exit 64
root=${{0%/*}}
[ "$BROWSER" = outer-browser ] || exit 66
{browser}
exec /usr/bin/env -i PATH="$PATH" TERM="$TERM" HOME="$root/home" \
    CODEX_HOME="$root/home/.codex" CLAUDE_CONFIG_DIR="$root/home/.claude" \
    DISABLE_AUTOUPDATER=1 ${{BROWSER+"BROWSER=$BROWSER"}} \
    ${{XDG_RUNTIME_DIR+"XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR"}} \
    ${{DBUS_SESSION_BUS_ADDRESS+"DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS"}} \
    /bin/sh -c "$4""#
        ),
    );
    let seams = SupervisorSeams {
        launch_shell: Some(shell.to_str().expect("private path is UTF-8").into()),
        // Exercise a launch from inside an existing remote session even when the runner scrubbed BROWSER.
        launch_env: vec![("BROWSER".into(), "outer-browser".into())],
        ..SupervisorSeams::default()
    };
    // Record the installed version for the positive drift report.
    let version = match opener {
        Opener::ClaudeTemplate => "claude --version > version || exit 65",
        Opener::Template | Opener::Synthetic | Opener::ClaudeControl => "",
    };
    // Refuse to start the vendor if the build path couldn't be represented in BROWSER. Otherwise Claude's
    // negative check could pass without ever testing the template.
    let command = format!(
        r#"[ "$BROWSER" = {} ] || exit 67
unset XDG_RUNTIME_DIR DBUS_SESSION_BUS_ADDRESS
export PATH="$HOME/../bin"
{version}
exec {command}"#,
        shell_words::quote(&expected)
    );
    Ok((seams, command))
}

/// Wait for the forwarding acknowledgement before Create. Use a separate answering connection for the
/// recorder (R-SJNQK, R-3Y589).
async fn check_login(
    harness: LaunchHarness,
    profile: &Harness,
    command: &str,
    opener: Opener,
) -> DriftResult {
    let root = farhelm_teststate::tempdir().map_err(anyhow::Error::from)?;
    let (seams, command) = isolated_launch(root.path(), profile.binary, opener, command)?;
    with_drift_supervisor_using(profile, ordinary_selection(harness, profile), None, seams, async |env, _| {
        let handler = ScriptedHandler::answering(AgentReply::UrlOpened {});
        let helm = connect_helm(env.sup, handler.clone()).await;
        helm.set_browser_forwarding(true).await?;
        // Codex 0.179.0 uses localhost:1455. Avoid risking cancellation of an existing login. A bind probe
        // never contacts the listener, but another login can still take the port before Codex binds it.
        if let Opener::Template = opener {
            tokio::net::TcpSocket::new_v4()
                .and_then(|socket| socket.bind(([127, 0, 0, 1], 1455).into()))
                .map_err(|error| {
                    DriftError::CouldNotRun(format!(
                        "Codex login port 127.0.0.1:1455 unavailable: {error}"
                    ))
                })?;
        }
        env.with_plain_session(command, async |id| {
            let host = env.sup.agent_host_for_test(id).await.ok_or_else(|| anyhow::anyhow!("no login terminal"))?;
            tokio::select! {
                biased;
                _ = helm.closed() => Err(anyhow::anyhow!("owning helm disconnected during login").into()),
                result = observe(&host, &handler, id, opener, env.work, root.path()) => result.map_err(Into::into),
            }
        }).await
    }).await
}

/// Account for screen row breaks (R-DRWQE). Rejoin full rows only, preserving query order, escaping
/// and case. Claude Code 2.1.353 prints an opaque query. Accept it only at its authorization endpoint so a
/// help link or the local callback cannot satisfy the negative check.
fn authorization_url(screen: &str) -> Option<String> {
    let mut joined = String::new();
    for row in screen.lines() {
        joined.push_str(row);
        if row.len() != usize::from(COLS) {
            joined.push('\n');
        }
    }
    joined
        .split_whitespace()
        .find(|word| manual_link(word) || code_flow(word).is_some())
        .map(str::to_owned)
}

/// Claude's manual link has no query fields to compare with the browser's authorization request.
fn manual_link(url: &str) -> bool {
    url.strip_prefix("https://claude.ai/oauth/authorize?")
        .is_some_and(|token| {
            !token.is_empty()
                && token
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        })
}

/// Recognize the authorization request without normalizing either string for the equality check.
fn code_flow(raw: &str) -> Option<reqwest::Url> {
    let url = reqwest::Url::parse(raw).ok()?;
    let valid = url.scheme() == "https"
        && url
            .query_pairs()
            .any(|(key, value)| key == "response_type" && value == "code")
        && url
            .query_pairs()
            .any(|(key, value)| key == "state" && !value.is_empty());
    valid.then_some(url)
}

/// Codex must pass exactly what it prints. Claude Code 2.1.353 prints a manual link and sends a separate
/// browser link. The session ties them to one login. We can check the browser URL's shape, but the manual
/// link tells us nothing about whether their OAuth state is the same.
fn matches_login(opener: Opener, printed: &str, opened: &str) -> bool {
    printed == opened
        || (matches!(opener, Opener::ClaudeControl | Opener::ClaudeTemplate)
            && manual_link(printed)
            && opened.starts_with("https://claude.com/cai/oauth/authorize?")
            && code_flow(opened).is_some_and(|url| {
                url.query_pairs()
                    .any(|(key, value)| key == "code" && !value.is_empty())
                    && url.query_pairs().any(|(key, value)| {
                        key == "redirect_uri"
                            && reqwest::Url::parse(&value).is_ok_and(|callback| {
                                callback.scheme() == "http"
                                    && callback.host_str() == Some("localhost")
                            })
                    })
            }))
}

/// Codex can return from spawning BROWSER before its request arrives. Allow the two observations in either order,
/// and keep sampling through partial screen updates. Claude's no-request window starts only at its printed URL.
async fn observe(
    host: &HostTerminal,
    handler: &ScriptedHandler,
    id: &str,
    opener: Opener,
    work: &Path,
    root: &Path,
) -> anyhow::Result<()> {
    let start = tokio::time::Instant::now();
    let mut printed_at = None;
    loop {
        let url = authorization_url(&host.screen_tail(SCREEN_BYTES));
        let opened = handler
            .asked
            .lock()
            .unwrap()
            .iter()
            .find_map(|(session, verb)| match verb {
                AgentVerb::OpenUrl { url } if session == id => Some(url.clone()),
                _ => None,
            });
        let matched = url
            .as_deref()
            .zip(opened.as_deref())
            .is_some_and(|(printed, opened)| matches_login(opener, printed, opened));
        // Even a new URL format or an immediate CLI exit must leave the template delivery visible.
        if let Opener::ClaudeTemplate = opener
            && opened.is_some()
        {
            let version = fs::read_to_string(work.join("version")).unwrap_or_default();
            let version = version
                .split_whitespace()
                .next()
                .filter(|s| s.chars().all(|ch| ch.is_ascii_digit() || ch == '.'))
                .unwrap_or("unknown");
            anyhow::bail!(
                "positive drift: Claude Code {version} sent OpenUrl through the %s template (recognized login: {matched}). Revisit R-C9DAM"
            );
        }
        let live = host.liveness();
        anyhow::ensure!(
            matches!(live, Liveness::Running { child: Some(_) }),
            "login ended before the opener check (64 shell arguments, 65 version probe, 66 missing outer BROWSER, 67 wrong launch BROWSER): {live:?}"
        );
        anyhow::ensure!(
            !root.join("home/bad-argument-count").exists(),
            "Claude called the control with the wrong argument count"
        );
        if matched {
            return Ok(());
        }
        if url.is_some() {
            let since = *printed_at.get_or_insert_with(tokio::time::Instant::now);
            if since.elapsed() >= REQUEST_WINDOW {
                anyhow::ensure!(
                    opened.is_none(),
                    "{opener:?} sent an OpenUrl that did not match the observed login"
                );
                anyhow::ensure!(
                    matches!(opener, Opener::ClaudeTemplate),
                    "{opener:?} login still running, printed its authorization URL but sent no OpenUrl"
                );
                return Ok(());
            }
        } else if start.elapsed() >= START_LIMIT {
            anyhow::bail!(
                "login still running without a recognizable authorization URL (OpenUrl received: {})",
                opened.is_some()
            );
        }
        pace().await;
    }
}

/// A newly added login needs an ignored entry point for the runner to discover it. Keep the reverse true too.
#[farhelm_testtrace::test]
fn exactly_the_supported_logins_have_cases() {
    for &harness in LaunchHarness::ALL {
        assert_eq!(
            HARNESSES.iter().filter(|&&case| case == harness).count(),
            usize::from(login(harness).is_some()),
            "{harness:?}"
        );
    }
}

/// A prefix match could miss a lost query argument. Only row breaks inside the URL may disappear.
#[farhelm_testtrace::test]
fn authorization_preserves_the_entire_wrapped_query() {
    let url = format!(
        "https://example.invalid/oauth?response_type=code&state={}&redirect_uri=a%2Fb",
        "Ab".repeat(100)
    );
    let mut screen = String::from("https://example.invalid/help\n");
    assert_eq!(authorization_url(&screen), None);
    for chunk in url.as_bytes().chunks(COLS.into()) {
        screen.push_str(std::str::from_utf8(chunk).unwrap());
        screen.push('\n');
    }
    screen.push_str("Waiting for login");
    assert_eq!(authorization_url(&screen).as_deref(), Some(url.as_str()));
}

/// Claude can hide the OAuth parameters in a single token. Require the whole token and the exact endpoint
/// so an unrelated link cannot start the no-request window.
#[farhelm_testtrace::test]
fn claude_accepts_an_opaque_query_only_on_its_authorization_endpoint() {
    let url = "https://claude.ai/oauth/authorize?Test_42-Ab";
    assert_eq!(authorization_url(url).as_deref(), Some(url));
    for other in [
        "https://claude.ai/oauth/authorize?",
        "https://claude.ai/help?Test_42-Ab",
        "https://claude.ai/oauth/authorize?help=true",
    ] {
        assert_eq!(authorization_url(other), None);
    }
}

/// Only Claude can satisfy the check with a different browser URL. A link to an unrelated site, a nonlocal
/// callback or a missing authorization parameter would leave the control unproven.
#[farhelm_testtrace::test]
fn only_claude_can_send_a_distinct_browser_login() {
    let manual = "https://claude.ai/oauth/authorize?Test_42-Ab";
    let browser = "https://claude.com/cai/oauth/authorize?response_type=code&state=Test&code=Abcd&redirect_uri=http%3A%2F%2Flocalhost%2Fcallback";
    assert!(matches_login(Opener::Template, browser, browser));
    assert!(!matches_login(Opener::Template, manual, browser));
    for opener in [Opener::ClaudeTemplate, Opener::ClaudeControl] {
        assert!(matches_login(opener, manual, browser));
        for other in [
            browser.replace("claude.com", "example.invalid"),
            browser.replace("localhost", "localhost.example.invalid"),
            browser.replace("http%", "https%"),
            browser.replace("state=Test", "state="),
            browser.replace("code=Abcd", "code="),
            browser.replace("response_type=code", "response_type=token"),
        ] {
            assert!(!matches_login(opener, manual, &other));
        }
    }
}

/// The case's login shell removes the outer BROWSER so the shim can supply its template. Exercise both with
/// an explicit child environment and a synthetic login so the ordinary test suite needs no installed vendor.
#[farhelm_testtrace::test]
async fn the_case_shell_hides_an_outer_browser_from_the_shim() {
    let mut probe = profile(LaunchHarness::Codex).unwrap();
    probe.binary = "bash";
    let command = r#"bash -c 'url="https://example.invalid/auth?response_type=code&state=Test"
echo "$url"
"$1" agent open-url -- "$url" || exit 1
read -r answer' probe "${BROWSER% agent open-url -- %s}""#;
    check_login(LaunchHarness::Codex, &probe, command, Opener::Synthetic)
        .await
        .unwrap();
}
