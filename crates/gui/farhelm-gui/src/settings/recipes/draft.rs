//! The recipe editor's draft: what the form holds, as text, and how it becomes the save request.
//!
//! Plain Rust over the shared recipe types, ported nearly verbatim from the old editor's `Draft`, `endpoint_save` and
//! their helpers (`tensorlake/recipe_editor.rs` at reference commit `24bc0580`). The rules it applies are the helm's
//! own, shared through `farhelm_proto::recipes` ([`check_recipe_detailed`], [`parse_packages`]). The editor checks
//! a new name with `check_recipe_name` before this, so the editor can explain a refusal before a round trip,
//! and the helm checks everything again.
//!
//! Here's the TLDR of its rules:
//!
//! - **Unsaved means different from the baseline.** The editor keeps the draft it opened as its baseline, and the form
//!   has unsaved changes exactly when the draft differs from it, so an edit typed back to its original is not one, and a
//!   different credential selection is.
//! - **Every base keeps its own text.** Switching bases never loses what was typed for another base; only the selected
//!   base is sent. Packages belong to every base.
//! - **Size can be dormant.** A container-only recipe keeps a valid size for later. Without one, the
//!   defaults stay local until the user chooses a base that needs them or edits them.
//! - **Each agent keeps its endpoint draft.** An agent's endpoint and its mode are separate fields, and only the
//!   selected mode's choice is sent (R-R7KJH: switching between None and API endpoint retains the endpoint draft, but
//!   saving persists only the selected choice). Credentials are names from the catalog; no secret is ever part of a
//!   draft.
//! - **Reopening is stable.** A saved recipe loads into a draft that saves back unchanged, so Edit then Save changes
//!   nothing the user did not touch, the credential choices included.

use farhelm_proto::recipes::{
    RecipeBase, RecipeIssue, RecipeSave, RecipeSize, RecipeView, check_recipe_detailed,
    check_recipe_label, check_size, parse_packages, recipe_label,
};

use crate::components::tunnel::{DraftError, Location, TunnelDraft, parse_rows};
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

/// The editor's whole form state (see the module docs for what equality with the baseline means).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::settings) struct Draft {
    pub(in crate::settings) name: String,
    /// The display label as typed; blank means none.
    pub(in crate::settings) label: String,
    /// The initial size can be absent even though the editor has filled in defaults. An unrelated
    /// edit to a container recipe must preserve that absence as well as any saved dormant size.
    pub(super) saved_size: Option<RecipeSize>,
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

/// The same editable starting point for a new recipe and a saved one with no prior size.
const DEFAULT_SIZE: RecipeSize = RecipeSize {
    cpus: 2,
    memory_gb: 4,
    disk_gb: 20,
};

impl Draft {
    /// A new recipe's starting values: a small size inside the Usage Credits plan's limits, and Tensorlake Ubuntu with
    /// no extra packages.
    pub(in crate::settings) fn new_recipe() -> Self {
        Self {
            name: String::new(),
            label: String::new(),
            saved_size: None,
            cpus: DEFAULT_SIZE.cpus.to_string(),
            memory_gb: DEFAULT_SIZE.memory_gb.to_string(),
            disk_gb: DEFAULT_SIZE.disk_gb.to_string(),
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
        draft.label = view.label.clone().unwrap_or_default();
        draft.saved_size = view.size.filter(|size| check_size(*size).is_ok());
        if let Some(size) = draft.saved_size {
            draft.cpus = size.cpus.to_string();
            draft.memory_gb = size.memory_gb.to_string();
            draft.disk_gb = size.disk_gb.to_string();
        }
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
        draft.tunnels = view.tunnels.iter().map(TunnelDraft::from).collect();
        draft
    }

    /// A complete size the editor can carry across a base change. Use the same bounds as Save so a
    /// hidden field can't hold up a container edit with an error the user has no way to fix.
    pub(super) fn size(&self) -> Result<RecipeSize, String> {
        let number = |text: &str, what: &str| {
            text.trim()
                .parse::<u32>()
                .map_err(|_| format!("{what} must be a whole number"))
        };
        let size = RecipeSize {
            cpus: number(&self.cpus, "CPUs")?,
            memory_gb: number(&self.memory_gb, "memory")?,
            disk_gb: number(&self.disk_gb, "disk")?,
        };
        check_size(size)?;
        Ok(size)
    }

    /// The save request this draft describes, or the first problem a user can fix in the form. The
    /// editor checks a new name separately. Only the selected base's text goes on the wire.
    /// A size the user changed can go dormant, but never persist untouched defaults for a recipe
    /// with no size. Typing those same defaults counts as leaving them
    /// untouched. An incomplete edit leaves the last saved size alone.
    pub(in crate::settings) fn to_save(&self) -> Result<RecipeSave, DraftError> {
        let base = self.recipe_base();
        let size = if base.requires_size() {
            Some(self.size()?)
        } else {
            self.size()
                .ok()
                .filter(|size| *size != DEFAULT_SIZE || self.saved_size.is_some())
                .or(self.saved_size)
        };
        let tunnels = parse_rows(&self.tunnels, Location::Recipe)?;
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
        // Before the trim below, which would take a line break or tab at the edge away from the check in
        // `check_recipe_detailed` and save a label the helm refuses when it is sent as typed.
        check_recipe_label(&self.label)?;
        let save = RecipeSave {
            label: recipe_label(&self.label),
            size,
            base,
            packages: parse_packages(&self.packages),
            claude,
            codex,
            github_token_credential: (!self.github_token_credential.is_empty())
                .then(|| self.github_token_credential.clone()),
            tunnels,
        };
        check_recipe_detailed(&save).map_err(|issue| match issue {
            RecipeIssue::Other(message) => DraftError::from(message),
            RecipeIssue::Tunnel(issue) => DraftError::explain(issue, Location::Recipe),
        })?;
        Ok(save)
    }

    /// A valid size survives a switch even when hidden. Hiding an incomplete one resets all
    /// three fields together, so even valid edits in the other two fields would be lost.
    pub(super) fn resets_size(&self, base: Base) -> bool {
        !self.base_with_text(base).requires_size() && self.size().is_err()
    }

    /// The selected base as Save sends it. The other bases' text is left out.
    pub(in crate::settings) fn recipe_base(&self) -> RecipeBase {
        self.base_with_text(self.base)
    }

    /// Use the same base for previewing a choice and for Save. The helm judges a container's
    /// reference and user as typed, while image and snapshot names are trimmed.
    fn base_with_text(&self, base: Base) -> RecipeBase {
        match base {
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
