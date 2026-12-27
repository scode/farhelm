//! A new attachment tells us nothing about how much input reached the old one. Keep the warning
//! with the session until the user dismisses it, even if the terminal itself has long since closed.

use std::collections::HashMap;
use std::rc::Rc;

use farhelm_proto::ui_channel::SessionRow;
use gpui::{
    AnyElement, App, BorrowAppContext as _, Global, IntoElement as _, ParentElement as _, Role,
    Window,
};

use super::trust_band;
use crate::components::{Button, HoverHelp, Tier};
use crate::prompt::ActionFrame;
use crate::session::{self, PerSession};
use crate::session_list::delete;
use crate::terminal::attached::TerminalTarget;
use crate::theme;

/// A fresh allocation distinguishes two successive reports with identical wording. Keep only
/// the id and display name. In particular this owns neither the attachment lease nor any input.
pub(super) struct Warning {
    tab: Option<String>,
    label: String,
}

type Reports = HashMap<String, Vec<Rc<Warning>>>;

/// Like selection, this belongs to the window. The served session id includes the host entry.
#[derive(Default)]
pub(super) struct Warnings(PerSession<Reports>);
impl Global for Warnings {}

fn kept(cx: &App) -> Option<&Reports> {
    cx.try_global::<Warnings>()?.0.read(cx)
}

/// A report supersedes the last one for this terminal alone. A tab's number can change, so
/// identify it by id and remember the name it had when input failed.
pub(crate) fn report(target: &TerminalTarget, label: Option<&str>, cx: &mut App) {
    if gone(&target.session, cx) {
        return;
    }
    cx.update_default_global::<Warnings, _>(|warnings, cx| {
        let reports = warnings
            .0
            .current(cx)
            .entry(target.session.clone())
            .or_default();
        reports.retain(|old| old.tab != target.tab);
        reports.push(Rc::new(Warning {
            tab: target.tab.clone(),
            label: label.unwrap_or("the main terminal").to_owned(),
        }));
    });
}

/// Only the list or a successful command can establish removal. An evicted view, a closed
/// tab, or a filtered list that didn't ask for this session says nothing about it.
fn gone(key: &str, cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        let collections = store.read(cx).collections();
        collections.get::<SessionRow>(key).is_none()
            && (session::listing_proves_gone(collections, key)
                || delete::recorded_gone(key, cx)
                || delete::named_omission(cx) == Some(key))
    })
}

/// The store follower can otherwise skip a change concerning only hidden sessions.
pub(super) fn needs_pruning(cx: &App) -> bool {
    kept(cx).is_some_and(|all| all.keys().any(|key| gone(key, cx)))
}

/// Avoid waking the pane on every store push. Even an unchanged global update notifies it.
pub(super) fn prune(cx: &mut App) {
    if needs_pruning(cx) {
        cx.update_default_global::<Warnings, _>(|warnings, cx| {
            warnings.0.current(cx).retain(|key, _| !gone(key, cx));
        });
    }
}

/// Show the two most recent reports. Closed tabs can accumulate without bound,
/// and a list of all their names could push Dismiss out of the window.
/// Bind Dismiss to those exact reports so a new
/// failure between press and release survives, even on the same tab with the same wording.
pub(super) fn draw(
    frame: &mut ActionFrame<Vec<Rc<Warning>>>,
    key: &str,
    held: bool,
    window: &Window,
    cx: &App,
) -> Option<AnyElement> {
    let Some(reports) = kept(cx).and_then(|all| all.get(key)).filter(|_| !held) else {
        frame.clear();
        return None;
    };
    let hidden = reports.len().saturating_sub(2);
    let visible = &reports[hidden..];
    let names = match visible {
        [first, second] => format!("{} and {}", first.label, second.label),
        [only] => only.label.clone(),
        [] => unreachable!("dismissal removes empty entries"),
        _ => unreachable!("at most two reports are visible"),
    };
    let help = match hidden {
        0 => "Check before sending it again.".to_owned(),
        1 => "Check before sending it again. Dismiss to see one more warning.".to_owned(),
        _ => format!("Check before sending it again. Dismiss to see {hidden} more warnings."),
    };
    let shown = frame.capture_with(
        visible.to_vec(),
        (),
        |a, b| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| Rc::ptr_eq(x, y)),
        window,
    );
    let key = key.to_owned();
    let dismiss = Button::new(
        "terminal-input-warning-dismiss",
        "Dismiss",
        HoverHelp::tooltip("Dismiss this input warning").below(),
        Role::Button,
    )
    .tier(Tier::Neutral)
    .accessible_name("Dismiss terminal input warning")
    .keeps_focus_on_press()
    .first_click_only(true)
    .on_click(move |_, _, cx| {
        let Some(visible) = shown.shown_before_press(cx) else {
            return;
        };
        cx.update_default_global::<Warnings, _>(|warnings, cx| {
            let all = warnings.0.current(cx);
            if let Some(reports) = all.get_mut(&key) {
                reports.retain(|report| !visible.iter().any(|old| Rc::ptr_eq(old, report)));
                if reports.is_empty() {
                    all.remove(&key);
                }
            }
        });
    });
    let palette = theme::palette(cx);
    Some(
        trust_band::strip("terminal-input-warning", palette)
            .child(trust_band::copy(
                "terminal-input-warning-copy",
                &format!("Some input may be missing in {names}. "),
                &help,
                palette,
            ))
            .child(trust_band::action_row().child(dismiss))
            .into_any_element(),
    )
}
