//! The slash-command menu: what typing `/` at the start of a one-line prompt offers, and what each command does
//! (R-QHC43, R-51AQN).
//!
//! ## The draft is the state
//!
//! What the menu shows is derived from the editor's text alone, every time it is drawn ([`query`]), never kept as a
//! stage of its own: `/`, `/mo` or `/model` list the commands, built-ins first (`/clear`, `/model`, `/effort`) and then
//! the ones the agent advertises, filtered by what follows the slash; `/model ` or `/effort ` with a space, optionally
//! followed by more text, lists that setting's advertised choices in the same menu, the active one marked. So
//! Backspace, undo, a paste or a draft restored from an earlier view can never leave the menu showing something the
//! text does not say. The only state besides the text is whether the menu is open, which row is highlighted, whether
//! the user dismissed it, a pick it lost when it closed otherwise ([`LostPick`]), and which agent command name Farhelm
//! last wrote into the draft (Tab's completion, or the leading name of a recalled or put-back prompt) while the draft
//! still holds it ([`Slash`], [`Completed`]).
//!
//! The arrows are the one exception to reading the rows afresh: they step over the rows the user was last shown for
//! this draft ([`Frames`]), not the rows as the agent advertises them now. The agent can withdraw a row between a
//! frame going up and the next key, and GPUI draws a dirty frame to dispatch a key before anyone sees it (R-TS3VJ), so
//! stepping over the live rows could move the highlight onto a row the user never saw there, Farhelm's `/clear`
//! included. An arrow's pick the agent withdraws before any shown frame has drawn it highlighted (already gone at the
//! key, or gone just after) stays the pick, withdrawn, and Enter refuses it rather than reading the draft
//! ([`Slash::unseen_pick`], R-51AQN): the user pressed the arrow to reach a command, never to send the filter they
//! typed, and never saw where it landed.
//!
//! The highlight the user did not choose (the default for the draft) is also held to what was shown: the wheel scrolls
//! the list without moving it, so Enter runs it and Tab completes it only while its row is wholly in view, both in the
//! last frame shown and in the frame drawn for the key ([`Frame`], [`Slash::in_view`]). A row the user chose (the
//! arrows, Tab onto an agent command or a choice, a recalled prompt's own name) is their explicit pick, run scrolled
//! out of view too (R-51AQN; for the arrows, R-P2EH0). Tab onto a built-in keeps no pick, so what the menu then
//! highlights is a default again.
//!
//! A click is held to what was shown more strictly, since it goes by place: it runs a row only if the rows have not
//! moved, nor the menu been hidden, in any frame drawn since the one on screen ([`Slash::press`],
//! [`Slash::placement`]).
//!
//! ## What a command does
//!
//! A row the user runs (Enter, a click) becomes a [`Run`]. Farhelm's `/clear` discards waiting prompts and asks
//! the supervisor for a new conversation (R-QHC43). `/model` and `/effort` either fill the editor so the menu drills
//! down to the choices or, on a choice, set the advertised option. An agent's own command is a prompt. With the menu
//! closed, Enter reads the typed text the same way ([`typed`]): a recognized built-in runs, and any other `/something`
//! (an unadvertised command, a pasted path such as `/etc/hosts`) is a prompt like any other text. An advertised command
//! named as a built-in is therefore reachable only through the menu, where it is a row of its own after the built-ins:
//! a click or Enter on its row, or Tab on it, whose completion Enter then sends as the agent's prompt even once the
//! menu has closed ([`Completed`]). A prompt that went out and comes back (a history walk, a prompt put back after a
//! reattach) is no typed text either: until its leading name is edited, Enter sends it as a prompt again, even when it
//! reads as a built-in ([`put_back`]).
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
//! Precedence on a shared name comes from how the rows are read, not how they are drawn: [`entries`] lists the
//! built-ins first, so a built-in is the default highlight on a typed name ([`default_highlight`]), and [`typed`] runs
//! the built-in for the name with the menu closed. The agent's row of that name runs only when the user picks it
//! explicitly (the arrows, a click, Tab, or a recalled prompt, [`Completed`]).
//!
//! Section headers sit among the list's children, so a row's place in the list is not its index among the rows: the
//! scroll and the frame record go by [`Rows::children`], never the row index. Scrolling brings the highlighted row,
//! not its header, into view, so in a list long enough to scroll, a highlight that wraps to `/clear` or moves up into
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
//! ([`Slash::lacks_room`]) when a key arrives. The view opens it from the editor's `TextInputEvent::Changed`, the one
//! event a user's edit sends and `set_text` does not, and catches Tab as `actions::FocusNext` on its way down.
//!
//! ## Host text
//!
//! Command names and descriptions and choice names and IDs are the agent's, so every row draws them through a host
//! sentence, escaped, and names the row by that sentence (R-67S0N). The raw values go back to the agent only: in the
//! prompt an agent command sends and in a `SetConfigOption`'s IDs. Tab puts a command or choice in the editor in its
//! escaped spelling ([`farhelm_proto::text::escaped`]), never raw, since the editor draws its text as it is and a
//! direction override or an invisible character there would hide what the draft says (R-TVR0D). Sending reads a choice
//! back by its escaped ID as well as its raw one. A command's name goes back raw only through the view's record of a
//! name Farhelm itself wrote into the draft ([`Completed`]); text the user typed or pasted goes out as written, even
//! when it looks exactly like an escaped name. The editor cannot tell the two apart by their text: a literal `<U+202E>`
//! typed by the user is not escaped again when shown, so it reads the same as the escaped spelling of a real U+202E.
//! For an ordinary name the two spellings are the same and nothing changes.

use farhelm_proto::SessionLaunch;
use farhelm_proto::direct_agent::{
    ConfigCategory, ConfigChoice, ConfigOption, DIRECT_AGENT_MAX_ID_BYTES, SessionMeta,
};
use farhelm_proto::text::{escaped, needs_spelling_out};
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

/// The line a menu shows when nothing matches any more (the agent withdrew what was shown while it was open).
pub(crate) const EMPTY_TEXT: &str = "No matching command";

/// The element id of the [`EMPTY_TEXT`] line, which carries the status role and its words as its name, as the quick
/// switcher's "No sessions match" does: bare text in a div reaches no accessibility node, so a screen reader would meet
/// an empty list and nothing saying why (R-R6TZG). Unlike the quick switcher's, this line sits inside the list box (the
/// menu surface itself), which some screen readers may announce as an empty list before reaching it.
pub(crate) const EMPTY_ID: &str = "direct-agent-slash-empty";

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
/// drawn one: Escape dismisses its pick, a press outside leaves it as a lost one ([`Closed`]).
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
/// width, decides whether a pill fits its slot ([`ORIGIN_WIDTH`], [`CURRENT_WIDTH`]).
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

/// The width the current choice's name is cut to: [`TEXT_WIDTH`] less its pill's slot and the gap before it. The other
/// choices keep the whole [`TEXT_WIDTH`], having no pill to make room for.
const CURRENT_CHOICE_TEXT_WIDTH: f32 = TEXT_WIDTH - CURRENT_WIDTH - PART_GAP;

/// The name the menu gives Farhelm's own commands: their section header, their pill and the start of their accessible
/// names.
pub(crate) const FARHELM_NAME: &str = "Farhelm";

/// The name for the agent when the session's launch is not known yet (its row not listed): never a guess at a harness.
pub(crate) const UNKNOWN_AGENT_NAME: &str = "Agent";

// ---- The draft's reading -------------------------------------------------------------------------------------------

/// A command Farhelm runs itself rather than sending to the agent. The menu lists them first, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Builtin {
    Clear,
    Model,
    Effort,
}

impl Builtin {
    /// Every built-in, in the menu's order.
    pub(crate) const ALL: [Builtin; 3] = [Builtin::Clear, Builtin::Model, Builtin::Effort];

    /// The command's name, without the slash.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Builtin::Clear => "clear",
            Builtin::Model => "model",
            Builtin::Effort => "effort",
        }
    }

    /// The menu cuts long rows at the edge. Keep the loss of queued prompts first so it survives that cut.
    fn description(self) -> &'static str {
        match self {
            Builtin::Clear => "Discard queued prompts and start a new conversation if idle",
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
/// [`entries`] reads it (R-7KPFS), so a row, its hover help and its accessible name can only draw it escaped. The raw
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
    },
}

/// The first advertised option a value command sets, if the agent offers one.
fn option_for(command: Builtin, meta: &SessionMeta) -> Option<&ConfigOption> {
    let category = command.category()?;
    meta.config_options
        .iter()
        .find(|option| option.category == category)
}

/// The rows `query` lists against what the agent advertises, in the menu's order.
///
/// Commands match by name prefix, ignoring case, as a command line completes; built-ins come first. An advertised
/// command that shares a built-in's name is listed too, after the built-ins, as the agent's: R-QHC43 promises every
/// command the agent advertises, and the menu is the one place it can be reached, since the name typed with the menu
/// closed runs the built-in ([`typed`]). Its row id differs from the built-in's ([`row_id`]). Choices match where their
/// name or ID contains the filter, ignoring case, since a model's name may start with its family (`Gemini 4 Neon`).
/// Advertised entries keep the agent's order, each name or ID once (the rows' ids are made from them, R-SAMRN).
pub(crate) fn entries(query: Query<'_>, meta: &SessionMeta) -> Vec<Entry> {
    match query {
        Query::Commands { filter } => {
            let filter = filter.to_lowercase();
            let mut seen: Vec<&str> = Vec::new();
            let builtins = Builtin::ALL
                .into_iter()
                .filter(|builtin| builtin.name().starts_with(&filter))
                .map(Entry::Builtin);
            let mut entries: Vec<Entry> = builtins.collect();
            for command in &meta.commands {
                if seen.contains(&command.name.as_str())
                    || !command.name.to_lowercase().starts_with(&filter)
                {
                    continue;
                }
                seen.push(&command.name);
                entries.push(Entry::Agent {
                    name: HostText::from_host(command.name.as_str()),
                    description: command.description.as_deref().map(HostText::from_host),
                });
            }
            entries
        }
        Query::Choices { command, filter } => {
            let Some(option) = option_for(command, meta) else {
                return Vec::new();
            };
            let filter = filter.to_lowercase();
            let mut seen: Vec<&str> = Vec::new();
            let mut entries = Vec::new();
            for choice in &option.choices {
                // The escaped spellings count too: Tab puts a choice's escaped ID in the editor, and the row it came
                // from must still be listed under it.
                let matches = [
                    choice.name.clone(),
                    choice.id.clone(),
                    escaped(&choice.name),
                    escaped(&choice.id),
                ]
                .iter()
                .any(|spelling| spelling.to_lowercase().contains(&filter));
                if !matches || seen.contains(&choice.id.as_str()) {
                    continue;
                }
                seen.push(&choice.id);
                entries.push(Entry::Choice {
                    command,
                    option_id: option.id.clone(),
                    id: HostText::from_host(choice.id.as_str()),
                    name: HostText::from_host(choice.name.as_str()),
                    active: choice.id == option.current,
                });
            }
            entries
        }
    }
}

/// The row a menu for `query` over `entries` highlights before the user moves it. In a choice list, the choice the
/// typed filter names exactly comes first ([`exact_rank`], the same precedence Enter with the menu closed uses), so
/// `/model pro` highlights `pro` even while a longer `pro-preview` is the active one; then the active choice, so Enter
/// alone keeps the setting; and otherwise the first row.
pub(crate) fn default_highlight(query: Query<'_>, entries: &[Entry]) -> usize {
    let exact = match query {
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
/// menu's highlight ([`default_highlight`]) and Enter with the menu closed ([`typed`]), so the two never pick different
/// choices for one draft.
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

/// The session's agent as the menu marks and names the commands it advertises: its harness mark and the harness's
/// product name, both answered by [`crate::harness`] from the session's launch, so this menu never decides anything per
/// harness itself (R-48XTJ) and marks the agent as its session row does. Owned by the view, which reads the launch
/// from the session's row ([`AgentOrigin::of`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AgentOrigin {
    glyph: HarnessGlyph,
    name: &'static str,
}

impl AgentOrigin {
    /// The agent of a session launched as `launch`, or, while the session's row is not listed (`None`), the Terminal
    /// mark and a plain "Agent", which claim no particular harness.
    pub(crate) fn of(launch: Option<&SessionLaunch>) -> Self {
        match launch {
            Some(launch) => AgentOrigin {
                glyph: harness::launch_glyph(launch),
                name: launch
                    .agent_type()
                    .map_or(UNKNOWN_AGENT_NAME, harness::name),
            },
            None => AgentOrigin {
                glyph: HarnessGlyph::Terminal,
                name: UNKNOWN_AGENT_NAME,
            },
        }
    }

    /// The name the menu gives commands of `origin`: their section header, their pill and the start of their
    /// accessible names.
    pub(crate) fn name(self, origin: Origin) -> &'static str {
        match origin {
            Origin::Farhelm => FARHELM_NAME,
            Origin::Agent => self.name,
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
    /// Discard waiting prompts even if the agent cannot start a fresh conversation (R-QHC43).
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
            Refusal::NoOption(command) => {
                let setting = command.setting();
                let article = if setting.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    "an"
                } else {
                    "a"
                };
                HostSentence::new(id).text(format!(
                    "This agent doesn't have {article} {setting} setting."
                ))
            }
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

    /// The raw agent command name the prompt this row runs goes out under ([`Sent::Command`], which the view records for
    /// every prompt it sends); `None` for Farhelm's own rows and for choices, which send no prompt.
    pub(crate) fn command_name(&self) -> Option<&str> {
        match self {
            Entry::Agent { name, .. } => Some(name.raw()),
            Entry::Builtin(_) | Entry::Choice { .. } => None,
        }
    }

    /// What plain Tab puts in the editor for this row: the command, with a space after one that takes more (a value
    /// command, an agent's command), or a choice spelled as the command and its ID. The agent's parts are in their
    /// escaped spelling, never raw (see "Host text" in the module docs); sending reads them back.
    ///
    /// An agent's command named as a built-in is the exception: without a space the menu stays open over the same
    /// rows, with the agent's row still picked, so the user sees which `/clear` Enter will run. Enter sends what Tab
    /// completed while that row stays picked, and once the menu has closed over it ([`Completed`]); a menu a later edit
    /// opens again over the intact name has that row picked again ([`Completed::row_id`]).
    pub(crate) fn completion(&self) -> String {
        match self {
            Entry::Builtin(Builtin::Clear) => "/clear".to_owned(),
            Entry::Builtin(command) => command.drill_down(),
            Entry::Agent { name, .. } if Builtin::named(name.raw()).is_some() => {
                format!("/{}", name.raw())
            }
            Entry::Agent { name, .. } => format!("/{} ", escaped(name.raw())),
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
/// name put characters the user never saw into what they send (R-P8XKC, R-TVR0D). Only a name Farhelm itself put in
/// the editor is read back, and the view does that through the record it keeps of it ([`Completed`]), before ever
/// calling this.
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

/// What the view recorded about a prompt when it sent it, which says where the prompt's leading command name ends
/// ([`put_back`]). The view records it for every prompt it sends and keeps the most recent ones for the UI session
/// (`drafts::note_sent`), keyed by the exact text sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sent<'a> {
    /// It went out as the agent's command of this raw name, followed by the rest of the text: a click on the
    /// command's row, Tab's completion, or a recalled or put-back prompt read back to the raw name.
    Command(&'a str),
    /// It went out as the user typed or pasted it, with no agent command name Farhelm wrote: every character in it is
    /// the user's own.
    Typed,
    /// Nothing recorded: a prompt from before this UI session, from another viewer, or one too old to be kept.
    Unknown,
}

/// `prompt` as the editor shows it when the view puts a prompt that went out (one the user submitted: sent, on its way
/// or still queued) back in the editor (a history walk, a prompt put back after a reattach), with the record that keeps
/// it a prompt: until its leading name is edited, Enter sends it to the agent again, never as one of Farhelm's own
/// commands (R-P8XKC, R-51AQN). Without the record an agent's own `/clear`, sent as a prompt and then recalled or put
/// back after a lost connection, would read as typed text, and Enter would run Farhelm's `/clear` and discard the
/// queued prompts where the user meant to send it again. The record is `None` only for a prompt that does not start
/// with `/` and a name, which Enter reads as a prompt anyway.
///
/// ## Where the name ends
///
/// A command name can hold spaces, so the first word is not the name: an agent command named `review`, a space, U+202E
/// and `all` sends that whole name after the slash, and escaping only `review` would leave the direction override raw
/// in the editor (a trailing review found exactly that). The whole name is written in its escaped spelling, as Tab
/// writes an advertised command's name, so no invisible or direction-changing character the agent chose sits in the
/// editor unseen (R-TVR0D, R-67S0N), and a name spelled with literal escape notation keeps the escape the escaping
/// gives its `<U+`, so it never reads as another command's escaped name. What follows the name is the user's and
/// stays as it was: a joined emoji or a right-to-left mark in the arguments is text, not a spoof, and goes out again
/// byte for byte. Both come from one reading of the prompt, because the record holds only while the editor's text
/// starts with exactly the spelling written here ([`Completed::intact`]).
///
/// The prompt alone does not say where the name ends, so `sent`, what the view recorded when it sent the prompt,
/// decides first. [`Sent::Command`] names the command, whether or not the agent still advertises it, which covers a
/// command withdrawn since. [`Sent::Typed`] says no agent wrote any of it: the prompt comes back exactly as it went,
/// with a record over its first word that reads back to the same bytes (or over all of it where it reads as one of
/// Farhelm's choice queries, below), so Enter still sends it as a prompt.
///
/// With nothing recorded ([`Sent::Unknown`]), the commands the agent advertises now decide: the longest one the prompt
/// starts with, followed by whitespace or nothing, is the name ([`advertised_name`]). That proves the boundary only
/// while nothing hidden follows it in [`possible_name`]: the agent may have withdrawn a longer command that shared its
/// first words (`review` and `review <U+202E>all`), and the hidden character may then be part of that name, not text
/// the user typed after `review`. Without such proof (no advertised command fits, or something hidden follows the one
/// that does), a prompt with nothing hidden in that stretch has nothing to show escaped and gets the first-word reading
/// a cleared draft gets ([`put_back_draft`]): the record of its first word keeps it a prompt even after its arguments
/// are edited away, so an old `/clear the cache` cut back to `/clear` still goes out as text rather than as Farhelm's
/// own /clear. When something in the stretch is hidden, the name is taken to run as far as any name could
/// ([`possible_name`]). That stretch is shown escaped as a whole, arguments included, and recorded as the name, so
/// nothing hidden sits unseen and no command is assumed. The
/// record then reads back to the raw text only if the agent advertises a command spelled as that whole stretch, which
/// sends exactly the prompt that went out ([`Completed::run`]); otherwise the escaped spelling goes out as shown. This
/// is the one case where the user's own hidden characters (a joined emoji's U+200D, say) come back escaped and go out
/// as notation, and only for prompts this UI session holds no record of.
///
/// Since the stretch runs over the arguments, editing any of them ends its record, and the draft would then read as
/// typed: an old `/clear` and a joined emoji, its escaped emoji deleted, would run Farhelm's /clear. So that record
/// carries a fallback ([`Completed::fallback`]): the first-word reading the prompt would get with nothing hidden,
/// taken over the text as shown. Its name is the first word's shown spelling, so it keeps the prompt a prompt
/// through edits after that word and never reads an escaped spelling back to a raw name (R-3K9DF).
///
/// A prompt that reads as one of Farhelm's choice queries once shown (`/model pro`, which only an agent command whose
/// name holds a space sends) is recorded whole, name and value: a record of a shorter name would end as soon as the
/// view saw the query ([`Completed::tail`]), and Enter would set the model rather than send the prompt. So is one whose
/// escaped stretch was cut at a name's longest length inside a word: a record of the stretch alone would never be
/// intact, since text runs on from it, and the draft would then read as typed (`/model x` U+202E and a long value would
/// set the model).
///
/// ## Escaped exactly once
///
/// The escaping is not idempotent (a literal `<U+` gains an escape of its own), so it must meet each name exactly once.
/// `prompt` is always the raw text of a prompt that went out: entries already in the editor's spelling, such as a draft
/// cleared with Ctrl+C after Tab completed a command, never come here, but keep the record they were cleared with or go
/// through [`put_back_draft`], which escapes a first word only when it holds a hidden character. So a name this reading
/// places, from a record or an advertised command, is escaped in full, literal openers included: an agent may advertise
/// both `evil` U+202E `cmd` and the literal `evil<U+202E>cmd`, and only that keeps the second from showing as the
/// first's escaped spelling (R-3K9DF). A prompt sent as shown once its command was withdrawn (`/evil<U+202E>cmd x`) is
/// raw text too, and is recorded as typed, so within the UI session that sent it it comes back as it went; only as
/// older history without that record, while the agent advertises a command spelled exactly so, is it read as that
/// command's prompt and shown as Tab writes that command. The
/// first-word reading escapes nothing, for [`Sent::Typed`] and for a prompt with no record whose name nothing proves
/// and nothing in which is hidden: that text is the user's own, or at least not shown to be the agent's, and it goes
/// out again as it went.
pub(crate) fn put_back(
    prompt: &str,
    sent: Sent<'_>,
    meta: &SessionMeta,
) -> (String, Option<Completed>) {
    let Some(rest) = prompt.strip_prefix('/') else {
        return (prompt.to_owned(), None);
    };
    match sent {
        Sent::Command(name) if rest.strip_prefix(name).is_some_and(ends_name) => {
            reading(rest, name.len())
        }
        Sent::Typed => first_word(prompt, rest, false),
        Sent::Command(_) | Sent::Unknown => {
            let possible = possible_name(rest);
            // `/` alone names no command. `/ x` might, since a name may itself start with a space, so the advertised
            // commands are asked first. Where none fits and nothing is hidden, `first_word` finds no word and leaves the
            // prompt as it is, with no record.
            if rest.is_empty() {
                return (prompt.to_owned(), None);
            }
            let advertised = advertised_name(rest, meta).filter(|name| {
                possible
                    .get(name.len()..)
                    .is_some_and(|after| !hidden(after))
            });
            match advertised {
                Some(name) => reading(rest, name.len()),
                // Nothing to show escaped: the first word's record keeps it a prompt through edits after it.
                None if !hidden(possible) => first_word(prompt, rest, false),
                None => {
                    let (shown, record) = reading(rest, possible.len());
                    // The stretch's record ends at any edit inside it, arguments included; the first-word reading of
                    // the text as shown then takes over, so the prompt stays one while its first word is intact.
                    let fallback = shown
                        .strip_prefix('/')
                        .and_then(|shown_rest| first_word(&shown, shown_rest, false).1)
                        .map(Box::new);
                    let record = record.map(|record| Completed { fallback, ..record });
                    (shown, record)
                }
            }
        }
    }
}

/// A prompt as the editor shows it with its leading name the first `name_len` bytes of `rest` (the prompt without its
/// slash), and the record over that name: [`put_back`]'s reading once it knows where the name ends.
///
/// The name is written exactly as Tab writes it, [`escaped`] in full, literal `<U+` openers included; `rest` is always
/// raw, so that escapes it exactly once ([`put_back`], "Escaped exactly once").
fn reading(rest: &str, name_len: usize) -> (String, Option<Completed>) {
    let (name, tail) = rest.split_at(name_len);
    let spelled = format!("/{}", escaped(name));
    let shown = format!("{spelled}{tail}");
    let choices = |text: &str| matches!(query(text), Some(Query::Choices { .. }));
    let record = if (choices(&shown) && !choices(&spelled)) || !ends_name(tail) {
        Completed {
            name: rest.to_owned(),
            spelled: shown.clone(),
            restored: true,
            fallback: None,
        }
    } else {
        Completed {
            name: name.to_owned(),
            spelled,
            restored: true,
            fallback: None,
        }
    };
    (shown, Some(record))
}

/// The reading by the prompt's first whitespace-delimited word, for text the user wrote: a prompt sent as typed
/// ([`Sent::Typed`], `escape` false, so it comes back byte for byte), an old prompt with nothing hidden whose name
/// nothing proves (also `escape` false), and a draft cleared with Ctrl+C ([`put_back_draft`], `escape` true, as before
/// multiword names were read). With `escape`, only a first word holding a hidden character is escaped: a cleared draft
/// is already in the editor's spelling, and escaping a literal `<U+` the user sees there would change their text. A
/// prompt that reads as one of Farhelm's choice queries is recorded whole and left as it is.
fn first_word(prompt: &str, rest: &str, escape: bool) -> (String, Option<Completed>) {
    let word_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let (word, tail) = rest.split_at(word_end);
    if word.is_empty() {
        return (prompt.to_owned(), None);
    }
    if matches!(query(prompt), Some(Query::Choices { .. })) {
        let record = Completed {
            name: rest.to_owned(),
            spelled: prompt.to_owned(),
            restored: true,
            fallback: None,
        };
        return (prompt.to_owned(), Some(record));
    }
    let spelled = if escape && hidden(word) {
        format!("/{}", escaped(word))
    } else {
        format!("/{word}")
    };
    let shown = format!("{spelled}{tail}");
    let record = Completed {
        name: word.to_owned(),
        spelled,
        restored: true,
        fallback: None,
    };
    (shown, Some(record))
}

/// Whether `text` holds an invisible or direction-changing character the editor must not show raw: exactly what
/// [`escaped`] would spell out, a literal `<U+` aside, so the two never disagree about a name (R-51AQN).
fn hidden(text: &str) -> bool {
    needs_spelling_out(text)
}

/// Whether `after`, what follows a command name in a prompt, ends the name there: nothing, or whitespace.
fn ends_name(after: &str) -> bool {
    after.is_empty() || after.starts_with(char::is_whitespace)
}

/// The longest command the agent advertises that `rest` (a prompt without its slash) starts with, ended by whitespace
/// or the prompt's end, as `rest`'s own slice; `None` when no advertised command fits. [`put_back`] trusts it as the
/// name only when nothing hidden follows it in [`possible_name`].
fn advertised_name<'a>(rest: &'a str, meta: &SessionMeta) -> Option<&'a str> {
    meta.commands
        .iter()
        .map(|command| command.name.as_str())
        .filter(|name| rest.strip_prefix(name).is_some_and(ends_name))
        .max_by_key(|name| name.len())
        .map(|name| &rest[..name.len()])
}

/// The longest stretch at the start of `rest` (a prompt without its slash) that some command's name could fill. The
/// proto crate refuses a command name of more than [`DIRECT_AGENT_MAX_ID_BYTES`] or one holding a control character
/// (R-77XBE), so the stretch ends at that many bytes (on a character boundary) or at the first tab or control line
/// break (line feed, carriage return and the like), whichever comes first. U+2028 and U+2029 break lines without
/// being controls, so a name may hold them and the stretch runs through them. A control that is not whitespace cannot
/// be in a name either, but it is hidden, so leaving it inside the stretch shows it escaped rather than raw.
fn possible_name(rest: &str) -> &str {
    let end = rest
        .find(|ch: char| ch.is_control() && ch.is_whitespace())
        .unwrap_or(rest.len())
        .min(DIRECT_AGENT_MAX_ID_BYTES);
    &rest[..rest.floor_char_boundary(end)]
}

/// `text` as the editor shows a draft cleared with Ctrl+C that comes back with no record of its own: one the user
/// typed, rather than one whose name Farhelm wrote. A draft never went out, so it stays typed text, which Enter reads
/// as typed: a `/clear` the user typed and cleared still runs Farhelm's `/clear` when recalled (R-51AQN). It is read
/// by its first word, as [`put_back`] read every prompt before it learned where multiword names end: the user's own
/// arguments stay as they were, and only a first word that had to be escaped keeps its record, so that a raw invisible
/// character pasted into the draft goes out as it was, rather than in the spelling the editor shows, while the agent
/// advertises a command of that name. No agent text reaches a draft without a record of the name Farhelm wrote there,
/// so nothing here needs the multiword reading.
pub(crate) fn put_back_draft(text: &str) -> (String, Option<Completed>) {
    let Some(rest) = text.strip_prefix('/') else {
        return (text.to_owned(), None);
    };
    let (shown, record) = first_word(text, rest, true);
    (
        shown,
        record.filter(|record| record.spelled[1..] != record.name),
    )
}

// ---- A command name Farhelm wrote into the draft -------------------------------------------------------------------

/// The agent command name Farhelm last wrote into the draft itself, kept because the draft's text alone cannot say
/// what the user picked. It is the only way a name in the editor's escaped spelling goes back to the agent raw: text
/// the user typed or pasted is sent exactly as written, even when it spells an advertised command the way Tab would
/// (R-P8XKC, R-TVR0D). Two things write such a name.
///
/// Plain Tab on an agent command ([`Completed::of`]), so that Enter sends what the user picked even after the menu has
/// closed (R-51AQN). Most agent commands close the menu as they complete, since the space after the name makes the
/// draft no menu query, and that drops the highlighted row. Without this record Enter would read the draft as typed,
/// and the agent's choice of name decides what that means: an advertised `clear ` (spaces are legal in a name)
/// completes to `/clear  `, which trimming reads as Farhelm's `/clear`, discarding queued prompts where the user picked
/// a prompt for the agent.
///
/// The leading name of a prompt that went out and that the view puts back in the editor (a history walk, a prompt put
/// back after a reattach, [`put_back`]): the prompt went to the agent, and sending it again sends it the same way,
/// with the raw name while the agent still advertises the command and as shown once it does not, but never as one of
/// Farhelm's own commands, whatever its text reads as.
///
/// For a name the escaping had to change, a paste over any part of it, or of text that spells it anywhere in the draft,
/// ends the record even when it puts back the very same characters ([`Completed::pasted_over`]): the name is then the
/// user's text, and typed or pasted text goes out as written. Typing over it ends it as any edit of the name does,
/// except a key that replaces a selected character with itself, which leaves the text as it was and reports no change
/// at all.
///
/// The record holds while the draft still starts with the name exactly as it was written, followed by whitespace or
/// nothing ([`Completed::tail`]). Typing arguments after it keeps it, unless they turn the draft into one of
/// Farhelm's own choice queries (after an agent's `model`, `/model pro`, or `/model ` with only a space typed); any edit
/// inside the name ends it for good, since the view drops a record the draft no longer bears out as soon as it sees the
/// change, so the same text typed again later is the user's own and goes out literally. The one record that hands over
/// rather than ending is an old prompt's whose name [`put_back`] could not place: its first word, as shown, takes over
/// ([`Completed::fallback`]).
///
/// While it holds, the record is also the menu's pick: an edit that opens the menu again over the intact name (a
/// Backspace over the space after it) highlights the command's row ([`Completed::row_id`]), and an arrow that leaves
/// the highlight on that row (in a menu of that one row) keeps it. Otherwise the reopened menu's default highlight
/// could be Farhelm's own `/clear`, and Enter would run that while the menu is drawn and send the agent's prompt when
/// it is hidden or dismissed. A name that itself reads as one of Farhelm's choice queries keeps the menu closed instead
/// ([`Completed::keeps_menu_closed`]), since that menu could not list its row. A record that came back with a prompt
/// survives any arrow: it is the prompt the user sent, not a pick, and only an edit or a Tab completion (which leaves
/// the completed agent row's own record, or none for Farhelm's rows) ends it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Completed {
    /// The command's raw name, as the agent advertised it: what a click on its row sends. For a restored prompt whose
    /// name [`put_back`] could not place, the raw stretch a name could fill, or the whole prompt after its slash where
    /// that prompt reads as one of Farhelm's choice queries or the stretch was cut inside a word (at a name's longest
    /// length, so the prompt's text runs on from it); either reads back to exactly the text that went out. For that
    /// record's fallback ([`Completed::fallback`]), the first word as shown, which reads back to the editor's own text.
    name: String,
    /// What Farhelm wrote for the name: `/` and the name's escaped spelling, without any space Tab added after it (for a
    /// prompt recorded whole, the whole prompt as shown).
    spelled: String,
    /// Whether the name came back with a prompt rather than from Tab. Whitespace after a restored name is the prompt's
    /// own and is sent with it; after a Tab completion it is Tab's space, and goes, as a click on the row sends none.
    /// A restored prompt also stays a prompt once the agent withdraws the command, where Tab's pick of a row is gone.
    restored: bool,
    /// The record that takes over once an edit or a paste ends this one ([`Completed::fallback`]). Only a restored
    /// prompt whose name [`put_back`] could not place has one: the first-word reading of the prompt as shown. Its name
    /// is its own shown spelling, so it reads back to the very text in the editor, and no paste ends it
    /// ([`Completed::pasted_over`]). It has no fallback of its own.
    fallback: Option<Box<Completed>>,
}

impl Completed {
    /// The record for `entry`'s completion; `None` for a built-in or a choice, whose rows say all Enter needs.
    pub(crate) fn of(entry: &Entry) -> Option<Completed> {
        match entry {
            Entry::Agent { name, .. } => Some(Completed {
                name: name.raw().to_owned(),
                spelled: format!("/{}", escaped(name.raw())),
                restored: false,
                fallback: None,
            }),
            Entry::Builtin(_) | Entry::Choice { .. } => None,
        }
    }

    /// What follows the completed name in `draft`, or `None` once the name is no longer there as Tab wrote it, or runs
    /// on into other text (`/foox` after completing `/foo`, which names some other command).
    ///
    /// Also `None` once the user's typing turns the draft into one of Farhelm's choice queries: an agent command named
    /// `model` completes to `/model`, and a space or a value typed after it (`/model pro`) brings up Farhelm's model
    /// choices. That menu owns the draft from then on, so Enter does what its rows show whether or not they fit on
    /// screen, rather than running Farhelm's choice when the menu is drawn and the agent's prompt when it is not. A
    /// command whose own name already reads as such a query (an agent's `model x`, completed as `/model x `) is not
    /// affected: Tab wrote that query, and the user picked the agent's command.
    fn tail<'a>(&self, draft: &'a str) -> Option<&'a str> {
        let choices = |text: &str| matches!(query(text), Some(Query::Choices { .. }));
        if choices(draft) && !choices(&self.spelled) {
            return None;
        }
        let rest = draft.strip_prefix(self.spelled.as_str())?;
        (rest.is_empty() || rest.starts_with(char::is_whitespace)).then_some(rest)
    }

    /// Whether `draft` still holds the completed name as Tab wrote it.
    pub(crate) fn intact(&self, draft: &str) -> bool {
        self.tail(draft).is_some()
    }

    /// Whether the menu must stay closed over `draft`: the name as Farhelm wrote it already reads as one of Farhelm's
    /// choice queries (an agent's `model pro`, written `/model pro`), and Enter sends the agent's command on the
    /// strength of this record ([`Completed::run`]). The menu would list Farhelm's choices, never the agent's row, so
    /// it would show rows Enter does not run (R-51AQN). Once Enter would read the draft as typed instead (Tab's pick
    /// of a command the agent withdrew), the menu shows those choices again, since Enter then runs them.
    pub(crate) fn keeps_menu_closed(&self, draft: &str, meta: &SessionMeta) -> bool {
        matches!(query(&self.spelled), Some(Query::Choices { .. }))
            && self.run(draft, meta).is_some()
    }

    /// Whether pasting `pasted` over `selection` (the active selection, a byte range of the draft, empty at the caret)
    /// may put the user's own text where Farhelm wrote the name, so that the record no longer says who wrote it. The
    /// text alone cannot say: a paste of the same characters over the name leaves a draft that still starts with it,
    /// though the name in it is then the user's (R-3K9DF).
    ///
    /// True when the selection starts inside the name, and also whenever the pasted text holds the name's spelling,
    /// wherever it lands. The editor reports only its active selection, while the composer can carry further cursors
    /// (Alt+click) that a paste writes at too, so a paste before the slash at a second cursor would otherwise go
    /// unseen. The second test errs toward sending the draft literally, never toward the raw name; a paste after the
    /// name that does not spell it, such as an argument after Tab, leaves the record as it was.
    ///
    /// Always false for a name the escaping leaves as it is (`clear`, `review`): reading it back changes nothing that
    /// is sent, so a paste cannot smuggle anything in, and the record is then only the user's pick of the agent's
    /// command, or a prompt that went out, which typing after the name leaves alone too. Ending it there would be
    /// worse than useless: paste an argument naming `clear` after the agent's `clear ` and delete it again, and the
    /// draft would read as Farhelm's own `/clear` (R-P8XKC). So a paste that puts the same name back over it (select
    /// all, paste `/clear`) keeps the record where typing the same text ends it; Enter then sends the agent's prompt,
    /// never Farhelm's command in its place.
    ///
    /// One multi-cursor case stays unseen: a paste at a second cursor of the very characters it replaces inside the
    /// name, which leaves the name as Farhelm wrote it. The pasted text itself is always known by then, since the
    /// editor's owner reads the clipboard before any text goes in ([`TextInput::on_paste`]).
    ///
    /// [`TextInput::on_paste`]: crate::components::TextInput::on_paste
    pub(crate) fn pasted_over(&self, selection: &std::ops::Range<usize>, pasted: &str) -> bool {
        // `spelled` is `/` and the escaped name; the escaped name without its slash is what a paste can repeat.
        let name = &self.spelled[1..];
        if name == self.name {
            return false;
        }
        selection.start < self.spelled.len() || pasted.contains(name)
    }

    /// Whether the record came back with a prompt that went out (a history walk, a reattach) rather than from Tab.
    pub(crate) fn restored(&self) -> bool {
        self.restored
    }

    /// The record that stands in once the draft no longer bears this one out, or a paste ended it; `None` for every
    /// record but an unplaced restored name's. The caller still checks it against the draft ([`Completed::intact`]):
    /// a first word edited too leaves no record, and the draft reads as typed.
    ///
    /// The stretch [`put_back`] records for a prompt whose name it could not place runs over the user's arguments, so
    /// without this an edit to them would end the prompt's intent while its first word still stood, and Enter could
    /// run Farhelm's /clear where the user meant to send the prompt again (R-P8XKC, R-51AQN).
    pub(crate) fn fallback(self) -> Option<Completed> {
        self.fallback.map(|fallback| *fallback)
    }

    /// The id of the command's menu row ([`row_id`]), which the menu highlights while the record holds.
    pub(crate) fn row_id(&self) -> SharedString {
        agent_row_id(&self.name)
    }

    /// What Enter does with `draft` on the strength of this record: the agent's prompt with the raw name, as a click on
    /// the command's row sends it when nothing but Tab's whitespace follows the name, or with the rest of the draft
    /// after it. Once the agent no longer advertises the command, a restored prompt goes out as the editor shows it, as
    /// any name no command claims does (R-3K9DF): it was a prompt, and stays one. `None` once the name was edited, or
    /// for Tab's completion of a withdrawn command; the caller then reads the draft as typed, which sends the escaped
    /// spelling as shown, but must still never let that become Farhelm's `/clear` in place of this pick (R-51AQN).
    pub(crate) fn run(&self, draft: &str, meta: &SessionMeta) -> Option<Run> {
        let tail = self.tail(draft)?;
        if !meta
            .commands
            .iter()
            .any(|command| command.name == self.name)
        {
            return self.restored.then(|| Run::Prompt(draft.to_owned()));
        }
        let tail = if !self.restored && tail.trim().is_empty() {
            ""
        } else {
            tail
        };
        Some(Run::Prompt(format!("/{}{tail}", self.name)))
    }

    /// The raw name the prompt [`Completed::run`] sends goes out under, for the record the view keeps of what it sent
    /// ([`Sent::Command`]): this record's name while the agent advertises it, `None` once the prompt goes out as shown.
    pub(crate) fn sent_name(&self, meta: &SessionMeta) -> Option<&str> {
        meta.commands
            .iter()
            .any(|command| command.name == self.name)
            .then_some(self.name.as_str())
    }
}

// ---- The open menu's state -----------------------------------------------------------------------------------------

/// The menu's state besides the draft: its layer, its anchor, the frames it last drew and showed ([`Frames`]), the
/// highlighted row, the agent command name Farhelm wrote into the draft ([`Completed`]), whether the user dismissed the
/// menu, and a pick it lost when it closed without that ([`LostPick`]). Owned by the view; none of it outlives the
/// view except the completed command and the pick (open or lost), which the kept draft carries (`drafts::PromptDraft`).
#[derive(Default)]
pub(crate) struct Slash {
    /// The open menu's layer, as last opened. The layer manager closes it on its own (Escape, a press outside, its
    /// anchor no longer drawn) without telling the view, so [`Slash::is_open`] asks it rather than trusting this.
    layer: Option<LayerId>,
    /// The prompt area, from the activity line down to the editor, refreshed every frame the editor is drawn.
    anchor: Option<Anchor>,
    /// The open menu's latest shown frame ([`Frame`]), written by the menu's view once that frame is on screen. A new
    /// cell for every menu opened, so a frame of a menu since closed never writes into this one.
    presented: Frames,
    /// How many times a key has refused a row of the open menu as no longer shown, asking the user to choose again
    /// ([`Slash::note_refusal`]). Every menu frame is stamped with this count when it is drawn ([`Frame::refusals`]),
    /// so a shown frame tells by its own stamp whether it was drawn after the latest refusal, which is what a refused
    /// pick or moved default needs to count as shown again ([`Slash::shown_again`]). The stamp dates the draw, not the
    /// moment the frame was admitted as shown: a frame drawn before the refusal and admitted after it still carries the
    /// older count. A new cell for every menu opened, starting at zero, since every frame a new menu draws postdates a
    /// refusal made before it opened. Shared with the menu's view, which stamps its frames ([`SlashMenu::recorder`]).
    refusals: Rc<Cell<u64>>,
    /// The number of the open menu's current placement: where its rows stand in the window, for which draft. It goes up
    /// whenever a frame draws the rows anywhere else than the frame drawn before it ([`SlashMenu::recorder`]) or leaves
    /// the menu out ([`Slash::note_undrawn`]), and every menu frame is stamped with it
    /// ([`Frame::placement`]). Two frames with the same number therefore had the rows in the same places, and so did
    /// every frame drawn between them, which is what a press needs to know ([`Slash::press`]). A new cell for every menu
    /// opened, like [`Slash::refusals`], and shared with the menu's view.
    placement: Rc<Cell<u64>>,
    /// When a shown frame last had the open menu's lower edge somewhere else than the shown frame before it: the
    /// start of [`Slash::press`]'s wait. A new cell for every menu opened, empty until its menu moves, since the user
    /// opened it where it stands.
    ///
    /// The lower edge follows what is above the editor and the editor's own height, and nothing in the menu itself. An
    /// activity line that comes with a turn or goes with it, a permission request, a warning: each moves the menu while
    /// the user may be aiming at a row. The wheel, and typing that doesn't wrap the draft, move only the rows.
    moved: Rc<Cell<Option<Instant>>>,
    /// Whether a frame has drawn the open menu's rows since the view last drew itself: set by the menu's view with every
    /// frame it records, taken by [`Slash::note_undrawn`]. A new cell for every menu opened.
    recorded: Rc<Cell<bool>>,
    /// The open menu's latest drawn frame, shown or not: what a key sees, since GPUI draws a dirty frame before it
    /// dispatches one. Written at the list's prepaint, so it knows which rows the layout put in view.
    drawn: Frames,
    /// The open menu's list scroll, shared with its view so that a key can bring a row it must not act on unseen into
    /// view ([`Slash::bring_into_view`]).
    scroll: ScrollHandle,
    /// Whether Escape closed the menu last opened, set by its dismissal hook ([`Popover::on_dismiss`]) and read by
    /// [`Slash::follow`]. A new cell for every menu opened, so one menu's Escape never counts against the next.
    dismissed_by_escape: Rc<Cell<bool>>,
    /// The row the user moved the highlight to, by its row id ([`row_id`]: what it shows, never its place); `None`
    /// until they move it, when [`default_highlight`] decides. An identity rather than an index, because the agent can
    /// change its advertised rows while the menu is open: an index would then point at another command or value, and
    /// Enter would run what the user never picked. If the row is withdrawn, nothing is highlighted until they pick
    /// again ([`Shown::highlighted`]). Every edit drops it, since the rows change with the text, except that a menu an
    /// edit opens over an intact completed agent command highlights that command ([`Completed`]).
    pub(crate) highlighted: Option<SharedString>,
    /// The row an arrow last moved the highlight to, until a shown frame ([`Frames`]) draws it highlighted. If the
    /// agent withdraws it before then, whether it was already gone when the arrow stepped onto it or went just after,
    /// Enter refuses the pick ([`Slash::unseen_pick_held`]) rather than reading the draft as it does for a pick the
    /// user saw highlighted and the agent withdrew later (R-51AQN): the user never saw where the arrow landed, and
    /// pressed it to reach a command, not to send the filter they typed. It counts only while [`Slash::highlighted`]
    /// is still that row. Whatever moves or drops the highlight other than an arrow clears it, and so does a shown
    /// frame drawing it highlighted ([`Slash::note_seen`]). A close that loses the pick ([`Slash::lose`]) clears it
    /// too, and the kept draft does not carry it: the lost pick then follows the rule for any lost pick.
    pub(crate) unseen_pick: Option<SharedString>,
    /// The default highlight Enter or Tab refused because it moved after the frame on screen ([`MovedDefault`]): the
    /// agent replaced or reordered its commands, or moved a value command's current choice, before a frame drawing the
    /// new default went up, so the user saw another row highlighted. While it stands, the view keeps up the note asking
    /// them to choose again (R-51AQN), which would otherwise go at the next draw for want of a pick of theirs. It goes
    /// with whatever moves or drops the highlight ([`Slash::close`], [`Slash::follow`], [`Slash::lose`], an edit, an
    /// arrow, Tab, a click) and once the live default is again the row the user saw and a frame drawn since the refusal
    /// has shown it ([`Slash::moved_default_held`]), so it never outlives the draft and menu it was refused over.
    pub(crate) moved_default: Option<MovedDefault>,
    /// The agent command name Farhelm last wrote into the draft (Tab's completion, or the leading name of a prompt that
    /// went out and was recalled or put back, [`put_back`]), while the draft still bears it out. Unlike the highlight
    /// it survives the menu closing (by the completion itself, Escape, or anything else) and edits after the name, and
    /// is kept with the draft when the view is made again (`drafts::PromptDraft`); it goes when the name is edited or
    /// another row is completed or, for Tab's pick, chosen with the arrows or clicked, and a history walk or put-back replaces it
    /// with the new draft's own record.
    pub(crate) completed: Option<Completed>,
    /// The user dismissed the menu over this draft with Escape: its pick is gone, and it stays closed until their next
    /// edit. A press outside also closes it until then (only an edit opens it), but keeps the pick ([`Slash::lost`]).
    pub(crate) dismissed: bool,
    /// The highlighted row and its draft when the editor went away (an unavailable host, a pane no longer shown),
    /// a press outside closed the menu, or a history walk closed the hidden menu. During a walk the set-aside draft
    /// holds the pick so it can't affect a recalled prompt. Nobody dismissed the menu, so Enter refuses to let the draft
    /// stand in for it until the user edits the draft (R-51AQN), unless it is the command [`Slash::completed`] sends.
    /// Like the completed command it is kept with the draft (`drafts::PromptDraft::pick`), so a view made again (a
    /// session switch, the pane dropped while the host is lost) opens on it too.
    pub(crate) lost: Option<LostPick>,
    /// What a press on the open menu was made over, until its release: a click runs its row only while this press is on
    /// record, the menu is still open, the draft is still this text (R-51AQN) and the transcript still shows this
    /// connection's state (R-G9KB0). GPUI hands a release to the listeners of the frame last drawn and keeps a press pending
    /// across frames that draw the same row, so neither the row nor its frame can tell that the user edited the draft,
    /// closed the menu or saw a reconnect while holding the button. Every user edit, open and close drops it, as does
    /// the surface being hidden or going inert, which the menu outlives by a frame; the text comparison covers the
    /// view's own changes to the draft, which report no edit.
    pub(crate) pressed: Option<DrawnIn>,
}

/// A pick the menu lost to a close other than Escape ([`Slash::lost`]): the row it highlighted, by its row id
/// ([`row_id`]), and the draft it was picked over. It counts only while the draft is still that text. The view also
/// drops it where a draft it replaces could come back reading the same (a sent prompt, Ctrl+C) and sets it aside for
/// a history walk, so a recalled or cleared draft that happens to read the same never meets it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LostPick {
    pub(crate) row: SharedString,
    pub(crate) draft: String,
}

/// A default highlight Enter or Tab refused as moved since the frame on screen ([`Slash::moved_default`]): the draft
/// it was refused over, and the row that frame drew highlighted, the one the user saw. That row can be `None` (a frame
/// that drew nothing highlighted, the live default since appearing), and it need not be listed any more. It counts only
/// while the draft is still that text, like [`LostPick`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MovedDefault {
    pub(crate) draft: String,
    pub(crate) seen: Option<SharedString>,
}

/// Why the menu closed without the view closing it ([`Slash::follow`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Closed {
    /// The user closed it with Escape: a dismissal, which holds until their next edit.
    ByEscape,
    /// Anything else closed it: a press outside, or its anchor going (the editor was not drawn in some frame). No
    /// dismissal: the view records the pick it showed as lost ([`Slash::lose`]). A press outside belongs here because
    /// it is also how a click on another session or a shell tab starts, and leaving is no answer to the pick (R-51AQN).
    WithoutDismissal,
}

impl Slash {
    /// Whether the menu is open: opened by the view and not since closed by the layer manager.
    pub(crate) fn is_open(&self, window: &Window, cx: &App) -> bool {
        self.layer
            .is_some_and(|layer| layers::is_open(layer, window, cx))
    }

    /// Track the element the menu opens above, and return its tracker for the element to draw. The anchor exists only
    /// while the editor is drawn, so an inert or ended surface's menu closes with its anchor.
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

    /// Open the menu above the anchor as a popover that never takes focus, carrying `mark`, the edit that asked for it
    /// (R-35JH4). Nothing opens before the anchor has been drawn once.
    pub(crate) fn open(
        &mut self,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<DirectAgentView>,
    ) {
        let Some(anchor) = self.anchor.clone() else {
            return;
        };
        let view = cx.weak_entity();
        self.pressed = None;
        self.moved_default = None;
        self.presented = Frames::default();
        self.refusals = Rc::default();
        self.placement = Rc::default();
        self.moved = Rc::default();
        self.recorded = Rc::default();
        self.drawn = Frames::default();
        self.scroll = ScrollHandle::new();
        let frames = MenuFrames {
            presented: self.presented.clone(),
            refusals: self.refusals.clone(),
            placement: self.placement.clone(),
            moved: self.moved.clone(),
            recorded: self.recorded.clone(),
            drawn: self.drawn.clone(),
            scroll: self.scroll.clone(),
        };
        let menu = cx.new(|cx| SlashMenu::new(view, frames, cx));
        let container = cx.focus_handle();
        self.dismissed_by_escape = Rc::default();
        let by_escape = self.dismissed_by_escape.clone();
        let hook: DismissHook = Rc::new(move |_, _| {
            by_escape.set(true);
            Dismissal::Close
        });
        self.layer = layers::open_popover(
            Popover::floating(menu, container, anchor).on_dismiss(hook),
            mark,
            window,
            cx,
        );
    }

    /// Whether the view opened the menu and has not yet seen it closed: open as far as the view's own state goes, drawn
    /// or hidden for want of room, without asking the window. The menu's highlight is a pick only while this holds.
    pub(crate) fn opened(&self) -> bool {
        self.layer.is_some()
    }

    /// Whether the layer manager drew the menu not at all in the last frame, for want of [`MENU_MIN_ROOM`] above the
    /// prompt area ([`Anchor::lacks_room_above`]). A hidden menu takes no keys except Escape, but a hidden pick still
    /// rules out falling back to Farhelm's `/clear` (R-51AQN). `false` before the anchor has been drawn.
    pub(crate) fn lacks_room(&self, window: &Window) -> bool {
        self.anchor
            .as_ref()
            .is_some_and(|anchor| anchor.lacks_room_above(window))
    }

    /// End the menu's placement ([`Slash::placement`]) when the frame before drew none of the open menu's rows, which is
    /// what a frame without room for it does. Such a frame records nothing, and the menu can come back exactly as it
    /// was, so without this a press on it would run before the screen shows the menu again ([`Slash::press`]).
    ///
    /// The view calls this once each time it draws, before the menu does, so the first frame to draw the menu again
    /// already has the new number. It goes by what the menu recorded, not by [`Slash::lacks_room`], which measures the
    /// last frame's anchor against the window as it is now and so misses a menu hidden by the window's own title bar
    /// once that is gone again.
    pub(crate) fn note_undrawn(&mut self) {
        if self.opened() && !self.recorded.take() {
            self.placement.set(self.placement.get() + 1);
        }
    }

    /// Close the menu if it is open, and drop the highlight. Not a dismissal: the next edit may open it again.
    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut App) {
        if let Some(layer) = self.layer.take()
            && layers::is_open(layer, window, cx)
        {
            layers::close(layer, window, cx);
        }
        self.highlighted = None;
        self.unseen_pick = None;
        self.moved_default = None;
        self.pressed = None;
    }

    /// Notice a menu the layer manager closed on its own, and say why. Called as the view draws, so the first frame
    /// drawn after the close sees it.
    ///
    /// The layer manager closes the menu on Escape, on a press outside it and when its anchor is no longer drawn
    /// (R-RWZ0K), and tells the view of none of them, except that Escape alone runs the dismissal hook
    /// ([`Slash::dismissed_by_escape`]). After Escape the pick is given up: the close is recorded as the user's
    /// dismissal and the highlight dropped. After any other close the highlight is left for the view to read the pick
    /// from and hand to [`Slash::lose`], since the row a menu showed without an arrow pick (the default) depends on the
    /// draft and the agent's rows, which the view holds.
    ///
    /// The view learns of the close only here, at its next draw. If Escape is followed by a switch that drops the view
    /// before then, the kept draft still carries the pick, and the view made again refuses a conflicting Enter until an
    /// edit. That errs on the safe side: it costs an edit, never a `/clear` the user did not choose.
    pub(crate) fn follow(&mut self, window: &Window, cx: &App) -> Option<Closed> {
        if self.layer.is_none() || self.is_open(window, cx) {
            return None;
        }
        self.layer = None;
        if !self.dismissed_by_escape.get() {
            return Some(Closed::WithoutDismissal);
        }
        self.highlighted = None;
        self.unseen_pick = None;
        self.moved_default = None;
        self.dismissed = true;
        Some(Closed::ByEscape)
    }

    /// Keep the highlighted row with its draft when the menu closes without a dismissal: with its anchor, on a press
    /// outside it, or as a history walk starts. A closed menu has no highlight of its own.
    pub(crate) fn lose(&mut self, pick: Option<SharedString>, draft: String) {
        self.lost = pick.map(|row| LostPick { row, draft });
        self.highlighted = None;
        self.unseen_pick = None;
        self.moved_default = None;
    }

    /// Whether the highlight is an arrow's pick that no shown frame for `draft` has drawn highlighted
    /// ([`Slash::unseen_pick`]): once the agent has withdrawn it, a pick Enter refuses whatever the draft reads as. It
    /// does not look at the live rows, so the caller checks the withdrawal itself; a live pick in a menu hidden for want
    /// of room is no such pick and follows the hidden-menu rules. An admitted shown frame that highlights it answers
    /// no at once, before the view's next draw retires the marker ([`Slash::note_seen`]), so a key in between never
    /// refuses a pick such a frame showed (a frame that went up but was not admitted is another matter: [`Frames`]).
    /// The check that the highlight is still the marked row is a backstop: every write to [`Slash::highlighted`] sets
    /// or clears the marker with it.
    pub(crate) fn unseen_pick_held(&self, draft: &str) -> bool {
        self.unseen_pick.is_some()
            && self.unseen_pick == self.highlighted
            && !self.shown_highlighted(draft, self.unseen_pick.as_ref())
    }

    /// Retire the arrow's unseen mark once a shown frame for `draft` has drawn its pick highlighted. Called on every
    /// draw: a frame that drops the row again is drawn before its own rows are admitted, so the draw in between always
    /// sees the frame that showed the pick, and a later withdrawal is then an ordinary one.
    pub(crate) fn note_seen(&mut self, draft: &str) {
        if self.unseen_pick.is_some() && self.shown_highlighted(draft, self.unseen_pick.as_ref()) {
            self.unseen_pick = None;
        }
    }

    /// Whether the latest shown frame for `draft` drew `row` highlighted. Borrows the shown rows rather than copying
    /// them, since the view asks on every draw while an unseen pick stands.
    fn shown_highlighted(&self, draft: &str, row: Option<&SharedString>) -> bool {
        row.is_some()
            && self.presented.0.borrow().as_ref().is_some_and(|frame| {
                frame.rows.draft == draft && frame.rows.highlighted.as_ref() == row
            })
    }

    /// Note that a key has just refused a row as no longer shown (the choose-again note), so that a pick counts as
    /// shown again only on a frame drawn from now on and shown ([`Slash::shown_again`]). The view calls this wherever
    /// it puts that note up.
    pub(crate) fn note_refusal(&mut self) {
        self.refusals.set(self.refusals.get() + 1);
    }

    /// Whether a frame drawn after the last choose-again refusal ([`Slash::note_refusal`]), and shown, drew `row`
    /// highlighted for `draft`: the test for a pick Enter refused as gone, which the agent has listed again, and for
    /// the default the user saw before a refused one took its place, being back on screen (R-51AQN, R-TS3VJ). The agent
    /// listing it, or a draw listing it, is not enough, and neither is a frame drawn before the refusal that drew it
    /// highlighted: such a frame can still be the latest admitted while a newer one, showing the note over a menu
    /// without the row, is already on screen (its admission refused because the agent relisted the row before its
    /// callback), or the menu was hidden for want of room in between, which records nothing and can let the older
    /// frame's pending callback admit it after the refusal. Requiring the shown frame's own stamp ([`Frame::refusals`])
    /// to be the current count answers all of these alike, at the cost of one more Enter in the case where the screen
    /// did still show the older frame.
    ///
    /// "Shown" is as exact as the admission is ([`Frames`]): a frame drawn after the refusal that a redraw hiding the
    /// menu replaced before it went up is still admitted, so the pick counts as shown though only the hidden menu was
    /// on screen. That needs a resize to hide the menu within a frame of the refusal's redraw and another to bring it
    /// back before the next key.
    ///
    /// `None` asks the same of a menu that highlights nothing, which the agent leaves open by withdrawing the last
    /// matching row: a moved default refused over that view has no row to wait for ([`MovedDefault::seen`]).
    pub(crate) fn shown_again(&self, draft: &str, row: Option<&SharedString>) -> bool {
        self.presented.0.borrow().as_ref().is_some_and(|frame| {
            frame.refusals == self.refusals.get()
                && frame.rows.draft == draft
                && frame.rows.highlighted.as_ref() == row
        })
    }

    /// The rows, and the highlight among them, that the open menu's latest shown frame drew for `draft`; `None` when no
    /// frame showing this draft's rows has gone up yet (the user typed since, or the menu just opened). What the arrows
    /// step over ([`Frames`]).
    pub(crate) fn presented_rows(&self, draft: &str) -> Option<Rows> {
        self.presented
            .0
            .borrow()
            .as_ref()
            .filter(|frame| frame.rows.draft == draft)
            .map(|frame| frame.rows.clone())
    }

    /// Whether `row` is wholly in view in the open menu for `draft`, as far as the frames for that draft tell: both the
    /// latest shown frame and the latest drawn one must have it inside the list's scrolled viewport, and the shown one
    /// must have drawn it highlighted. Enter and Tab act on a default only while this holds (R-G9KB0; R-51AQN). Both
    /// frames, because each misses a case the other covers: the drawn frame is the one a key sees, a wheel scroll
    /// included, and the shown one is what the user saw, which a frame drawn for the key but not yet up may differ from.
    /// The highlight check is for a default that moved since the user saw it (the agent changing a value command's
    /// current choice, say): Enter may refuse the row the user saw but never run another in its place (R-2TZ5M). A frame
    /// for another draft says nothing, so with none for `draft` at all (nothing drawn since the edit, which a real key
    /// never meets, as GPUI draws first) the row counts as in view: early input acts as delivered (R-5NHH8).
    ///
    /// While a refused moved default stands over `draft` ([`Slash::moved_default`]), the shown frame must also have
    /// been drawn after the refusal ([`Frame::refusals`]). The agent can put the first default back before the frame
    /// with the note is admitted as shown. The frame from before the refusal then still matches the live default, while
    /// the screen may show the note over the other row, and Enter would send past it.
    pub(crate) fn in_view(&self, draft: &str, row: &SharedString) -> bool {
        let in_view = |frames: &Frames, highlighted: bool| {
            frames
                .0
                .borrow()
                .as_ref()
                .filter(|frame| frame.rows.draft == draft)
                .is_none_or(|frame| {
                    frame.in_view.contains(row)
                        && (!highlighted || frame.rows.highlighted.as_ref() == Some(row))
                })
        };
        in_view(&self.presented, true)
            && in_view(&self.drawn, false)
            && !self.moved_default_unanswered(draft, Some(row))
    }

    /// Whether a refused moved default ([`Slash::moved_default`]) stands over `draft` and no frame drawn since the
    /// refusal, and shown, has drawn the live default `live` highlighted, or no row with `None`
    /// ([`Slash::shown_again`]). Until one has, the screen can still say "Choose again" over other rows, so Enter and
    /// Tab may not act on a default the agent put back, and Enter may not read the draft as typed once the agent has
    /// withdrawn every row (R-51AQN). Unlike [`Slash::moved_default_held`] it does not ask whether the row is the one
    /// the user saw: once the screen has caught up, whatever it shows is what a key acts on (R-DT3YT).
    pub(crate) fn moved_default_unanswered(
        &self,
        draft: &str,
        live: Option<&SharedString>,
    ) -> bool {
        self.moved_default
            .as_ref()
            .is_some_and(|moved| moved.draft == draft)
            && !self.shown_again(draft, live)
    }

    /// Why no key acts on the default `live` over `draft` when [`Slash::in_view`] says no: `Some` when it moved since
    /// the frame on screen, which drew another row highlighted (or none), and `None` when that frame drew it
    /// highlighted (it is only out of view, or a refusal's note is still up and the only shown frame of this default,
    /// new or restored, is from before that refusal) or no frame for `draft` has gone up yet, so nothing on screen
    /// showed another row. The two get different answers (R-51AQN): a moved default is refused with a note asking the
    /// user to choose again, since what they saw highlighted is not what the key would act on (R-2TZ5M), while one the
    /// wheel scrolled away is brought back into view without a word, the row the user saw being still the one a key
    /// will act on.
    pub(crate) fn moved_default_over(
        &self,
        draft: &str,
        live: &SharedString,
    ) -> Option<MovedDefault> {
        let seen = self.presented_rows(draft)?.highlighted;
        (seen.as_ref() != Some(live)).then(|| MovedDefault {
            draft: draft.to_owned(),
            seen,
        })
    }

    /// Whether a refused moved default ([`Slash::moved_default`]) still stands over `draft`, with `live` the row the
    /// live rows highlight by default now. It stands until the live default is again the row the user saw and a frame
    /// drawn after the refusal, and shown, has drawn that row highlighted ([`Slash::shown_again`]), that is until Enter
    /// would run the row the user saw. A user who saw no row highlighted waits the same way for a frame with none. The
    /// frame from before the refusal drew the same too, but it does not count: the note would go in the draw that
    /// restores the row, before the user could see either. A shown frame of the new default does not end it: Enter then
    /// runs that default (R-DT3YT, on what is now on screen), and running it ends the note with the draft, but the note
    /// itself must not vanish in the very frame it first goes up in, which is a frame showing the new default.
    pub(crate) fn moved_default_held(&self, draft: &str, live: Option<&SharedString>) -> bool {
        self.moved_default
            .as_ref()
            .filter(|moved| moved.draft == draft)
            .is_some_and(|moved| moved.seen.as_ref() != live || !self.shown_again(draft, live))
    }

    /// The ids of the rows the latest shown frame for `draft` had wholly in view, for tests; `None` when no frame for
    /// that draft has gone up.
    #[cfg(test)]
    pub(crate) fn presented_in_view(&self, draft: &str) -> Option<Vec<SharedString>> {
        self.presented
            .0
            .borrow()
            .as_ref()
            .filter(|frame| frame.rows.draft == draft)
            .map(|frame| frame.in_view.clone())
    }

    /// The ids of the rows the latest drawn frame for `draft` had wholly in view, for tests; `None` when no frame for
    /// that draft has been drawn.
    #[cfg(test)]
    pub(crate) fn drawn_in_view(&self, draft: &str) -> Option<Vec<SharedString>> {
        self.drawn
            .0
            .borrow()
            .as_ref()
            .filter(|frame| frame.rows.draft == draft)
            .map(|frame| frame.in_view.clone())
    }

    /// Record a press on the open menu's frame drawn over `drawn_in`, made while the draft is `draft` and the transcript
    /// shows connection `connection` ([`DrawnIn::connection`]). GPUI hands pointer input to the frame last drawn, so a
    /// press can reach a frame drawn before an edit, or before a reconnect brought another connection's snapshot in an
    /// update that drew nothing; such a press, or one on a menu since closed, records nothing, and its release runs
    /// nothing.
    ///
    /// The frame last drawn may also not be on screen yet, since GPUI draws a dirty frame to dispatch a key (R-TS3VJ).
    /// The menu grows up from the editor, so a shorter list drawn that way can put Farhelm's `/clear` where the screen
    /// still shows an agent's command. A press therefore also needs the rows to have stood where they stand now ever
    /// since the frame on screen ([`Slash::drawn_rows_shown`]). A reconnect's transcript can be drawn early the same way
    /// with every row left in place, and `/clear` would then discard the prompts of a conversation still to be shown, so
    /// the frame on screen must have been drawn over this connection too ([`Slash::shown_over`]). Without either, the
    /// press records nothing (R-51AQN).
    ///
    /// Nor is it enough that the rows are on screen where they are pressed, if the menu has only just moved there. A
    /// turn that ends takes the activity line away and lets the menu down by about a row, which can bring `/clear`
    /// under a pointer that was on the row below it. The press the user was about to make then has to wait for
    /// [`ASK_GUARD`], as it does for a permission request that has only just appeared.
    pub(crate) fn press(
        &mut self,
        drawn_in: &DrawnIn,
        draft: &str,
        connection: u64,
        window: &Window,
        cx: &App,
    ) {
        self.pressed = (self.is_open(window, cx)
            && drawn_in.is_over(draft, connection)
            && self.drawn_rows_shown()
            && self.settled(cx)
            && self.shown_over(connection))
        .then(|| drawn_in.clone());
    }

    /// Whether the rows of the open menu's latest drawn frame stand where its latest shown one has them, so that a press
    /// on the drawn frame hits the row the user sees there. `false` until a frame of this menu has been shown.
    ///
    /// Comparing the two frames' rows would not be enough. The frame held as shown can be older than the one on screen
    /// ([`Frames`]), so rows that moved and moved back would match it while the screen shows them moved. The placement
    /// number ([`Slash::placement`]) counts what was drawn in between too.
    pub(crate) fn drawn_rows_shown(&self) -> bool {
        let (drawn, presented) = (self.drawn.0.borrow(), self.presented.0.borrow());
        drawn
            .as_ref()
            .zip(presented.as_ref())
            .is_some_and(|(drawn, presented)| drawn.placement == presented.placement)
    }

    /// Whether the open menu has stood where it stands for long enough that the user can have seen it there
    /// ([`Slash::moved`]).
    fn settled(&self, cx: &App) -> bool {
        self.moved.get().is_none_or(|moved| {
            let now = cx.background_executor().now();
            now.saturating_duration_since(moved) >= ASK_GUARD
        })
    }

    /// Whether the open menu's latest shown frame was drawn over the transcript of connection `connection`, so that the
    /// user has seen the conversation a click would act on (R-G9KB0). `false` until a frame of this menu has been shown.
    ///
    /// The shown frame can be older than the one on screen ([`Frames`]), but never of a later connection, and the
    /// connection is a count that only goes up ([`DirectAgentView::connection()`]). So unlike the placement above, a
    /// plain comparison cannot match by coming back to an earlier value.
    fn shown_over(&self, connection: u64) -> bool {
        self.presented
            .0
            .borrow()
            .as_ref()
            .is_some_and(|presented| presented.connection == connection)
    }

    /// Whether the release of a click on a row may run it, with the draft now `draft` and the transcript showing
    /// connection `connection`: the press that began the click is on record ([`Slash::pressed`]), so no edit, close or
    /// reopening came between, the menu is still open, and the view is still over the draft and connection the press
    /// was made over, so a press held through a reconnect runs nothing. The press is used up either way, so one press
    /// runs at most one row.
    ///
    /// Which row runs is GPUI's to pair: it fires a click only on the element the press hit, matched by element id, and
    /// a row's id names the command or choice it stands for ([`row_id`]), so a row the agent put where the pressed one
    /// was never runs.
    pub(crate) fn release(
        &mut self,
        draft: &str,
        connection: u64,
        window: &Window,
        cx: &App,
    ) -> bool {
        let pressed = self.pressed.take();
        self.is_open(window, cx)
            && pressed.is_some_and(|pressed| pressed.is_over(draft, connection))
    }

    /// Scroll the open menu's list so `shown`'s highlighted row is in view at its next draw. By the row's place among
    /// the list's children ([`Shown::child`]), which the section headers shift.
    pub(crate) fn bring_into_view(&self, shown: &Shown) {
        if let Some(row) = shown.highlighted {
            self.scroll.scroll_to_item(shown.child(row));
        }
    }

    /// The row a menu lost when it closed without a dismissal ([`Slash::lost`]), if `draft` is still the text it was
    /// picked over.
    pub(crate) fn lost_pick(&self, draft: &str) -> Option<&SharedString> {
        self.lost
            .as_ref()
            .filter(|lost| lost.draft == draft)
            .map(|lost| &lost.row)
    }
}

// ---- The open menu's view ------------------------------------------------------------------------------------------

/// The rows one menu frame drew: the draft they were listed for, each row's id ([`row_id`]) in the menu's order, each
/// row's index among the list's children, and the id of the row it drew highlighted. The highlight belongs with the
/// rows because an arrow with no pick of its own yet starts from the highlight the user saw: the default the live rows
/// give can since have moved (the default row withdrawn, or a value command's active choice changed), and stepping from
/// it would skip the row the user expected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Rows {
    draft: String,
    pub(crate) ids: Vec<SharedString>,
    /// Each row's index among the list's children, which the section headers shift ([`child_indexes`]): what the
    /// list's laid-out bounds are looked up by ([`Frame::laid_out`]).
    children: Vec<usize>,
    pub(crate) highlighted: Option<SharedString>,
}

impl Rows {
    /// The rows a menu frame drawing `shown` lists.
    fn of(shown: &Shown) -> Self {
        Rows {
            draft: shown.draft.clone(),
            ids: shown.entries.iter().map(row_id).collect(),
            children: child_indexes(&shown.entries),
            highlighted: shown.selected().map(row_id),
        }
    }
}

/// One menu frame as drawn: its rows ([`Rows`]), the ones its layout put wholly inside the list's scrolled viewport,
/// the viewport and scroll offset of that layout, the number of the placement that makes ([`Slash::placement`]), how
/// many choose-again refusals had been made when it was drawn, and the connection whose transcript it was drawn over.
/// Recorded at the list's prepaint, the first moment the layout is known, since visibility is a matter of layout and
/// the wheel's scrolling, never of the rows alone.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Frame {
    pub(crate) rows: Rows,
    /// The ids of the rows wholly in view. A row cut off at either edge is not: R-P2EH0 treats one partly out of view
    /// as out of view, and Enter acts on that only for the user's explicit pick.
    in_view: Vec<SharedString>,
    /// The list's vertical scroll offset the frame was laid out at, so the shown-frame callback can tell a frame a
    /// wheel scroll has already replaced.
    offset: Pixels,
    /// The list's bounds in the window. The menu hangs above the prompt area, so the same rows at the same offset still
    /// move on screen when that area changes height (a request raising the ask bar, say), which makes another placement
    /// ([`Frame::places_rows_like`]).
    viewport: Bounds<Pixels>,
    /// [`Slash::refusals`] when the frame was drawn. A frame drawn after a refusal differs from every frame drawn
    /// before it even when it draws the same rows, so the recorder never takes it for a repeat and always learns when
    /// it is shown, and a shown frame tells by this alone whether it can show a refused pick or a restored default
    /// back ([`Slash::shown_again`]).
    refusals: u64,
    /// [`Slash::placement`] for this frame. Like the refusal stamp it is part of the comparison with the last frame, so a
    /// menu whose rows are back where the shown frame has them, after moving or being hidden, still learns when it is
    /// shown.
    placement: u64,
    /// The view's [`DirectAgentView::connection()`] at the draw, as [`DrawnIn::connection`] has it. In the shown frame
    /// it says which conversation the user has seen under the menu, which a click must act on ([`Slash::press`]). A
    /// reconnect can leave every row where it was, so nothing else here tells the frames before and after it apart.
    /// Being part of the comparison with the last frame, it also makes the first frame drawn after a reconnect ask to
    /// learn when it is shown; taken for a repeat, it would leave clicks refused for good.
    connection: u64,
}

/// How far a row may stand past the viewport's edge and still count as wholly in view: layout and scroll offsets are
/// floats, and a row exactly at the edge must not flicker out on rounding.
const IN_VIEW_SLACK: f32 = 0.5;

impl Frame {
    /// The frame `rows` makes at the list's prepaint, read from the list's scroll state there: the viewport's bounds,
    /// each row's laid-out (unscrolled) bounds and the offset the list scrolls them by, all final for this frame by
    /// then (GPUI clamps the offset and applies a pending scroll to a row before it prepaints the rows). `refusals` is
    /// the count of choose-again refusals at this draw ([`Frame::refusals`]), `placement` the number of the menu's
    /// placement up to this draw, which the recorder raises if this frame moves the rows ([`Frame::placement`]), and
    /// `connection` the one the menu was rendered over ([`Frame::connection`]).
    fn laid_out(
        rows: Rows,
        scroll: &ScrollHandle,
        refusals: u64,
        placement: u64,
        connection: u64,
    ) -> Self {
        let viewport = scroll.bounds();
        let offset = scroll.offset().y;
        let slack = px(IN_VIEW_SLACK);
        let whole = |bounds: Bounds<Pixels>| {
            bounds.top() + offset >= viewport.top() - slack
                && bounds.bottom() + offset <= viewport.bottom() + slack
        };
        // By each row's child index: the section headers are children of the list too.
        let in_view = rows
            .ids
            .iter()
            .zip(&rows.children)
            .filter(|(_, child)| scroll.bounds_for_item(**child).is_some_and(whole))
            .map(|(id, _)| id.clone())
            .collect();
        Frame {
            rows,
            in_view,
            offset,
            viewport,
            refusals,
            placement,
            connection,
        }
    }

    /// Whether the menu's lower edge is where it is in `other` ([`Slash::moved`]).
    fn stands_like(&self, other: &Frame) -> bool {
        (self.viewport.bottom() - other.viewport.bottom()).abs() <= px(IN_VIEW_SLACK)
    }

    /// Whether this frame and `other` draw the same rows for the same draft in the same places in the window, so that a
    /// point hits the same row in both. The highlight is left out: an arrow moves it without moving a row. So is the
    /// connection, which a press checks on its own ([`Slash::shown_over`]).
    fn places_rows_like(&self, other: &Frame) -> bool {
        self.rows.draft == other.rows.draft
            && self.rows.ids == other.rows.ids
            && self.rows.children == other.rows.children
            && self.offset == other.offset
            && self.viewport == other.viewport
    }
}

/// A menu frame shared between [`Slash`] (which reads it through [`Slash::presented_rows`], [`Slash::in_view`] and
/// [`Slash::press`]) and the menu's view (which writes it). [`Slash`] holds two: the latest frame drawn, and the
/// latest shown.
///
/// The shown one records a frame only once it is on screen ([`prompt::when_shown`]), never when it is merely drawn:
/// GPUI draws a dirty frame to dispatch a key (R-TS3VJ), and a frame drawn for an agent's withdrawal just before Down
/// would otherwise count as seen. A shown frame takes effect at the frame request after it goes up, about a frame
/// later. Until a frame for the current draft has taken effect, the arrows step over the rows as drawn now, which are
/// then the only rows there are for that draft. Keys read the record when they arrive, but the view's render reads it
/// only when it draws, and taking effect changes nothing GPUI redraws for: every admission therefore asks the view to
/// draw again ([`SlashMenu::recorder`]), so a note waiting on the shown frame ends on screen as soon as that frame
/// does. Each frame carries the count of choose-again refusals at its draw ([`Frame::refusals`]), so a refusal can
/// tell a shown frame drawn before it from one drawn after it ([`Slash::shown_again`]), and the number of its placement
/// ([`Frame::placement`]) and the connection it was drawn over ([`Frame::connection`]), so a press can tell whether the
/// rows moved or a reconnect replaced the transcript since ([`Slash::press`]).
///
/// [`prompt::when_shown`] alone is not exact enough for this: a frame drawn early for a key runs its callback in the
/// next frame request, which then redraws a dirty window and shows that instead. So a frame is admitted only when a
/// draw at that moment would list the same rows at the same scroll offset, over the same connection's transcript
/// ([`SlashMenu::recorder`]); otherwise the shown frame stays the last one admitted, never one drawn at a key and
/// replaced before it went up. A frame with the same rows at another scroll offset (the wheel moved before its callback)
/// has its rows admitted, but only narrows the rows in view to those both it and the shown frame had
/// ([`SlashMenu::recorder`]), so a scroll away and back within one gesture never leaves a frame from before it as the
/// one shown.
///
/// The menu's place in the window is not part of that check, since only a draw can tell it. If the redraw moves the
/// menu, the frame then drawn has another placement than the one admitted, and a press waits for the redraw's own
/// callback ([`Slash::press`]).
///
/// "Equal rows and offset at the callback" stands in for "this frame, or one drawing the same, went up", and it errs
/// both ways at the edges. A frame that did go up is not admitted when the agent changed its rows, or a reconnect
/// replaced the transcript, within the frame before its callback, so the frame held can be older than the last frame
/// shown and an arrow's pick withdrawn in that window stays unseen (Enter refuses it, the safe side). Enter and Tab on a
/// default are not always on the safe side of this: with no earlier shown frame for the draft, a default the agent moves
/// in that window is judged by the drawn frame alone ([`Slash::in_view`], R-5NHH8). A frame replaced in the same request
/// by a redraw that hides the menu for want of room is admitted though nothing went up, since the callback runs before
/// that redraw and cannot know it will draw no menu. Both need the agent, a reconnect or a resize to land within one
/// frame of a key.
///
/// A press is held to more than this record, since an older frame held as shown would not be the safe side for it: see
/// [`Slash::drawn_rows_shown`].
#[derive(Clone, Default)]
struct Frames(Rc<RefCell<Option<Frame>>>);

/// The cells a menu's view shares with [`Slash`]: the frames it records, the counts it stamps them with
/// ([`Slash::refusals`], [`Slash::placement`]), when the menu last moved ([`Slash::moved`]), the mark that it recorded
/// a frame ([`Slash::recorded`]), and the list's scroll.
struct MenuFrames {
    presented: Frames,
    refusals: Rc<Cell<u64>>,
    placement: Rc<Cell<u64>>,
    moved: Rc<Cell<Option<Instant>>>,
    recorded: Rc<Cell<bool>>,
    drawn: Frames,
    scroll: ScrollHandle,
}

/// What a menu frame was drawn over, which a press on that frame carries: the draft, so that a press reaching a frame
/// drawn before an edit records nothing ([`Slash::press`]), and the connection whose state the transcript showed, so
/// that a press reaching a frame drawn before a reconnect does not act on a conversation the user has not seen
/// (R-G9KB0, R-DT3YT). This is what the frame hit was drawn over, whether or not it is on screen yet; what the screen
/// shows is the shown frame's to say ([`Frame::connection`]), and a press checks both.
#[derive(Clone)]
pub(crate) struct DrawnIn {
    draft: String,
    /// The view's [`DirectAgentView::connection()`] at the draw: the count of snapshots it had applied. Not the
    /// stream's attachment number, which changes when an attachment is announced, before its snapshot replaces the
    /// transcript, and starts again from 1 on the stream a protocol fault restarts.
    connection: u64,
}

impl DrawnIn {
    /// Whether a view with `draft` in the editor and its transcript showing connection `connection` is still over
    /// what this frame was drawn over.
    fn is_over(&self, draft: &str, connection: u64) -> bool {
        self.draft == draft && self.connection == connection
    }
}

/// What the open menu draws, read from the view's draft and the agent's advertised state at this draw: the draft, its
/// rows, and the index of the highlighted one. `None` when there are no rows, or when the row the user picked has been
/// withdrawn since. Enter usually reads the typed text then. It must never substitute Farhelm's `/clear` for the user's
/// pick.
pub(crate) struct Shown {
    pub(crate) draft: String,
    pub(crate) entries: Vec<Entry>,
    pub(crate) highlighted: Option<usize>,
}

impl Shown {
    /// The highlighted row, if any: what Enter and Tab act on.
    pub(crate) fn selected(&self) -> Option<&Entry> {
        self.entries.get(self.highlighted?)
    }

    /// Row `row`'s index among the list's children ([`child_indexes`]), which is what the list scrolls by.
    pub(crate) fn child(&self, row: usize) -> usize {
        row + (0..=row)
            .filter(|index| heading_before(&self.entries, *index).is_some())
            .count()
    }
}

/// The open menu's view: the rows the view's draft lists, kept scrolled so the highlighted row is in view. It holds
/// nothing that takes focus (R-RWZ0K): its rows are option rows, and the keys stay with the editor.
pub(crate) struct SlashMenu {
    view: WeakEntity<DirectAgentView>,
    /// Where this menu records its frames ([`Frames`]) and its list's scroll, shared with the view's [`Slash`]. The
    /// frames also keep repeats quiet: a frame equal to both the last drawn and the last shown does not ask to learn
    /// when it is shown, since it changes nothing Enter, the arrows or the view's render read, and a turn redraws the
    /// menu once a second. A frame drawn after a choose-again refusal is never such a repeat, since its stamp
    /// ([`Frame::refusals`]) differs from every frame drawn before it, and neither is the first one drawn after
    /// the rows moved or the menu was hidden ([`Frame::placement`]), or after a reconnect ([`Frame::connection`]). The
    /// same check ends the redraw an admission asks of the view ([`SlashMenu::recorder`]).
    frames: MenuFrames,
    /// The row last scrolled into view, with the draft it was listed for. The list scrolls only when the highlight moves
    /// or the draft changes, so a wheel scroll is not pulled back on the next redraw (and a turn's once-a-second redraw
    /// moves nothing), while an edit that keeps the default at the same index (`/` to `/c`) still brings it into view.
    scrolled_to: Option<(String, usize)>,
    /// Redraws the rows when the view changes (an edit, the highlight, the agent's advertised commands).
    _redraw: Option<Subscription>,
}

impl SlashMenu {
    fn new(view: WeakEntity<DirectAgentView>, frames: MenuFrames, cx: &mut Context<Self>) -> Self {
        let redraw = view
            .upgrade()
            .map(|entity| cx.observe(&entity, |_, _, cx| cx.notify()));
        SlashMenu {
            view,
            frames,
            scrolled_to: None,
            _redraw: redraw,
        }
    }

    /// The list's prepaint listener for a frame drawing `rows`: record the frame as drawn ([`Slash`]'s drawn
    /// [`Frames`]), and once a frame other than the last is shown, as shown. Frames go up in the order they were drawn,
    /// so the latest shown wins.
    ///
    /// Every frame is stamped with the count of choose-again refusals at its draw ([`Slash::refusals`]) and the number of
    /// its placement ([`Slash::placement`]), which goes up here when the frame draws the rows elsewhere than the last
    /// one did. It is also stamped with `connection`, read in the render that listed `rows`, so the stamp and the rows
    /// come from the same state of the view.
    ///
    /// Every admission redraws the [`DirectAgentView`]. Its render retires a note once the frame on screen agrees with it
    /// again (R-51AQN: a moved default's note and a relisted pick's both end when a frame drawn after the refusal and
    /// shown draws the row highlighted again), and a frame going up is not itself a change GPUI redraws for, so without
    /// this the note stood until unrelated input or output redrew the window. A turn's once-a-second redraw adds
    /// nothing to this: its menu frame repeats the one recorded, asks for no callback, and so admits nothing.
    fn recorder(
        &self,
        rows: Rows,
        connection: u64,
    ) -> impl Fn(Vec<Bounds<Pixels>>, &mut Window, &mut App) + 'static {
        let MenuFrames {
            presented,
            refusals,
            placement,
            moved,
            recorded,
            drawn,
            scroll,
        } = &self.frames;
        let (presented, refusals, placement, moved, recorded, drawn, scroll) = (
            presented.clone(),
            refusals.clone(),
            placement.clone(),
            moved.clone(),
            recorded.clone(),
            drawn.clone(),
            scroll.clone(),
        );
        let view = self.view.clone();
        // The bounds GPUI passes are empty for a list that tracks its scroll; the scroll handle has them.
        move |_, window, _| {
            // Before the early return below: a repeat of the last frame drew the menu too.
            recorded.set(true);
            let mut frame = Frame::laid_out(
                rows.clone(),
                &scroll,
                refusals.get(),
                placement.get(),
                connection,
            );
            // Compared with the frame drawn last, not with the one shown, so that rows that move and move back get a new
            // number each time.
            if drawn
                .0
                .borrow()
                .as_ref()
                .is_some_and(|last| !last.places_rows_like(&frame))
            {
                placement.set(placement.get() + 1);
                frame.placement = placement.get();
            }
            // A frame equal to the last one drawn and to the one shown changes nothing a key reads. One equal to the last
            // drawn but not to the shown one still asks: the callback below can have refused that frame (the wheel
            // moved first, even past an edge the redraw clamps back), and a redraw equal to it is then the only frame
            // left to admit it. Skipping it left the shown frame stale for good, and Enter refusing a default in plain
            // view. The refusal stamp is part of the comparison: the frame that shows a refused pick or a restored
            // default back can draw the same rows as one from before the refusal (a menu hidden for want of room, then
            // shown again unchanged), and taking it for a repeat left the note up and Enter refusing a row in view.
            if drawn.0.borrow().as_ref() == Some(&frame)
                && presented.0.borrow().as_ref() == Some(&frame)
            {
                return;
            }
            *drawn.0.borrow_mut() = Some(frame.clone());
            let (presented, moved, scroll, view) = (
                presented.clone(),
                moved.clone(),
                scroll.clone(),
                view.clone(),
            );
            prompt::when_shown(window, move |_, cx| {
                // GPUI runs this at the start of a frame request and only then redraws a dirty window, so this frame
                // can still be replaced before it goes up: one drawn early for a key, with the agent changing its rows,
                // a reconnect replacing the transcript or the wheel scrolling the list before the next frame. What a
                // draw now would give tells: other rows, another connection or another offset mean this request draws
                // over `frame`, which the user never saw, and that draw's own callback admits it a frame later. Until
                // then the shown frame stays the one before.
                let stands = view.upgrade().is_some_and(|view| {
                    let view = view.read(cx);
                    view.connection() == frame.connection
                        && view
                            .slash_shown(cx)
                            .is_some_and(|shown| Rows::of(&shown) == frame.rows)
                });
                if !stands {
                    return;
                }
                let mut shown = presented.0.borrow_mut();
                let admitted = if scroll.offset().y == frame.offset {
                    frame
                } else {
                    // The same rows, but the wheel moved since: `frame` may have gone up (the wheel moved after it
                    // did) or not (it was drawn early for a key and the redraw replaces it). Its rows stand either
                    // way, for the arrows. Which rows the user saw in view is unsure, so keep only those this frame
                    // and the one shown before both had in view. That errs toward refusing a default, and the next
                    // frame the wheel leaves alone is admitted whole. Keeping the older set instead let a scroll away
                    // and back within one gesture leave the frame from before it, with the default in view, as the
                    // one shown.
                    let in_view = match shown
                        .as_ref()
                        .filter(|old| old.rows.draft == frame.rows.draft)
                    {
                        Some(old) => frame
                            .in_view
                            .iter()
                            .filter(|row| old.in_view.contains(row))
                            .cloned()
                            .collect(),
                        None => frame.in_view.clone(),
                    };
                    Frame { in_view, ..frame }
                };
                if shown
                    .as_ref()
                    .is_some_and(|old| !old.stands_like(&admitted))
                {
                    moved.set(Some(cx.background_executor().now()));
                }
                *shown = Some(admitted);
                drop(shown);
                // GPUI draws only a window something changed, and nothing else changes when a frame goes up: without
                // this the view never re-reads the record, and a note it retires on a shown frame stays beside a row it
                // no longer applies to until unrelated input or output redraws the window. Every admission asks, not
                // only one that changes the shown draft or highlight: a relisted pick's or a restored default's note
                // also ends on a shown frame stamped after its refusal ([`Slash::shown_again`]), which can repeat the
                // highlight of a frame from before the refusal. The redraw does not loop: the menu frame it draws
                // repeats this one, so it either asks nothing more (equal to both records) or, after a wheel-narrowed
                // admission, admits that frame whole once, and the redraw for that is equal to both.
                let _ = view.update(cx, |_, cx| cx.notify());
            });
        }
    }
}

impl Render for SlashMenu {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(view) = self.view.upgrade() else {
            return div().into_any_element();
        };
        let shown = view.read(cx).slash_shown(cx);
        let connection = view.read(cx).connection();
        let agent = view.read(cx).slash_agent();
        // Scroll the highlighted row into view when it moves or the draft changes. GPUI applies the request in the
        // prepaint of the frame this render draws, once it knows the list's rows and that it scrolls, so a menu opened
        // fresh on a value command's long choices has the current one in view from its first frame on.
        if let Some(shown) = &shown
            && let Some(highlighted) = shown.highlighted
            && self
                .scrolled_to
                .as_ref()
                .is_none_or(|(draft, index)| *draft != shown.draft || *index != highlighted)
        {
            self.frames.scroll.scroll_to_item(shown.child(highlighted));
            self.scrolled_to = Some((shown.draft.clone(), highlighted));
        }
        // A frame with no rows records itself too: the user then saw none, and the arrows step over none.
        let surface = match &shown {
            Some(shown) => layers::surface(cx)
                .on_children_prepainted(self.recorder(Rows::of(shown), connection)),
            None => layers::surface(cx),
        };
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
        let Some(shown) = shown else {
            return list.into_any_element();
        };
        if shown.entries.is_empty() {
            let dim = theme::color(theme::palette(cx).fg_1);
            return list
                .child(
                    div()
                        .id(EMPTY_ID)
                        .role(Role::Status)
                        .aria_label(EMPTY_TEXT)
                        .px(px(7.))
                        .text_color(dim)
                        .child(EMPTY_TEXT),
                )
                .into_any_element();
        }
        // A press anywhere on the list records the menu, draft and connection it was made over, for the release
        // of a click on a row to check ([`Slash::press`], [`Slash::release`]). On the list rather than each row, since
        // the option rows take a click handler only; a press between rows records one too, but no row's click follows
        // it.
        let drawn_in = DrawnIn {
            draft: shown.draft.clone(),
            connection,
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
            let selected = Some(index) == shown.highlighted;
            children
                .push(row(entry.clone(), selected, agent, palette, &self.view).into_any_element());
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
        Entry::Choice { id, .. } => format!("{MENU_ID}-choice-{}", id.raw()).into(),
    }
}

/// [`row_id`] for the agent command `name`, which [`Completed`] needs without the row's description, and the view
/// needs for the agent's `/clear` without building a row for it.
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

/// A row's pill: a command row's origin (Farhelm's name or the harness's product name) or the current choice's
/// [`CURRENT_TEXT`]. One neutral treatment for every pill, never a warning's colors: an agent's command is no danger in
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
/// whole, which the cut may hide). The current choice keeps its marker in a [`CURRENT_TEXT`] pill of its own after the
/// words, which the cut never reaches, and its label ends " · current". A command row also shows whose it is
/// ([`Origin`]): its mark before the words, its pill in a slot of its own after them, and its accessible name opening
/// with the same name ("Farhelm command: /clear — …"), the app's words put before the sentence and never into it
/// (R-N9C6S). A click runs it if the menu and draft it was pressed in, and the connection it was drawn over, still
/// stand ([`Slash::release`]). The floating popover never takes focus (R-RWZ0K), and a click that runs a row brings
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
    let current = matches!(entry, Entry::Choice { active: true, .. });
    // The current choice's marker is a pill outside the words, so the cut never reaches it, but its label still says
    // so in words, as the row did before the pill: a screen reader hears it where it always did.
    let label = match origin {
        Some(origin) => words
            .clone()
            .prepend_text(origin_prefix(agent.name(origin)))
            .accessible_name(),
        None if current => words
            .clone()
            .text(format!(" · {CURRENT_TEXT}"))
            .accessible_name(),
        None => words.accessible_name(),
    };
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
        None if current => div()
            .flex()
            .items_center()
            .gap(px(PART_GAP))
            .child(
                div()
                    .flex_none()
                    .w(px(CURRENT_CHOICE_TEXT_WIDTH))
                    .truncate()
                    .child(words.named_by_parent()),
            )
            .child(pill_slot(
                CURRENT_WIDTH,
                row_pill(current_pill_id(&id), CURRENT_TEXT, selected, palette),
            )),
        None => div()
            .flex_none()
            .w(px(TEXT_WIDTH))
            .truncate()
            .child(words.named_by_parent()),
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
fn choice_words(sentence: HostSentence, id: &HostText, name: &HostText) -> HostSentence {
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
