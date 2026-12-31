//! A launch check must see the same login environment and wrapper as
//! the agent. It gets no session credentials and owns no live conversation.

use farhelm_proto::text::shell_quote;
use std::path::Path;
use tokio::io::{AsyncBufRead, AsyncBufReadExt};

/// The caller supplies the authorized, fully composed argv. Quote each
/// word through the login shell so the check can't reinterpret the wrapper.
pub(super) fn command(
    mut shell: std::process::Command,
    cwd: &str,
    bin_dir: &Path,
    argv: &[String],
) -> Option<tokio::process::Command> {
    if !Path::new(cwd).is_absolute() || argv.is_empty() {
        return None;
    }
    // The shared shell also probes terminal agents. Match agent_host_child_env
    // before login files choose a PATH based on the advertised terminal.
    shell.env_remove("TERM").env_remove("COLORTERM");
    // Restore the directory and PATH after the rc files have run. Strip
    // session credentials both on entry and at exec in case startup set
    // them again. Wait for the marker before putting anything on stdin.
    crate::launch::scrub_session_identity(&mut shell);
    shell.env_remove(crate::recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV);
    let check = r#"cd -P "$1" && export PATH="$2${PATH:+:$PATH}" &&
        unset TERM COLORTERM FARHELM_SESSION_TOKEN FARHELM_SUPERVISOR_SOCK FARHELM_CODEX_ENDPOINT_TOKEN &&
        shift 2 && printf '\000' && exec "$@""#;
    let args = [check, "sh", cwd, bin_dir.to_str()?]
        .into_iter()
        .chain(argv.iter().map(String::as_str))
        .map(shell_quote)
        .collect::<Vec<_>>()
        .join(" ");
    shell.args(["-l", "-i", "-c", &format!("exec /bin/sh -c {args}")]);
    Some(shell.into())
}

/// Startup files can print a banner or read stdin. Discard their output
/// up to the marker before sending a request. The caller bounds the
/// reader and includes this wait in the protocol deadline.
pub(super) async fn started(stdout: &mut (impl AsyncBufRead + Unpin)) -> bool {
    let mut startup = Vec::new();
    stdout.read_until(0, &mut startup).await.is_ok() && startup.last() == Some(&0)
}
