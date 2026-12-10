//! The recipe editor's draft: what the form holds, as text, and how it becomes the save request.
//!
//! Plain Rust over the shared recipe types, ported nearly verbatim from the old editor's `Draft`, `endpoint_save` and
//! their helpers (`tensorlake/recipe_editor.rs` at reference commit `24bc0580`). The rules it applies are the helm's
//! own, shared through `farhelm_proto::recipes` ([`check_recipe`], [`parse_packages`]; the editor checks a new name with
//! `check_recipe_name` before this), so a refusal the form can explain is said at once rather than after a round trip,
//! and the helm checks everything again.
//!
//! Here's the TLDR of its rules:
//!
//! - **Unsaved means different from the baseline.** The editor keeps the draft it opened as its baseline, and the form
//!   has unsaved changes exactly when the draft differs from it, so an edit typed back to its original is not one, and a
//!   different credential selection is.
//! - **Every base keeps its own text.** Switching bases never loses what was typed for another base; only the selected
//!   base is sent. Packages belong to every base.
//! - **Each agent keeps its endpoint draft.** An agent's endpoint and its mode are separate fields, and only the
//!   selected mode's choice is sent (R-R7KJH: switching between None and API endpoint retains the endpoint draft, but
//!   saving persists only the selected choice). Credentials are names from the catalog; no secret is ever part of a
//!   draft.
//! - **Reopening is stable.** A saved recipe loads into a draft that saves back unchanged, so Edit then Save changes
//!   nothing the user did not touch, the credential choices included.

use farhelm_proto::recipes::{
    RecipeBase, RecipeSave, RecipeSize, RecipeView, Tunnel, check_recipe, parse_packages,
};

// An agent's endpoint draft and mode live with the other shared credential pieces, since an ordinary SSH host's
// credential choices in Host settings choose the same way; other users import them from there.
use crate::settings::named_credentials::{AgentMode, EndpointDraft};

/// The base Farhelm builds on. Kept apart from the per-base text fields so switching bases never loses what was typed;
/// packages apply to every base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::settings) enum Base {
    TensorlakeUbuntu,
    Image,
    Snapshot,
    /// An existing OCI image and the login account prepared inside it.
    ContainerImage,
}

/// One tunnel row as typed. Ports stay text until save so a half-typed row does not fight the input.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::settings) struct TunnelDraft {
    pub(in crate::settings) sandbox_port: String,
    pub(in crate::settings) host: String,
    pub(in crate::settings) port: String,
}

/// The editor's whole form state (see the module docs for what equality with the baseline means).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::settings) struct Draft {
    pub(in crate::settings) name: String,
    pub(in crate::settings) cpus: String,
    pub(in crate::settings) memory_gb: String,
    pub(in crate::settings) disk_gb: String,
    pub(in crate::settings) base: Base,
    pub(in crate::settings) packages: String,
    pub(in crate::settings) image: String,
    pub(in crate::settings) snapshot_id: String,
    pub(in crate::settings) container_reference: String,
    pub(in crate::settings) container_user: String,
    pub(in crate::settings) claude: EndpointDraft,
    pub(in crate::settings) codex: EndpointDraft,
    pub(in crate::settings) claude_mode: AgentMode,
    pub(in crate::settings) codex_mode: AgentMode,
    pub(in crate::settings) github_token_credential: String,
    pub(in crate::settings) tunnels: Vec<TunnelDraft>,
}

impl Draft {
    /// A new recipe's starting values: a small size inside the Usage Credits plan's limits, and Tensorlake Ubuntu with
    /// no extra packages.
    pub(in crate::settings) fn new_recipe() -> Self {
        Self {
            name: String::new(),
            cpus: "2".into(),
            memory_gb: "4".into(),
            disk_gb: "20".into(),
            base: Base::TensorlakeUbuntu,
            packages: String::new(),
            image: String::new(),
            snapshot_id: String::new(),
            container_reference: String::new(),
            container_user: String::new(),
            claude: EndpointDraft::default(),
            codex: EndpointDraft::default(),
            claude_mode: AgentMode::None,
            codex_mode: AgentMode::None,
            github_token_credential: String::new(),
            tunnels: Vec::new(),
        }
    }

    /// The form for an existing recipe. Packages show one per line; whatever separators were typed originally are not
    /// stored. An agent with an endpoint opens in endpoint mode, and one without in None.
    pub(in crate::settings) fn from_view(view: &RecipeView) -> Self {
        let mut draft = Self::new_recipe();
        draft.name = view.name.clone();
        draft.cpus = view.size.cpus.to_string();
        draft.memory_gb = view.size.memory_gb.to_string();
        draft.disk_gb = view.size.disk_gb.to_string();
        draft.packages = view.packages.join("\n");
        match &view.base {
            RecipeBase::ManagedUbuntu => {
                draft.base = Base::TensorlakeUbuntu;
            }
            RecipeBase::TensorlakeImage { image } => {
                draft.base = Base::Image;
                draft.image = image.clone();
            }
            RecipeBase::TensorlakeSnapshot { snapshot_id } => {
                draft.base = Base::Snapshot;
                draft.snapshot_id = snapshot_id.clone();
            }
            RecipeBase::ContainerImage { reference, user } => {
                draft.base = Base::ContainerImage;
                draft.container_reference = reference.clone();
                draft.container_user = user.clone();
            }
        }
        draft.claude = EndpointDraft::of(view.claude.as_ref());
        draft.codex = EndpointDraft::of(view.codex.as_ref());
        draft.claude_mode = AgentMode::of(view.claude.is_some());
        draft.codex_mode = AgentMode::of(view.codex.is_some());
        draft.github_token_credential = view.github_token_credential.clone().unwrap_or_default();
        draft.tunnels = view
            .tunnels
            .iter()
            .map(|tunnel| TunnelDraft {
                sandbox_port: tunnel.sandbox_port.to_string(),
                host: tunnel.host.clone(),
                port: tunnel.port.to_string(),
            })
            .collect();
        draft
    }

    /// The save request this draft describes, or the first problem a user can fix in the form, checked with the same
    /// rules the helm applies. Only the selected base is sent; package text belongs to every base, while hidden image
    /// and snapshot text stays local to the editing session. The name is not checked here: an existing recipe's never
    /// changes, and the editor checks a new one first. Messages are lowercase like the helm's; the caller capitalizes
    /// them.
    pub(in crate::settings) fn to_save(&self) -> Result<RecipeSave, String> {
        let number = |text: &str, what: &str| {
            text.trim()
                .parse::<u32>()
                .map_err(|_| format!("{what} must be a whole number"))
        };
        let port = |text: &str| {
            text.trim()
                .parse::<u16>()
                .map_err(|_| "tunnel ports must be from 1 to 65535".to_string())
        };
        let size = RecipeSize {
            cpus: number(&self.cpus, "CPUs")?,
            memory_gb: number(&self.memory_gb, "memory")?,
            disk_gb: number(&self.disk_gb, "disk")?,
        };
        let base = self.recipe_base();
        let tunnels = self
            .tunnels
            .iter()
            .map(|row| {
                Ok(Tunnel {
                    sandbox_port: port(&row.sandbox_port)?,
                    host: row.host.trim().to_string(),
                    port: port(&row.port)?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let claude = if self.claude_mode == AgentMode::Endpoint {
            Some(
                self.claude
                    .to_save()
                    .ok_or("Claude API endpoint needs a base URL")?,
            )
        } else {
            None
        };
        let codex = if self.codex_mode == AgentMode::Endpoint {
            Some(
                self.codex
                    .to_save()
                    .ok_or("Codex API endpoint needs a base URL")?,
            )
        } else {
            None
        };
        let save = RecipeSave {
            size,
            base,
            packages: parse_packages(&self.packages),
            claude,
            codex,
            github_token_credential: (!self.github_token_credential.is_empty())
                .then(|| self.github_token_credential.clone()),
            tunnels,
        };
        check_recipe(&save)?;
        Ok(save)
    }

    /// The selected base with its own text, as a save sends it: an image or snapshot name trimmed, a container's
    /// reference and user as typed (the helm judges those whole). The other bases' text is left out.
    pub(in crate::settings) fn recipe_base(&self) -> RecipeBase {
        match self.base {
            Base::TensorlakeUbuntu => RecipeBase::ManagedUbuntu,
            Base::Image => RecipeBase::TensorlakeImage {
                image: self.image.trim().to_string(),
            },
            Base::Snapshot => RecipeBase::TensorlakeSnapshot {
                snapshot_id: self.snapshot_id.trim().to_string(),
            },
            Base::ContainerImage => RecipeBase::ContainerImage {
                reference: self.container_reference.clone(),
                user: self.container_user.clone(),
            },
        }
    }
}

#[cfg(test)]
#[path = "draft_tests.rs"]
mod tests;
