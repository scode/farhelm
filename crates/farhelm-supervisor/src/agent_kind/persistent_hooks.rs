//! Grok and Antigravity discover conversation hooks from their own configuration directories.
//! A launch with consent refreshes only Farhelm's files there before it starts the agent.
//!
//! These files are global: they name the `farhelm` that wrote them, and every session of the agent on the machine
//! runs them, inside Farhelm or not. Nothing but a consented launch may write them, which is why tests that run real
//! agents plan the paths with [`planned_paths_for_test`] and keep a private copy of the vendor's directory instead.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use farhelm_proto::AgentKind;
use serde_json::Value;

use super::{antigravity, grok, records};

/// An opted-in refresh can outlive the installation that wrote it (R-VH2PB). Test the same quoted path
/// the hook calls, including the stable forwarder in a versioned app. A directory can pass the execute
/// check too. Only the missing-program branch supplies the vendor's empty answer.
///
/// Both agents use sh for these commands. Replace it with the hook so attribution still sees the agent
/// directly above the reporter (R-24QZG), and never hide an error from a hook that actually ran.
pub(super) fn guarded_command(
    exe: &str,
    vendor: farhelm_proto::ReportVendor,
    absent: &str,
) -> String {
    let path = farhelm_proto::text::shell_quote(exe);
    let command = super::hook_command(exe, super::AgentInstructions::Off, None, vendor);
    format!("if [ ! -f {path} ] || [ ! -x {path} ]; then {absent}; fi; exec {command}")
}

/// One file the agent discovers on startup. The vendor module supplies the path and its JSON format.
pub(super) struct HookFile {
    path: PathBuf,
    bytes: Vec<u8>,
}

impl HookFile {
    /// Reject unsupported destination names during planning, before any install
    /// can write files. A vendor with an earlier path probe checks it there too.
    pub(super) fn check_path(path: &Path) -> Result<()> {
        anyhow::ensure!(
            path.to_str().is_some(),
            "hook path {} is not valid UTF-8",
            path.display()
        );
        Ok(())
    }

    pub(super) fn json(path: PathBuf, value: Value) -> Result<Self> {
        Self::check_path(&path)?;
        let mut bytes = serde_json::to_vec_pretty(&value)?;
        bytes.push(b'\n');
        Ok(Self { path, bytes })
    }

    /// Read at most one byte beyond the intended content. A matching prefix of a longer file still needs replacement.
    async fn matches(&self) -> bool {
        matches!(
            records::read_start(&self.path, self.bytes.len() + 1).await,
            Ok(Some(actual)) if actual == self.bytes
        )
    }

    /// Publish each file in one rename. Agents running alongside this launch can keep reading their open files.
    async fn install(self) -> Result<()> {
        if self.matches().await {
            return Ok(());
        }
        let parent = self.path.parent().context("hook path has no parent")?;
        tokio::fs::create_dir_all(parent)
            .await
            .with_context(|| format!("creating {}", parent.display()))?;
        tokio::task::spawn_blocking(move || {
            crate::files::overwrite_private_file_sync(
                &self.path,
                &self.bytes,
                &crate::files::RealFs,
            )
            .with_context(|| format!("writing {}", self.path.display()))
        })
        .await?
    }
}

/// Install the requested vendor integration using the supervisor's directories. The caller supplies consent and
/// checks the host's hook policy. Other agent kinds have no persistent conversation hook files.
pub(crate) async fn install(
    kind: AgentKind,
    home: Option<&Path>,
    grok_home: Option<&Path>,
    exe: &str,
) -> Result<()> {
    for file in planned_files(kind, home, grok_home, exe).await? {
        file.install().await?;
    }
    Ok(())
}

/// The persistent hook files and folders that exist for the user of `home`, each with its agent, for uninstall to name.
///
/// Looks where the hooks are by default and, for an agent whose own setting can move them, under the value of that
/// setting the caller has. A supervisor started with another value put them where this cannot see them, which is an
/// accepted gap (R-S2GM6). Folder advice requires a real directory at the final component. File hooks still need
/// only an entry. Neither check verifies contents or which installation wrote them, so uninstall deletes none.
pub fn existing_places(home: &Path, grok_home: Option<&Path>) -> Vec<(AgentKind, PathBuf)> {
    let mut found = Vec::new();
    for &kind in AgentKind::ALL {
        let Some(hook) = kind.persistent_hook_place() else {
            continue;
        };
        let standard = home.join(hook.under_home);
        for path in std::iter::once(standard).chain(moved_place(kind, grok_home)) {
            let place = (kind, path);
            // The setting can name the default folder too.
            if std::fs::symlink_metadata(&place.1)
                .is_ok_and(|meta| !hook.is_folder || meta.is_dir())
                && !found.contains(&place)
            {
                found.push(place);
            }
        }
    }
    found
}

/// Where `kind`'s hooks are when the agent's own setting moves them.
#[warn(clippy::wildcard_enum_match_arm)]
fn moved_place(kind: AgentKind, grok_home: Option<&Path>) -> Option<PathBuf> {
    match kind {
        AgentKind::Grok => grok_home.map(grok::hook_file_under),
        AgentKind::Antigravity
        | AgentKind::Claude
        | AgentKind::Codex
        | AgentKind::Goose
        | AgentKind::Pi
        | AgentKind::Omp
        | AgentKind::Muse
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Custom
        | AgentKind::Generic => None,
    }
}

/// The files [`install`] would write for `kind`, under the given directories, without touching the filesystem
/// beyond the vendor modules' own safety checks.
///
/// The real-agent drift tests call this through [`planned_paths_for_test`] to learn which paths to keep private
/// before they let the real setup run, so they keep no list of the paths of their own. The default places are stated in
/// [`AgentKind::persistent_hook_place`], and what a vendor module adds to them (the files in Antigravity's folder,
/// Grok's `GROK_HOME`) only in that module.
#[warn(clippy::wildcard_enum_match_arm)]
async fn planned_files(
    kind: AgentKind,
    home: Option<&Path>,
    grok_home: Option<&Path>,
    exe: &str,
) -> Result<Vec<HookFile>> {
    Ok(match kind {
        AgentKind::Grok => vec![grok::persistent_hook_file(home, grok_home, exe)?],
        AgentKind::Antigravity => {
            antigravity::persistent_hook_files(home.context("the supervisor has no HOME")?, exe)
                .await?
                .into()
        }
        AgentKind::Claude
        | AgentKind::Codex
        | AgentKind::Goose
        | AgentKind::Pi
        | AgentKind::Omp
        | AgentKind::Muse
        | AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Custom
        | AgentKind::Generic => anyhow::bail!("this agent has no persistent conversation hooks"),
    })
}

/// Every path Farhelm's persistent hook setup writes for `kind`, resolved under `home` and `grok_home`.
///
/// Only for the real-agent drift tests (`crates/farhelm/tests/e2e/real_agent_capture/drift/private_config.rs`). They
/// must never write the hook files in the maintainer's own vendor configuration: those files name the `farhelm` that
/// wrote them, and every session of that agent on the machine, inside the installed Farhelm or not, runs them. So a
/// drift case plans the paths here under scratch directories, builds a private copy of the vendor's directory with
/// exactly these paths left out, and lets the real setup write them there. A kind gaining persistent hooks is covered
/// without a second list of its paths, as long as each path lies under one of these two directories; the drift
/// test refuses one that does not.
#[cfg(feature = "test-seams")]
pub async fn planned_paths_for_test(
    kind: AgentKind,
    home: &Path,
    grok_home: &Path,
) -> Result<Vec<PathBuf>> {
    Ok(planned_files(kind, Some(home), Some(grok_home), "farhelm")
        .await?
        .into_iter()
        .map(|file| file.path)
        .collect())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::MetadataExt as _;

    use serde_json::json;

    use super::*;

    /// A plugin name can belong to a user's file or link. Only a real
    /// directory warrants folder deletion advice. Grok still needs just an entry.
    #[test]
    fn uninstall_only_names_real_hook_folders() {
        let home = tempfile::tempdir().unwrap();
        let plugin = home.path().join(".gemini/config/plugins/farhelm");
        let file = home.path().join(".grok/hooks/farhelm.json");
        fs::create_dir_all(plugin.parent().unwrap()).unwrap();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, b"{}").unwrap();
        let hooks = || existing_places(home.path(), None);
        let grok = vec![(AgentKind::Grok, file)];
        fs::write(&plugin, b"personal").unwrap();
        assert_eq!(hooks(), grok);
        fs::remove_file(&plugin).unwrap();
        let target = home.path().join("elsewhere");
        std::os::unix::fs::symlink(&target, &plugin).unwrap();
        assert_eq!(hooks(), grok);
        fs::create_dir(&target).unwrap();
        assert_eq!(hooks(), grok);
        fs::remove_file(&plugin).unwrap();
        fs::create_dir(&plugin).unwrap();
        let found = hooks();
        assert!(found.contains(&(AgentKind::Antigravity, plugin)));
        assert!(found.contains(&grok[0]));
    }

    /// An unsupported destination should surface as a setup refusal before the
    /// installer or Antigravity's directory probe touches it.
    #[farhelm_testtrace::test]
    async fn persistent_hook_setup_refuses_non_utf8_paths() {
        use std::os::unix::ffi::OsStrExt as _;

        let home = tempfile::tempdir().unwrap();
        let invalid = home.path().join(std::ffi::OsStr::from_bytes(b"config\xff"));
        assert!(invalid.to_str().is_none());
        for (kind, root, override_root) in [
            (AgentKind::Grok, home.path(), Some(invalid.as_path())),
            (AgentKind::Antigravity, invalid.as_path(), None),
        ] {
            let error = install(kind, Some(root), override_root, "/stable/farhelm")
                .await
                .unwrap_err();
            let reason = error.to_string();
            assert!(reason.contains("not valid UTF-8"), "{reason}");
            assert!(
                reason.contains(invalid.to_string_lossy().as_ref()),
                "{reason}"
            );
            assert!(!invalid.exists());
        }
    }

    /// The file stays installed when Farhelm goes away. Exercise the command the agent reads, including
    /// the old-file refresh, so a guard that tests a different path or loses the reporter's failure is visible.
    #[farhelm_testtrace::test]
    async fn persistent_hook_commands_survive_uninstall() {
        use std::io::Write as _;
        use std::os::unix::fs::PermissionsExt as _;
        use std::process::{Command, Stdio};

        for (kind, vendor, relative, pointer, missing) in [
            (
                AgentKind::Grok,
                "grok",
                "custom/hooks/farhelm.json",
                "/hooks/SessionStart/0/hooks/0/command",
                "",
            ),
            (
                AgentKind::Antigravity,
                "antigravity",
                ".gemini/config/plugins/farhelm/hooks.json",
                "/farhelm/SessionStart/0/command",
                "{}\n",
            ),
        ] {
            let home = tempfile::tempdir().unwrap();
            let root = home.path();
            let exe = root.join("Farhelm's $HOME copy");
            let path = exe.to_str().unwrap();
            let config = root.join(relative);
            fs::create_dir_all(config.parent().unwrap()).unwrap();
            let custom = root.join("custom");
            install(kind, Some(root), Some(&custom), path)
                .await
                .unwrap();
            let current = fs::read_to_string(&config).unwrap();
            let installed: Value = serde_json::from_str(&current).unwrap();
            let command = installed.pointer(pointer).unwrap().as_str().unwrap();

            // Grok substitutes environment references before handing the command to sh.
            if vendor == "grok" {
                assert!(!command.contains("$HOME"));
            }
            let old = format!(
                "{} internal hook --vendor {vendor}",
                farhelm_proto::text::shell_quote(path)
            );
            let old_bytes = current.replace(
                &serde_json::to_string(command).unwrap(),
                &serde_json::to_string(&old).unwrap(),
            );
            assert_ne!(old_bytes, current);
            fs::write(&config, old_bytes).unwrap();
            install(kind, Some(root), Some(&custom), path)
                .await
                .unwrap();
            assert_eq!(fs::read_to_string(config).unwrap(), current);

            // Compare the pid as well as argv. An extra shell parent changes which process gets credit.
            fs::write(
                &exe,
                r#"#!/bin/sh
printf '%s\n' "$$" "$@"
cat
printf 'diagnostic\n' >&2
exit 17
"#,
            )
            .unwrap();
            fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
            let shell = || {
                let mut sh = Command::new("/bin/sh");
                sh.args(["-c", command]);
                sh
            };
            let mut child = shell()
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let pid = child.id();
            child.stdin.take().unwrap().write_all(b"payload\n").unwrap();
            let output = child.wait_with_output().unwrap();
            assert_eq!(output.status.code(), Some(17), "{output:?}");
            assert_eq!(
                output.stdout,
                format!("{pid}\ninternal\nhook\n--vendor\n{vendor}\npayload\n").as_bytes()
            );
            assert_eq!(output.stderr, b"diagnostic\n");

            let assert_absent = || {
                let output = shell().output().unwrap();
                assert!(output.status.success(), "{output:?}");
                assert_eq!(output.stdout, missing.as_bytes());
                assert!(output.stderr.is_empty());
            };
            fs::set_permissions(&exe, fs::Permissions::from_mode(0o600)).unwrap();
            assert_absent();
            fs::remove_file(&exe).unwrap();
            assert_absent();
            fs::create_dir(&exe).unwrap();
            assert_absent();
        }
    }

    /// Pin the configuration Grok reads from GROK_HOME. In an ordinary shell the command must invoke the stable
    /// executable as one word and omit the announcement, even though the hook also runs outside Farhelm sessions.
    #[farhelm_testtrace::test]
    async fn persistent_hook_file_grok_bytes_use_the_supervisor_override() {
        let home = tempfile::tempdir().unwrap();
        let grok_home = home.path().join("custom-grok");
        let exe = "/stable path/farhelm";
        let destination = grok_home.join("hooks/farhelm.json");
        assert!(!destination.exists());
        install(AgentKind::Grok, Some(home.path()), Some(&grok_home), exe)
            .await
            .unwrap();
        let callback = json!([{
            "hooks": [{ "type": "command", "command": "if [ ! -f '/stable path/farhelm' ] || [ ! -x '/stable path/farhelm' ]; then exit 0; fi; exec '/stable path/farhelm' internal hook --vendor grok", "timeout": 60 }],
        }]);
        let expected = json!({
            "hooks": { "SessionStart": callback, "UserPromptSubmit": callback, "Stop": callback },
        });
        assert_eq!(
            fs::read_to_string(destination).unwrap(),
            format!("{expected:#}\n")
        );
        assert!(!home.path().join(".grok").exists());
    }

    /// Antigravity discovers Farhelm's plugin beside existing configuration. A later start should update changed
    /// bytes in its files and retain the inode of each matching file.
    #[farhelm_testtrace::test]
    async fn persistent_hook_files_antigravity_update_each_file_independently() {
        let home = tempfile::tempdir().unwrap();
        let config = home.path().join(".gemini/config");
        fs::create_dir_all(&config).unwrap();
        let manual = config.join("hooks.json");
        fs::write(&manual, "{\"other-hooks\": {}}\n").unwrap();
        let plugin = config.join("plugins/farhelm/plugin.json");
        let hooks = config.join("plugins/farhelm/hooks.json");
        assert!(!plugin.exists() && !hooks.exists());
        let exe = "/stable path/farhelm";
        install(AgentKind::Antigravity, Some(home.path()), None, exe)
            .await
            .unwrap();

        let manifest = json!({ "name": "farhelm", "displayName": "Farhelm", "version": "1.0.0",
            "description": "Reports conversations to Farhelm for Restart" });
        let callback = json!([{
            "type": "command", "command": "if [ ! -f '/stable path/farhelm' ] || [ ! -x '/stable path/farhelm' ]; then printf '{}\\n'; exit 0; fi; exec '/stable path/farhelm' internal hook --vendor antigravity", "timeout": 60,
        }]);
        let expected = json!({ "farhelm": { "SessionStart": callback, "Stop": callback } });
        assert_eq!(
            fs::read_to_string(&plugin).unwrap(),
            format!("{manifest:#}\n")
        );
        assert_eq!(
            fs::read_to_string(&hooks).unwrap(),
            format!("{expected:#}\n")
        );

        // Keep the original file descriptors open so neither inode can be reused after a replacing rename.
        let original_plugin = fs::File::open(&plugin).unwrap();
        fs::write(&hooks, format!("{expected:#}\n ")).unwrap();
        let original_hooks = fs::File::open(&hooks).unwrap();
        install(AgentKind::Antigravity, Some(home.path()), None, exe)
            .await
            .unwrap();
        assert_eq!(
            fs::metadata(&plugin).unwrap().ino(),
            original_plugin.metadata().unwrap().ino()
        );
        assert_ne!(
            fs::metadata(&hooks).unwrap().ino(),
            original_hooks.metadata().unwrap().ino()
        );
        assert_eq!(
            fs::read_to_string(hooks).unwrap(),
            format!("{expected:#}\n")
        );
        assert_eq!(
            fs::read_to_string(manual).unwrap(),
            "{\"other-hooks\": {}}\n"
        );
    }

    /// A plugin directory pointing at the shared configuration must leave the user's hook groups intact.
    #[farhelm_testtrace::test]
    async fn persistent_hook_files_antigravity_refuses_redirected_plugin_directory() {
        let home = tempfile::tempdir().unwrap();
        let config = home.path().join(".gemini/config");
        fs::create_dir_all(config.join("plugins")).unwrap();
        let manual = config.join("hooks.json");
        fs::write(&manual, "{\"user-hooks\": {}}\n").unwrap();
        let redirect = config.join("plugins/farhelm");
        std::os::unix::fs::symlink(&config, &redirect).unwrap();
        assert_eq!(fs::read_link(&redirect).unwrap(), config);
        let error = install(
            AgentKind::Antigravity,
            Some(home.path()),
            None,
            "/stable/farhelm",
        )
        .await
        .unwrap_err();
        assert!(
            error.to_string().contains("dedicated plugin directory"),
            "{error:#}"
        );
        assert_eq!(
            fs::read_to_string(manual).unwrap(),
            "{\"user-hooks\": {}}\n"
        );
        assert!(!config.join("plugin.json").exists());
    }
}
