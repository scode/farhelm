//! The SDK can start emitting events before initialization finishes.
//! Only replies to the outstanding setup operation advance this handshake.
//! It never sends a prompt, even when the launch includes one.

use super::super::driver::{Effects, INITIALIZE_MS, LaunchPlan, OutboundKind};
use super::super::json::Json;
use super::wire::{Command, Frame, Target};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(super) const SDK: &str =
    "Install Claude Agent SDK 0.3.354 or later globally with npm on the session host.";
pub(super) const FOLDER: &str = "Claude couldn't verify the folder on the session host. Check that HOME points to an existing folder and that any wrapper keeps the selected folder. Choose a folder other than your home or a folder above it.";
pub(super) const CLI: &str =
    "Install or update Claude Code to 2.1.354 or later on the session host.";
/// Opening the Query and checking auto share this budget.
const OPEN_MS: u64 = 60_000;
const OPEN: &str = "Claude couldn't start the conversation. Check that Claude Code 2.1.354 or later runs on the session host and the Claude Agent SDK is up to date.";
const SWITCH: &str = "Claude didn't confirm auto mode for Guarded. Check the Claude settings and organization policy on the session host, or try another model.";
const HOOKS: &str = "Claude couldn't confirm the restrictions on child agents. Check the Claude Code and Agent SDK versions on the session host.";
const LOAD: &str =
    "Claude Agent SDK couldn't load. Check the global npm installation on the session host.";
const AUTO: &str = "Claude couldn't confirm auto mode for Guarded. Choose a model that supports auto mode in the session launcher.";
const MODEL: &str =
    "Farhelm couldn't verify Claude's model. Choose an available model in the session launcher.";
pub(super) const HISTORY: &str = "Claude couldn't verify the saved conversation in this folder. Check the session host and folder or start a new session.";
const INVALID: &str = "Claude sent an unexpected setup reply.";
const TOO_LARGE: &str = "Claude's launch settings are too large.";

// Use the SDK's BUILTIN_TOOL_NAMES. Keep ordinary tools and the user's
// servers. These built-ins could change permissions or folders, schedule
// future work, or arrange remote execution or delivery. Version 1 saves
// this exact list in pending Open commands. Preserve it for adoption
// when changing the policy in a new adapter version.
const EXCLUDE: &[&str] = &[
    "EnterPlanMode",
    "ExitPlanMode",
    "EnterWorktree",
    "ExitWorktree",
    "CronCreate",
    "CronList",
    "CronDelete",
    "ScheduleWakeup",
    "RemoteTrigger",
    "Workflow",
    "PushNotification",
];

/// A replacement supervisor inherits the original deadline and the
/// operation already in the host's input journal. Never reopen the Query.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Setup {
    NotStarted,
    Loading { deadline_ms: u64 },
    Opening { deadline_ms: u64 },
    CheckingAuto { deadline_ms: u64, model: String },
    Ready { model: String },
}

/// Keep adapter text out of user-facing errors. Even a wrapper that
/// replaces the probe can only select one of these known sources.
pub(super) fn path_error(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "home_path" => {
            "Check that HOME and its destination on the session host use UTF-8 without replacement characters."
        }
        "cwd_path" => "Check that the session folder on the host resolves to a UTF-8 path.",
        "npm_path" => "Check that npm root -g on the session host resolves to a UTF-8 path.",
        "sdk_path" => {
            "Check that the global Claude Agent SDK files on the session host resolve to UTF-8 paths."
        }
        _ if path_entry(reason).is_some() => {
            "Check PATH on the session host for entries that don't use UTF-8 or contain replacement characters."
        }
        _ => return None,
    })
}

/// The adapter numbers entries from one, including empty and relative
/// entries. Never quote the raw environment or an unparsed suffix.
pub(super) fn path_entry(reason: &str) -> Option<u32> {
    reason
        .strip_prefix("path_entry:")?
        .parse::<u32>()
        .ok()
        .filter(|n| *n > 0)
}

/// The feature checks below still apply to newer versions. Don't infer
/// compatibility from an unreleased build or an unreadable version.
pub(super) fn supported(version: &str, minimum: Version) -> bool {
    Version::parse(version).is_ok_and(|v| v.pre.is_empty() && v >= minimum)
}

/// Check this at readiness and again before opening
/// the live Query. An SDK lookup can find a session in another worktree.
pub(super) fn loaded(plan: &LaunchPlan, frame: &Frame) -> Result<(), &'static str> {
    match frame {
        Frame::LoadFailed { reason } if reason == "missing" => Err(SDK),
        Frame::LoadFailed { reason } if reason == "folder" => Err(FOLDER),
        Frame::LoadFailed { reason } => Err(path_error(reason).unwrap_or(LOAD)),
        Frame::Loaded {
            version,
            session,
            cwd,
        } => {
            if !supported(version, Version::new(0, 3, 354)) {
                return Err(SDK);
            }
            if plan.restart != plan.conversation.is_some()
                || session != &plan.conversation
                || cwd.as_ref() != plan.conversation.as_ref().map(|_| &plan.cwd)
            {
                return Err(HISTORY);
            }
            Ok(())
        }
        _ => Err(INVALID),
    }
}

/// Prefer the SDK selector over an alias that happens to resolve to
/// the same spelling. When only a resolved ID matches, every matching
/// alias must support the requested settings.
/// With no selector, use the current context's model directly. Host or
/// project settings can override the catalog's default.
fn select(plan: &LaunchPlan, active: &str, models: Vec<Json>) -> Result<String, &'static str> {
    if active.is_empty() || active.len() > 256 || active.chars().any(char::is_control) {
        return Err(MODEL);
    }
    let choice = plan.model.as_deref().unwrap_or(active);
    let rows: Vec<_> = models.into_iter().map(Value::from).collect();
    let exact = plan.model.is_some() && rows.iter().any(|row| row["value"] == choice);
    let key = if exact { "value" } else { "resolvedModel" };
    let mut matched = false;
    for row in &rows {
        if row[key] != choice {
            continue;
        }
        if row["resolvedModel"] != active {
            return Err(MODEL);
        }
        matched = true;
        if plan.guarded && row["supportsAutoMode"] != true {
            return Err(AUTO);
        }
        if let Some(effort) = &plan.effort
            && !row["supportedEffortLevels"]
                .as_array()
                .is_some_and(|levels| levels.iter().any(|level| level == effort.as_str()))
        {
            return Err(
                "Claude doesn't offer that effort for this model. Choose another effort in the session launcher.",
            );
        }
    }
    matched.then(|| active.to_owned()).ok_or(MODEL)
}

/// A replacement supervisor can inherit an unwritten Open. Check
/// that command against the same launch choices as a fresh handshake.
/// Keep version 1's mode strings and isolation policy readable even
/// when a later adapter changes the defaults (R-AE47K).
pub(super) fn open<'a>(
    plan: &'a LaunchPlan,
    cli: &'a str,
    session: &'a str,
) -> Result<Command<'a>, &'static str> {
    if !valid_uuid(session) {
        return Err(HISTORY);
    }
    let target = match plan.conversation.as_deref() {
        None => Target::Session(session),
        Some(id) if id == session => Target::Resume(id),
        Some(_) => return Err(HISTORY),
    };
    Ok(Command::Open {
        cli,
        cwd: &plan.cwd,
        target,
        mode: if plan.guarded {
            "auto"
        } else {
            "bypassPermissions"
        },
        model: plan.model.as_deref(),
        effort: plan.effort.as_deref(),
        append: plan.system_prompt_append.as_deref(),
        exclude: EXCLUDE,
        // Keep ordinary Agent calls. The SDK hook rejects
        // children in another worktree or a remote environment.
        exclude_isolation: true,
    })
}

/// Named starts aren't supported. Even a well-formed ID needs to
/// come from the session's own capture on Restart.
pub(super) fn check_target(plan: &LaunchPlan) -> Result<(), &'static str> {
    if plan.restart != plan.conversation.is_some()
        || plan.conversation.as_ref().is_some_and(|id| !valid_uuid(id))
    {
        return Err(HISTORY);
    }
    Ok(())
}

impl Setup {
    /// Resolve the SDK only at the global root found during readiness.
    pub(super) fn begin(
        adapter: u8,
        plan: &LaunchPlan,
        root: &str,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<Self, &'static str> {
        check_target(plan)?;
        Command::Load {
            root,
            cwd: &plan.cwd,
            resume: plan.conversation.as_deref(),
        }
        .send(adapter, out, OutboundKind::Protocol)
        .map_err(|_| TOO_LARGE)?;
        Ok(Self::Loading {
            deadline_ms: now_ms.saturating_add(INITIALIZE_MS),
        })
    }

    /// Consume a setup reply exactly once. The caller must fail the run
    /// on error. Async notifications and callbacks go to the driver even
    /// during setup and cannot satisfy a pending operation. The driver
    /// tracks built-in commands from catalog and commands_changed in
    /// arrival order, including while the mode switch is outstanding.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn advance(
        self,
        adapter: u8,
        frame: Frame,
        plan: &LaunchPlan,
        cli: &str,
        session: &str,
        now_ms: u64,
        out: &mut Effects,
    ) -> Result<Self, &'static str> {
        match (self, frame) {
            (Self::Loading { .. }, reply) => {
                loaded(plan, &reply)?;
                open(plan, cli, session)?
                    .send(adapter, out, OutboundKind::Protocol)
                    .map_err(|_| TOO_LARGE)?;
                Ok(Self::Opening {
                    deadline_ms: now_ms.saturating_add(OPEN_MS),
                })
            }
            (
                Self::Opening { deadline_ms },
                Frame::Catalog {
                    version,
                    models,
                    active,
                    hooks,
                    ..
                },
            ) => {
                if !version.is_some_and(|v| supported(&v, Version::new(2, 1, 354))) {
                    return Err(CLI);
                }
                if !hooks {
                    return Err(HOOKS);
                }
                let model = select(plan, active.as_deref().ok_or(MODEL)?, models)?;
                if !plan.guarded {
                    return Ok(Self::Ready { model });
                }
                Command::Auto
                    .send(adapter, out, OutboundKind::Protocol)
                    .map_err(|_| TOO_LARGE)?;
                Ok(Self::CheckingAuto { deadline_ms, model })
            }
            (Self::Opening { .. }, Frame::OpenFailed { reason }) => Err(match reason.as_deref() {
                Some("folder") => FOLDER,
                Some(reason) => path_error(reason).unwrap_or(OPEN),
                None => OPEN,
            }),
            (Self::CheckingAuto { model, .. }, Frame::Mode { mode, refused }) => {
                if refused || mode.as_deref() != Some("auto") {
                    return Err(SWITCH);
                }
                Ok(Self::Ready { model })
            }
            _ => Err(INVALID),
        }
    }
}

/// Require one spelling for each UUID so session and input identifiers
/// compare literally with the SDK reports.
pub(super) fn valid_uuid(id: &str) -> bool {
    uuid::Uuid::parse_str(id).is_ok_and(|uuid| !uuid.is_nil() && uuid.to_string() == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::direct_agent::checkpoint::tests::fixture_plan;
    use serde_json::json;

    const ID: &str = "fe5fd204-e759-400a-a199-2885efa28917";

    /// Decode the same frames the adapter writes, including absent fields.
    fn reply(value: Value) -> Frame {
        super::super::wire::decode(1, value.to_string().as_bytes()).unwrap()
    }

    /// A setup step may send one protocol operation and no user input.
    fn take(out: &mut Effects) -> Value {
        assert_eq!(out.outbound.len(), 1);
        let msg = out.outbound.pop().unwrap();
        assert_eq!(msg.kind, OutboundKind::Protocol);
        serde_json::from_slice(&msg.bytes).unwrap()
    }

    /// The initial prompt stays behind both checks. Adopting between
    /// them keeps the deadline and never opens a second Query.
    #[farhelm_testtrace::test]
    fn guarded_needs_both_checks() {
        let plan = LaunchPlan {
            conversation: None,
            model: None,
            ..fixture_plan()
        };
        let mut out = Effects::default();
        let load = Setup::begin(1, &plan, "/global", 42, &mut out).unwrap();
        assert_eq!(
            load,
            Setup::Loading {
                deadline_ms: 1_800_042
            }
        );
        assert_eq!(
            take(&mut out),
            json!({"v":1,"op":"load","root":"/global","cwd":plan.cwd})
        );
        let opening = load
            .advance(
                1,
                reply(json!({"v":1,"type":"loaded","version":"0.3.355"})),
                &plan,
                "/bin/claude",
                ID,
                90_000,
                &mut out,
            )
            .unwrap();
        let open = take(&mut out);
        assert_eq!(
            opening,
            Setup::Opening {
                deadline_ms: 150_000
            }
        );
        assert_eq!(open["op"], "open");
        assert_eq!(open["mode"], "auto");
        assert_eq!(open["session"], ID);
        assert_eq!(
            open["append"],
            plan.system_prompt_append.as_ref().unwrap().as_str()
        );
        assert!(open.get("model").is_none());
        assert_eq!(
            open["exclude"],
            json!([
                "EnterPlanMode",
                "ExitPlanMode",
                "EnterWorktree",
                "ExitWorktree",
                "CronCreate",
                "CronList",
                "CronDelete",
                "ScheduleWakeup",
                "RemoteTrigger",
                "Workflow",
                "PushNotification"
            ])
        );
        let catalog = reply(json!({
            "v":1, "type":"catalog", "version":"2.1.354", "clear":true, "hooks":true,"active":"m",
            "models":[{"value":"default","resolvedModel":"m","supportsAutoMode":true,"supportedEffortLevels":["high"]}]
        }));
        let checking = opening
            .advance(1, catalog, &plan, "/bin/claude", ID, 110_000, &mut out)
            .unwrap();
        assert_eq!(take(&mut out), json!({"v":1,"op":"auto"}));
        assert!(matches!(
            checking,
            Setup::CheckingAuto {
                deadline_ms: 150_000,
                ..
            }
        ));
        for (mode, refused) in [
            (None, false),
            (Some("default"), false),
            (Some("auto"), true),
            (Some("auto"), false),
        ] {
            let restored: Setup =
                serde_json::from_value(serde_json::to_value(&checking).unwrap()).unwrap();
            let result = restored.advance(
                1,
                Frame::Mode {
                    mode: mode.map(str::to_owned),
                    refused,
                },
                &plan,
                "/bin/claude",
                ID,
                120_000,
                &mut out,
            );
            if mode == Some("auto") && !refused {
                assert_eq!(result, Ok(Setup::Ready { model: "m".into() }));
            } else {
                assert_eq!(result, Err(SWITCH));
            }
            assert!(out.outbound.is_empty());
        }
    }

    /// A compatible alias elsewhere in the catalog cannot authorize an
    /// unsupported model, effort or ambiguous resolved ID.
    #[farhelm_testtrace::test]
    fn capabilities_belong_to_the_selection() {
        let mut plan = fixture_plan();
        let rows = || {
            serde_json::from_value::<Vec<Json>>(json!([
                {"value":"default","resolvedModel":"m","supportsAutoMode":true,"supportedEffortLevels":["high"]},
                {"value":"pro","resolvedModel":"m","supportedEffortLevels":["high"]}
            ])).unwrap()
        };
        assert_eq!(select(&plan, "m", rows()), Err(AUTO));
        assert_eq!(select(&plan, "other", rows()), Err(MODEL));
        plan.model = Some("m".into());
        assert_eq!(select(&plan, "m", rows()), Err(AUTO));
        plan.model = Some("unknown".into());
        assert_eq!(select(&plan, "m", rows()), Err(MODEL));
        plan.model = None;
        plan.effort = Some("max".into());
        assert!(select(&plan, "m", rows()).unwrap_err().contains("effort"));
    }

    /// A project's configured model can differ from the SDK default.
    /// Only its resolved ID establishes which capability to check, even
    /// if that ID is also a selector for a different model.
    #[farhelm_testtrace::test]
    fn configured_model_controls_guarded() {
        let plan = LaunchPlan {
            model: None,
            effort: None,
            ..fixture_plan()
        };
        for supported in [false, true] {
            let rows: Vec<Json> = serde_json::from_value(json!([
                {"value":"default","resolvedModel":"other","supportsAutoMode":!supported},
                {"value":"other","resolvedModel":"m","supportsAutoMode":supported}
            ]))
            .unwrap();
            assert_eq!(
                select(&plan, "m", rows.clone()),
                if supported { Ok("m".into()) } else { Err(AUTO) }
            );
            assert_eq!(
                select(&plan, "other", rows),
                if supported {
                    Err(AUTO)
                } else {
                    Ok("other".into())
                }
            );
        }
    }

    /// Restart can change the instructions without changing the conversation.
    /// Turning them off must omit the append altogether, even on resume.
    #[farhelm_testtrace::test]
    fn resume_uses_only_the_current_append() {
        let mut plan = LaunchPlan {
            restart: true,
            conversation: Some(ID.into()),
            ..fixture_plan()
        };
        for append in [Some("pointer\n\nnotify\nextra"), None] {
            plan.system_prompt_append = append.map(str::to_owned);
            let command = serde_json::to_value(open(&plan, "/cli", ID).unwrap()).unwrap();
            assert_eq!(command["resume"], ID);
            assert_eq!(command.get("append"), append.map(|s| json!(s)).as_ref());
        }
    }

    /// Metadata alone never grants resume in another folder or another
    /// conversation. Only an authorized YOLO run may skip the auto check.
    #[farhelm_testtrace::test]
    fn resume_checks_the_target_before_open() {
        let plan = LaunchPlan {
            restart: true,
            guarded: false,
            conversation: Some(ID.into()),
            ..fixture_plan()
        };
        let mut out = Effects::default();
        for (session, cwd) in [
            (None, None),
            (Some(ID), Some("/elsewhere")),
            (Some("other"), Some(plan.cwd.as_str())),
            (Some(ID), Some(plan.cwd.as_str())),
        ] {
            let load = Setup::begin(1, &plan, "/global", 1, &mut out).unwrap();
            assert_eq!(take(&mut out)["resume"], ID);
            let result = load.advance(
                1,
                reply(
                    json!({"v":1,"type":"loaded","version":"0.3.354","session":session,"cwd":cwd}),
                ),
                &plan,
                "/cli",
                ID,
                90_000,
                &mut out,
            );
            if session != Some(ID) || cwd != Some(plan.cwd.as_str()) {
                assert_eq!(result, Err(HISTORY));
                assert!(out.outbound.is_empty());
                continue;
            }
            let open = take(&mut out);
            assert_eq!(
                open,
                json!({
                    "v":1,"op":"open","cli":"/cli","cwd":plan.cwd,"mode":"bypassPermissions","resume":ID,
                    "model":"pro","effort":"high","append":plan.system_prompt_append,
                    "exclude":EXCLUDE,"exclude_isolation":true
                })
            );
            let catalog = reply(json!({
                "v":1, "type":"catalog", "version":"2.2.0", "clear":false,"hooks":true,"active":"m",
                "models":[{"value":"pro","resolvedModel":"m","supportedEffortLevels":["high"]}]
            }));
            let ready = result
                .unwrap()
                .advance(1, catalog, &plan, "/cli", ID, 90_000, &mut out)
                .unwrap();
            assert_eq!(ready, Setup::Ready { model: "m".into() });
            assert!(out.outbound.is_empty());
        }
    }

    /// Compatibility is checked independently for the npm package and
    /// installed executable. Neither a stale reply nor a missing version
    /// can advance setup.
    #[farhelm_testtrace::test]
    fn incompatible_or_unexpected_replies_stop_setup() {
        let plan = LaunchPlan {
            conversation: None,
            ..fixture_plan()
        };
        let mut out = Effects::default();
        let named = LaunchPlan {
            conversation: Some(ID.into()),
            ..plan.clone()
        };
        assert_eq!(
            Setup::begin(1, &named, "/global", 1, &mut out),
            Err(HISTORY)
        );
        for (reason, error) in [
            ("missing", SDK),
            ("invalid", LOAD),
            ("folder", FOLDER),
            ("home_path", path_error("home_path").unwrap()),
            ("sdk_path", path_error("sdk_path").unwrap()),
            ("path_entry:1", path_error("path_entry:1").unwrap()),
        ] {
            assert_eq!(
                loaded(
                    &plan,
                    &reply(json!({"v":1,"type":"load_failed","reason":reason}))
                ),
                Err(error)
            );
        }
        for (reason, error) in [
            (None, OPEN),
            (Some("folder".into()), FOLDER),
            (Some("cwd_path".into()), path_error("cwd_path").unwrap()),
        ] {
            assert_eq!(
                Setup::Opening { deadline_ms: 100 }.advance(
                    1,
                    Frame::OpenFailed { reason },
                    &plan,
                    "/cli",
                    ID,
                    50,
                    &mut out
                ),
                Err(error)
            );
        }
        for version in ["0.3.353", "0.3.354-beta", "invalid"] {
            assert_eq!(
                loaded(
                    &plan,
                    &Frame::Loaded {
                        version: version.into(),
                        session: None,
                        cwd: None
                    }
                ),
                Err(SDK)
            );
        }
        for (version, error) in [
            (None, CLI),
            (Some("2.1.353"), CLI),
            (Some("2.1.354"), HOOKS),
        ] {
            let frame = Frame::Catalog {
                compact: false,
                summary: false,
                counts: Default::default(),
                hooks: false,
                active: None,
                version: version.map(str::to_owned),
                models: vec![],
                clear: false,
            };
            assert_eq!(
                Setup::Opening { deadline_ms: 100 }
                    .advance(1, frame, &plan, "/cli", ID, 50, &mut out),
                Err(error)
            );
        }
        assert_eq!(
            Setup::Opening { deadline_ms: 100 }.advance(
                1,
                Frame::Mode {
                    mode: Some("auto".into()),
                    refused: false
                },
                &plan,
                "/cli",
                ID,
                50,
                &mut out
            ),
            Err(INVALID)
        );
        assert!(out.outbound.is_empty());
    }
}
