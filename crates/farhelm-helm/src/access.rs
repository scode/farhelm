//! Routes to a machine, shared by supervisor transport and provisioning.
//!
//! A route describes execution and authentication. Callers still own stdin,
//! cancellation, output capture and their byte protocols. Container routes
//! borrow their place's supervisor master, so releasing a container connection
//! must never close that master's other sessions.

use crate::ssh::startup_banner::StdoutStartMarker;
use crate::ssh::{SharedConnection, SshAccess, SshAccessKind, shell_quote};
use crate::store::{HelmStore, HostId, HostKind, HostRow};
use anyhow::Context as _;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Shared helpers outlive the invoking helm or SSH login. Strip only valid
/// Farhelm variable names, plus the coordinates of any tmux the caller runs
/// in (`TMUX`, `TMUX_PANE`) and the caller's `TMUX_TMPDIR`, before they
/// start.
pub(crate) const CLEAN_PLACE_EXEC: &str = "for name in $(env | sed -n 's/^\\(FARHELM_[A-Za-z0-9_]*\\)=.*/\\1/p'); do unset \"$name\"; done; unset TMUX TMUX_PANE TMUX_TMPDIR; exec \"$@\"";

/// The local supervisor uses its socket. Every other machine runs a child
/// process, including a container whose Podman itself runs locally.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HostAccess {
    Local,
    Remote(RemoteRoute),
}

impl HostAccess {
    /// Build the command of a supervisor connection, and say whether its writer owes a heartbeat.
    ///
    /// Every remote proxy gets the input deadline (R-D7275), and the two go together: a proxy with a deadline and no
    /// heartbeat would end an idle connection. The local supervisor is reached on its socket, with no proxy to time out.
    pub(crate) fn stdio_argv(&self, farhelm: &str, state_dir: Option<&str>) -> (Vec<String>, bool) {
        let mut argv = stdio_argv_without_deadline(farhelm, state_dir);
        let deadline = match self {
            Self::Local => false,
            Self::Remote(_) => true,
        };
        if deadline {
            argv.extend([
                "--stdin-idle-limit-secs".into(),
                STDIN_IDLE_LIMIT_SECS.to_string(),
            ]);
        }
        (argv, deadline)
    }
}

/// The proxy command as every released helper accepts it, without the input deadline.
///
/// NOTE: No connection opened with this may be used. It exists to ask a helper that refused the option for its version
/// (`HostTransport::connect_without_deadline`), because a proxy without the deadline can outlive a helm that vanished.
pub(crate) fn stdio_argv_without_deadline(farhelm: &str, state_dir: Option<&str>) -> Vec<String> {
    let mut argv = vec![farhelm.into(), "internal".into(), "stdio".into()];
    if let Some(state_dir) = state_dir {
        argv.extend(["--state-dir".into(), state_dir.into()]);
    }
    argv
}

/// How long a remote proxy waits for input before it ends, and with it everything its connection holds open: the
/// supervisor's link to this helm, tunnel listeners, and an environment's helper process. The writer's heartbeat comes
/// every 30 seconds, so only a helm that is gone or asleep stays silent this long.
const STDIN_IDLE_LIMIT_SECS: u64 = 120;

/// What Farhelm calls an SSH place in its own sentences: the host's alias, or
/// its address if it has none (R-SD8RV).
///
/// The name rides the route because the messages about a container's place are
/// built where only the route is known. It is no part of where the route
/// leads, so all names are equal and routes leave it out when serialized.
/// Otherwise a new alias would make a finished Podman check look out of date,
/// and it would change the setup plans shown to the user.
#[derive(Debug, Clone)]
pub(crate) struct PlaceName(String);

impl PlaceName {
    pub(crate) fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    /// The name as a message shows it. An accepted alias always fits; only a
    /// very long address is cut.
    pub(crate) fn shown(&self) -> String {
        crate::manager::diagnostic_excerpt(&self.0, 256)
    }
}

impl PartialEq for PlaceName {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for PlaceName {}

/// Only ordinary hosts can hold containers. Keeping this separate from
/// `RemoteRoute` makes recursive container nesting unrepresentable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub(crate) enum BaseRoute {
    Local,
    Ssh {
        destination: String,
        #[serde(skip_serializing_if = "SshAccessKind::is_user_config")]
        access: SshAccessKind,
        /// For messages only; see [`PlaceName`].
        #[serde(skip)]
        name: PlaceName,
    },
}

impl BaseRoute {
    /// Run on an ordinary place using the same argv and SSH lowering as
    /// supervisor access. `connection` is the shared SSH connection the command
    /// goes over. A place borrows its supervisor's existing master; only the
    /// check of an address that is not saved yet uses the setup connection,
    /// because that is the one its sign-in left signed in.
    pub(crate) async fn command(
        &self,
        control_dir: &Path,
        connection: SharedConnection,
        payload: RemoteCommand<'_>,
        marker: Option<&StdoutStartMarker>,
    ) -> anyhow::Result<ProcessCommand> {
        match self {
            Self::Local => {
                let mut argv = payload.argv().into_iter();
                let program = argv.next().context("an empty command has no executable")?;
                Ok(ProcessCommand {
                    program: program.into(),
                    args: argv.collect(),
                    marker: None,
                    scrub_environment: false,
                })
            }
            Self::Ssh {
                destination,
                access,
                name: _,
            } => {
                RemoteRoute::Ssh {
                    destination: destination.clone(),
                    access: *access,
                }
                .command(
                    control_dir,
                    ConnectionPolicy::Shared(connection),
                    payload,
                    marker,
                )
                .await
            }
        }
    }
}

/// The login identity established when a container is created. Podman exec
/// does not perform a login, so its user, home and runtime directory must be
/// supplied together for provisioning and the supervisor proxy alike.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub(crate) struct ContainerUser {
    pub(crate) name: String,
    pub(crate) home: String,
    pub(crate) uid: u32,
}

/// A remote machine reached through SSH or a rootless container execution.
/// The SSH representation retains the provisioning plan's established JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub(crate) enum RemoteRoute {
    Ssh {
        destination: String,
        #[serde(skip_serializing_if = "SshAccessKind::is_user_config")]
        access: SshAccessKind,
    },
    PodmanExec {
        via: BaseRoute,
        /// Current private probe input, never a persisted binding or public
        /// plan field. Empty/default paths are refused before execution.
        #[serde(skip)]
        podman: PathBuf,
        container: String,
        user: ContainerUser,
    },
}

/// Connection purpose affects direct SSH routes. Nested exec selects the
/// place's supervisor master, including provisioning inside the container.
/// Ordinary SSH fallback remains available when a noninteractive login works.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ConnectionPolicy {
    Shared(SharedConnection),
    OneShot,
}

/// Preserve argv boundaries until the shell which actually parses them.
/// Scripts are one argument of `sh -c`, never part of an executable path.
pub(crate) enum RemoteCommand<'a> {
    Argv(&'a [String]),
    Script(&'a str),
}

impl RemoteCommand<'_> {
    /// The argv executed on the destination machine, before route wrapping.
    fn argv(&self) -> Vec<String> {
        match self {
            Self::Argv(argv) => argv.to_vec(),
            Self::Script(script) => vec!["sh".into(), "-c".into(), (*script).into()],
        }
    }

    /// Podman has an explicit inner shell. Exec keeps its lifetime and exit
    /// status attached to the requested process without a second pipe owner.
    fn script(&self) -> String {
        match self {
            Self::Argv(argv) => format!("exec {}", quote_argv(argv)),
            Self::Script(script) => (*script).into(),
        }
    }
}

/// A process description only. No process is spawned while lowering a route.
pub(crate) struct ProcessCommand {
    pub(crate) program: PathBuf,
    pub(crate) args: Vec<String>,
    /// Only the outer SSH login shell emits a marker. Use the lowered command's
    /// marker for capture so a local route always passes stdout straight through.
    pub(crate) marker: Option<StdoutStartMarker>,
    scrub_environment: bool,
}

impl ProcessCommand {
    /// Let each caller retain its own capture, process-group and stdin policy.
    pub(crate) fn command(&self) -> tokio::process::Command {
        let mut command = tokio::process::Command::new(&self.program);
        command.args(&self.args);
        if self.scrub_environment {
            for (name, _) in std::env::vars_os() {
                if name.to_string_lossy().starts_with("FARHELM_")
                    || matches!(name.to_str(), Some("TMUX" | "TMUX_PANE" | "TMUX_TMPDIR"))
                {
                    command.env_remove(name);
                }
            }
        }
        command
    }
}

impl RemoteRoute {
    /// Builder/preparer commands have no host row, but still use the exact
    /// same exec argv as supervisor transport and provisioning. The place
    /// command runner owns its outer SSH/capture policy.
    pub(crate) fn container_argv(&self, payload: RemoteCommand<'_>) -> anyhow::Result<Vec<String>> {
        let Self::PodmanExec {
            podman,
            container,
            user,
            ..
        } = self
        else {
            anyhow::bail!("this route is not a container execution");
        };
        anyhow::ensure!(
            podman.is_absolute(),
            "container execution requires the current absolute Podman executable"
        );
        Ok(vec![
            podman
                .to_str()
                .context("Podman's executable path is not text")?
                .into(),
            "exec".into(),
            "-i".into(),
            "--user".into(),
            user.name.clone(),
            "--workdir".into(),
            user.home.clone(),
            "--env".into(),
            format!("HOME={}", user.home),
            "--env".into(),
            format!("USER={}", user.name),
            "--env".into(),
            format!("LOGNAME={}", user.name),
            "--env".into(),
            format!("XDG_RUNTIME_DIR=/run/user/{}", user.uid),
            "--".into(),
            container.clone(),
            "sh".into(),
            "-c".into(),
            payload.script(),
        ])
    }

    /// The input deadline of a provisioning probe over this route. Supervisor connections don't ask here
    /// ([`HostAccess::stdio_argv`]).
    ///
    /// None for an ordinary SSH host: its helper may be old enough to refuse the option before hello, and a probe has
    /// to reach it anyway to find out what to update (R-6E396).
    pub(crate) fn stdin_idle_limit_secs(&self) -> Option<u64> {
        match self {
            Self::Ssh {
                access: SshAccessKind::UserConfig | SshAccessKind::Tailscale,
                ..
            } => None,
            Self::Ssh {
                access: SshAccessKind::Tensorlake,
                ..
            }
            | Self::PodmanExec { .. } => Some(STDIN_IDLE_LIMIT_SECS),
        }
    }

    /// Only ordinary host setup can quote stdout to the user. An agent can
    /// start environment setup and receive the same failure as the app (R-J2P84).
    pub(crate) fn may_show_setup_stdout(&self) -> bool {
        match self {
            Self::Ssh {
                access: SshAccessKind::UserConfig | SshAccessKind::Tailscale,
                ..
            } => true,
            Self::Ssh {
                access: SshAccessKind::Tensorlake,
                ..
            }
            | Self::PodmanExec { .. } => false,
        }
    }

    /// Human-readable execution destination for plans and bounded diagnostics.
    pub(crate) fn destination(&self) -> &str {
        match self {
            Self::Ssh { destination, .. } => destination,
            Self::PodmanExec { container, .. } => container,
        }
    }

    /// Prepare access before lowering the literal argv. Local Podman receives it directly.
    /// Remote Podman adds the SSH login shell around the same argv, including its place's access policy.
    pub(crate) async fn command(
        &self,
        control_dir: &Path,
        policy: ConnectionPolicy,
        payload: RemoteCommand<'_>,
        marker: Option<&StdoutStartMarker>,
    ) -> anyhow::Result<ProcessCommand> {
        self.command_with_access(control_dir, policy, payload, None, marker)
            .await
    }

    /// A confirmed provisioning run can bind its validated SSH access to
    /// every subsequent command. The caller must supply the access prepared
    /// for this destination. Resolving access again would change the peer
    /// after the confirmation checks have already run.
    pub(crate) async fn command_with_access(
        &self,
        control_dir: &Path,
        policy: ConnectionPolicy,
        payload: RemoteCommand<'_>,
        prepared: Option<&SshAccess>,
        marker: Option<&StdoutStartMarker>,
    ) -> anyhow::Result<ProcessCommand> {
        match self {
            Self::Ssh {
                destination,
                access,
            } => {
                let resolved;
                let access = match prepared {
                    Some(prepared) => {
                        anyhow::ensure!(
                            prepared.kind() == *access,
                            "prepared SSH access has a different policy"
                        );
                        prepared
                    }
                    None => {
                        resolved = SshAccess::prepare(*access, control_dir, destination).await?;
                        &resolved
                    }
                };
                Ok(ProcessCommand {
                    program: "ssh".into(),
                    marker: marker.cloned(),
                    scrub_environment: false,
                    args: ssh_command_args(
                        destination,
                        control_dir,
                        policy,
                        access,
                        &payload.argv(),
                        marker,
                    )?,
                })
            }
            Self::PodmanExec {
                via,
                podman,
                container: _,
                user: _,
            } => {
                anyhow::ensure!(
                    prepared.is_none(),
                    "prepared access requires a direct SSH route"
                );
                anyhow::ensure!(
                    podman.is_absolute(),
                    "container execution requires the current absolute Podman executable"
                );
                let mut argv = self.container_argv(payload)?;
                argv.remove(0);
                match via {
                    BaseRoute::Local => Ok(ProcessCommand {
                        program: podman.clone(),
                        marker: None,
                        args: argv,
                        scrub_environment: true,
                    }),
                    BaseRoute::Ssh {
                        destination,
                        access,
                        name: _,
                    } => {
                        let access = SshAccess::prepare(*access, control_dir, destination).await?;
                        let mut remote = vec![
                            "sh".into(),
                            "-c".into(),
                            CLEAN_PLACE_EXEC.into(),
                            "farhelm-container-exec".into(),
                            podman
                                .to_str()
                                .context("Podman's executable path is not text")?
                                .into(),
                        ];
                        remote.extend(argv);
                        let mut args = ssh_command_args(
                            destination,
                            control_dir,
                            ConnectionPolicy::Shared(SharedConnection::Supervisor),
                            &access,
                            &remote,
                            marker,
                        )?;
                        // A quiet user config must not hide a refused mux
                        // session before a failed noninteractive fallback.
                        args.splice(0..0, ["-o".into(), "LogLevel=ERROR".into()]);
                        Ok(ProcessCommand {
                            program: "ssh".into(),
                            marker: marker.cloned(),
                            args,
                            scrub_environment: true,
                        })
                    }
                }
            }
        }
    }
}

/// The common SSH boundary for transport, provisioning and recipe scripts.
/// Access can already be resolved for a builder whose key was selected before
/// execution. Quoting applies to the remote argv only, after SSH's terminator.
pub(crate) fn ssh_command_args(
    destination: &str,
    control_dir: &Path,
    policy: ConnectionPolicy,
    access: &SshAccess,
    argv: &[String],
    marker: Option<&StdoutStartMarker>,
) -> anyhow::Result<Vec<String>> {
    let mut args = match policy {
        ConnectionPolicy::Shared(connection) => {
            crate::ssh::ssh_base_args(destination, control_dir, connection, access)?
        }
        ConnectionPolicy::OneShot => {
            let options = match access {
                SshAccess::UserConfig => Vec::new(),
                SshAccess::Tailscale(access) => access.options(),
                SshAccess::Tensorlake(access) => {
                    access.oneshot_options().map_err(anyhow::Error::msg)?
                }
            };
            crate::ssh::ssh_oneshot_args(destination, &options)
        }
    };
    let mut command = quote_argv(argv);
    if let Some(marker) = marker {
        command.insert_str(0, &marker.command_prefix());
    }
    args.push(command);
    Ok(args)
}

/// A shell command formed from literal argv, with no active metacharacters.
fn quote_argv(argv: &[String]) -> String {
    argv.iter()
        .map(|arg| shell_quote(arg))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Convert standalone host rows. Container access needs a registry snapshot
/// containing its place too, supplied by the store-backed resolver below.
pub(crate) fn host_access(row: &HostRow) -> anyhow::Result<HostAccess> {
    Ok(match row.kind {
        HostKind::Local => HostAccess::Local,
        HostKind::Ssh | HostKind::Tensorlake => HostAccess::Remote(RemoteRoute::Ssh {
            destination: row
                .destination
                .clone()
                .context("an SSH host has no destination")?,
            access: row
                .ssh_access()
                .context("an SSH host has no access policy")?,
        }),
        HostKind::Podman => anyhow::bail!("a container route requires its current place row"),
    })
}

/// Resolve the resource and its editable place in the same registry snapshot
/// at the start of each attempt. No environment caches an SSH destination.
pub(crate) async fn resolve_host_access(
    store: &HelmStore,
    host: HostId,
    places: &std::sync::Arc<crate::environment::podman_probe::PodmanPlaces>,
) -> anyhow::Result<HostAccess> {
    let rows = store.list_hosts().await?;
    let row = rows
        .iter()
        .find(|row| row.id == host)
        .with_context(|| format!("host {host} is no longer registered"))?;
    match row.kind {
        HostKind::Local | HostKind::Ssh | HostKind::Tensorlake => host_access(row),
        HostKind::Podman => {
            let binding = row
                .podman
                .as_ref()
                .context("a container row has no binding")?;
            let place = rows
                .iter()
                .find(|place| place.id == binding.place_host)
                .context("the container's place host is no longer registered")?;
            let (via, ready) = places
                .runtime(store, place.id, binding.place_identity.as_ref())
                .await?;
            Ok(HostAccess::Remote(RemoteRoute::PodmanExec {
                via,
                podman: ready.podman,
                container: binding
                    .container_id
                    .clone()
                    .context("the container create has no confirmed identity")?,
                user: binding.login_user()?,
            }))
        }
    }
}

/// Only ordinary hosts form a base route. This check prevents a hand-edited
/// binding from turning container routing into recursive environment nesting.
pub(crate) fn base_route(row: &HostRow) -> anyhow::Result<BaseRoute> {
    match row.kind {
        HostKind::Local => Ok(BaseRoute::Local),
        HostKind::Ssh => Ok(BaseRoute::Ssh {
            destination: row
                .destination
                .clone()
                .context("an SSH place has no destination")?,
            access: row
                .ssh_access()
                .context("an SSH place has no access policy")?,
            name: PlaceName::new(row.display_name()),
        }),
        HostKind::Tensorlake | HostKind::Podman => {
            anyhow::bail!("an environment cannot hold containers")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A current endpoint must establish its own executable observation.
    /// No process or user manager is consulted by route-resolution tests.
    struct ProbeCommands;

    #[async_trait::async_trait]
    impl crate::environment::podman_probe::PlaceCommands for ProbeCommands {
        async fn run(&self, _: &BaseRoute, argv: &[String]) -> anyhow::Result<String> {
            use crate::environment::podman_probe::{PLACE_IDENTITY_READ, TEST_PLACE_IDENTITY};

            Ok(match argv[0].as_str() {
                "uname" if argv[1] == "-s" => "Linux".into(),
                "uname" => "x86_64".into(),
                "sh" if argv[2] == PLACE_IDENTITY_READ => TEST_PLACE_IDENTITY.into(),
                "sh" => "/usr/bin/podman".into(),
                "/usr/bin/podman" => r#"{"version":{"Version":"4.9.3"},"host":{"security":{"rootless":true},"cgroupVersion":"v2","cgroupManager":"systemd"}}"#.into(),
                "busctl" => r#"{"type":"as","data":[]}"#.into(),
                "systemd-run" | "systemctl" => String::new(),
                other => panic!("unexpected probe command {other}"),
            })
        }
    }

    /// Container access must resolve the current place row on every attempt.
    /// A raw endpoint edit stands in for a confirmed address change (R-S6JK2)
    /// and catches accidental caching.
    #[farhelm_testtrace::test]
    async fn container_access_joins_the_current_place_destination() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let places = crate::environment::podman_probe::PodmanPlaces::with_commands(
            std::sync::Arc::new(ProbeCommands),
        );
        let place = store
            .add_ssh_host("before.example", None, None)
            .await
            .unwrap();
        let host = store
            .register_session_container(crate::store::NewPodmanHost {
                name: "farhelm-sess-test-route".into(),
                recipe: "dev".into(),
                place_host: place,
                user: "developer".into(),
                home: "/home/developer".into(),
                uid: 1000,
            })
            .await
            .unwrap();
        let container_id = "a".repeat(64);
        store
            .set_podman_container_id(host, &container_id)
            .await
            .unwrap();
        let route = |destination: &str| {
            HostAccess::Remote(RemoteRoute::PodmanExec {
                via: BaseRoute::Ssh {
                    destination: destination.into(),
                    access: SshAccessKind::UserConfig,
                    name: PlaceName::new(destination),
                },
                podman: "/usr/bin/podman".into(),
                container: container_id.clone(),
                user: ContainerUser {
                    name: "developer".into(),
                    home: "/home/developer".into(),
                    uid: 1000,
                },
            })
        };
        assert_eq!(
            resolve_host_access(&store, host, &places).await.unwrap(),
            route("before.example")
        );
        let conn = rusqlite::Connection::open(path).unwrap();
        conn.execute(
            "UPDATE hosts SET destination = 'after.example' WHERE id = ?1",
            [place],
        )
        .unwrap();
        assert_eq!(
            resolve_host_access(&store, host, &places).await.unwrap(),
            route("after.example")
        );
    }

    /// A place's name follows its alias (R-SD8RV) without making its route a
    /// different one.
    ///
    /// Why: finished Podman checks are kept while the route they ran over is
    /// still equal, and setup plans show the serialized route. Specified: a
    /// place without an alias is named by its address; with one, only the
    /// name changes, and the two routes are equal and serialize alike.
    #[farhelm_testtrace::test]
    async fn an_alias_names_the_place_but_does_not_change_its_route() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let place = store
            .add_ssh_host("place.example", None, None)
            .await
            .unwrap();
        let route = async || {
            let rows = store.list_hosts().await.unwrap();
            base_route(rows.iter().find(|row| row.id == place).unwrap()).unwrap()
        };
        let name = |route: &BaseRoute| match route {
            BaseRoute::Ssh { name, .. } => name.shown(),
            BaseRoute::Local => panic!("an SSH place has an SSH route"),
        };
        let before = route().await;
        store.update_alias(place, Some("Place box")).await.unwrap();
        let after = route().await;
        assert_eq!(name(&before), "place.example");
        assert_eq!(name(&after), "Place box");
        assert_eq!(before, after);
        assert_eq!(
            serde_json::to_value(&after).unwrap(),
            serde_json::json!({"kind": "ssh", "destination": "place.example"})
        );
        assert_eq!(
            serde_json::to_value(&before).unwrap(),
            serde_json::to_value(&after).unwrap()
        );
    }

    /// Hostile container, user and home spellings distinguish literal argv
    /// from accidental interpolation at either of the two shell boundaries.
    fn container_route(via: BaseRoute) -> RemoteRoute {
        RemoteRoute::PodmanExec {
            via,
            podman: "/usr/bin/podman".into(),
            container: "container's $name; echo wrong".into(),
            user: ContainerUser {
                name: "user's $name".into(),
                home: "/home/user's $dir".into(),
                uid: 1234,
            },
        }
    }

    /// Only the SSH login shell can emit the marker. Waiting for it on a
    /// local pipe would hide the whole reply. Putting it inside the container
    /// would hide errors from Podman itself.
    #[farhelm_testtrace::test]
    async fn only_ssh_routes_mark_the_outer_command() {
        let marker = StdoutStartMarker::new();
        let dir = Path::new("/state");
        let connection = SharedConnection::Supervisor;
        let policy = ConnectionPolicy::Shared(connection);
        let script = "printf '%s' \"$HOME\"";
        let place = BaseRoute::Ssh {
            destination: "place.example".into(),
            access: SshAccessKind::UserConfig,
            name: PlaceName::new("Place box"),
        };
        for via in [BaseRoute::Local, place] {
            let direct = via
                .command(
                    dir,
                    connection,
                    RemoteCommand::Script(script),
                    Some(&marker),
                )
                .await
                .unwrap();
            let nested = container_route(via.clone())
                .command(dir, policy, RemoteCommand::Script(script), Some(&marker))
                .await
                .unwrap();
            match via {
                BaseRoute::Local => {
                    assert!(direct.marker.is_none());
                    assert_eq!(direct.program, Path::new("sh"));
                    assert_eq!(direct.args, ["-c", script]);
                    assert!(nested.marker.is_none());
                    assert_eq!(nested.args.last().unwrap(), script);
                }
                BaseRoute::Ssh { .. } => {
                    for command in [&direct, &nested] {
                        assert_eq!(
                            command.marker.as_ref().unwrap().expected(),
                            marker.expected()
                        );
                        let [.., terminator, destination, remote] = command.args.as_slice() else {
                            panic!("expected one remote command after the destination");
                        };
                        assert_eq!(terminator, "--");
                        assert_eq!(destination, "place.example");
                        let argv = remote.strip_prefix(&marker.command_prefix()).unwrap();
                        assert!(!argv.contains("farhelm-stdout-start-v1"));
                        assert_eq!(shell_words::split(argv).unwrap().last().unwrap(), script);
                    }
                }
            }
        }
    }

    /// SSH must reconstruct exactly the same Podman argv the local route
    /// executes. The inner script survives its own shell layer unchanged.
    #[farhelm_testtrace::test]
    async fn local_and_nested_exec_preserve_each_argv_layer() {
        let script = "printf '%s\\n' \"$HOME\"; echo 'literal quote'";
        let local = container_route(BaseRoute::Local)
            .command(
                Path::new("/state"),
                ConnectionPolicy::Shared(SharedConnection::Provisioning),
                RemoteCommand::Script(script),
                None,
            )
            .await
            .unwrap();
        assert_eq!(local.program, Path::new("/usr/bin/podman"));
        assert_eq!(
            local.args,
            [
                "exec",
                "-i",
                "--user",
                "user's $name",
                "--workdir",
                "/home/user's $dir",
                "--env",
                "HOME=/home/user's $dir",
                "--env",
                "USER=user's $name",
                "--env",
                "LOGNAME=user's $name",
                "--env",
                "XDG_RUNTIME_DIR=/run/user/1234",
                "--",
                "container's $name; echo wrong",
                "sh",
                "-c",
                script
            ]
        );
        let nested = container_route(BaseRoute::Ssh {
            destination: "place's $host".into(),
            access: SshAccessKind::UserConfig,
            name: PlaceName::new("Place box"),
        })
        .command(
            Path::new("/state"),
            ConnectionPolicy::OneShot,
            RemoteCommand::Script(script),
            None,
        )
        .await
        .unwrap();
        let separator = nested.args.iter().position(|arg| arg == "--").unwrap();
        assert_eq!(nested.args[separator + 1], "place's $host");
        let parsed = shell_words::split(&nested.args[separator + 2..].join(" ")).unwrap();
        assert_eq!(
            &parsed[..4],
            ["sh", "-c", CLEAN_PLACE_EXEC, "farhelm-container-exec"]
        );
        assert_eq!(parsed[4], "/usr/bin/podman");
        assert_eq!(&parsed[5..], local.args);
        assert!(
            nested.args.contains(&"ControlPath=\"/state/%C\"".into()),
            "nested exec always borrows the supervisor master"
        );
        assert!(!nested.args.iter().any(|arg| arg.contains("p%C")));
        assert_eq!(&nested.args[..2], ["-o", "LogLevel=ERROR"]);
        assert!(nested.args.iter().any(|arg| arg == "ControlMaster=auto"));
    }

    /// Every remote supervisor connection has the input deadline and owes the heartbeat, in a container and on an
    /// ordinary SSH host alike.
    ///
    /// Why: killing a Podman client doesn't reliably end the process in the container, and an SSH server can keep a
    /// dead connection long after a network change, so the proxy has to end by itself. An ordinary SSH connection
    /// without the deadline kept a vanished helm's link alive, and agents on that host waited on it.
    ///
    /// Specified: both routes pass the option last and report the heartbeat, a container's command survives the inner
    /// shell's quoting word for word, and the local socket has neither. The form without a deadline has no option.
    #[farhelm_testtrace::test]
    async fn environment_stdio_is_unconditional_and_inner_exec_is_quoted() {
        let route = container_route(BaseRoute::Local);
        let access = HostAccess::Remote(route.clone());
        let (argv, heartbeat) = access.stdio_argv("/program's $bin", Some("/state's $dir"));
        assert!(heartbeat);
        assert_eq!(&argv[argv.len() - 2..], ["--stdin-idle-limit-secs", "120"]);
        let process = route
            .command(
                Path::new("/state"),
                ConnectionPolicy::OneShot,
                RemoteCommand::Argv(&argv),
                None,
            )
            .await
            .unwrap();
        let script = process.args.last().unwrap();
        let words = shell_words::split(script).unwrap();
        assert_eq!(words[0], "exec");
        assert_eq!(&words[1..], argv);
        let ordinary = HostAccess::Remote(RemoteRoute::Ssh {
            destination: "host".into(),
            access: SshAccessKind::UserConfig,
        });
        let (argv, heartbeat) = ordinary.stdio_argv("farhelm", None);
        assert!(heartbeat);
        assert_eq!(
            argv,
            [
                "farhelm",
                "internal",
                "stdio",
                "--stdin-idle-limit-secs",
                "120"
            ]
        );
        let (argv, heartbeat) = HostAccess::Local.stdio_argv("farhelm", None);
        assert!(!heartbeat);
        assert_eq!(argv, ["farhelm", "internal", "stdio"]);
        assert_eq!(
            stdio_argv_without_deadline("farhelm", Some("/state")),
            ["farhelm", "internal", "stdio", "--state-dir", "/state"]
        );
    }
}
