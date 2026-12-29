//! The wrapped adapter can see different programs and a different home
//! than the supervisor. Ask it before committing to a launch or stopping
//! the old session. This exchange has no place in the live input journal.

use super::super::driver::LaunchPlan;
use super::setup;
use super::wire::{self, Frame};
use semver::Version;
use serde::Deserialize;
use std::path::Path;

const INVALID: &str = "Couldn't check Claude on the session host. Check that the launch command can run Node.js 20 or later.";
const FOLDER: &str = "Claude couldn't verify the selected folder on the session host.";
const NPM: &str =
    "Couldn't find the global npm installation. Install Node.js with npm on the session host.";

/// Keep launch input, policy and instructions off the readiness pipe.
/// The caller supplies the terminating newline.
pub(super) fn request(plan: &LaunchPlan) -> Result<String, &'static str> {
    setup::check_target(plan)?;
    let mut value = serde_json::json!({"v":wire::VERSION,"op":"probe","cwd":plan.cwd});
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
pub(super) struct Installation {
    pub(super) cli: String,
    pub(super) root: String,
}

/// Accept a single complete adapter reply. A wrapper's banner or a
/// malformed version must never be quoted in a launch refusal.
pub(super) fn check(plan: &LaunchPlan, bytes: &[u8]) -> Result<Installation, &'static str> {
    setup::check_target(plan)?;
    let mut value = wire::saved_line(bytes).ok_or(INVALID)?;
    if value.as_object_mut().and_then(|obj| obj.remove("v")) != Some(wire::VERSION.into()) {
        return Err(INVALID);
    }
    match serde_json::from_value(value).map_err(|_| INVALID)? {
        Reply::Unavailable { reason } => Err(match reason.as_str() {
            "folder" => FOLDER,
            "npm" => NPM,
            "sdk" => setup::SDK,
            "claude" => setup::CLI,
            _ => INVALID,
        }),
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
                return Err(INVALID);
            }
            if !setup::supported(&cli_version, Version::new(2, 1, 354)) {
                return Err(setup::CLI);
            }
            setup::loaded(
                plan,
                &Frame::Loaded {
                    version,
                    session,
                    cwd,
                },
            )?;
            // Refuse project dependencies even for a session opened
            // below the folder where npm installed them.
            let cwd = Path::new(&plan.cwd);
            for path in [&root, &cli] {
                let p = Path::new(path);
                if !p.is_absolute()
                    || p.starts_with(cwd)
                    || cwd
                        .ancestors()
                        .skip(1)
                        .any(|dir| p.starts_with(dir.join("node_modules")))
                    || path.len() > 4096
                    || path.chars().any(char::is_control)
                    || path
                        .split('/')
                        .skip(1)
                        .any(|s| matches!(s, "" | "." | ".."))
                {
                    return Err(INVALID);
                }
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

    /// Neither a fresh start nor a Restart should pass user input to
    /// the short-lived process. Verify the directory even on an ID match.
    #[farhelm_testtrace::test]
    fn readiness_checks_the_bound_conversation() {
        let mut plan = LaunchPlan {
            conversation: None,
            ..fixture_plan()
        };
        let mut reply = json!({"v":1,"type":"ready","node":"26.0.0","root":"/global","cli":"/bin/claude","cliVersion":"2.1.354","version":"0.3.354"});
        let line = |v: &serde_json::Value| format!("{v}\n").into_bytes();
        let expected = Installation {
            cli: "/bin/claude".into(),
            root: "/global".into(),
        };
        assert_eq!(
            request(&plan).unwrap(),
            json!({"v":1,"op":"probe","cwd":plan.cwd}).to_string()
        );
        assert_eq!(check(&plan, &line(&reply)).unwrap(), expected);
        let id = "fe5fd204-e759-400a-a199-2885efa28917";
        plan.conversation = Some(id.into());
        assert!(request(&plan).is_err());
        plan.restart = true;
        assert_eq!(
            request(&plan).unwrap(),
            json!({"v":1,"op":"probe","cwd":plan.cwd,"resume":id}).to_string()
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
            ("cli", "/home/user/project/bin/claude", INVALID),
            ("cli", "/home/user/node_modules/.bin/claude", INVALID),
            ("cli", "/bin/../claude", INVALID),
            ("session", "different", setup::HISTORY),
        ] {
            let mut modified = reply.clone();
            modified[field] = bad.into();
            assert_eq!(check(&plan, &line(&modified)), Err(error), "{field}");
        }
        for (reason, error) in [
            ("npm", NPM),
            ("sdk", setup::SDK),
            ("folder", FOLDER),
            ("claude", setup::CLI),
        ] {
            let unavailable = json!({"v":1,"type":"unavailable","reason":reason});
            assert_eq!(check(&plan, &line(&unavailable)), Err(error));
        }
        assert_eq!(
            check(&plan, &[line(&reply), line(&reply)].concat()),
            Err(INVALID)
        );
        assert_eq!(
            check(
                &plan,
                b"{\"v\":1,\"type\":\"unavailable\",\"reason\":\"private\"}\n"
            ),
            Err(INVALID)
        );
    }
}
