//! The slash-command menu: what typing `/` at the start of a one-line prompt offers, and what each command does
//! (R-QHC43, R-51AQN).
//!
//! The draft carries its meaning ([`DraftKind`]). The editor can show the same `/clear`
//! for a built-in, an agent command and a recalled message. Only the first may clear
//! the conversation. Picking a row records it even when the draft is still a fragment.
//!
//! An [`Opening`] keeps the commands and choices the agent offered when the menu
//! opened, including the marks for the reported and selected values. Typing filters those rows.
//! A withdrawal can refuse a command at the point of use ([`Slash::target`]), but can't change
//! which row Enter would run.
//!
//! A click is held to what was shown more strictly, since it goes by place: it runs a row only if the rows have not
//! moved, nor the menu been hidden, in any frame drawn since the one on screen ([`Slash::press`],
//! [`MenuFrames::placement`]).
//!
//! ## What a command does
//!
//! A row the user runs (Enter, a click) becomes a [`Run`]. Farhelm's `/clear` asks the supervisor for a new
//! conversation, or is refused while anything runs or waits (R-QHC43). `/model` and `/effort` either fill the editor so
//! the menu drills down to the choices or, on a choice, set the advertised option. An agent's own command is a prompt.
//! Only typed drafts are parsed as built-ins ([`typed`]). Once a message has gone to the agent,
//! it comes back as a message ([`message`]), whatever commands the agent advertises now.
//!
//! ## Whose command a row is
//!
//! A command row is either Farhelm's own (a built-in, which Farhelm runs) or the agent's (which goes to the agent as a
//! prompt), and an agent may advertise a command with a built-in's name and even its description, so the row's words
//! alone cannot say which is which (R-QHC43). Every command row therefore shows its origin ([`Origin`]) three ways: a
//! leading mark (Farhelm's own, or the session's harness mark, [`AgentOrigin`]), a pill naming Farhelm or the agent
//! that stays whole however much of a long description the menu cuts, and its accessible name opening with the same
//! name. Quiet section headers above each run of rows say it once more. The origin is the row's kind, never anything
//! the agent wrote: the agent's name and mark come from the session's launch through [`crate::harness`] (R-48XTJ).
//!
//! Precedence on a shared name comes from how the rows are read, not how they are drawn: [`Catalog`] lists the
//! built-ins first, so a built-in is the default highlight on a typed name ([`default_highlight`]), and [`typed`] runs
//! the built-in for the name with the menu closed. The agent's row of that name runs only when the user picks it
//! explicitly (the arrows, a click or Tab).
//!
//! Section headers sit among the list's children, so a row's place in the list is not its index among the rows: the
//! scroll and the frame record count [`child_indexes`]. Scrolling brings the highlighted row,
//! not its header, into view, so in a list long enough to scroll, a highlight that wraps to `/model` or moves up into
//! the agent's first row leaves that section's header just above the view. The row's own mark and pill still say
//! whose it is. Scrolling to the header instead would need to know the direction of travel, and could not, in a menu
//! capped to one row's height, leave the row itself wholly in view, which Enter on the default requires.
//!
//! ## Where it is drawn
//!
//! The menu is the layer manager's never-focus popover (`layers::Popover::floating`, R-RWZ0K) of the component layer's
//! option rows (`OptionRow::in_popover().compact()`), so the editor keeps focus and every key. Its anchor is one element
//! from the activity line down to the editor, the ask bar between them included, opened on
//! [`Anchor::capped_to_room_above`] with [`MENU_MIN_ROOM`] as the least room: the layer manager lays the menu out at
//! prepaint against the anchor's bounds in the frame being drawn, no taller than the room above it, and draws it not at
//! all where one row does not fit (R-JARBF). The view only asks
//! ([`Slash::lacks_room`]) when a key arrives. An edit, a request for choices or Enter over a fragment can
//! open the menu. The view catches Tab as `actions::FocusNext` on its way down.
//!
//! ## Host text
//!
//! Command names and descriptions and choice names and IDs are the agent's, so every row draws them through a host
//! sentence, escaped, and names the row by that sentence (R-67S0N). Tab writes an eligible
//! command name literally, even if it contains `<U+`. Choice IDs have no such restrictions,
//! so Tab writes those escaped. The pick supplies the agent's raw IDs on Enter (R-3K9DF).

use farhelm_proto::direct_agent::{
    CommandInfo, ConfigCategory, ConfigChoice, ConfigOption, SelectionPhase, SessionMeta,
};
use farhelm_proto::text::{escaped, needs_spelling_out};
use farhelm_proto::{LaunchHarness, SessionLaunch};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window, div, px,
};

use super::view::{ASK_GUARD, DirectAgentView};
use crate::assets::Icon;
use crate::components::{HoverHelp, OptionRow, Role, Vertical, command_glyph, option_heading};
use crate::drafts::Kept;
use crate::focus::Mark;
use crate::harness;
use crate::host_text::{HostSentence, HostText};
use crate::layers::{self, Anchor, DismissHook, Dismissal, LayerId, Popover};
use crate::marks::HarnessGlyph;
use crate::prompt;
use crate::theme::{self, Palette, Token, metrics};

// ---- Words and ids -------------------------------------------------------------------------------------------------

/// The open menu's surface, which tests find it by.
pub(crate) const MENU_ID: &str = "direct-agent-slash";

/// The element the menu is anchored above: the activity line, the ask bar and the prompt editor together, so the menu
/// never covers a waiting request (R-N40W8) or what the agent is doing.
pub(crate) const ANCHOR_ID: &str = "direct-agent-slash-anchor";

/// The anchor's keyed state, which must differ from the element's own id (GPUI keys element state by path and type).
const ANCHOR_KEY: &str = "direct-agent-slash-anchor-state";

/// The menu's list role's accessible name.
const MENU_LABEL: &str = "Commands";

/// How wide the menu is drawn, in pixels: a computed width rather than one taken from its content, so up to
/// [`farhelm_proto::direct_agent::DIRECT_AGENT_MAX_LIST`] rows never make layout shape each label to size the list
/// (R-MH2DV, R-44AXK). Long rows are cut at the edge.
const MENU_WIDTH: f32 = 460.;

/// The list's height cap, past which it scrolls: the launcher's floating lists' 260 pixels. Lower still where the room
/// above the anchor is less: the layer manager caps the layer to that room as it places it
/// ([`Anchor::capped_to_room_above`]), and the list shrinks and scrolls.
const MENU_MAX_HEIGHT: f32 = 260.;

/// The least room above the anchor in which the menu is shown at all: the surface's padding and borders and one compact
/// row (a 13 px line in 5 px of padding each way, and its border). With less, a waiting request and the editor take
/// the pane's height, and the menu stays out of the way. Even hidden, an explicit pick still prevents Enter
/// from substituting the destructive built-in (R-51AQN). The layer manager does the hiding, against the frame being drawn
/// ([`Anchor::capped_to_room_above`]); Escape and a press outside still close the hidden layer (R-RWZ0K), as they do a
/// drawn one. Only Escape dismisses a pick the user hasn't written into the draft.
pub(crate) const MENU_MIN_ROOM: f32 = 44.;

/// The list's padding and the gap between rows, the launcher's floating lists'.
const MENU_PAD: f32 = 6.;
const ROW_GAP: f32 = 2.;

/// The width a row's text is cut to: the menu's, less the surface's and a compact row's borders and padding and the
/// list's padding.
const TEXT_WIDTH: f32 = MENU_WIDTH - 2. * (1. + MENU_PAD + 1. + 7.);

/// A command row's leading mark: [`command_glyph`]'s size, and the gap between a row's parts.
const MARK_WIDTH: f32 = 13.;
const PART_GAP: f32 = 7.;

/// The slot a command row keeps for its origin pill at its right, whatever the words before it: wide enough for the
/// longest harness name the pill can hold ("Antigravity (Farhelm)") in the pill's small type. A slot of its own, rather
/// than the pill taking what the words leave, is what keeps the pill visible when a long description is cut: the
/// words are cut at their own computed width ([`COMMAND_TEXT_WIDTH`]) and can never push it out (R-44AXK). The slot
/// clips what does not fit, so a harness with a longer product name needs a wider slot; a test measures every
/// harness's name against it. The longest pill measures 125 px on Linux; the few pixels over that are slack for
/// another platform's text shaping, and every one of them is taken from the words.
pub(crate) const ORIGIN_WIDTH: f32 = 128.;

/// The origin pill's type size and weight, and its padding and border on each side: what, with the name's shaped
/// width, decides whether a pill fits its slot ([`ORIGIN_WIDTH`], [`CURRENT_WIDTH`], [`SELECTION_WIDTH`]).
pub(crate) const PILL_TEXT_SIZE: f32 = 11.;
pub(crate) const PILL_WEIGHT: FontWeight = FontWeight::MEDIUM;
pub(crate) const PILL_PAD_X: f32 = 6.;
pub(crate) const PILL_BORDER: f32 = 1.;

/// The width a command row's words are cut to: [`TEXT_WIDTH`] less the mark, the origin slot and the gaps between.
const COMMAND_TEXT_WIDTH: f32 = TEXT_WIDTH - MARK_WIDTH - ORIGIN_WIDTH - 2. * PART_GAP;

/// The word on the pill that marks a value command's current choice.
pub(crate) const CURRENT_TEXT: &str = "current";

/// The slot the current choice's row keeps for its [`CURRENT_TEXT`] pill at its right, for the reason the origin pill
/// has one: a marker written after a long choice name was cut off with the end of the name, so a list of long names
/// sharing a start showed neither which was current nor, often, what told them apart. The row's hover help carries the
/// whole name and ID. The slot clips what does not fit; a test measures the word against it.
pub(crate) const CURRENT_WIDTH: f32 = 64.;

/// Enough for "unconfirmed", the longest selection mark. A row can carry both marks when only the effort changes.
pub(crate) const SELECTION_WIDTH: f32 = 92.;

/// The strip has no visible qualifier between turns for a new pick. Explain its lifetime where it was chosen.
pub(super) const PICK_NOTE: &str = "Your choice applies to the next new turn. Until then, Restart or a successful /clear discards it.";

/// The name the menu gives Farhelm's own commands: their section header, their pill and the start of their accessible
/// names.
pub(crate) const FARHELM_NAME: &str = "Farhelm";

/// The name for the agent when the session's launch is not known yet (its row not listed): never a guess at a harness.
pub(crate) const UNKNOWN_AGENT_NAME: &str = "Agent";

// ---- The draft's reading -------------------------------------------------------------------------------------------

/// The menu lists Farhelm's commands first, in [`Builtin::ALL`] order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Builtin {
    Clear,
    Model,
    Effort,
}

impl Builtin {
    /// Every built-in, in the menu's order.
    pub(crate) const ALL: [Builtin; 3] = [Builtin::Model, Builtin::Effort, Builtin::Clear];

    /// The command's name, without the slash.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Builtin::Clear => "clear",
            Builtin::Model => "model",
            Builtin::Effort => "effort",
        }
    }

    /// What the menu says the command does.
    fn description(self) -> &'static str {
        match self {
            Builtin::Clear => "Start a new conversation",
            Builtin::Model => "Choose the agent's model",
            Builtin::Effort => "Choose the agent's reasoning effort",
        }
    }

    /// The configuration option a value command sets, by its advertised category; `None` for `/clear`.
    fn category(self) -> Option<ConfigCategory> {
        match self {
            Builtin::Clear => None,
            Builtin::Model => Some(ConfigCategory::Model),
            Builtin::Effort => Some(ConfigCategory::Effort),
        }
    }

    /// The word a refusal and a choice's hover help use for the setting.
    fn setting(self) -> &'static str {
        match self {
            Builtin::Clear => "conversation",
            Builtin::Model => "model",
            Builtin::Effort => "effort",
        }
    }

    /// The built-in named `name` exactly, if any.
    fn named(name: &str) -> Option<Builtin> {
        Builtin::ALL
            .into_iter()
            .find(|builtin| builtin.name() == name)
    }

    /// The value command named `name` exactly, if any.
    fn valued(name: &str) -> Option<Builtin> {
        [Builtin::Model, Builtin::Effort]
            .into_iter()
            .find(|builtin| builtin.name() == name)
    }

    /// The editor text that drills down to this value command's choices.
    fn drill_down(self) -> String {
        format!("/{} ", self.name())
    }
}

/// What a draft asks the menu to show, read from its text alone ([`query`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Query<'a> {
    /// The commands whose names start with `filter` (no whitespace yet: `/`, `/mo`).
    Commands { filter: &'a str },
    /// A value command's choices whose name or ID holds `filter` (`/model `, `/effort hi`).
    Choices { command: Builtin, filter: &'a str },
}

/// How `draft` reads as a menu query: a one-line draft starting with `/` and no whitespace lists commands; `/model `
/// or `/effort ` followed by anything on the same line lists that setting's choices. Anything else (a line break, an
/// argument to another command) shows no menu.
pub(crate) fn query(draft: &str) -> Option<Query<'_>> {
    let rest = draft.strip_prefix('/')?;
    if rest.contains(breaks_line) {
        return None;
    }
    match rest.split_once(char::is_whitespace) {
        None => Some(Query::Commands { filter: rest }),
        Some((name, filter)) => Builtin::valued(name).map(|command| Query::Choices {
            command,
            filter: filter.trim(),
        }),
    }
}

/// Whether `ch` ends a line, for telling a one-line draft from a longer one: the line-ending controls (line feed,
/// vertical tab, form feed, carriage return, next line) and the line and paragraph separators U+2028 and U+2029, which
/// `farhelm_proto::text` counts among the characters that break a line without being controls. A pasted `/clear`
/// ended by any of them is text, never the command.
fn breaks_line(ch: char) -> bool {
    matches!(
        ch,
        '\n' | '\u{0B}' | '\u{0C}' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// One row the menu offers.
///
/// What the agent wrote (a command's name and description, a choice's ID and name) is [`HostText`] from the moment
/// [`Catalog`] reads it (R-7KPFS), so a row, its hover help and its accessible name can only draw it escaped. The raw
/// value is reached through [`HostText::raw`], and only where the agent's own bytes are what counts: matching, row
/// ids, completion's escaped spelling and what is sent (R-3K9DF). The option's ID is never drawn, so it stays a plain
/// string for dispatch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Entry {
    /// One of Farhelm's own commands, listed whether or not the agent offers what it changes.
    Builtin(Builtin),
    /// A command the agent advertised, as it wrote it.
    Agent {
        name: HostText,
        description: Option<HostText>,
    },
    /// One value of the setting a value command chooses.
    Choice {
        command: Builtin,
        option_id: String,
        id: HostText,
        name: HostText,
        /// The agent's current value.
        active: bool,
        /// What the host has accepted for a new turn, frozen with the current mark for this opening.
        selection: Option<&'static str>,
    },
}

/// The first advertised option a value command sets, if the agent offers one.
pub(super) fn option_for(command: Builtin, meta: &SessionMeta) -> Option<&ConfigOption> {
    let category = command.category()?;
    meta.config_options
        .iter()
        .find(|option| option.category == category)
}

/// The host's pick for display only. Resolve both fields together so a newer pick supersedes the entire
/// unverified attempt and a model without an explicit effort never inherits the previous model's effort.
#[derive(Clone, Copy)]
pub(super) struct Selection<'a> {
    pub model: Option<&'a str>,
    pub effort: Option<&'a str>,
    /// Between turns the strip shows a new pick without a mark. The menu still distinguishes it from current.
    pub qualifier: Option<&'static str>,
    /// Explain how long an unsent pick lasts, in both the menu and the strip's accessible description.
    pub explain: bool,
    pill: &'static str,
}

impl<'a> Selection<'a> {
    /// No pick means the strip and menu can both use the reported settings as they stand. Older supervisors
    /// don't distinguish a switch already sent from one waiting for its turn.
    pub fn from_meta(meta: &'a SessionMeta, idle: bool) -> Option<Self> {
        let pending = |command| option_for(command, meta)?.pending.as_deref();
        let model = pending(Builtin::Model);
        let effort = pending(Builtin::Effort);
        if model.is_none() && effort.is_none() {
            let attempt = meta.unverified.as_ref()?;
            return Some(Self {
                model: Some(&attempt.model),
                effort: attempt.effort.as_deref(),
                qualifier: Some("Unconfirmed"),
                explain: false,
                pill: "unconfirmed",
            });
        }
        let (qualifier, pill, explain) = match meta.selection_phase {
            Some(SelectionPhase::NextStart) => ((!idle).then_some("Next turn"), "next turn", true),
            Some(SelectionPhase::Checking) => (Some("Checking"), "checking", false),
            None => (Some("Pending"), "pending", idle),
        };
        Some(Self {
            model,
            effort,
            qualifier,
            pill,
            explain,
        })
    }
}

/// Tab must be able to put the whole name into the draft as one visible word (R-QHC43).
/// Use the same word boundary as [`query`], including nonbreaking spaces.
/// Test the name as a whole so a selector in a real emoji survives. Comparing against
/// the escaped spelling would reject a literal `<U+`, which needs no such protection.
fn listed_commands(meta: &SessionMeta) -> impl Iterator<Item = &CommandInfo> {
    meta.commands.iter().filter(|command| {
        !command.name.contains(char::is_whitespace) && !needs_spelling_out(&command.name)
    })
}

/// The next model's effort list can omit the running effort entirely.
/// Name both reported values independently of the rows a filter leaves.
pub(super) fn with_current(mut words: HostSentence, meta: &SessionMeta) -> HostSentence {
    let mut separator = "";
    for (command, label) in [
        (Builtin::Model, "Current model: "),
        (Builtin::Effort, "Current effort: "),
    ] {
        if let Some(option) = option_for(command, meta) {
            let value = super::view::prompt_strip::choice_label(Some(option), &option.current);
            words = words.text(separator).text(label).host(&value).text(".");
            separator = " ";
        }
    }
    words
}

/// Keep all three lists from one instant, including the reported and selected choices. Typing a
/// space after `/model` changes the filter in the same opening (R-51AQN).
struct Catalog {
    commands: Vec<Entry>,
    choices: Vec<Entry>,
    note: Option<HostSentence>,
}

impl Catalog {
    /// Keep the agent's order, each ID once. Row identity depends on it (R-SAMRN).
    fn new(meta: &SessionMeta, idle: bool) -> Self {
        let selection = Selection::from_meta(meta, idle);
        let mut choices = Vec::new();
        for command in [Builtin::Model, Builtin::Effort] {
            let Some(option) = option_for(command, meta) else {
                continue;
            };
            let marked = selection.and_then(|pick| {
                let id = match command {
                    Builtin::Model => pick.model,
                    Builtin::Effort => pick.effort,
                    Builtin::Clear => None,
                }?;
                Some((id, pick.pill))
            });
            let mut seen: Vec<&str> = Vec::new();
            for choice in &option.choices {
                if seen.contains(&choice.id.as_str()) {
                    continue;
                }
                seen.push(&choice.id);
                choices.push(Entry::Choice {
                    command,
                    option_id: option.id.clone(),
                    id: HostText::from_host(choice.id.as_str()),
                    name: HostText::from_host(choice.name.as_str()),
                    // Even "Unknown" can be an offered ID. When the pair is unverified, the placeholder
                    // in current cannot establish a match.
                    active: meta.unverified.is_none() && choice.id == option.current,
                    selection: marked
                        .filter(|(id, _)| choice.id == *id)
                        .map(|(_, mark)| mark),
                });
            }
        }
        let mut catalog = Self {
            commands: Builtin::ALL.into_iter().map(Entry::Builtin).collect(),
            choices,
            note: selection.and_then(|pick| {
                let mut note = HostSentence::new("direct-agent-pick-words");
                if pick.explain {
                    note = note.text(PICK_NOTE);
                }
                if !idle && meta.unverified.is_none() {
                    if pick.explain {
                        note = note.text(" ");
                    }
                    Some(with_current(note, meta))
                } else {
                    pick.explain.then_some(note)
                }
            }),
        };
        catalog.add_commands(meta);
        catalog
    }

    /// Startup and a fresh conversation can leave the commands missing for a
    /// while. Fill that section once, even if the filter hides all the additions.
    fn add_commands(&mut self, meta: &SessionMeta) -> bool {
        if self.commands.len() > Builtin::ALL.len() {
            return false;
        }
        let mut seen: Vec<&str> = Vec::new();
        for command in listed_commands(meta) {
            if seen.contains(&command.name.as_str()) {
                continue;
            }
            seen.push(&command.name);
            self.commands.push(Entry::Agent {
                name: HostText::from_host(command.name.as_str()),
                description: command.description.as_deref().map(HostText::from_host),
            });
        }
        !seen.is_empty()
    }

    /// Match commands by prefix. A model's name often starts with its family,
    /// so choices match anywhere, including in the escaped ID Tab writes.
    fn matching(&self, query: Query<'_>) -> Vec<Entry> {
        match query {
            Query::Commands { filter } => {
                let filter = filter.to_lowercase();
                self.commands
                    .iter()
                    .filter(|entry| match entry {
                        Entry::Builtin(command) => command.name().starts_with(&filter),
                        Entry::Agent { name, .. } => name.raw().to_lowercase().starts_with(&filter),
                        Entry::Choice { .. } => false,
                    })
                    .cloned()
                    .collect()
            }
            Query::Choices { command, filter } => {
                let filter = filter.to_lowercase();
                self.choices
                    .iter()
                    .filter(|entry| {
                        let Entry::Choice {
                            command: setting,
                            id,
                            name,
                            ..
                        } = entry
                        else {
                            return false;
                        };
                        *setting == command
                            && [id.raw(), name.raw()].iter().any(|word| {
                                word.to_lowercase().contains(&filter)
                                    || escaped(word).to_lowercase().contains(&filter)
                            })
                    })
                    .cloned()
                    .collect()
            }
        }
    }
}

/// A strip opening has the same choices as its unfiltered slash menu. In
/// particular it inherits deduplication by ID and the unverified-pair rule.
pub(super) fn setting_rows(command: Builtin, meta: &SessionMeta, idle: bool) -> Vec<Entry> {
    Catalog::new(meta, idle).matching(Query::Choices {
        command,
        filter: "",
    })
}

/// What a fresh menu would list. A dismissed fragment can reopen it if rows still match.
pub(crate) fn entries(query: Query<'_>, meta: &SessionMeta) -> Vec<Entry> {
    Catalog::new(meta, false).matching(query)
}

/// An exact name beats a longer command listed earlier. On ties the order
/// in the catalog gives Farhelm's row precedence. In a choice list, the choice the
/// typed filter names exactly comes first ([`exact_rank`], the same precedence Enter with the menu closed uses), so
/// `/model pro` highlights `pro` even while a longer `pro-preview` is the active one; then the active choice, so Enter
/// alone keeps the setting; and otherwise the first row.
pub(crate) fn default_highlight(query: Query<'_>, entries: &[Entry]) -> usize {
    let exact = match query {
        Query::Commands { filter } => entries.iter().position(|entry| match entry {
            Entry::Builtin(command) => command.name() == filter,
            Entry::Agent { name, .. } => name.raw() == filter,
            Entry::Choice { .. } => false,
        }),
        Query::Choices { filter, .. } if !filter.is_empty() => entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| match entry {
                Entry::Choice { id, name, .. } => {
                    Some((exact_rank(id.raw(), name.raw(), filter)?, index))
                }
                _ => None,
            })
            .min()
            .map(|(_, index)| index),
        _ => None,
    };
    exact
        .or_else(|| {
            entries
                .iter()
                .position(|entry| matches!(entry, Entry::Choice { active: true, .. }))
        })
        .unwrap_or(0)
}

/// How exactly `value`, as typed, names the choice `id` (`name`), lower being closer, or `None` if it does not name
/// it: the ID as the editor spells it, which is what Tab writes (0); the ID as the agent wrote it (1); the name as the
/// editor spells it (2) or as written (3); then the ID (4) and the name (5) ignoring case. One precedence serves the
/// menu's highlight ([`default_highlight`]) and Enter with the menu closed ([`typed`]).
/// They use different lists only once the agent has changed its offers.
///
/// The editor's spelling ranks ahead of the raw ID because two choices can tie otherwise: an ID that is literally
/// `n<U+200B>eon` in ASCII, and one holding a real zero-width space, which Tab writes as `n<U+200B>eon`. The escaping
/// spells the literal one differently (its `<U+` becomes an escape of its own), so only the real one matches at rank
/// 0, and the choice Tab completed is the one Enter sends.
fn exact_rank(id: &str, name: &str, value: &str) -> Option<u8> {
    let wanted = value.to_lowercase();
    let folded = |raw: &str| raw.to_lowercase() == wanted || escaped(raw).to_lowercase() == wanted;
    if escaped(id) == value {
        Some(0)
    } else if id == value {
        Some(1)
    } else if escaped(name) == value {
        Some(2)
    } else if name == value {
        Some(3)
    } else if folded(id) {
        Some(4)
    } else if folded(name) {
        Some(5)
    } else {
        None
    }
}

/// The choice of `choices` that `value` names most exactly ([`exact_rank`]), the first in the agent's order on a tie.
fn exact_choice<'a>(choices: &'a [ConfigChoice], value: &str) -> Option<&'a ConfigChoice> {
    choices
        .iter()
        .enumerate()
        .filter_map(|(index, choice)| {
            Some((exact_rank(&choice.id, &choice.name, value)?, index, choice))
        })
        .min_by_key(|(rank, index, _)| (*rank, *index))
        .map(|(_, _, choice)| choice)
}

/// Up or Down from row `from` over `count` rows, wrapping, as the launcher's floating lists step; from no row (the
/// one the user picked was withdrawn), Down starts at the first row and Up at the last. `None` with no rows.
pub(crate) fn step(from: Option<usize>, arrow: Vertical, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match (from, arrow) {
        (None, Vertical::Down) => 0,
        (None, Vertical::Up) => last,
        (Some(from), Vertical::Down) => (from + 1) % count,
        (Some(from), Vertical::Up) => (from + last) % count,
    })
}

// ---- Whose command a row is ----------------------------------------------------------------------------------------

/// Whose command a row is: Farhelm's built-in, run by Farhelm, or one the agent advertised, sent to it as a prompt. The
/// menu shows it on every command row (see "Whose command a row is" in the module docs). A choice row has none: it is a
/// value of Farhelm's own `/model` or `/effort`, under the command the draft already names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    Farhelm,
    Agent,
}

impl Entry {
    /// Whose command this row is; `None` for a choice.
    pub(crate) fn origin(&self) -> Option<Origin> {
        match self {
            Entry::Builtin(_) => Some(Origin::Farhelm),
            Entry::Agent { .. } => Some(Origin::Agent),
            Entry::Choice { .. } => None,
        }
    }
}

/// The launch behind both the prompt strip's short name and the menu's full command owner.
/// Keep the mark separately because a legacy row can supply a mark without a declared agent type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AgentOrigin {
    glyph: HarnessGlyph,
    harness: Option<LaunchHarness>,
}

impl AgentOrigin {
    /// The agent of a session launched as `launch`, or, while the session's row is not listed (`None`), the Terminal
    /// mark and a plain "Agent", which claim no particular harness.
    pub(crate) fn of(launch: Option<&SessionLaunch>) -> Self {
        match launch {
            Some(launch) => AgentOrigin {
                glyph: harness::launch_glyph(launch),
                harness: launch.agent_type(),
            },
            None => AgentOrigin {
                glyph: HarnessGlyph::Terminal,
                harness: None,
            },
        }
    }

    /// The strip omits unknown agents. The generic menu heading would look like a real agent name here.
    pub(crate) fn short_name(self) -> Option<&'static str> {
        self.harness.and_then(harness::prompt_name)
    }

    /// The name the menu gives commands of `origin`: their section header, their pill and the start of their
    /// accessible names.
    pub(crate) fn name(self, origin: Origin) -> &'static str {
        match origin {
            Origin::Farhelm => FARHELM_NAME,
            Origin::Agent => self.harness.map_or(UNKNOWN_AGENT_NAME, harness::name),
        }
    }

    /// The leading mark of a row of `origin` and the ink it draws in. Farhelm's mark is quiet (`fg_1`), as Farhelm's
    /// own Terminal mark is; the harness mark keeps the harness's identity color where it has one (R-KZ1EX), else the
    /// same quiet ink. On the highlighted row both turn to the fill's ink (R-AVK7G): [`command_glyph`] sets its own
    /// color, so the row's ink does not reach it, and it must be given here.
    pub(crate) fn mark(self, origin: Origin, selected: bool, palette: &Palette) -> (Icon, Token) {
        let (icon, ink) = match origin {
            Origin::Farhelm => (Icon::Farhelm, palette.fg_1),
            Origin::Agent => (
                harness::icon(self.glyph),
                harness::ink(self.glyph, palette).unwrap_or(palette.fg_1),
            ),
        };
        (icon, if selected { palette.on_fill } else { ink })
    }
}

/// The origin whose section header goes before row `index` of `entries`: the row's origin when it starts a run of
/// rows of that origin, else `None` (and always `None` for a choice). The menu draws a header there
/// ([`SlashMenu::render`]), and [`child_indexes`] counts the same headers, so the two never disagree about where a row
/// sits among the list's children.
fn heading_before(entries: &[Entry], index: usize) -> Option<Origin> {
    let origin = entries.get(index)?.origin()?;
    let previous = index
        .checked_sub(1)
        .and_then(|before| entries.get(before))
        .and_then(Entry::origin);
    (previous != Some(origin)).then_some(origin)
}

/// Each row's index among the list's children, which the section headers before it shift ([`heading_before`]). The
/// list's scroll and its laid-out bounds are by child, so whatever scrolls to a row or asks where it was laid out
/// translates through this.
fn child_indexes(entries: &[Entry]) -> Vec<usize> {
    let mut headers = 0;
    (0..entries.len())
        .map(|index| {
            headers += usize::from(heading_before(entries, index).is_some());
            index + headers
        })
        .collect()
}

// ---- What a command does -------------------------------------------------------------------------------------------

/// What running a row or an Enter on typed text asks the view to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Run {
    /// Start a new conversation, or refuse and change nothing (R-QHC43).
    NewConversation,
    /// Put this text in the editor and leave it there: a value command without its value, whose choices the menu then
    /// lists.
    Fill(String),
    /// Send this text as an ordinary prompt: an agent's own command, or anything Farhelm does not recognize.
    Prompt(String),
    /// Set the agent's configuration option `option_id` to `value` (`DirectAgentInput::SetConfigOption`).
    SetConfig { option_id: String, value: String },
    /// Send nothing and say why in the editor's refusal row.
    Refuse(Refusal),
}

impl Run {
    /// A missing setting or empty list can also refuse a submitted value.
    /// Only the bare command asks the view to open a menu (R-P8XKC).
    pub(crate) fn requests_choices(&self, text: &str) -> bool {
        match self {
            Run::Fill(_) => true,
            Run::Refuse(Refusal::NoOption(_) | Refusal::EmptyChoices(_)) => matches!(
                query(text),
                Some(Query::Commands { .. } | Query::Choices { filter: "", .. })
            ),
            _ => false,
        }
    }
}

/// Why a value command sent nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The agent advertises no option of the command's category.
    NoOption(Builtin),
    /// The agent advertises the option, with its current value, but no choices for it: the supervisor admits an
    /// option whose choices are empty or all filtered out. There is no list to show and no value to set, so the
    /// command refuses here rather than drill into an empty list (which would close the menu without a word) or tell
    /// the user to look at choices that do not exist.
    EmptyChoices(Builtin),
    /// The typed value matches none of the option's choices; it carries what the user typed. Only for an option that
    /// has choices, since its sentence sends the user to them.
    NoChoice(Builtin, String),
}

impl Refusal {
    /// The refusal's sentence. The typed value is the user's, but it is drawn as host text all the same, so a pasted
    /// direction override cannot reorder the app's words around it (R-67S0N).
    pub(crate) fn sentence(&self, id: &'static str) -> HostSentence {
        match self {
            Refusal::NoOption(Builtin::Effort) => {
                HostSentence::new(id).text("Effort is unavailable. Some models don't offer it.")
            }
            Refusal::NoOption(command) => HostSentence::new(id).text(format!(
                "This agent doesn't have a {} setting.",
                command.setting()
            )),
            Refusal::EmptyChoices(command) => HostSentence::new(id).text(format!(
                "This agent doesn't list any {} choices.",
                command.setting(),
            )),
            Refusal::NoChoice(command, typed) => HostSentence::new(id)
                .text(format!("Unknown {} '", command.setting()))
                .host(&HostText::from_host(typed.as_str()))
                .text(format!(
                    "'. Type /{} to see available choices.",
                    command.name()
                )),
        }
    }

    /// Whether what the agent advertises now (`meta`) answers this refusal, so its note would contradict the status
    /// line beside it: the setting it said was missing is offered (whatever its choices), or the setting it said had
    /// no choices now lists some. A typed value that matched no choice is never settled here: it is the user's word,
    /// and a later list that happens to hold it says nothing about what they meant (R-0GZCQ).
    pub(crate) fn settled(&self, meta: &SessionMeta) -> bool {
        match self {
            Refusal::NoOption(command) => option_for(*command, meta).is_some(),
            Refusal::EmptyChoices(command) => {
                option_for(*command, meta).is_some_and(|option| !option.choices.is_empty())
            }
            Refusal::NoChoice(..) => false,
        }
    }
}

impl Entry {
    /// What running this row does (Enter on it, or a click).
    pub(crate) fn run(&self, meta: &SessionMeta) -> Run {
        match self {
            Entry::Builtin(Builtin::Clear) => Run::NewConversation,
            Entry::Builtin(command) => match option_for(*command, meta) {
                None => Run::Refuse(Refusal::NoOption(*command)),
                Some(option) if option.choices.is_empty() => {
                    Run::Refuse(Refusal::EmptyChoices(*command))
                }
                Some(_) => Run::Fill(command.drill_down()),
            },
            Entry::Agent { name, .. } => Run::Prompt(format!("/{}", name.raw())),
            Entry::Choice { option_id, id, .. } => Run::SetConfig {
                option_id: option_id.clone(),
                value: id.raw().to_owned(),
            },
        }
    }

    /// What plain Tab puts in the editor for this row: the command, with a space after one that takes more (a value
    /// command, an agent's command), or a choice spelled as the command and its escaped ID.
    ///
    /// An agent's command named as a built-in is the exception: without a space the menu stays open over the same
    /// rows, with the agent's row still picked, so the user sees which `/clear` Enter will run. Enter sends what Tab
    /// completed even if the user closes the menu with Escape.
    pub(crate) fn completion(&self) -> String {
        match self {
            Entry::Builtin(Builtin::Clear) => "/clear".to_owned(),
            Entry::Builtin(command) => command.drill_down(),
            Entry::Agent { name, .. } if Builtin::named(name.raw()).is_some() => {
                format!("/{}", name.raw())
            }
            Entry::Agent { name, .. } => format!("/{} ", name.raw()),
            Entry::Choice { command, id, .. } => {
                format!("/{} {}", command.name(), escaped(id.raw()))
            }
        }
    }
}

/// What Enter does with `text` while the menu is closed (the user closed it, or nothing matched): `/clear` clears,
/// `/model` and `/effort` run as their rows do or set the typed value, and everything else, unrecognized `/commands`
/// included, is an ordinary prompt.
///
/// A built-in runs only from a draft that is one line and starts with its slash, as the menu's own reading
/// ([`query`]) requires: `/clear` followed by a line break, or with spaces before its slash, is text the user means to
/// send, and is sent verbatim rather than clearing the conversation. A line break is any of [`breaks_line`]'s, and
/// only trailing spaces and tabs on that one line are forgiven.
///
/// A prompt goes out exactly as written, even when its first word is the escaped spelling of an advertised command:
/// typed or pasted text is the user's, and reading such a word back to the raw name would let the agent's choice of
/// name put characters the user never saw into what they send (R-P8XKC, R-TVR0D).
pub(crate) fn typed(text: &str, meta: &SessionMeta) -> Run {
    let prompt = || Run::Prompt(text.to_owned());
    if text.contains(breaks_line) {
        return prompt();
    }
    let Some(rest) = text.trim_end_matches([' ', '\t']).strip_prefix('/') else {
        return prompt();
    };
    let (name, value) = rest
        .split_once(char::is_whitespace)
        .map_or((rest, ""), |(name, value)| (name, value.trim()));
    if name == Builtin::Clear.name() && value.is_empty() {
        return Run::NewConversation;
    }
    let Some(command) = Builtin::valued(name) else {
        return prompt();
    };
    let Some(option) = option_for(command, meta) else {
        return Run::Refuse(Refusal::NoOption(command));
    };
    // Before the value: with no choices, a typed value can match none, and the usual "no such choice" sentence
    // would send the user to a list that is empty.
    if option.choices.is_empty() {
        return Run::Refuse(Refusal::EmptyChoices(command));
    }
    if value.is_empty() {
        return Run::Fill(command.drill_down());
    }
    match exact_choice(&option.choices, value) {
        Some(choice) => Run::SetConfig {
            option_id: option.id.clone(),
            value: choice.id.clone(),
        },
        None => Run::Refuse(Refusal::NoChoice(command, value.to_owned())),
    }
}

/// What Enter means when no menu is drawn. This travels with the text through every draft
/// store and history walk. A menu's initial highlight alone never changes it (R-51AQN).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum DraftKind {
    #[default]
    Typed,
    /// An arrow or click can pick a row over a fragment. Only Tab writes its name into the editor,
    /// so only Tab lets a command survive Escape or an edit to its arguments.
    Picked { row: Entry, written: bool },
    /// A submitted prompt or a voice preamble. Even a literal `/clear` here goes to the agent.
    Message,
}

/// Include leading whitespace. Deleting it can turn an ordinary prompt into a built-in.
fn leading_word(text: &str) -> &str {
    let rest = text.trim_start();
    let tail = rest.find(char::is_whitespace).map_or("", |i| &rest[i..]);
    &text[..text.len() - tail.len()]
}

/// A returned prompt may have come from the agent's replay. Spell out hidden characters in
/// a leading slash word once, on its way into the editor. Everything else, including joined
/// emoji in the user's arguments, goes back byte for byte (R-67S0N).
pub(crate) fn message(text: &str) -> Kept {
    let word = leading_word(text);
    let text = if word.trim_start().starts_with('/') && needs_spelling_out(word.trim_start()) {
        let start = word.len() - word.trim_start().len();
        format!(
            "{}{}{}",
            &word[..start],
            escaped(&word[start..]),
            &text[word.len()..]
        )
    } else {
        text.to_owned()
    };
    Kept {
        text,
        kind: DraftKind::Message,
        reopen: false,
    }
}

impl Entry {
    /// Descriptions, labels and choice marks can change independently of the action.
    /// A choice's ID is local to its setting, so matching just the ID could change another option.
    pub(crate) fn same_action(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Builtin(a), Self::Builtin(b)) => a == b,
            (Self::Agent { name: a, .. }, Self::Agent { name: b, .. }) => a == b,
            (
                Self::Choice {
                    command: a,
                    option_id: ao,
                    id: ai,
                    ..
                },
                Self::Choice {
                    command: b,
                    option_id: bo,
                    id: bi,
                    ..
                },
            ) => a == b && ao == bo && ai == bi,
            _ => false,
        }
    }

    /// The user may have chosen this row before a reconnect. A missing list refuses it
    /// just like a withdrawal. The next Enter checks again, with the same pick.
    pub(crate) fn offered(&self, meta: &SessionMeta) -> bool {
        match self {
            Self::Builtin(_) => true,
            Self::Agent { name, .. } => listed_commands(meta).any(|c| c.name == name.raw()),
            Self::Choice {
                command,
                option_id,
                id,
                ..
            } => option_for(*command, meta).is_some_and(|option| {
                option.id == *option_id && option.choices.iter().any(|c| c.id == id.raw())
            }),
        }
    }
}

impl DraftKind {
    /// History distinguishes commands by what they run. Even on the same row,
    /// a Tab completion and an arrow pick react differently to an edit or Escape.
    pub(crate) fn same_meaning(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Picked {
                    row: a,
                    written: aw,
                },
                Self::Picked {
                    row: b,
                    written: bw,
                },
            ) => aw == bw && a.same_action(b),
            _ => self == other,
        }
    }

    /// The strip and the menu must identify the same row, even if it has since been withdrawn.
    pub(crate) fn pick(&self) -> Option<&Entry> {
        if let Self::Picked { row, .. } = self {
            Some(row)
        } else {
            None
        }
    }

    /// A completed setting command opens its choices. None of those choices has been picked yet.
    pub(crate) fn highlight(&self, query: Query<'_>) -> Option<&Entry> {
        self.pick()
            .filter(|row| !matches!((row, query), (Entry::Builtin(_), Query::Choices { .. })))
    }

    /// A message never invites completion. Arguments to the agent's own `/model` or
    /// `/effort` mustn't bring up Farhelm's settings either.
    pub(crate) fn query<'a>(&self, text: &'a str) -> Option<Query<'a>> {
        let query = query(text)?;
        match (self, query) {
            (Self::Message, _)
            | (
                Self::Picked {
                    row: Entry::Agent { .. },
                    ..
                },
                Query::Choices { .. },
            ) => None,
            _ => Some(query),
        }
    }

    /// The edit belongs to the old draft only while its protected text survives.
    /// When the editor reports where the edit began, use that too. Pasting a word
    /// over itself leaves the same bytes but gives up the pick (R-51AQN).
    pub(crate) fn edit(&mut self, before: &str, after: &str, start: Option<usize>) {
        let preserves = |word: &str| {
            start.is_none_or(|start| start >= word.len())
                && after
                    .strip_prefix(word)
                    .is_some_and(|tail| tail.is_empty() || tail.starts_with(char::is_whitespace))
        };
        let keep = match self {
            Self::Typed => return,
            Self::Message => {
                preserves(leading_word(before)) && leading_word(before) == leading_word(after)
            }
            Self::Picked {
                row: Entry::Agent { name, .. },
                written: true,
            } => preserves(&format!("/{}", name.raw())),
            Self::Picked {
                row: Entry::Builtin(command),
                written: true,
            } => {
                let name = format!("/{}", command.name());
                preserves(&name) && after[name.len()..].trim_matches(' ').is_empty()
            }
            Self::Picked { .. } => false,
        };
        if !keep {
            *self = Self::Typed;
        }
    }

    /// What the draft sends once the caller has checked availability. An arrow can choose
    /// `/review` over `/re`, so only Tab's completion can have arguments to carry along.
    pub(crate) fn run(&self, text: &str, meta: &SessionMeta) -> Run {
        match self {
            Self::Typed => typed(text, meta),
            Self::Message => Run::Prompt(text.to_owned()),
            Self::Picked {
                row: Entry::Agent { name, .. },
                written: true,
            } => {
                // The editor already holds the literal name. Drop Tab's separator
                // only when there is no argument to send with it.
                let name_end = 1 + name.raw().len();
                if text[name_end..].trim().is_empty() {
                    Run::Prompt(text[..name_end].to_owned())
                } else {
                    Run::Prompt(text.to_owned())
                }
            }
            Self::Picked { row, .. } => row.run(meta),
        }
    }
}

/// Enter over a fragment can bring back a menu the user never dismissed. A complete
/// agent command always goes out on the first Enter, even if it also prefixes another.
pub(crate) fn incomplete(run: &Run, text: &str, meta: &SessionMeta) -> bool {
    match run {
        Run::Prompt(_) => {
            !listed_commands(meta).any(|c| text.strip_prefix('/') == Some(c.name.as_str()))
        }
        Run::Refuse(Refusal::NoChoice(..)) => true,
        // A bare setting is a complete request for choices, even after Escape.
        Run::Fill(_) | Run::Refuse(_) | Run::NewConversation | Run::SetConfig { .. } => false,
    }
}

// ---- The open menu's state -----------------------------------------------------------------------------------------

/// A draft outlives every opening. Closing discards the lists, scroll position,
/// handlers and frame records together. In particular, a late presentation of
/// an old opening can't authorize input in the next one.
#[derive(Default)]
pub(crate) struct Slash {
    pub(crate) draft: Kept,
    anchor: Option<Anchor>,
    opening: Option<Opening>,
    /// A background close can leave the old menu on screen through the next key.
    /// A deliberate dismissal needs no such wait (R-6V6DF).
    closing: Rc<Cell<bool>>,
    /// Placement of the menu at mouse down. GPUI pairs the click by row ID.
    pub(crate) pressed: Option<u64>,
}

/// The catalog stays put. The filtered rows and highlight can change on
/// each keystroke. Frames retain their own copy of that result.
struct Opening {
    layer: LayerId,
    window: gpui::AnyWindowHandle,
    catalog: Catalog,
    shown: Rc<Shown>,
    frames: Rc<MenuFrames>,
}

/// The rows for a single draft. The only way to add to them without an edit
/// is the initial arrival of the agent's commands, always at the end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    pub(crate) draft: String,
    pub(crate) entries: Vec<Entry>,
    pub(super) highlighted: Option<Highlight>,
    children: Vec<usize>,
    note: Option<HostSentence>,
}

/// Only an arrow can authorize a highlight that's scrolled out of view
/// (R-P2EH0). This belongs to the highlight, since a click and an arrow can
/// choose the same row without changing what Tab wrote into the draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Highlight {
    Ordinary(usize),
    Arrow(usize),
}

impl Highlight {
    fn index(self) -> usize {
        match self {
            Self::Ordinary(index) | Self::Arrow(index) => index,
        }
    }
}

impl Shown {
    /// An edit starts a new default. If a surviving pick isn't in this opening,
    /// leave the highlight empty, even with a built-in of exactly the same name.
    fn filtered(catalog: &Catalog, draft: &Kept, query: Query<'_>) -> Option<Self> {
        let entries = catalog.matching(query);
        if entries.is_empty() {
            return None;
        }
        let highlighted = match draft.kind.highlight(query) {
            Some(pick) => entries.iter().position(|row| row.same_action(pick)),
            None => Some(default_highlight(query, &entries)),
        };
        Some(Self {
            draft: draft.text.clone(),
            children: child_indexes(&entries),
            note: catalog
                .note
                .clone()
                .filter(|_| matches!(query, Query::Choices { .. })),
            entries,
            highlighted: highlighted.map(Highlight::Ordinary),
        })
    }

    pub(crate) fn selected(&self) -> Option<&Entry> {
        self.entries.get(self.highlighted?.index())
    }

    /// Scroll by child, since section headers take space but never a highlight.
    fn reveal(&self, scroll: &ScrollHandle) {
        if let Some(index) = self.highlighted.map(Highlight::index) {
            // At the last option reveal as much of the footer as fits.
            // GPUI clamps to the end of the list. Targeting the footer
            // itself could scroll the selected option off a short pane.
            if self.note.is_some() && index + 1 == self.entries.len() {
                scroll.scroll_to_top_of_item(self.children[index]);
            } else {
                scroll.scroll_to_item(self.children[index]);
            }
        }
    }
}

/// A key can belong to the draft even with the layer still open. A click
/// always names a row. Neither may fall through to the draft on a failed check.
pub(crate) enum Target {
    Draft,
    Row(Entry),
    /// Check for withdrawal so the user gets an explanation, but don't act
    /// even if the pick has returned to the live list (R-51AQN).
    Unhighlighted,
}

impl Slash {
    /// Escape and an outside press can take the layer away before the next render.
    pub(crate) fn is_open(&self, window: &Window, cx: &App) -> bool {
        self.opening
            .as_ref()
            .is_some_and(|menu| layers::is_open(menu.layer, window, cx))
    }

    pub(crate) fn shown(&self) -> Option<&Rc<Shown>> {
        self.opening.as_ref().map(|menu| &menu.shown)
    }

    /// Anchor above the activity line and ask bar together. Neither may be
    /// covered even in the frame in which a request first arrives.
    pub(crate) fn track_anchor(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let anchor =
            Anchor::for_element(ANCHOR_KEY, window, cx).capped_to_room_above(px(MENU_MIN_ROOM));
        let tracker = anchor.track();
        self.anchor = Some(anchor);
        tracker
    }

    pub(crate) fn lacks_room(&self, window: &Window) -> bool {
        self.anchor
            .as_ref()
            .is_some_and(|anchor| anchor.lacks_room_above(window))
    }

    /// The note can be taller than the room below the last row. Page
    /// like a wheel gesture, keeping the arrow pick and its Enter rights
    /// intact even if the row has scrolled away (R-P2EH0).
    pub(super) fn page_note(&self, up: bool) -> bool {
        let Some(menu) = &self.opening else {
            return false;
        };
        let scroll = &menu.frames.scroll;
        let max = scroll.max_offset().y;
        if menu.shown.note.is_none() || max <= px(0.) {
            return false;
        }
        // Overlap pages so a line crossing the edge stays readable.
        let page = scroll.bounds().size.height * 0.875;
        let mut offset = scroll.offset();
        offset.y = (offset.y + if up { page } else { -page }).clamp(-max, px(0.));
        scroll.set_offset(offset);
        true
    }

    /// Follow an edit or a completion. Only the user's gesture can start a new
    /// opening. Keep the original lists as long as anything matches.
    pub(crate) fn change(
        &mut self,
        may_open: bool,
        meta: &SessionMeta,
        idle: bool,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) {
        self.pressed = None;
        let Some(query) = self.draft.kind.query(&self.draft.text) else {
            self.close(window, cx);
            return;
        };
        if self.is_open(window, cx)
            && let Some(menu) = &mut self.opening
            && let Some(shown) = Shown::filtered(&menu.catalog, &self.draft, query)
        {
            shown.reveal(&menu.frames.scroll);
            menu.shown = Rc::new(shown);
            return;
        }
        // This opening is over. The same edit can start another one,
        // e.g. the space after /model when the choices arrived mid-word.
        let next = if may_open {
            let catalog = Catalog::new(meta, idle);
            Shown::filtered(&catalog, &self.draft, query).map(|shown| (catalog, shown))
        } else {
            None
        };
        self.close(window, cx);
        if let Some((catalog, shown)) = next {
            self.open(catalog, shown, window, cx);
        }
    }

    /// Open on the gesture that asked for it, never on a metadata update (R-35JH4).
    fn open(
        &mut self,
        catalog: Catalog,
        shown: Shown,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) {
        let Some(anchor) = self.anchor.clone() else {
            return;
        };
        let mark = Mark::take(cx);
        let frames = Rc::new(MenuFrames::default());
        let view = cx.weak_entity();
        let menu = cx.new(|cx| SlashMenu::new(view.clone(), frames.clone(), cx));
        let container = cx.focus_handle();
        // Escape alone calls this hook. Save before a session switch can drop the view.
        let hook: DismissHook = Rc::new(move |_, cx| {
            let _ = view.update(cx, |view, cx| view.dismiss_slash(cx));
            Dismissal::CloseMenu
        });
        let layer = layers::open_popover(
            Popover::floating(menu, container, anchor).on_dismiss(hook),
            &mark,
            window,
            cx,
        );
        shown.reveal(&frames.scroll);
        self.opening = layer.map(|layer| Opening {
            layer,
            window: window.window_handle(),
            catalog,
            shown: Rc::new(shown),
            frames,
        });
    }

    /// Fill the empty section at delivery, even if several replacements arrive
    /// before the next draw. An exact name arriving late can't move the highlight.
    pub(crate) fn add_commands(&mut self, meta: &SessionMeta) {
        if let Some(menu) = &mut self.opening
            && menu.catalog.add_commands(meta)
            && let Some(query @ Query::Commands { .. }) = query(&menu.shown.draft)
        {
            let entries = menu.catalog.matching(query);
            let shown = Rc::make_mut(&mut menu.shown);
            shown.entries = entries;
            shown.children = child_indexes(&shown.entries);
            // A command Tab wrote can finally be listed. In that case the
            // opening had no highlight to keep and the pick already exists.
            if shown.highlighted.is_none()
                && let Some(pick) = self.draft.kind.pick()
            {
                shown.highlighted = shown
                    .entries
                    .iter()
                    .position(|row| row.same_action(pick))
                    .map(Highlight::Ordinary);
                shown.reveal(&menu.frames.scroll);
            }
        }
    }

    /// An arrow wraps over the rows already shown. Commands appended below them
    /// join the walk only once on screen. Rapid arrows start from the latest pick.
    pub(crate) fn step(&self, vertical: Vertical) -> Option<Entry> {
        let menu = self.opening.as_ref()?;
        let shown = &menu.shown;
        let presented = menu.frames.presented.borrow();
        let count = presented
            .as_ref()
            .filter(|frame| frame.rows.draft == shown.draft)
            .map_or(shown.entries.len(), |frame| frame.rows.entries.len());
        step(shown.highlighted.map(Highlight::index), vertical, count)
            .and_then(|index| shown.entries.get(index).cloned())
    }

    /// A refused click chooses its row too. A subsequent Enter must never
    /// substitute the old default for the command the user just clicked.
    pub(crate) fn highlight(&mut self, row: &Entry, by_arrow: bool) {
        if let Some(menu) = &mut self.opening {
            let shown = Rc::make_mut(&mut menu.shown);
            shown.highlighted = shown
                .entries
                .iter()
                .position(|entry| row.same_action(entry))
                .map(|index| {
                    if by_arrow {
                        Highlight::Arrow(index)
                    } else {
                        Highlight::Ordinary(index)
                    }
                });
            shown.reveal(&menu.frames.scroll);
        }
    }

    /// Keep the wait for a menu still on screen through every edit, even one
    /// that starts and closes another opening before the next presentation.
    /// Only the callback in `begin_frame` can release it.
    fn retire(&mut self, automatic: bool) -> Option<Opening> {
        self.pressed = None;
        let menu = self.opening.take()?;
        if automatic && menu.frames.presented.borrow().is_some() {
            self.closing = Rc::new(Cell::new(true));
        }
        Some(menu)
    }

    /// A user dismissal takes effect immediately. If the menu already lost
    /// its room, closing it must keep Enter waiting for the old rows to go.
    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut App) {
        if let Some(menu) = self.retire(self.lacks_room(window)) {
            layers::close(menu.layer, window, cx);
        }
    }

    /// A snapshot, hidden pane or lost editor ends the opening synchronously.
    /// These updates can run inside the window or outside it, so leave only
    /// removal of the old layer to the end of the update.
    pub(crate) fn interrupt(&mut self, cx: &mut App) {
        if let Some(menu) = self.retire(true) {
            let Opening { layer, window, .. } = menu;
            cx.defer(move |cx| {
                let _ = window.update(cx, |_, window, cx| layers::close(layer, window, cx));
            });
        }
    }

    /// The prompt draws even when no menu fits. Record that absence on
    /// presentation, since the menu itself then gets no prepaint (R-JARBF).
    pub(crate) fn begin_frame(&mut self, window: &Window, cx: &App) {
        if self.closing.get() {
            let closing = self.closing.clone();
            prompt::when_shown(window, move |_, _| closing.set(false));
        }
        if !self.is_open(window, cx) {
            self.opening = None;
            self.pressed = None;
        } else if let Some(menu) = &self.opening {
            let frames = menu.frames.clone();
            if !frames.recorded.take() {
                // A click may not span a frame without the menu, even if the
                // next frame draws every row back at exactly the same place.
                frames.placement.set(frames.placement.get() + 1);
            }
            let shown = menu.shown.clone();
            prompt::when_shown(window, move |_, _| {
                if !frames.recorded.get() {
                    frames.presented.borrow_mut().take();
                    *frames.hidden.borrow_mut() = Some(shown.draft.clone());
                }
            });
        }
    }

    /// The press reaches the last drawn handlers, which may belong to a
    /// replaced opening, an older draft or a conversation behind a reconnect
    /// card. Save it only for a placement that the user has seen settle.
    pub(crate) fn press(
        &mut self,
        drawn_in: &DrawnIn,
        draft: &str,
        connection: u64,
        conversation_shown: bool,
        window: &Window,
        cx: &App,
    ) {
        self.pressed = None;
        if let Some(menu) = &self.opening
            && self.is_open(window, cx)
            && Rc::ptr_eq(&menu.frames, &drawn_in.frames)
            && drawn_in.draft == draft
            && drawn_in.connection == connection
            && conversation_shown
            && self.drawn_rows_shown()
            && menu.frames.moved.get().is_none_or(|at| {
                cx.background_executor().now().saturating_duration_since(at) >= ASK_GUARD
            })
        {
            self.pressed = Some(menu.frames.placement.get());
        }
    }

    /// A press needs one continuous placement. Equal endpoints alone would
    /// allow a move away and back in two draws that hadn't gone up yet.
    pub(crate) fn drawn_rows_shown(&self) -> bool {
        self.opening.as_ref().is_some_and(|menu| {
            let frames = &menu.frames;
            frames.recorded.get()
                && frames.presented.borrow().as_ref().is_some_and(|frame| {
                    frame.placement == frames.placement.get()
                        && frame.offset == frames.scroll.offset().y
                })
        })
    }

    /// Resolve Enter, Tab and a click against this opening (R-51AQN). The view
    /// checks the result against the live offers before acting. `None` consumes
    /// the gesture without running anything, even the literal draft.
    pub(crate) fn target(
        &mut self,
        click: Option<&Entry>,
        window: &Window,
        cx: &mut Context<DirectAgentView>,
    ) -> Option<Target> {
        let pressed = self.pressed.take();
        if self.closing.get() {
            return None;
        }
        if !self.is_open(window, cx) {
            return click.is_none().then_some(Target::Draft);
        }
        let menu = self.opening.as_ref()?;
        let shown = &menu.shown;
        if shown.draft != self.draft.text {
            return None;
        }
        let frames = &menu.frames;
        let presented = frames.presented.borrow();
        let seen = presented
            .as_ref()
            .filter(|frame| frame.rows.draft == shown.draft);
        if let Some(row) = click {
            // GPUI pairs the press and release by row ID. No placement change,
            // including a scroll or a hidden frame, may come between them.
            return (pressed == Some(frames.placement.get())
                && self.drawn_rows_shown()
                && !self.lacks_room(window)
                && seen?.in_view.contains(&row_id(row)))
            .then(|| Target::Row(row.clone()));
        }
        if self.lacks_room(window) {
            // The draft doesn't own Enter while the menu is still on screen.
            return presented.is_none().then_some(Target::Draft);
        }
        if frames.hidden.borrow().as_deref() == Some(&shown.draft) {
            // The key's draw made room, but the screen still shows only the draft.
            return Some(Target::Draft);
        }
        let Some(row) = shown.selected() else {
            return Some(Target::Unhighlighted);
        };
        // An arrow can pick a row and the user can then scroll it away.
        // That pick still runs (R-P2EH0). Tab writes a new draft instead.
        if !matches!(shown.highlighted, Some(Highlight::Arrow(_))) {
            // A fast key after typing can have only its own draw (R-5NHH8).
            // After a wheel scroll, check both it and the last shown frame.
            let id = row_id(row);
            let visible = |frame: &Frame| {
                frame
                    .rows
                    .selected()
                    .is_some_and(|entry| entry.same_action(row))
                    && frame.in_view.contains(&id)
            };
            if seen.is_some_and(|frame| !visible(frame))
                || frames
                    .drawn
                    .borrow()
                    .as_ref()
                    .filter(|frame| frame.rows.draft == shown.draft)
                    .is_some_and(|frame| !visible(frame))
            {
                shown.reveal(&frames.scroll);
                cx.notify();
                return None;
            }
        }
        Some(Target::Row(row.clone()))
    }

    #[cfg(test)]
    pub(crate) fn presented_highlight(&self, draft: &str) -> Option<SharedString> {
        let presented = self.opening.as_ref()?.frames.presented.borrow();
        let frame = presented
            .as_ref()
            .filter(|frame| frame.rows.draft == draft)?;
        frame.rows.selected().map(row_id)
    }

    /// Tests distinguish what the key saw drawn from what reached the screen.
    #[cfg(test)]
    pub(crate) fn visible_rows(&self, draft: &str, presented: bool) -> Option<Vec<SharedString>> {
        let frames = &self.opening.as_ref()?.frames;
        let frame = if presented {
            &frames.presented
        } else {
            &frames.drawn
        };
        frame
            .borrow()
            .as_ref()
            .filter(|frame| frame.rows.draft == draft)
            .map(|frame| frame.in_view.clone())
    }
}

// ---- The menu's view -----------------------------------------------------------------------------------------------

/// Each opening has its own pair of records. GPUI can draw to dispatch a
/// key without showing that frame, so the key and the user can see different
/// scroll positions or even different amounts of room (R-TS3VJ).
#[derive(Default)]
struct MenuFrames {
    scroll: ScrollHandle,
    drawn: RefCell<Option<Frame>>,
    presented: RefCell<Option<Frame>>,
    /// Draft last presented without the menu for lack of room.
    hidden: RefCell<Option<String>>,
    /// Whether the menu recorded a layout in the prompt's current draw.
    recorded: Cell<bool>,
    /// Raised on every move, even one reversed before presentation.
    placement: Cell<u64>,
    /// Keep the last shown edge across a spell without room. Coming back at
    /// the same height needs no guard. Coming back a row lower does.
    bottom: Cell<Option<Pixels>>,
    /// Last time the lower edge moved on screen. A turn ending can lower
    /// the menu by a row just as the user presses (R-51AQN).
    moved: Cell<Option<Instant>>,
}

/// The list's prepaint is the first place its layout and clamped offset are
/// both known. The opening itself identifies the attachment.
#[derive(Clone, PartialEq)]
struct Frame {
    rows: Rc<Shown>,
    in_view: Vec<SharedString>,
    offset: Pixels,
    viewport: Bounds<Pixels>,
    placement: u64,
}

/// Allow for rounding where a row sits exactly at an edge.
const IN_VIEW_SLACK: f32 = 0.5;

impl Frame {
    /// A row taller than the viewport can't be made wholly visible. In that
    /// case scrolling it to the top is enough to let the user choose it.
    fn laid_out(rows: Rc<Shown>, frames: &MenuFrames) -> Self {
        let scroll = &frames.scroll;
        let viewport = scroll.bounds();
        let offset = scroll.offset().y;
        let slack = px(IN_VIEW_SLACK);
        let whole = |bounds: Bounds<Pixels>| {
            let top = bounds.top() + offset;
            top >= viewport.top() - slack
                && (bounds.bottom() + offset <= viewport.bottom() + slack
                    || (bounds.size.height > viewport.size.height && top < viewport.bottom()))
        };
        let in_view = rows
            .entries
            .iter()
            .zip(&rows.children)
            .filter(|(_, child)| scroll.bounds_for_item(**child).is_some_and(whole))
            .map(|(entry, _)| row_id(entry))
            .collect();
        Self {
            rows,
            in_view,
            offset,
            viewport,
            placement: frames.placement.get(),
        }
    }

    /// Arrows move only the highlight. They leave the click targets in place.
    fn places_rows_like(&self, other: &Frame) -> bool {
        self.rows.draft == other.rows.draft
            && self.rows.entries == other.rows.entries
            && self.offset == other.offset
            && self.viewport == other.viewport
    }
}

/// A mouse-down handler can still belong to a frame that an update has
/// invalidated. Check this identity at the press, before trusting the row.
pub(crate) struct DrawnIn {
    draft: String,
    connection: u64,
    frames: Rc<MenuFrames>,
}

/// The editor keeps focus. The popover only draws the rows and takes clicks.
pub(crate) struct SlashMenu {
    view: WeakEntity<DirectAgentView>,
    frames: Rc<MenuFrames>,
    _redraw: Option<Subscription>,
}

impl SlashMenu {
    fn new(
        view: WeakEntity<DirectAgentView>,
        frames: Rc<MenuFrames>,
        cx: &mut Context<Self>,
    ) -> Self {
        let redraw = view
            .upgrade()
            .map(|entity| cx.observe(&entity, |_, _, cx| cx.notify()));
        Self {
            view,
            frames,
            _redraw: redraw,
        }
    }

    /// Admit a draw only if a redraw at the callback would still show those
    /// rows. A key can trigger an early draw, replaced in that same frame
    /// request after the callbacks run (R-TS3VJ).
    fn recorder(
        &self,
        rows: Rc<Shown>,
    ) -> impl Fn(Vec<Bounds<Pixels>>, &mut Window, &mut App) + 'static {
        let frames = self.frames.clone();
        let view = self.view.clone();
        move |_, window, _| {
            frames.recorded.set(true);
            let mut frame = Frame::laid_out(rows.clone(), &frames);
            if frames
                .drawn
                .borrow()
                .as_ref()
                .is_some_and(|old| !old.places_rows_like(&frame))
            {
                frame.placement += 1;
                frames.placement.set(frame.placement);
            }
            // A repeat of the last draw can still need presentation if the
            // wheel moved before its callback and a redraw clamped it back.
            if frames.drawn.borrow().as_ref() == Some(&frame)
                && frames.presented.borrow().as_ref() == Some(&frame)
            {
                return;
            }
            *frames.drawn.borrow_mut() = Some(frame.clone());
            let view = view.clone();
            let frames = frames.clone();
            prompt::when_shown(window, move |_, cx| {
                let stands = view.upgrade().is_some_and(|view| {
                    view.read(cx).slash_shown(cx).as_ref() == Some(&frame.rows)
                });
                if !stands || !frames.recorded.get() {
                    return;
                }
                let mut shown = frames.presented.borrow_mut();
                if let Some(old) = shown.as_ref()
                    && frames.scroll.offset().y != frame.offset
                    && old.rows.draft == frame.rows.draft
                {
                    // A wheel gesture crossed this callback. Count only
                    // rows visible on both sides until the next stable draw.
                    frame.in_view.retain(|row| old.in_view.contains(row));
                }
                let bottom = frame.viewport.bottom();
                if let Some(old) = frames.bottom.replace(Some(bottom))
                    && (old - bottom).abs() > px(IN_VIEW_SLACK)
                {
                    frames.moved.set(Some(cx.background_executor().now()));
                }
                frames.hidden.borrow_mut().take();
                *shown = Some(frame);
            });
        }
    }
}

impl Render for SlashMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(view) = self.view.upgrade() else {
            return div().into_any_element();
        };
        let Some(shown) = view.read(cx).slash_shown(cx) else {
            return div().into_any_element();
        };
        let connection = view.read(cx).connection();
        let agent = view.read(cx).slash_agent();
        let surface = layers::surface(cx).on_children_prepainted(self.recorder(shown.clone()));
        // Where not one row fits above the anchor the layer manager draws none of this ([`MENU_MIN_ROOM`]); where it
        // fits, it caps the height to the room. Both against the frame being drawn, so nothing here measures.
        let list = surface
            .id(MENU_ID)
            .debug_selector(|| MENU_ID.into())
            .role(Role::ListBox)
            .aria_label(MENU_LABEL)
            .flex()
            .flex_col()
            .gap(px(ROW_GAP))
            .p(px(MENU_PAD))
            .w(px(MENU_WIDTH))
            .max_h(px(MENU_MAX_HEIGHT))
            // Shrinkable below its rows' height, so the layer manager's cap to the room above the anchor
            // (`Anchor::capped_to_room_above`) shortens the list, which then scrolls, rather than being cut off. The
            // cap clips nothing outside this surface, so its drop shadow is drawn at every height.
            .flex_shrink(1.)
            .min_h(px(0.))
            .overflow_y_scroll()
            .track_scroll(&self.frames.scroll)
            .text_size(metrics::TEXT_MD);
        // A press anywhere on the list records the menu, draft and connection it was made over, for the release
        // of a click on a row to check ([`Slash::press`], [`Slash::target`]). On the list rather than each row, since
        // the option rows take a click handler only; a press between rows records one too, but no row's click follows
        // it.
        let drawn_in = DrawnIn {
            draft: shown.draft.clone(),
            connection,
            frames: self.frames.clone(),
        };
        let pressing = self.view.clone();
        let list = list.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
            let _ = pressing.update(cx, |view, cx| view.press_slash_menu(&drawn_in, window, cx));
        });
        // Each run of rows of one origin under its quiet header ([`heading_before`]), which [`child_indexes`] counts.
        let palette = theme::palette(cx);
        let mut children: Vec<AnyElement> = Vec::with_capacity(shown.entries.len() + 2);
        for (index, entry) in shown.entries.iter().enumerate() {
            if let Some(origin) = heading_before(&shown.entries, index) {
                children.push(heading(origin, agent, palette));
            }
            let selected = Some(index) == shown.highlighted.map(Highlight::index);
            children
                .push(row(entry.clone(), selected, agent, palette, &self.view).into_any_element());
        }
        // Keep the note inside the scrollable list so even the shortest popover still has room for a row.
        // It follows all the options, leaving their child indexes and the keyboard walk unchanged.
        if let Some(note) = &shown.note {
            children.push(
                div()
                    .id("direct-agent-pick-note")
                    .role(Role::Label)
                    .aria_label(note.accessible_name())
                    .flex_none()
                    .w(px(TEXT_WIDTH))
                    .mx(px(8.))
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.fg_dim))
                    .child(note.clone().named_by_parent())
                    .into_any_element(),
            );
        }
        list.children(children).into_any_element()
    }
}

/// The element id of `entry`'s row: the thing it shows, never its position (R-SAMRN), so its hover help follows it as
/// the filter changes the rows above it.
pub(crate) fn row_id(entry: &Entry) -> SharedString {
    match entry {
        Entry::Builtin(builtin) => format!("{MENU_ID}-{}", builtin.name()).into(),
        Entry::Agent { name, .. } => agent_row_id(name.raw()),
        // A replacement setting can reuse a choice ID. Include the whole action in
        // the frame and element ID so neither a key nor a press can cross that change.
        // Length-prefix the option because both IDs can contain the separator.
        Entry::Choice {
            command,
            option_id,
            id,
            ..
        } => format!(
            "{MENU_ID}-choice-{}-{}-{option_id}-{}",
            command.name(),
            option_id.len(),
            id.raw()
        )
        .into(),
    }
}

/// The stable row ID of an advertised command, independent of its description.
pub(crate) fn agent_row_id(name: &str) -> SharedString {
    format!("{MENU_ID}-command-{name}").into()
}

/// The element id of the section header over `origin`'s rows: one per origin, named by it (R-SAMRN).
pub(crate) fn heading_id(origin: Origin) -> SharedString {
    match origin {
        Origin::Farhelm => format!("{MENU_ID}-heading-farhelm").into(),
        Origin::Agent => format!("{MENU_ID}-heading-agent").into(),
    }
}

/// The element id of the origin pill on the row with id `row`.
pub(crate) fn origin_pill_id(row: &str) -> SharedString {
    format!("{row}-origin").into()
}

/// The element id of the [`CURRENT_TEXT`] pill on the current choice's row, whose id is `row`.
pub(crate) fn current_pill_id(row: &str) -> SharedString {
    format!("{row}-current").into()
}

/// The quiet section header over a run of `origin`'s rows: the component layer's option heading, which labels the run
/// without becoming an option, so the arrows and Enter never land on it.
fn heading(origin: Origin, agent: AgentOrigin, palette: &Palette) -> AnyElement {
    option_heading(heading_id(origin), agent.name(origin), palette)
}

/// A row's pill gives its origin, current mark or selection status.
/// One neutral treatment for every pill, never a warning's colors: an agent's command is no danger in
/// itself, and only telling rows apart matters. It is the quick switcher's "opens New" tag's shape and inks, quiet at
/// rest and inverse on the highlighted row, where the rest cannot be read on the accent fill. It draws app words only,
/// never anything the agent wrote, and is named by its row's label, which carries the same words.
fn row_pill(
    id: SharedString,
    name: &'static str,
    selected: bool,
    palette: &Palette,
) -> impl IntoElement {
    let (ink, edge, ground) = if selected {
        (
            palette.on_fill,
            theme::SELECTED_TEMPLATE_TAG_BORDER,
            theme::SELECTED_TEMPLATE_TAG_GROUND,
        )
    } else {
        (palette.fg_1, palette.border_dim, palette.bg_1)
    };
    div()
        .id(id)
        .flex_none()
        .px(px(PILL_PAD_X))
        .py(px(1.))
        .border(px(PILL_BORDER))
        .border_color(theme::color(edge))
        .bg(theme::color(ground))
        .rounded_full()
        .text_size(px(PILL_TEXT_SIZE))
        .line_height(px(14.))
        .font_weight(PILL_WEIGHT)
        .text_color(theme::color(ink))
        .child(name)
}

/// One row: the command or choice as a host sentence (the agent's parts escaped, R-67S0N) cut at the menu's computed
/// width, named by that sentence, with hover help saying what a click does (a choice's help also names the choice
/// whole, which the cut may hide). Choice marks follow the words in their own pills, out of reach of the cut.
/// A command row also shows whose it is
/// ([`Origin`]): its mark before the words, its pill in a slot of its own after them, and its accessible name opening
/// with the same name ("Farhelm command: /clear — …"), the app's words put before the sentence and never into it
/// (R-N9C6S). A click runs it if the menu and draft it was pressed in, and the connection it was drawn over, still
/// stand ([`Slash::target`]). The floating popover never takes focus (R-RWZ0K), and a click that runs a row brings
/// focus back to the editor if it was elsewhere ([`DirectAgentView::click_slash_entry`]).
fn row(
    entry: Entry,
    selected: bool,
    agent: AgentOrigin,
    palette: &Palette,
    view: &WeakEntity<DirectAgentView>,
) -> OptionRow {
    let id = row_id(&entry);
    let words = HostSentence::new(SharedString::from(format!("{id}-words")));
    let (words, help) = match &entry {
        Entry::Builtin(builtin) => (
            words.text(format!("/{} — {}", builtin.name(), builtin.description())),
            HoverHelp::tooltip(builtin.description()),
        ),
        Entry::Agent { name, description } => {
            let words = words.text("/").host(name);
            let words = match description {
                Some(description) => words.text(" — ").host(description),
                None => words,
            };
            (
                words,
                HoverHelp::tooltip("Send this command to the agent as a prompt"),
            )
        }
        Entry::Choice {
            command,
            id: choice,
            name,
            ..
        } => {
            // The help names the choice whole, which the row may have cut (R-95RYK): the agent's name and ID go in as
            // host parts of a sentence, never formatted into the app's words.
            let help = choice_words(
                HostSentence::new(SharedString::from(format!("{id}-help")))
                    .text(format!("Set the agent's {} to ", command.setting())),
                choice,
                name,
            );
            (choice_words(words, choice, name), HoverHelp::sentence(help))
        }
    };
    let origin = entry.origin();
    // Both marks can belong to one row. Reserve each slot before cutting the name and read the same
    // marks aloud. Neither mark changes which row the arrows, a click or Enter will act on.
    let mut label = words.clone();
    let mut width = TEXT_WIDTH;
    let mut pills = Vec::new();
    if let Entry::Choice {
        active, selection, ..
    } = &entry
    {
        let marks = [
            active.then(|| (current_pill_id(&id), CURRENT_TEXT, CURRENT_WIDTH)),
            selection.map(|mark| (format!("{id}-selection").into(), mark, SELECTION_WIDTH)),
        ];
        for (id, mark, slot) in marks.into_iter().flatten() {
            label = label.text(" · ").text(mark);
            width -= slot + PART_GAP;
            pills.push(pill_slot(slot, row_pill(id, mark, selected, palette)));
        }
    }
    if let Some(origin) = origin {
        label = label.prepend_text(origin_prefix(agent.name(origin)));
    }
    let label = label.accessible_name();
    let content = match origin {
        Some(origin) => {
            let (icon, ink) = agent.mark(origin, selected, palette);
            div()
                .flex()
                .items_center()
                .gap(px(PART_GAP))
                .child(command_glyph(icon, ink))
                .child(
                    div()
                        .flex_none()
                        .w(px(COMMAND_TEXT_WIDTH))
                        .truncate()
                        .child(words.named_by_parent()),
                )
                .child(pill_slot(
                    ORIGIN_WIDTH,
                    row_pill(origin_pill_id(&id), agent.name(origin), selected, palette),
                ))
        }
        None => div()
            .flex()
            .items_center()
            .gap(px(PART_GAP))
            .child(
                div()
                    .flex_none()
                    .w(px(width))
                    .truncate()
                    .child(words.named_by_parent()),
            )
            .children(pills),
    };
    let view = view.clone();
    OptionRow::new(id, label, help, Role::ListBoxOption)
        .in_popover()
        .compact()
        .selected(selected)
        .child(content)
        .on_click(move |_, window, cx| {
            let entry = entry.clone();
            let _ = view.update(cx, |view, cx| view.click_slash_entry(&entry, window, cx));
        })
}

/// A slot `width` wide at a row's right holding `pill` against its right edge. The slot's width is fixed so the words
/// before it can be cut at a computed width (R-44AXK) that never reaches the pill, and it clips a pill wider than
/// itself rather than growing; the tests measure each pill's words against their slot.
fn pill_slot(width: f32, pill: impl IntoElement) -> impl IntoElement {
    div()
        .flex_none()
        .w(px(width))
        .flex()
        .justify_end()
        .overflow_hidden()
        .child(pill)
}

/// `sentence` followed by a choice: its name, then its ID in parentheses when the two differ, both as the agent's
/// escaped parts (R-67S0N). The row and its hover help name a choice alike through this, so the help shows exactly
/// what the row would if it were not cut.
pub(crate) fn choice_words(sentence: HostSentence, id: &HostText, name: &HostText) -> HostSentence {
    let sentence = sentence.host(name);
    if id.raw() == name.raw() {
        sentence
    } else {
        sentence.text(" (").host(id).text(")")
    }
}

/// The words a command row's accessible name opens with, for a row whose origin is named `name`: a screen reader hears
/// whose command it is before its words, which an agent can make match a built-in's exactly (R-QHC43).
pub(crate) fn origin_prefix(name: &str) -> String {
    format!("{name} command: ")
}
