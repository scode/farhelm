//! Settings → Checkouts: the explicitly saved default checkout folder and post-clone command (each a
//! [`super::CheckoutField`] of its own), and the Keep a checkout ready for faster launches switch.
//!
//! `CONTRACT/checkouts.md` (R-QRFJF, the Checkouts section). Ported from the old Settings dialog's Checkouts section
//! and its `CheckoutSpareSettings` (`checkout_spare.rs`) at reference commit `24bc0580`, with its words, its folder
//! note and its documentation link, except that the switch's help now says when each cached clone goes. The two fields
//! are views of their own ([`super::checkout_field`]); this module holds the section's words and the switch.
//!
//! The switch is helm configuration behind `/api/checkout-spare`, which the helm does not push, so it is a
//! [`Configured`] switch like Agent trust's, sharing their state, read, save, press guard and failure line
//! ([`super::configured`]):
//! the section reads it once, when it is first shown in an opening, and the switch is unavailable rather than shown off
//! until that read answers ("The read must succeed before the switch becomes editable", the old component's rule). A
//! flip saves at once through the operation store under [`crate::operations::OpKey::preferences`], shared with every
//! Settings save for the reason [`super::agent_trust`] gives. While it is in flight the switch shows the value being
//! saved; a done save becomes the value the section holds, and a refusal shows the value read before, with the helm's
//! reason under the switch. Nothing is retried or read back.

use farhelm_helm_client::{ApiPath, PathError};
use gpui::{App, Div, ParentElement as _, Role, Styled as _, Window, div, px};

use super::Refused;
use super::choices::{self, GROUP_GAP};
use super::configured::{self, Configured};
use crate::components::{Button, HoverHelp, Tier};
use crate::host_text::HostText;
use crate::operations::Command;

/// The default folder field's note, the old Settings dialog's.
pub(super) const FOLDER_NOTE: &str = "Used by hosts without their own folder, which you set in a host's settings. \
                                      ~ means each host's home folder. A missing folder is created on first use. \
                                      Changes affect new checkouts only. Save an empty field to clear the default.";

/// The switch's element id, which tests and the test bridge find it by.
pub(super) const SPARE_ID: &str = "settings-checkout-spare";
pub(super) const SPARE_LABEL: &str = "Keep a checkout ready for faster launches";
pub(super) const SPARE_TOOLTIP: &str = "Keep a cached copy of each repository per host so the next managed checkout \
                                       starts faster";
/// Its failure line's.
pub(super) const SPARE_ERROR_ID: &str = "settings-checkout-spare-error";
/// The documentation link's.
pub(super) const SPARE_DOCS_ID: &str = "settings-checkout-spare-docs";

/// The page the old help linked to for how a prepared checkout differs from a fresh clone.
const SPARE_DOCS: &str = "https://farhelm.io/docs/using/start-a-session/#prepared-checkouts";

/// The switch's help: what keeping a checkout ready costs, how it differs from a fresh clone, and which cached clone
/// goes when once the switch is off (R-A4C2C lists what it has to say).
pub(super) const SPARE_HELP: &str = "On by default. Keeps one cached clone per repository and host (using extra disk \
                          space), fetched in the background through your login shell without prompting for \
                          credentials. The next checkout updates that clone instead of cloning from scratch, so \
                          unchanged files keep older modification times and Git hooks and filters run ahead of time. \
                          Turning this off only affects future checkouts. Each repository's cached clone is discarded \
                          after the next checkout of that repository on the same host, or after 30 days unused.";

fn spare_path() -> Result<ApiPath, PathError> {
    ApiPath::api(&["checkout-spare"])
}

/// `PUT /api/checkout-spare` with `{enabled}`.
pub(super) fn spare_command(enabled: bool) -> Result<Command, PathError> {
    configured::enabled_command(spare_path(), enabled)
}

/// Read the switch's choice ([`configured::read_enabled`]).
pub(super) fn read_spare(
    cx: &mut App,
    on_read: impl FnOnce(Result<bool, HostText>, &mut App) + 'static,
) {
    configured::read_enabled(spare_path(), cx, on_read);
}

/// The switch with its help, the documentation link, its failure line and the line saying why a press sent nothing
/// (`refused`, [`choices::busy_line`]). `on_toggle` is what a toggle does.
///
/// The docs link has its own line so it can be focused independently of the switch and its summary.
pub(super) fn spare(
    spare: &Configured,
    focus: &gpui::FocusHandle,
    refused: &Refused,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let switch = spare
        .consent_switch(SPARE_ID, SPARE_LABEL, SPARE_TOOLTIP, on_toggle, window, cx)
        .content(super::card::switch_copy(SPARE_LABEL, SPARE_HELP, cx))
        .focus(focus);
    let link = Button::new(
        SPARE_DOCS_ID,
        "How cached checkouts differ from a fresh clone ↗",
        HoverHelp::tooltip("Open docs on how cached checkouts differ from a fresh clone"),
        Role::Link,
    )
    .tier(Tier::Link)
    .on_click(|_, _, cx| cx.open_url(SPARE_DOCS));
    let failure = configured::failure(
        SPARE_ERROR_ID,
        "Could not load or save the cached checkout setting: ".to_owned(),
        spare,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(px(GROUP_GAP))
        .min_w_0()
        .child(switch)
        // In a row of its own, so the link is as wide as its words rather than stretched across the column.
        .child(div().flex().child(link))
        .children(failure)
        .children(choices::busy_line(refused, SPARE_ID, cx))
}
