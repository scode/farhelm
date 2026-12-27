//! The directories a supervisor's host sockets live in: `<state dir>/hosts`
//! for terminal hosts and `<state dir>/agents` for agent hosts.
//!
//! A host trusts every process that can reach its socket
//! (`crates/terminal-host/SPEC.md`, "Security"; `crates/agent-host/CONTRACT.md`
//! says the same of agent hosts), and connecting means typing into a
//! terminal or writing to an agent's input, which is code execution as this
//! user. So the directory's permissions are the whole boundary: it must be a
//! real directory, owned by this user, and private (0700). One that exists in
//! any other shape is refused rather than repaired: something other than
//! Farhelm made it, or loosened it, and a supervisor that quietly fixed the
//! mode would still hand its terminals to whoever was able to get in before.
//!
//! The two directories are held to exactly the same rules, by the same code
//! ([`SocketDir`] says which one a call means). They are kept apart so that
//! nothing that reads `hosts/` (the registry's scan, which speaks only the
//! terminal host's protocol) ever meets an agent host's socket.

use std::fs;
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

/// The socket directories' names inside the state directory, defined in
/// `farhelm-common` because the helm's uninstall step names them too.
pub use farhelm_common::terminal_hosts::{AGENTS_DIR_NAME, HOSTS_DIR_NAME};

/// Which of a state directory's two socket directories a call means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketDir {
    /// `<state dir>/hosts`: terminal hosts, the only ones the registry scans.
    Hosts,
    /// `<state dir>/agents`: agent hosts.
    Agents,
}

impl SocketDir {
    /// Both directories, in the order a stop visits them.
    pub const ALL: [SocketDir; 2] = [SocketDir::Hosts, SocketDir::Agents];

    /// The directory's name inside the state directory.
    pub fn name(self) -> &'static str {
        match self {
            SocketDir::Hosts => HOSTS_DIR_NAME,
            SocketDir::Agents => AGENTS_DIR_NAME,
        }
    }

    /// What lives in it, for messages: "terminal host" or "agent host".
    pub fn what(self) -> &'static str {
        match self {
            SocketDir::Hosts => "terminal host",
            SocketDir::Agents => "agent host",
        }
    }

    /// Directory errors reach the app, where "host" names the machine.
    /// The maintenance stop report still uses [`Self::what`] for its labels.
    fn error_noun(self) -> &'static str {
        match self {
            SocketDir::Hosts => self.what(),
            SocketDir::Agents => "agent process",
        }
    }

    /// This directory of `state_dir`, whether or not it exists.
    pub fn of(self, state_dir: &Path) -> PathBuf {
        state_dir.join(self.name())
    }
}

/// The terminal hosts' socket directory of `state_dir`, whether or not it
/// exists.
pub fn hosts_dir(state_dir: &Path) -> PathBuf {
    SocketDir::Hosts.of(state_dir)
}

/// The agent hosts' socket directory of `state_dir`, whether or not it
/// exists.
pub fn agents_dir(state_dir: &Path) -> PathBuf {
    SocketDir::Agents.of(state_dir)
}

/// Why a socket directory cannot be used. `what` names the kind of host the
/// directory is for (`SocketDir::error_noun`), so a message says which of the
/// two it was.
#[derive(Debug, thiserror::Error)]
pub enum HostsDirError {
    /// Creating it, or reading what is there, failed.
    #[error("{what} directory {path}: {source}")]
    Io {
        what: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    /// Something other than a directory (a file, a symlink) has its name.
    #[error("{what} directory {path} is not a directory")]
    NotADirectory { what: &'static str, path: PathBuf },
    /// It belongs to another user.
    #[error("{what} directory {path} belongs to uid {owner}, not to this user (uid {expected})")]
    WrongOwner {
        what: &'static str,
        path: PathBuf,
        owner: u32,
        expected: u32,
    },
    /// Its permissions are not exactly 0700.
    #[error("{what} directory {path} has mode {mode:04o}; it must be 0700")]
    WrongMode {
        what: &'static str,
        path: PathBuf,
        mode: u32,
    },
    /// A socket path that is not an entry of a state directory's socket
    /// directory of this kind, so no directory check can vouch for it
    /// ([`check_agent_socket`]).
    #[error(
        "{what} socket folder {} is not the {dir} folder inside a Farhelm state folder",
        .path.parent().unwrap_or(Path::new(".")).display()
    )]
    NotInSocketDir {
        what: &'static str,
        path: PathBuf,
        dir: &'static str,
    },
}

impl HostsDirError {
    /// Only a positive finding about the folder warrants asking the user to
    /// fix it. A failed read can clear on the next check (R-48MNQ).
    pub(crate) fn unsafe_folder(&self) -> Option<String> {
        Some(match self {
            Self::Io { .. } => return None,
            Self::NotADirectory { path, .. } => format!(
                "Farhelm needs a private folder at {}. A file or symbolic link is there instead.",
                path.display()
            ),
            Self::WrongOwner {
                path,
                owner,
                expected,
                ..
            } => format!(
                "The folder {} belongs to user ID {owner}. It must belong to user ID {expected}.",
                path.display()
            ),
            Self::WrongMode { path, mode, .. } => format!(
                "The folder {} has permissions {mode:04o}. Set them to 0700 so only its owner has access.",
                path.display()
            ),
            Self::NotInSocketDir { path, dir, .. } => format!(
                "The folder {} isn't Farhelm's {dir} folder.",
                path.parent().unwrap_or(Path::new(".")).display()
            ),
        })
    }
}

/// Create the terminal hosts' socket directory if it is missing, and check
/// it either way, returning its path.
///
/// The state directory itself must exist; it is not created here. A directory
/// this call creates is made 0700 even under a umask that would narrow it
/// (mkdir's mode is only ever masked down, never widened, so it is not briefly
/// wider in between). One that already exists is only checked.
pub fn ensure_hosts_dir(state_dir: &Path) -> Result<PathBuf, HostsDirError> {
    ensure_socket_dir(SocketDir::Hosts, state_dir)
}

/// [`ensure_hosts_dir`] for the agent hosts' socket directory, under the
/// same rules.
pub fn ensure_agents_dir(state_dir: &Path) -> Result<PathBuf, HostsDirError> {
    ensure_socket_dir(SocketDir::Agents, state_dir)
}

/// [`ensure_hosts_dir`] for either socket directory.
pub fn ensure_socket_dir(which: SocketDir, state_dir: &Path) -> Result<PathBuf, HostsDirError> {
    // SAFETY: geteuid has no preconditions and cannot fail.
    ensure_socket_dir_as(which, state_dir, unsafe { libc::geteuid() })
}

/// [`ensure_socket_dir`] with the expected owner injected, so the ownership
/// check can be proved without a privileged `chown`.
fn ensure_socket_dir_as(
    which: SocketDir,
    state_dir: &Path,
    owner: libc::uid_t,
) -> Result<PathBuf, HostsDirError> {
    let path = which.of(state_dir);
    let io_error = |source| HostsDirError::Io {
        what: which.error_noun(),
        path: path.clone(),
        source,
    };
    match fs::DirBuilder::new().mode(0o700).create(&path) {
        Ok(()) => {
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).map_err(io_error)?;
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(io_error(error)),
    }
    // `symlink_metadata`, so a symlink planted at the name is refused as not
    // a directory instead of being followed to wherever it points.
    let meta = fs::symlink_metadata(&path).map_err(io_error)?;
    check_socket_dir(which, path, &meta, owner)
}

/// The socket directory of `state_dir` if it exists, checked the way
/// [`ensure_hosts_dir`] checks it; `None` when there is none. Never creates
/// anything.
///
/// For readers of the directory (discovery, [`super::registry`]): a state
/// directory in which no host was ever started has no socket directory, and
/// that is no hosts rather than an error. One that exists in a shape
/// [`ensure_hosts_dir`] would refuse is refused here too, since a socket in
/// a directory others could reach may not be the supervisor's own host.
pub fn existing_hosts_dir(state_dir: &Path) -> Result<Option<PathBuf>, HostsDirError> {
    existing_socket_dir(SocketDir::Hosts, state_dir)
}

/// [`existing_hosts_dir`] for the agent hosts' socket directory, under the
/// same rules.
pub fn existing_agents_dir(state_dir: &Path) -> Result<Option<PathBuf>, HostsDirError> {
    existing_socket_dir(SocketDir::Agents, state_dir)
}

/// [`existing_hosts_dir`] for either socket directory.
pub fn existing_socket_dir(
    which: SocketDir,
    state_dir: &Path,
) -> Result<Option<PathBuf>, HostsDirError> {
    // SAFETY: geteuid has no preconditions and cannot fail.
    existing_socket_dir_as(which, state_dir, unsafe { libc::geteuid() })
}

/// [`existing_socket_dir`] with the expected owner injected, like
/// [`ensure_socket_dir_as`].
fn existing_socket_dir_as(
    which: SocketDir,
    state_dir: &Path,
    owner: libc::uid_t,
) -> Result<Option<PathBuf>, HostsDirError> {
    let path = which.of(state_dir);
    match fs::symlink_metadata(&path) {
        Ok(meta) => check_socket_dir(which, path, &meta, owner).map(Some),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(HostsDirError::Io {
            what: which.error_noun(),
            path,
            source,
        }),
    }
}

/// Hold the directory agent host socket `socket` lies in to the private
/// shape (R-9Q4QD): `Ok` when the directory passes, or when it does not
/// exist at all. Callers run it right before contacting the socket, or
/// before signalling a recorded first stage that names it (R-9K9QQ).
///
/// `socket` must be `<state dir>/agents/<name>`, the only place an agent
/// host's socket is ever bound; any other path is refused, since no check of
/// a state directory's `agents` vouches for it. Discovery checks `hosts`
/// through [`existing_hosts_dir`], as do Delete and a tab's Close before
/// settling a terminal host by name (R-9K9QQ). An agent host is always
/// looked up by name (a session row's address, a launch record), so each
/// contact checks for itself.
///
/// A missing directory passes because nothing can listen in it: a connection
/// then finds the socket gone, which is the truth. A refusal is not gone
/// (R-9K9QQ): whatever serves the socket may be this user's host.
///
/// The check and the connection that follows are two path lookups, so a
/// directory swapped in between is not caught; R-4RH4T accepts that gap for
/// the whole state directory.
pub fn check_agent_socket(socket: &Path) -> Result<(), HostsDirError> {
    // SAFETY: geteuid has no preconditions and cannot fail.
    check_agent_socket_as(socket, unsafe { libc::geteuid() })
}

/// [`check_agent_socket`] with the expected owner injected, like
/// [`ensure_socket_dir_as`].
fn check_agent_socket_as(socket: &Path, owner: libc::uid_t) -> Result<(), HostsDirError> {
    let which = SocketDir::Agents;
    let dir = socket
        .parent()
        .filter(|dir| dir.file_name() == Some(std::ffi::OsStr::new(which.name())));
    let Some(state_dir) = dir.and_then(Path::parent) else {
        return Err(HostsDirError::NotInSocketDir {
            what: which.error_noun(),
            path: socket.to_path_buf(),
            dir: which.name(),
        });
    };
    existing_socket_dir_as(which, state_dir, owner).map(drop)
}

/// Hold the socket directory at `path`, whose `symlink_metadata` is `meta`,
/// to its required shape: a real directory owned by `owner` with mode
/// exactly 0700. Returns the path when it passes.
fn check_socket_dir(
    which: SocketDir,
    path: PathBuf,
    meta: &fs::Metadata,
    owner: libc::uid_t,
) -> Result<PathBuf, HostsDirError> {
    let what = which.error_noun();
    if !meta.is_dir() {
        return Err(HostsDirError::NotADirectory { what, path });
    }
    if meta.uid() != owner {
        return Err(HostsDirError::WrongOwner {
            what,
            path,
            owner: meta.uid(),
            expected: owner,
        });
    }
    let mode = meta.permissions().mode() & 0o7777;
    if mode != 0o700 {
        return Err(HostsDirError::WrongMode { what, path, mode });
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn euid() -> libc::uid_t {
        // SAFETY: no preconditions.
        unsafe { libc::geteuid() }
    }

    /// A missing socket directory is created private, and an existing private
    /// one is accepted as it is.
    ///
    /// Why: the directory's mode is the only thing between other local users
    /// and every terminal's input. Spec: after the first call `<state>/hosts`
    /// is a directory with mode exactly 0700, and a second call returns the
    /// same path without error.
    #[test]
    fn a_missing_directory_is_created_private_and_an_existing_one_is_kept() {
        let state = tempfile::tempdir().unwrap();
        let path = ensure_hosts_dir(state.path()).expect("created");
        assert_eq!(path, state.path().join("hosts"));
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o7777;
        assert_eq!(mode, 0o700);
        assert_eq!(ensure_hosts_dir(state.path()).expect("accepted"), path);
    }

    /// An existing directory with any mode other than 0700 is refused, not
    /// repaired.
    ///
    /// Why: a looser directory may already have let someone in (a process
    /// that opened it keeps its descriptor across a chmod), so the supervisor
    /// must not start terminals there, and must say why. Spec: modes 0755,
    /// 0750, 0701 and 0300 each give [`HostsDirError::WrongMode`] naming that
    /// mode, and the mode on disk is left as it was.
    #[test]
    fn a_directory_with_other_permissions_is_refused() {
        for mode in [0o755, 0o750, 0o701, 0o300] {
            let state = tempfile::tempdir().unwrap();
            let path = state.path().join(HOSTS_DIR_NAME);
            fs::create_dir(&path).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
            match ensure_hosts_dir(state.path()) {
                Err(HostsDirError::WrongMode { mode: found, .. }) => assert_eq!(found, mode),
                other => panic!("mode {mode:o}: expected a refusal, got {other:?}"),
            }
            let on_disk = fs::symlink_metadata(&path).unwrap().permissions().mode() & 0o7777;
            assert_eq!(on_disk, mode, "the refusal must not change the mode");
            // Restore search permission so the temporary directory can be
            // removed whatever mode the case left.
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }

    /// A file or a symlink at the directory's name is refused, and a symlink
    /// is not followed.
    ///
    /// Why: a symlink to some other private directory would otherwise pass
    /// every check on its target and put this supervisor's sockets wherever
    /// the link points. Spec: a regular file and a symlink to a 0700
    /// directory both give [`HostsDirError::NotADirectory`].
    #[test]
    fn a_file_or_symlink_at_the_name_is_refused() {
        let state = tempfile::tempdir().unwrap();
        fs::write(state.path().join(HOSTS_DIR_NAME), b"").unwrap();
        assert!(matches!(
            ensure_hosts_dir(state.path()),
            Err(HostsDirError::NotADirectory { .. })
        ));

        let state = tempfile::tempdir().unwrap();
        let elsewhere = state.path().join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::set_permissions(&elsewhere, fs::Permissions::from_mode(0o700)).unwrap();
        std::os::unix::fs::symlink(&elsewhere, state.path().join(HOSTS_DIR_NAME)).unwrap();
        assert!(matches!(
            ensure_hosts_dir(state.path()),
            Err(HostsDirError::NotADirectory { .. })
        ));
    }

    /// A directory owned by another user is refused.
    ///
    /// Why: its owner can change its mode at any time, so 0700 on someone
    /// else's directory protects nothing. Spec: judged against an owner other
    /// than the directory's, an otherwise valid directory gives
    /// [`HostsDirError::WrongOwner`]; judged against its real owner, it is
    /// accepted (so the refusal is the owner check's, nothing else's).
    #[test]
    fn a_directory_owned_by_someone_else_is_refused() {
        let state = tempfile::tempdir().unwrap();
        ensure_hosts_dir(state.path()).expect("premise: a valid directory");
        assert!(matches!(
            ensure_socket_dir_as(SocketDir::Hosts, state.path(), euid().wrapping_add(1)),
            Err(HostsDirError::WrongOwner { .. })
        ));
        assert!(ensure_socket_dir_as(SocketDir::Hosts, state.path(), euid()).is_ok());
    }

    /// Reading the socket directory without creating it: a missing one is no
    /// directory, and an existing one is held to the same shape as at
    /// creation.
    ///
    /// Why: discovery runs in state directories where no host was ever
    /// started, which must read as no hosts and stay untouched; and a socket
    /// in a directory others could reach may be a planted one, so a reader
    /// must refuse what a creator would. Spec: with no `hosts` directory the
    /// result is `None` and none is created; a 0700 directory gives its
    /// path; mode 0755, a symlink to a 0700 directory, and (judged against
    /// another owner) a valid directory are refused with `WrongMode`,
    /// `NotADirectory` and `WrongOwner`.
    #[test]
    fn an_existing_directory_is_read_without_creating_one() {
        let state = tempfile::tempdir().unwrap();
        assert!(existing_hosts_dir(state.path()).unwrap().is_none());
        assert!(
            !state.path().join(HOSTS_DIR_NAME).exists(),
            "reading created the directory"
        );
        let path = ensure_hosts_dir(state.path()).unwrap();
        assert_eq!(
            existing_hosts_dir(state.path()).unwrap(),
            Some(path.clone())
        );
        assert!(matches!(
            existing_socket_dir_as(SocketDir::Hosts, state.path(), euid().wrapping_add(1)),
            Err(HostsDirError::WrongOwner { .. })
        ));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(
            existing_hosts_dir(state.path()),
            Err(HostsDirError::WrongMode { mode: 0o755, .. })
        ));

        let state = tempfile::tempdir().unwrap();
        let elsewhere = state.path().join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::set_permissions(&elsewhere, fs::Permissions::from_mode(0o700)).unwrap();
        std::os::unix::fs::symlink(&elsewhere, state.path().join(HOSTS_DIR_NAME)).unwrap();
        assert!(matches!(
            existing_hosts_dir(state.path()),
            Err(HostsDirError::NotADirectory { .. })
        ));
    }

    /// The supervisor's directory name and the one the test-state sweep looks
    /// for are the same.
    ///
    /// Why: the sweep ends the hosts a killed test run leaves behind by
    /// finding directories of this name; if the two drifted apart, test hosts
    /// would leak on every killed run with nothing failing. Spec: the two
    /// constants are equal.
    #[test]
    fn the_test_state_sweep_looks_for_this_directory_name() {
        assert_eq!(HOSTS_DIR_NAME, farhelm_teststate::hosts::HOSTS_DIR_NAME);
        assert_eq!(AGENTS_DIR_NAME, farhelm_teststate::hosts::AGENTS_DIR_NAME);
    }

    /// The agent hosts' directory is created and checked by exactly the
    /// terminal hosts' rules, apart from them, and its refusals say which
    /// directory they are about.
    ///
    /// Why: an agent host trusts whoever reaches its socket as a terminal
    /// host does (writing to its input runs code as this user), so its
    /// directory needs the same private shape; and it must be a directory
    /// of its own, since the registry scans `hosts/` with the terminal
    /// host's protocol only. Spec: `ensure_agents_dir` creates
    /// `<state>/agents` at mode 0700 and leaves `hosts` absent;
    /// `existing_agents_dir` returns it, and is `None` for a state directory
    /// without one; at mode 0755 both refuse with `WrongMode`, whose message
    /// names an agent process directory; a symlink there is `NotADirectory`;
    /// judged against another owner it is `WrongOwner`.
    #[test]
    fn the_agents_directory_is_held_to_the_same_rules() {
        let state = tempfile::tempdir().unwrap();
        assert!(existing_agents_dir(state.path()).unwrap().is_none());
        let path = ensure_agents_dir(state.path()).expect("created");
        assert_eq!(path, state.path().join("agents"));
        assert_eq!(path, agents_dir(state.path()));
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o7777;
        assert_eq!(mode, 0o700);
        assert!(!hosts_dir(state.path()).exists(), "only agents/ was made");
        assert_eq!(
            existing_agents_dir(state.path()).unwrap(),
            Some(path.clone())
        );
        assert!(matches!(
            existing_socket_dir_as(SocketDir::Agents, state.path(), euid().wrapping_add(1)),
            Err(HostsDirError::WrongOwner { .. })
        ));
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        for result in [
            ensure_agents_dir(state.path()),
            existing_agents_dir(state.path()).map(|path| path.unwrap()),
        ] {
            match result {
                Err(error @ HostsDirError::WrongMode { mode: 0o755, .. }) => {
                    assert!(
                        error.to_string().starts_with("agent process directory"),
                        "{error}"
                    );
                }
                other => panic!("expected a refusal, got {other:?}"),
            }
        }

        let state = tempfile::tempdir().unwrap();
        let elsewhere = state.path().join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::set_permissions(&elsewhere, fs::Permissions::from_mode(0o700)).unwrap();
        std::os::unix::fs::symlink(&elsewhere, state.path().join(AGENTS_DIR_NAME)).unwrap();
        assert!(matches!(
            ensure_agents_dir(state.path()),
            Err(HostsDirError::NotADirectory { .. })
        ));
    }

    /// The check every contact with an agent host's socket makes first holds
    /// the socket's directory to the same private shape, and refuses a path
    /// outside any `agents` directory.
    ///
    /// Why: an agent host is reached by name, never through a scan of its
    /// directory, so this check is the only thing between a socket another
    /// local user planted and a supervisor sending it the user's prompts or
    /// trusting its permission questions (R-9K9QQ). It must judge the
    /// directory's shape exactly as R-9Q4QD does. A missing directory must
    /// pass, since it is how a gone host is told from one that may run.
    /// Spec: for `<state>/agents/<name>`, no `agents` directory and a 0700
    /// one pass; mode 0755 is `WrongMode`, a symlink to a 0700 directory is
    /// `NotADirectory`, and a valid directory judged against another owner
    /// is `WrongOwner`; a socket directly in the state directory, or in a
    /// `hosts` directory, is `NotInSocketDir`.
    #[test]
    fn an_agent_sockets_directory_is_checked_before_contact() {
        let state = tempfile::tempdir().unwrap();
        let socket = agents_dir(state.path()).join("name");
        check_agent_socket(&socket).expect("no directory: nothing can listen there");
        let dir = ensure_agents_dir(state.path()).unwrap();
        check_agent_socket(&socket).expect("a private directory passes");
        assert!(matches!(
            check_agent_socket_as(&socket, euid().wrapping_add(1)),
            Err(HostsDirError::WrongOwner { .. })
        ));
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(
            check_agent_socket(&socket),
            Err(HostsDirError::WrongMode { mode: 0o755, .. })
        ));
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();

        let state = tempfile::tempdir().unwrap();
        let elsewhere = state.path().join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::set_permissions(&elsewhere, fs::Permissions::from_mode(0o700)).unwrap();
        std::os::unix::fs::symlink(&elsewhere, agents_dir(state.path())).unwrap();
        assert!(matches!(
            check_agent_socket(&agents_dir(state.path()).join("name")),
            Err(HostsDirError::NotADirectory { .. })
        ));

        for misplaced in [
            state.path().join("name"),
            hosts_dir(state.path()).join("name"),
        ] {
            assert!(
                matches!(
                    check_agent_socket(&misplaced),
                    Err(HostsDirError::NotInSocketDir { .. })
                ),
                "{}",
                misplaced.display()
            );
        }
    }
}
