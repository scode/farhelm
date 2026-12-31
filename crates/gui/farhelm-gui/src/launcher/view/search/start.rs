//! The launcher command field's empty list, and the shared viewport that shows typed results in its place.
//!
//! Keyboard selection belongs to the field. These rows never join the Tab order, and only a deliberate Down
//! takes Enter away from an empty field's main action. An empty-list highlight follows the setup or template
//! through store updates, so a replaced row cannot take Enter on someone else's behalf.

use farhelm_proto::RETIRED_CONTAINER_REASON;
use farhelm_proto::launcher::LaunchTemplate;
use farhelm_proto::session_requests::LaunchHistoryEntry;
use farhelm_proto::ui_channel::{HostStateView, HostView};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Context, Div, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::super::HostLabel;
use super::super::recents::{RecentRefusal, RecentSurface};
use super::{
    Drawn, Launcher, RETURN_KEY, Row, SetupSource, command_heading, command_pane_fits,
    draw_search_rows, status_line,
};
use crate::assets::{Icon, TERMINAL_FONT};
use crate::components::{
    HoverHelp, OptionRow, Role, Vertical, chips_and_words, command_glyph, command_row_content,
    key_chip, scroll_handle, warn_badge,
};
use crate::focus::{self, Mark};
use crate::harness;
use crate::host_text::{HostSentence, HostText};
use crate::launcher::draft::harness_label;
use crate::launcher::recents::{
    ALL_DEFAULTS, Choice, append_choices, destination_label, experimental_setup,
    explicit_before_permissions, permission_presentation, selection_summary, uses_guarded_default,
    wrapper_summary,
};
use crate::launcher::words::{EXPERIMENTAL_BADGE, EXPERIMENTAL_HINT};
use crate::templates::{rows, summary};
use crate::theme::{self, Palette, metrics};

/// Enough room for a setup's agent and path before they have to truncate.
pub(super) const PANE_WIDTH: f32 = 250.;

/// Keep the template's summary and shortcut together with its search-row identity.
#[allow(
    clippy::large_enum_variant,
    reason = "a few rows built per frame for the start column, never stored; boxing would only add allocations"
)]
enum StartRow {
    Recent(LaunchHistoryEntry, HostLabel),
    Template(rows::Row),
}

impl StartRow {
    /// Keep a host's setup tied to the offered installation even when the registry row keeps its id.
    fn key(&self, host: Option<&HostView>) -> SetupSource {
        match self {
            Self::Recent(entry, _) => SetupSource::recent(entry, host),
            Self::Template(row) => SetupSource::Template(row.name.clone()),
        }
    }

    /// The same choice that a query could offer, for the ordinary validation and application paths.
    fn result(&self) -> Row {
        match self {
            Self::Recent(entry, placement) => Row::Recent {
                entry: Box::new(entry.clone()),
                placement: placement.clone(),
            },
            Self::Template(row) => Row::Template(row.name.clone()),
        }
    }
}

impl Launcher {
    /// The empty field's choices, in display order. Keep an unavailable template catalog's words beside the rows.
    fn start_rows(&self, cx: &App) -> (Vec<StartRow>, Option<HostSentence>) {
        let mut result: Vec<_> = self
            .recent_rows(cx)
            .into_iter()
            .map(|(entry, placement)| StartRow::Recent(entry, placement))
            .collect();
        let unavailable = match rows::rows("", cx) {
            Ok(rows) => {
                result.extend(rows.into_iter().map(StartRow::Template));
                None
            }
            Err(reason) => Some(reason),
        };
        (result, unavailable)
    }

    /// From the field, only Down enters the list. Moving above its first row gives Enter back to Launch.
    pub(super) fn step_start_choice(&mut self, direction: Vertical, cx: &mut Context<Self>) {
        let (rows, _) = self.start_rows(cx);
        let host = self.chosen_host(cx);
        let from = self
            .search_box
            .start_highlight
            .as_ref()
            .and_then(|key| rows.iter().position(|row| row.key(host) == *key));
        let to = match (direction, from) {
            (Vertical::Down, None) => rows.first(),
            (Vertical::Down, Some(index)) => rows.get(index + 1).or_else(|| rows.get(index)),
            (Vertical::Up, Some(index)) => index.checked_sub(1).and_then(|i| rows.get(i)),
            (Vertical::Up, None) => None,
        };
        self.search_box.start_highlight = to.map(|row| row.key(host));
        cx.notify();
    }

    /// Resolve the presented choice before checking whether the save panel blocks it.
    /// A withdrawn choice consumes its Enter or click and explains
    /// the refusal before the old highlight disappears. Returns whether the choice was refused, with the reason shown. A
    /// key or click that is ignored without a word is not a refusal.
    pub(super) fn take_start_choice(
        &mut self,
        key: &SetupSource,
        keyboard: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.hook_save_holds_form(cx)
            || !command_pane_fits(window)
            || !self.search.text(cx).is_empty()
        {
            return false;
        }
        let (rows, _) = self.start_rows(cx);
        if let Some(row) = rows
            .iter()
            .find(|row| row.key(self.chosen_host(cx)) == *key)
        {
            self.take_start_row(row.result(), keyboard, window, cx)
        } else {
            self.refuse_stale_choice(None, window, cx);
            true
        }
    }

    /// An empty-list recent setup can submit after filling; a query result and a template only apply their choice.
    ///
    /// A row that cannot be used says why under the command field, as a typed result does. Both tabs draw that line,
    /// and a keyboard user has no hover help to read the reason from (R-0GZCQ). The highlight stays, so the reason and
    /// the row it is about are on screen together until the user types or moves on.
    ///
    /// Returns whether a start row was refused here, as [`Launcher::take_start_choice`] does. For a template it is false
    /// even if the ordinary path below refuses it, since nothing but the shown reason follows from that.
    fn take_start_row(
        &mut self,
        row: Row,
        keyboard: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Some(reason) = self.row_disabled(&row, cx) {
            self.search_box.refusal = Some(reason);
            cx.notify();
            return true;
        }
        let Row::Recent { entry, .. } = row else {
            self.take_search_row(row, window, cx);
            return false;
        };
        // This Enter launches too. Check before filling: the setup keeps the draft's initial prompt, which a template
        // may have set just now, unseen.
        if keyboard && !self.last_frame_shows_launch() {
            return false;
        }
        let mark = Mark::take(cx);
        let wake = self.search_box.recent_wake.current();
        let taken = self.take_recent(&entry, RecentSurface::CommandPane, window, cx);
        let refused = taken.is_err();
        match taken {
            Ok(()) => {
                self.search_box.refusal = None;
                self.close_search(window, cx);
                focus::focus_in_layer(&self.search.focus_handle(cx), &mark, window, cx);
                if keyboard {
                    // This Enter takes the presented recent row, which supplies its own destination.
                    self.press_at(
                        None,
                        wake.as_ref().and_then(|frame| frame.shown()),
                        Mark::take(cx),
                        window,
                        cx,
                    );
                }
            }
            Err(RecentRefusal::Retired) => {
                self.search_box.refusal = Some(
                    HostSentence::new("launcher-refusal-reason").text(RETIRED_CONTAINER_REASON),
                );
            }
            Err(RecentRefusal::Stale) => self.refuse_stale_choice(None, window, cx),
            Err(RecentRefusal::Held) => {}
        }
        cx.notify();
        refused
    }

    /// The left pane never has a Tab stop. Its scroll offset is independent of the form's and follows only a new
    /// keyboard highlight, so a wheel turn can reveal other choices without moving Enter's target.
    pub(in crate::launcher::view) fn command_pane(
        &mut self,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let weak = cx.weak_entity();
        let empty = self.search.text(cx).is_empty();
        let results = self.search_open(window, cx);
        // Reading further down the templates must not carry that offset into a different set of matches.
        let scroll_id = if results {
            "launcher-results-scroll"
        } else {
            "launcher-start-scroll"
        };
        let scroll = scroll_handle(scroll_id.into(), window, cx);
        let list = div()
            .id(if results {
                "launcher-search-results"
            } else {
                "launcher-recents"
            })
            .debug_selector(move || {
                if results {
                    "launcher-search-results"
                } else {
                    "launcher-recents"
                }
                .into()
            })
            .flex()
            .flex_col()
            .gap(px(3.))
            .p(px(10.))
            .text_size(metrics::TEXT_MD)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&scroll);
        let drawn = if results {
            draw_search_rows(self, list, &weak, window, cx)
        } else if empty {
            self.draw_start_rows(list, palette, cx)
        } else {
            Drawn {
                list,
                children: Vec::new(),
                highlighted: None,
                footer: None,
            }
        };
        if drawn.highlighted != self.search_box.pane_revealed {
            if let Some(child) = drawn.highlighted {
                scroll.scroll_to_item(child);
            }
            self.search_box.pane_revealed = drawn.highlighted;
        }
        // The row can be scrolled away without losing the keyboard highlight, and the
        // form's Launch button may still describe a new environment. In that case keep
        // the recent's own phase pinned in the pane, outside the abbreviated host name.
        let mut recent_phase = None;
        if empty
            && !results
            && drawn.highlighted.is_some()
            && let Some(SetupSource::Recent(Some(install), _)) = &self.search_box.start_highlight
            && let Some(host) = self.chosen_host(cx)
            && self.draft.existing_wake_provider(host).is_some()
        {
            let words = crate::hosts::identity::phase::host_words(host);
            self.search_box
                .recent_wake
                .capture((install.clone(), words), (), window);
            if self.draft.target.is_some() {
                recent_phase = Some(format!("Recent setup's host: {words}"));
            }
        } else {
            self.search_box.recent_wake.clear();
        }
        div()
            .id("launcher-command-pane")
            .debug_selector(|| "launcher-command-pane".into())
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(PANE_WIDTH))
            .min_h_0()
            .border_r_1()
            .border_color(theme::color(palette.border_dim))
            .bg(theme::color(palette.bg_1))
            .when(
                results || self.search_box.start_highlight.is_some(),
                |pane| {
                    pane.on_mouse_down_out(move |event, window, cx| {
                        let _ = weak.update(cx, |launcher, cx| {
                            if !launcher.search_box.list.contains_anchor(event.position) {
                                launcher.dismiss_command_pane(window, cx);
                            }
                        });
                    })
                },
            )
            .child(crate::layers::beside_edge(
                "launcher-command-pane-help-edge",
                window,
                cx,
            ))
            .child(drawn.list.children(drawn.children))
            .children(recent_phase.map(|label| {
                div()
                    .id("launcher-recent-phase")
                    .role(Role::Label)
                    .aria_label(label.clone())
                    .flex_none()
                    .text_size(metrics::TEXT_SM)
                    .p(px(8.))
                    .child(label)
            }))
            .children(drawn.footer)
            .into_any_element()
    }

    /// Draw the empty list from the live catalog and history, using the same row component as typed results.
    fn draw_start_rows(&self, list: Stateful<Div>, palette: &Palette, cx: &Context<Self>) -> Drawn {
        let (rows, unavailable) = self.start_rows(cx);
        let orphans = super::orphaned_agent_names(
            rows.iter().filter_map(|row| match row {
                StartRow::Recent(entry, _) => Some(&entry.selection),
                StartRow::Template(_) => None,
            }),
            self.store.read(cx).collections(),
        );
        let weak = cx.weak_entity();
        let mut children = Vec::new();
        let mut highlighted = None;
        let mut active_recent = None;
        if !rows.is_empty() {
            children.push(navigation_hint(palette));
        }
        let mut previous = None;
        let setup_held = self.hook_save_holds_form(cx);
        for row in &rows {
            let recent = matches!(row, StartRow::Recent(..));
            let taken = row.result();
            let refusal = self.row_disabled(&taken, cx);
            let disabled = refusal.is_some();
            if previous != Some(recent) {
                // A template's row is `launcher-template-<name>` with a name the user chose, so its section's title
                // must not start that way: a template named "heading" would share the title's id (R-VZ0AB).
                let (id, label) = if recent {
                    ("launcher-recent-heading", "Recent")
                } else {
                    ("launcher-templates-heading", "Templates")
                };
                children.push(command_heading(id, label, palette));
                previous = Some(recent);
            }
            let key = row.key(self.chosen_host(cx));
            let active = self.search_box.start_highlight.as_ref() == Some(&key);
            let selected = active || self.search_box.source.as_ref() == Some(&key);
            if active {
                highlighted = Some(children.len());
                if let StartRow::Recent(entry, _) = row {
                    active_recent = Some(entry);
                }
            }
            let (id, label, help, contents) = match row {
                StartRow::Recent(entry, placement) => {
                    let id = format!("launcher-recent-{}", super::recent_id(entry));
                    let collections = self.store.read(cx).collections();
                    let whole = selection_summary(
                        placement
                            .append_to(
                                HostSentence::new(format!("{id}-whole"))
                                    .host(&HostText::from_host(destination_label(entry)))
                                    .text(" · "),
                            )
                            .text(" · "),
                        &entry.selection,
                        collections,
                    );
                    let label = whole.accessible_name();
                    let help = super::recent_hover(
                        whole,
                        entry.selection.wrapper_prefix.is_some(),
                        crate::launcher::recents::experimental_setup(&entry.selection),
                        refusal,
                    );
                    (
                        id,
                        label,
                        help,
                        recent_choice(
                            entry,
                            placement,
                            self.chosen_host(cx),
                            "",
                            active && !disabled,
                            selected,
                            RETURN_KEY.into(),
                            palette,
                            collections,
                            &orphans,
                        ),
                    )
                }
                StartRow::Template(template) => {
                    let mark = template.mark.appearance(selected, palette);
                    let experimental = crate::launcher::search::experimental_template(
                        &template.name,
                        self.store.read(cx).collections(),
                    );
                    let (id, label, help, contents) = template_choice(
                        template,
                        mark,
                        experimental,
                        active && !disabled,
                        selected,
                        palette,
                    );
                    // A refusal comes first, then, for an experimental template, the sentence explaining its badge
                    // (R-4J7VJ), then the summary. The explanation is a paragraph of its own and comes before the
                    // summary because the summary's length is the template's to choose: a long wrapper prefix or
                    // prompt could fill a one-sentence tooltip's line limit, or even a paragraph tooltip's window-high
                    // card (R-AVV1M, R-VVCRW), before a sentence placed after it.
                    let help = if experimental {
                        let hint =
                            HostSentence::new("launcher-template-hint").text(EXPERIMENTAL_HINT);
                        HoverHelp::paragraphs(refusal.into_iter().chain([hint, help]))
                    } else if disabled && (template.marked || template.key.is_some()) {
                        // A held field can block applying a template here even when its shortcut works on the page.
                        HoverHelp::paragraphs(refusal.into_iter().chain([help]))
                    } else {
                        HoverHelp::sentence(refusal.unwrap_or(help))
                    };
                    (id, label, help, contents)
                }
            };
            let action = weak.clone();
            children.push(
                OptionRow::new(id, label, help, Role::ListBoxOption)
                    .compact()
                    .selected(selected)
                    .accessible_selection(active)
                    .disabled(disabled || setup_held)
                    .child(contents)
                    .on_click(move |_, window, cx| {
                        let _ = action.update(cx, |launcher, cx| {
                            launcher.take_start_choice(&key, false, window, cx);
                        });
                    })
                    .into_any_element(),
            );
        }
        if let Some(reason) = unavailable {
            children.push(status_line(
                "launcher-template-unavailable",
                reason.accessible_name(),
                palette.warn_bright,
                reason,
            ));
        }
        Drawn {
            list: list
                .role(Role::ListBox)
                .aria_label("Recent setups and templates"),
            children,
            highlighted,
            footer: self.recent_permission_footer(active_recent, palette, cx),
        }
    }

    /// Preserve the form's origin after manual edits. Reset clears it, and the next successful fill replaces it.
    pub(in crate::launcher::view) fn setup_source(&self, palette: &Palette) -> Option<AnyElement> {
        let label = HostSentence::new("launcher-provenance-label");
        let (label, icon) = match self.search_box.source.as_ref()? {
            SetupSource::Recent(..) => (label.text("From a recent setup"), Icon::Restart),
            SetupSource::Template(name) => (
                label
                    .text("From a template: ")
                    .host(&HostText::from_host(name.as_str())),
                Icon::Templates,
            ),
        };
        Some(
            div()
                .id("launcher-provenance")
                .debug_selector(|| "launcher-provenance".into())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(8.))
                .gap_y(px(4.))
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.fg_1))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .min_w_0()
                        .max_w_full()
                        .px(px(6.))
                        .py(px(2.))
                        .border_1()
                        .border_color(theme::color(palette.accent_edge))
                        .rounded(metrics::RADIUS_SM)
                        .text_color(theme::color(palette.accent))
                        .child(command_glyph(icon, palette.accent))
                        .child(div().min_w_0().truncate().child(label)),
                )
                .child("Change anything below before launching.")
                .into_any_element(),
        )
    }
}

/// Announce the keys beside the options. The caps are examples and never consume focus.
fn navigation_hint(palette: &Palette) -> AnyElement {
    chips_and_words([
        key_chip("↑", palette.fg_1, palette).into_any_element(),
        key_chip("↓", palette.fg_1, palette).into_any_element(),
        "to move,".into_any_element(),
        key_chip(RETURN_KEY, palette.fg_1, palette).into_any_element(),
        "to pick".into_any_element(),
    ])
    .id("launcher-command-navigation")
    .role(Role::Label)
    .aria_label("Up and Down to move, Enter to pick")
    .px(px(5.))
    .text_size(metrics::TEXT_SM)
    .text_color(theme::color(palette.fg_1))
    .into_any_element()
}

/// Use the session list's short destination spelling when it keeps the matching text. A query for the full
/// host name or the home prefix still needs the matching spelling. Hover help carries both full values.
fn compact_match(full: &str, compact: &str, query: &str) -> HostText {
    let query = query.to_ascii_lowercase();
    let loses_match = full.to_ascii_lowercase().contains(&query)
        && !compact.to_ascii_lowercase().contains(&query);
    HostText::from_host(if loses_match { full } else { compact })
}

/// A recent setup keeps its full destination and choices in hover help. Start a wrapper's details with its prefix,
/// since it can distinguish setups whose other visible choices are the same. A retired container still has an
/// activation handler to explain the refusal, so its highlight alone cannot advertise an Enter action.
#[allow(
    clippy::too_many_arguments,
    reason = "the row's drawn facts, shared by the start column and typed results, passed through once"
)]
fn recent_choice(
    entry: &LaunchHistoryEntry,
    placement: &HostLabel,
    host: Option<&HostView>,
    query: &str,
    active: bool,
    selected: bool,
    enter_cap: SharedString,
    palette: &Palette,
    collections: &farhelm_helm_client::Collections,
    orphans: &[&str],
) -> AnyElement {
    let selection = &entry.selection;
    let mark = harness::glyph(selection.harness);
    let (ink, quiet) = row_inks(selected, palette);
    let mark_ink = if selected {
        ink
    } else {
        harness::ink(mark, palette).unwrap_or(quiet)
    };
    let permission = permission_presentation(selection);
    // Abbreviating a host also drops its phase. Keep the full label if shortening would hide the match.
    let lower = query.to_ascii_lowercase();
    let short_host = host
        .filter(|_| entry.target.is_none())
        .map(crate::hosts::identity::short_name)
        .filter(|short| {
            short.raw().to_ascii_lowercase().contains(&lower) || !placement.matches_query(&lower)
        });
    let path = destination_label(entry);
    let folder = compact_match(&path, &crate::session_list::abbreviate_home(&path), query);
    // The row's name gives the whole setup, so none of the drawn lines is a label of its own.
    let destination = HostSentence::new("launcher-recent-destination").named_by_parent();
    let destination = match short_host {
        Some(short) => destination.mono(&short),
        None => placement.append_phase(destination.mono(&placement.name)),
    };
    let destination = destination.text(":").mono(&folder).underline_matches(query);
    // The wrapper first, then the explicit choices and a permission the row does not already badge on line 1. Each
    // value the user or host supplied is a host part of its own, isolated from the app's labels (R-V21EK, R-N9C6S).
    let mut choices: Vec<Choice> = wrapper_summary(selection).into_iter().collect();
    choices.extend(explicit_before_permissions(selection));
    if !selection.harness.is_shell()
        && permission.badge.is_none()
        && !uses_guarded_default(selection)
    {
        choices.push(Choice::permission(permission.word));
    }
    let details = HostSentence::new("launcher-recent-details").named_by_parent();
    let details = if choices.is_empty() && permission.badge.is_none() {
        details.text(ALL_DEFAULTS)
    } else {
        append_choices(details, &choices)
    }
    .underline_matches(query);
    // The title wraps rather than clips, so in a narrow pane an experimental agent's badge and a high-risk permission
    // chip (YOLO or Permissions: Custom) move to a second line instead of being cut off (R-X7A0R: the badge marks
    // every place the user chooses the agent).
    let title = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .child(super::recent_agent_words(
            HostSentence::new("launcher-recent-agent").named_by_parent(),
            selection,
            query,
            collections,
            orphans,
        ))
        .when(experimental_setup(selection), |line| {
            line.child(warn_badge(EXPERIMENTAL_BADGE, selected, palette))
        })
        .when_some(permission.badge, |line, badge| {
            // Give red its own background on the accent fill so the selected row keeps the warning.
            line.child(
                key_chip(badge, palette.danger, palette)
                    .when(selected, |chip| chip.bg(theme::color(palette.bg_0))),
            )
        });
    let destination = div()
        .truncate()
        .text_ellipsis_middle()
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(quiet))
        .font_family(TERMINAL_FONT)
        .child(destination);
    let details = div()
        .truncate()
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(quiet))
        .child(details);
    command_row_content(
        Some(launcher_row_mark(harness::icon(mark), mark_ink)),
        None,
        [title, destination, details].map(IntoElement::into_any_element),
    )
    .when(active && selection.container.is_none(), |row| {
        row.child(
            key_chip(enter_cap.clone(), ink, palette)
                .id("launcher-recent-enter")
                .role(Role::Label)
                .aria_label(enter_cap),
        )
    })
    .into_any_element()
}

/// Explain a result's effect where the group and name alone leave it unclear. The row keeps the same full accessible
/// name as the narrow popover. Host values pass through HostSentence even when a match is underlined.
///
/// `selected` is the highlighted row that Enter would take, which alone draws the Enter keycap; a refused row is never
/// that. `filled` is whether the row draws the accent fill, which a highlighted refused row still does. Everything
/// drawn on the fill follows it (the words, the mark and the experimental badge), because the resting inks are too
/// close to the fill to read.
#[expect(
    clippy::too_many_arguments,
    reason = "the row, how it is highlighted, and the launcher state its words come from, passed through once"
)]
pub(super) fn typed_choice(
    launcher: &Launcher,
    row: &Row,
    words: HostSentence,
    query: &str,
    selected: bool,
    filled: bool,
    palette: &Palette,
    orphans: &[&str],
    cx: &App,
) -> AnyElement {
    if let Row::Recent { entry, placement } = row {
        return recent_choice(
            entry,
            placement,
            launcher.chosen_host(cx),
            query,
            selected,
            filled,
            format!("{RETURN_KEY} Fill").into(),
            palette,
            launcher.store.read(cx).collections(),
            orphans,
        );
    }
    let (ink, quiet) = row_inks(filled, palette);
    let (title, detail, mark) = match row {
        Row::NewEnvironment(provider) => (
            words,
            None,
            Some((crate::environment_ui::ProviderUi(*provider).mark(), quiet)),
        ),
        Row::Host { id, label, .. } => {
            let connected = launcher
                .store
                .read(cx)
                .collections()
                .ordered::<HostView>()
                .into_iter()
                .any(|host| {
                    host.id == *id && matches!(host.state, HostStateView::Connected { .. })
                });
            (
                label.append_to(HostSentence::new("launcher-result-host")),
                Some(if connected {
                    "Connected · Switch host"
                } else {
                    "Switch host"
                }),
                Some((
                    if connected {
                        Icon::StatusRunning
                    } else {
                        Icon::HostCloud
                    },
                    quiet,
                )),
            )
        }
        Row::Harness(agent) => {
            let mark = harness::glyph(*agent);
            (
                HostSentence::new("launcher-result-harness").text(harness_label(*agent)),
                None,
                Some((
                    harness::icon(mark),
                    if filled {
                        ink
                    } else {
                        harness::ink(mark, palette).unwrap_or(quiet)
                    },
                )),
            )
        }
        Row::CustomAgent { .. } => {
            let mark = harness::glyph(farhelm_proto::LaunchHarness::Custom);
            (
                words,
                None,
                Some((
                    harness::icon(mark),
                    if filled {
                        ink
                    } else {
                        harness::ink(mark, palette).unwrap_or(quiet)
                    },
                )),
            )
        }
        Row::Folder(folder) => (
            HostSentence::new("launcher-result-folder").mono(&compact_match(
                folder,
                &crate::session_list::abbreviate_home(folder),
                query,
            )),
            Some("Recent folder · Start here"),
            Some((Icon::Folder, quiet)),
        ),
        Row::Template(name) => (
            HostSentence::new("launcher-result-template").host(&HostText::from_host(name.as_str())),
            Some("Apply this template"),
            Some(
                rows::TemplateMark::from_fields(
                    launcher
                        .store
                        .read(cx)
                        .collections()
                        .get::<LaunchTemplate>(name)
                        .map(|template| &template.fields),
                )
                .appearance(filled, palette),
            ),
        ),
        Row::Github(_) => (
            words,
            Some("Clone into a managed checkout"),
            Some((Icon::Folder, quiet)),
        ),
        Row::UsePath(_) => (words, None, Some((Icon::Folder, quiet))),
        Row::BrowsePath(_) => (
            words,
            Some("Open the folder browser"),
            Some((Icon::Folder, quiet)),
        ),
        _ => (words, None, None),
    };
    // Whichever arm chose it, the title repeats the result's own name.
    let title = title.named_by_parent();
    let title = match row {
        Row::Template(_) => title.underline_template_matches(query),
        _ => title.underline_matches(query),
    };
    let title = div().truncate().text_ellipsis_middle().child(title);
    // A result standing for an experimental integration (its agent type, a model of it, a template or past launch
    // that chooses it) carries the amber badge after its words, the same badge the narrow results draw
    // (`super::badged_wrapping`), so wide and narrow agree (R-X7A0R, R-W091R). The pane is narrow, and a highlighted row also
    // gives room to the Enter cap, so the badge wraps under the words rather than squeezing them: an ellipsis there
    // would cut the agent's own name and leave the badge warning about a name nobody can read.
    let title = if row.experimental(launcher.store.read(cx).collections()) {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .min_w_0()
            .child(title.min_w_0())
            .child(warn_badge(EXPERIMENTAL_BADGE, filled, palette))
            .into_any_element()
    } else {
        title.into_any_element()
    };
    let detail = detail.map(|detail| {
        div()
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(quiet))
            .child(detail)
            .into_any_element()
    });
    command_row_content(
        mark.map(|(icon, ink)| launcher_row_mark(icon, ink)),
        None,
        std::iter::once(title).chain(detail),
    )
    .when(selected, |row| {
        row.child(key_chip(RETURN_KEY, ink, palette))
    })
    .into_any_element()
}

/// A template's summary and shortcut as in the catalog. Its quick-launch bolt sits beside the shortcut.
fn template_choice(
    template: &rows::Row,
    (icon, mark): (Icon, theme::Token),
    experimental: bool,
    active: bool,
    selected: bool,
    palette: &Palette,
) -> (String, SharedString, HostSentence, AnyElement) {
    let id = format!("launcher-template-{}", template.name);
    let name = HostText::from_host(template.name.as_str());
    let title = HostSentence::new("launcher-template-title")
        .host(&name)
        .named_by_parent();
    let mut label = HostSentence::new("launcher-start-template-label")
        .text("Template: ")
        .host(&name);
    // A long wrapper prefix can use up all eight lines of short help (R-AVV1M). Put the shortcuts first.
    let chord = template.key.map(crate::templates::number_key_name);
    if let Some(key) = &chord {
        label = label.text(format!(" · {key}"));
    }
    if template.marked {
        label = label.text(" · Quick launch");
    }
    let (ink, quiet) = row_inks(selected, palette);
    let help = template
        .summary
        .iter()
        .fold(label.clone().text(" · "), |sentence, part| match part {
            summary::Part::Words(words) => sentence.text(words.clone()),
            summary::Part::Host(value) => sentence.host(&HostText::from_host(value.as_str())),
            summary::Part::Mono(value) => sentence.mono(&HostText::from_host(value.as_str())),
        });
    // A template whose summary names an experimental integration as its agent carries the amber badge beside its
    // name and says so in its accessible name, as a recent setup of that agent does (R-X7A0R, R-4J7VJ); the caller
    // adds the hover sentence explaining it. The summary itself is the template editor's, shared with the Templates
    // list, and stays as it is.
    let label = if experimental {
        label.text(format!(" · {EXPERIMENTAL_BADGE}"))
    } else {
        label
    };
    // In the 250 px start pane, a Linux number chord and the Enter chip together can leave less
    // space than the badge alone needs. Keep the shortcuts together under the summary in that
    // case, even before highlighting, so moving the highlight doesn't move the next row.
    let separate = experimental && chord.is_some();
    let shortcuts = div()
        .flex()
        .items_center()
        .gap(px(7.))
        .when(template.marked, |row| {
            row.child(command_glyph(
                Icon::BoltFilled,
                if selected { ink } else { palette.warn_bright },
            ))
        })
        .when_some(chord, |row, key| row.child(key_chip(key, quiet, palette)));
    let mut lines = vec![
        if experimental {
            super::badged(title, true, selected, palette)
        } else {
            div().truncate().child(title).into_any_element()
        },
        summary::line("launcher-template-summary", &template.summary)
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(quiet))
            .into_any_element(),
    ];
    let trailing = if separate {
        lines.push(shortcuts.into_any_element());
        None
    } else if template.marked || template.key.is_some() {
        Some(shortcuts.flex_none())
    } else {
        None
    };
    let contents = command_row_content(Some(launcher_row_mark(icon, mark)), None, lines)
        .children(trailing)
        .when(active, |row| row.child(key_chip(RETURN_KEY, ink, palette)));
    (
        id,
        label.accessible_name(),
        help,
        contents.into_any_element(),
    )
}

/// Selected rows use the same inverse inks as the rest of the command pane.
fn row_inks(selected: bool, palette: &Palette) -> (theme::Token, theme::Token) {
    if selected {
        (palette.on_fill, palette.on_accent_dim)
    } else {
        (palette.fg_0, palette.fg_1)
    }
}

/// Align the launcher's leading mark with the first line even when a result has several lines of details.
fn launcher_row_mark(icon: Icon, ink: theme::Token) -> Div {
    div().mt(px(2.)).child(command_glyph(icon, ink))
}
