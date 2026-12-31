//! The destination controls the launcher and the template editor both draw: a new environment's Recipe and Container
//! host ([`build_placement_controls`]), and the Folder or Managed checkout choice ([`destination_choice`]). The launcher
//! offers new environments in its host menu. The template editor offers them through Runs on. Both take their
//! defaults from [`environment_choices`].
//!
//! R-W2PMD and `CONTRACT/environments-containers.md`. Ported from the old app's `PlacementPicker` and
//! `DestinationTypeControl`, at reference commit `24bc0580`. Neither control edits a draft itself: each reports the
//! user's choice, and the caller applies it to its own (the launcher's draft, or the template being edited). The
//! launcher's checks and notes around these rows are `crate::launcher::view::placement`'s. Here's the TLDR:
//!
//! - **New environment.** New container needs a usable host. New sandbox needs nothing: what its account lacks is said
//!   once it is chosen. Taking an offer chooses the first recipe the provider can start from at its default place.
//! - **Default place.** One rule for every provider and both callers ([`default_place`]): the last place used while it
//!   is among the places offered, else the first offered. The callers differ only in what they pass. The launcher
//!   offers the container hosts usable now and knows the last places; the editor offers every place and remembers none.
//! - **Template authoring** names a recipe and place for a future launch. It starts on the first listed container host
//!   and keeps unusable hosts selectable, each with its reason. It checks only recipe base compatibility, never what
//!   the account lacks. Its Runs on switch keeps a chosen environment visible if its last place is gone.
//! - **Words per provider** come from [`ProviderUi`], whose methods are exhaustive over providers; nothing here names
//!   one. A place's own host is found through [`farhelm_proto::Place::container_host`], the place's exhaustive method.
//! - **Folder or Managed checkout** only reports the kind chosen; what changing it does is each caller's own.

use farhelm_proto::recipes::RecipeView;
use farhelm_proto::ui_channel::HostView;
use farhelm_proto::{LaunchTarget, Place};
use gpui::{App, SharedString, Window};

use super::draft::{DestinationKind, RunsOn};
use super::request::{
    CREATE_RECIPE, LOADING_RECIPES, Recipes, container_reason, is_container_host,
};
use crate::assets::Icon;
use crate::components::{
    HoverHelp, MainAction, RadioGroup, RadioOption, Role, Select, SelectOption,
};
use crate::environment_ui::{
    LaunchAvailability, ProviderUi, RUNS_ON, Remedy, recipe_choice_help, recipe_words,
};
use crate::host_text::{HostSentence, HostText, Line};
use crate::hosts::identity::display_name;

/// Whether the picker names a future template destination or chooses where a launch goes now.
#[derive(Clone, Copy)]
pub(crate) enum PlacementMode<'a> {
    /// The template editor: names a recipe and place for later launches. The Runs on switch is always drawn, only a
    /// recipe whose base the provider cannot run is unavailable, and an unusable container host stays choosable with
    /// its reason.
    Authoring,
    /// The launcher: offers only container hosts a launch can use now, and disables a recipe that can't launch, with
    /// the reason.
    Launch {
        /// Where the user last launched a new environment, for each provider with several places
        /// (`Preferences::last_places`): the preferred default while it is still offered.
        last_places: &'a [Place],
        /// The account as the launcher read it, which a sandbox recipe's reason depends on.
        account: Result<&'a LaunchAvailability, &'a Remedy>,
    },
}

/// Have `select` report its picks to `handler`. The launcher hears a pick of the option already shown too, because that
/// makes an environment Clone or New filled in the user's own choice (R-VB8K5). In the template editor a repeated pick
/// is no edit.
fn hear_picks(
    select: Select,
    mode: &PlacementMode<'_>,
    handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
) -> Select {
    match mode {
        PlacementMode::Authoring => select.on_choose(handler),
        PlacementMode::Launch { .. } => select.on_pick(handler),
    }
}

/// Edits the owning draft applies synchronously so a launch on Enter can read the just-chosen value.
pub(crate) enum PlacementEdit {
    /// A new environment at its offered target, or Existing host with `None` (also when Existing host is already
    /// chosen).
    RunsOn(Option<LaunchTarget>),
    Recipe(String),
    ContainerHost(i64),
}

/// Where a new environment starts among the places `offered` for its provider: the last place used while it is still
/// offered, else the first offered. `None` when nothing is offered, which hides the provider's choice.
///
/// `last` may name places of any provider, since a place carries its own. One that is not offered counts for nothing: a
/// container host whose Podman broke, or one that was removed, falls back to the first.
fn default_place(offered: &[Place], last: &[Place]) -> Option<Place> {
    last.iter()
        .find(|place| offered.contains(place))
        .or_else(|| offered.first())
        .copied()
}

/// A default target for each supported provider, in menu order. `None` means its place is unavailable under this
/// caller's rules. A place with an empty recipe is still offered so the recipe control can explain what is missing.
///
/// The Tensorlake account is offered whatever its setup, in the launcher too. A user who has never set it up would
/// otherwise not learn that sandboxes exist. The recipe's refusal ([`ProviderUi::recipe_refusal`]) and the setup line
/// ([`ProviderUi::setup_words`]) then say what to fix.
pub(crate) fn environment_choices(
    mode: PlacementMode<'_>,
    recipes: &[RecipeView],
    hosts: &[HostView],
) -> Vec<(ProviderUi, Option<LaunchTarget>)> {
    let (last_places, usable_only) = match mode {
        // A template starts on the first container host, not the last one used (R-JWW47).
        PlacementMode::Authoring => (&[][..], false),
        PlacementMode::Launch { last_places, .. } => (last_places, true),
    };
    let container_ids: Vec<_> = hosts
        .iter()
        .filter(|host| is_container_host(host))
        .filter(|host| !usable_only || container_reason(host).is_none())
        .map(|host| host.id)
        .collect();
    RUNS_ON
        .into_iter()
        .map(|provider| {
            let words = ProviderUi(provider);
            let place = default_place(&provider.places(&container_ids), last_places);
            let target = place.map(|place| LaunchTarget::Environment {
                recipe: recipes
                    .iter()
                    .find(|recipe| match mode {
                        PlacementMode::Authoring => words.base_refusal(recipe).is_none(),
                        PlacementMode::Launch { .. } => words.recipe_pickable(recipe),
                    })
                    .map_or_else(String::new, |recipe| recipe.name.clone()),
                place,
            });
            (words, target)
        })
        .collect()
}

/// The shared placement controls before the caller gives each its label and position. The launcher joins Recipe
/// to the Host segment, and the template editor puts the controls on separate rows.
#[derive(Default)]
pub(crate) struct PlacementControls {
    pub runs_on: Option<RadioGroup<RunsOn>>,
    pub recipe: Option<Select>,
    pub container_host: Option<Select>,
}

pub(super) const RECIPE_HELP: &str = "Software and credentials for the new container or sandbox.";

/// The popup needs a focusable explanation even if the catalog has no rows.
/// No value is committed by an unavailable option.
fn empty_recipe_option(catalog: &Recipes) -> SelectOption {
    match catalog {
        Recipes::Listed(_) => {
            SelectOption::new("", "No recipes yet", HoverHelp::tooltip(CREATE_RECIPE))
                .unavailable(CREATE_RECIPE)
        }
        Recipes::Loading => SelectOption::new("", LOADING_RECIPES, HoverHelp::tooltip(RECIPE_HELP))
            .unavailable("Please wait"),
        Recipes::Unreadable(error) => {
            // A long error can be cut off in the menu. Keep it whole in the help.
            let error = HostText::from_host(error.as_str());
            let help = HostSentence::new("recipe-list-error")
                .text("Couldn't load recipes: ")
                .host(&error);
            SelectOption::new("", "Couldn't load recipes", HoverHelp::paragraphs([help]))
                .unavailable(HostSentence::new("recipe-list-reason").host(&error))
        }
    }
}

/// A saved name can arrive before the catalog. Only a successful listing can tell us that the recipe is gone.
fn retained_recipe(name: &str, catalog: &Recipes) -> (HostSentence, HoverHelp) {
    let name = HostText::from_host(name);
    let label = HostSentence::new("retained-recipe").host(&name);
    let help = HostSentence::new("retained-recipe-help");
    match catalog {
        Recipes::Listed(_) => {
            (
                label.text(" (unavailable)"),
                HoverHelp::sentence(help.text("Recipe ").host(&name).text(
                    " is missing. Choose another recipe or create it in Settings → Recipes.",
                )),
            )
        }
        Recipes::Loading => (label, HoverHelp::tooltip(LOADING_RECIPES)),
        Recipes::Unreadable(error) => (
            label,
            HoverHelp::sentence(
                help.text("Couldn't load recipes: ")
                    .host(&HostText::from_host(error.as_str())),
            ),
        ),
    }
}

/// Build Recipe and Container host and include Runs on when authoring a template.
/// Ordinary Host and launch-only notes belong to the caller. Recipes and hosts arrive in display order. An option
/// already chosen remains visible even if the backing entry disappears.
///
/// A chosen New segment can outlive its last usable place. A press on it then sends no edit at all, so
/// `PlacementEdit::RunsOn(None)` always means Existing host was pressed, and neither caller has to tell the two apart.
pub(crate) fn build_placement_controls(
    mode: PlacementMode<'_>,
    target: Option<&LaunchTarget>,
    catalog: &Recipes,
    hosts: &[HostView],
    on_enter: Option<MainAction>,
    edit: impl Fn(PlacementEdit, &mut Window, &mut App) + Clone + 'static,
) -> PlacementControls {
    let recipes = catalog.listed();
    let authoring = matches!(&mode, PlacementMode::Authoring);
    let prefix = if authoring { "templates" } else { "launcher" };
    let container_hosts: Vec<_> = hosts
        .iter()
        .filter(|host| is_container_host(host))
        .map(|host| (host, container_reason(host)))
        .collect();
    let mut controls = PlacementControls::default();
    if authoring {
        let chosen = RunsOn::of(target);
        let mut group = RadioGroup::new(
            "templates-runs-on",
            "Runs on",
            HoverHelp::tooltip(
                "Run on an existing host, or create a new container or sandbox for each session.",
            ),
            Role::Group,
        )
        .option(RadioOption::new(
            "Existing host",
            HoverHelp::tooltip("Launch on one of your existing hosts"),
            RunsOn::ExistingHost,
        ));
        let mut entering = Vec::new();
        for (words, default_target) in environment_choices(mode, recipes, hosts) {
            let segment = RunsOn::New(words.0);
            if default_target.is_some() || chosen == segment {
                group = group.option(RadioOption::new(
                    words.segment(),
                    HoverHelp::tooltip(words.segment_help()),
                    segment,
                ));
                entering.push((segment, default_target));
            }
        }
        let edit = edit.clone();
        group = group
            .chosen(Some(chosen))
            .on_change(move |segment, window, cx| {
                let target = entering
                    .iter()
                    .find(|(offered, _)| offered == segment)
                    .and_then(|(_, target)| target.clone());
                if target.is_none() && *segment != RunsOn::ExistingHost {
                    return;
                }
                edit(PlacementEdit::RunsOn(target), window, cx);
            });
        controls.runs_on = Some(group);
    }
    let Some(target) = target else {
        return controls;
    };
    let words = ProviderUi(target.provider());
    // The closed control cuts a long label like a row of the list does, and the size after it goes first. Its help
    // then has to say all of it, as the row's does.
    let mut chosen_help = None;
    let mut options = Vec::with_capacity(recipes.len());
    for recipe in recipes {
        let (listing, refusal) = match mode {
            PlacementMode::Authoring => (None, words.base_refusal(recipe).map(Line::from)),
            PlacementMode::Launch { account, .. } => (
                words.recipe_listing(recipe),
                words
                    .recipe_refusal(recipe, account)
                    .map(|remedy| remedy.line()),
            ),
        };
        let id = format!("{prefix}-recipe-option");
        let mut label = recipe_words(id.clone(), recipe);
        if let Some(size) = listing.as_ref().and_then(|listing| listing.size.as_ref()) {
            label = label.text(format!(" · {size}"));
        }
        let has_size = listing
            .as_ref()
            .is_some_and(|listing| listing.size.is_some());
        let help = recipe_choice_help(&id, recipe, &label, has_size, refusal.as_ref(), RECIPE_HELP);
        if recipe.name == target.recipe() {
            // Sharing the row's element ids is safe, because only one tooltip shows at a time.
            chosen_help = Some(help.clone());
        }
        // The value is the name alone, so a label can change under a chosen recipe without touching the choice.
        let mut option = SelectOption::sentence(recipe.name.clone(), label, help);
        if let Some(listing) = listing {
            option = option.mark(listing.mark);
        }
        options.push(match refusal {
            Some(reason) => option.unavailable(reason),
            None => option,
        });
    }
    if options.is_empty() {
        options.push(empty_recipe_option(catalog));
    }
    let edit_recipe = edit.clone();
    let select = |help| Select::new(format!("{prefix}-recipe"), "Recipe", help, Role::ComboBox);
    let mut recipe = match chosen_help {
        Some(help) => select(help),
        None if target.recipe().is_empty() => select(HoverHelp::tooltip(RECIPE_HELP)),
        None => {
            let (label, help) = retained_recipe(target.recipe(), catalog);
            select(help.clone()).retained(label, help)
        }
    }
    .options(options)
    .placeholder("Choose a recipe");
    recipe = hear_picks(recipe, &mode, move |value, window, cx| {
        edit_recipe(PlacementEdit::Recipe(value.to_string()), window, cx);
    });
    if !target.recipe().is_empty() {
        recipe = recipe.chosen(target.recipe().to_owned());
    }
    if let Some(on_enter) = on_enter.clone() {
        recipe = recipe.on_enter(move |window, cx| on_enter(window, cx));
    }
    controls.recipe = Some(recipe.compact());

    if let Some(chosen) = target.place().container_host() {
        let words = "The host where Podman will create and run this container.";
        let help = HoverHelp::tooltip(words);
        let mut chosen_help = help.clone();
        let mut options = Vec::with_capacity(container_hosts.len());
        for (host, reason) in container_hosts {
            let mut label = HostSentence::new(format!("{prefix}-container-host-option"))
                .host(&display_name(host));
            if let (PlacementMode::Authoring, Some(reason)) = (&mode, &reason) {
                label = label.text(" · ").line(reason);
            }
            // The menu can truncate a probe's explanation. Keep the full reason in paragraph help (R-VVCRW).
            let option_help = match &reason {
                Some(reason) => HoverHelp::paragraphs([
                    HostSentence::new(format!("{prefix}-host-reason-{}", host.id))
                        .host(&display_name(host))
                        .text(" · ")
                        .line(reason),
                    HostSentence::new(format!("{prefix}-host-help-{}", host.id)).text(words),
                ]),
                None => help.clone(),
            };
            if authoring && host.id == chosen {
                chosen_help = option_help.clone();
            }
            let option = SelectOption::sentence(host.id.to_string(), label, option_help);
            options.push(match (&mode, reason) {
                (PlacementMode::Launch { .. }, Some(reason)) => option.unavailable(reason),
                _ => option,
            });
        }
        let mut host = Select::new(
            format!("{prefix}-container-host"),
            "Container host",
            chosen_help,
            Role::ComboBox,
        )
        .options(options)
        .chosen(chosen.to_string())
        .retained("Unavailable host", help);
        host = hear_picks(host, &mode, move |value, window, cx| {
            if let Ok(host) = value.parse() {
                edit(PlacementEdit::ContainerHost(host), window, cx);
            }
        });
        if let Some(on_enter) = on_enter {
            host = host.on_enter(move |window, cx| on_enter(window, cx));
        }
        controls.container_host = Some(host.compact());
    }
    controls
}

/// The compact Folder or Managed checkout choice, with their glyphs and words, as the launcher and the template
/// editor's destination both draw it (the old app's shared `DestinationTypeControl`), under `id`, with `chosen` chosen
/// and `help` as the group's hover help. It only reports a choice through `on_change`: what changing the kind does (the
/// launcher restores a folder draft; the editor keeps the destination's text) is each caller's own. Enter on it only
/// chooses, as the old control's did.
pub(crate) fn destination_choice(
    id: &'static str,
    chosen: DestinationKind,
    folder_discards: bool,
    help: HoverHelp,
    on_change: impl Fn(DestinationKind, &mut Window, &mut App) + 'static,
) -> RadioGroup<DestinationKind> {
    RadioGroup::new(id, "Destination type", help, Role::Group)
        .heading_segments()
        .option(
            RadioOption::new(
                "Folder",
                HoverHelp::tooltip("Start in an existing folder on this host"),
                DestinationKind::Folder,
            )
            .discards(folder_discards)
            .icon(Icon::Folder),
        )
        .option(
            RadioOption::new(
                "Managed checkout",
                HoverHelp::tooltip(
                    "Farhelm clones a repository into a new folder for this session",
                ),
                DestinationKind::Checkout,
            )
            .icon(Icon::Branch),
        )
        .chosen(Some(chosen))
        .on_change(move |kind, window, cx| on_change(*kind, window, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R-2D97P's default and the editor's (R-JWW47) are this one rule over different lists, so a slip here moves every
    /// new container to a machine the user did not expect. Specified: the last place wins while it is offered, wherever
    /// it stands in the list; one that is not offered gives way to the first offered, never to nothing; with no last
    /// place the first offered wins; the last place of another provider changes nothing; and with nothing offered there
    /// is no default, even with a last place.
    #[test]
    fn the_default_place_is_the_last_used_while_offered_else_the_first() {
        let host = Place::PodmanHost;
        let account = Place::TensorlakeAccount;
        let hosts = [host(1), host(2), host(3)];
        for (offered, last, expected) in [
            (&hosts[..], &[host(2)][..], Some(host(2))),
            (&hosts, &[host(9)], Some(host(1))),
            (&hosts, &[], Some(host(1))),
            (&hosts, &[account, host(3)], Some(host(3))),
            (&[account], &[host(2)], Some(account)),
            (&[], &[host(2)], None),
        ] {
            assert_eq!(
                default_place(offered, last),
                expected,
                "offered {offered:?}, last {last:?}"
            );
        }
    }
}
