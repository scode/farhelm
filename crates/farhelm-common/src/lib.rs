//! Local-machine plumbing the helm and the supervisor share.
//!
//! Both programs keep state on the machine they run on: a private state
//! directory, files written with a known atomicity, a SQLite database, and the
//! credential files the helm delivers and the supervisor reads at each spawn.
//! The helm also dials the supervisor on its own machine and cleans up after
//! one when it uninstalls a host. The two may not link each other outside
//! tests (R-8F135, `crates/INTERNALS.md`), so the code both need lives here
//! and depends on no other Farhelm crate (R-MVW53). The supervisor re-exports
//! what moved at its old path, whole modules for the self-contained helpers
//! and single items for the socket dial and the terminal hosts' names
//! (R-27A42); the helm imports from here.
//!
//! Wire vocabulary is not here: anything the two exchange as messages, or
//! name in them, is the proto crate's.

pub mod db;
pub mod files;
pub mod github_token;
pub mod recipe_credentials;
pub mod supervisor_socket;
pub mod terminal_hosts;

/// Create a state directory (and parents) restricted to the owning user.
///
/// The 0700 mode is a security boundary, not tidiness: the supervisor's
/// unix socket lives here, and connecting to it means creating sessions
/// with an arbitrary command line — code execution as this user. The
/// supervisor API has no authentication and is reachable only through
/// that socket (R-MX8V1), so filesystem permissions are the whole boundary,
/// and inheriting an ambient umask of 002 or 000 would silently open it
/// to other local users. Same reasoning for the helm's directory, which
/// holds ssh ControlMaster sockets.
/// The mode is applied at creation (`DirBuilder::mode`), not by a chmod
/// afterwards: create-then-chmod leaves a window where a permissive umask
/// exposes the directory, and a local attacker who opens it in that window
/// keeps their descriptor across the chmod. mkdir's mode is only ever
/// masked *down* by the umask, so the directory is never briefly wider
/// than 0700. The `set_permissions` that follows is the repair path — for
/// a pre-existing directory, or one a restrictive umask narrowed below
/// 0700 — not the mechanism.
pub async fn ensure_private_dir(path: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut builder = tokio::fs::DirBuilder::new();
    builder.recursive(true).mode(0o700);
    builder.create(path).await?;
    tokio::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).await?;
    Ok(())
}

/// Default state directory: `~/.local/state/farhelm` (R-PWQWX), honoring
/// `XDG_STATE_HOME` when set. Everything the supervisor persists — terminal
/// hosts' sockets, launch specs, its own unix socket — lives under here.
///
/// There is deliberately no current-directory fallback. Helm and
/// supervisor often start in different directories (especially under a
/// service manager), so inventing `./.local/state` makes them silently
/// disagree about the socket and may persist credentials in an arbitrary
/// working directory.
pub fn default_state_dir() -> anyhow::Result<std::path::PathBuf> {
    default_state_dir_from(std::env::var_os("XDG_STATE_HOME"), std::env::var_os("HOME"))
}

/// The state directory rule itself, for callers that resolved the two
/// inputs themselves: `$XDG_STATE_HOME/farhelm` when that variable carries
/// something, `~/.local/state/farhelm` otherwise.
///
/// The entry point for code that must not read the environment at all.
/// `farhelm uninstall` captures both values once and computes every path
/// from that capture, which is what lets its tests drive the whole command
/// without touching the test process's environment, while still naming the
/// SAME directory a helm or supervisor resolving its own default would
/// pick. An empty value counts as unset, matching the shell's
/// `${VAR:-default}` and [`default_state_dir`].
///
/// A RELATIVE value counts as unset too, as the XDG Base Directory spec
/// asks. Taken literally it would resolve against each process's own working
/// directory: systemd starts the services in `$HOME`, while an operator
/// command like `farhelm helm checkout-config` runs wherever the shell is, so
/// the two would read different state trees.
pub fn default_state_dir_for(
    xdg_state_home: Option<&std::ffi::OsStr>,
    home: &std::path::Path,
) -> std::path::PathBuf {
    match xdg_state_home.filter(|value| usable_xdg_state_home(value)) {
        Some(xdg) => std::path::PathBuf::from(xdg).join("farhelm"),
        None => home.join(".local").join("state").join("farhelm"),
    }
}

/// The pure decision half of [`default_state_dir`], separated so tests
/// can exercise missing and non-UTF-8 environment values without
/// mutating the test runner's process environment.
///
/// Only the "neither is set" refusal lives here; the layout rule itself
/// is [`default_state_dir_for`], so the environment-reading path and the
/// injected one cannot come to disagree about where state belongs.
fn default_state_dir_from(
    xdg: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> anyhow::Result<std::path::PathBuf> {
    let xdg = xdg.filter(|value| usable_xdg_state_home(value));
    let home = home.filter(|value| !value.is_empty());
    if xdg.is_none() && home.is_none() {
        anyhow::bail!("neither an absolute XDG_STATE_HOME nor HOME is set; use --state-dir");
    }
    Ok(default_state_dir_for(
        xdg.as_deref(),
        std::path::Path::new(home.as_deref().unwrap_or_default()),
    ))
}

/// Whether an `XDG_STATE_HOME` value is one to honor: non-empty and
/// absolute. See [`default_state_dir_for`] for why a relative one is ignored.
fn usable_xdg_state_home(value: &std::ffi::OsStr) -> bool {
    !value.is_empty() && std::path::Path::new(value).is_absolute()
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    /// These modes ARE the security boundary (no other authentication
    /// exists on the socket or the launch specs), so the final modes are
    /// pinned here — under the default 022 umask, plain creation yields
    /// world-readable 0755/0644 and nothing else would notice a dropped
    /// `set_permissions` or `OpenOptions::mode`. What end-state
    /// assertions cannot observe is the window-free-creation property
    /// (mode at mkdir/open rather than chmod-after); that mechanism is
    /// documented on the functions and reviewed, not tested.
    #[farhelm_testtrace::test]
    async fn private_dir_is_created_0700_and_repaired_to_it() {
        let tmp = tempfile::tempdir().unwrap();

        let fresh = tmp.path().join("a").join("b");
        super::ensure_private_dir(&fresh).await.unwrap();
        let mode = std::fs::metadata(&fresh).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700, "fresh dir must be 0700, got {mode:o}");

        // Pre-existing too-wide directory: the repair path must narrow it.
        let wide = tmp.path().join("wide");
        std::fs::create_dir(&wide).unwrap();
        std::fs::set_permissions(&wide, std::fs::Permissions::from_mode(0o755)).unwrap();
        super::ensure_private_dir(&wide).await.unwrap();
        let mode = std::fs::metadata(&wide).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700, "existing dir must be repaired to 0700");
    }

    /// Helm and supervisor must never invent cwd-relative state when
    /// service-manager environments omit HOME. The helper also proves
    /// paths stay native OsStrings instead of rejecting non-UTF-8 homes.
    #[farhelm_testtrace::test]
    fn default_state_dir_requires_a_real_home_and_accepts_native_paths() {
        use std::os::unix::ffi::OsStringExt;

        assert!(super::default_state_dir_from(None, None).is_err());
        assert_eq!(
            super::default_state_dir_from(Some("/xdg".into()), Some("/home/u".into())).unwrap(),
            std::path::PathBuf::from("/xdg/farhelm")
        );
        assert_eq!(
            super::default_state_dir_from(None, Some("/home/u".into())).unwrap(),
            std::path::PathBuf::from("/home/u/.local/state/farhelm")
        );
        let native_home = std::ffi::OsString::from_vec(b"/home/\xff".to_vec());
        assert_eq!(
            super::default_state_dir_from(None, Some(native_home.clone())).unwrap(),
            std::path::PathBuf::from(native_home).join(".local/state/farhelm")
        );
    }

    /// An EMPTY `XDG_STATE_HOME` is unset, exactly as `${VAR:-default}`
    /// reads it. A unit or profile that writes `XDG_STATE_HOME=` means "no
    /// override" to whoever wrote it, and the alternative reading — a
    /// relative `farhelm` directory under whatever the service's working
    /// directory happens to be — would put the helm and its supervisor on
    /// different state trees and hide their socket from each other.
    ///
    /// Both entry points are checked because `farhelm uninstall` computes
    /// the path it retains through the injected one while a running helm or
    /// supervisor computes its own through the environment one; they must
    /// agree.
    #[farhelm_testtrace::test]
    fn an_empty_xdg_state_home_falls_back_to_the_home_layout() {
        let expected = std::path::PathBuf::from("/home/u/.local/state/farhelm");
        assert_eq!(
            super::default_state_dir_from(Some("".into()), Some("/home/u".into())).unwrap(),
            expected
        );
        assert_eq!(
            super::default_state_dir_for(
                Some(std::ffi::OsStr::new("")),
                std::path::Path::new("/home/u")
            ),
            expected
        );
        assert_eq!(
            super::default_state_dir_for(None, std::path::Path::new("/home/u")),
            expected
        );
        assert_eq!(
            super::default_state_dir_for(
                Some(std::ffi::OsStr::new("/xdg")),
                std::path::Path::new("/home/u")
            ),
            std::path::PathBuf::from("/xdg/farhelm")
        );
    }

    /// A relative `XDG_STATE_HOME` is ignored, on both entry points.
    ///
    /// Why: taken literally it resolves against each process's working
    /// directory, and an earlier release's `farhelm helm setup` pinned it
    /// unresolved into both of its units. systemd starts them in `$HOME`
    /// while an operator command runs wherever its shell is, so an operator
    /// command such as `farhelm helm checkout-config` could read a different
    /// state tree than the running helm. The XDG Base Directory spec says to
    /// ignore a relative value. Spec: the home layout is used instead, and
    /// with no HOME either, the environment path refuses rather than
    /// inventing one.
    #[farhelm_testtrace::test]
    fn a_relative_xdg_state_home_is_ignored() {
        let expected = std::path::PathBuf::from("/home/u/.local/state/farhelm");
        assert_eq!(
            super::default_state_dir_for(
                Some(std::ffi::OsStr::new("relative/state")),
                std::path::Path::new("/home/u")
            ),
            expected
        );
        assert_eq!(
            super::default_state_dir_from(Some("relative/state".into()), Some("/home/u".into()))
                .unwrap(),
            expected
        );
        assert!(super::default_state_dir_from(Some("relative/state".into()), None).is_err());
    }
}
