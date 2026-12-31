//! The window notice for a kept recording that has no bar on screen.
//!
//! A kept recording must never be somewhere the user can't see (R-3J7J9). Its bar shows it only while its session's
//! agent is on screen, so every other case needs this notice: another session or tab is open, a card stands in for the
//! agent, a new recording's pill has the bar's place, or the session is gone and nothing else could ever show the
//! recording again.
//!
//! The recordings, the session list, pending operations, Replace's YOLO question and what the pane draws decide
//! which notices to show and what they offer. [`Presenter`] works the whole set out again after any change, so no
//! event has to remember to post or withdraw one. The notice center still owns what is showing (R-48FS7).

use std::time::Duration;

use farhelm_proto::ui_channel::SessionRow;
use gpui::{
    App, Context, Entity, EntityId, ParentElement as _, SharedString, Styled as _, Subscription,
    Window, div, px,
};

use super::controller;
use super::files::{MISSING_AUDIO, Stopped};
use super::overlay::Refusal;
use super::recordings::{self, RecordingId, Waiting};
use crate::components::{Banner, Button, HoverHelp, Role};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText, Line};
use crate::local_state;
use crate::notices;
use crate::session::{self, ObservingCurrent};
use crate::session_list::{replace_yolo, selection};
use crate::session_pane::SessionPane;
use crate::terminal::set::forget_shown;

/// One notice, with everything it says and offers as it was when it was worked out. A press acts on the recording and
/// the session named here, never on whatever has taken their place since (R-G9KB0).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct KeptRecording {
    pub(crate) id: RecordingId,
    /// `None` for a session without a title.
    title: Option<HostText>,
    length: Duration,
    pub(crate) saved: bool,
    incomplete: bool,
    place: Place,
}

/// What can still be done with the recording, which depends on whether its session exists.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Place {
    /// Its session can show it, now or once its host is back.
    Session {
        key: String,
        /// Shown in the bar's own words.
        reason: Stopped,
        maybe_uploaded: bool,
        /// Whether opening the session's main tab would change anything. Behind a card it wouldn't.
        opens: bool,
    },
    /// Its session is gone. Only the open one can take the recording, if its agent is running.
    Gone { send_to: Option<Destination> },
}

/// The open session, by name, so that the user knows where the recording goes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Destination {
    pub key: String,
    pub title: HostText,
    /// Include this in notice equality so a lock or unlock updates the button in place.
    pub replacing: bool,
}

impl KeptRecording {
    /// One notice per set of buttons, for the picture that pins their layout: a session that can be opened, a session
    /// that is gone, and one that is gone while nothing can take its recording.
    #[cfg(test)]
    pub(crate) fn samples() -> [Self; 3] {
        let sample = |number, title: &str, saved, place| Self {
            id: RecordingId::sample(number),
            title: Some(HostText::from_host(title)),
            length: Duration::from_secs(42),
            saved,
            incomplete: false,
            place,
        };
        [
            sample(
                1,
                "fix login",
                true,
                Place::Session {
                    key: "a".into(),
                    reason: Stopped::Switched,
                    maybe_uploaded: false,
                    opens: true,
                },
            ),
            sample(
                2,
                "fix login",
                true,
                Place::Gone {
                    send_to: Some(Destination {
                        key: "b".into(),
                        replacing: false,
                        title: HostText::from_host("Clean up the documentation for the release"),
                    }),
                },
            ),
            sample(3, "fix login", false, Place::Gone { send_to: None }),
        ]
    }

    pub(crate) fn sentence(&self) -> HostSentence {
        let length = recordings::clock(self.length);
        let sentence = HostSentence::new(SharedString::from(format!("voice-notice-{}", self.id)));
        let named = |sentence: HostSentence| match &self.title {
            Some(title) => sentence.text(" \"").host(title).text("\""),
            None => sentence,
        };
        match &self.place {
            Place::Session {
                reason,
                maybe_uploaded,
                ..
            } => {
                let sentence = sentence.text("Voice recording");
                let sentence = match &self.title {
                    Some(_) => named(sentence.text(" for")),
                    None => sentence,
                };
                let kept = if self.saved {
                    "is saved on this computer."
                } else {
                    "is not saved and will be lost if Farhelm quits."
                };
                sentence
                    .text(format!(" ({length}) {kept} "))
                    .line(&Line::Sentence(
                        reason.sentence(*maybe_uploaded, self.incomplete),
                    ))
            }
            Place::Gone { send_to } => {
                let kept = if self.saved {
                    "is still saved on this computer."
                } else {
                    "is not saved and will be lost if Farhelm quits."
                };
                let sentence = match &self.title {
                    Some(_) => named(sentence.text("The session"))
                        .text(format!(" is gone. Its voice recording ({length}) {kept}")),
                    // With no name to go by, "the session" would read as the one on screen.
                    None => sentence.text(format!(
                        "The session for a voice recording ({length}) is gone. The recording {kept}"
                    )),
                };
                let sentence = if self.incomplete {
                    sentence.text(MISSING_AUDIO)
                } else {
                    sentence
                };
                // The disabled button isn't a Tab stop. Keep the explanation in the notice too.
                if send_to.as_ref().is_some_and(|target| target.replacing) {
                    sentence.text(" The open session's prompt box is read-only during Replace.")
                } else {
                    sentence
                }
            }
        }
    }
}

const SEND_TO_OPEN: &str = "Send to the open session";

/// Name the open session on the button that sends to it, so that the user knows where the recording goes. One without a
/// title has no name to put in quotes.
fn send_to(sentence: HostSentence, title: &HostText) -> HostSentence {
    if title.raw().is_empty() {
        return sentence.text(SEND_TO_OPEN);
    }
    sentence.text("Send to \"").host(title).text("\"")
}

/// Once the session is gone nothing else shows the recording, so the notice can't be hidden. On either notice,
/// the next recording can slide under the pointer between clicks. Guard the actions on the recording (R-6V6DF).
/// The main view supplies `hide` because it knows which save status the window showed before the press.
pub(crate) fn banner(
    kept: &KeptRecording,
    words: HostSentence,
    hide: impl Fn(&mut App) + 'static,
) -> Banner {
    let id = kept.id;
    let button = |action: &str, label: &'static str, help: &'static str| {
        Button::new(
            format!("voice-notice-{action}-{id}"),
            label,
            HoverHelp::tooltip(help),
            Role::Button,
        )
    };
    let discard = button("discard", "Discard", "Delete this recording permanently")
        .discards(true)
        .first_click_only(true)
        .on_click(move |_, _, cx| {
            recordings::discard(id, cx);
        });
    let banner = Banner::new(words).flush_wrapped_actions();
    match &kept.place {
        Place::Session { key, opens, .. } => {
            let banner = if *opens {
                let key = key.clone();
                banner.lead_action(
                    button(
                        "open",
                        "Open session",
                        "Open the session this recording belongs to",
                    )
                    .on_click(move |_, window, cx| open_main_tab(&key, window, cx)),
                )
            } else {
                banner
            };
            banner.lead_action(discard).separate_action().action(
                button(
                    "dismiss",
                    "Hide notice",
                    "Hide this notice and keep the recording in its session",
                )
                .on_click(move |_, _, cx| hide(cx)),
            )
        }
        Place::Gone {
            send_to: Some(target),
        } => {
            let Destination {
                key,
                title,
                replacing,
            } = target;
            let label = send_to(HostSentence::new("voice-notice-destination"), title);
            let help = if *replacing {
                HoverHelp::tooltip(Refusal::Replacing.help())
            } else {
                HoverHelp::sentence(
                    send_to(HostSentence::new("voice-notice-destination-help"), title)
                        .text(" as a voice prompt"),
                )
            };
            let expected = key.clone();
            // The key is part of the button's identity: a press that began on one session's button can't end on
            // another's.
            banner
                .lead_action(
                    Button::new(
                        format!("voice-notice-send-{key}-{id}"),
                        label.accessible_name(),
                        help,
                        Role::Button,
                    )
                    .first_click_only(true)
                    .disabled(*replacing)
                    .content(
                        div()
                            .max_w(px(240.))
                            .truncate()
                            .child(label.named_by_parent()),
                    )
                    .on_click(move |_, window, cx| {
                        controller::send_to_open(id, &expected, window, cx);
                    }),
                )
                .action(discard)
        }
        Place::Gone { send_to: None } => banner
            .lead_action(
                button(
                    "send",
                    SEND_TO_OPEN,
                    "Open a session with a running agent that accepts dictation",
                )
                .disabled(true),
            )
            .action(discard),
    }
}

/// Show the session's agent, where the recording's bar is, even if the session was last left on a shell tab.
///
/// Another session's tabs aren't mounted until after this press. They come back on the main tab because its remembered
/// shell tab is forgotten first, and choosing a session gives its terminal focus anyway (R-CAC7H).
fn open_main_tab(key: &str, window: &mut Window, cx: &mut App) {
    if local_state::selected(cx).as_deref() != Some(key) {
        forget_shown(key, cx);
        selection::switch_to(key, None, window, cx);
    } else if let Some((shown, set)) = controller::shown_set(cx)
        && shown == key
        && !set.read(cx).shows_main()
    {
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| set.choose(None, &mark, window, cx));
    }
}

/// Keeps the notices true for as long as the window lives. It lives beside the pane rather than in it, because what
/// the pane draws is only one of the things they depend on.
pub(crate) struct Presenter {
    _watching: Vec<Subscription>,
    _store: ObservingCurrent,
    /// The tabs on screen, followed because a tab switch changes what is drawn without the pane hearing of it.
    set: Option<(EntityId, Subscription)>,
    /// The UI session's voice controller, whose pill takes the bar's place. A reset replaces it.
    pill: Option<(EntityId, Subscription)>,
    /// Replace can lock or unlock the destination without changing the session list. Like the
    /// pill, this subscription has to follow the current UI session across resets.
    operations: Option<(EntityId, Subscription)>,
    /// Several of the watched things usually change in one go.
    pending: bool,
}

impl Presenter {
    pub(crate) fn new(pane: &Entity<SessionPane>, cx: &mut Context<Self>) -> Self {
        let mut watching = vec![
            cx.observe(pane, |this, _, cx| this.schedule(cx)),
            cx.observe_global::<local_state::LocalState>(|this, cx| this.schedule(cx)),
            // Cancelling the question from any surface restores Send without another operation.
            replace_yolo::observe(cx, Self::schedule),
        ];
        watching.extend(recordings::observe(cx, Self::schedule));
        Self {
            _watching: watching,
            _store: session::observe_current(cx, |this: &mut Self, cx| this.schedule(cx)),
            set: None,
            pill: None,
            operations: None,
            pending: false,
        }
    }

    /// Work it out after the current update. What is on screen can only be read from the pane and its tabs, and the
    /// change being reported may have come from the middle of theirs.
    fn schedule(&mut self, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.pending, true) {
            return;
        }
        let this = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = this.update(cx, |this, cx| this.refresh(cx));
        });
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.pending = false;
        let set = controller::shown_set(cx).map(|(_, set)| set);
        Self::follow(&mut self.set, set, cx);
        Self::follow(&mut self.pill, controller::current(cx), cx);
        Self::follow(&mut self.operations, session::current_operations(cx), cx);
        follow_sessions(cx);
        notices::show_recordings(wanted(cx), cx);
    }

    /// Observe `now` in place of what `followed` observed, unless it is the same entity.
    fn follow<T: 'static>(
        followed: &mut Option<(EntityId, Subscription)>,
        now: Option<Entity<T>>,
        cx: &mut Context<Self>,
    ) {
        if followed.as_ref().map(|(id, _)| *id) != now.as_ref().map(Entity::entity_id) {
            *followed = now.map(|now| {
                (
                    now.entity_id(),
                    cx.observe(&now, |this, _, cx| this.schedule(cx)),
                )
            });
        }
    }
}

/// Let each recording remember what the session list says about its session while it still says something: the name the
/// user would look for, and a proof that the session is gone, which a filter must not take back.
fn follow_sessions(cx: &mut App) {
    for recording in recordings::waiting(cx) {
        let title = session::current_store(cx).and_then(|store| {
            let store = store.read(cx);
            let row = store.collections().get::<SessionRow>(&recording.session)?;
            Some(row.info.title.clone())
        });
        // Each call notifies the presenter again, so make it only for a change.
        match title {
            Some(title) if title != recording.title || recording.gone => {
                recordings::session_listed(recording.id, &title, cx);
            }
            None if !recording.gone && session::proven_gone(&recording.session, cx) => {
                recordings::session_gone(recording.id, cx);
            }
            _ => {}
        }
    }
}

/// The notices the kept recordings need right now, in the order the recordings wait.
fn wanted(cx: &App) -> Vec<KeptRecording> {
    let waiting = recordings::waiting(cx);
    if waiting.is_empty() {
        return Vec::new();
    }
    let on_screen = controller::shows_kept(cx);
    waiting
        .into_iter()
        .filter_map(|recording| notice(recording, on_screen.as_deref(), cx))
        .collect()
}

fn notice(recording: Waiting, on_screen: Option<&str>, cx: &App) -> Option<KeptRecording> {
    let Waiting {
        id,
        incomplete,
        session: key,
        title,
        reason,
        maybe_uploaded,
        length,
        saved,
        dismissed,
        gone,
    } = recording;
    let place = if gone {
        // Even if the user dismissed the notice while the session still had a bar to come back to.
        Place::Gone {
            send_to: controller::open_agent(cx),
        }
    } else {
        // The bar counts every recording of its session, so the later ones are visible there too.
        if dismissed || on_screen == Some(key.as_str()) {
            return None;
        }
        Place::Session {
            opens: !controller::main_tab_open(&key, cx),
            reason,
            maybe_uploaded,
            key,
        }
    };
    Some(KeptRecording {
        id,
        incomplete,
        title: (!title.is_empty()).then(|| HostText::from_host(title)),
        length,
        saved,
        place,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host_text::tests::paints_isolated;

    /// A disabled Send is out of the Tab order. The notice itself must say why the
    /// running agent can't receive this recording, even if the user never hovers.
    #[test]
    fn a_locked_destination_explains_why_send_is_unavailable() {
        let mut kept = KeptRecording::samples()[1].clone();
        assert!(!kept.sentence().accessible_name().contains("Replace"));
        let Place::Gone {
            send_to: Some(target),
        } = &mut kept.place
        else {
            panic!("expected a gone recording with a destination");
        };
        target.replacing = true;
        assert!(
            kept.sentence()
                .accessible_name()
                .ends_with("The open session's prompt box is read-only during Replace.")
        );
    }

    /// A session's title can be empty, for the recording's own session and for the open one. Quotes around nothing, or
    /// "the session is gone" while another one is on screen, would leave the user guessing which session is meant.
    #[test]
    fn a_session_without_a_title_is_described_instead() {
        let mut kept = KeptRecording::samples()[1].clone();
        kept.title = None;
        assert_eq!(
            kept.sentence().accessible_name(),
            "The session for a voice recording (0:42) is gone. The recording is still saved on this computer."
        );
        kept.saved = false;
        assert_eq!(
            kept.sentence().accessible_name(),
            "The session for a voice recording (0:42) is gone. The recording is not saved and will be lost if \
             Farhelm quits."
        );
        let label = |title| send_to(HostSentence::new("test"), &HostText::from_host(title));
        assert_eq!(label("").accessible_name(), "Send to the open session");
        assert_eq!(label("docs").accessible_name(), "Send to \"docs\"");
    }

    /// A gone session has no bar and the notice omits the stop reason. A recovered gap still matters,
    /// even if the user continued and the new audio couldn't be saved either.
    #[test]
    fn a_gone_session_still_warns_about_missing_audio() {
        for mut kept in KeptRecording::samples().into_iter().skip(1) {
            assert!(!kept.sentence().accessible_name().contains("may be missing"));
            kept.incomplete = true;
            assert!(
                kept.sentence()
                    .accessible_name()
                    .ends_with("Part of the recording may be missing.")
            );
        }
    }

    /// A host's right-to-left error must not reorder the notice's own words, which say whether sending again may add a
    /// second copy (R-V21EK). The error reaches the notice through the bar's sentence, so flattening that on the way
    /// would lose the isolation without anything looking wrong in left-to-right text.
    #[test]
    fn a_hosts_error_stays_isolated_from_our_words() {
        let error = "\u{5d4}\u{5d3}\u{5d9}\u{5e1}\u{5e7} \u{5de}\u{5dc}\u{5d0}";
        let mut kept = KeptRecording::samples()[0].clone();
        kept.incomplete = true;
        kept.place = Place::Session {
            key: "a".into(),
            reason: Stopped::UploadUnclear(error.into()),
            maybe_uploaded: true,
            opens: true,
        };
        let sentence = kept.sentence();
        let drawn = sentence.drawn_text();
        assert!(paints_isolated(&drawn, error), "{drawn:?}");
        assert!(
            sentence
                .accessible_name()
                .contains("Part of the recording may be missing.")
        );
        assert!(
            sentence
                .accessible_name()
                .ends_with("so sending again may add a second copy.")
        );
    }
}
