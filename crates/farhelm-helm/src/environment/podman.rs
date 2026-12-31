//! Rootless containers are ordinary supervisor hosts reached through one route.
//!
//! Podman storage belongs to the place account, not this helm. Every mutation
//! therefore uses this helm's labels and canonical identities. An unanswered
//! create retains its row/name; a retry never removes possible session work.

use super::podman_probe::{
    Check, Observation, PlaceStartupFailure, PodmanPlaces, ProbeAudience, ReadyPlace,
    command_failure, failed_absence_check, is_place_unverified, manager_read_failure, shown,
    shown_failure,
};
use super::recipes::{BuiltImage, PreparedImage, Recipe};
use super::*;
use crate::access::{BaseRoute, ContainerUser, RemoteCommand, RemoteRoute};
use crate::environment::build::{PodmanProgress, RecipeBuilds};
use crate::provisioning::{CommandResult, ProvisioningTarget};
use crate::store::{HelmStore, PodmanPlaceIdentity};
use anyhow::Context as _;
use farhelm_proto::recipes::RecipeBase;
use std::collections::{BTreeMap, HashSet};
use std::time::Duration;

mod build;
/// A job's step entry, for tests that drive a place job's progress through
/// the same publication a real build uses.
#[cfg(test)]
pub(crate) use build::enter as enter_build_step;

#[cfg(test)]
// The command model is shared with provisioning's private fixture assembly.
pub(crate) mod failure_tests;

const COMMAND: Duration = Duration::from_secs(30);
const IMAGE_WORK: Duration = Duration::from_secs(1800);

/// Keep the ownership check within the command output bound even when the
/// container has a large environment, mounts list, or unrelated labels.
const CONTAINER_INSPECTION: &str = r#"{
    "Id":{{json .ID}},
    "Name":{{json .Name}},
    "Status":{{json .State.Status}},
    "Created":{{json .Created}},
    "Labels":{
        "farhelm.helm":{{json (index .Config.Labels "farhelm.helm")}},
        "farhelm.role":{{json (index .Config.Labels "farhelm.role")}},
        "farhelm.recipe":{{json (index .Config.Labels "farhelm.recipe")}}
    }
}"#;

const UBUNTU: &str = "docker.io/library/ubuntu@sha256:fe81560990fae86dc4743202b2cb4d3df98d0bcf949173cecef15ce1127ef852";
const PROXY_NAMES: [&str; 10] = [
    "http_proxy",
    "https_proxy",
    "ftp_proxy",
    "all_proxy",
    "no_proxy",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "FTP_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
];
/// The user manager reads this `environment.d` file at every boot, so it is
/// how a session container keeps its creation-time proxies across restarts.
/// Only session creation writes it; an image capture must never contain it.
const PROXY_BOOT_FILE: &str = "90-farhelm-proxy.conf";

/// Only this wrapper enters argv. The script itself may contain proxy
/// credentials, so receive it through stdin into a mode-0600 temporary and
/// remove it before reporting success or capturing an image. A script file
/// also keeps package tools from consuming the remaining script as their stdin.
/// Use `/var/tmp`: a newly started systemd container can clear `/tmp` during
/// boot, after this wrapper writes the script but before the child opens it.
/// The first login probe runs before the image's systemd readiness check.
const PRIVATE_SCRIPT: &str = r#"
umask 077
file=$(mktemp /var/tmp/farhelm-private-script.XXXXXXXXXX) || exit 1
trap 'rm -f -- "$file"' EXIT
trap 'exit 1' HUP INT TERM
cat > "$file" || exit 1
sh "$file" </dev/null
result=$?
rm -f -- "$file" || exit 1
trap - EXIT
exit "$result"
"#;

/// A completed engine refusal is distinct from transport loss or a signal.
/// Absence must still be confirmed separately before discarding ownership.
#[derive(Debug, thiserror::Error)]
#[error("{reason}")]
struct CreateRefused {
    reason: String,
}

/// The artifact cannot be constructed without the provider's source guard.
pub(crate) struct PreparedContainer {
    image: PreparedImage,
    guard: tokio::sync::OwnedMutexGuard<()>,
}

/// Successful cleanup is attested only by this module after confirmed absence.
#[derive(Debug)]
pub(crate) struct ContainerDeleted {
    host: HostId,
}

impl ContainerDeleted {
    /// A never-sent registration owns no resource, even if its name collides.
    pub(crate) fn never_created(host: HostId) -> Self {
        Self { host }
    }
    fn attest(host: HostId) -> Self {
        Self { host }
    }
    pub(crate) fn host(&self) -> HostId {
        self.host
    }
}

/// Shared production seams are selected before the first actor starts.
#[derive(Clone)]
pub(crate) struct Podman(Arc<Inner>);

struct Inner {
    store: HelmStore,
    places: Arc<PodmanPlaces>,
    delivery: Arc<crate::provisioning::credential_delivery::CredentialDelivery>,
    builds: Arc<RecipeBuilds>,
    preparer: Arc<dyn EnvironmentPreparer>,
    tunnels: crate::tensorlake::tunnels::Tunnels,
}

/// Inspect data is interpreted here, never by the shared actor or launcher.
struct ContainerInfo {
    id: String,
    name: String,
    status: String,
    created_at: Option<i64>,
    labels: BTreeMap<String, String>,
}

/// Bind an engine command to the endpoint that owns its effects. Session
/// containers carry the binding's original identity. Recipe commands can
/// use the place claim, which stays fixed while their artifacts reference it.
/// An already-sent legacy binding may have only the current route to use.
#[derive(Clone, Copy)]
struct PlaceTarget<'a> {
    host: HostId,
    identity: Option<&'a PodmanPlaceIdentity>,
}

impl<'a> PlaceTarget<'a> {
    /// A newly admitted helper inherits the identity that backed admission.
    fn claimed(host: HostId, identity: &'a PodmanPlaceIdentity) -> Self {
        Self {
            host,
            identity: Some(identity),
        }
    }
}

impl From<HostId> for PlaceTarget<'_> {
    fn from(host: HostId) -> Self {
        Self {
            host,
            identity: None,
        }
    }
}

impl<'a> From<&'a crate::store::PodmanBinding> for PlaceTarget<'a> {
    fn from(binding: &'a crate::store::PodmanBinding) -> Self {
        Self {
            host: binding.place_host,
            identity: binding.place_identity.as_ref(),
        }
    }
}

/// Whether this host row records the container, at any place (a second SSH
/// route can reach the same Podman storage): by canonical ID once recorded,
/// since a later container may take a name the recorded one gave up, and by
/// the reserved name only while create is unconfirmed.
fn host_records_container(binding: &crate::store::PodmanBinding, id: &str, name: &str) -> bool {
    match binding.container_id.as_deref() {
        Some(recorded) => recorded == id,
        None => binding.name == name,
    }
}

/// A recipe owns its helpers through every route to the same storage. Each
/// record holds the reserved name until Podman confirms the canonical ID.
fn recipe_records_container(state: &recipes::RecipeState, id: &str, name: &str) -> bool {
    state
        .podman
        .values()
        .flat_map(|place| {
            [
                place.builder_container_id.as_deref(),
                place.preparer_container_id.as_deref(),
            ]
        })
        .flatten()
        .any(|recorded| recorded == id || recorded == name)
}

impl Podman {
    /// Observe the current connected lease without retaining its listener or
    /// client. The common host projection exposes this alongside credentials.
    pub(crate) fn tunnel_view(&self, host: HostId) -> Option<farhelm_proto::TunnelView> {
        self.0.tunnels.view(host)
    }

    /// Production passes the already-selected cache, credentials, build
    /// registry and installer. Construction performs no place or image I/O.
    pub(crate) fn new(
        store: HelmStore,
        places: Arc<PodmanPlaces>,
        delivery: Arc<crate::provisioning::credential_delivery::CredentialDelivery>,
        builds: Arc<RecipeBuilds>,
        preparer: Arc<dyn EnvironmentPreparer>,
    ) -> Self {
        Self(Arc::new(Inner {
            store,
            places,
            delivery,
            builds,
            preparer,
            tunnels: Default::default(),
        }))
    }

    /// The durable registry namespace separates helms sharing a unix account.
    async fn tag(&self) -> anyhow::Result<String> {
        Ok(crate::tensorlake::config::helm_tag(
            &self.0.store.registry_namespace().await?,
        ))
    }

    /// Runtime reuse accepts a current endpoint's older successful probe.
    /// Launch admission separately requires recent prerequisites. A target
    /// with an identity also requires the probe to have seen that identity
    /// ([`PodmanPlaces::runtime`](super::podman_probe::PodmanPlaces::runtime)).
    async fn place<'a>(
        &self,
        place: impl Into<PlaceTarget<'a>> + Send,
    ) -> anyhow::Result<(HostRow, BaseRoute, ReadyPlace)> {
        let PlaceTarget { host, identity } = place.into();
        let (route, ready) = self.0.places.runtime(&self.0.store, host, identity).await?;
        let row = self
            .0
            .store
            .list_hosts()
            .await?
            .into_iter()
            .find(|row| row.id == host)
            .context("the container host is no longer registered")?;
        anyhow::ensure!(
            crate::access::base_route(&row)? == route,
            "the container place changed after its Podman observation; retry at the current place"
        );
        Ok((row, route, ready))
    }

    /// Admission and Settings use the same cached availability. Only
    /// Settings gets the check's stderr alongside the failed prerequisite.
    async fn cached_places(
        &self,
        audience: ProbeAudience,
    ) -> anyhow::Result<Vec<EnvironmentPlace>> {
        let rows = self.0.store.list_hosts().await?;
        Ok(rows
            .iter()
            .filter(|row| row.kind.can_host_environments())
            .map(|row| {
                let (reason, duplicate_identity) =
                    match self.0.places.view_for(row, &rows, audience) {
                        Ok(view) if view.usable => (None, None),
                        Ok(view) => (
                            view.reason
                                .or_else(|| Some("this host needs a Podman check".into())),
                            view.duplicate_identity,
                        ),
                        Err(_) => (Some("this host cannot run containers".into()), None),
                    };
                EnvironmentPlace {
                    place: Place::PodmanHost(row.id),
                    reason,
                    duplicate_identity,
                    creation: Default::default(),
                }
            })
            .collect())
    }

    /// Resolve the current route and executable at each operation boundary.
    /// argv is data, including user-selected image references and accounts.
    async fn command<'a>(
        &self,
        place: impl Into<PlaceTarget<'a>> + Send,
        args: Vec<String>,
        bound: Duration,
        check: Option<Check>,
    ) -> anyhow::Result<Observation<CommandResult>> {
        let place = place.into();
        let (_, route, ready) = self.place(place).await?;
        let mut argv = vec![
            ready
                .podman
                .to_str()
                .context("Podman's executable path is not text")?
                .to_owned(),
        ];
        argv.extend(args);
        self.observe(place, &route, &argv, bound, check).await
    }

    /// Only connection checks need a private diagnostic. The commands
    /// used to create and build resources keep their existing failure paths.
    async fn observe(
        &self,
        place: PlaceTarget<'_>,
        route: &BaseRoute,
        argv: &[String],
        bound: Duration,
        check: Option<Check>,
    ) -> anyhow::Result<Observation<CommandResult>> {
        match check {
            Some(check) => {
                self.0
                    .places
                    .observe(route, argv, place.identity, bound, check)
                    .await
            }
            None => Ok(Observation {
                value: self
                    .0
                    .places
                    .command(route, argv, place.identity, bound)
                    .await?,
                evidence: None,
            }),
        }
    }

    /// Only a zero exit is a successful mutation or observation. Existence
    /// commands use their narrower 0/1 interpretation below instead.
    async fn require<'a>(
        &self,
        place: impl Into<PlaceTarget<'a>> + Send,
        args: Vec<String>,
        bound: Duration,
    ) -> anyhow::Result<String> {
        let output = self.command(place, args, bound, None).await?.value;
        Self::required_text(output)
    }

    /// Check the exit before interpreting any of the reply as Podman data.
    fn required_text(output: CommandResult) -> anyhow::Result<String> {
        anyhow::ensure!(
            output.code == Some(0),
            "{}",
            command_failure("container command failed", &output)
        );
        String::from_utf8(output.stdout).context("Podman returned invalid text")
    }

    /// Podman exists=1 is absence; a transport or storage error is unanswered.
    async fn exists(&self, place: PlaceTarget<'_>, kind: &str, id: &str) -> anyhow::Result<bool> {
        let output = self
            .command(
                place,
                vec![kind.into(), "exists".into(), "--".into(), id.into()],
                COMMAND,
                (kind == "container").then_some(Check::Exists),
            )
            .await?;
        output.validate(|output| match (output.code, output.signal) {
            (Some(0), None) => Ok(true),
            (Some(1), None) => Ok(false),
            _ => anyhow::bail!(
                "{}",
                command_failure(
                    &format!("Podman could not check whether the {kind} exists"),
                    &output
                )
            ),
        })
    }

    /// An inspect failure never proves absence. Canonical IDs are validated
    /// before their use as durable cleanup or execution authority.
    async fn inspect(
        &self,
        place: PlaceTarget<'_>,
        id: &str,
    ) -> anyhow::Result<Option<ContainerInfo>> {
        if !self.exists(place, "container", id).await? {
            return Ok(None);
        }
        let result = self
            .command(
                place,
                vec![
                    "container".into(),
                    "inspect".into(),
                    "--format".into(),
                    CONTAINER_INSPECTION.into(),
                    "--".into(),
                    id.into(),
                ],
                COMMAND,
                Some(Check::Inspect),
            )
            .await?;
        result.validate(|output| {
            let text = Self::required_text(output)?;
            let item: serde_json::Value = serde_json::from_str(&text)?;
            let observed = item["Id"]
                .as_str()
                .context("Podman returned no container ID")?
                .to_owned();
            canonical(&observed)?;
            let name = item["Name"]
                .as_str()
                .context("Podman returned no container name")?
                .trim_start_matches('/')
                .to_owned();
            anyhow::ensure!(
                if canonical(id).is_ok() {
                    observed == id
                } else {
                    name == id
                },
                "Podman inspection returned a different container identity; it was left untouched"
            );
            Ok(Some(ContainerInfo {
                id: observed,
                name,
                status: item["Status"]
                    .as_str()
                    .context("Podman returned no container state")?
                    .into(),
                // This time is for display only. An unfamiliar timestamp
                // must not prevent discovery or cleanup.
                created_at: item["Created"]
                    .as_str()
                    .and_then(|raw| chrono::DateTime::parse_from_rfc3339(raw).ok())
                    .map(|time| time.timestamp()),
                labels: serde_json::from_value(item["Labels"].clone()).unwrap_or_default(),
            }))
        })
    }

    /// Reserved names alone cannot authorize touching shared Podman storage.
    async fn owned(&self, info: &ContainerInfo, role: &str) -> anyhow::Result<()> {
        anyhow::ensure!(
            info.labels.get("farhelm.helm") == Some(&self.tag().await?)
                && info.labels.get("farhelm.role").map(String::as_str) == Some(role),
            "the container's ownership labels do not match this helm; it was left untouched"
        );
        Ok(())
    }

    /// Scope placement keeps conmon/network helpers outside the helm or SSH
    /// login cgroup. A nonce avoids colliding with a still-collected old scope.
    async fn scoped(
        &self,
        place: PlaceTarget<'_>,
        name: &str,
        args: Vec<String>,
    ) -> anyhow::Result<String> {
        self.scoped_output(place, name, args, Some(Check::Start))
            .await?
            .validate(|output| {
                anyhow::ensure!(
                    output.code == Some(0),
                    "{}",
                    command_failure("the container could not start", &output)
                );
                Ok(String::from_utf8(output.stdout)?)
            })
    }

    /// Keep the completed outcome available to create before text parsing.
    /// A lost capture or an invalid successful reply must retain its owner.
    async fn scoped_output(
        &self,
        place: PlaceTarget<'_>,
        name: &str,
        args: Vec<String>,
        check: Option<Check>,
    ) -> anyhow::Result<Observation<CommandResult>> {
        let (_, route, ready) = self.place(place).await?;
        let mut argv = vec![
            "systemd-run".into(),
            "--user".into(),
            "--scope".into(),
            "--collect".into(),
            "--quiet".into(),
            "--unit".into(),
            format!("farhelm-env-{name}-{}.scope", uuid::Uuid::new_v4().simple()),
            "--".into(),
            ready
                .podman
                .to_str()
                .context("Podman's executable path is not text")?
                .into(),
        ];
        argv.extend(args);
        self.observe(place, &route, &argv, Duration::from_secs(120), check)
            .await
    }

    /// Builders without host rows still use the ordinary command lowering.
    async fn route<'a>(
        &self,
        place: impl Into<PlaceTarget<'a>> + Send,
        container: &str,
        user: ContainerUser,
    ) -> anyhow::Result<RemoteRoute> {
        let (_, via, ready) = self.place(place).await?;
        Ok(RemoteRoute::PodmanExec {
            via,
            podman: ready.podman,
            container: container.into(),
            user,
        })
    }

    /// Direct exec inherits no login-manager environment. Supply the exact
    /// observed place proxies here as well as in the future boot environment.
    /// They travel only through private stdin, never a nested shell's argv.
    /// A failure shows the script's error output, because that is where a
    /// build step says what went wrong (the base's missing requirement, the
    /// package manager's last lines). A tool can echo the proxy URL, so
    /// mask its credentials before taking the tail.
    async fn script(
        &self,
        place: PlaceTarget<'_>,
        container: &str,
        user: ContainerUser,
        script: &str,
        bound: Duration,
    ) -> anyhow::Result<String> {
        let (_, _, ready) = self.place(place).await?;
        let route = self.route(place, container, user).await?;
        self.script_with_proxy(place, &route, script, bound, &ready.proxy)
            .await
    }

    /// Initial installation supplies its own fresh values. Use the same map
    /// for private exports and stderr masking so a failed import stays private.
    /// A target with an identity runs the script only once the place proves
    /// it is still that machine and account, as every container command does.
    async fn script_with_proxy(
        &self,
        place: PlaceTarget<'_>,
        route: &RemoteRoute,
        script: &str,
        bound: Duration,
        proxy: &BTreeMap<String, String>,
    ) -> anyhow::Result<String> {
        let output = self
            .script_output(place, route, script, bound, proxy)
            .await?;
        Self::script_text(output, proxy)
    }

    /// Keep the status and both streams intact for the login lookup. The
    /// returned streams are private. Pass the result and the same proxy map
    /// to `script_text` for the ordinary masked command diagnostic.
    async fn script_output(
        &self,
        place: PlaceTarget<'_>,
        route: &RemoteRoute,
        script: &str,
        bound: Duration,
        proxy: &BTreeMap<String, String>,
    ) -> anyhow::Result<CommandResult> {
        let script = format!("{}\n{script}", build::proxy_exports(proxy));
        let RemoteRoute::PodmanExec { via, .. } = route else {
            unreachable!()
        };
        self.0
            .places
            .command_with_input(
                via,
                &route.container_argv(RemoteCommand::Script(PRIVATE_SCRIPT))?,
                place.identity,
                script.as_bytes(),
                bound,
                |stderr| mask_proxy_credentials(stderr, proxy),
            )
            .await
            .map_err(|error| {
                // Keep the typed SSH failures intact. In particular,
                // proxy_directory needs to recover the startup advice
                // without ever quoting the manager's environment.
                if error.is::<crate::transport::SessionLimitRefusal>()
                    || error.is::<PlaceStartupFailure>()
                    || is_place_unverified(&error)
                {
                    error
                } else {
                    anyhow::anyhow!(
                        "container setup failed: {}",
                        shown_failure(&mask_proxy_credentials(&format!("{error:#}"), proxy))
                    )
                }
            })
    }

    /// A failed script can echo its private exports on stderr. Mask before
    /// shortening the diagnostic, even if only a password would fit.
    fn script_text(
        output: CommandResult,
        proxy: &BTreeMap<String, String>,
    ) -> anyhow::Result<String> {
        if output.code != Some(0) {
            // A step killed outright (out of memory, say) or one that exits
            // without a word still needs a reason on record: its status.
            let shown = script_failure_output(&output.stderr, proxy);
            let detail = if shown.is_empty() {
                "no error output"
            } else {
                &shown
            };
            anyhow::bail!(
                "container setup failed ({}): {detail}",
                output.failure_status()
            );
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    /// Pause does not prevent whole-resource deletion. Revalidate ownership
    /// and confirm absence before callers discard any durable cleanup record.
    /// The removal also asks Podman to collect unused anonymous volumes.
    async fn remove_container(
        &self,
        place: PlaceTarget<'_>,
        id: &str,
        role: &str,
    ) -> anyhow::Result<()> {
        if let Some(info) = self.inspect(place, id).await? {
            self.owned(&info, role).await?;
            self.require(
                place,
                vec![
                    "rm".into(),
                    "--force".into(),
                    "--volumes".into(),
                    "--".into(),
                    info.id,
                ],
                COMMAND,
            )
            .await?;
        }
        anyhow::ensure!(
            !self.exists(place, "container", id).await?,
            "Podman still has the container; its ownership record was retained"
        );
        Ok(())
    }

    /// All starts use owned scopes and explicit systemd/proxy policy. The
    /// caller must durably record the fresh reserved name before entering.
    /// A typed refusal still needs confirmed absence to settle that owner;
    /// transport loss and successful replies that cannot be parsed stay pending.
    async fn run(
        &self,
        place: PlaceTarget<'_>,
        name: &str,
        role: &str,
        recipe: &str,
        image: &str,
        bootstrap: bool,
    ) -> anyhow::Result<String> {
        let mut args = vec![
            "run".into(),
            "--detach".into(),
            "--name".into(),
            name.into(),
            "--http-proxy=false".into(),
            "--systemd=always".into(),
            "--pull=never".into(),
            "--label".into(),
            format!("farhelm.helm={}", self.tag().await?),
            "--label".into(),
            format!("farhelm.role={role}"),
            "--label".into(),
            format!("farhelm.recipe={recipe}"),
            "--entrypoint".into(),
            if bootstrap {
                "/bin/sh".into()
            } else {
                "/sbin/init".into()
            },
            "--".into(),
            image.into(),
        ];
        if bootstrap {
            args.extend(["-c".into(), "exec sleep infinity".into()]);
        }
        let output = self.scoped_output(place, name, args, None).await?.value;
        if output.code != Some(0) {
            // VERIFY_PLACE_AND_EXEC refuses with 125 (R-R73TB) and
            // accept_verified rejects a missing proof before we get here.
            // SSH loss gives 255. A missing systemd-run would name itself
            // (and it already passed PodmanPlaces::fresh). podman-run(1)
            // uses 125 for its own errors, 126 for an entrypoint it cannot
            // invoke and 127 for one it cannot find. Require stderr to name
            // our entrypoint too. Bootstrap starts /bin/sh instead.
            let diagnosis = if !bootstrap
                && output.code == Some(127)
                && output.signal.is_none()
                && output.stderr.contains("/sbin/init")
            {
                "This image does not contain systemd (/sbin/init was not found). Choose an image that boots systemd. Podman could not start the container"
            } else {
                "the container could not start"
            };
            let reason = command_failure(diagnosis, &output);
            return Err(if definite_refusal(&output) {
                anyhow::anyhow!(CreateRefused { reason })
            } else {
                anyhow::anyhow!(reason)
            });
        }
        let id = String::from_utf8(output.stdout)?.trim().to_owned();
        canonical(&id)?;
        Ok(id)
    }

    /// Capture only a cleanly stopped helper. Committing a running user
    /// manager can preserve half-written state or a nonempty machine identity.
    async fn commit(
        &self,
        recipe: &str,
        place: PlaceTarget<'_>,
        id: &str,
        tag: &str,
        artifact: &str,
    ) -> anyhow::Result<String> {
        // No forced-kill fallback can certify a clean checkpoint. The command
        // has its own outer bound; timeout retains the helper for cleanup.
        self.require(
            place,
            vec![
                "stop".into(),
                "--time".into(),
                "-1".into(),
                "--".into(),
                id.into(),
            ],
            Duration::from_secs(60),
        )
        .await?;
        let info = self
            .inspect(place, id)
            .await?
            .context("the image helper disappeared before commit")?;
        anyhow::ensure!(
            matches!(info.status.as_str(), "exited" | "stopped"),
            "the image helper did not stop cleanly"
        );
        // A lost reply can leave a real image. Record its fresh lookup tag
        // before sending commit, then replace it with immutable identity.
        let pending = tag.to_owned();
        self.edit(recipe, place.host, move |state| {
            state.retired_images.push(pending)
        })
        .await?;
        let output = self
            .command(
                place,
                vec![
                    "commit".into(),
                    "--change".into(),
                    format!("LABEL farhelm.artifact={artifact}"),
                    "--".into(),
                    id.into(),
                    tag.into(),
                ],
                IMAGE_WORK,
                None,
            )
            .await?
            .value;
        if output.code != Some(0) {
            // SSH 255 or a signalled/capture failure leaves the remote outcome
            // unknown. A completed Podman refusal can clear an absent tag.
            let reason = command_failure("image capture failed", &output);
            if definite_refusal(&output)
                && !self
                    .exists(place, "image", tag)
                    .await
                    .map_err(|lookup| failed_absence_check(&reason, lookup))?
            {
                let pending = tag.to_owned();
                self.edit(recipe, place.host, move |state| {
                    state.retired_images.retain(|id| id != &pending)
                })
                .await?;
            }
            anyhow::bail!(reason);
        }
        let image = String::from_utf8(output.stdout)?.trim().to_owned();
        image_id(&image)?;
        let saved = image.clone();
        let pending = tag.to_owned();
        self.edit(recipe, place.host, move |state| {
            state.retired_images.retain(|id| id != &pending);
            state.retired_images.push(saved);
        })
        .await?;
        Ok(image)
    }

    /// The user manager's `environment.d` directory, where the boot proxy file
    /// lives: its own absolute `XDG_CONFIG_HOME`, else `~/.config`, the same
    /// resolution systemd applies. Writing and scrubbing share this so a scrub
    /// before a capture removes exactly the file a session's install would
    /// write, wherever this image's manager keeps its configuration.
    /// This reads the entire environment inside the container. The ordinary
    /// script filter only knows the proxies we supplied, so discard errors
    /// that might quote other manager values (R-Q0BDK).
    async fn proxy_directory(
        &self,
        place: PlaceTarget<'_>,
        id: &str,
        user: &ContainerUser,
    ) -> anyhow::Result<String> {
        // Resolve the place first. A failed probe or a changed destination
        // has its own diagnosis and cannot have read the environment yet.
        let (_, _, ready) = self.place(place).await?;
        let route = self.route(place, id, user.clone()).await?;
        let environment = self
            .script_with_proxy(
                place,
                &route,
                "systemctl --user show-environment",
                COMMAND,
                &ready.proxy,
            )
            .await
            .map_err(manager_read_failure)?;
        let manager = crate::units::ManagerEnvironment::from_show_environment_exact(&environment)
            .map_err(manager_read_failure)?;
        let directory = match manager.get_exact("XDG_CONFIG_HOME") {
            crate::units::ManagerValue::Value(value)
                if std::path::Path::new(&value).is_absolute() =>
            {
                value
            }
            crate::units::ManagerValue::Absent | crate::units::ManagerValue::Value(_) => {
                format!("{}/.config", user.home)
            }
            crate::units::ManagerValue::Unreadable => anyhow::bail!(
                "the container user manager returned an unreadable configuration path"
            ),
        };
        Ok(format!("{directory}/environment.d"))
    }

    /// Install exact manager proxy values for future boots and update the
    /// already-running manager. PID1's environment alone is insufficient.
    /// The credential installer owns private file transfer and replacement;
    /// the running manager imports values from the shell's environment by name.
    ///
    /// Only a session container calls this. A boot file written in an image
    /// helper would be captured into the image, and every container created
    /// from it would boot with the build host's proxies (credentials included)
    /// until its own create replaced them; builders use
    /// [`Self::import_manager_proxies`] and [`Self::scrub_boot_proxies`].
    async fn proxies(
        &self,
        place: PlaceTarget<'_>,
        id: &str,
        user: &ContainerUser,
        values: &BTreeMap<String, String>,
    ) -> anyhow::Result<()> {
        let directory = self.proxy_directory(place, id, user).await?;
        let file = format!("{directory}/{PROXY_BOOT_FILE}");
        let text = proxy_file(values);
        let backend = self
            .0
            .delivery
            .backend()
            .context("this helm has no provisioning transport")?;
        let target = ProvisioningTarget::remote(self.route(place, id, user.clone()).await?);
        self.script(
            place,
            id,
            user.clone(),
            &format!(
                "umask 077\nmkdir -p -- {} || exit 1\n",
                crate::ssh::shell_quote(&directory)
            ),
            COMMAND,
        )
        .await?;
        let path = std::path::Path::new(&file);
        let temporary = path.with_file_name(format!(
            ".{PROXY_BOOT_FILE}.farhelm-tmp-{}",
            uuid::Uuid::new_v4()
        ));
        // This transfer carries the credential-bearing file itself. Keep
        // the installer's private failure policy even though the subsequent
        // restart can report the reason systemctl refused it.
        backend
            .install_bytes(&target, text.as_bytes(), path, &temporary, 0o600)
            .await
            .map_err(|error| {
                anyhow::anyhow!(error.redacted_reason("could not install the proxy settings"))
            })?;
        self.import_manager_proxies(place, id, user, values).await
    }

    /// Replace the running user manager's proxy variables with `values`, in
    /// memory only: nothing is written that a later capture could keep. An
    /// image helper's own units (the preparer's installer) then see the place's
    /// current proxies without them reaching the image.
    async fn import_manager_proxies(
        &self,
        place: PlaceTarget<'_>,
        id: &str,
        user: &ContainerUser,
        values: &BTreeMap<String, String>,
    ) -> anyhow::Result<()> {
        // import-environment reads values from this process's environment. Only
        // names enter systemctl's argv; set-environment NAME=value would expose
        // passwords even when the enclosing script arrived over private stdin.
        let mut script = format!(
            "systemctl --user unset-environment {} || exit 1\n",
            PROXY_NAMES.join(" ")
        );
        if !values.is_empty() {
            script.push_str(&format!(
                "systemctl --user import-environment {} || exit 1\n",
                values
                    .keys()
                    .map(|name| crate::ssh::shell_quote(name))
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
        }
        let route = self.route(place, id, user.clone()).await?;
        self.script_with_proxy(place, &route, &script, COMMAND, values)
            .await?;
        Ok(())
    }

    /// Remove the boot proxy file from an image helper before it is captured,
    /// and refuse the capture when removal fails. Builders no longer write the
    /// file, but a prepared image is built on a software image an earlier
    /// release may have captured with one, so every capture scrubs rather than
    /// trusting its source. It runs as the login account, which owns the file,
    /// from `/`, a directory every login can enter, so the removal does not
    /// depend on the state of the home; the path it removes is absolute. The
    /// directory read keeps the real account, whose home the `~/.config`
    /// fallback needs.
    async fn scrub_boot_proxies(
        &self,
        place: PlaceTarget<'_>,
        id: &str,
        user: &ContainerUser,
    ) -> anyhow::Result<()> {
        let directory = self.proxy_directory(place, id, user).await?;
        let file = format!("{directory}/{PROXY_BOOT_FILE}");
        self.script(
            place,
            id,
            ContainerUser {
                home: "/".into(),
                ..user.clone()
            },
            &format!("rm -f -- {} || exit 1\n", crate::ssh::shell_quote(&file)),
            COMMAND,
        )
        .await?;
        Ok(())
    }

    /// Establish current canonical ownership before withdrawing exec leases.
    async fn change(&self, change: super::lifecycle::Change<'_>) -> anyhow::Result<()> {
        use super::lifecycle::{Confirmation, Transition};
        let (row, resume) = (change.row, change.is_resume());
        let binding = row
            .podman
            .as_ref()
            .context("the host is no longer a container")?;
        let id = binding
            .container_id
            .as_deref()
            .context("the container create has no confirmed identity")?;
        let place = PlaceTarget::from(binding);
        let info = self
            .inspect(place, id)
            .await?
            .context("the container was deleted outside Farhelm")?;
        self.owned(&info, "session").await?;
        let verb = lifecycle_verb(&info.status, resume)?;
        change
            .perform(verb == "start", async {
                if verb.is_empty() {
                    return Ok(Confirmation {
                        transition: Transition::AlreadyAtTarget,
                        resume_failed: None,
                    });
                }
                if verb == "start" {
                    self.scoped(
                        place,
                        &binding.name,
                        vec!["start".into(), "--".into(), id.into()],
                    )
                    .await?;
                } else {
                    self.require(place, vec![verb.into(), "--".into(), id.into()], COMMAND)
                        .await?;
                }
                let status = self
                    .inspect(place, id)
                    .await?
                    .context("the container disappeared during its lifecycle operation")?
                    .status;
                anyhow::ensure!(
                    status == if resume { "running" } else { "paused" },
                    "Podman did not confirm the requested container state"
                );
                Ok(Confirmation {
                    transition: Transition::Changed,
                    resume_failed: None,
                })
            })
            .await
    }

    /// The Containers section may delete a leftover only when no place records
    /// it. Host rows go through ordinary removal and its actor hold. Recorded
    /// recipe helpers go through guarded recipe cleanup.
    ///
    /// The place's stored claim is read before any command can probe it, and
    /// every command is bound to it: a cold probe of a route that now reaches
    /// another machine could otherwise replace an unused claim first, and the
    /// cleanup would then remove whatever that machine has under this ID.
    pub(crate) async fn delete_leftover(&self, place: HostId, id: &str) -> anyhow::Result<()> {
        canonical(id)?;
        let claim = self.0.store.podman_place_identity(place).await?;
        let target = PlaceTarget {
            host: place,
            identity: claim.as_ref(),
        };
        let Some(info) = self.inspect(target, id).await? else {
            return Ok(());
        };
        let role = info
            .labels
            .get("farhelm.role")
            .map(String::as_str)
            .unwrap_or("");
        anyhow::ensure!(
            matches!(role, "session" | "build" | "prepare"),
            "the container is not a Farhelm environment resource"
        );
        self.owned(&info, role).await?;
        let rows = self.0.store.list_hosts().await?;
        let recorded_host = rows
            .iter()
            .filter_map(|row| row.podman.as_ref())
            .any(|binding| host_records_container(binding, &info.id, &info.name));
        let recipes = self.0.store.tensorlake_recipe_states().await?;
        let recorded_recipe = recipes
            .iter()
            .any(|(_, state)| recipe_records_container(state, &info.id, &info.name));
        let live = info
            .labels
            .get("farhelm.recipe")
            .is_some_and(|recipe| self.0.builds.podman_job(recipe, place).is_some());
        anyhow::ensure!(
            !recorded_host && !recorded_recipe && !live,
            "this container belongs to a host or recipe on this helm; delete it there"
        );
        self.remove_container(target, id, role).await
    }

    /// An interrupted launch can leave a container without a session. Offer
    /// cleanup for that row only at its recorded place, since another SSH route
    /// can see the same container, and only after launch work on it ends.
    /// Recorded helpers belong to recipe cleanup.
    ///
    /// Every place is asked at once: the route is bounded as a whole
    /// ([`list_leftovers`]), so a sequential walk would make the bound cover
    /// the sum of every host's commands, and a large healthy fleet would never
    /// answer in time. The first failure fails the whole listing, because a
    /// partial list would claim that the hosts it could not ask have no
    /// leftovers ([`listing`]). The error names the host it came from.
    ///
    /// A host is asked if its latest check found Podman working or something on
    /// record refers to it. Every other host that can hold containers is named
    /// in the reply, whatever its check says: its check may not have finished,
    /// may have failed, or may have found no usable Podman, and none of these
    /// says that it holds no leftover.
    ///
    /// `unanswered` holds the hosts still being asked, so a caller that gives
    /// up on this future can say which ones it was waiting for.
    async fn leftovers(
        &self,
        hosts_adding: impl Future<Output = HashSet<HostId>>,
        unanswered: &Unanswered,
    ) -> anyhow::Result<farhelm_proto::environment::ContainerLeftoversView> {
        let rows = self.0.store.list_hosts().await?;
        let recipes = self.0.store.tensorlake_recipe_states().await?;
        let mut places = std::collections::BTreeSet::new();
        for row in &rows {
            if row.kind.can_host_environments() && self.0.places.runtime_observed(row)? {
                places.insert(row.id);
            }
            if let Some(binding) = &row.podman {
                places.insert(binding.place_host);
            }
        }
        for (_, state) in &recipes {
            places.extend(
                state
                    .podman
                    .iter()
                    .filter_map(|(place, state)| state.needs_cleanup().then_some(*place)),
            );
        }
        // A place without a row still has to be asked, so its command fails
        // the listing instead of the place going missing from it.
        let places: BTreeMap<HostId, String> = places
            .into_iter()
            .map(|place| {
                let name = rows.iter().find(|row| row.id == place).map_or_else(
                    || format!("container host {place}"),
                    |row| row.display_name(),
                );
                (place, name)
            })
            .collect();
        unanswered.asking(places.clone());
        let discovered = futures_util::future::try_join_all(places.into_iter().map(
            |(place, name)| async move {
                let owned = self.list_owned(Place::PodmanHost(place)).await;
                unanswered.answered(place);
                anyhow::Ok((place, owned.context(name)?))
            },
        ))
        .await?;
        // Discovery can see containers created while the places answer.
        // Read ownership and launch state afterward so a new helper or a
        // session still launching does not appear as a deletion candidate.
        let recipes = self.0.store.tensorlake_recipe_states().await?;
        let rows = self.0.store.list_hosts().await?;
        let hosts_adding = hosts_adding.await;
        // From the same later read: a container host added while the others
        // answered was not asked either.
        let not_asked = rows
            .iter()
            .filter(|row| {
                row.kind.can_host_environments()
                    && !discovered.iter().any(|(place, _)| *place == row.id)
            })
            .map(|row| farhelm_proto::environment::NotAskedHost {
                id: row.id,
                name: row.display_name(),
            })
            .collect();
        let mut containers = Vec::new();
        for (place, owned) in discovered {
            'container: for item in owned {
                if recipes
                    .iter()
                    .any(|(_, state)| recipe_records_container(state, &item.id, &item.name))
                {
                    continue;
                }
                let mut host = None;
                for (row, binding) in rows
                    .iter()
                    .filter_map(|row| row.podman.as_ref().map(|binding| (row, binding)))
                    .filter(|(_, binding)| host_records_container(binding, &item.id, &item.name))
                {
                    if binding.place_host != place {
                        continue 'container;
                    }
                    host.get_or_insert(row.id);
                }
                if let Some(host) = host
                    && (hosts_adding.contains(&host)
                        || !self.0.store.cached_sessions(host).await?.is_empty())
                {
                    continue;
                }
                containers.push(farhelm_proto::environment::ContainerLeftoverView {
                    id: item.id,
                    name: item.name,
                    place: item.place,
                    role: item.role,
                    host,
                    recipe: item.recipe,
                    status: item.status,
                    created_at: item.created_at,
                });
            }
        }
        Ok(farhelm_proto::environment::ContainerLeftoversView {
            containers,
            not_asked,
        })
    }
}

/// The container hosts a leftover listing is still waiting for, by display
/// name. The listing is dropped at its reply bound, so what it was waiting
/// for has to live outside it.
#[derive(Default)]
struct Unanswered(std::sync::Mutex<BTreeMap<HostId, String>>);

impl Unanswered {
    fn asking(&self, hosts: BTreeMap<HostId, String>) {
        *self.0.lock().unwrap() = hosts;
    }

    fn answered(&self, host: HostId) {
        self.0.lock().unwrap().remove(&host);
    }

    /// The hosts as one phrase, or `None` if the listing was not waiting for
    /// a host.
    fn names(&self) -> Option<String> {
        let hosts = self.0.lock().unwrap();
        let names: Vec<&str> = hosts.values().map(String::as_str).collect();
        let (last, first) = names.split_last()?;
        Some(if first.is_empty() {
            (*last).to_owned()
        } else {
            format!("{} and {last}", first.join(", "))
        })
    }
}

/// `GET /api/container-orphans`: the containers this helm owns on its
/// container hosts that no session or in-flight Add on this helm holds, for
/// Settings → Containers, and the container hosts it did not ask, by ID and
/// name.
///
/// The provider-owned Containers adapter uses the same concrete service
/// installed in the manager registry. Injected assemblies without it answer
/// Unavailable rather than constructing another cache or provider instance.
///
/// Answers within the host reply bound (`crate::sessions::HOST_REPLY_BOUND`),
/// since each Podman command may wait up to [`COMMAND`] (after up to 30
/// seconds for the host's Podman check), so one host that does not answer
/// would otherwise keep the request past the GUI's watchdog, which resets the
/// window ([`listing`] has the shape). The listing asks the container hosts
/// concurrently ([`Podman::leftovers`]), so the bound limits the slowest host
/// rather than the sum of all of them, and a large fleet of healthy hosts
/// still answers. Decided by the migration's orchestrator on 2026-11-15,
/// under its rule that every host-waiting route the GUI sends is bounded.
pub(crate) async fn list_leftovers(
    axum::extract::State(state): axum::extract::State<Arc<crate::AppState>>,
) -> axum::response::Response {
    listing(
        state.podman.as_deref().cloned(),
        state.provisioning.hosts_adding(),
    )
    .await
}

/// The body of [`list_leftovers`], so tests can supply a Podman service whose
/// commands stall. The launch-state future is polled after discovery.
///
/// A listing that reaches the bound is dropped and answers 504 naming the
/// hosts it was still waiting for: a read leaves nothing to finish, and a
/// partial list would claim that those hosts have no leftovers. Hosts that were
/// never asked are another matter: a successful reply names them. Every other
/// failure keeps its 502 with the failing host's name and the provider's
/// reason, so a failed discovery stays an error rather than an empty list.
async fn listing(
    podman: Option<Podman>,
    hosts_adding: impl Future<Output = HashSet<HostId>>,
) -> axum::response::Response {
    use axum::response::IntoResponse as _;
    let Some(podman) = podman else {
        return (
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "this helm has no Podman service",
        )
            .into_response();
    };
    let unanswered = Unanswered::default();
    let read = async {
        Ok(match podman.leftovers(hosts_adding, &unanswered).await {
            Ok(listed) => axum::Json(listed).into_response(),
            Err(error) => (
                axum::http::StatusCode::BAD_GATEWAY,
                format!("could not list this helm's container leftovers: {error:#}"),
            )
                .into_response(),
        })
    };
    match crate::sessions::within_host_read_bound(read).await {
        Ok(response) => response,
        // The read turns its own failures into a reply, so an error here is
        // always the bound.
        Err(timed_out) => match unanswered.names() {
            Some(hosts) => (
                axum::http::StatusCode::GATEWAY_TIMEOUT,
                format!(
                    "{hosts} did not answer within {} seconds",
                    crate::sessions::HOST_REPLY_BOUND.as_secs()
                ),
            )
                .into_response(),
            None => crate::http_error(timed_out),
        },
    }
}

/// Only place and canonical identity cross the public deletion boundary.
/// Ownership is revalidated by the provider immediately before removal.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DeleteLeftover {
    place: Place,
    id: String,
}

/// `DELETE /api/container-orphans`: remove one unregistered leftover after
/// the user confirmed it.
///
/// Row-backed entries must use ordinary host removal and its connection hold.
/// The cleanup runs on a task of its own, so a dropped HTTP request or a reply
/// given at the bound leaves the attempt owned until its absence check
/// completes; it never becomes an automatic cleanup queue.
///
/// Answers within the host reply bound (`crate::sessions::HOST_REPLY_BOUND`):
/// an inspection, the ownership check, `podman rm` and the absence check each
/// wait up to [`COMMAND`] on the container host. Past the bound the reply says
/// the cleanup carries on, and the next read of the list shows whether the
/// container is gone; a late failure reaches only the log. Bounded by the
/// migration's orchestrator's decision of 2026-11-15, as [`list_leftovers`]
/// is.
pub(crate) async fn delete_leftover(
    axum::extract::State(state): axum::extract::State<Arc<crate::AppState>>,
    axum::Json(request): axum::Json<DeleteLeftover>,
) -> axum::response::Response {
    deleting(
        state.podman.as_deref().cloned(),
        Arc::clone(state.manager.events()),
        request,
    )
    .await
}

/// The body of [`delete_leftover`], taking the Podman service and the feed it
/// bumps once the container is confirmed gone, so tests can stall the
/// removal and watch it finish after the reply.
async fn deleting(
    podman: Option<Podman>,
    events: Arc<FleetEvents>,
    request: DeleteLeftover,
) -> axum::response::Response {
    use axum::response::IntoResponse as _;
    let Some(podman) = podman else {
        return (
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "this helm has no Podman service",
        )
            .into_response();
    };
    let Place::PodmanHost(place) = request.place else {
        return (
            axum::http::StatusCode::BAD_REQUEST,
            "the selected place is not a container host",
        )
            .into_response();
    };
    if let Err(error) = canonical(&request.id) {
        return (axum::http::StatusCode::BAD_REQUEST, error.to_string()).into_response();
    }
    crate::sessions::within_host_reply_bound_saying(
        async move {
            match podman.delete_leftover(place, &request.id).await {
                Ok(()) => {
                    events.bump();
                    axum::Json(serde_json::json!({})).into_response()
                }
                Err(error) => (
                    axum::http::StatusCode::BAD_GATEWAY,
                    format!("container cleanup did not finish: {error:#}"),
                )
                    .into_response(),
            }
        },
        format!(
            "the container host did not answer within {} seconds; the cleanup carries on, and \
             Containers not on this helm shows whether the container is gone when it is read \
             again",
            crate::sessions::HOST_REPLY_BOUND.as_secs()
        ),
    )
    .await
}

/// A launch reports the admitted job's progress and receives its outcome.
/// The caller drops its source guard first, so the job can publish or clean up.
async fn wait_for_preparation(
    mut job: tokio::sync::watch::Receiver<PodmanProgress>,
    progress: &dyn PreparationProgress,
) -> anyhow::Result<()> {
    loop {
        let view = job.borrow_and_update().clone();
        if !view.line.is_empty() {
            progress.step(view.line).await;
        }
        if let Some(result) = view.result {
            return result.map(|_| ()).map_err(anyhow::Error::msg);
        }
        job.changed()
            .await
            .context("container preparation ended without a result; retry the launch")?;
    }
}

#[async_trait::async_trait]
impl EnvironmentProvider for Podman {
    async fn rebuild_recipe(
        &self,
        name: &str,
        place: Place,
        events: Arc<FleetEvents>,
    ) -> anyhow::Result<()> {
        let Place::PodmanHost(place) = place else {
            anyhow::bail!("the place belongs to another provider")
        };
        // Noted before the recipe is read, so an import that replaces the
        // recipe during the read refuses this Rebuild.
        let imports_seen = self.0.builds.import_generation();
        let recipe = self
            .0
            .store
            .tensorlake_recipe_spec(name)
            .await?
            .context("the recipe no longer exists")?;
        anyhow::ensure!(
            recipe.base.supports(ProviderKind::Podman),
            "this recipe's base cannot run in a container"
        );
        let owner = self.clone();
        let recipe_name = name.to_owned();
        self.0.builds.start_podman(
            name,
            place,
            true,
            imports_seen,
            Arc::clone(&events),
            move |progress, cancel| async move {
                owner
                    .prepare_images(&recipe_name, &recipe, place, progress, events, cancel, true)
                    .await
            },
        )?;
        Ok(())
    }

    async fn clean_recipe(
        &self,
        name: &str,
        deletion: &crate::environment::build::DeleteGuard,
    ) -> anyhow::Result<()> {
        self.clean_images(name, deletion).await
    }
    async fn places(&self) -> anyhow::Result<Vec<EnvironmentPlace>> {
        self.cached_places(ProbeAudience::Admission).await
    }
    async fn places_for_gui(&self) -> anyhow::Result<Vec<EnvironmentPlace>> {
        self.cached_places(ProbeAudience::Desktop).await
    }

    /// Prefer the live job to a recorded pair. The source guard protects a
    /// chosen image until the new container reaches Running. Joiners release
    /// it so a Rebuild can publish its replacement or clean up after a failure.
    /// Subscribe before waiting for the guard, since retirement can hold it
    /// until just before a failed Rebuild leaves the registry.
    async fn ensure_prepared(
        &self,
        name: &str,
        recipe: &Recipe,
        place: Place,
        events: Arc<FleetEvents>,
        progress: &dyn PreparationProgress,
    ) -> anyhow::Result<PreparedArtifact> {
        let Place::PodmanHost(place) = place else {
            anyhow::bail!("the place belongs to another provider")
        };
        // The launch read `recipe` before this call, and checked for an import
        // when it registered its environment (R-DRTZS), which blocks any later
        // one (R-CC2S1). This count refuses the work if an import commits
        // during the waits below all the same, rather than rely on every
        // caller having such a row.
        let imports_seen = self.0.builds.import_generation();
        anyhow::ensure!(
            recipe.base.supports(ProviderKind::Podman),
            "this recipe's base cannot run in a container"
        );
        if let Some(job) = self.0.builds.podman_job(name, place) {
            progress.needed().await;
            wait_for_preparation(job, progress).await?;
        }
        self.0.places.fresh(&self.0.store, place).await?;
        loop {
            let mut job = self.0.builds.podman_job(name, place);
            if job.is_none() {
                let guard = self.0.builds.lock_podman_use(name, place).await?;
                let active = self.0.builds.podman_job(name, place);
                let image = if active.is_none() {
                    self.fresh_image(name, place).await
                } else {
                    Ok(None)
                };
                // Rebuild can be admitted while Podman checks existence.
                job = active.or_else(|| self.0.builds.podman_job(name, place));
                if job.is_none()
                    && let Some(image) = image?
                {
                    return Ok(PreparedArtifact::Podman(PreparedContainer { image, guard }));
                }
            }
            progress.needed().await;
            let job = if let Some(job) = job {
                job
            } else {
                let owner = self.clone();
                let name_owned = name.to_owned();
                let recipe = recipe.clone();
                let events = events.clone();
                self.0.builds.start_podman(
                    name,
                    place,
                    false,
                    imports_seen,
                    Arc::clone(&events),
                    move |view, cancel| async move {
                        owner
                            .prepare_images(
                                &name_owned,
                                &recipe,
                                place,
                                view,
                                events,
                                cancel,
                                false,
                            )
                            .await
                    },
                )?
            };
            wait_for_preparation(job, progress).await?;
        }
    }

    async fn create(
        &self,
        binding: &EnvironmentBinding,
        prepared: Option<PreparedArtifact>,
        progress: &dyn PreparationProgress,
    ) -> anyhow::Result<CreatedEnvironment> {
        let ProviderHandle::Podman(expected) = &binding.handle else {
            anyhow::bail!("the registry binding belongs to another provider")
        };
        let row = self
            .0
            .store
            .list_hosts()
            .await?
            .into_iter()
            .find(|row| row.id == binding.host)
            .context("the container row disappeared before creation")?;
        let current = row
            .podman
            .as_ref()
            .context("the row is no longer a container")?;
        anyhow::ensure!(
            current.name == expected.name && current.place_host == expected.place_host,
            "the container binding changed before creation"
        );
        let selected = match prepared {
            Some(PreparedArtifact::Podman(image)) => Some(image),
            Some(PreparedArtifact::Tensorlake(_)) => {
                anyhow::bail!("the prepared artifact belongs to another provider")
            }
            None => None,
        };
        let target = current.container_id.as_deref().unwrap_or(&current.name);
        // A pending create predating place identity deliberately retains its
        // old behavior. Every first send needs a current place claim.
        let observed;
        let mut place = PlaceTarget::from(current);
        if place.identity.is_none()
            && current.pending_create_at.is_none()
            && current.container_id.is_none()
        {
            (_, observed) = self.0.places.fresh(&self.0.store, place.host).await?;
            place.identity = Some(
                observed
                    .identity
                    .as_ref()
                    .map_err(|reason| anyhow::Error::msg(reason.clone()))?,
            );
        }
        let mut created = false;
        // Podman keeps a container it created but could not start. Its reason
        // is only in the run's reply, and this launch's cleanup removes the
        // container, so the reason has to reach the failure below.
        let mut run_error = None;
        let info = if let Some(info) = self.inspect(place, target).await? {
            anyhow::ensure!(
                current.container_id.is_some() || current.pending_create_at.is_some(),
                "the reserved container name is already in use; the existing container was left untouched"
            );
            self.owned(&info, "session").await?;
            anyhow::ensure!(
                current
                    .container_id
                    .as_deref()
                    .is_none_or(|id| id == info.id)
                    && (current.container_id.is_some() || info.name == current.name),
                "the recorded container identity changed; it was left untouched"
            );
            info
        } else {
            anyhow::ensure!(
                current.container_id.is_none(),
                "the recorded container was deleted outside Farhelm; Delete its entry and launch again"
            );
            anyhow::ensure!(
                current.pending_create_at.is_none_or(
                    |sent| now() >= sent + crate::environment::build::CREATE_SETTLE_SECS
                ),
                "an unanswered container create may still be running; its row is retained for a later explicit retry"
            );
            let selected = selected
                .as_ref()
                .context("the container disappeared before setup; launch again")?;
            if current.login.is_some() {
                anyhow::ensure!(
                    current.login_user()? == selected.image.login,
                    "the prepared image's login account differs from the registered container"
                );
            }
            let sent = now();
            anyhow::ensure!(
                self.0
                    .store
                    .set_podman_prepared_create(
                        crate::store::PodmanInstallGuard::of(&row)?,
                        sent,
                        &selected.image.facts,
                        &selected.image.login,
                        place.identity
                    )
                    .await?,
                "the container binding changed before create"
            );
            progress.binding_changed();
            let result = self
                .run(
                    place,
                    &current.name,
                    "session",
                    &current.recipe,
                    &selected.image.id,
                    false,
                )
                .await;
            // The launch reports the error chain. Add only the run's public
            // message and keep the failed inspection as the source, since
            // the run's refusal alone cannot establish absence.
            let info =
                self.inspect(place, &current.name)
                    .await
                    .map_err(|lookup| match &result {
                        Ok(_) => lookup,
                        Err(error) => lookup.context(shown_failure(&error.to_string())),
                    })?;
            let info = match (result, info) {
                (Ok(id), Some(info)) => {
                    anyhow::ensure!(info.id == id, "the created container identity changed");
                    created = true;
                    info
                }
                (Err(error), Some(info)) => {
                    run_error = Some(shown_failure(&error.to_string()));
                    info
                }
                (Err(error), None) => {
                    if error.downcast_ref::<CreateRefused>().is_some() {
                        anyhow::ensure!(
                            self.0
                                .store
                                .clear_refused_podman_create(
                                    crate::store::PodmanInstallGuard::of(&row)?,
                                    sent,
                                )
                                .await?,
                            "the refused container create's ownership changed before it could be settled"
                        );
                        progress.binding_changed();
                    }
                    return Err(error);
                }
                (Ok(_), None) => anyhow::bail!(
                    "the created container disappeared before its identity could be recorded"
                ),
            };
            self.owned(&info, "session").await?;
            anyhow::ensure!(
                info.name == current.name,
                "the pending create resolved to another container; it was left untouched"
            );
            info
        };
        anyhow::ensure!(
            self.0
                .store
                .set_podman_container_id(binding.host, &info.id)
                .await?,
            "the canonical container identity could not be recorded"
        );
        match run_error {
            Some(reason) if info.status != "running" => {
                anyhow::bail!("the container is {}, not running: {reason}", info.status)
            }
            // Only the reply was lost. The container it describes is up.
            Some(reason) => {
                tracing::warn!(host = binding.host, %reason, "the container started although its run failed");
            }
            // A successful run can exit before inspection. Launch cleanup
            // removes this new container, so only an earlier one can be resumed.
            None if created && info.status != "running" => {
                anyhow::bail!("The container is {}, not running.", info.status)
            }
            None => anyhow::ensure!(
                info.status == "running",
                "the container is {}; use Resume if it was stopped or paused",
                info.status
            ),
        }
        // First Running ends exclusion even though proxy installation follows.
        // Explicitly consume the guard so its lifetime is visible at this boundary.
        if let Some(selected) = selected {
            drop(selected.guard);
        }
        let observed = self
            .0
            .store
            .list_hosts()
            .await?
            .into_iter()
            .find(|row| row.id == binding.host)
            .context("the container binding disappeared after creation")?;
        match (&observed.remote_farhelm, &observed.remote_state_dir) {
            (None, None) => {
                // A canonical ID, including one recovered after a lost run
                // reply, does not admit a supervisor. Its prepared image may
                // have booted that process with older proxies. Install this
                // launch's values and restart it before admission can attach
                // or create user work. Do not clear its identity or state.
                let login = observed
                    .podman
                    .as_ref()
                    .context("the host is no longer a container")?
                    .login_user()?;
                self.script(
                    place,
                    &info.id,
                    login.clone(),
                    crate::tensorlake::build_script::user_manager_ready(),
                    Duration::from_secs(45),
                )
                .await?;
                let proxy = self
                    .0
                    .places
                    .creation_proxy(&self.0.store, place.host, place.identity)
                    .await?;
                self.proxies(place, &info.id, &login, &proxy).await?;
                let backend = self
                    .0
                    .delivery
                    .backend()
                    .context("this helm has no provisioning transport")?;
                let target = ProvisioningTarget::remote(
                    self.route(current.place_host, &info.id, login).await?,
                );
                backend
                    .restart(&target, crate::units::SUPERVISOR_UNIT_NAME)
                    .await
                    .map_err(|error| {
                        anyhow::anyhow!(
                            "could not restart the Farhelm supervisor with the container's proxy settings — {}",
                            error
                                .map_stderr(|stderr| mask_proxy_credentials(stderr, &proxy))
                                .rendered()
                        )
                    })?;
            }
            (Some(_), Some(_)) => {
                // An admitted environment may already contain user work.
                // Its creation-time proxy snapshot must survive later probes,
                // retries and reboots; even an import without restart changes it.
            }
            _ => anyhow::bail!(
                "the container has incomplete admitted installation coordinates; setup was refused"
            ),
        }
        Ok(CreatedEnvironment { created })
    }

    async fn status(
        &self,
        binding: &EnvironmentBinding,
    ) -> Result<EnvironmentStatus, StatusUnanswered> {
        let answer = async {
            let ProviderHandle::Podman(binding) = &binding.handle else {
                anyhow::bail!("the registry binding belongs to another provider")
            };
            let id = binding
                .container_id
                .as_deref()
                .context("the container create has no confirmed identity")?;
            let Some(info) = self.inspect(binding.into(), id).await? else {
                // A later status check can supersede this diagnostic
                // before the next dial finishes (R-08DR0).
                let gone = "Podman reported that this container no longer exists (deleted outside Farhelm)";
                return Ok(EnvironmentStatus::Missing(StatusReason {
                    host: format!("{gone}. Delete this host only if Hosts still says the container no longer exists."),
                    launch: Some(gone.into()),
                }));
            };
            self.owned(&info, "session").await?;
            Ok(match info.status.as_str() {
                "running" => EnvironmentStatus::Running,
                "paused" => EnvironmentStatus::Suspended {
                    resume_failed: None,
                },
                "exited" | "stopped" | "created" => EnvironmentStatus::Stopped,
                "removing" | "stopping" | "configured" => EnvironmentStatus::Changing(
                    StatusReason::retrying("the container is changing state".into()),
                ),
                other => EnvironmentStatus::Unknown(format!(
                    "Podman reported unknown container state {}",
                    crate::manager::diagnostic_excerpt(other, 128)
                ).into()),
            })
        }
        .await;
        answer.map_err(|error: anyhow::Error| {
            let command = error
                .downcast_ref::<crate::diagnostic::CommandFailure>()
                .cloned()
                .map(Box::new);
            StatusUnanswered(
                format!("Farhelm could not ask the container host whether the container is running: {error}").into(),
                command,
                super::AskAgain::Later,
            )
        })
    }

    async fn change_lifecycle(&self, change: super::lifecycle::Change<'_>) -> anyhow::Result<()> {
        self.change(change).await
    }

    async fn destroy(&self, binding: &EnvironmentBinding) -> anyhow::Result<Destroyed> {
        let ProviderHandle::Podman(current) = &binding.handle else {
            anyhow::bail!("the registry binding belongs to another provider")
        };
        if current.container_id.is_none() && current.pending_create_at.is_none() {
            return Ok(Destroyed::Podman(ContainerDeleted::never_created(
                binding.host,
            )));
        }
        let place = PlaceTarget::from(current);
        let id = if let Some(id) = &current.container_id {
            id.clone()
        } else {
            match self.inspect(place, &current.name).await? {
                Some(info) => {
                    self.owned(&info, "session").await?;
                    anyhow::ensure!(
                        info.name == current.name,
                        "the pending create resolved to another container"
                    );
                    anyhow::ensure!(
                        self.0
                            .store
                            .set_podman_container_id(binding.host, &info.id)
                            .await?,
                        "the recovered container ID could not be saved; nothing was removed"
                    );
                    info.id
                }
                None => {
                    anyhow::ensure!(
                        current
                            .pending_create_at
                            .is_some_and(|sent| now()
                                >= sent + crate::environment::build::CREATE_SETTLE_SECS),
                        "The container may still be starting, so its entry stays in the list for now. Wait until 15 minutes after Farhelm asked to create it, then try Delete container in Hosts."
                    );
                    return Ok(Destroyed::Podman(ContainerDeleted::attest(binding.host)));
                }
            }
        };
        self.remove_container(place, &id, "session").await?;
        Ok(Destroyed::Podman(ContainerDeleted::attest(binding.host)))
    }

    /// Bound to the place's stored claim, read first, for the same reason as
    /// [`Podman::delete_leftover`]: discovery must not let a probe of a moved
    /// route replace the claim its results will be cleaned up under.
    async fn list_owned(&self, place: Place) -> anyhow::Result<Vec<OwnedEnvironment>> {
        let Place::PodmanHost(host) = place else {
            anyhow::bail!("the place belongs to another provider")
        };
        let claim = self.0.store.podman_place_identity(host).await?;
        let target = PlaceTarget {
            host,
            identity: claim.as_ref(),
        };
        let text = self
            .require(
                target,
                vec![
                    "ps".into(),
                    "--all".into(),
                    "--no-trunc".into(),
                    "--filter".into(),
                    format!("label=farhelm.helm={}", self.tag().await?),
                    "--format".into(),
                    "{{.ID}}".into(),
                ],
                COMMAND,
            )
            .await?;
        let mut owned = Vec::new();
        // The listing supplies candidates only. Inspect each full ID before
        // accepting ownership, and propagate a malformed listing as an error.
        for id in text.lines() {
            canonical(id)?;
            if let Some(info) = self.inspect(target, id).await? {
                let role = info
                    .labels
                    .get("farhelm.role")
                    .map(String::as_str)
                    .unwrap_or("");
                if matches!(role, "session" | "build" | "prepare") {
                    self.owned(&info, role).await?;
                    owned.push(OwnedEnvironment {
                        id: info.id,
                        name: info.name,
                        place,
                        role: role.into(),
                        recipe: info
                            .labels
                            .get("farhelm.recipe")
                            .filter(|name| !name.is_empty())
                            .cloned(),
                        status: Some(info.status),
                        created_at: info.created_at,
                    });
                }
            }
        }
        Ok(owned)
    }

    async fn connected(
        &self,
        row: &HostRow,
        client: Arc<SupervisorClient>,
        events: Arc<FleetEvents>,
    ) -> ConnectedResources {
        let Some(binding) = &row.podman else {
            return ConnectedResources::default();
        };
        let lease = self.0.delivery.enter(row);
        self.0.delivery.connect(row, &events).await;
        ConnectedResources {
            _credentials: Some(lease),
            _tunnels: self
                .0
                .tunnels
                .start(&self.0.store, row.id, &binding.recipe, client, events)
                .await,
        }
    }
}

fn now() -> i64 {
    crate::environment::recipes::now_secs()
}

/// Only a completed nonzero engine exit can settle absent create/commit work.
/// SSH 255, signals and failed capture leave the remote outcome unknown.
fn definite_refusal(output: &CommandResult) -> bool {
    output.signal.is_none() && output.code.is_some_and(|code| code != 0 && code != 255)
}

/// Resume continues paused processes, but starts a stopped filesystem. The
/// distinction controls both the actual command and the changing-state wording;
/// a no-op never withdraws an already usable connection.
fn lifecycle_verb(status: &str, resume: bool) -> anyhow::Result<&'static str> {
    if resume {
        match status {
            "paused" => Ok("unpause"),
            "exited" | "stopped" | "created" => Ok("start"),
            "running" => Ok(""),
            _ => anyhow::bail!("the container is changing state; try again"),
        }
    } else {
        match status {
            "paused" => Ok(""),
            "running" => Ok("pause"),
            _ => anyhow::bail!("the container is not running; use Resume to start it"),
        }
    }
}

/// Container IDs are immutable authority; short-name aliases are not.
fn canonical(id: &str) -> anyhow::Result<()> {
    anyhow::ensure!(
        id.len() == 64
            && id
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "Podman returned a noncanonical container ID"
    );
    Ok(())
}

/// Podman versions may include the digest algorithm in commit output.
fn image_id(id: &str) -> anyhow::Result<()> {
    canonical(id.strip_prefix("sha256:").unwrap_or(id))
}

/// environment.d expands variables even inside quotes. Dollar doubling,
/// quoted newlines and escaped quotes/backslashes preserve literal values.
fn proxy_file(values: &BTreeMap<String, String>) -> String {
    values
        .iter()
        .map(|(name, value)| {
            format!(
                "{name}=\"{}\"\n",
                value
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"")
                    .replace('$', "$$")
            )
        })
        .collect()
}

/// A setup error needs its last lines, after masking complete credentials.
/// Failed captures and supervisor restarts pass the masked text straight to
/// BackendFailure::rendered instead, since it quotes stderr itself.
fn script_failure_output(stderr: &str, proxies: &BTreeMap<String, String>) -> String {
    shown(&mask_proxy_credentials(stderr, proxies))
}

/// Keep the proxy host and bypass list readable when a tool explains
/// where it tried to connect. Mask userinfo before the password alone,
/// so replacing the password doesn't leave the username behind. Short
/// passwords only get masked as part of the userinfo because replacing
/// them everywhere can garble unrelated words. Exact matches miss a
/// transformed credential (e.g. after percent decoding, or cut short by a
/// tool that prints only its own reading of the address, R-Q0BDK).
///
/// The login is looked for twice. A proper URL ends its host part at the
/// first `/`, `?` or `#`, so the login ends at the last `@` before that. A
/// password holding one of those characters unencoded puts the real `@`
/// after the cut, and tools quote such a malformed address back whole, so
/// the login is also taken up to the last `@` of the entire value. The cost
/// is that a proxy with an `@` in its path can have its host hidden too
/// (accepted, R-Q0BDK).
fn mask_proxy_credentials(stderr: &str, proxies: &BTreeMap<String, String>) -> String {
    const MASK: &str = "[proxy setting hidden]";
    let mut secrets: Vec<&str> = Vec::new();
    for (name, value) in proxies {
        if name.eq_ignore_ascii_case("no_proxy") {
            continue;
        }
        // A scheme has no `:` of its own, so a `://` after one belongs to
        // the password of an address given without a scheme.
        let address = value
            .split_once("://")
            .filter(|(scheme, _)| !scheme.contains(':'))
            .map_or(value.as_str(), |(_, rest)| rest);
        let authority = address.split(['/', '?', '#']).next().unwrap_or(address);
        for login_and_host in [authority, address] {
            let Some((userinfo, _)) = login_and_host.rsplit_once('@') else {
                continue;
            };
            if !userinfo.is_empty() {
                secrets.push(userinfo);
            }
            if let Some((_, password)) = userinfo.split_once(':')
                && password.chars().count() >= 4
            {
                secrets.push(password);
            }
        }
    }
    // Longest first, and each once, since an ordinary URL gives the same
    // login both ways.
    secrets.sort_unstable_by_key(|secret| (std::cmp::Reverse(secret.len()), *secret));
    secrets.dedup();
    let mut masked = stderr.to_string();
    for secret in secrets {
        masked = masked.replace(secret, MASK);
    }
    masked
}
