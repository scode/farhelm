//! The hosts that keep a recipe from being deleted: which ones the app knows of before Delete, and every one of them
//! once the helm refuses a delete over them.
//!
//! R-M101V: a recipe is deleted only once no host uses it, and only the user deletes hosts. So the editor's part is to
//! say which hosts are in the way and where to find them, never to offer to remove them. Here's the TLDR of the two
//! lists:
//!
//! - **The preview** ([`preview`]) reads the pushed host list, so the user learns of the hosts before pressing Delete.
//!   It can lag: a host registered a moment ago, or one listed while the helm can't refresh the list, may be missing or
//!   already gone. It never decides anything. Delete stays available whatever it says, and the helm checks again.
//! - **The refusal** ([`InUse`]) is the helm's own list from the check that refused, complete even when the preview
//!   showed nothing. It keeps the hosts it was told about until the next save, delete or edit, so a host deleted since
//!   stays listed until the user tries again. When the editor closed before the refusal came, the recipe's row names
//!   them in one sentence instead ([`InUse::sentence`]).
//!
//! Both use the name on the row in the Hosts panel ([`identity::row_name`]) so the user can find it there. A
//! host the pushed list doesn't have yet falls back to the name the helm sent. Names can come from outside the app, so
//! they are drawn only through the host-text element.

use std::collections::HashMap;

use farhelm_proto::recipes::{RecipeHost, RecipeInUse};
use farhelm_proto::ui_channel::HostView;
use gpui::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, px,
};

use crate::components::{HoverHelp, ScrollBox};
use crate::host_text::{HostSentence, HostText};
use crate::hosts::identity;
use crate::operations::{HelmMarker, Refusal};
use crate::session;
use crate::settings::choices;
use crate::theme::metrics;

/// The most height a list of hosts takes before it scrolls: about four lines. In the footer this leaves room for the
/// refusal's sentence, wrapped onto a second line for a long recipe name, inside the dialog's own cap on what it pins
/// there. At the smallest window the two would otherwise scroll one inside the other.
const LIST_HEIGHT: f32 = 72.;

/// The heading over the preview, and its list's accessible name.
pub(super) const HEADING: &str = "Hosts using this recipe";

/// The preview's help: what the hosts mean for Delete, where they are, and that the list can lag.
const GUIDANCE: &str = "This recipe can't be deleted while a host uses it. Delete these hosts in the Hosts panel \
                        first. This list may take a moment to update after you add or delete a host.";

/// The hosts a refused delete named, in the helm's order.
pub(in crate::settings::recipes) struct InUse(Vec<RecipeHost>);

impl InUse {
    /// The hosts `refusal` lists, or `None` when it refused for another reason.
    ///
    /// The marker decides, not the words, which could quote anything. A marked body this build can't read is also
    /// `None`, and the caller shows the reply as it came rather than dropping the refusal.
    pub(super) fn of(refusal: &Refusal) -> Option<InUse> {
        if !refusal.has(HelmMarker::RecipeInUse) {
            return None;
        }
        match serde_json::from_str::<RecipeInUse>(refusal.words.raw()) {
            Ok(RecipeInUse { hosts }) => Some(InUse(hosts)),
            Err(error) => {
                tracing::debug!(?error, "a recipe-in-use refusal could not be read");
                None
            }
        }
    }

    /// A refusal over `hosts`, each an id and the name the helm sent, for the golden that pictures the list.
    #[cfg(test)]
    pub(super) fn for_golden(hosts: &[(i64, &str)]) -> InUse {
        InUse(
            hosts
                .iter()
                .map(|(id, name)| RecipeHost {
                    id: *id,
                    name: (*name).into(),
                })
                .collect(),
        )
    }

    /// Why the delete of `recipe` was refused and what to do about it, above the hosts themselves.
    pub(super) fn reason(&self, recipe: &str) -> String {
        match self.0.len() {
            1 => format!(
                "Recipe {recipe} can't be deleted because a host uses it. Delete that host in the Hosts panel, \
                 then try again."
            ),
            hosts => format!(
                "Recipe {recipe} can't be deleted because {hosts} hosts use it. Delete them in the Hosts panel, \
                 then try again."
            ),
        }
    }

    /// The hosts themselves, for the recipe's operation key to keep once no editor is left to list them.
    pub(super) fn into_hosts(self) -> Vec<RecipeHost> {
        self.0
    }

    /// The hosts a refusal left on the recipe's operation key ([`InUse::into_hosts`]).
    pub(in crate::settings::recipes) fn new(hosts: &[RecipeHost]) -> InUse {
        InUse(hosts.to_vec())
    }

    /// The refusal as one sentence that names every host, for the recipe's row, where the editor closed before the
    /// answer came. A row has no list to scroll, so the names run on.
    pub(in crate::settings::recipes) fn sentence(&self, recipe: &str, cx: &App) -> HostSentence {
        let (users, remedy) = match self.0.len() {
            1 => ("a host uses it", "Delete that host"),
            _ => ("hosts use it", "Delete them"),
        };
        let mut sentence = HostSentence::new("recipe-users-refusal")
            .text(format!("Recipe {recipe} wasn't deleted because {users}: "));
        for (index, (_, name)) in self.named(cx).into_iter().enumerate() {
            if index > 0 {
                sentence = sentence.text(", ");
            }
            sentence = sentence.line(&name.into());
        }
        sentence.text(format!(". {remedy} in the Hosts panel, then try again."))
    }

    /// The hosts in one list, for the editor's footer.
    pub(super) fn list(&self, cx: &App) -> AnyElement {
        list(
            "recipe-in-use",
            "Hosts that blocked this delete",
            "Every host that used this recipe when Delete was refused",
            self.named(cx),
        )
    }

    /// Each host's id and its name as Hosts shows it now, or the name the helm sent for one the pushed list lacks.
    fn named(&self, cx: &App) -> Vec<(i64, HostSentence)> {
        let mut shown: HashMap<i64, HostSentence> = session::current_store(cx)
            .map(|store| {
                let rows = store.read(cx).collections().ordered::<HostView>();
                rows.into_iter()
                    .filter(|row| self.0.iter().any(|host| host.id == row.id))
                    .map(|row| (row.id, identity::row_name(row)))
                    .collect()
            })
            .unwrap_or_default();
        self.0
            .iter()
            .map(|host| {
                let name = shown.remove(&host.id).unwrap_or_else(|| {
                    HostSentence::new("recipe-user-unlisted")
                        .host(&HostText::from_host(&*host.name))
                });
                (host.id, name)
            })
            .collect()
    }
}

/// The hosts the pushed list shows using `recipe`, in the order Hosts lists them. Empty before the first push.
///
/// This asks what the helm's check asks (R-5ZPB9): a host uses the recipe its environment was made from, whatever state
/// the host is in and whether or not a session owns it.
fn known(recipe: &str, cx: &App) -> Vec<(i64, HostSentence)> {
    let Some(store) = session::current_store(cx) else {
        return Vec::new();
    };
    store
        .read(cx)
        .collections()
        .ordered::<HostView>()
        .into_iter()
        .filter(|host| {
            host.environment
                .as_ref()
                .is_some_and(|environment| environment.target.recipe() == recipe)
        })
        .map(|host| (host.id, identity::row_name(host)))
        .collect()
}

/// What Delete's question adds when hosts are known to use `recipe`, or nothing.
pub(super) fn warning(recipe: &str, cx: &App) -> Option<String> {
    match known(recipe, cx).len() {
        0 => None,
        1 => Some(
            "A host uses it. Delete that host in the Hosts panel first, or this will be refused."
                .to_owned(),
        ),
        hosts => Some(format!(
            "{hosts} hosts use it. Delete them in the Hosts panel first, or this will be refused."
        )),
    }
}

/// The preview's contents for `recipe`, or `None` while no known host uses it.
pub(super) fn preview(recipe: &str, cx: &App) -> Option<gpui::Div> {
    let hosts = known(recipe, cx);
    (!hosts.is_empty()).then(|| {
        div()
            .flex()
            .flex_col()
            .gap(px(super::EDITOR_GAP))
            .child(list(
                "recipe-users",
                HEADING,
                "Hosts created from this recipe",
                hosts,
            ))
            .child(choices::help(GUIDANCE, cx))
    })
}

/// One host per line in a box that scrolls once there are more than fit, by keyboard too: the list is never cut short,
/// because each host left out is one the user would have to find by being refused again. `id` and `label` tell the
/// preview from the refusal: both can be on screen, naming the same host.
fn list(
    id: &'static str,
    label: &'static str,
    help: &'static str,
    hosts: Vec<(i64, HostSentence)>,
) -> AnyElement {
    let lines = hosts.into_iter().map(|(host, name)| {
        let line = SharedString::from(format!("{id}-{host}"));
        let selector = line.clone();
        div()
            .id(line.clone())
            .debug_selector(move || selector.to_string())
            .role(Role::ListItem)
            .aria_label(name.accessible_name())
            .min_w_0()
            .child(
                name.with_id(SharedString::from(format!("{line}-name")))
                    .named_by_parent(),
            )
    });
    ScrollBox::new(
        id,
        label,
        HoverHelp::tooltip(help),
        Role::Region,
        div()
            .id(SharedString::from(format!("{id}-list")))
            .role(Role::List)
            .aria_label(label)
            .flex()
            .flex_col()
            .text_size(metrics::TEXT_SM)
            .children(lines),
    )
    .max_height(px(LIST_HEIGHT))
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    /// One host is enough to block a delete, and "hosts use it" followed by a single name reads as a list cut short.
    /// Specified: the row's refusal over one host speaks of one host and "that host", in the terms [`InUse::reason`]
    /// uses for the footer.
    #[gpui::test]
    fn a_row_refusal_over_one_host_speaks_of_one_host(cx: &mut TestAppContext) {
        let refused = InUse::new(&[RecipeHost {
            id: 7,
            name: "gpu box".into(),
        }]);
        assert_eq!(
            cx.update(|cx| refused.sentence("rust-dev", cx).accessible_name())
                .to_string(),
            "Recipe rust-dev wasn't deleted because a host uses it: gpu box. Delete that host in the Hosts panel, \
             then try again."
        );
    }
}
