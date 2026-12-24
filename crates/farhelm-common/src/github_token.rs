//! GitHub tokens cross the terminal-host boundary only in its child's stdin
//! specification. The supervisor reads the Farhelm-owned file at each spawn;
//! nothing is cached in a launch record or passed on a command line.
//!
//! `gh` reads `GH_TOKEN` by itself and Git does not, so [`inject`] also gives the child Git settings that make Git ask
//! for it (R-AJ5AV).
//!
//! The helm uses [`host_file`] to deliver the token; [`read_file`] and [`inject`] serve the supervisor's spawn path,
//! [`parse`] also its installer of a token the helm sends over the protocol, and the helm must not use them to read the
//! token back (R-27A42).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// One host's supervisor state directory also owns its managed token. The helm
/// uses this same path for atomic replacement; older supervisors ignore it.
pub fn host_file(state_dir: &Path) -> PathBuf {
    state_dir.join("github-token")
}

/// Share the container reader's validation without sharing its absence policy.
/// Only NotFound means absent. Decode separately so an OS error can reach
/// the user without ever forwarding a decoder error holding private bytes.
pub fn read_file(path: &Path) -> anyhow::Result<Option<String>> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => anyhow::bail!("could not read the GitHub token file: {error}"),
    };
    let text = String::from_utf8(bytes)
        .map_err(|_| anyhow::anyhow!("could not read the GitHub token file"))?;
    parse(&text).map(Some)
}

/// The reader's acceptance test for the file's text, returning the token it would inject.
///
/// Shared with the supervisor's installer of the file, which must never write a value [`read_file`] would refuse
/// at the next spawn. Errors carry fixed text that cannot quote the value.
pub fn parse(text: &str) -> anyhow::Result<String> {
    let token = text.trim();
    anyhow::ensure!(!token.is_empty(), "GitHub token file is empty");
    anyhow::ensure!(!token.contains('\0'), "GitHub token file contains NUL");
    Ok(token.to_string())
}

/// The variable `git -c` itself uses to hand configuration to the Git processes it starts.
///
/// Public for a caller that has no environment list and must carry the inherited value into [`inject`] by hand.
pub const GIT_CONFIG_PARAMETERS: &str = "GIT_CONFIG_PARAMETERS";

/// The settings of R-AJ5AV, as two [`GIT_CONFIG_PARAMETERS`] entries.
///
/// The order matters. An empty value clears the helpers collected so far for github.com, so the first entry drops the
/// user's own and the second leaves this one alone in the list. A helper that stayed in it would be handed the token to
/// save after every successful use.
///
/// The helper reads the token from its own environment when Git runs it, so the settings never hold it, and `printf` is
/// a shell builtin, so it does not reach an argument list either. Each entry is one `'key=value'` word, the only form
/// Git before 2.31 reads. That works unescaped because neither value contains a single quote.
const GIT_SETTINGS: &str = concat!(
    "'credential.https://github.com.helper=' ",
    "'credential.https://github.com.helper=!f() { ",
    r#"test "$1" = get && test -n "$GH_TOKEN" && "#,
    r#"printf "username=x-access-token\npassword=%s\n" "$GH_TOKEN"; "#,
    "}; f'",
);

/// Give this child the current managed token, as `GH_TOKEN` for `gh` and through [`GIT_SETTINGS`] for Git (R-AJ5AV).
///
/// Runs after the child's ordinary environment has been assembled, and changes only those two variables: the managed
/// token replaces an inherited one, and an inherited [`GIT_CONFIG_PARAMETERS`] keeps its entries, ahead of Farhelm's so
/// that a helper among them is cleared too. A missing file leaves the environment alone, and an invalid one is an error
/// that changes nothing. Callers supply the path explicitly so tests need no process-environment mutation.
pub fn inject(env: &mut Vec<(OsString, OsString)>, path: &Path) -> anyhow::Result<()> {
    let Some(token) = read_file(path)? else {
        return Ok(());
    };
    let mut settings = env
        .iter()
        .find(|(name, _)| name == GIT_CONFIG_PARAMETERS)
        .map(|(_, inherited)| inherited.clone())
        .unwrap_or_default();
    // Git refuses a value that starts with a space, and then every Git command in the child fails.
    if !settings.is_empty() {
        settings.push(" ");
    }
    settings.push(GIT_SETTINGS);
    env.retain(|(name, _)| name != "GH_TOKEN" && name != GIT_CONFIG_PARAMETERS);
    env.push(("GH_TOKEN".into(), token.into()));
    env.push((GIT_CONFIG_PARAMETERS.into(), settings));
    env.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    use std::io::Write as _;
    use std::os::unix::ffi::OsStrExt as _;
    use std::process::{Command, Output, Stdio};

    const TOKEN: &str = "fictional-managed-token";

    /// A login directory with its own Git configuration, for running the real `git` with an injected environment.
    ///
    /// Only Git can say whether it accepts the settings and what they do, so the tests ask it instead of comparing the
    /// variable's text. The child's environment is cleared first, the machine's configuration is not read, and Git runs
    /// in this directory, outside any repository, since a checkout's own settings would apply too. So nothing here can
    /// reach a developer's own credentials. Nothing contacts a network: `git credential` only talks to helpers.
    struct GitHome {
        root: tempfile::TempDir,
        config: String,
    }

    impl GitHome {
        /// A home whose `.gitconfig` configures the recording helper once per name in `sections`: "" for every host,
        /// or a URL for that one.
        fn new(sections: &[&str]) -> Self {
            let root = tempfile::tempdir().unwrap();
            // Answers with the user's own login, and records each call with everything Git tells it.
            std::fs::write(
                root.path().join("helper"),
                "printf '%s\\n' \"$1\" >> \"$HOME/helper-calls\"\n\
                 cat >> \"$HOME/helper-calls\"\n\
                 test \"$1\" = get && printf 'username=user\\npassword=own-login\\n'\n\
                 exit 0\n",
            )
            .unwrap();
            let config: String = sections
                .iter()
                .map(|url| match *url {
                    "" => "[credential]\n".to_string(),
                    url => format!("[credential \"{url}\"]\n"),
                } + "\thelper = \"!sh \\\"$HOME/helper\\\"\"\n")
                .collect();
            std::fs::write(root.path().join(".gitconfig"), &config).unwrap();
            Self { root, config }
        }

        /// Store `token` as the host's managed token.
        fn choose(&self, token: &str) {
            std::fs::write(host_file(self.root.path()), token).unwrap();
        }

        /// The environment of a child that inherits `extra`, after [`inject`].
        fn environment(&self, extra: &[(&str, &OsStr)]) -> Vec<(OsString, OsString)> {
            let mut env: Vec<(OsString, OsString)> = vec![
                ("PATH".into(), std::env::var_os("PATH").unwrap()),
                ("HOME".into(), self.root.path().into()),
                ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                // The temporary directory can itself be inside a repository.
                (
                    "GIT_CEILING_DIRECTORIES".into(),
                    self.root.path().parent().unwrap().into(),
                ),
                ("GIT_TERMINAL_PROMPT".into(), "0".into()),
            ];
            env.extend(
                extra
                    .iter()
                    .map(|(name, value)| ((*name).into(), (*value).into())),
            );
            inject(&mut env, &host_file(self.root.path())).unwrap();
            env
        }

        /// What the user's helper was called with so far, and forget it.
        fn helper_calls(&self) -> String {
            let log = self.root.path().join("helper-calls");
            let calls = std::fs::read_to_string(&log).unwrap_or_default();
            let _ = std::fs::remove_file(log);
            calls
        }

        /// Run `git` here with exactly `env`, giving it `input`.
        fn git(&self, env: &[(OsString, OsString)], args: &[&str], input: &str) -> Output {
            let mut child = Command::new("git")
                .args(args)
                .current_dir(self.root.path())
                .env_clear()
                .envs(env.iter().cloned())
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(input.as_bytes())
                .unwrap();
            child.wait_with_output().unwrap()
        }

        /// The username and password Git would use for `https://<host>`, or None when it finds no login.
        fn login(&self, env: &[(OsString, OsString)], host: &str) -> Option<(String, String)> {
            let output = self.git(
                env,
                &["credential", "fill"],
                &format!("protocol=https\nhost={host}\n\n"),
            );
            let stdout = String::from_utf8(output.stdout).unwrap();
            let field = |name: &str| {
                stdout
                    .lines()
                    .find_map(|line| line.strip_prefix(name))
                    .map(str::to_string)
            };
            output
                .status
                .success()
                .then(|| (field("username=").unwrap(), field("password=").unwrap()))
        }
    }

    /// The login the managed token gives.
    fn managed(token: &str) -> Option<(String, String)> {
        Some(("x-access-token".into(), token.into()))
    }

    /// The login the user's own helper gives.
    fn own() -> Option<(String, String)> {
        Some(("user".into(), "own-login".into()))
    }

    /// Git in a child signs in to github.com with the managed token, and the user's credential helpers neither answer
    /// for that host nor learn the token.
    ///
    /// Why: a helper left in Git's list is given the token after its first successful use, and `store` or a keychain
    /// helper then writes it down. The user's configuration file has to survive unchanged, since avoiding an edit to it
    /// is why the settings travel in the environment. Spec: with a helper for every host, one for github.com, or both,
    /// `fill` for github.com answers with the token and `approve` tells no helper about it; for other hosts, GitHub's
    /// own gist host and an Enterprise server among them, the user's helper answers and is told as before.
    #[test]
    fn git_uses_the_managed_token_for_github_and_the_users_helpers_elsewhere() {
        for sections in [
            [""].as_slice(),
            &["https://github.com"],
            &["", "https://github.com"],
        ] {
            let home = GitHome::new(sections);
            let without = home.environment(&[]);
            assert_eq!(
                home.login(&without, "github.com"),
                own(),
                "premise: without a token the user's helper answers, {sections:?}"
            );
            assert!(home.helper_calls().starts_with("get\n"));

            home.choose(TOKEN);
            let env = home.environment(&[]);
            assert_eq!(
                home.login(&env, "github.com"),
                managed(TOKEN),
                "{sections:?}"
            );
            let approved = |host: &str, password: &str| {
                let output = home.git(
                    &env,
                    &["credential", "approve"],
                    &format!("protocol=https\nhost={host}\nusername=name\npassword={password}\n\n"),
                );
                assert!(output.status.success(), "{output:?}");
            };
            approved("github.com", TOKEN);
            assert_eq!(home.helper_calls(), "", "{sections:?}");

            if sections.contains(&"") {
                for host in ["gist.github.com", "github.example.com", "git.example.com"] {
                    assert_eq!(home.login(&env, host), own(), "{host}");
                    home.helper_calls();
                    approved(host, "other-login");
                    let calls = home.helper_calls();
                    assert!(
                        calls.starts_with("store\n") && calls.contains("password=other-login"),
                        "{host}: {calls}"
                    );
                }
            }
            assert_eq!(
                std::fs::read_to_string(home.root.path().join(".gitconfig")).unwrap(),
                home.config
            );
        }
    }

    /// Git settings the child inherits keep applying beside Farhelm's, whichever of Git's two variables carries them.
    ///
    /// Why: a supervisor can be started with settings of its own, and one malformed value makes every Git command in
    /// the session fail. Spec: entries in either quoting form, one that is not UTF-8, an empty value and an absent one
    /// all leave Git working, with the inherited setting in force and the token used for github.com. A credential
    /// helper among them is not asked about github.com. `GIT_CONFIG_COUNT` settings are untouched.
    #[test]
    fn inherited_git_settings_still_apply() {
        let home = GitHome::new(&[]);
        home.choose(TOKEN);
        let own_helper = r#"'credential.helper=!sh "$HOME/helper"'"#;
        for (inherited, key, expected) in [
            (
                b"'user.name=Inherited'".as_slice(),
                "user.name",
                b"Inherited\n".as_slice(),
            ),
            (b"'user.name'='Inherited'", "user.name", b"Inherited\n"),
            (b"'user.name=\xff\xfe'", "user.name", b"\xff\xfe\n"),
            (b"", "user.name", b""),
            (
                own_helper.as_bytes(),
                "credential.helper",
                b"!sh \"$HOME/helper\"\n",
            ),
        ] {
            let env = home.environment(&[(GIT_CONFIG_PARAMETERS, OsStr::from_bytes(inherited))]);
            assert_eq!(
                home.git(&env, &["config", "--get", key], "").stdout,
                expected,
                "{inherited:?}"
            );
            assert_eq!(
                home.login(&env, "github.com"),
                managed(TOKEN),
                "{inherited:?}"
            );
            assert_eq!(home.helper_calls(), "", "{inherited:?}");
            if key == "credential.helper" {
                assert_eq!(
                    home.login(&env, "git.example.com"),
                    own(),
                    "premise: the inherited helper works"
                );
            }
        }

        let env = home.environment(&[
            ("GIT_CONFIG_COUNT", OsStr::new("1")),
            ("GIT_CONFIG_KEY_0", OsStr::new("user.email")),
            ("GIT_CONFIG_VALUE_0", OsStr::new("counted@example.invalid")),
        ]);
        assert_eq!(
            home.git(&env, &["config", "--get", "user.email"], "")
                .stdout,
            b"counted@example.invalid\n"
        );
        assert_eq!(home.login(&env, "github.com"), managed(TOKEN));
    }

    /// Git follows the `GH_TOKEN` its process ends up with, and has no login for github.com when there is none.
    ///
    /// Why: a startup file that sets another token expresses the user's intent (R-569FE), and Git and `gh` disagreeing
    /// about it would be baffling. The empty case is one of R-AJ5AV's accepted gaps: the user's helper stays skipped,
    /// and Git must fail there rather than answer with an empty password.
    #[test]
    fn git_follows_the_tokens_later_changes_in_the_child() {
        let home = GitHome::new(&[""]);
        home.choose(TOKEN);
        let mut env = home.environment(&[]);
        for (name, value) in &mut env {
            if name == "GH_TOKEN" {
                *value = "fictional-startup-token".into();
            }
        }
        assert_eq!(
            home.login(&env, "github.com"),
            managed("fictional-startup-token")
        );
        env.retain(|(name, _)| name != "GH_TOKEN");
        assert_eq!(home.login(&env, "github.com"), None);
        assert_eq!(home.helper_calls(), "");
    }

    /// Each launch sees replacement bytes, while an absent managed file keeps
    /// ordinary host configuration intact and does not invent an empty token.
    /// The token is in GH_TOKEN alone: the Git settings beside it are the same
    /// for every token.
    #[test]
    fn each_injection_reads_the_current_file_and_preserves_unmanaged_environment() {
        let root = tempfile::tempdir().unwrap();
        let path = host_file(root.path());
        let original = vec![
            ("GH_TOKEN".into(), "ambient-fictional-token".into()),
            ("GIT_CONFIG_PARAMETERS".into(), "'user.name=x'".into()),
            ("KEEP".into(), "kept".into()),
        ];
        let mut env: Vec<(OsString, OsString)> = original.clone();
        inject(&mut env, &path).unwrap();
        assert_eq!(env, original);
        for value in ["fictional-first-token", "fictional-replacement-token"] {
            std::fs::write(&path, format!(" {value}\n")).unwrap();
            let mut env = original.clone();
            inject(&mut env, &path).unwrap();
            assert_eq!(
                env,
                vec![
                    ("GH_TOKEN".into(), value.into()),
                    (
                        "GIT_CONFIG_PARAMETERS".into(),
                        format!("'user.name=x' {GIT_SETTINGS}").into()
                    ),
                    ("KEEP".into(), "kept".into())
                ]
            );
        }
    }

    /// A malformed file refuses a new spawn without erasing the caller's
    /// environment or disclosing bytes through any diagnostic chain.
    #[test]
    fn invalid_values_refuse_without_contents_or_partial_environment_changes() {
        let root = tempfile::tempdir().unwrap();
        let path = host_file(root.path());
        for bytes in [
            b" \n".as_slice(),
            b"fictional-private-marker\0tail",
            b"fictional-private-marker\xff",
        ] {
            std::fs::write(&path, bytes).unwrap();
            let mut env = vec![("KEEP".into(), "kept".into())];
            let error = inject(&mut env, &path).unwrap_err();
            if bytes.ends_with(&[0xff]) {
                assert_eq!(format!("{error:#}"), "could not read the GitHub token file");
            }
            assert!(!format!("{error:#}").contains("fictional-private-marker"));
            assert_eq!(env, vec![("KEEP".into(), "kept".into())]);
        }
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        // An unreadable file should tell the user what the OS refused.
        let cause = std::fs::read(&path).unwrap_err();
        assert!(
            read_file(&path)
                .unwrap_err()
                .to_string()
                .contains(&cause.to_string())
        );
    }
}
