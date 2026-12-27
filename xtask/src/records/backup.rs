//! `records backup --dest <dir>`: a fast-forward-only mirror of the records repo in a local bare repo.
//!
//! The records repo lives in Cloudflare Artifacts, which documents nothing about refusing force pushes or ref
//! deletion, so a bad push could rewrite history there. The backup is the guard: it fetches every branch with the
//! refspec `refs/heads/*:refs/heads/*` (no leading `+`), so git refuses any update that is not a fast-forward and the
//! backup keeps the history it already had. Only a refused update whose new commit does not contain the old one is
//! reported as a rewritten history; a ref the backup repo could not update for a local reason (a stale lock, a full
//! disk) is a failed fetch. A refusal, like every other failure, exits 1 and sends one notification when the host has
//! an ntfy topic file (`~/.farhelm-ntfy-topic`), through the checkout's `scripts/plans-landing/notify.sh` (the same
//! send every plans notification uses). The message is one line in product terms with no paths, because ntfy.sh is a
//! third party.
//!
//! It assumes nothing about the host beyond the config's `remote` and `[artifacts]` table and the API token file: it
//! mints its own short-lived `read` repo token for each run (`POST {api_base}/accounts/{account_id}/artifacts/
//! namespaces/{namespace}/tokens` with `{"repo", "scope": "read", "ttl": 600}`), so the host needs no repo token, and
//! the minted token goes to git as a Bearer header the same way slot clones send theirs. No slot is needed: backup can
//! run from any Farhelm checkout.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use super::config::{self, Artifacts, Config};
use super::git::{BACKUP_MIN_GIT, Git};
use super::remote::{self, Step};
use super::retry::{self, Retries};
use super::{Context, Failure};

/// Lifetime of the minted read token: long enough for a slow fetch, short enough that a leaked one is worth little.
const READ_TOKEN_TTL_SECONDS: u64 = 600;

/// Why a backup failed, in the words of the notification. Each is one line with no paths or host details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cause {
    Setup,
    Mint,
    Fetch,
    Rewritten,
}

impl Cause {
    fn notification(self) -> &'static str {
        match self {
            Self::Setup => {
                "agent-records backup failed: the backup could not start (config, token file, git version or backup repo)"
            }
            Self::Mint => {
                "agent-records backup failed: could not mint a read token from Cloudflare"
            }
            Self::Fetch => "agent-records backup failed: could not fetch from the records repo",
            Self::Rewritten => {
                "agent-records backup refused a rewritten history in the records repo; the backup kept the old history"
            }
        }
    }
}

/// Runs the backup and, when it fails, sends the failure notification before returning the failure.
pub fn run_and_notify(context: &Context, config_path: &Path, dest: &Path) -> Result<(), Failure> {
    let result = run(context, config_path, dest);
    if let Err((cause, _)) = &result {
        notify(context, cause.notification());
    }
    result.map_err(|(_, failure)| failure)
}

fn run(context: &Context, config_path: &Path, dest: &Path) -> Result<(), (Cause, Failure)> {
    let config: Config =
        config::load(config_path, context.home.as_deref()).map_err(|f| (Cause::Setup, f))?;
    run_with(&config, config_path, dest).map_err(|(cause, failure)| {
        // The remote URL and the mint URL both carry the Cloudflare account id; neither belongs in a message that may
        // be copied into a log or report.
        let mut failure = failure.redact_remote(&config.remote);
        if let Some(artifacts) = &config.artifacts {
            failure.message = failure
                .message
                .replace(&artifacts.account_id, "<account id>");
        }
        (cause, failure)
    })
}

/// The backup proper, once the config is loaded. `dest` is absolute (the command line insists).
fn run_with(config: &Config, config_path: &Path, dest: &Path) -> Result<(), (Cause, Failure)> {
    let setup = |f: Failure| (Cause::Setup, f);
    let artifacts = config.artifacts.as_ref().ok_or_else(|| {
        setup(Failure::failed(format!(
            "{} has no [artifacts] table, which backup needs",
            config_path.display()
        )))
    })?;
    // Before the mint, so an old git costs no token and is reported as a setup problem rather than as the failed fetch
    // its rejection of `--porcelain` would otherwise look like.
    Git::require_version(BACKUP_MIN_GIT, "`records backup`").map_err(setup)?;
    let api_token =
        config::read_secret(&artifacts.api_token_file, "api_token_file").map_err(setup)?;
    let token = mint_read_token(artifacts, &api_token).map_err(|f| (Cause::Mint, f))?;
    let git = Git::new(Some(token)).for_remote(&config.remote);
    ensure_bare_repo(&git, dest).map_err(setup)?;

    // --porcelain makes each ref's outcome a machine-readable line, so a refused non-fast-forward is told apart from
    // a transport failure without matching prose.
    let mut retries = Retries::new();
    // The response text is left out of the trace: the first backup downloads the whole repo (`GitCall::traced`).
    let output = git
        .at(dest)
        .args([
            "fetch",
            "--porcelain",
            "--no-tags",
            "--no-write-fetch-head",
            &config.remote,
            "refs/heads/*:refs/heads/*",
        ])
        .traced(false)
        .output_with_retries(Step::ListAndFetch, &mut retries)
        .map_err(|f| (Cause::Fetch, f))?;
    if output.status.success() {
        return Ok(());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    // Only a refused update that would have lost commits is a rewrite. A refusal whose ancestry cannot be read (the new
    // commit never arrived, say) stays a fetch failure: the rewritten-history alarm must not fire on a guess.
    let rewritten = refused_updates(&stdout)
        .any(|(old, new)| matches!(git.is_ancestor(dest, old, new), Ok(false)));
    let cause = if rewritten {
        Cause::Rewritten
    } else {
        Cause::Fetch
    };
    // Refused updates mean the transfer itself worked, so the remote's failure report would mislead.
    let failure = if rewritten {
        Failure::failed(format!(
            "the records repo's history was rewritten; the backup refused the non-fast-forward update and is unchanged: \
             {} {}",
            stdout.trim(),
            stderr.trim()
        ))
    } else if refused_updates(&stdout).next().is_some() {
        Failure::failed(format!(
            "fetching the records repo failed: the backup repo could not take an update: {} {}",
            stdout.trim(),
            stderr.trim()
        ))
    } else {
        remote::failure(
            "fetching the records repo for the backup",
            retries.attempts(),
            git.token_expires(),
        )
    };
    Err((cause, failure))
}

/// The `(old, new)` object ids of every ref update `git fetch --porcelain` reports as refused (`! <old> <new> <ref>`),
/// skipping new refs (an all-zero old id), which have no history to rewrite.
///
/// A `!` line alone does not mean a rewritten history: git uses it for any update it could not make, a non-fast-forward
/// or a local failure such as a stale `.lock` file, a full disk or a permission error, and the porcelain format has no
/// column saying which. The caller tells them apart by ancestry: only an update whose new commit does not contain the
/// old one is a rewrite. The objects are already in the backup repo by then, since fetch downloads them before it
/// updates any ref.
fn refused_updates(porcelain: &str) -> impl Iterator<Item = (&str, &str)> {
    porcelain.lines().filter_map(|line| {
        let mut fields = line.strip_prefix("! ")?.split(' ');
        let old = fields.next()?;
        let new = fields.next()?;
        (!old.bytes().all(|b| b == b'0')).then_some((old, new))
    })
}

/// Creates the bare backup repo on first use; refuses an existing directory that is not a bare repo.
fn ensure_bare_repo(git: &Git, dest: &Path) -> Result<(), Failure> {
    if !dest.exists() {
        let parent = dest.parent().unwrap_or(Path::new("/"));
        fs::create_dir_all(parent)
            .map_err(|e| Failure::failed(format!("cannot create {}: {e}", parent.display())))?;
        git.at(parent)
            .args(["init", "--bare", "-q", "--initial-branch=main"])
            .args([dest])
            .run()?;
        return Ok(());
    }
    let output = git
        .at(dest)
        .args(["rev-parse", "--is-bare-repository"])
        .output()?;
    if output.status.success() && output.text() == "true" {
        Ok(())
    } else {
        Err(Failure::failed(format!(
            "{} exists but is not a bare git repo",
            dest.display()
        )))
    }
}

/// Mints a `read` repo token through the Cloudflare REST API. The API token goes only into the request's
/// Authorization header; neither token appears in an error message.
///
/// A server error or a failed connection is retried (`retry` module). An attempt that did mint a token before its answer
/// was lost leaves only an unused token behind, which expires within minutes.
fn mint_read_token(artifacts: &Artifacts, api_token: &str) -> Result<String, Failure> {
    let url = format!(
        "{}/accounts/{}/artifacts/namespaces/{}/tokens",
        artifacts.api_base, artifacts.account_id, artifacts.namespace
    );
    let body = serde_json::json!({ "repo": artifacts.repo, "scope": "read", "ttl": READ_TOKEN_TTL_SECONDS }).to_string();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        // The API's error envelope explains a 4xx better than the status alone, so read the body on every status.
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .into();
    let post = || -> Result<(u16, String), ureq::Error> {
        let mut response = agent
            .post(&url)
            .header("Authorization", &format!("Bearer {api_token}"))
            .header("Content-Type", "application/json")
            .send(&body)?;
        let status = response.status().as_u16();
        Ok((status, response.body_mut().read_to_string()?))
    };
    let mut retries = Retries::new();
    loop {
        let answer = post();
        let transient = match &answer {
            Ok((status, _)) => retry::is_transient_status(*status),
            Err(_) => true,
        };
        if transient && retries.wait() {
            continue;
        }
        let note = retries.note();
        let (status, text) = answer.map_err(|e| {
            Failure::failed(format!("minting a read token at {url} failed{note}: {e}"))
        })?;
        return parse_mint_response(status, &text).map_err(|message| {
            Failure::failed(format!("minting a read token at {url}{note}: {message}"))
        });
    }
}

/// Extracts the token from Cloudflare's v4 envelope: `{"success": true, "errors": [], "result": {"plaintext": ...}}`.
///
/// The token create route returns the token string as `result.plaintext` (with `id`, `scope` and `expires_at` beside
/// it), per Cloudflare's Artifacts REST API docs. On failure the envelope's `errors[].message` texts are reported, never
/// the raw body, which might carry a token.
fn parse_mint_response(status: u16, body: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(body)
        .map_err(|_| format!("HTTP {status} with a response that is not JSON"))?;
    let success = value.get("success").and_then(serde_json::Value::as_bool) == Some(true);
    let token = value
        .pointer("/result/plaintext")
        .and_then(serde_json::Value::as_str)
        .filter(|t| !t.is_empty());
    match token {
        Some(token) if success && (200..300).contains(&status) => {
            if token.chars().any(char::is_control) {
                Err("the minted token contains control characters".to_string())
            } else {
                Ok(token.to_string())
            }
        }
        _ => {
            let errors: Vec<String> = value
                .get("errors")
                .and_then(serde_json::Value::as_array)
                .map(|errors| {
                    errors
                        .iter()
                        .map(|e| {
                            let code = e.get("code").map(|c| c.to_string()).unwrap_or_default();
                            let message = e
                                .get("message")
                                .and_then(serde_json::Value::as_str)
                                .unwrap_or("");
                            format!("{code} {message}").trim().to_string()
                        })
                        .collect()
                })
                .unwrap_or_default();
            if errors.is_empty() {
                Err(format!(
                    "HTTP {status}, success={success}, and no token in result.plaintext"
                ))
            } else {
                Err(format!("HTTP {status}: {}", errors.join("; ")))
            }
        }
    }
}

/// Sends `message` through the checkout's `notify.sh` when the host has an ntfy topic file. A failed send is reported
/// on stderr and does not change the exit status, which already says the backup failed.
///
/// The script is found in the checkout containing the working directory, the one `cargo xtask` runs from.
fn notify(context: &Context, message: &str) {
    let Some(home) = &context.home else { return };
    if !home.join(".farhelm-ntfy-topic").is_file() {
        return;
    }
    let script =
        config::find_checkout(&context.cwd).map(|c| c.join("scripts/plans-landing/notify.sh"));
    let Some(script) = script.filter(|s| s.is_file()) else {
        eprintln!(
            "records: could not send the failure notification: no scripts/plans-landing/notify.sh in this checkout"
        );
        return;
    };
    match Command::new(&script).arg(message).status() {
        Ok(status) if status.success() => {}
        Ok(status) => eprintln!("records: the failure notification was not sent ({status})"),
        Err(e) => eprintln!("records: could not run {}: {e}", script.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The documented success envelope yields `result.plaintext` whole, including its `?expires=` suffix, which the
    /// Bearer header needs.
    #[test]
    fn success_envelope_yields_plaintext() {
        let body = r#"{"result":{"id":"0123456789abcdef","plaintext":"art_v1_abc?expires=1760000000","scope":"read",
            "expires_at":"2026-01-01T00:00:00Z"},"success":true,"errors":[],"messages":[]}"#;
        assert_eq!(
            parse_mint_response(200, body).unwrap(),
            "art_v1_abc?expires=1760000000"
        );
    }

    /// Failures report the envelope's error codes and messages and never echo the body, and a "success" without a
    /// token, a non-2xx status or a non-JSON body are failures too.
    #[test]
    fn failures_are_explained_without_the_body() {
        let error = r#"{"result":null,"success":false,"errors":[{"code":10000,"message":"Authentication error"}],"messages":[]}"#;
        assert_eq!(
            parse_mint_response(403, error).unwrap_err(),
            "HTTP 403: 10000 Authentication error"
        );
        let no_token = r#"{"result":{"plaintext":""},"success":true,"errors":[]}"#;
        assert!(parse_mint_response(200, no_token).is_err());
        let wrong_status = r#"{"result":{"plaintext":"art_v1_secret"},"success":true,"errors":[]}"#;
        assert!(
            !parse_mint_response(500, wrong_status)
                .unwrap_err()
                .contains("secret")
        );
        assert!(
            !parse_mint_response(200, "art_v1_secret not json")
                .unwrap_err()
                .contains("secret")
        );
        let token_field = r#"{"result":{"token":"art_v1_secret"},"success":true,"errors":[]}"#;
        assert!(
            parse_mint_response(200, token_field).is_err(),
            "only result.plaintext is the documented field"
        );
    }

    /// Only refused updates of refs the backup already had are candidates for a rewrite: `!` lines yield their old and
    /// new ids, a refused new ref (all-zero old id) and every other flag (` ` fast-forward, `=` up to date, `*` new)
    /// are skipped, and a malformed line is ignored rather than guessed at.
    #[test]
    fn refused_updates_are_read_from_porcelain() {
        let zero = "0".repeat(40);
        let (a, b, c) = ("a".repeat(40), "b".repeat(40), "c".repeat(40));
        let porcelain = [
            format!("  {a} {b} refs/heads/fast-forward"),
            format!("= {a} {a} refs/heads/up-to-date"),
            format!("* {zero} {c} refs/heads/new"),
            format!("! {a} {c} refs/heads/main"),
            format!("! {zero} {b} refs/heads/refused-new"),
            "! garbage".to_string(),
        ]
        .join("\n");
        let refused: Vec<_> = refused_updates(&porcelain).collect();
        assert_eq!(refused, [(a.as_str(), c.as_str())]);
    }

    /// Every notification is one line without paths, as ntfy.sh is a third party and the topic shows the message as is.
    #[test]
    fn notifications_are_single_lines() {
        for cause in [Cause::Setup, Cause::Mint, Cause::Fetch, Cause::Rewritten] {
            let text = cause.notification();
            assert!(!text.contains('\n') && !text.contains('/'), "{text}");
        }
    }
}
