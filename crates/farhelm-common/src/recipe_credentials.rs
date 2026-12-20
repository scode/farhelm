//! Read endpoint metadata and child environment entries from one private snapshot per spawn.
//! Only the metadata can take part in composing a saved launch specification.
//!
//! The helm uses this module for the file's name and format when it delivers the file; [`RecipeCredentials::read`] and
//! [`RecipeCredentials::inject`] serve the supervisor's spawn path, [`RecipeCredentials::parse`] also its installer of
//! a file the helm sends over the protocol, and the helm must not use them to read credentials back (R-27A42).

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio::io::AsyncReadExt;

/// Size limit for the private file before parsing or passing data to a host.
pub const MAX_FILE_BYTES: usize = 1024 * 1024;

/// The Codex provider names this variable in its argv. Only the child's environment carries its value.
pub const CODEX_ENDPOINT_TOKEN_ENV: &str = "FARHELM_CODEX_ENDPOINT_TOKEN";

/// Non-secret provider settings are sufficient for argv composition. Reading the token and these settings from
/// one snapshot keeps a launch from pairing a rotated token with the previous endpoint.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CodexEndpoint {
    pub base_url: String,
    pub has_token: bool,
}

/// The file contract for managed child environment entries. The environment
/// includes credential values, so the snapshot has no debug formatter.
#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeCredentials {
    /// Child environment entries. The helm chooses their names by recipe mode.
    pub env: BTreeMap<String, String>,
    /// An older Claude-only file has no Codex provider to select.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codex_endpoint: Option<CodexEndpoint>,
}

/// The helm uses this basename for atomic delivery into the host state dir.
pub fn host_file(state_dir: &Path) -> PathBuf {
    state_dir.join("agent-credentials")
}

impl RecipeCredentials {
    /// Read one snapshot of the installed credentials for a spawn. A missing
    /// file leaves unmanaged hosts alone. Keep OS errors, but let only
    /// fixed messages escape parsing since a parser can quote private data.
    pub async fn read(path: &Path) -> anyhow::Result<Self> {
        let opened = tokio::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(path)
            .await;
        let file = match opened {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => anyhow::bail!("could not open the recipe credentials file: {error}"),
        };
        anyhow::ensure!(
            file.metadata()
                .await
                .map_err(|error| anyhow::anyhow!(
                    "could not inspect the recipe credentials file: {error}"
                ))?
                .is_file(),
            "the recipe credentials file must be a regular file"
        );
        let mut bytes = Vec::new();
        file.take(MAX_FILE_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .await
            .map_err(|error| {
                anyhow::anyhow!("could not read the recipe credentials file: {error}")
            })?;
        Self::parse(&bytes)
    }

    /// The reader's acceptance test for one file's bytes, shared with the supervisor's installer of the file.
    ///
    /// The supervisor writes this file itself when the helm delivers it over the protocol, and it must never
    /// install bytes that [`RecipeCredentials::read`] would refuse at the next spawn: that would turn a delivery
    /// the helm saw succeed into launches that fail later. Errors carry fixed text, because a parser error can
    /// quote private data.
    pub fn parse(bytes: &[u8]) -> anyhow::Result<Self> {
        anyhow::ensure!(
            bytes.len() <= MAX_FILE_BYTES,
            "the recipe credentials file is too large"
        );
        let credentials: Self = serde_json::from_slice(bytes)
            .map_err(|_| anyhow::anyhow!("the recipe credentials file is invalid"))?;
        credentials.validate()?;
        Ok(credentials)
    }

    /// Reject malformed process environment entries before a launch
    /// publishes its spec or creates a terminal.
    fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.env.iter().all(|(name, value)| !name.is_empty()
                && !name.contains(['=', '\0'])
                && !value.contains('\0')),
            "the recipe credentials file has an invalid environment entry"
        );
        anyhow::ensure!(
            self.codex_endpoint
                .as_ref()
                .is_some_and(|endpoint| endpoint.has_token)
                == self.env.contains_key(CODEX_ENDPOINT_TOKEN_ENV)
                && self.codex_endpoint.as_ref().is_none_or(|endpoint| {
                    !endpoint.base_url.trim().is_empty() && !endpoint.base_url.contains('\0')
                }),
            "the recipe credentials file has an invalid Codex endpoint"
        );
        Ok(())
    }

    /// Replace only entries that the recipe manages and leave the rest of
    /// the child's composed environment intact.
    pub fn inject(self, env: &mut Vec<(OsString, OsString)>) {
        if self.env.is_empty() {
            return;
        }
        env.retain(|(name, _)| {
            name.to_str()
                .is_none_or(|name| !self.env.contains_key(name))
        });
        env.extend(
            self.env
                .into_iter()
                .map(|(key, value)| (key.into(), value.into())),
        );
        env.sort_by(|left, right| left.0.cmp(&right.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file in place of the state directory makes open fail even for
    /// root. Preserve the cause so a broken installation is diagnosable.
    #[farhelm_testtrace::test]
    async fn unreadable_recipe_credentials_report_the_os_error() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let path = host_file(file.path());
        let cause = std::fs::File::open(&path).unwrap_err();
        let error = RecipeCredentials::read(&path).await.err().unwrap();
        assert!(error.to_string().contains(&cause.to_string()), "{error}");
    }

    /// Upgrading the supervisor must accept files written by the Claude-only helm. Codex's new descriptor and its
    /// token presence are checked together before the spawn can use either one.
    ///
    /// The Claude-only sample carries an API endpoint key, the kind of Claude entry the helm still writes.
    #[farhelm_testtrace::test]
    async fn codex_endpoint_and_token_are_one_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        let path = host_file(dir.path());
        std::fs::write(
            &path,
            br#"{"env":{"ANTHROPIC_AUTH_TOKEN":"fixture-bearer"}}"#,
        )
        .unwrap();
        let old = RecipeCredentials::read(&path).await.unwrap();
        assert!(old.codex_endpoint.is_none());
        assert_eq!(old.env["ANTHROPIC_AUTH_TOKEN"], "fixture-bearer");

        for has_token in [false, true] {
            let mut snapshot = RecipeCredentials {
                codex_endpoint: Some(CodexEndpoint {
                    base_url: "http://127.0.0.1:1234/v1".into(),
                    has_token,
                }),
                ..RecipeCredentials::default()
            };
            if has_token {
                snapshot
                    .env
                    .insert(CODEX_ENDPOINT_TOKEN_ENV.into(), "fixture-bearer".into());
            }
            std::fs::write(&path, serde_json::to_vec(&snapshot).unwrap()).unwrap();
            let loaded = RecipeCredentials::read(&path).await.unwrap();
            assert_eq!(loaded.codex_endpoint.as_ref().unwrap().has_token, has_token);
            assert_eq!(loaded.env, snapshot.env);
        }
    }

    /// A refused launch can surface this error in logs or to a client. A
    /// malformed file must never send its credential values along with it.
    #[farhelm_testtrace::test]
    async fn malformed_recipe_credentials_do_not_leak_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = host_file(dir.path());
        for input in [
            r#"{"fictional-private":"unknown field"}"#,
            r#"{"env":{"BAD=NAME":"fictional-private"}}"#,
            r#"{"env":{"GOOD":"fictional-private\u0000"}}"#,
            r#"{"env":{},"codex_endpoint":{"base_url":"fictional-private","has_token":true}}"#,
            r#"{"env":{"FARHELM_CODEX_ENDPOINT_TOKEN":"fictional-private"}}"#,
        ] {
            std::fs::write(&path, input).unwrap();
            let Err(error) = RecipeCredentials::read(&path).await else {
                panic!("the malformed credentials file was accepted");
            };
            assert!(!format!("{error:#}").contains("fictional-private"));
        }
    }
}
