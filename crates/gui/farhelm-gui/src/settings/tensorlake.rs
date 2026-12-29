//! Settings → Tensorlake: the helm's Tensorlake account, for hosts and sessions that are Tensorlake sandboxes.
//!
//! `CONTRACT/tensorlake-hosts.md` (the Tensorlake section of Settings, R-DA67P to R-V9CHH);
//! `crates/farhelm-helm/src/tensorlake/CONTRACT.md`. Ported from the old app's `TensorlakeSettings`
//! (`tensorlake_settings.rs`) and its look from the `.tensorlake-experimental`, `.host-settings-section` and
//! `.host-settings-section-title` rules in `app.css`, all at reference commit `24bc0580`, with the old words. Here's
//! the TLDR of its rules:
//!
//! - **The warning comes first, always.** The maintainer's EXPERIMENTAL warning heads the section, above the API key
//!   every Tensorlake user has to set up, so nobody starts without seeing it, and it is drawn whether or not the
//!   account read answers (R-DA67P: it is "shown whether or not its settings load"). Its words are the maintainer's,
//!   reproduced exactly (2026-11-04); change them only on their say.
//! - **The key form is the shared one.** The section draws its own copy of the Tensorlake API key form over the
//!   opening's account ([`super::tensorlake_key`]), so a Save or Clear here shows in Credentials at once and each keeps
//!   its own typed key.
//! - **The create-without-asking switch shows only what the helm stored.** It can authorize billed sandboxes without a
//!   question, so, as in the old section, it never shows a choice the helm has not acknowledged (R-TCJM8: it "saves
//!   only on helm acknowledgement" and "shows only the stored choice"): during its save it keeps showing the
//!   stored choice, a done save's answer becomes the account's, and a refusal leaves the stored choice with the helm's
//!   words under the switch. It is unavailable until the account read answers, and stays so after a failed read until
//!   Retry loading answers, since an off switch drawn then would be a guess. Its save names only its own field, under
//!   the preference row's key like every other Settings save ([`super::agent_trust`] has the reasoning). Because the
//!   switch keeps the old choice until the answer, a second Space right as a turn-off is acknowledged would otherwise
//!   turn billed creation back on, so a press acts only on a choice that has been on screen
//!   ([`configured::presented_switch`]).
//!
//! - **The SSH key group and Sandboxes not on this helm are views of their own** ([`super::tensorlake_ssh_key`],
//!   [`super::tensorlake_sandboxes`]), in the old order between the key form and "Creating sandboxes", over the same
//!   account.

use farhelm_proto::tensorlake::SaveSettings;
use gpui::{
    AnyWindowHandle, App, AppContext as _, Context, Div, Entity, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, px,
};

use super::choices::{self, GROUP_GAP};
use super::tensorlake_key::{self, TensorlakeAccount, TensorlakeKey};
use super::tensorlake_sandboxes::Sandboxes;
use super::tensorlake_ssh_key::SshKey;
use super::{Refused, card, configured};
use crate::drafts::{self, Draft};
use crate::host_text::HostSentence;
use crate::layers::LayerId;
use crate::operations::{OpKey, Outcome};
use crate::theme::{self, metrics};

/// The maintainer's warning at the top of the section, word for word (see the module docs).
pub(super) const EXPERIMENTAL_WARNING: &str = "EXPERIMENTAL: Tensorlake support is currently early and experimental. \
                                               User experience is not yet reasonable. Expect rough edges. Things will \
                                               change randomly between releases. Try at your own risk. You are \
                                               responsible for making sure sandboxes are not running and billing you \
                                               when you don't want them to.";

/// The warning's accessible name, the old note's `aria-label`.
pub(super) const EXPERIMENTAL_NAME: &str = "Tensorlake support is experimental";

/// The help under the warning, the old words.
pub(super) const INTRO: &str = "Tensorlake sandboxes are cloud machines Farhelm can create and use as hosts. Farhelm creates them \
                     in the Tensorlake project your API key belongs to.";

/// The switch's element id; its failure line is `-error` after it.
pub(super) const ASK_ID: &str = "tensorlake-create-without-asking";
const ASK_ERROR_ID: &str = "tensorlake-create-without-asking-error";
pub(super) const ASK_LABEL: &str = "Create Tensorlake sandboxes without asking";
pub(super) const ASK_TOOLTIP: &str =
    "Skip the billing confirmation when creating a Tensorlake sandbox";
pub(super) const ASK_HELP: &str = "Adding a Tensorlake host or starting a sandbox session creates a sandbox that bills \
                        while running, so Farhelm asks first. Turn this on to skip that prompt. \"Set up new hosts \
                        without asking\" under Hosts doesn't affect this.";

/// Explain both timers here so the user knows which one Settings changes (R-AM9XZ).
pub(super) const USAGE_CREDITS_NOTE: &str = "While Farhelm is connected, it suspends idle sandboxes after 30 minutes \
    by default. You can change the delay or turn auto-suspend off in Settings → Hosts. After Farhelm disconnects, \
    Tensorlake suspends idle sandbox sessions after 30 minutes and idle Tensorlake hosts on Usage Credits after \
    24 hours. Resume picks up where you left off. Snapshot storage still bills while suspended.";

/// `.tensorlake-experimental`: its padding (top and bottom, then the sides), its text size and its line (1.45 of
/// 15 pixels), and the room under it.
const WARNING_PAD: (f32, f32) = (14., 16.);
const WARNING_TEXT: f32 = 15.;
const WARNING_LINE_HEIGHT: f32 = 21.75;
const WARNING_MARGIN: f32 = 14.;

/// The space between the warning, introduction and groups.
const PART_GAP: f32 = 14.;

/// The switch's request: its own field and nothing else, so it cannot undo a key another form saved.
fn ask_save(create_without_asking: bool) -> SaveSettings {
    SaveSettings {
        create_without_asking: Some(create_without_asking),
        ..SaveSettings::default()
    }
}

/// The Tensorlake section, a view of its own that Settings makes the first time Tensorlake shows in an opening and
/// keeps until the dialog closes, so its key form's typed key and its switch's failure survive section switches.
pub(super) struct Tensorlake {
    ask_focus: gpui::FocusHandle,
    account: Entity<TensorlakeAccount>,
    /// The section's copy of the API key form.
    key: Entity<TensorlakeKey>,
    /// The SSH key group, under the key form.
    ssh_key: Entity<SshKey>,
    /// Sandboxes not on this helm, under the SSH key group.
    sandboxes: Entity<Sandboxes>,
    /// The switch's save: whether it is in flight, and the helm's words for the last refusal. Its value is the choice
    /// being saved, which the switch never shows (see the module docs).
    ask: Draft<bool>,
    /// Whether the switch's last press sent nothing because another Settings save held the key ([`Refused`]).
    refused: Refused,
    /// Only its close continuation is used: a close waiting on the switch's save resumes from its completion.
    pub(super) save_receipt: super::editing::SaveReceipt,
    /// Redraws the section when the account changes: the read, a retry, or a save from either key form.
    _account: Subscription,
}

impl Tensorlake {
    /// The section over `account`, the opening's, with `key` as its key form, drawn in `window`. `surface` is the
    /// dialog it is in, for the leftover list's focus ([`super::choices::RefreshFocus`]).
    pub(super) fn new(
        account: Entity<TensorlakeAccount>,
        key: Entity<TensorlakeKey>,
        surface: Option<(AnyWindowHandle, LayerId)>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let observing = cx.observe(&account, |_, _, cx| cx.notify());
        let ssh_key = cx.new(|cx| SshKey::new(account.clone(), window, cx));
        let sandboxes = cx.new(|cx| Sandboxes::new(account.clone(), surface, cx));
        Tensorlake {
            ask_focus: cx.focus_handle().tab_stop(true),
            account,
            key,
            ssh_key,
            sandboxes,
            ask: Draft::load(false),
            refused: Refused::default(),
            save_receipt: super::editing::SaveReceipt::default(),
            _account: observing,
        }
    }

    /// The section's key form, whose masked field can take focus from a search result.
    pub(super) fn key(&self) -> Entity<TensorlakeKey> {
        self.key.clone()
    }

    /// Whether the leftover sandbox list has a Delete question open or a Delete out
    /// ([`Sandboxes::delete_active`]).
    pub(super) fn leftover_delete_active(&self, cx: &App) -> bool {
        self.sandboxes.read(cx).delete_active(cx)
    }

    /// The stored create-without-asking choice, as the helm last said; `None` until the account read answers.
    fn stored(&self, cx: &App) -> Option<bool> {
        self.account
            .read(cx)
            .settings()
            .map(|settings| settings.create_without_asking)
    }

    /// The switch has a position only after the account read makes it available.
    pub(super) fn search_focus(&self, cx: &App) -> Option<gpui::FocusHandle> {
        self.stored(cx).map(|_| self.ask_focus.clone())
    }

    /// Create SSH key's focus handle, while the SSH key group draws it.
    pub(super) fn create_ssh_key_focus(&self, cx: &App) -> Option<gpui::FocusHandle> {
        self.ssh_key.read(cx).create_focus(cx)
    }

    /// The account read determines which actions these two groups draw.
    pub(super) fn ssh_focus(&self, cx: &App) -> Option<gpui::FocusHandle> {
        self.ssh_key.read(cx).search_focus(cx)
    }

    pub(super) fn sandboxes_focus(&self, cx: &App) -> Option<gpui::FocusHandle> {
        self.sandboxes.read(cx).search_focus()
    }

    /// Whether the switch's save is out, which holds a close ([`super::SettingsDialog::forms_busy`]).
    pub(super) fn holds_close(&self) -> bool {
        self.ask.is_saving()
    }

    /// The user turned the switch to `on`: save it (the module docs). Does nothing until the account is known, when
    /// the switch is drawn unavailable. A press during the switch's own save, or while another Settings save holds the
    /// key, sends nothing and says so under the switch.
    fn toggle(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.stored(cx).is_none() {
            return;
        }
        if !self.ask.edit(on) {
            self.refused.refuse(ASK_ID);
            cx.notify();
            return;
        }
        let account = self.account.clone();
        let started = drafts::save(
            self,
            |section: &mut Self| &mut section.ask,
            &OpKey::preferences(),
            |on| tensorlake_key::save_command(&ask_save(*on)),
            cx,
            move |section, settled, cx| {
                if let Outcome::Done(body) = &settled.outcome {
                    let body = body.clone();
                    account.update(cx, |account, cx| account.acknowledged(body, cx));
                }
                let refused = matches!(settled.outcome, Outcome::Refused(_));
                section.save_receipt.settled_other(refused, cx);
            },
        );
        self.refused.record(ASK_ID, &started);
        if let Err(not_started) = started {
            tracing::debug!(
                on,
                ?not_started,
                "Tensorlake create-without-asking not saved"
            );
        }
        cx.notify();
    }

    /// The maintainer's warning: the danger fill with its stronger edge and the on-fill ink, bold
    /// (`.tensorlake-experimental`).
    fn warning(cx: &App) -> gpui::Stateful<Div> {
        let palette = theme::palette(cx);
        div()
            .id("tensorlake-experimental")
            .debug_selector(|| "tensorlake-experimental".to_owned())
            .role(Role::Note)
            .aria_label(EXPERIMENTAL_NAME)
            .mb(px(WARNING_MARGIN))
            .py(px(WARNING_PAD.0))
            .px(px(WARNING_PAD.1))
            .rounded(metrics::RADIUS_LG)
            .border_2()
            .border_color(theme::color(palette.danger_strong))
            .bg(theme::color(palette.danger_bg))
            .text_color(theme::color(palette.on_fill))
            .text_size(px(WARNING_TEXT))
            .line_height(px(WARNING_LINE_HEIGHT))
            .font_weight(FontWeight::BOLD)
            .child(EXPERIMENTAL_WARNING)
    }

    /// Let the creation switch own its help and outcomes, with the Usage Credits paragraph below the card.
    fn creating(&self, window: &mut Window, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let stored = self.stored(cx);
        let weak = cx.weak_entity();
        let switch = configured::presented_switch(
            ASK_ID,
            ASK_LABEL,
            ASK_TOOLTIP,
            stored,
            move |on, _, cx| {
                let _ = weak.update(cx, |section, cx| section.toggle(on, cx));
            },
            window,
            cx,
        )
        .focus(&self.ask_focus)
        .disabled(stored.is_none());
        // The old line was the helm's words alone, with none of the app's before them.
        let failure = self.ask.refusal().map(|reason| {
            choices::host_failure_line(
                ASK_ERROR_ID,
                HostSentence::new(ASK_ERROR_ID).host(reason),
                cx,
            )
        });
        let group = div()
            .flex()
            .flex_col()
            .gap(px(GROUP_GAP))
            .min_w_0()
            .child(card::switch_group(ASK_ID, switch, ASK_HELP, cx))
            .children(failure)
            .children(choices::busy_line(&self.refused, ASK_ID, cx));
        div()
            .id("tensorlake-creating")
            .role(Role::Region)
            .aria_label("Creating sandboxes")
            .flex()
            .flex_col()
            .gap(px(8.))
            .min_w_0()
            .child(
                card::heading("Creating sandboxes", None, None, cx)
                    .id("tensorlake-creating-heading")
                    .role(Role::Heading)
                    .aria_label("Creating sandboxes"),
            )
            .child(card::rows([group], cx))
            .child(
                choices::help(USAGE_CREDITS_NOTE, cx)
                    .id("tensorlake-usage-note")
                    .role(Role::Label)
                    .aria_label(USAGE_CREDITS_NOTE),
            )
    }
}

impl Render for Tensorlake {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("tensorlake")
            .role(Role::Region)
            .aria_label(SharedString::from("Tensorlake"))
            .flex()
            .flex_col()
            .gap(px(PART_GAP))
            .w_full()
            .min_w_0()
            .child(Self::warning(cx))
            .child(choices::help(INTRO, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(card::heading("API key", None, None, cx))
                    .child(card::rows([self.key.clone()], cx)),
            )
            .child(self.ssh_key.clone())
            .child(self.sandboxes.clone())
            .child(self.creating(window, cx))
    }
}
