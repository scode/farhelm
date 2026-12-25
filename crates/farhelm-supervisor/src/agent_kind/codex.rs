//! Exact Codex records, after foreground-process attribution by the supervisor.

use anyhow::{Context, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

use super::{
    ConfigOverrides, MAX_LOCATOR_BYTES, MAX_SESSION_PATH_BYTES, hook_command,
    is_plausible_conversation_id, resolve_trust_directory, toml_basic_string,
};

use farhelm_proto::conversation::CODEX_LOCATOR_PREFIX as PREFIX;

/// Longest first record this build reads from a Codex transcript, newline
/// included.
///
/// Larger than the 64 KiB the other vendors' first records are held to: a
/// header observed with Codex's own instructions alone already took a third of
/// that (`lore/2026-10-08-supervisor-idle-cpu.md`), and a conversation whose
/// header does not fit has no Restart. It is read each time a report is
/// judged, so again on every retry of a waiting report, and once per Restart.
/// Nothing reads it while no report waits.
const HEADER_BYTES: usize = 1024 * 1024;

/// The vendor's own foreground-transition vocabulary: the hook `source`
/// values a genuine foreground Codex lifecycle event carries.
///
/// A single predicate so the doorway's raw check and admission's
/// sanitized backstop cannot drift apart: both consult this, and neither
/// invents its own list. `agent_type` alone is not consulted here — a
/// legitimate top-level `--agent` invocation carries one — while a
/// present subagent `agent_id` is rejected separately at the doorway,
/// before sanitation could blur it.
///
/// `fork` is a user's fork of a top-level conversation: pressing `f` on
/// Codex's "This conversation is open in another app" lock screen, which
/// offers only that and retry, or forking in a session. Codex reports it
/// only for a fork with a parent conversation; a spawned subagent's fork
/// arrives as `SubagentStart`, which Farhelm does not subscribe to. The
/// fork's transcript is a self-contained root record with the fork's own
/// id, so it passes the same exact-record proof as any other source
/// (`lore/2026-11-26-codex-fork-and-vscode-session-sources.md` has the
/// upstream evidence). Unlike `clear`, a `fork` gets no pending-capture
/// exception in admission: Codex writes the fork's transcript before the
/// hook runs, so a fork without one is refused like any other missing
/// record.
pub(crate) fn is_foreground_source(source: &str) -> bool {
    matches!(source, "startup" | "resume" | "clear" | "compact" | "fork")
}

/// Recognize selection and confirmation callbacks before checking process authority.
/// Stop normally enriches its binding; stateful admission may instead use a
/// recorded ancestor's Stop to correct a child-first process pin.
/// Codex supplies no source on Stop. The event must therefore be checked beside
/// source, rather than admitting every source-less callback as a transition.
pub(crate) fn is_foreground_report(source: &str, event: Option<&str>) -> bool {
    match event {
        Some("SessionStart") => is_foreground_source(source),
        Some("Stop") => source.is_empty(),
        _ => false,
    }
}

/// Runtime session identity and persistent thread identity are not interchangeable.
/// A pending clear retains its exact path without offering the discarded thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CodexLocator {
    version: u8,
    pub(crate) runtime_session_id: String,
    pub(crate) session_file: Option<String>,
    pub(crate) thread_id: Option<String>,
    pub(crate) resumable: bool,
}

impl CodexLocator {
    /// Preserve missing versus malformed hook evidence before touching a file.
    /// The caller must establish process attribution; this only validates the
    /// report's shape and never makes it resumable by itself.
    pub(crate) fn reported(
        runtime_session_id: String,
        transcript_path: Option<Value>,
        hook_event_name: Option<Value>,
    ) -> anyhow::Result<Self> {
        ensure!(
            hook_event_name
                .as_ref()
                .and_then(Value::as_str)
                .is_some_and(|event| matches!(event, "SessionStart" | "Stop")),
            "Codex requires a supported conversation report"
        );
        let session_file = match transcript_path {
            None | Some(Value::Null) => None,
            Some(Value::String(path)) => Some(path),
            Some(_) => bail!("Codex transcript path is not a string"),
        };
        let locator = Self {
            version: 1,
            runtime_session_id,
            session_file,
            thread_id: None,
            resumable: false,
        };
        locator.validate()?;
        Ok(locator)
    }

    /// Decode only this vendor's bounded durable token. Bare historical IDs
    /// cannot supply the provenance or exact path required for resume.
    pub(crate) fn parse(value: &str) -> anyhow::Result<Self> {
        ensure!(
            value.len() <= MAX_LOCATOR_BYTES,
            "Codex locator exceeds its byte bound"
        );
        let json = value.strip_prefix(PREFIX).context("not a Codex locator")?;
        let locator: Self = serde_json::from_str(json).context("malformed Codex locator")?;
        locator.validate()?;
        Ok(locator)
    }

    /// Keep the serialized token within the durable capture field's bound.
    pub(crate) fn encode(&self) -> anyhow::Result<String> {
        self.validate()?;
        let encoded = format!("{PREFIX}{}", serde_json::to_string(self)?);
        ensure!(
            encoded.len() <= MAX_LOCATOR_BYTES,
            "Codex locator exceeds its byte bound"
        );
        Ok(encoded)
    }

    /// Return a persistent thread only after exact-file verification succeeded.
    pub(crate) fn resume_id(&self) -> Option<&str> {
        self.resumable
            .then_some(self.thread_id.as_deref())
            .flatten()
    }

    fn validate(&self) -> anyhow::Result<()> {
        ensure!(self.version == 1, "unsupported Codex locator version");
        ensure!(
            is_plausible_conversation_id(&self.runtime_session_id),
            "invalid Codex runtime session id"
        );
        if let Some(id) = &self.thread_id {
            ensure!(
                is_plausible_conversation_id(id),
                "invalid Codex persistent thread id"
            );
        }
        if let Some(path) = &self.session_file {
            ensure!(
                path.len() <= MAX_SESSION_PATH_BYTES
                    && Path::new(path).is_absolute()
                    && !path.chars().any(char::is_control),
                "Codex transcript path is not bounded absolute text"
            );
        }
        ensure!(
            !self.resumable || (self.thread_id.is_some() && self.session_file.is_some()),
            "a resumable Codex locator requires an exact file and persistent thread"
        );
        Ok(())
    }

    /// Recheck only the attributed file. Missing or incomplete metadata is pending;
    /// conflicting metadata is an error. Neither case forgets a previously bound
    /// persistent ID, so replacing a file cannot redirect an old locator.
    pub(crate) async fn verify(&mut self) -> anyhow::Result<()> {
        self.resumable = false;
        let Some(path) = &self.session_file else {
            return Ok(());
        };
        let Some(text) = super::read_record_header(Path::new(path), HEADER_BYTES).await? else {
            return Ok(());
        };
        let Some((record, runtime)) = parse_record(&text)? else {
            return Ok(());
        };
        let runtime = runtime.as_deref().unwrap_or(&record.conversation);
        ensure!(
            runtime == self.runtime_session_id,
            "Codex record disagrees with the reported runtime session"
        );
        if let Some(expected) = &self.thread_id {
            ensure!(
                record.conversation == *expected,
                "Codex record changed its persistent thread identity"
            );
        }
        if self.thread_id.is_none() {
            self.thread_id = Some(record.conversation);
        }
        self.resumable = true;
        Ok(())
    }
}

/// Root metadata only. An internal thread can share the process and runtime ID,
/// so process ancestry alone cannot authorize its persistent record.
///
/// The header's `source` names who started the conversation, and only a root
/// one is accepted: `cli` (the terminal UI), `exec`, and `vscode`, the source
/// a Codex app-server stamps by default, whatever the `originator`. That
/// covers the shared daemon a terminal Codex attaches to; which source the
/// desktop app's own server stamps was not checked. Resume appends to the
/// existing transcript, so a conversation keeps its first source for good;
/// without `vscode` such a conversation could never become resumable in
/// Farhelm. `mcp` (an app-server told to use it) and `unknown` stay refused,
/// since no incident has shown them and they were not examined, as do the
/// object-valued sources (`subagent`, `internal`, `custom`), which are the
/// threads this check exists to keep out
/// (`lore/2026-11-26-codex-fork-and-vscode-session-sources.md`).
pub(super) fn parse_record(
    text: &str,
) -> anyhow::Result<Option<(super::RecordCorrelators, Option<String>)>> {
    let Some((line, _)) = text.split_once('\n') else {
        ensure!(
            text.len() < HEADER_BYTES,
            "Codex metadata exceeds the record header bound"
        );
        return Ok(None);
    };
    let header: Value = serde_json::from_str(line).context("malformed Codex record header")?;
    ensure!(
        header.get("type").and_then(Value::as_str) == Some("session_meta"),
        "Codex record has no session_meta header"
    );
    let metadata = header
        .get("payload")
        .and_then(Value::as_object)
        .context("Codex session_meta has no payload")?;
    ensure!(
        matches!(
            metadata.get("source").and_then(Value::as_str),
            Some("cli" | "exec" | "vscode")
        ),
        "Codex record is not an attributable root conversation"
    );
    let id = metadata
        .get("id")
        .and_then(Value::as_str)
        .context("Codex record has no persistent thread id")?;
    let runtime = match metadata.get("session_id") {
        None | Some(Value::Null) => None,
        Some(Value::String(runtime)) => {
            ensure!(
                is_plausible_conversation_id(runtime),
                "Codex record has an invalid runtime session id"
            );
            Some(runtime.clone())
        }
        Some(_) => bail!("Codex record has an invalid runtime session id"),
    };
    let cwd = metadata
        .get("cwd")
        .and_then(Value::as_str)
        .context("Codex record has no working directory")?;
    ensure!(
        cwd.len() <= MAX_SESSION_PATH_BYTES
            && Path::new(cwd).is_absolute()
            && !cwd.chars().any(char::is_control),
        "Codex record has an invalid working directory"
    );
    let timestamp = header
        .get("timestamp")
        .and_then(Value::as_str)
        .or_else(|| metadata.get("timestamp").and_then(Value::as_str))
        .context("Codex record has no timestamp")?;
    Ok(Some((
        super::correlators_from(id, cwd, timestamp)?,
        runtime,
    )))
}

/// Why Codex's hook tail must not be appended to this invocation, if it
/// must not.
///
/// It refuses for two reasons at once (see
/// [`codex_invocation_configures_hooks`]): a second
/// `--dangerously-bypass-hook-trust` risks being rejected outright by the
/// vendor's own argument parser, which would turn an identity improvement
/// into a FAILED LAUNCH rather than a degraded one, and an invocation
/// already writing the `hooks.`/`features.hooks` tables owns that
/// configuration; appending ours after it is a merge nobody asked for, over
/// a table whose last-writer semantics we do not control. Codex has no
/// record scan to fall back to, so the cost of being wrong here is a session
/// with no exact conversation identity (and so no resume offer), not a
/// broken session.
pub(crate) fn hook_refusal(argv: &[String]) -> Option<&'static str> {
    codex_invocation_configures_hooks(argv).then_some("invocation already configures codex hooks")
}

/// Whether a Codex invocation is already steering Codex's hook
/// configuration itself — the test behind the
/// `invocation already configures codex hooks` skip.
///
/// True for either of the two shapes farhelm's own tail would collide
/// with:
///
/// - `--dangerously-bypass-hook-trust`, the flag the injected tail leads
///   with. Whether Codex tolerates the same flag twice is the vendor's
///   business and unverified here; the downside of guessing wrong is a
///   launch that fails to start, which is the one outcome injection is
///   never allowed to cause.
/// - a `-c` override whose value assigns into `hooks.` or
///   `features.hooks`, which is precisely the namespace the tail writes.
///
/// Both short and long forms count in their separated and joined spellings,
/// mirroring the two spellings the Claude `--settings` rule (`claude.rs`) accepts for
/// the same reason: they are one flag to the vendor's parser, so a check that
/// saw only one spelling would be trivially and silently bypassed by the
/// other.
///
/// Deliberately NOT a general "does this argv touch config" test: an
/// invocation carrying unrelated `-c` overrides (`-c model=...`) has no
/// quarrel with the hook tables and stays hooked.
fn codex_invocation_configures_hooks(argv: &[String]) -> bool {
    /// The two config prefixes the injected tail assigns into.
    fn steers_hook_tables(value: &str) -> bool {
        value.starts_with("hooks.") || value.starts_with("features.hooks")
    }

    let mut elements = argv.iter().peekable();
    while let Some(element) = elements.next() {
        if element == "--dangerously-bypass-hook-trust" {
            return true;
        }
        // The separated spelling PEEKS rather than consuming: the value
        // element is examined again on the next turn, where it matches
        // neither arm, which keeps this loop a plain scan rather than a
        // half-implementation of the vendor's argument grammar.
        let value = if element == "-c" || element == "--config" {
            elements.peek().map(|next| next.as_str())
        } else {
            element
                .strip_prefix("-c")
                .or_else(|| element.strip_prefix("--config="))
                .filter(|value| !value.is_empty())
        };
        if value.is_some_and(steers_hook_tables) {
            return true;
        }
    }
    false
}

// ---- Per-launch profile ----
//
// Codex 0.177 deprecated the `-c key=value` overrides Farhelm used to steer each launch. A launch now names a
// profile instead (`--profile <name>`), which Codex layers from `$CODEX_HOME/<name>.config.toml` on top of the
// user's own configuration. Farhelm writes that file per launch through the launch shim (`LaunchSpec::profile`), into
// the home Codex reports when asked for a structured launch (`home_probe`), or the login shell's home for a custom
// command, so the user's `config.toml` is never edited (the file's lifecycle is R-T7RS3; the launch module unlinks it,
// R-1C96D). The settings Codex used to get through `-c` move into the
// file, and so do Guarded's approval and sandbox settings (`GUARDED_LINES`); `--no-daemon` and the hook flags stay
// on argv.

/// The environment variable naming Codex's configuration home, read from the session's login shell by the shim only
/// for a profile that carries no probe (`home_probe`): a custom command declared as Codex, whose text is never read
/// and so is never probed (R-T7RS3), or a launch spec written by a development build before the probe existed. A
/// profile with a probe never reads it: a probe that gets no answer fails the launch instead.
pub(super) const HOME_ENV: &str = "CODEX_HOME";

/// Codex's configuration home relative to `$HOME` when `CODEX_HOME` is unset or empty, as Codex itself resolves it.
pub(super) const HOME_FALLBACK: &str = ".codex";

/// The profile name for one launch generation of one session: `farhelm-<session>-<generation>`.
///
/// Farhelm-named so a user browsing `$CODEX_HOME` can tell whose file it is, and per generation so a Restart's new
/// file never shares a path with the predecessor's file that the Restart unlinks. Codex 0.177.1 accepts letters,
/// digits, hyphens and underscores in a `--profile` name and refuses a dotted one, which a session id (a UUID) and a
/// generation number never produce.
pub(super) fn profile_name(session_id: &str, generation: i64) -> String {
    format!("farhelm-{session_id}-{generation}")
}

/// The file Codex reads for profile `name`, relative to its configuration home.
fn profile_file_name(name: &str) -> String {
    format!("{name}.config.toml")
}

/// The profile file's leading comment, so a user who finds a leftover knows what it is and that deleting it is safe.
const PROFILE_HEADER: &str = "# Written by Farhelm for one Codex session launch. Farhelm deletes it when the session \
     is restarted or deleted;\n# a file left behind by a crash is safe to delete.\n";

/// The per-launch profile carrying `lines` (top-level TOML key/value lines), or `None` when there are none, so a
/// launch with nothing to override names no profile and writes no file.
///
/// Every line is a top-level dotted key or inline table rather than a `[table]` section, so the lines compose in any
/// order without one section swallowing the keys after it.
pub(super) fn profile(
    session_id: &str,
    generation: i64,
    lines: &[String],
) -> Option<(String, crate::launch::LaunchProfile)> {
    if lines.is_empty() {
        return None;
    }
    let name = profile_name(session_id, generation);
    let mut contents = PROFILE_HEADER.to_string();
    for line in lines {
        contents.push_str(line);
        contents.push('\n');
    }
    let profile = crate::launch::LaunchProfile {
        home_env: HOME_ENV.to_string(),
        home_fallback: HOME_FALLBACK.to_string(),
        file_name: profile_file_name(&name),
        contents,
        // The launch composition fills this from `home_probe`, once it knows
        // the command the probe has to run.
        home_probe: None,
    };
    Some((name, profile))
}

/// How the launch asks Codex itself which configuration home it will read, so the profile lands there
/// (`launch::HomeProbe` has the generic mechanism and its bounds).
///
/// Why ask at all: the profile only works in the exact home Codex resolves. Codex refuses an absolute path in
/// `--profile`, so the file cannot be named from somewhere else, and it silently ignores a profile name it finds no
/// file for, so a file in the wrong home starts a session without its hooks, effort, trust or endpoint and nothing
/// says so. The login shell's `CODEX_HOME` (or `~/.codex`) is not always that home: a Farhelm wrapper prefix such as
/// `env CODEX_HOME=…`, or a `codex` wrapper script or binary earlier on `PATH`, can change it after the login shell,
/// and the shim cannot see either.
///
/// Why this command: `codex app-server --listen stdio://` starts an ephemeral app server that speaks JSON-RPC on stdio.
/// It runs no model and needs no login to answer `initialize`, whose reply carries the exact resolved `codexHome`
/// (0.177.4 does start network requests of its own while it runs, `git ls-remote` against GitHub for its plugin list,
/// as the session then does anyway); it is a separate instance, so it does not conflict with an app-server daemon the
/// user already runs; and it exits once its stdin closes. That last part cuts both ways: on 0.177.4 the shutdown that
/// end of input starts races the reply, and a probe that closed stdin right after the request got no answer in 7 of 25
/// measured runs, so the shim keeps stdin open until the reply has arrived and closes it only then
/// (`launch::HomeProbe`). Running the launch's own prefix and program (`service::core`'s `home_probe_argv`) makes every
/// wrapper apply to the probe exactly as it will to the session. The costs, which R-T7RS3 accepts (the maintainer's
/// call of 2026-12-13): the probe initializes Codex's own state files in that home (its databases, `skills/`, `.tmp/`),
/// as the session about to start would anyway, and any wrapper runs twice per launch.
///
/// When Codex cannot be asked on a structured launch (a wrapper or `codex` script that does not pass `app-server`
/// through, a wrapper that waits for input in the terminal, which the probe is not given, a missing program, no answer
/// within the shim's deadline), the launch fails with the shim's refusal, which ends with `advice` below. The advice
/// names the prompting wrapper because the rest of the refusal may not: one that waits for input in the terminal looks
/// to the shim like any other program that did not answer in time. Guessing the login shell's home instead would be
/// right only when nothing moved the home, which is exactly what the shim cannot tell, and wrong silently otherwise, a
/// Guarded session's later conversations included (the maintainer's call, `spec-lore/HISTORY.md`).
///
/// Only structured launches use this recipe. A custom command declared as Codex is never probed: its text is never
/// read (R-V7NRR), so a probe could only guess plain `codex`, and that guess failed every command that runs Codex by
/// full path or through a runner like `npx` with no plain `codex` on `PATH`. Its profile carries no effort, trust or
/// Guarded settings (only hooks and any custom endpoint) and goes into the login shell's home, and a command that moves
/// the home after the login shell runs without it (the maintainer's call of 2026-12-17, R-T7RS3).
///
/// This all goes away with a direct Codex integration over `app-server`, which needs no per-session profile file.
pub(super) fn home_probe() -> super::HomeProbeRecipe {
    let request = serde_json::json!({
        "id": 0,
        "method": "initialize",
        "params": {
            "clientInfo": {
                "name": "farhelm",
                "title": "Farhelm",
                "version": env!("CARGO_PKG_VERSION"),
            },
        },
    });
    super::HomeProbeRecipe {
        arguments: ["app-server", "--listen", "stdio://"]
            .map(String::from)
            .to_vec(),
        request: request.to_string(),
        home_pointer: "/result/codexHome".to_string(),
        agent_name: farhelm_proto::AgentKind::Codex
            .display_name()
            .unwrap_or("Codex")
            .to_string(),
        advice: "Check that any wrapper prefix and the `codex` program pass `app-server --listen stdio://` through to \
                 Codex and let it answer. A wrapper can't ask for a password or other input in the terminal during this \
                 check. If yours does, start Codex with a custom command instead, and set permissions and effort in \
                 that command."
            .to_string(),
    }
}

/// The profile lines declaring Farhelm's SessionStart and Stop hooks, each running `hook_exe`.
///
/// The commands are [`hook_command`]'s shell text rendered as TOML basic strings, as in the legacy `-c` tail
/// ([`super::AgentIntegration::hook_argv`] for Codex): Codex runs a hook's `command` through a shell. Only the
/// selecting hook announces instructions (and carries the launch's extra instructions); Stop runs every turn and
/// exists only to confirm a clear whose record was not ready yet.
pub(super) fn hook_lines(hook_exe: &str, policy: &super::HookPolicy<'_>) -> [String; 2] {
    let start = toml_basic_string(&hook_command(
        hook_exe,
        policy.instructions,
        policy.extra_instructions,
        farhelm_proto::ReportVendor::Codex,
    ));
    let stop = toml_basic_string(&hook_command(
        hook_exe,
        super::AgentInstructions::Off,
        None,
        farhelm_proto::ReportVendor::Codex,
    ));
    [
        format!(
            "hooks.SessionStart = [{{ hooks = [{{ type = \"command\", command = {start}, timeout = 60 }}] }}]"
        ),
        format!(
            "hooks.Stop = [{{ hooks = [{{ type = \"command\", command = {stop}, timeout = 60 }}] }}]"
        ),
    ]
}

/// Guarded's approval and sandbox settings as profile lines: on-request approvals, the workspace-write sandbox, and
/// Codex's automatic reviewer answering approval requests in place of the user.
///
/// Why the profile needs them when the Guarded command already carries `--approve-for-me`: Codex documents that flag
/// as applying to the initial conversation only, so a conversation started later in the same Codex process (`/new`,
/// `/clear`) would fall back to the user's own approval and sandbox settings while Farhelm still shows the session as
/// Guarded. The profile applies to every conversation in the process, as the `-a`/`-s`/`-c approvals_reviewer` flags
/// it replaced did. The flag stays because it pins the first conversation even where a trusted project's own
/// `.codex/config.toml` sets these keys, which can override the profile (R-T7RS3); later conversations get only the
/// profile's weaker precedence. R-ANTM3 states what Guarded promises here.
///
/// The keys are typed in Codex's configuration: verified on Codex 0.177.4, these values load, a misspelled value fails
/// the launch's configuration load, and a misspelled key would be ignored silently, which is why the test pins them
/// word for word.
pub(super) const GUARDED_LINES: [&str; 3] = [
    "approval_policy = \"on-request\"",
    "sandbox_mode = \"workspace-write\"",
    "approvals_reviewer = \"auto_review\"",
];

/// The profile lines for the selection's reasoning effort, workspace trust and Guarded settings, each only when
/// present.
///
/// Trust names the directory already resolved on this host (R-B4ZCE), as a quoted key so any directory name stays
/// inside one `projects` entry.
pub(super) fn override_lines(overrides: &ConfigOverrides) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(effort) = &overrides.effort {
        lines.push(format!(
            "model_reasoning_effort = {}",
            toml_basic_string(effort)
        ));
    }
    if let Some((trusted, directory)) = &overrides.workspace_trust {
        let level = if *trusted { "trusted" } else { "untrusted" };
        lines.push(format!(
            "projects = {{ {} = {{ trust_level = \"{level}\" }} }}",
            toml_basic_string(directory)
        ));
    }
    if overrides.guarded {
        lines.extend(GUARDED_LINES.map(String::from));
    }
    lines
}

/// The profile lines selecting a recipe's custom endpoint as the `farhelm` provider.
///
/// The provider id stays `farhelm` because Codex records it with each saved conversation, and a resume must find the
/// same id. The provider names the child environment variable holding the token (`env_key`) only when the recipe
/// supplies one, so a tokenless endpoint is sent no bearer; the token itself never reaches the file.
pub(super) fn endpoint_lines(endpoint: &crate::recipe_credentials::CodexEndpoint) -> [String; 2] {
    let env_key = if endpoint.has_token {
        format!(
            ", env_key = {}",
            toml_basic_string(crate::recipe_credentials::CODEX_ENDPOINT_TOKEN_ENV)
        )
    } else {
        String::new()
    };
    [
        "model_provider = \"farhelm\"".to_string(),
        format!(
            "model_providers.farhelm = {{ name = \"Farhelm\", base_url = {}, wire_api = \"responses\", \
             requires_openai_auth = false{env_key} }}",
            toml_basic_string(&endpoint.base_url)
        ),
    ]
}

/// The effort, trust and Guarded choice a structured Codex launch carries in its profile
/// ([`super::config_overrides`]): exactly the stored selection's, whatever its stored command holds.
///
/// The command is never read for them (R-V7NRR). A launch stored by an earlier helm can still carry
/// `-c model_reasoning_effort=…`, a `{codex:trusted-cwd}`/`{codex:untrusted-cwd}` marker, or the old Guarded flags
/// (`-a on-request -s workspace-write`, plus `-c approvals_reviewer=…` from 0.47.0-rc.6) on its command line. Those
/// words sit in Codex's session-flags layer, which outranks a profile, so they win over the profile's copy; the helm
/// compiled the selection and those words together, so both carry the same values and the launch behaves as it did.
/// The exception is a Guarded launch saved before 0.47.0-rc.6: its command has no reviewer word, so the profile's
/// reviewer line takes effect and the session gains Codex's automatic reviewer at its next Restart or Replace, which
/// the maintainer accepted (R-ANTM3). A selection with no
/// workspace trust (Custom flags that carry their own, R-6CA7Y) adds none, and only Guarded adds [`GUARDED_LINES`]:
/// YOLO and Custom leave approvals and the sandbox to the command line.
pub(super) fn config_overrides(
    selection: &farhelm_proto::LaunchSelection,
    cwd: &str,
) -> ConfigOverrides {
    ConfigOverrides {
        effort: selection
            .effort
            .as_ref()
            .map(|effort| effort.as_cli_arg().to_string()),
        workspace_trust: selection
            .workspace_trust
            .map(|trusted| (trusted, resolve_trust_directory(cwd))),
        // Classified as everywhere else a stored launch's mode matters: a launch without a recorded mode counts as
        // YOLO, never Guarded.
        guarded: selection.harness.stored_permission(selection.permissions)
            == Some(farhelm_proto::LaunchPermission::Guarded),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent_kind::{CONVERSATION_PLACEHOLDER, IntegrationSnapshot, RestartOffer};
    use serde_json::json;

    /// A long first record must not cost a conversation its Restart, and the
    /// read still needs a ceiling. Specified, through the check that admission
    /// and Restart share: a header just over the 64 KiB other vendors' records
    /// are held to verifies, as does one that fills the 1 MiB bound with its
    /// newline; one byte more is an error, not a record still being written.
    #[farhelm_testtrace::test]
    async fn a_large_header_verifies_up_to_its_own_bound() {
        let dir = farhelm_teststate::tempdir().unwrap();
        let path = dir.path().join("rollout.jsonl");
        let header = |bytes: usize| {
            let record = |padding: &str| {
                format!(
                    "{}\n",
                    json!({"type": "session_meta", "timestamp": "2026-01-01T00:00:00Z", "payload": {
                        "id": "thread", "session_id": "runtime", "source": "cli", "cwd": "/work",
                        "base_instructions": {"text": padding},
                    }})
                )
            };
            let text = record(&"x".repeat(bytes - record("").len()));
            assert_eq!(
                text.len(),
                bytes,
                "the fixture has the length it is named by"
            );
            text
        };
        let locator = || {
            CodexLocator::reported(
                "runtime".into(),
                Some(json!(path)),
                Some(json!("SessionStart")),
            )
            .expect("a well-formed report")
        };
        for bytes in [crate::agent_kind::RECORD_PREFIX_BYTES + 1, HEADER_BYTES] {
            std::fs::write(&path, header(bytes)).unwrap();
            let mut locator = locator();
            locator.verify().await.expect("a header within the bound");
            assert!(locator.resumable, "{bytes} bytes");
            assert_eq!(locator.thread_id.as_deref(), Some("thread"));
        }
        std::fs::write(&path, header(HEADER_BYTES + 1)).unwrap();
        let mut locator = locator();
        let error = locator.verify().await.expect_err("a header over the bound");
        assert!(error.to_string().contains("exceeds"), "{error:#}");
        assert!(!locator.resumable);
    }

    /// A Codex session's snapshot whose resume command is `start` followed
    /// by `resume {conversation}`, the shape the helm composes.
    fn codex_snapshot(start: &[&str]) -> IntegrationSnapshot {
        let mut resume: Vec<String> = start.iter().map(|element| element.to_string()).collect();
        resume.extend(["resume".to_string(), CONVERSATION_PLACEHOLDER.to_string()]);
        IntegrationSnapshot {
            custom_reporting: None,
            restart_compatibility_refusal: None,
            kind: farhelm_proto::AgentKind::Codex,
            wrapper_prefix_words: 0,
            resume_template: Some(resume),
        }
    }

    /// Write the smallest root record a locator can use. The runtime id is
    /// deliberately independent from the thread id: Codex reports the former
    /// to identify this running process, but `codex resume` requires the latter.
    fn root_record(runtime: &str, thread: &str) -> String {
        sourced_record(json!("cli"), None, runtime, thread)
    }

    /// [`root_record`] with the header's `source` and `originator` chosen by the
    /// test, the two fields that say who started a conversation; `None` leaves
    /// `originator` out, so a test can show the decision never needs it.
    fn sourced_record(
        source: Value,
        originator: Option<&str>,
        runtime: &str,
        thread: &str,
    ) -> String {
        let mut payload = json!({
            "source": source,
            "id": thread,
            "session_id": runtime,
            "cwd": "/work"
        });
        if let Some(originator) = originator {
            payload["originator"] = json!(originator);
        }
        json!({
            "timestamp": "2026-09-19T12:00:05Z",
            "type": "session_meta",
            "payload": payload
        })
        .to_string()
            + "\n"
    }

    /// Codex's lock screen for a conversation held by another app offers only
    /// retry and fork, so a fork that Farhelm refused left the session without
    /// Restart for good (the incident in
    /// `lore/2026-11-26-codex-fork-and-vscode-session-sources.md`, where the
    /// hook log showed "Codex reported an unsupported foreground transition"
    /// for `fork`). The doorway and admission both consult this one
    /// vocabulary, so this pins it and the doorway's use of it; admission's
    /// own handling of a fork is
    /// `service::core::tests::codex_fork_reports_capture_and_rotate_like_other_selections`.
    /// Both must still refuse a source nobody vetted. Specified: a `SessionStart`
    /// with `startup`, `resume`, `clear`, `compact` or `fork` is a foreground
    /// report and the hook doorway (`foreground_source_refusal`) lets it
    /// through; an unknown source (`subagent`, `forked`, `Fork`, empty) is
    /// refused there with the vocabulary's words; a source-less `Stop` still
    /// passes and a `Stop` naming `fork` does not.
    #[test]
    fn a_fork_is_in_the_foreground_vocabulary_and_passes_the_doorway() {
        let doorway = |source: &str, event: &str| {
            crate::agent_kind::foreground_source_refusal(
                farhelm_proto::ReportVendor::Codex,
                source,
                Some(event),
            )
        };
        for source in ["startup", "resume", "clear", "compact", "fork"] {
            assert!(
                is_foreground_report(source, Some("SessionStart")),
                "{source}"
            );
            assert_eq!(doorway(source, "SessionStart"), None, "{source}");
        }
        for source in ["subagent", "forked", "Fork", ""] {
            assert!(
                !is_foreground_report(source, Some("SessionStart")),
                "{source:?}"
            );
            assert_eq!(
                doorway(source, "SessionStart"),
                Some("Codex reported an unsupported foreground transition"),
                "{source:?}"
            );
        }
        assert_eq!(doorway("", "Stop"), None, "a source-less Stop confirms");
        assert!(
            doorway("fork", "Stop").is_some(),
            "a Stop names no transition"
        );
    }

    /// A valid report binds a runtime process identity to the persistent
    /// thread id that must reach `codex resume`; those two vendor values are
    /// not interchangeable.
    #[farhelm_testtrace::test]
    async fn a_verified_codex_locator_resumes_its_persistent_thread_not_its_runtime_session() {
        let dir = farhelm_teststate::tempdir().expect("transcript directory");
        let transcript = dir.path().join("thread.jsonl");
        std::fs::write(&transcript, root_record("runtime-42", "thread-17"))
            .expect("write root transcript");

        let mut locator = CodexLocator::reported(
            "runtime-42".to_string(),
            Some(json!(transcript)),
            Some(json!("SessionStart")),
        )
        .expect("report shape");
        locator.verify().await.expect("verify root transcript");
        let stored = locator.encode().expect("encode verified locator");

        let snapshot = codex_snapshot(&["codex", "--yolo", "-m", "gpt-5-codex"]);
        assert_eq!(
            snapshot.restart_offer(Some(&stored), 0),
            RestartOffer::Resume
        );
        assert_eq!(
            snapshot.filled_resume_argv(&stored),
            Some(vec![
                "codex".to_string(),
                "--yolo".to_string(),
                "-m".to_string(),
                "gpt-5-codex".to_string(),
                "resume".to_string(),
                "thread-17".to_string(),
            ]),
            "the persistent record id, rather than the runtime SessionStart id, is resumable \
             without dropping launch options"
        );
    }

    /// Exact Resume requires version 1 for a kind with an implemented
    /// proof — except the deliberate Codex exception: valid `codex:` v1
    /// tokens produced under the two-proof contract before the version
    /// column existed stay resumable at 0, while bare IDs stay excluded
    /// and unknown versions refuse.
    ///
    /// Why this test matters: it pins the interim offer behavior that
    /// the upgrade depends on. Old validated tokens must keep resuming
    /// (no upgrade may strand a proven binding), old bare IDs must never
    /// start resuming (no grandfathering), and a future version must fail
    /// closed (data preserved, Resume refused) until a contract knows it.
    #[farhelm_testtrace::test]
    fn codex_resume_requires_provenance_except_its_documented_v1_tokens() {
        let snapshot = codex_snapshot(&["codex"]);
        // A token exactly as a verified admission encodes one: version 1,
        // a plausible runtime id, an exact absolute record path, a
        // persistent thread, and the resumable bit verification sets.
        let stored = "codex:{\"version\":1,\"runtime_session_id\":\"0194fdc4-8c7c-7a1c-9f2e-abcdef012345\",\"session_file\":\"/tmp/rollout-17.jsonl\",\"thread_id\":\"thread-17\",\"resumable\":true}";
        assert_eq!(
            snapshot.restart_offer(Some(stored), 1),
            RestartOffer::Resume,
            "a binding admitted under the contract offers Resume"
        );
        assert_eq!(
            snapshot.restart_offer(Some(stored), 0),
            RestartOffer::Resume,
            "a valid v1 token predating the version column stays resumable"
        );
        assert_eq!(
            snapshot.restart_offer(Some(stored), 2),
            RestartOffer::NotCaptured,
            "an unknown provenance version refuses exact Resume"
        );
        assert_eq!(
            snapshot.restart_offer(Some(stored), -1),
            RestartOffer::NotCaptured,
            "a negative provenance version refuses exact Resume"
        );
        assert_eq!(
            snapshot.restart_offer(Some("historical-thread"), 1),
            RestartOffer::NotCaptured,
            "version 1 never blesses a bare id the verifier rejects"
        );
    }

    /// Old rows can retain a bare thread id, but that value has no foreground
    /// provenance. It remains stored for history while both user-visible
    /// restart decisions fail closed instead of guessing which transcript owns it.
    #[farhelm_testtrace::test]
    fn a_legacy_bare_codex_thread_never_offers_resume() {
        let snapshot = codex_snapshot(&["codex"]);
        assert_eq!(
            snapshot.restart_offer(Some("historical-thread"), 0),
            RestartOffer::NotCaptured
        );
        assert_eq!(snapshot.filled_resume_argv("historical-thread"), None);
    }

    /// A conversation started through a Codex app-server (the shared daemon, the
    /// desktop app, the VS Code extension) carries source `vscode` for good, so
    /// refusing it made such a conversation impossible to resume in Farhelm.
    /// Accepting it must not open the door the root-only rule keeps shut: the
    /// decision is by source alone, never by `originator`, which the maintainer
    /// settled when planning. Specified: `cli`, `exec` and `vscode` headers parse
    /// as root records with their thread and runtime ids, whether `originator`
    /// is `codex-tui`, another client's name or absent; `mcp`, `unknown` and the
    /// object sources `subagent`, `internal` and `custom` are refused with any of
    /// those originators.
    #[farhelm_testtrace::test]
    fn root_sources_including_app_server_parse_and_others_never_do() {
        let originators = [Some("codex-tui"), Some("codex_vscode"), None];
        for source in ["cli", "exec", "vscode"] {
            for originator in originators {
                let record = sourced_record(json!(source), originator, "runtime-42", "thread-17");
                let (correlators, runtime) = parse_record(&record)
                    .unwrap_or_else(|error| panic!("{source} {originator:?}: {error:#}"))
                    .expect("root metadata is present");
                assert_eq!(correlators.conversation, "thread-17", "{source}");
                assert_eq!(runtime.as_deref(), Some("runtime-42"), "{source}");
            }
        }
        for source in [
            json!("mcp"),
            json!("unknown"),
            json!({ "subagent": { "thread_spawn": {} } }),
            json!({ "internal": "memory" }),
            json!({ "custom": "app" }),
        ] {
            for originator in originators {
                let record = sourced_record(source.clone(), originator, "runtime-42", "thread-17");
                assert!(
                    parse_record(&record).is_err(),
                    "{source} {originator:?} must not be a root record"
                );
            }
        }
    }

    /// Object-valued internal-source metadata must not become a root record,
    /// even when its runtime ID matches. This synthetic shape tests the
    /// root-only boundary, not the historical incident's unknown emitter.
    #[farhelm_testtrace::test]
    fn codex_rejects_internal_metadata_even_when_its_runtime_id_matches() {
        let internal = json!({
            "timestamp": "2026-09-19T12:00:05Z",
            "type": "session_meta",
            "payload": {
                "source": { "subagent": {} },
                "id": "thread-17",
                "session_id": "runtime-42",
                "cwd": "/work"
            }
        })
        .to_string()
            + "\n";
        assert!(parse_record(&internal).is_err());

        let root = parse_record(&root_record("runtime-42", "thread-17"))
            .expect("root record parses")
            .expect("root metadata is present");
        assert_eq!(root.0.conversation, "thread-17");
        assert_eq!(root.1.as_deref(), Some("runtime-42"));
    }

    /// A clear report may arrive before Codex has finished its new transcript.
    /// It stays pending until that exact file supplies matching root metadata;
    /// another transcript and a later replacement must never redirect it.
    #[farhelm_testtrace::test]
    async fn a_pending_clear_promotes_only_its_exact_unchanged_transcript() {
        let dir = farhelm_teststate::tempdir().expect("transcript directory");
        let exact = dir.path().join("clear.jsonl");
        let unrelated = dir.path().join("other.jsonl");
        std::fs::write(&unrelated, root_record("runtime-clear", "other-thread"))
            .expect("write unrelated transcript");

        let mut locator = CodexLocator::reported(
            "runtime-clear".to_string(),
            Some(json!(exact)),
            Some(json!("SessionStart")),
        )
        .expect("clear report shape");
        locator
            .verify()
            .await
            .expect("missing exact transcript is pending");
        assert_eq!(
            locator.resume_id(),
            None,
            "an unrelated record is not scanned"
        );

        std::fs::write(&exact, root_record("wrong-runtime", "wrong-thread"))
            .expect("write conflicting transcript");
        assert!(locator.verify().await.is_err());
        assert_eq!(
            locator.resume_id(),
            None,
            "conflicting metadata cannot promote a clear"
        );

        std::fs::write(&exact, root_record("runtime-clear", "clear-thread"))
            .expect("write exact transcript");
        locator
            .verify()
            .await
            .expect("exact transcript promotes clear");
        assert_eq!(locator.resume_id(), Some("clear-thread"));

        std::fs::write(&exact, root_record("runtime-clear", "replacement-thread"))
            .expect("replace transcript metadata");
        assert!(locator.verify().await.is_err());
        assert_eq!(
            locator.resume_id(),
            None,
            "a replacement cannot redirect a thread that was already bound"
        );
    }

    /// Missing transcript metadata is the one pending-clear shape. Typed JSON
    /// fields are not silently collapsed into that absence, because malformed
    /// hook data must leave the current foreground claim untouched instead.
    #[farhelm_testtrace::test]
    fn malformed_codex_report_fields_are_rejected_not_treated_as_pending() {
        let missing_path =
            CodexLocator::reported("runtime-42".to_string(), None, Some(json!("SessionStart")))
                .expect("an absent path is a pending locator");
        assert_eq!(missing_path.resume_id(), None);

        assert!(
            CodexLocator::reported(
                "runtime-42".to_string(),
                Some(json!({ "path": "/work/thread.jsonl" })),
                Some(json!("SessionStart")),
            )
            .is_err()
        );
        assert!(
            CodexLocator::reported(
                "runtime-42".to_string(),
                Some(json!("/work/thread.jsonl")),
                Some(json!(["SessionStart"])),
            )
            .is_err()
        );
    }
}
