//! Check a captured conversation from a *new* app server before stopping its owner.
//! The running server can still see a thread that never made it to disk. Resuming
//! it to find out can start work and spend money without another prompt.

use std::path::Path;
use std::time::Duration;

use farhelm_proto::text::shell_quote;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::time::{Instant, timeout_at};

use super::rpc::{self, Message};
use crate::bounded_command::GroupChild;
use crate::launch;

// Restart can check before and after stopping the owner. Each probe
// needs up to two more seconds for cleanup. Leave eight of the helm’s
// twenty seconds for settling the run and the round trip.
const BUDGET: Duration = Duration::from_secs(4);
const OUTPUT_CAP: usize = 1024 * 1024;

/// Only an explicit negative answer can skip the spending warning. The
/// fingerprint binds the answer to the actual goal without sending the
/// objective to the helm. The caller also binds the host, thread and launch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Goal {
    Inactive,
    Active([u8; 32]),
    Unknown,
}

/// None of these permits replacing a running session. In particular, even
/// consent to an unknown goal doesn't waive proof of the thread itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProbeError {
    Unverified,
    /// Codex refused the metadata read. A missing record can do this,
    /// but the RPC error doesn't establish deletion. Never match its prose.
    ThreadRead,
    Incompatible,
}

/// Use only after checking the durable capture, launch, credentials and
/// live owners locally. `argv` is the final executable vector, including
/// the launch's wrapper and trust settings. `shell` has the host child's
/// starting environment, as for the Grok check before Restart.
///
/// A successful check is point-in-time evidence. An external writer can
/// change the conversation between this read and the real resume.
pub(crate) async fn inspect(
    mut shell: std::process::Command,
    cwd: &str,
    bin_dir: &Path,
    argv: &[String],
    thread_id: &str,
) -> Result<Goal, ProbeError> {
    let deadline = Instant::now() + BUDGET;
    if !Path::new(cwd).is_absolute()
        || argv.is_empty()
        || farhelm_proto::conversation::validate_named_conversation(thread_id).is_err()
    {
        return Err(ProbeError::Unverified);
    }
    // Restore the directory and PATH after the rc files have run. Strip
    // session credentials both on entry and at exec in case startup set
    // them again. Wait for the marker before putting anything on stdin.
    launch::scrub_session_identity(&mut shell);
    shell.env_remove(crate::recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV);
    let check = r#"cd -P "$1" && export PATH="$2${PATH:+:$PATH}" &&
        unset FARHELM_SESSION_TOKEN FARHELM_SUPERVISOR_SOCK FARHELM_CODEX_ENDPOINT_TOKEN &&
        shift 2 && printf '\000' && exec "$@""#;
    let args = [
        check,
        "sh",
        cwd,
        bin_dir.to_str().ok_or(ProbeError::Unverified)?,
    ]
    .into_iter()
    .chain(argv.iter().map(String::as_str))
    .map(shell_quote)
    .collect::<Vec<_>>()
    .join(" ");
    shell.args(["-l", "-i", "-c", &format!("exec /bin/sh -c {args}")]);
    let (child, mut stdin, stream) = GroupChild::spawn_probe(&mut shell.into(), OUTPUT_CAP)
        .map_err(|_| ProbeError::Unverified)?;
    let mut stdout = BufReader::new(stream);
    let result = exchange(&mut stdin, &mut stdout, cwd, thread_id, deadline).await;
    drop(stdin);
    let settle = deadline.min(Instant::now() + Duration::from_millis(250));
    if !matches!(child.end_probe(stdout, settle).await, Ok(Some(_))) {
        return Err(ProbeError::Unverified);
    }
    result
}

/// A timeout before the metadata proof blocks Restart. A timeout after
/// it leaves a verified thread with a goal the user needs to decide on.
async fn exchange(
    stdin: &mut (impl AsyncWrite + Unpin),
    stdout: &mut (impl AsyncBufRead + Unpin),
    cwd: &str,
    thread_id: &str,
    deadline: Instant,
) -> Result<Goal, ProbeError> {
    timeout_at(deadline, verify(stdin, stdout, cwd, thread_id))
        .await
        .map_err(|_| ProbeError::Unverified)??;
    let goal = call(
        stdin,
        stdout,
        4,
        "thread/goal/get",
        json!({"threadId": thread_id}),
    );
    Ok(match timeout_at(deadline, goal).await {
        Ok(Ok(result)) => classify(&result, thread_id),
        _ => Goal::Unknown,
    })
}

/// Only a matching persisted root under the checked provider qualifies for
/// a goal lookup. Resolve symlinks on the host, including in Codex's answer.
async fn verify(
    stdin: &mut (impl AsyncWrite + Unpin),
    stdout: &mut (impl AsyncBufRead + Unpin),
    cwd: &str,
    thread_id: &str,
) -> Result<(), ProbeError> {
    let mut startup = Vec::new();
    stdout
        .read_until(0, &mut startup)
        .await
        .map_err(|_| ProbeError::Unverified)?;
    if startup.last() != Some(&0) {
        return Err(ProbeError::Unverified);
    }
    let init = call(stdin, stdout, 1, "initialize", super::initialize_params()).await?;
    if !init["codexHome"]
        .as_str()
        .is_some_and(|home| Path::new(home).is_absolute())
    {
        return Err(ProbeError::Unverified);
    }
    stdin
        .write_all(b"{\"method\":\"initialized\"}\n")
        .await
        .map_err(|_| ProbeError::Unverified)?;
    let gateway = call(stdin, stdout, 2, "account/gatewayOAuth/read", json!({})).await?;
    let provider = super::policy::gateway(&gateway).map_err(|_| ProbeError::Unverified)?;
    let result = call(
        stdin,
        stdout,
        3,
        "thread/read",
        json!({"threadId": thread_id, "includeTurns": false}),
    )
    .await?;
    let thread = &result["thread"];
    // Use the same spelling check as thread/resume. Accepting a symlink
    // here would let Restart stop the old run before discovering the
    // mismatch when it tries to open the thread.
    if super::root_id(thread).ok() != Some(thread_id)
        || thread["modelProvider"] != provider
        || thread["cwd"] != cwd
        || !thread["turns"].as_array().is_some_and(Vec::is_empty)
    {
        return Err(ProbeError::Incompatible);
    }
    Ok(())
}

/// Exactly one numeric client ID is outstanding. An unsolicited request,
/// ambiguous envelope or wrong ID cannot stand in for its reply. The
/// shared byte cap includes all intervening notifications and shell output.
async fn call(
    stdin: &mut (impl AsyncWrite + Unpin),
    stdout: &mut (impl AsyncBufRead + Unpin),
    id: u64,
    method: &str,
    params: Value,
) -> Result<Value, ProbeError> {
    let mut request = json!({"method":method,"id":id,"params":params}).to_string();
    request.push('\n');
    stdin
        .write_all(request.as_bytes())
        .await
        .map_err(|_| ProbeError::Unverified)?;
    let mut line = Vec::new();
    loop {
        line.clear();
        stdout
            .read_until(b'\n', &mut line)
            .await
            .map_err(|_| ProbeError::Unverified)?;
        if line.last() != Some(&b'\n') {
            return Err(ProbeError::Unverified);
        }
        let mut reply = rpc::decode(&line).map_err(|_| ProbeError::Unverified)?;
        match rpc::classify(&reply) {
            Some(Message::Notification(..)) => continue,
            Some(Message::Reply(actual, Ok(_))) if actual == id => {
                return Ok(reply["result"].take());
            }
            Some(Message::Reply(actual, Err(_))) if actual == id && method == "thread/read" => {
                return Err(ProbeError::ThreadRead);
            }
            _ => return Err(ProbeError::Unverified),
        }
    }
}

/// A failed read, a missing field and a future status all need the warning.
/// Consent follows the active goal as it makes progress. An edit to the
/// objective or budget invalidates consent even within one timestamp.
fn classify(result: &Value, thread_id: &str) -> Goal {
    let Some(goal) = result.get("goal") else {
        return Goal::Unknown;
    };
    if goal.is_null() {
        return Goal::Inactive;
    }
    if goal["threadId"] != thread_id
        || !goal["objective"].is_string()
        || !goal["tokenBudget"].is_null() && !goal["tokenBudget"].is_i64()
        || ["createdAt", "updatedAt", "tokensUsed", "timeUsedSeconds"]
            .iter()
            .any(|key| !goal[*key].is_i64())
    {
        return Goal::Unknown;
    }
    match goal["status"].as_str() {
        Some("active") => {
            // Usage can advance while the user decides and again while the
            // old run stops. Validate those fields above, but omit them and
            // their timestamp from the digest. Keep even unfamiliar fields
            // since they might change what the user is authorizing.
            let mut identity = goal.clone();
            let fields = identity.as_object_mut().expect("goal has a status");
            for key in ["tokensUsed", "timeUsedSeconds", "updatedAt"] {
                fields.remove(key);
            }
            Goal::Active(Sha256::digest(identity.to_string().as_bytes()).into())
        }
        Some("paused" | "blocked" | "usageLimited" | "budgetLimited" | "complete") => {
            Goal::Inactive
        }
        _ => Goal::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncReadExt;

    /// Give the login shell no startup files or ambient credentials. Put
    /// sentinels only in the child to check what crosses the exec boundary.
    fn shell(home: &Path) -> std::process::Command {
        let mut shell = std::process::Command::new("/bin/bash");
        shell
            .current_dir(home)
            .args(["--noprofile", "--norc"])
            .env_clear()
            .env("HOME", home)
            .env("PATH", "/usr/bin:/bin")
            .env(launch::SESSION_TOKEN_ENV_VAR, "session")
            .env(launch::SUPERVISOR_SOCK_ENV_VAR, "socket")
            .env(
                crate::recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV,
                "endpoint",
            );
        shell
    }

    /// A fresh peer must get the actual folder, no session authority,
    /// and only the handshake and two metadata reads. Keep its copy of
    /// every line to catch accidental login, resume or history requests.
    #[farhelm_testtrace::test]
    async fn inspection_uses_a_private_connection_and_never_resumes() {
        let dir = tempfile::tempdir().unwrap();
        let cwd = dir.path().join("work ' $folder");
        std::fs::create_dir(&cwd).unwrap();
        let root = thread(&cwd);
        let script = r#"
            test -z "$FARHELM_SESSION_TOKEN$FARHELM_SUPERVISOR_SOCK$FARHELM_CODEX_ENDPOINT_TOKEN" || exit 1
            for reply do
                IFS= read -r line || exit 2
                printf '%s\n' "$line" >> requests
                printf '%s\n' "$reply"
            done
            cat >> requests
        "#;
        let argv = vec![
            "/bin/sh".into(),
            "-c".into(),
            script.into(),
            "peer".into(),
            init().to_string(),
            json!({"method":"notice","params":{}}).to_string(),
            gateway().to_string(),
            json!({"id":3,"result":{"thread":root}}).to_string(),
            json!({"id":4,"result":{"goal":null}}).to_string(),
        ];
        assert_eq!(
            inspect(
                shell(dir.path()),
                cwd.to_str().unwrap(),
                dir.path(),
                &argv,
                "root"
            )
            .await,
            Ok(Goal::Inactive)
        );
        let requests: Vec<Value> = std::fs::read_to_string(cwd.join("requests"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(
            requests[0]["params"]["capabilities"]["explicitGatewayOauth"],
            true
        );
        assert_eq!(
            requests[0]["params"]["capabilities"]["experimentalApi"],
            false
        );
        assert_eq!(
            requests,
            [
                json!({"id":1,"method":"initialize","params":super::super::initialize_params()}),
                json!({"method":"initialized"}),
                json!({"id":2,"method":"account/gatewayOAuth/read","params":{}}),
                json!({"id":3,"method":"thread/read","params":{"threadId":"root","includeTurns":false}}),
                json!({"id":4,"method":"thread/goal/get","params":{"threadId":"root"}}),
            ]
        );
    }

    /// A private app server's initialize response. The tests never
    /// consult the directory named in it.
    fn init() -> Value {
        json!({"id":1,"result":{"codexHome":"/home","userAgent":"peer","platformFamily":"unix","platformOs":"linux"}})
    }

    /// A successful gateway check even though this provider doesn't
    /// need gateway sign-in.
    fn gateway() -> Value {
        json!({"id":2,"result":{"providerId":"openai","providerName":"OpenAI","required":false,"status":null,"error":null}})
    }

    /// The metadata fields needed to identify a persisted root, with no
    /// turn history. Tests vary one field at a time.
    fn thread(cwd: &Path) -> Value {
        json!({"id":"root","cwd":cwd,"ephemeral":false,"source":"appServer","turns":[],"parentThreadId":null,"modelProvider":"openai"})
    }

    /// Include the shell marker so the test exercises the same gate as
    /// the process test. Return requests too, since an eventual refusal
    /// alone doesn't show how far the probe got.
    async fn scripted(replies: &[Value]) -> (Result<Goal, ProbeError>, String) {
        let mut script = String::from("shell startup\0");
        for reply in replies {
            script.push_str(&reply.to_string());
            script.push('\n');
        }
        let mut requests = Vec::new();
        let result = exchange(
            &mut requests,
            &mut script.as_bytes(),
            "/",
            "root",
            Instant::now() + BUDGET,
        )
        .await;
        (result, String::from_utf8(requests).unwrap())
    }

    /// Reject a failed or ambiguous gateway before querying any thread.
    /// Matching only the numeric ID would also accept server requests.
    #[farhelm_testtrace::test]
    async fn no_lookups_before_gateway_confirmation() {
        let result = &gateway()["result"];
        for bad in [
            json!({"id":2,"error":{"code":-32601,"message":"unsupported"}}),
            json!({"id":2,"result":{"providerId":"openai","required":true,"status":"notReady","error":null}}),
            json!({"id":"2","result":result}),
            json!({"id":2,"result":result,"error":null}),
            json!({"id":2,"method":"request","result":result}),
        ] {
            let (outcome, requests) = scripted(&[init(), bad]).await;
            assert_eq!(outcome, Err(ProbeError::Unverified));
            assert!(requests.contains("account/gatewayOAuth/read"));
            assert!(!requests.contains("thread/"));
        }
    }

    /// A persisted child can share a session ID with the root. Neither
    /// that nor a different provider or directory can authorize a lookup.
    /// Even "/." for "/" would fail the subsequent resume.
    #[farhelm_testtrace::test]
    async fn metadata_must_prove_the_exact_root() {
        for (key, value) in [
            ("id", json!("another")),
            ("parentThreadId", json!("parent")),
            ("source", json!({"subAgent":"review"})),
            ("ephemeral", json!(true)),
            ("modelProvider", json!("other")),
            ("cwd", json!("/tmp")),
            ("cwd", json!("/.")),
            ("turns", json!([{}])),
        ] {
            let mut root = thread(Path::new("/"));
            root[key] = value;
            let (outcome, requests) =
                scripted(&[init(), gateway(), json!({"id":3,"result":{"thread":root}})]).await;
            assert_eq!(outcome, Err(ProbeError::Incompatible), "{key}");
            assert!(requests.contains("thread/read"));
            assert!(!requests.contains("thread/goal/get"));
        }
        let error = json!({"id":3,"error":{"code":-32600,"message":"private"}});
        assert_eq!(
            scripted(&[init(), gateway(), error]).await.0,
            Err(ProbeError::ThreadRead)
        );
    }

    /// The same stall needs different handling on the two sides of
    /// verified identity. Leave the writer open to rule out EOF.
    #[farhelm_testtrace::test(start_paused = true)]
    async fn a_goal_timeout_never_means_no_goal() {
        let root = thread(Path::new("/"));
        let metadata = json!({"id":3,"result":{"thread":root}});
        for (reply, expected) in [
            (String::new(), Err(ProbeError::Unverified)),
            (format!("{metadata}\n"), Ok(Goal::Unknown)),
        ] {
            let script = format!("\0{}\n{}\n{reply}", init(), gateway());
            let (mut peer, reader) = tokio::io::duplex(4096);
            peer.write_all(script.as_bytes()).await.unwrap();
            let mut requests = Vec::new();
            let deadline = Instant::now() + BUDGET;
            let result = exchange(
                &mut requests,
                &mut BufReader::new(reader),
                "/",
                "root",
                deadline,
            )
            .await;
            assert_eq!(result, expected);
            assert!(Instant::now() >= deadline);
            assert_eq!(
                String::from_utf8(requests)
                    .unwrap()
                    .contains("thread/goal/get"),
                expected.is_ok()
            );
        }
    }

    /// A cut at the cap can leave syntactically valid JSON. Require the
    /// delimiter as well, or the next byte could invalidate the answer.
    #[farhelm_testtrace::test]
    async fn a_cut_goal_is_unknown_even_after_the_closing_brace() {
        let root = thread(Path::new("/"));
        let metadata = json!({"id":3,"result":{"thread":root}});
        let goal = json!({"id":4,"result":{"goal":null}});
        let script = format!("\0{}\n{}\n{metadata}\n{goal}\n", init(), gateway());
        let stream = script.as_bytes().take((script.len() - 1) as u64);
        let result = exchange(
            &mut Vec::new(),
            &mut BufReader::new(stream),
            "/",
            "root",
            Instant::now() + BUDGET,
        )
        .await;
        assert_eq!(result, Ok(Goal::Unknown));
    }

    /// Restart rechecks consent after stopping the old run. Its last usage
    /// update must still match, but any other edit to the goal must fail
    /// the comparison, even if Codex reports the same timestamp.
    #[test]
    fn goal_consent_binds_the_objective() {
        let mut result = json!({"goal":{"threadId":"root","status":"active","objective":"first","tokenBudget":null,
            "tokensUsed":1,"timeUsedSeconds":1,"createdAt":1,"updatedAt":1}});
        let initial = classify(&result, "root");
        assert!(matches!(initial, Goal::Active(_)));
        for key in ["tokensUsed", "timeUsedSeconds", "updatedAt"] {
            result["goal"][key] = json!(2);
            assert_eq!(classify(&result, "root"), initial, "{key}");
            let mut malformed = result.clone();
            malformed["goal"][key] = Value::Null;
            assert_eq!(classify(&malformed, "root"), Goal::Unknown, "{key}");
        }
        for (key, value) in [
            ("objective", json!("second")),
            ("tokenBudget", json!(100)),
            ("createdAt", json!(2)),
            ("futureField", json!(true)),
        ] {
            let mut edited = result.clone();
            edited["goal"][key] = value;
            let changed = classify(&edited, "root");
            assert!(matches!(changed, Goal::Active(_)), "{key}");
            assert_ne!(initial, changed, "{key}");
        }
        result["goal"]["status"] = json!("complete");
        assert_eq!(classify(&result, "root"), Goal::Inactive);
        assert_eq!(classify(&result, "child"), Goal::Unknown);
        result["goal"]["status"] = json!("future");
        assert_eq!(classify(&result, "root"), Goal::Unknown);
        assert_eq!(classify(&json!({}), "root"), Goal::Unknown);
    }
}
