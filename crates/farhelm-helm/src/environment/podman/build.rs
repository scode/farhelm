//! Two owned helpers publish software and installation checkpoints.
//!
//! The existing registry owns admission and source exclusion. Durable names
//! precede run, replacements precede retirement, and no user base is removed.
//!
//! When a job advances past bootstrap, or a Rebuild advances to preparation
//! or publication, the next reservation or publication replaces the removed
//! helper's record in one write. Keeping its start makes a stop in between
//! visible. Keeping its canonical ID lets retry confirm absence immediately.
//! Failure cleanup, retry and recipe Delete clear both fields once they
//! confirm removal.

use super::*;
use crate::environment::podman_probe::failure_part;
use crate::environment::recipes::{PodmanRecipeState, UnconfirmedImageCapture};
use crate::tensorlake::build_script::ReadinessSubject;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

/// These outcomes carry their own explanation. A step prefix would
/// make cancellation look like a failure of the last successful command.
#[derive(Debug, thiserror::Error)]
enum BuildRefusal {
    #[error("container image work was cancelled for recipe deletion")]
    Cancelled,
    #[error(
        "The image has no user named '{0}'. Container login user must be an account that already exists in the image."
    )]
    MissingUser(String),
}

/// Request only the identity and labels used to select or retire an image.
/// Podman renders this template once for the requested image.
pub(super) const IMAGE_INSPECTION: &str = r#"{
    "Id":{{json .ID}},
    "Labels":{
        "farhelm.helm":{{json (index .Config.Labels "farhelm.helm")}},
        "farhelm.recipe":{{json (index .Config.Labels "farhelm.recipe")}},
        "farhelm.artifact":{{json (index .Config.Labels "farhelm.artifact")}}
    }
}"#;

/// A projected image response from the bounded remote Podman command.
#[derive(serde::Deserialize)]
struct ImageInspection {
    #[serde(rename = "Id")]
    id: String,
    #[serde(rename = "Labels")]
    labels: BTreeMap<String, Option<String>>,
}

impl ImageInspection {
    /// Missing Podman labels render as null or an empty value, never as ownership.
    fn label(&self, name: &str) -> Option<&str> {
        self.labels.get(name).and_then(Option::as_deref)
    }
}

/// Bootstrap preserves Ubuntu's existing UID1000 identity. An upstream
/// account-layout change fails before granting sudo or boot linger.
const BOOTSTRAP: &str = r#"
log=/var/tmp/farhelm-base.log
: >"$log" || exit 1
fail() { tail -c 8192 "$log" >&2; exit 1; }
env DEBIAN_FRONTEND=noninteractive apt-get -q -y update >>"$log" 2>&1 || fail
env DEBIAN_FRONTEND=noninteractive apt-get -q -y install systemd systemd-sysv sudo curl git bash ca-certificates >>"$log" 2>&1 || fail
if getent passwd ubuntu >/dev/null; then
    [ "$(id -u ubuntu)" = 1000 ] || fail
    home=$(getent passwd ubuntu | cut -d: -f6) || fail
    [ "$home" = /home/ubuntu ] || fail
else
    if getent passwd 1000 >/dev/null; then echo 'Ubuntu UID1000 belongs to an unexpected account' >&2; exit 1; fi
    useradd --create-home --uid 1000 --shell /bin/bash ubuntu >>"$log" 2>&1 || fail
fi
mkdir -p /etc/sudoers.d /var/lib/systemd/linger /home/ubuntu || fail
printf '%s\n' 'ubuntu ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/farhelm-ubuntu || fail
chmod 0440 /etc/sudoers.d/farhelm-ubuntu || fail
touch /var/lib/systemd/linger/ubuntu || fail
chown ubuntu:ubuntu /home/ubuntu || fail
truncate -s 0 /etc/machine-id || fail
rm -f "$log" || fail
"#;

/// The registry entry and place identity that passed one preparation's
/// admission check ([`PodmanPlaces::fresh`](crate::environment::podman_probe::PodmanPlaces::fresh)).
/// Both helper reservations of that preparation (build and prepare), one of
/// which is its first ownership write at a place, are fenced to exactly
/// these, so settings changed after the check cannot receive the ownership
/// it records. Other bookkeeping still looks the host up by ID.
#[derive(Clone, Copy)]
pub(super) struct Admitted<'a> {
    pub(super) row: &'a HostRow,
    pub(super) identity: &'a PodmanPlaceIdentity,
}

/// Registry bases need inspection before a helper runs. A previously built
/// layer already belongs to this recipe and can be used directly by ID.
enum HelperBase<'a> {
    Bootstrap,
    Pull(&'a str),
    Built(&'a str),
}

impl Podman {
    /// Inspect a single image without exporting unrelated image metadata over SSH.
    async fn inspect_image(
        &self,
        place: PlaceTarget<'_>,
        reference: &str,
    ) -> anyhow::Result<ImageInspection> {
        let text = self
            .require(
                place,
                vec![
                    "image".into(),
                    "inspect".into(),
                    "--format".into(),
                    IMAGE_INSPECTION.into(),
                    "--".into(),
                    reference.into(),
                ],
                COMMAND,
            )
            .await?;
        serde_json::from_str(&text).context("Podman returned invalid image inspection")
    }

    /// The registry base is user-owned; the bootstrap's committed layer is
    /// helm-owned and recorded for retirement before another helper uses it.
    async fn managed_base(
        &self,
        name: &str,
        expected: &HostRow,
        identity: &PodmanPlaceIdentity,
    ) -> anyhow::Result<String> {
        let place = expected.id;
        let target = PlaceTarget::claimed(place, identity);
        let id = self
            .helper(name, expected, identity, "build", HelperBase::Bootstrap)
            .await?;
        self.script(target, &id, root_user(), BOOTSTRAP, IMAGE_WORK)
            .await?;
        let tag = format!(
            "localhost/farhelm-{}-base:{}",
            self.tag().await?,
            uuid::Uuid::new_v4().simple()
        );
        let image = self.commit(name, target, &id, &tag, "managed-base").await?;
        // The software builder's reservation replaces this builder record.
        self.remove_container(target, &id, "build").await?;
        Ok(image)
    }

    /// Resolve the literal recipe account through the image's passwd data.
    /// Only a silent lookup miss points to the recipe's login field.
    /// Exec needs its actual name, home and UID. The lookup runs from `/`
    /// because even the root account's home may be absent from a custom image.
    async fn login(
        &self,
        place: PlaceTarget<'_>,
        id: &str,
        requested: &str,
    ) -> anyhow::Result<ContainerUser> {
        let (_, _, ready) = self.place(place).await?;
        let route = self
            .route(
                place,
                id,
                ContainerUser {
                    home: "/".into(),
                    ..root_user()
                },
            )
            .await?;
        let output = self
            .script_output(
                place,
                &route,
                &format!("getent passwd -- {}", crate::ssh::shell_quote(requested)),
                COMMAND,
                &ready.proxy,
            )
            .await?;
        // R-R73TB: for one key, getent exits 2 without printing anything
        // when the key is missing. It's the last command in sh (shell
        // errors at status 2 print a diagnostic). PRIVATE_SCRIPT returns
        // that status or fails its own setup/cleanup with 1. Podman exec
        // reserves 125–127 for its own errors, the place proof has already
        // passed, and SSH failures use 255 or return an error above.
        if output.code == Some(2)
            && output.signal.is_none()
            && output.stdout.is_empty()
            && output.stderr.is_empty()
        {
            return Err(BuildRefusal::MissingUser(requested.to_owned()).into());
        }
        let text = Self::script_text(output, &ready.proxy)?;
        let lines: Vec<_> = text.lines().collect();
        anyhow::ensure!(
            lines.len() == 1,
            "the image did not resolve exactly one login account"
        );
        let fields: Vec<_> = lines[0].split(':').collect();
        anyhow::ensure!(
            fields.len() == 7 && !fields[0].is_empty() && fields[5].starts_with('/'),
            "the image returned invalid login coordinates"
        );
        Ok(ContainerUser {
            name: fields[0].into(),
            home: fields[5].into(),
            uid: fields[2]
                .parse()
                .context("the image returned an invalid login UID")?,
        })
    }

    /// The common backend establishes logind/linger through the same route;
    /// Podman does not carry another installer or user-manager setup script.
    async fn prepare_user_manager(
        &self,
        place: HostId,
        id: &str,
        user: &ContainerUser,
    ) -> anyhow::Result<()> {
        let backend = self
            .0
            .delivery
            .backend()
            .context("this helm has no provisioning transport")?;
        let route = self.route(place, id, user.clone()).await?;
        let home = backend
            .prepare_tensorlake_sandbox(&ProvisioningTarget::remote(route))
            .await?;
        anyhow::ensure!(
            home == std::path::Path::new(&user.home),
            "the image's login home changed during preparation"
        );
        Ok(())
    }

    /// Catalog edits take effect on explicit Rebuild. Its new software layer
    /// stays in the retirement record until the prepared image is ready.
    #[allow(
        clippy::too_many_arguments,
        reason = "the software stage shares the place job's progress, cancellation and rebuild admission"
    )]
    async fn software(
        &self,
        name: &str,
        recipe: &Recipe,
        admitted: Admitted<'_>,
        progress: &tokio::sync::watch::Sender<PodmanProgress>,
        events: &FleetEvents,
        cancel: &std::sync::atomic::AtomicBool,
        rebuild: bool,
    ) -> anyhow::Result<BuiltImage> {
        let place = admitted.row.id;
        if !rebuild && let Some(image) = self.state(name, place).await?.image {
            let identity = self.recipe_place_identity(place).await?;
            let target = PlaceTarget {
                host: place,
                identity: identity.as_ref(),
            };
            if self.exists(target, "image", &image.id).await? {
                return Ok(image);
            }
        }
        // The build helper's reservation is the first recipe write at a place
        // with no entry yet. It names the row and identity that passed
        // admission, so a route edited since then fails that write's fence
        // instead of recording ownership under the new settings. The runtime
        // observation must still see the admitted identity for the commands.
        let (expected, identity) = (admitted.row, admitted.identity);
        let target = PlaceTarget::claimed(place, identity);
        self.place(target).await?;
        check(cancel)?;
        enter(progress, events, "Preparing the recipe's base image");
        let managed;
        let (source, requested) = match &recipe.base {
            RecipeBase::ManagedUbuntu => {
                managed = self.managed_base(name, expected, identity).await?;
                (HelperBase::Built(&managed), "ubuntu")
            }
            RecipeBase::ContainerImage { reference, user } => {
                (HelperBase::Pull(reference), user.as_str())
            }
            RecipeBase::TensorlakeImage { .. } | RecipeBase::TensorlakeSnapshot { .. } => {
                anyhow::bail!("this recipe's base cannot run in a container")
            }
        };
        let id = self
            .helper(name, expected, identity, "build", source)
            .await?;
        enter(progress, events, "Checking the base image");
        let user = self.login(target, &id, requested).await?;
        self.script(
            target,
            &id,
            user.clone(),
            &crate::tensorlake::build_script::ready(ReadinessSubject::Container),
            Duration::from_secs(240),
        )
        .await?;
        self.prepare_user_manager(place, &id, &user).await?;
        // No proxy step here: every software command below carries the place's
        // proxies in its own private exports, and none runs a user-manager unit.
        // A boot file on disk would be captured; an in-memory manager import
        // would be harmless, since the helper stops before its commit, but
        // nothing here needs one.
        check(cancel)?;
        enter(progress, events, "Installing recipe packages");
        self.script(
            target,
            &id,
            user.clone(),
            &crate::tensorlake::build_script::packages(&recipe.packages),
            IMAGE_WORK,
        )
        .await?;
        check(cancel)?;
        enter(progress, events, "Installing Claude Code");
        let claude = self
            .script(
                target,
                &id,
                user.clone(),
                &crate::tensorlake::build_script::claude_code(),
                IMAGE_WORK,
            )
            .await?;
        check(cancel)?;
        enter(progress, events, "Installing Codex");
        let codex = self
            .script(
                target,
                &id,
                user.clone(),
                &crate::tensorlake::build_script::codex(),
                IMAGE_WORK,
            )
            .await?;
        check(cancel)?;
        enter(progress, events, "Saving the software image");
        self.script(
            target,
            &id,
            user.clone(),
            &crate::tensorlake::build_script::prepare(),
            COMMAND,
        )
        .await?;
        self.scrub_boot_proxies(target, &id, &user).await?;
        let tag = format!(
            "localhost/farhelm-{}-software:{}",
            self.tag().await?,
            uuid::Uuid::new_v4().simple()
        );
        let image = BuiltImage {
            id: self.commit(name, target, &id, &tag, "software").await?,
            built_at: now(),
            base: recipe.base.clone(),
            packages: recipe.packages.clone(),
            claude_version: last_line(&claude),
            codex_version: last_line(&codex),
        };
        if !rebuild {
            let saved = image.clone();
            let _publication = self.0.builds.lock_podman_use(name, place).await?;
            self.edit(name, place, move |state| {
                let id = saved.id.clone();
                if let Some(old) = state.image.replace(saved) {
                    state.retired_images.push(old.id);
                }
                state.retired_images.retain(|retired| retired != &id);
            })
            .await?;
        }
        self.remove_container(target, &id, "build").await?;
        // Rebuild has published nothing yet. Its preparer reservation takes
        // over the builder record after removal succeeds.
        if !rebuild {
            self.clear_helper_record(name, place, "build", &id).await?;
        }
        Ok(image)
    }

    /// Installation runs outside source exclusion. Only the initial Running
    /// boundary and final publication serialize with source retirement.
    ///
    /// Every preparation, launch or Rebuild, passes the fresh place check
    /// before it writes recipe state, and its first write is fenced to the
    /// row and identity that passed ([`Admitted`]). A failure is stored only
    /// in an entry that already exists; otherwise the build registry keeps it
    /// for Settings, so a refused check never creates an empty build record.
    /// The last published step identifies ordinary command failures for
    /// both Settings and launches that joined the job.
    #[allow(
        clippy::too_many_arguments,
        reason = "frozen recipe/place and job progress, cancellation and rebuild admission have distinct owners"
    )]
    pub(super) async fn prepare_images(
        &self,
        name: &str,
        recipe: &Recipe,
        place: HostId,
        progress: tokio::sync::watch::Sender<PodmanProgress>,
        events: Arc<FleetEvents>,
        cancel: Arc<std::sync::atomic::AtomicBool>,
        rebuild: bool,
    ) -> anyhow::Result<PreparedImage> {
        let mut preparation_started = false;
        let mut result = async {
            check(&cancel)?;
            // Admission comes before any write, for launches and Rebuild
            // alike: a place that fails it must not gain a recipe entry, and
            // the failure is kept in memory below instead.
            let (admitted_row, ready) = self.0.places.fresh(&self.0.store, place).await?;
            let identity = ready.identity.map_err(anyhow::Error::msg)?;
            let admitted = Admitted {
                row: &admitted_row,
                identity: &identity,
            };
            self.edit_existing_at(name, admitted.row, Some(admitted.identity), |state| {
                state.last_failure = None;
                state.last_failure_from_rebuild = false;
            })
            .await?;
            preparation_started = true;
            self.prepare_images_owned(
                name,
                recipe,
                admitted,
                progress.clone(),
                &events,
                &cancel,
                rebuild,
            )
            .await
            .map_err(|error| {
                // Only this job writes the line. Name the failed step
                // before appending unrelated cleanup errors. Keep the
                // place guard's recognizable prefix and SSH's own advice.
                let step = &progress.borrow().line;
                if step.is_empty()
                    || error.is::<BuildRefusal>()
                    || error.is::<crate::transport::SessionLimitRefusal>()
                    || error.is::<PlaceStartupFailure>()
                    || is_place_unverified(&error)
                {
                    return error;
                }
                // Only the outer message is public. Preserve the cause
                // for downcasts without rendering its private details.
                let reason = format!("{step}: {error}");
                error.context(reason)
            })
        }
        .await;
        if preparation_started && let Err(error) = &result {
            // Ordinary failures attempt cleanup, while ambiguous sends and
            // refused cleanup retain their durable names/IDs for later retry.
            let mut cleanup_errors = Vec::new();
            if let Err(cleanup) = self.reconcile_helpers(name, place).await {
                cleanup_errors.push(failure_part(&format!(
                    "image helper cleanup did not finish: {cleanup:#}"
                )));
            }
            if let Err(cleanup) = self.retire_images(name, place).await {
                cleanup_errors.push(failure_part(&format!(
                    "image cleanup did not finish: {cleanup:#}"
                )));
            }
            if !cleanup_errors.is_empty() {
                // Settings and launch waiters see only the outer message.
                // Keep all three diagnoses there without exposing any private
                // causes behind the original failure or losing its type.
                cleanup_errors.insert(0, failure_part(&error.to_string()));
                result = result.context(cleanup_errors.join("\n"));
            }
        }
        if let Err(error) = &result {
            let reason = shown_failure(&error.to_string());
            let saved = reason.clone();
            let recorded = self
                .edit_existing(name, place, move |state| {
                    state.last_failure = Some(saved);
                    state.last_failure_from_rebuild = rebuild;
                })
                .await;
            // Only a place that already has an entry keeps its failure there.
            // Creating one here would leave an empty build record behind a
            // refused admission (or a refused first write), so Settings reads
            // that failure from the registry until the next attempt.
            if !matches!(recorded, Ok(true)) {
                self.0.builds.remember_podman_failure(name, place, reason);
            }
        }
        events.bump();
        result
    }

    /// A Rebuild publishes both images in one guarded edit. The registry owns
    /// preparation until it settles, and recipe deletion waits for that job,
    /// so neither path can retire a staged image halfway through installation.
    #[allow(
        clippy::too_many_arguments,
        reason = "frozen recipe/place and job progress, cancellation and rebuild admission have distinct owners"
    )]
    async fn prepare_images_owned(
        &self,
        name: &str,
        recipe: &Recipe,
        admitted: Admitted<'_>,
        progress: tokio::sync::watch::Sender<PodmanProgress>,
        events: &FleetEvents,
        cancel: &std::sync::atomic::AtomicBool,
        rebuild: bool,
    ) -> anyhow::Result<PreparedImage> {
        let place = admitted.row.id;
        self.reconcile_helpers(name, place).await?;
        loop {
            check(cancel)?;
            if !rebuild && let Some(prepared) = self.fresh_image(name, place).await? {
                return Ok(prepared);
            }
            let source = self
                .software(name, recipe, admitted, &progress, events, cancel, rebuild)
                .await?;
            let source_guard = self.0.builds.lock_podman_use(name, place).await?;
            if !rebuild
                && self
                    .state(name, place)
                    .await?
                    .image
                    .as_ref()
                    .map(|image| &image.id)
                    != Some(&source.id)
            {
                continue;
            }
            enter(&progress, events, "Preparing Farhelm's installation");
            // Like the build helper's, this reservation is fenced to the
            // admitted row and identity. When only preparation is stale (a
            // Farhelm update, say) it is the job's first ownership write.
            let (expected, identity) = (admitted.row, admitted.identity);
            let target = PlaceTarget::claimed(place, identity);
            self.place(target).await?;
            let id = self
                .helper(
                    name,
                    expected,
                    identity,
                    "prepare",
                    HelperBase::Built(&source.id),
                )
                .await?;
            let info = self
                .inspect(target, &id)
                .await?
                .context("the preparer disappeared before Running")?;
            anyhow::ensure!(
                info.status == "running",
                "the preparer did not become Running"
            );
            drop(source_guard);
            check(cancel)?;
            let requested = match &source.base {
                RecipeBase::ManagedUbuntu => "ubuntu",
                RecipeBase::ContainerImage { user, .. } => user,
                RecipeBase::TensorlakeImage { .. } | RecipeBase::TensorlakeSnapshot { .. } => {
                    anyhow::bail!("the recorded software image has an incompatible base")
                }
            };
            let user = self.login(target, &id, requested).await?;
            self.prepare_user_manager(place, &id, &user).await?;
            // The installer's user units see the place's current proxies
            // through the running manager only, never a boot file the
            // capture below would keep.
            let (_, _, ready) = self.place(place).await?;
            self.import_manager_proxies(target, &id, &user, &ready.proxy)
                .await?;
            let route = self.route(place, &id, user.clone()).await?;
            let facts = self
                .0
                .preparer
                .prepare(&route, user.home.clone().into())
                .await?;
            check(cancel)?;
            enter(&progress, events, "Saving the prepared image");
            // A software image an earlier release captured may still carry
            // the boot file its build wrote, so the preparer scrubs too.
            self.scrub_boot_proxies(target, &id, &user).await?;
            anyhow::ensure!(
                facts.farhelm_version == farhelm_proto::BUILD_VERSION
                    && facts.home.is_absolute()
                    && facts.farhelm_path.is_absolute()
                    && facts.state_dir.is_absolute(),
                "the installer returned incompatible prepared facts"
            );
            let tag = format!(
                "localhost/farhelm-{}-prepared:{}",
                self.tag().await?,
                uuid::Uuid::new_v4().simple()
            );
            let prepared = PreparedImage {
                id: self.commit(name, target, &id, &tag, "prepared").await?,
                prepared_at: now(),
                farhelm_version: farhelm_proto::BUILD_VERSION.into(),
                source_image: source.id.clone(),
                facts,
                login: user,
            };
            if rebuild {
                // Settle the helper before replacing the working pair so a
                // removal failure leaves both replacements staged for cleanup.
                self.remove_container(target, &id, "prepare").await?;
            }
            let publication = self.0.builds.lock_podman_use(name, place).await?;
            let publish = rebuild
                || self
                    .state(name, place)
                    .await?
                    .image
                    .as_ref()
                    .map(|image| &image.id)
                    == Some(&source.id);
            if publish {
                let saved = prepared.clone();
                self.edit(name, place, move |state| {
                    if let Some(old) = state.prepared.take() {
                        state.retired_images.push(old.id);
                    }
                    if rebuild {
                        if let Some(old) = state.image.replace(source) {
                            state.retired_images.push(old.id);
                        }
                        // Only Rebuild has confirmed removal before publication.
                        state.preparer_container_id = None;
                        state.prepare_started_at = None;
                    }
                    state
                        .retired_images
                        .retain(|id| id != &saved.id && id != &saved.source_image);
                    state.prepared = Some(saved);
                })
                .await?;
            }
            drop(publication);
            if !rebuild {
                // Lazy preparation can keep its new checkpoint for the next
                // launch even when this launch reports failed helper removal.
                self.clear_helper(name, target, "prepare", &id).await?;
            }
            if let Err(error) = self.retire_images(name, place).await {
                let reason = shown_failure(&format!(
                    "superseded image cleanup did not finish: {error:#}"
                ));
                let recorded = self
                    .edit(name, place, move |state| state.last_failure = Some(reason))
                    .await;
                // Once the replacement pair is durable, the Rebuild is
                // successful. Pending retirement still has its own record.
                if !rebuild {
                    recorded?;
                }
            }
            if publish {
                enter(&progress, events, "Ready");
                return Ok(prepared);
            }
        }
    }
}

/// Bootstrap and passwd observation precede selection of the login account.
fn root_user() -> ContainerUser {
    ContainerUser {
        name: "0".into(),
        home: "/root".into(),
        uid: 0,
    }
}

/// Empty values and absent variables stay distinct during bootstrap.
pub(super) fn proxy_exports(values: &BTreeMap<String, String>) -> String {
    let mut script = format!("unset {}\n", PROXY_NAMES.join(" "));
    for (name, value) in values {
        script.push_str(&format!(
            "export {}\n",
            crate::ssh::shell_quote(&format!("{name}={value}"))
        ));
    }
    script
}

/// Retain one bounded named step; package and installer captures stay private.
pub(crate) fn enter(
    progress: &tokio::sync::watch::Sender<PodmanProgress>,
    events: &FleetEvents,
    line: &str,
) {
    progress.send_modify(|view| view.line = crate::manager::diagnostic_excerpt(line, 2000));
    events.bump();
}

/// Official installers append a version after any installation chatter.
fn last_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .map(str::to_owned)
}

/// Never cancel in the middle of a mutator; its ownership write must settle.
fn check(cancel: &std::sync::atomic::AtomicBool) -> anyhow::Result<()> {
    anyhow::ensure!(
        !cancel.load(std::sync::atomic::Ordering::SeqCst),
        BuildRefusal::Cancelled
    );
    Ok(())
}

impl Podman {
    /// A missing place entry has never owned resources; a missing recipe is
    /// a refusal, because no later operation may recreate a deleted catalog row.
    async fn state(&self, name: &str, place: HostId) -> anyhow::Result<PodmanRecipeState> {
        let state = self
            .0
            .store
            .tensorlake_recipe_state(name)
            .await?
            .context("the recipe no longer exists")?;
        Ok(state.podman.get(&place).cloned().unwrap_or_default())
    }

    /// Image capture and builder publication use this same ownership writer.
    /// Definition saves never participate in these transactional state writes.
    pub(super) async fn edit<F>(&self, name: &str, place: HostId, edit: F) -> anyhow::Result<()>
    where
        F: FnOnce(&mut PodmanRecipeState) + Send + 'static,
    {
        let expected = self
            .0
            .store
            .list_hosts()
            .await?
            .into_iter()
            .find(|row| row.id == place)
            .context("the container place was removed before its state could be recorded")?;
        self.edit_at(name, &expected, None, edit).await
    }

    /// Edit the place's entry only when one already exists, never creating
    /// it. `Ok(false)` means there was none. Bookkeeping that must not leave
    /// an empty record behind (a failure, or clearing one) goes through here.
    async fn edit_existing<F>(&self, name: &str, place: HostId, edit: F) -> anyhow::Result<bool>
    where
        F: FnOnce(&mut PodmanRecipeState) + Send + 'static,
    {
        let expected = self
            .0
            .store
            .list_hosts()
            .await?
            .into_iter()
            .find(|row| row.id == place)
            .context("the container place was removed before its state could be recorded")?;
        self.edit_existing_at(name, &expected, None, edit).await
    }

    /// [`Self::edit_existing`] fenced to an exact row and, with `claim`, to
    /// the place claim that row holds, as [`Self::edit_at`] fences.
    async fn edit_existing_at<F>(
        &self,
        name: &str,
        expected: &HostRow,
        claim: Option<&PodmanPlaceIdentity>,
        edit: F,
    ) -> anyhow::Result<bool>
    where
        F: FnOnce(&mut PodmanRecipeState) + Send + 'static,
    {
        let place = expected.id;
        self.0
            .store
            .update_recipe_place_state(name, expected, claim, move |_, state| {
                state.podman.get_mut(&place).map(edit).is_some()
            })
            .await?
            .context("the recipe disappeared before its state could be saved")
    }

    /// New helper ownership requires the claim paired with the observed route.
    /// Ordinary bookkeeping and cleanup still work after a place is refused.
    async fn edit_at<F>(
        &self,
        name: &str,
        expected: &HostRow,
        claim: Option<&PodmanPlaceIdentity>,
        edit: F,
    ) -> anyhow::Result<()>
    where
        F: FnOnce(&mut PodmanRecipeState) + Send + 'static,
    {
        let place = expected.id;
        self.0
            .store
            .update_recipe_place_state(name, expected, claim, move |_, state| {
                edit(state.podman.entry(place).or_default());
            })
            .await?
            .context("the recipe disappeared before its ownership could be saved")?;
        Ok(())
    }

    /// Reuse has the same age/version/source contract as Tensorlake, plus
    /// actual image existence because place storage can disappear independently.
    pub(super) async fn fresh_image(
        &self,
        name: &str,
        place: HostId,
    ) -> anyhow::Result<Option<PreparedImage>> {
        let state = self.state(name, place).await?;
        let (Some(prepared), Some(source)) = (state.prepared, state.image) else {
            return Ok(None);
        };
        if crate::environment::recipes::prepared_stale_reason(
            prepared.prepared_at,
            &prepared.farhelm_version,
            &prepared.source_image,
            now(),
            farhelm_proto::BUILD_VERSION,
            Some(&source.id),
        )
        .is_some()
        {
            return Ok(None);
        }
        let identity = self.recipe_place_identity(place).await?;
        let target = PlaceTarget {
            host: place,
            identity: identity.as_ref(),
        };
        if !self.exists(target, "image", &source.id).await?
            || !self.exists(target, "image", &prepared.id).await?
        {
            return Ok(None);
        }
        Ok(Some(prepared))
    }

    /// A reserved name fences the claim before the first storage mutation,
    /// including a base pull. A failed pull cannot have sent a helper create.
    /// Once create has been sent, only confirmed refusal and absence can
    /// clear the name before the ambiguous-create window expires.
    async fn helper(
        &self,
        name: &str,
        expected: &HostRow,
        identity: &PodmanPlaceIdentity,
        role: &str,
        base: HelperBase<'_>,
    ) -> anyhow::Result<String> {
        let place = expected.id;
        let target = PlaceTarget::claimed(place, identity);
        let reserved = format!(
            "farhelm-{role}-{}-{}",
            self.tag().await?,
            uuid::Uuid::new_v4().simple()
        );
        let pending = reserved.clone();
        let preparing = role == "prepare";
        self.edit_at(name, expected, Some(identity), move |state| {
            if preparing {
                // The place job reconciled any earlier helpers before
                // starting. Only its own settled builder can remain here.
                state.builder_container_id = None;
                state.build_started_at = None;
                state.preparer_container_id = Some(pending);
                state.prepare_started_at = Some(now());
            } else {
                state.builder_container_id = Some(pending);
                state.build_started_at = Some(now());
            }
        })
        .await?;
        let (image, pull, bootstrap) = match base {
            HelperBase::Bootstrap => (UBUNTU, true, true),
            HelperBase::Pull(reference) => (reference, true, false),
            HelperBase::Built(id) => (id, false, false),
        };
        if pull {
            if let Err(error) = self.pull_base(target, image).await {
                self.clear_helper_record(name, place, role, &reserved)
                    .await?;
                return Err(error);
            }
            // The pull may take longer than the uncertain-create window.
            // Start that window just before Podman can receive the create.
            self.edit(name, place, |state| state.build_started_at = Some(now()))
                .await?;
        }
        let result = self
            .run(target, &reserved, role, name, image, bootstrap)
            .await;
        let id = match result {
            Ok(id) => id,
            Err(error) => {
                // A missing lookup alone says nothing about an unanswered
                // create. A completed refusal plus absence settles this exact
                // reserved owner, allowing the next build to proceed at once.
                if error.downcast_ref::<CreateRefused>().is_some()
                    && !self
                        .exists(target, "container", &reserved)
                        .await
                        .map_err(|lookup| failed_absence_check(&error.to_string(), lookup))?
                {
                    self.clear_helper_record(name, place, role, &reserved)
                        .await?;
                }
                return Err(error);
            }
        };
        let saved = id.clone();
        self.edit(name, place, move |state| {
            if preparing {
                state.preparer_container_id = Some(saved);
            } else {
                state.builder_container_id = Some(saved);
            }
        })
        .await?;
        Ok(id)
    }

    /// Removal confirmation precedes clearing both identity and send marker.
    async fn clear_helper(
        &self,
        name: &str,
        target: PlaceTarget<'_>,
        role: &str,
        id: &str,
    ) -> anyhow::Result<()> {
        self.remove_container(target, id, role).await?;
        self.clear_helper_record(name, target.host, role, id).await
    }

    /// Clear only the helper this operation settled. Pre-send failures use
    /// the reserved name, while removal uses the ID resolved before delete.
    async fn clear_helper_record(
        &self,
        name: &str,
        place: HostId,
        role: &str,
        id: &str,
    ) -> anyhow::Result<()> {
        let settled = id.to_owned();
        let preparing = role == "prepare";
        self.edit(name, place, move |state| {
            if preparing && state.preparer_container_id.as_deref() == Some(settled.as_str()) {
                state.preparer_container_id = None;
                state.prepare_started_at = None;
            } else if !preparing && state.builder_container_id.as_deref() == Some(settled.as_str())
            {
                state.builder_container_id = None;
                state.build_started_at = None;
            }
        })
        .await
    }

    /// Recent absent names remain ambiguous: a disconnected SSH command may
    /// still create them. Only the persisted start marker authorizes recovery.
    async fn reconcile_helpers(&self, name: &str, place: HostId) -> anyhow::Result<()> {
        let state = self.state(name, place).await?;
        if state.builder_container_id.is_none() && state.preparer_container_id.is_none() {
            return Ok(());
        }
        let identity = self.recipe_place_identity(place).await?;
        let target = PlaceTarget {
            host: place,
            identity: identity.as_ref(),
        };
        for (role, id, sent) in [
            ("build", state.builder_container_id, state.build_started_at),
            (
                "prepare",
                state.preparer_container_id,
                state.prepare_started_at,
            ),
        ] {
            let Some(id) = id else {
                continue;
            };
            let canonical = if let Some(info) = self.inspect(target, &id).await? {
                self.owned(&info, role).await?;
                anyhow::ensure!(
                    info.labels.get("farhelm.recipe").map(String::as_str) == Some(name),
                    "the recorded helper belongs to another recipe; it was left untouched"
                );
                // A name authorizes lookup only. Once observed, pin the ID
                // durably before any further await or destructive command.
                let saved = info.id.clone();
                let preparing = role == "prepare";
                self.edit(name, place, move |state| {
                    if preparing {
                        state.preparer_container_id = Some(saved);
                    } else {
                        state.builder_container_id = Some(saved);
                    }
                })
                .await?;
                info.id
            } else {
                if canonical(&id).is_err() {
                    anyhow::ensure!(
                        sent.is_some_and(
                            |sent| now() >= sent + crate::environment::build::CREATE_SETTLE_SECS
                        ),
                        "an interrupted image helper may still be starting; its ownership was retained"
                    );
                }
                id
            };
            self.clear_helper(name, target, role, &canonical).await?;
        }
        Ok(())
    }

    /// Every container counts as an image user, including another helm's.
    /// Removal never forces usage away and never includes user base images.
    async fn retire_images(&self, name: &str, place: HostId) -> anyhow::Result<()> {
        let _source = self.0.builds.lock_podman_use(name, place).await?;
        self.retire_images_unlocked(name, place, false).await?;
        Ok(())
    }

    /// Callers hold source exclusion, including the guard-gated deletion path.
    /// Images still used by any container remain in the retirement record.
    /// Return their users in discovery order so Delete can explain a refusal
    /// without a second query that might see different containers.
    /// A disconnected capture may publish after an absent lookup. Keep the
    /// tag unless the caller holds explicit consent from recipe Delete.
    /// Later images are still removed before the tag is reported: it may stay
    /// absent forever, and each new build retires more images behind it.
    async fn retire_images_unlocked(
        &self,
        name: &str,
        place: HostId,
        forget_missing_captures: bool,
    ) -> anyhow::Result<Vec<String>> {
        let images = self.state(name, place).await?.retired_images;
        let mut blockers = Vec::new();
        let mut seen = HashSet::new();
        if images.is_empty() {
            return Ok(blockers);
        }
        let identity = self.recipe_place_identity(place).await?;
        let target = PlaceTarget {
            host: place,
            identity: identity.as_ref(),
        };
        let mut unconfirmed = false;
        for mut id in images {
            if self.exists(target, "image", &id).await? {
                let info = self.inspect_image(target, &id).await?;
                anyhow::ensure!(
                    info.label("farhelm.helm") == Some(self.tag().await?.as_str())
                        && info.label("farhelm.recipe") == Some(name),
                    "an image's ownership labels changed; it was left untouched"
                );
                if image_id(&id).is_err() {
                    let observed = info.id;
                    image_id(&observed)?;
                    let pending = id.clone();
                    let saved = observed.clone();
                    self.edit(name, place, move |state| {
                        state.retired_images.retain(|id| id != &pending);
                        state.retired_images.push(saved);
                    })
                    .await?;
                    id = observed;
                }
                let using = self
                    .require(
                        target,
                        vec![
                            "ps".into(),
                            "--all".into(),
                            "--no-trunc".into(),
                            "--filter".into(),
                            format!("ancestor={id}"),
                            "--format".into(),
                            "{{.ID}} {{.Names}}".into(),
                        ],
                        COMMAND,
                    )
                    .await?;
                if !using.trim().is_empty() {
                    // One container can descend from several retired images.
                    // A repeat still protects this image from removal.
                    for line in using.trim().lines() {
                        let (container, names) = line.split_once(' ').unwrap_or((line, ""));
                        canonical(container)?;
                        if seen.insert(container.to_owned()) {
                            let names = names.trim();
                            blockers
                                .push(if names.is_empty() { container } else { names }.to_owned());
                        }
                    }
                    continue;
                }
                // --no-prune: without it Podman also deletes the image's dangling parents, and one can be the user's
                // own untagged recipe base (R-APDPJ: user-owned base images are retained).
                self.require(
                    target,
                    vec![
                        "image".into(),
                        "rm".into(),
                        "--no-prune".into(),
                        "--".into(),
                        id.clone(),
                    ],
                    COMMAND,
                )
                .await?;
                anyhow::ensure!(
                    !self.exists(target, "image", &id).await?,
                    "the retired image still exists"
                );
            } else if image_id(&id).is_err() && !forget_missing_captures {
                // Saved at once, so that the question stays available if a later
                // image fails, or if this host answered after the caller's
                // reply timed out. Ownership still lives in the retirement list
                // and remains subject to a fresh lookup.
                self.edit(name, place, move |state| state.absent_capture = Some(id))
                    .await?;
                unconfirmed = true;
                continue;
            }
            self.edit(name, place, move |state| {
                state.retired_images.retain(|old| old != &id)
            })
            .await?;
        }
        if unconfirmed {
            return Err(UnconfirmedImageCapture.into());
        }
        Ok(blockers)
    }

    /// The first runtime check may adopt a durable claim for images and
    /// helpers from before the upgrade. Read that claim after the check so
    /// the same cleanup attempt uses it before acting on an absence.
    async fn recipe_place_identity(
        &self,
        place: HostId,
    ) -> anyhow::Result<Option<PodmanPlaceIdentity>> {
        self.place(place).await?;
        self.0.store.podman_place_identity(place).await
    }

    /// Global admission closes first, then owned jobs finish their current
    /// command and cleanup. Each place retains every unconfirmed resource.
    pub(super) async fn clean_images(
        &self,
        name: &str,
        deletion: &crate::environment::build::DeleteGuard,
    ) -> anyhow::Result<()> {
        self.0.builds.cancel_podman(name, deletion).await?;
        let state = self
            .0
            .store
            .tensorlake_recipe_state(name)
            .await?
            .context("the recipe no longer exists")?;
        let mut failures = Vec::new();
        // Consult the registry only for diagnostics. Even a corrupt unrelated
        // row must leave cleanup and the original failure intact.
        let hosts = tokio::sync::OnceCell::new();
        let mut unconfirmed_capture = false;
        for (place, recorded) in state.podman {
            let result = async {
                let _source = self.0.builds.lock_podman_cleanup(name, place, deletion).await?;
                // A failure-only record can outlive its host. Admission is closed
                // and the jobs have drained, so it has no remote cleanup to do.
                if recorded.needs_cleanup() {
                    self.reconcile_helpers(name, place).await?;
                    self.edit(name, place, |state| {
                        if let Some(image) = state.image.take() { state.retired_images.push(image.id); }
                        if let Some(image) = state.prepared.take() { state.retired_images.push(image.id); }
                    }).await?;
                    let blockers = self.retire_images_unlocked(name, place, deletion.may_forget_missing_captures()).await?;
                    if self.state(name, place).await?.needs_cleanup() {
                        let mut users = blockers[..blockers.len().min(5)].join(", ");
                        if blockers.len() > 5 {
                            users.push_str(&format!(" and {} more", blockers.len() - 5));
                        }
                        match blockers.as_slice() {
                            [] => anyhow::bail!("this recipe's images are still in use (delete the containers using them first)"),
                            [only] => anyhow::bail!("this recipe's images are still in use by container {only} (delete it before deleting the recipe)"),
                            _ => anyhow::bail!("this recipe's images are still in use by containers {users} (delete them before deleting the recipe)"),
                        }
                    }
                }
                self.0.store.update_tensorlake_recipe_state(name, move |_, state| { state.podman.remove(&place); }).await?;
                Ok::<_, anyhow::Error>(())
            }.await;
            if let Err(error) = result {
                if error.is::<UnconfirmedImageCapture>() {
                    unconfirmed_capture = true;
                    continue;
                }
                let label = match hosts
                    .get_or_init(|| async { self.0.store.list_hosts().await.ok() })
                    .await
                {
                    Some(rows) => rows
                        .iter()
                        .find(|row| row.id == place)
                        .map(|row| format!("container host {}", row.display_name()))
                        .unwrap_or_else(|| "a removed container host".to_owned()),
                    None => "a container host".to_owned(),
                };
                failures.push(shown_failure(&format!("{label}: {error}")));
            }
        }
        // Bound the combined report too. Enough failed hosts would otherwise
        // take even the provider names out of the late-failure log, which
        // rejects a body over 64 KiB before taking its excerpt.
        anyhow::ensure!(
            failures.is_empty(),
            "{}",
            shown_failure(&failures.join("; "))
        );
        if unconfirmed_capture {
            return Err(UnconfirmedImageCapture.into());
        }
        Ok(())
    }

    /// Pull only a missing selected base, then reject anything Farhelm built.
    ///
    /// Farhelm removes its own images once nothing uses them, so a recipe
    /// based on one would later fail to build. Podman copies labels into
    /// images built on top, so a user's image built from a Farhelm one is
    /// refused too: the label cannot tell the two apart.
    /// This reference is never entered in the helm-owned image cleanup list.
    async fn pull_base(&self, place: PlaceTarget<'_>, reference: &str) -> anyhow::Result<()> {
        if !self.exists(place, "image", reference).await? {
            let output = self
                .command(
                    place,
                    vec![
                        "pull".into(),
                        "--quiet".into(),
                        "--".into(),
                        reference.into(),
                    ],
                    IMAGE_WORK,
                    None,
                )
                .await?
                .value;
            anyhow::ensure!(
                output.code == Some(0),
                "{}",
                command_failure("downloading the base image failed", &output)
            );
        }
        let info = self.inspect_image(place, reference).await?;
        anyhow::ensure!(
            // Podman renders a missing label as an empty value.
            info.label("farhelm.artifact")
                .unwrap_or_default()
                .is_empty(),
            "this image was built by Farhelm, or from an image Farhelm built, and cannot be a recipe base; \
             choose its original base instead"
        );
        Ok(())
    }
}
