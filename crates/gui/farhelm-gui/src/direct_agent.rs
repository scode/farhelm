//! A directly integrated agent's main surface: the terminal-styled transcript, its ask bar and its prompt editor that
//! a session shows in place of the agent's terminal when its agent speaks a protocol rather than drawing a screen
//! (`farhelm_proto::AgentKind::stream_kind`). Experimental.
//!
//! The session's terminal set ([`crate::terminal::set`]) decides which surface its main tab gets and holds either an
//! attached terminal or a [`DirectAgentView`] there; the session's shell tabs stay ordinary terminals beside it. The
//! surface's spec is `CONTRACT/direct-agents.md`; this module's own contract and internals are in its `CONTRACT.md`
//! and `INTERNALS.md`.
//!
//! Its parts:
//!
//! - **The outbox** (`outbox`): the user's submitted messages across attachments and runs.
//!   A saved ID and a visible echo answer different questions.
//! - **The transcript model** (`transcript`): a pure model of what the stream's events add up to, and the flat rows
//!   it lays them out as. No GPUI, so its folding, layout and escaping boundaries are tested without a window.
//! - **The tables** (`table`): where a reply's pipe tables and their cells are, read from the reply's text alone. How
//!   wide their columns are is `columns`, how far a table that doesn't fit is panned is `pan`, and `grid` brings the
//!   two to the screen.
//! - **Where the rows are** (`geometry`): the height of every row and so its place, kept from frame to frame, and when
//!   the times beside the rows get wider.
//! - **What a message waits for** (`waits`): the words, the delays and the times of the lines under waiting messages,
//!   from what the host said and the time alone.
//! - **The view** ([`DirectAgentView`], `view`): the stream's owner and the surface itself. It shares the terminal's
//!   stream client (one state machine over two codecs) and the terminal's stream notices
//!   ([`crate::terminal::chrome`]), so an outage reads the same on either surface.
//! - **What a reconnect interrupted** (`action_notes`): the actions the next snapshot can settle. These live
//!   with the outbox, so they survive replacing the view without keeping a stream open for a note.
//! - **The transcript's links** (`links`): its clickable web addresses and file paths, recognized by the terminal's own
//!   rules and acted on through the terminal's file links, so a printed path behaves as it does in a terminal.
//! - **The slash-command menu** (`slash`): what typing `/` in the prompt editor offers (Farhelm's own `/clear`,
//!   `/model` and `/effort`, then the agent's advertised commands), read from the draft's text alone, and what each
//!   command sends.
//! - **A form the agent waits on** (`question`): what the user has filled in so far and what would go out, with no
//!   drawing in it. The view's question dock (`view/question_dock.rs`) shows it.

mod action_notes;
mod columns;
mod geometry;
mod grid;
mod links;
mod outbox;
mod pan;
pub(crate) mod question;
mod slash;
mod table;
mod tally;
mod transcript;
pub(crate) mod view;
mod waits;

/// A prompt's meaning follows it into the UI session's draft store and history.
pub(crate) use slash::DraftKind;
pub(crate) use view::is_experimental;
pub use view::{DirectAgentTarget, DirectAgentView, OpenDirectAgent};

#[cfg(test)]
pub(crate) mod tests;

// The session pane routes voice shortcuts before a permission key reaches this view.
// Its tests need the same overflowing request and presentation order as the view tests.
#[cfg(test)]
pub(crate) use tests::{option_node, overflowing_ask};
