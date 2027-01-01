//! The wrapped adapter can see different programs and a different home
//! than the supervisor. Ask it before committing to a launch or stopping
//! the old session. This exchange has no place in the live input journal.

use super::super::driver::LaunchPlan;
use super::setup::{self, FOLDER};
use super::wire::{self, Frame};
use crate::bounded_command::GroupChild;
use crate::direct_agent::probe;
use semver::Version;
use serde::Deserialize;
use std::path::Path;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::time::{Duration, Instant, timeout_at};

// Charge login output and the reply together. A reply cut off at
// the limit lacks the newline that saved_line requires.
const OUTPUT_CAP: usize = 64 * 1024;

const INVALID: &str = "Couldn't check Claude on the session host. Check that the launch command can run Node.js 20 or later.";
const NPM: &str =
    "Couldn't find the global npm installation. Install Node.js with npm on the session host.";

/// Probe the adapter selected for fresh launches. An adopted Query
/// already has its installation paths and wire version.
/// Keep launch input, policy and instructions off the readiness pipe.
/// The caller supplies the terminating newline.
///
/// `home` is the user's home as the supervisor knows it. The adapter needs
/// it to tell a user's own tools from a project's, and the `HOME` a wrapper
/// gives it can't be relied on for that. Leave out one it couldn't use.
pub(super) fn request(plan: &LaunchPlan, home: Option<&Path>) -> Result<String, &'static str> {
    setup::check_target(plan)?;
    let mut value = serde_json::json!({"v":wire::VERSION,"op":"probe","cwd":plan.cwd});
    if let Some(home) = home.filter(|p| p.is_absolute()).and_then(Path::to_str) {
        value["home"] = home.into();
    }
    if let Some(session) = &plan.conversation {
        value["resume"] = session.as_str().into();
    }
    Ok(value.to_string())
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum Reply {
    Ready {
        root: String,
        cli: String,
        #[serde(rename = "cliVersion")]
        cli_version: String,
        node: String,
        version: String,
        session: Option<String>,
        cwd: Option<String>,
    },
    Unavailable {
        reason: String,
    },
}

/// Only these two paths are needed after readiness. In particular,
/// don't retain arbitrary output from the user's wrapper.
#[derive(Debug, PartialEq)]
pub(crate) struct Installation {
    pub(super) cli: String,
    pub(super) root: String,
}

/// Before the first write, the checkpoint alone supplies the paths
/// for Load and Open. Require the same spelling readiness accepted,
/// without consulting the current filesystem on adoption.
///
/// This is the part of the adapter's rule that holds in any folder. The
/// adapter also passes over other tools inside an ordinary project, but
/// accepts them in home or above, where the user's own are installed. The
/// checkpoint doesn't record home, so adoption can't repeat that part
/// (R-A6JEC).
pub(super) fn valid_path(cwd: &str, path: &str) -> bool {
    let cwd = Path::new(cwd);
    let p = Path::new(path);
    // The folder's own node_modules and an ancestor's can both supply
    // project dependencies.
    p.is_absolute()
        && path.len() <= 4096
        && !path.chars().any(char::is_control)
        && !path
            .split('/')
            .skip(1)
            .any(|s| matches!(s, "" | "." | ".."))
        && !cwd
            .ancestors()
            .any(|dir| p.starts_with(dir.join("node_modules")))
}

/// Run only after destination trust and wrapper authorization. The
/// deadline belongs to the enclosing create or restart operation, which
/// also needs to reserve two seconds for process group cleanup.
pub(crate) async fn inspect(
    shell: std::process::Command,
    plan: &LaunchPlan,
    home: Option<&Path>,
    bin_dir: &Path,
    argv: &[String],
    deadline: Instant,
) -> Result<Installation, String> {
    let mut line = request(plan, home)?;
    line.push('\n');
    let mut command = probe::command(shell, &plan.cwd, bin_dir, argv).ok_or(INVALID)?;
    if Instant::now() >= deadline {
        return Err(INVALID.into());
    }
    let (child, mut stdin, stream) =
        GroupChild::spawn_probe(&mut command, OUTPUT_CAP).map_err(|_| INVALID)?;
    let mut stdout = BufReader::new(stream);
    let exchange = async {
        if !probe::started(&mut stdout).await {
            return Err(INVALID.into());
        }
        stdin
            .write_all(line.as_bytes())
            .await
            .map_err(|_| INVALID)?;
        drop(stdin);
        // A background job started by the login shell can hold stdout
        // open long after the adapter exits. The first line is decisive.
        let mut bytes = Vec::new();
        stdout
            .read_until(b'\n', &mut bytes)
            .await
            .map_err(|_| INVALID)?;
        check(plan, &bytes)
    };
    let result = timeout_at(deadline, exchange)
        .await
        .unwrap_or_else(|_| Err(INVALID.into()));
    // The reply carries the verdict. Cleanup can signal the wrapper
    // after the reply, so its exit status can't tell us that.
    let settle = deadline.min(Instant::now() + Duration::from_millis(250));
    if !matches!(child.end_probe(stdout, settle).await, Ok(Some(_))) {
        return Err(INVALID.into());
    }
    result
}

/// Accept a single complete adapter reply. A wrapper's banner or a
/// malformed version must never be quoted in a launch refusal.
pub(super) fn check(plan: &LaunchPlan, bytes: &[u8]) -> Result<Installation, String> {
    setup::check_target(plan)?;
    let mut value = wire::saved_line(bytes).ok_or(INVALID)?;
    if value.as_object_mut().and_then(|obj| obj.remove("v")) != Some(wire::VERSION.into()) {
        return Err(INVALID.into());
    }
    match serde_json::from_value(value).map_err(|_| INVALID)? {
        Reply::Unavailable { reason } => {
            if let Some(entry) = setup::path_entry(&reason) {
                return Err(format!(
                    "Check entry {entry} in PATH on the session host, including changes by Farhelm and any launch wrapper. The entry and its target must use UTF-8 without replacement characters."
                ));
            }
            Err(match reason.as_str() {
                "folder" => FOLDER,
                "npm" => NPM,
                "sdk" => setup::SDK,
                "claude" => setup::CLI,
                _ => setup::path_error(&reason).unwrap_or(INVALID),
            }
            .into())
        }
        Reply::Ready {
            root,
            cli,
            cli_version,
            node,
            version,
            session,
            cwd,
        } => {
            if !setup::supported(&node, Version::new(20, 0, 0)) {
                return Err(INVALID.into());
            }
            if !setup::supported(&cli_version, Version::new(2, 1, 354)) {
                return Err(setup::CLI.into());
            }
            setup::loaded(
                plan,
                &Frame::Loaded {
                    version,
                    session,
                    cwd,
                },
            )?;
            if !valid_path(&plan.cwd, &root) || !valid_path(&plan.cwd, &cli) {
                return Err(INVALID.into());
            }
            Ok(Installation { cli, root })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_agent::checkpoint::tests::fixture_plan;
    use serde_json::json;

    /// A login banner must not become part of the reply, and a login
    /// file setting session credentials must not give them to the check.
    /// The wrapper records the one line it receives and waits for EOF.
    /// One case leaves stdout open in a background job. Its lifetime
    /// must not turn a complete reply into a timeout.
    #[farhelm_testtrace::test]
    async fn wrapper_gets_only_the_readiness_request() {
        let dir = tempfile::tempdir().unwrap();
        let cwd = dir.path().join("work ' $folder");
        std::fs::create_dir(&cwd).unwrap();
        let plan = LaunchPlan {
            conversation: None,
            cwd: cwd.to_str().unwrap().into(),
            ..fixture_plan()
        };
        let script = r#"
            test -z "$FARHELM_SESSION_TOKEN$FARHELM_SUPERVISOR_SOCK" || exit 1
            test "$1" = 'argument $value' || exit 2
            cat > requests
            printf 'private' >&2
            if test -n "$3"; then sleep 30 & fi
            printf '%s\n' "$2"
            printf '%s' "$3"
        "#;
        let ready = json!({"v":3,"type":"ready","node":"26.0.0","root":"/global","cli":"/bin/claude","cliVersion":"2.1.354","version":"0.3.354"}).to_string();
        let at_limit = OUTPUT_CAP - ready.len() - 2; // NUL marker and final LF
        for (banner, extra, accepted) in [
            (6, "", true),
            (6, "private", true),
            (at_limit, "", true),
            (at_limit + 1, "", false),
        ] {
            let mut shell = std::process::Command::new("/bin/sh");
            shell
                .env_clear()
                .current_dir(dir.path())
                .env("PATH", "/usr/bin:/bin")
                .env("HOME", dir.path())
                .env("BANNER", banner.to_string())
                .args([
                    "-c",
                    r#"
                    printf '%*s' "$BANNER" x
                    export FARHELM_SESSION_TOKEN=private FARHELM_SUPERVISOR_SOCK=private
                    exec /bin/bash --noprofile --norc "$@"
                "#,
                    "login",
                ]);
            let argv = [
                "/bin/sh",
                "-c",
                script,
                "wrapper",
                "argument $value",
                &ready,
                extra,
            ]
            .map(String::from);
            let result = inspect(
                shell,
                &plan,
                None,
                dir.path(),
                &argv,
                Instant::now() + Duration::from_secs(5),
            )
            .await;
            assert_eq!(
                std::fs::read_to_string(cwd.join("requests")).unwrap(),
                format!("{}\n", request(&plan, None).unwrap())
            );
            std::fs::remove_file(cwd.join("requests")).unwrap();
            if accepted {
                assert_eq!(result.unwrap().cli, "/bin/claude");
            } else {
                assert_eq!(result, Err(INVALID.into()));
            }
        }
    }

    /// A shell stuck before the marker and an adapter stuck after the
    /// request both spend the same caller budget. Neither may survive
    /// the refusal. Each script records the phase it actually reached.
    #[farhelm_testtrace::test]
    async fn deadline_covers_login_and_reply() {
        for stall_in_login in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let plan = LaunchPlan {
                conversation: None,
                cwd: dir.path().to_str().unwrap().into(),
                ..fixture_plan()
            };
            let mut shell = std::process::Command::new("/bin/sh");
            shell
                .env_clear()
                .env("PATH", "/usr/bin:/bin")
                .current_dir(dir.path())
                .args([
                    "-c",
                    if stall_in_login {
                        "echo $$ > leader; exec sleep 30"
                    } else {
                        r#"exec /bin/bash --noprofile --norc "$@""#
                    },
                    "login",
                ]);
            let argv = [
                "/bin/sh",
                "-c",
                "cat > requests; echo $$ > leader; exec sleep 30",
            ]
            .map(String::from);
            let deadline = Instant::now() + Duration::from_secs(1);
            let result = timeout_at(
                deadline + Duration::from_secs(3),
                inspect(shell, &plan, None, dir.path(), &argv, deadline),
            )
            .await;
            let pid: i32 = std::fs::read_to_string(dir.path().join("leader"))
                .expect("stall reached")
                .trim()
                .parse()
                .unwrap();
            let requests = dir.path().join("requests");
            if stall_in_login {
                assert!(!requests.try_exists().unwrap());
            } else {
                assert_eq!(
                    std::fs::read_to_string(requests).unwrap(),
                    format!("{}\n", request(&plan, None).unwrap())
                );
            }
            assert_eq!(
                result.expect("probe exceeded its cleanup allowance"),
                Err(INVALID.into())
            );
            assert!(Instant::now() >= deadline);
            // end_probe waits for this exact leader, so disappearance
            // must be synchronous even on a busy machine.
            assert!(pid > 0);
            // SAFETY: signal zero only checks existence.
            assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
            assert_eq!(
                std::io::Error::last_os_error().raw_os_error(),
                Some(libc::ESRCH)
            );
        }
    }

    /// Neither a fresh start nor a Restart should pass user input to
    /// the short-lived process. Verify the directory even on an ID match.
    #[farhelm_testtrace::test]
    fn readiness_checks_the_bound_conversation() {
        let mut plan = LaunchPlan {
            conversation: None,
            ..fixture_plan()
        };
        let mut reply = json!({"v":3,"type":"ready","node":"26.0.0","root":"/global","cli":"/bin/claude","cliVersion":"2.1.354","version":"0.3.354"});
        let line = |v: &serde_json::Value| format!("{v}\n").into_bytes();
        let expected = Installation {
            cli: "/bin/claude".into(),
            root: "/global".into(),
        };
        assert_eq!(
            request(&plan, None).unwrap(),
            json!({"v":3,"op":"probe","cwd":plan.cwd}).to_string()
        );
        for (home, sent) in [("/home/user", Some("/home/user")), ("relative", None)] {
            let sent_request: serde_json::Value =
                serde_json::from_str(&request(&plan, Some(Path::new(home))).unwrap()).unwrap();
            assert_eq!(
                sent_request.get("home").and_then(|v| v.as_str()),
                sent,
                "{home}"
            );
        }
        assert_eq!(check(&plan, &line(&reply)).unwrap(), expected);
        let id = "fe5fd204-e759-400a-a199-2885efa28917";
        plan.conversation = Some(id.into());
        assert!(request(&plan, None).is_err());
        plan.restart = true;
        assert_eq!(
            request(&plan, None).unwrap(),
            json!({"v":3,"op":"probe","cwd":plan.cwd,"resume":id}).to_string()
        );
        assert!(check(&plan, &line(&reply)).is_err());
        reply["session"] = id.into();
        reply["cwd"] = "/other".into();
        assert!(check(&plan, &line(&reply)).is_err());
        reply["cwd"] = plan.cwd.as_str().into();
        assert_eq!(check(&plan, &line(&reply)).unwrap(), expected);
        for (field, bad, error) in [
            ("node", "18.0.0", INVALID),
            ("cliVersion", "2.1.353", setup::CLI),
            ("version", "0.3.353", setup::SDK),
            ("root", "/home/user/project/node_modules", INVALID),
            ("root", "/home/user/node_modules", INVALID),
            (
                "cli",
                "/home/user/project/node_modules/.bin/claude",
                INVALID,
            ),
            ("cli", "/home/user/node_modules/.bin/claude", INVALID),
            ("cli", "/bin/../claude", INVALID),
            ("session", "different", setup::HISTORY),
        ] {
            let mut modified = reply.clone();
            modified[field] = bad.into();
            assert_eq!(check(&plan, &line(&modified)), Err(error.into()), "{field}");
        }
        for (reason, error) in [
            ("npm", NPM),
            ("sdk", setup::SDK),
            ("folder", FOLDER),
            (
                "path_entry:2",
                "Check entry 2 in PATH on the session host, including changes by Farhelm and any launch wrapper. The entry and its target must use UTF-8 without replacement characters.",
            ),
            ("path_entry:0", INVALID),
            ("path_entry:2 private", INVALID),
            ("path_entry:99999999999999999", INVALID),
            ("claude", setup::CLI),
        ] {
            let unavailable = json!({"v":3,"type":"unavailable","reason":reason});
            assert_eq!(check(&plan, &line(&unavailable)), Err(error.into()));
        }
        assert_eq!(
            check(&plan, &[line(&reply), line(&reply)].concat()),
            Err(INVALID.into())
        );
        assert_eq!(
            check(
                &plan,
                b"{\"v\":3,\"type\":\"unavailable\",\"reason\":\"private\"}\n"
            ),
            Err(INVALID.into())
        );
    }
}
