//! The model field's rules, with no GPUI types: which rows its list offers for what has been typed, and what Enter in
//! the field means.
//!
//! Ported from the old app's `launch_composer.rs` at reference commit `24bc0580` (`ModelOption`, `model_options`,
//! `ModelEnterTarget`, `model_enter_target`, `owned_elsewhere_message`), with its tests. The model catalog is the
//! helm's (`GET /api/launch-catalog`); what a chosen model then does to the draft is the draft's
//! ([`super::draft::LaunchDraft::choose_catalog_model`], [`super::draft::LaunchDraft::choose_custom_model`]).
//!
//! Two rules matter most, R-58YZZ and R-98DHP: typing a model never changes a chosen agent type (a typed id
//! that only another agent offers is said, not applied), while picking another agent's model from the full list
//! switches the agent on purpose. Enter uses an explicitly highlighted row or the typed text. Typing an exact
//! family word can highlight its current model. A partial filter leaves the highlight alone.
//!
//! An agent type that borrows another's catalog ([`LaunchHarness::model_catalog`]: Antigravity (Farhelm) offers
//! Antigravity's Gemini rows) offers those rows as its own here. Its rows are listed under it, and picking one or
//! naming its family keeps the chosen type, while the catalog row itself still names its one owner.

use farhelm_proto::LaunchHarness;
use farhelm_proto::launcher::LaunchCatalogModel;

use super::draft::harness_label;
use super::words::HARNESS_SEARCH_ORDER;

/// What Enter on a typed id says when no agent type is chosen to own it (the old launcher's words).
pub(crate) const NEEDS_HARNESS: &str = "Choose an agent before entering a custom model ID.";

/// The heading shared by model pickers and the composer's model search.
pub(crate) const OLDER_MODELS: &str = "Older models";

/// One selectable row of the model list. The arrows walk this order without visiting section headings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ModelOption {
    /// The agent type's own configured model.
    HarnessDefault,
    /// A catalog model, with the agent type that offers it.
    Model {
        id: String,
        harness: LaunchHarness,
        latest: bool,
    },
    /// Switch between the chosen agent type's models and every agent type's. Offered only while an agent type is
    /// chosen: with none, every model is already listed and the toggle would change nothing.
    ShowAll,
}

impl ModelOption {
    /// The first such option starts the older-model section. Default and Show all stay outside it.
    pub(crate) fn is_older(&self) -> bool {
        matches!(self, Self::Model { latest: false, .. })
    }
}

impl ModelOption {
    /// The row for catalog `model` with `chosen` as the agent type. A chosen type that offers the model
    /// ([`LaunchCatalogModel::offered_by`]) carries it, so picking the row keeps that type even when it only borrows
    /// the model's owner's catalog. Any other row carries its owner, and picking it switches the agent type on purpose
    /// (R-98DHP).
    pub(crate) fn for_chosen(model: &LaunchCatalogModel, chosen: Option<LaunchHarness>) -> Self {
        Self::Model {
            id: model.id.clone(),
            harness: chosen
                .filter(|&chosen| model.offered_by(chosen))
                .unwrap_or(model.harness),
            latest: model.latest,
        }
    }
}

/// What Enter in the model field applies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ModelEnterTarget {
    /// Nothing: an empty field with no row moved to, or a stale row.
    Nothing,
    /// The row moved to, or the catalog row the typed id names.
    Option(ModelOption),
    /// A custom id under the chosen agent type, with surrounding whitespace removed.
    Custom { id: String, harness: LaunchHarness },
    /// The chosen agent can't take this spelling, regardless of who offers the model.
    InvalidModel(String),
    /// A typed id no agent type can own yet: [`NEEDS_HARNESS`].
    NeedsHarness(String),
    /// Several agent types offer this family word. Which agent to use is a separate choice.
    NeedsHarnessForFamily,
    /// A family word or current model ID that the chosen agent does not offer.
    OwnedElsewhere {
        id: String,
        chosen: LaunchHarness,
        owners: Vec<LaunchHarness>,
    },
}

/// The list's rows for `query` (within model IDs or an exact family word, case-insensitive): the default first, then the chosen agent
/// type's catalog models (every agent type's with `show_all`, or with none chosen), with current models before older
/// ones. Each section keeps the agent search order and the catalog order within each agent. The show-all toggle
/// comes last when an agent type is chosen. An agent type that offers no model choice has no rows.
pub(crate) fn model_options(
    catalog: &[LaunchCatalogModel],
    harness: Option<LaunchHarness>,
    query: &str,
    show_all: bool,
) -> Vec<ModelOption> {
    if harness.is_some_and(|harness| !harness.offers_model()) {
        return Vec::new();
    }
    let folded = query.to_ascii_lowercase();
    let mut options = vec![ModelOption::HarnessDefault];
    for owner in HARNESS_SEARCH_ORDER
        .into_iter()
        .filter(|owner| owner.offers_model())
    {
        // A borrowing agent type lists its lender's rows (and owns none, so its own turn in the order adds none).
        if !show_all && harness.is_some_and(|chosen| chosen.model_catalog() != owner) {
            continue;
        }
        options.extend(
            catalog
                .iter()
                .filter(|model| {
                    model.harness == owner
                        && (model.id.to_ascii_lowercase().contains(&folded)
                            || model.matches_family_word(query))
                })
                .map(|model| ModelOption::for_chosen(model, harness)),
        );
    }
    options[1..].sort_by_key(ModelOption::is_older);
    if harness.is_some() {
        options.push(ModelOption::ShowAll);
    }
    options
}

/// Resolve an exact family word without guessing an agent type. The same family can have a different ID on each.
pub(super) fn family_target(
    catalog: &[LaunchCatalogModel],
    harness: Option<LaunchHarness>,
    query: &str,
) -> Option<ModelEnterTarget> {
    let mut latest = catalog
        .iter()
        .filter(|model| model.matches_family_word(query));
    if let Some(current) = harness {
        if let Some(model) = latest.clone().find(|model| model.offered_by(current)) {
            return Some(ModelEnterTarget::Option(ModelOption::for_chosen(
                model,
                Some(current),
            )));
        }
        let owners: Vec<_> = latest.map(|model| model.harness).collect();
        return (!owners.is_empty()).then(|| ModelEnterTarget::OwnedElsewhere {
            id: query.to_owned(),
            chosen: current,
            owners,
        });
    }
    let model = latest.next()?;
    Some(if latest.next().is_none() {
        ModelEnterTarget::Option(ModelOption::for_chosen(model, None))
    } else {
        ModelEnterTarget::NeedsHarnessForFamily
    })
}

/// What Enter means, given the rows, the row moved to (`active`), the typed `draft` and the chosen agent type.
///
/// A row moved to wins over the text. Otherwise ignore surrounding whitespace and leave the choice alone if nothing
/// remains. With no agent chosen, only a known id or family with a single owner can supply one.
///
/// With an agent chosen, check the spelling before looking up the owner (R-DZD9X). Look up the id as the agent
/// spells it ([`LaunchHarness::catalog_model_id`]). A catalog match takes its canonical spelling, except that an
/// exact bare OpenCode name stays bare. A current id offered only elsewhere gets [`ModelEnterTarget::OwnedElsewhere`].
/// A custom id keeps the trimmed text.
pub(crate) fn model_enter_target(
    options: &[ModelOption],
    active: Option<usize>,
    draft: &str,
    catalog: &[LaunchCatalogModel],
    harness: Option<LaunchHarness>,
) -> ModelEnterTarget {
    // A key from before an agent switch can still reach this field after it disappears. Registered agents have
    // their own editor and grammar.
    if harness.is_some_and(|harness| !harness.offers_model() || harness.uses_custom_catalog()) {
        return ModelEnterTarget::Nothing;
    }
    if let Some(index) = active {
        return options
            .get(index)
            .cloned()
            .map(ModelEnterTarget::Option)
            .unwrap_or(ModelEnterTarget::Nothing);
    }
    let draft = draft.trim();
    if draft.is_empty() {
        return ModelEnterTarget::Nothing;
    }
    if let Some(current) = harness
        && let Err(reason) = current.validate_builtin_model_id(draft)
    {
        return ModelEnterTarget::InvalidModel(reason);
    }
    if let Some(target) = family_target(catalog, harness, draft) {
        return target;
    }
    if let Some(current) = harness {
        let catalog_id = current.catalog_model_id(draft);
        let owners: Vec<&LaunchCatalogModel> = catalog
            .iter()
            .filter(|model| model.id.eq_ignore_ascii_case(&catalog_id))
            .collect();
        return match owners.iter().find(|model| model.offered_by(current)) {
            // The agent type's other spelling of a known model, typed exactly: the typed text is the choice, as a
            // custom id's is, and every catalog check reads it through the same spelling.
            Some(known) if !known.id.eq_ignore_ascii_case(draft) && known.id == *catalog_id => {
                ModelEnterTarget::Custom {
                    id: draft.to_owned(),
                    harness: current,
                }
            }
            // Any other match is the catalog row, its case included: the helm compares spellings exactly.
            Some(known) => ModelEnterTarget::Option(ModelOption::for_chosen(known, Some(current))),
            None if owners.iter().any(|model| model.latest) => ModelEnterTarget::OwnedElsewhere {
                id: draft.to_owned(),
                chosen: current,
                owners: owners
                    .iter()
                    .filter(|model| model.latest)
                    .map(|model| model.harness)
                    .collect(),
            },
            None => ModelEnterTarget::Custom {
                id: draft.to_owned(),
                harness: current,
            },
        };
    }
    let owners: Vec<&LaunchCatalogModel> = catalog
        .iter()
        .filter(|model| model.id.eq_ignore_ascii_case(draft))
        .collect();
    if let [owner] = owners.as_slice() {
        return ModelEnterTarget::Option(ModelOption::for_chosen(owner, None));
    }
    ModelEnterTarget::NeedsHarness(draft.to_owned())
}

/// Name the chosen agent and give a specific next choice when the model has one owner.
pub(crate) fn owned_elsewhere_message(
    id: &str,
    chosen: LaunchHarness,
    owners: &[LaunchHarness],
) -> String {
    let chosen = harness_label(chosen);
    match owners {
        [owner] => format!(
            "{chosen} doesn't offer {id}. Switch to {} to use it.",
            harness_label(*owner)
        ),
        _ => format!("{chosen} doesn't offer {id}. Switch to an agent that offers it."),
    }
}
