//! Host-supplied text: the one owner of how text a host wrote reaches the screen.
//!
//! R-07RYQ (confirmed 2026-10-10): text a host supplied that the GUI shows outside a terminal is escaped so invisible
//! and direction-changing characters are visible, including in accessible names, wherever it appears and however it
//! reached the helm. R-7KPFS makes that a type: a [`HostText`] is made from a host's value
//! where the GUI first reads it. This module owns the escaped spellings for display and accessible names. The
//! two differ only for abbreviated identities and shortened paths, which are named in full. The raw value is for
//! editing and operations, through [`HostText::raw`]. There is no `Display`, `Deref` or `AsRef<str>`, and `Debug` prints the
//! escaped form, so a host's bytes cannot slip into a label, a log line or a tooltip by accident.
//!
//! Escaping uses the one table and notation shared with the rest of Farhelm (`farhelm_proto::text::escaped`): every
//! control, direction-changing character and character that draws as nothing becomes `<U+XXXX>`, and a literal `<U+`
//! the host typed has its `<` escaped so it cannot pose as one. The selector inside an ordinary emoji ("❤️") is the one
//! exception. Whether a selector is that one depends on its neighbors, so make a [`HostText`] from the whole value or a
//! whole line of it. A piece that starts at a selector shows it spelled out, even if the piece before ended in its
//! emoji.
//!
//! Direction isolation comes in two shapes. A host value drawn alone ([`element`], [`marked`]) is its own text element,
//! which GPUI shapes as a bidirectional paragraph of its own, so right-to-left letters in a session title reorder only
//! within that title. Such a value takes its direction from its first letter. A command or an address has to read left
//! to right whatever letter it starts with, so an approval card draws it as a sentence of its own (R-V21EK). In both
//! shapes the rows of a value that wraps stand in reading order. Upstream's GPUI doesn't do that for right-to-left
//! text; the `right-to-left-wrap` layer of our copy does (`vendor/README.md`, "The patch layers").
//!
//! A sentence that mixes the app's words with host text ([`HostSentence`]) is one
//! text element, so it wraps at word boundaries like the old app's inline text, and each host value in it sits inside a
//! left-to-right isolate (U+2066 … U+2069), the Unicode form of the old app's `dir="ltr"` `unicode-bidi: isolate`
//! spans. The isolate is load-bearing: GPUI applies the bidirectional algorithm to a whole text element across its runs
//! (cosmic-text on Linux, one CoreText line on macOS), so without it a right-to-left value would reorder the app's
//! words around it, and a sentence that starts with one would turn right-to-left as a whole. The isolate holds because
//! the shared table escapes every direction control and paragraph separator a host could write, so no host value can
//! close its isolate early or end the paragraph. Host text never meets the app's words in a string any other way. The
//! sentence is exposed to assistive technology as one label whose name is made of the same escaped parts, without the
//! isolates. One consequence the old app had too: a value that mixes directions ("אבג abc") takes its direction from
//! its own first letter when drawn alone, but is always left-to-right in a sentence, so its two halves can trade places
//! between a row and a dialog that names it. Prose drawn as a sentence of its own must not lose its direction that way:
//! "delete src and not docs" in Hebrew would show the two names swapped. An approval card draws its messages, names and
//! reasons with [`HostSentence::by_first_letter`], whose isolate (U+2068) takes the direction the value would have
//! alone, while the line around it still runs left to right.
//!
//! Typography is separate from trust. A technical host value inside a sentence (a destination, an executable path, a
//! version) is set in the monospace face with [`HostSentence::mono`], as the old app's `MonoPeer` runs were, and is
//! escaped, isolated and named exactly as any other host part; only the drawn face differs. Names and host-written
//! prose keep the surrounding interface face ([`HostSentence::host`]).
//!
//! Terminal output is not host text in this sense: it is the remote program's own display (R-07RYQ), drawn by the
//! terminal.
//!
//! Extension points (docs/gpui/foundation-ownership.md): a view that shows a new host-supplied field wraps it with
//! [`HostText::from_host`] where it reads the field and draws it with [`element`] (or [`marked`], for a value with some
//! characters marked) or a [`HostSentence`]; a component that takes host text takes `&HostText` and draws it the same
//! way, or, for wording that is usually the app's own but may name a host value (a dialog's title and summary, a
//! prompt's lines), takes a [`Line`]. A sentence's technical host values go in with [`HostSentence::mono`] rather than
//! by restyling a part from outside, so the escaping and isolation stay this module's.
//! Use [`HostSentence::host_lines`] for multiline failure output. Names and paths stay on one line (R-BHA03).
//! A control's hover help that names a host value takes a [`HostSentence`] through `HoverHelp::sentence`, or one
//! per paragraph through `HoverHelp::paragraphs`. The tooltip draws each through this module's element. The control's
//! accessible description uses each sentence's [`HostSentence::accessible_name`], with a blank line between paragraphs.
//! An identity the user compares (an installation id, a session id: R-9KBGZ wants their spaces visible too) is made
//! with [`HostText::identity`] instead of [`HostText::from_host`], or with [`HostText::identity_abbreviated`] where a
//! compact line shows only its ends. An abbreviated identity is drawn short and named in full, since R-3PVQA's From
//! line wants the shortened ID's accessible name to carry the complete one; hover help that shows the full ID is still
//! the view's to add, through [`HostText::identity`].
//!
//! A sentence can carry links: stretches of a host part that a surface makes clickable (a directly integrated agent's
//! web addresses and file paths). Only an unescaped stretch qualifies ([`HostText::plain_stretches`]), so a link never
//! hides an escape and what a click acts on is exactly the text drawn. The sentence draws a link plain until its
//! owner asks for the hovered one's underline, and reports which link lies under a point through a [`TextProbe`]; what
//! a link does is the owner's business.
//!
//! Transcript selection uses the same layout. The owner keeps byte offsets in the escaped spelling
//! ([`HostSentence::shown_text`]). Only this module sees the extra bytes used for shaping and wrapping.

use std::cell::{Cell, OnceCell, RefCell};
use std::fmt;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use farhelm_proto::text::{escaped_identity as identity_spelling, identity_token};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, Bounds, Div, ElementId, HighlightStyle, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, Point, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, StyledText, TextAlign, TextLayout, UnderlineStyle, Window, WrapBoundary,
    accesskit::Live, canvas, div, point, px, size,
};

use unicode_segmentation::UnicodeSegmentation as _;

use crate::assets;

/// Text a host supplied, as the GUI holds it from the moment it reads it.
///
/// Holds the raw value and two spellings of it. The presentation is
/// drawn, and the accessible spelling, which names it (in a sentence's accessible name, and in `Debug`). For ordinary
/// values ([`HostText::from_host`]) both are the escaped text, and for an identity ([`HostText::identity`]) both are its
/// stricter spelling. Abbreviated identities and paths shortened by [`HostSentence::shorten_path`]
/// are drawn short and named in full (R-Z6HX9).
///
/// Equality compares the raw value and both spellings: two different host values are different values even when they
/// look alike on screen (a homoglyph, say), and two presentations of one value are different values because they draw
/// differently (a hover help that switches between them must count as changed). Hashing uses the raw value alone, which
/// keeps equal values hashing equal.
#[derive(Clone)]
pub struct HostText {
    raw: Arc<str>,
    presentation: SharedString,
    accessible: SharedString,
}

impl HostText {
    /// The bytes an ellipsis would replace. A Markdown path that can be shortened must
    /// keep its fold action even when the whole path is currently visible.
    pub(crate) fn path_omission(&self, path: Range<usize>, limit: usize) -> Option<Range<usize>> {
        let text = self.presentation.get(path.clone())?;
        if text.chars().count() <= limit {
            return None;
        }
        // Keep the slash with the filename, however long it is. Prefer a complete
        // leading directory when it fits. A bare filename has no middle to lose.
        let end = text.trim_end_matches('/').rfind('/')?;
        let budget = limit.saturating_sub(1 + text[end..].chars().count()).max(1);
        let (limit, _) = text[..end].char_indices().nth(budget)?;
        let start = text[..limit]
            .rfind('/')
            .filter(|&i| i > 0)
            .map_or(limit, |i| i + 1);
        if text[start..end].chars().count() < 2 {
            return None;
        }
        Some(path.start + start..path.start + end)
    }

    /// Take a host-supplied value. Call this where the GUI first reads a host-authored field (a session title, a host
    /// name, a model name, an error message relayed from a supervisor), not later at drawing time.
    pub fn from_host(raw: impl Into<Arc<str>>) -> Self {
        let raw = raw.into();
        let presentation = SharedString::from(farhelm_proto::text::escaped(&raw));
        HostText::drawn_as_named(raw, presentation)
    }

    /// Take a host-supplied identity the user compares with another (an installation id in a "recorded as install X;
    /// now reports Y" question, a session id on an approval card), shown so that two different identities never look
    /// alike.
    ///
    /// Printable ASCII is shown as itself except `<`, `(` and `)`; every other character, spaces included, is written
    /// as `<U+XXXX>`, and the empty identity is shown as `(empty)`. Escaping `<` means every `<` on screen starts an
    /// escape, so a literal `<U+0020>` cannot pose as a space; escaping the parentheses keeps `(empty)` for the empty
    /// value alone. UUIDs, domain names and IP addresses still read as they are. Unlike [`from_host`](Self::from_host),
    /// this also spells emoji with their selectors and non-ASCII letters, which the shared table leaves alone so
    /// ordinary titles keep rendering; in a comparison, a look-alike letter shown as itself would pass for the one it
    /// imitates. Ported from the old app's `display_identity`.
    pub fn identity(raw: impl Into<Arc<str>>) -> Self {
        let raw = raw.into();
        let presentation = SharedString::from(identity_spelling(&raw));
        HostText::drawn_as_named(raw, presentation)
    }

    /// Take a host-supplied identity for a compact line that shows only its start and end (R-3PVQA: the approval
    /// card's From line shows "the start and end of the requester's bare ID, never splitting an escape spelling").
    ///
    /// A full session reference (entry UUID, colon, supervisor id) is shortened from its bare id: exactly one valid
    /// entry prefix is dropped, and a bare id that itself looks like a full reference keeps its look-alike prefix as
    /// data. Anything that does not parse as a reference is shortened whole. The shown value is the bare id in
    /// [`identity`](Self::identity)'s spelling, kept whole when that spelling is 16 characters or fewer, and otherwise
    /// cut to about its first 8 and last 4 shown characters around `…`. The cuts fall only between whole per-character
    /// spellings, so an escape at a cut is kept whole and the kept ends may run longer than 8 and 4.
    ///
    /// Only the drawing is short. The accessible spelling is [`identity`](Self::identity)'s spelling of the whole
    /// reference, entry prefix included, so a sentence holding this part is named with the complete ID (R-3PVQA: the
    /// shortened ID's "hover and accessible name carry the complete entry-prefixed ID"), as the old card's label was.
    /// The hover is not this type's: a view that shows the full ID there builds its help from an
    /// [`identity`](Self::identity) of the same raw value. The raw value is the whole reference too, so a copy or an
    /// operation gets every byte. Ported from the old app's `shortened_requester_id`.
    pub fn identity_abbreviated(raw: impl Into<Arc<str>>) -> Self {
        let raw = raw.into();
        HostText {
            presentation: SharedString::from(abbreviated_identity_spelling(&raw)),
            accessible: SharedString::from(identity_spelling(&raw)),
            raw,
        }
    }

    /// A value named exactly as it is drawn, which is every constructor's but the abbreviation's.
    fn drawn_as_named(raw: Arc<str>, presentation: SharedString) -> Self {
        HostText {
            raw,
            accessible: presentation.clone(),
            presentation,
        }
    }

    /// The value exactly as the host wrote it, for editing (a rename draft starts from it) and for operations (it goes
    /// back to the helm byte for byte). Never for display: an escaped presentation never becomes a saved value, and a
    /// raw value never becomes a label.
    pub fn raw(&self) -> &str {
        &self.raw
    }

    /// Whether the drawn spelling differs from the host's own text: for an ordinary value, whether it holds a character
    /// the escaping makes visible (an invisible or direction-changing one, say, or a literal `<U+` that would pass for an
    /// escape). A view that otherwise shows only an editable raw copy uses this to decide whether an escaped view is
    /// needed at all, so ordinary text is not shown twice. An identity's spelling escapes more (spaces, non-ASCII
    /// letters), so for one this is true more often.
    pub fn is_escaped(&self) -> bool {
        self.presentation.as_ref() != &*self.raw
    }

    /// How many characters the value is drawn with, escapes spelled out, for saying how much of it is out of view
    /// ([`crate::components::more_mark`]).
    pub(crate) fn drawn_characters(&self) -> usize {
        self.presentation.chars().count()
    }

    /// The escaped presentation, for this module's elements only.
    fn presentation(&self) -> SharedString {
        self.presentation.clone()
    }

    /// The escaped spelling that names the value, for accessible names and `Debug` only.
    fn accessible(&self) -> SharedString {
        self.accessible.clone()
    }

    /// The stretches of this value that `find` picks out of its drawn spelling and that the escaping left exactly as the
    /// host wrote them, each with its text: the web addresses and file paths a directly integrated agent's transcript
    /// makes clickable ([`HostSentence::link`]).
    ///
    /// `find` reads the presentation, so a stretch is exactly what the user sees, and only an unescaped stretch counts:
    /// its text is then the host's own bytes, so what a click acts on is what is drawn (R-2VP7A: "what is shown is what
    /// opens"). A stretch that touches an escape on either side is dropped too. A link drawn up against a `<U+202E>`
    /// would end mid-word where the agent's text visibly runs on into a hidden character, and an underline that stops
    /// there invites reading the escape as part of the link; such text stays escaped and plain. Autolink brackets
    /// (`<https://…>`) are the host's own `<` and `>`, not escapes, and do not count as touching one.
    ///
    /// A value drawn in any spelling but the shared escaping has none: an identity's spelling escapes more (its spaces,
    /// say), so where it differs, its presentation is not the host's text even where it looks it. The returned text is
    /// for acting on (a URL to open, a path to check), never for drawing; drawing stays with this module's elements.
    pub(crate) fn plain_stretches(
        &self,
        find: impl FnOnce(&str) -> Vec<Range<usize>>,
    ) -> Vec<(Range<usize>, String)> {
        let presentation = self.presentation.as_ref();
        let mut spelled = String::with_capacity(presentation.len());
        let mut escaped = Vec::with_capacity(presentation.len());
        for unit in farhelm_proto::text::escaped_units(&self.raw) {
            let is_escape = matches!(unit, std::borrow::Cow::Owned(_));
            escaped.extend(std::iter::repeat_n(is_escape, unit.len()));
            spelled.push_str(&unit);
        }
        if spelled != presentation {
            return Vec::new();
        }
        let touches_escape = |range: &Range<usize>| {
            escaped[range.clone()].iter().any(|&byte| byte)
                || range
                    .start
                    .checked_sub(1)
                    .is_some_and(|before| escaped[before])
                || escaped.get(range.end).is_some_and(|&after| after)
        };
        find(presentation)
            .into_iter()
            .filter(|range| {
                range.start < range.end
                    && presentation.get(range.clone()).is_some()
                    && !touches_escape(range)
            })
            .map(|range| {
                let text = presentation[range.clone()].to_owned();
                (range, text)
            })
            .collect()
    }
}

impl PartialEq for HostText {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
            && self.presentation == other.presentation
            && self.accessible == other.accessible
    }
}

impl Eq for HostText {}

impl std::hash::Hash for HostText {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.raw.hash(state);
    }
}

/// Prints the accessible spelling, so a host value in a log or test message is as visible as on screen, and an
/// abbreviated identity shows in full.
impl fmt::Debug for HostText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("HostText")
            .field(&self.accessible.as_ref())
            .finish()
    }
}

/// What follows `reason` before another sentence: a full stop unless the helm's words already end with one, so a
/// message like "Could not reconnect." does not read "reconnect..".
pub(crate) fn sentence_gap(reason: &HostText) -> &'static str {
    farhelm_proto::text::sentence_gap(reason.raw())
}

/// Draw `text` on its own: its escaped presentation in a text element of its own, so its direction stays inside it.
/// It inherits the surrounding text style (font, size, color), as any label does.
pub fn element(text: &HostText) -> Div {
    div().child(text.presentation())
}

/// Draw `text` like [`element`], with some of its characters drawn in `style`: the quick switcher's matched characters
/// (R-5Z8ZW: rows show their values with matching characters marked; the old switcher drew
/// them in the accent color at weight 600).
///
/// `marks` is handed the escaped presentation, the spelling the user sees, and returns the char indices to mark in it.
/// A caller matching raw text must account for the width of each escape when placing those indices. Indices inside
/// a `<U+…>` escape or past the end are dropped, so an escape can never be partly marked.
/// The value stays one text element, so its direction stays
/// isolated, and it has no accessible name of its own, as [`element`] has none: the marks are drawn, not announced.
///
/// The presentation reaches `marks` only to locate marks. A caller must not keep it or draw it, which would put a
/// host value on screen outside this module's elements (the one rule of R-BHA03).
pub fn marked(
    text: &HostText,
    marks: impl FnOnce(&str) -> Vec<usize>,
    style: HighlightStyle,
) -> Div {
    let presentation = text.presentation();
    let ranges = mark_ranges(&presentation, marks(&presentation));
    div().child(
        StyledText::new(presentation)
            .with_highlights(ranges.into_iter().map(|range| (range, style))),
    )
}

/// The byte ranges of `presentation` to draw marked, for the char indices `chosen`: in order, adjacent characters
/// joined into one range, and nothing inside an escape or past the end.
fn mark_ranges(presentation: &str, mut chosen: Vec<usize>) -> Vec<Range<usize>> {
    chosen.sort_unstable();
    chosen.dedup();
    // Every `<U+` in a presentation starts an escape (a literal `<U+` a host typed has its `<` escaped), running to the
    // next `>`.
    let escapes: Vec<Range<usize>> = presentation
        .match_indices("<U+")
        .filter_map(|(start, _)| {
            presentation[start..]
                .find('>')
                .map(|end| start..start + end + 1)
        })
        .collect();
    let chars: Vec<(usize, char)> = presentation.char_indices().collect();
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for index in chosen {
        let Some(&(start, ch)) = chars.get(index) else {
            continue;
        };
        if escapes.iter().any(|escape| escape.contains(&start)) {
            continue;
        }
        let end = start + ch.len_utf8();
        match ranges.last_mut() {
            Some(last) if last.end == start => last.end = end,
            _ => ranges.push(start..end),
        }
    }
    ranges
}

/// Uninstall can be refused even when removing the entry locally is still safe.
pub(crate) const REMOVE_INSTEAD: &str =
    "To stop using this host without uninstalling, choose Remove in this host's menu instead.";

/// Match the helm's plain refusal while isolating each host value separately.
/// The ID comes straight from the reply. Passing the helm's explanation through
/// ordinary host escaping would make a space look like a literal escape.
pub(crate) fn duplicate_identity_sentence(
    id: impl Into<ElementId>,
    dup: &farhelm_proto::ui_channel::DuplicateIdentityRefusal,
) -> HostSentence {
    use farhelm_proto::ui_channel::DuplicateIdentitySurface;
    let sentence = HostSentence::new(id);
    let sentence = match &dup.surface {
        DuplicateIdentitySurface::HostAction { host_name } => sentence
            .text("Request refused, so nothing was queued. \"")
            .host(&HostText::from_host(host_name.clone()))
            .text("\""),
        DuplicateIdentitySurface::Uninstall | DuplicateIdentitySurface::ContainerCheck => {
            sentence.text("This host")
        }
    };
    let sentence = sentence
        .text(" reported Farhelm ID \"")
        .host(&HostText::identity(dup.identity.clone()))
        .text("\", which ");
    let sentence = match &dup.holder_name {
        Some(name) => sentence
            .text("matches the ID of \"")
            .host(&HostText::from_host(name.clone()))
            .text("\""),
        None => sentence.text("matched another entry's ID"),
    };
    let sentence = sentence.text(". Resolve the conflict in the Hosts panel in the main window");
    if matches!(dup.surface, DuplicateIdentitySurface::Uninstall) {
        sentence
            .text(" before choosing Uninstall again. ")
            .text(REMOVE_INSTEAD)
    } else {
        sentence.text(".")
    }
}

/// [`HostText::identity_abbreviated`]'s presentation.
fn abbreviated_identity_spelling(raw: &str) -> String {
    let reference = raw.parse::<farhelm_proto::SessionRef>().ok();
    let bare = reference
        .as_ref()
        .map_or(raw, farhelm_proto::SessionRef::bare_id);
    let tokens: Vec<String> = bare.chars().map(identity_token).collect();
    // Budgets count shown characters, not raw ones: eight invisible characters would otherwise become eighty shown
    // ones. Tokens are ASCII, so their byte length is their shown width.
    if tokens.iter().map(String::len).sum::<usize>() <= 16 {
        return identity_spelling(bare);
    }
    let mut start = 0;
    let mut width = 0;
    while start < tokens.len() && width < 8 {
        width += tokens[start].len();
        start += 1;
    }
    let mut end = tokens.len();
    width = 0;
    while end > start && width < 4 {
        end -= 1;
        width += tokens[end].len();
    }
    // The two ends met, so nothing would be left out: show it all rather than an ellipsis that hides nothing.
    if start == end {
        return tokens.concat();
    }
    format!("{}…{}", tokens[..start].concat(), tokens[end..].concat())
}

/// One part of a [`HostSentence`]. `Debug` prints a host part through [`HostText`]'s own `Debug`, escaped.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Part {
    /// The app's own words.
    App(SharedString, Option<Emphasis>),
    /// A host's value, in the surrounding face.
    Host(HostText),
    /// A host's value in the monospace face: a [`Part::Host`] in every respect but the face it is drawn in.
    Mono(HostText),
    /// One host value with changes of weight, slant or color inside its escaped presentation.
    Emphasized(HostText, EmphasizedRanges),
}

/// Changes to a run's appearance leave its escaping, direction and name alone. A Markdown label may
/// also be bold or italic, so the three properties are independent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Emphasis {
    pub(crate) strong: bool,
    pub(crate) italic: bool,
    pub(crate) tint: Option<crate::theme::Token>,
}

impl Emphasis {
    fn highlight(self) -> HighlightStyle {
        HighlightStyle {
            font_weight: self.strong.then_some(gpui::FontWeight::BOLD),
            font_style: self.italic.then_some(gpui::FontStyle::Italic),
            color: self.tint.map(crate::theme::color),
            ..Default::default()
        }
    }
}

/// Have a screen reader told of `label` when it appears and when its words change, without the user going there. For a
/// label that is not a [`HostSentence`], which has [`HostSentence::announced`].
///
/// `Live::Polite` waits until the reader has finished what it is saying, and `Live::Assertive` interrupts it. `label`
/// needs an id, `Role::Label` and an accessible name. The role gives it a value, without which macOS announces nothing,
/// and Linux announces the name (`vendor/README.md`, "GPUI", the label-value layer). Another role works if the caller
/// also sets `aria_value` to the same words, as the dictation status does. A status or alert role alone is announced on
/// neither.
///
/// Put this on the words alone. Everything inside a live element is live too, so on a group it would also read out the
/// buttons and clocks in it.
pub(crate) fn announced<E: StatefulInteractiveElement>(label: E, live: Live) -> E {
    label.a11y_synthetic_children(move |builder| builder.parent_node().set_live(live))
}

/// A line that mixes the app's own words with host-supplied text ("Delete «api-refactor» on «build-box»?"), drawn as
/// one text element that wraps like a sentence, and exposed to assistive technology (and to the agent bridge's element
/// list) as one label node under its id, named by [`HostSentence::accessible_name`].
///
/// One text element is what lets the sentence break between words wherever the line runs out, with no wrapped line
/// starting on the space after a host value; a row of one element per part could only wrap whole parts, so it broke
/// early at part boundaries. Each host value is drawn as its escaped presentation inside an isolate, left to right
/// unless [`HostSentence::by_first_letter`] says otherwise, which is what keeps a right-to-left value from reordering
/// the app's words around it (the module docs say why that holds). The drawn string is never named: the accessible name
/// has no isolates. The text carries no id of its own, so a screen reader reads the sentence once, by its name.
///
/// A clone draws the same parts under the same id, so two clones drawn in one frame are two nodes with one id; a
/// sentence is cloned to be kept (inside a frozen [`Question`](crate::prompt::Question), say), not to be drawn twice.
///
/// Equality compares the id and every part, host parts as [`HostText`]'s own equality does (raw value and spellings), so
/// two sentences that differ only by a hidden character in a host value are different; `Debug` prints host parts
/// escaped.
#[derive(Clone, Debug, PartialEq, Eq, IntoElement)]
pub struct HostSentence {
    id: ElementId,
    parts: Vec<Part>,
    underlined_query: Option<(String, bool)>,
    named_by_parent: bool,
    /// Whether each host value takes its direction from its own first letter ([`HostSentence::by_first_letter`]).
    by_first_letter: bool,
    /// How many characters fit on a line of the column it is drawn in, if it is ([`HostSentence::in_column`]). Kept small
    /// for the same reason `links` is boxed.
    column: Option<u16>,
    /// How a screen reader is told of the sentence when it appears, if it is ([`HostSentence::announced`]).
    live: Option<Live>,
    /// Optional drawing state, boxed since a sentence is often carried in a `Result`'s error.
    links: Option<Box<SentenceLinks>>,
}

/// One value's location in the displayed sentence. Disclosure punctuation separates host
/// values, but the terminal's link recognizer still needs to see the line as a whole.
pub(crate) struct HostPart<'a> {
    pub index: usize,
    pub offset: usize,
    pub value: &'a HostText,
    pub styles: &'a [(Range<usize>, Emphasis)],
}

/// Links and selection share a single layout, including on a folded transcript row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SentenceLinks {
    /// A folded Markdown line still names each target, through the expanded sentence's escaped name.
    expanded_name: Option<SharedString>,
    /// In the order added: each the index of its host part and a byte range of that part's presentation.
    ranges: Vec<(usize, Range<usize>)>,
    /// Which of `ranges` is drawn underlined, the owner's hovered one.
    underlined: Option<usize>,
    /// One slot for both kinds of hit test, refreshed at paint even when no link can act.
    probe: Option<TextProbe>,
    /// Byte range in the shown spelling and the theme's selection tint.
    selection: Option<(Range<usize>, gpui::Hsla)>,
    /// A folded row keeps the cut with its height after the probe is gone.
    cut: Option<Rc<Cell<Option<usize>>>>,
}

impl HostSentence {
    /// An empty sentence drawn under `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        HostSentence {
            id: id.into(),
            parts: Vec::new(),
            underlined_query: None,
            named_by_parent: false,
            by_first_letter: false,
            column: None,
            live: None,
            links: None,
        }
    }

    /// Have a screen reader told of the sentence when it appears and when its words change, without the user going
    /// there. A redraw with the same words under the same id repeats nothing; the same words under a new id are a new
    /// sentence and are announced again. See [`announced`] for what `live` chooses.
    ///
    /// NOTE: A sentence whose parent names it ([`named_by_parent`](Self::named_by_parent)) has no label of its own to
    /// announce, so there this does nothing.
    pub(crate) fn announced(mut self, live: Live) -> Self {
        self.live = Some(live);
        self
    }

    /// Give a second rendering its own node, such as a tooltip that repeats a visible menu description.
    pub(crate) fn with_id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Draw the isolated words without repeating their accessible name as a child label, which a screen reader would
    /// read a second time. The caller must give the owning control a name that says what this sentence says: its
    /// `accessible_name`, as the recovery card does for its focusable group, or a longer name that includes it, as the
    /// launcher's rows do.
    pub(crate) fn named_by_parent(mut self) -> Self {
        self.named_by_parent = true;
        self
    }

    /// Let each host value run in the direction of its own first letter, as it does drawn alone ([`element`]), instead
    /// of always left to right. For prose the user reads for its meaning, where the words around a file name in a Hebrew
    /// or Arabic sentence would otherwise trade places. A command, a flag or an address keeps the default: those read
    /// left to right whatever letter they start with.
    ///
    /// The value stays as isolated as in any sentence, and the line itself stays left to right.
    pub(crate) fn by_first_letter(mut self) -> Self {
        self.by_first_letter = true;
        self
    }

    /// Draw a name that the enclosing row already announces. A bare name
    /// keeps its own paragraph direction as in [`element`]. A name that
    /// includes app words keeps a separate isolate around each host part.
    pub(crate) fn label_element(self) -> Div {
        if let [Part::Host(value)] = self.parts.as_slice()
            && self.underlined_query.is_none()
            && self.links.is_none()
        {
            return element(value);
        }
        div().child(self.named_by_parent())
    }

    /// Append the app's own words.
    pub fn text(mut self, words: impl Into<SharedString>) -> Self {
        self.parts.push(Part::App(words.into(), None));
        self
    }

    /// Distinguish a disclosure's delimiters from the host text on either side.
    pub(crate) fn tinted_text(mut self, words: &'static str, tint: crate::theme::Token) -> Self {
        self.parts.push(Part::App(
            words.into(),
            Some(Emphasis {
                tint: Some(tint),
                ..Default::default()
            }),
        ));
        self
    }

    /// A collapsed reply names the same escaped destinations as its expanded form (R-Z6HX9).
    pub(crate) fn named_by_expansion(mut self, expanded: &Self) -> Self {
        self.links.get_or_insert_default().expanded_name = Some(expanded.accessible_name());
        self
    }

    /// Add the enclosing alert's introduction while retaining the body’s host-text parts and their isolation.
    pub(crate) fn prepend_text(mut self, words: impl Into<SharedString>) -> Self {
        self.parts.insert(0, Part::App(words.into(), None));
        self
    }

    /// Append another line's words, its host values still isolated and escaped once: a refusal's reason after the name of
    /// what it refuses. Only the parts carry over, not the other sentence's id or links.
    pub(crate) fn line(mut self, line: &Line) -> Self {
        match line {
            Line::App(words) => self.text(words.clone()),
            Line::Sentence(sentence) => {
                self.parts.extend(sentence.parts.iter().cloned());
                self
            }
        }
    }

    /// Append a host's value, drawn in the sentence's own face. For names and host-written prose.
    pub fn host(mut self, text: &HostText) -> Self {
        self.parts.push(Part::Host(text.clone()));
        self
    }

    /// Keep the lines of diagnostic output in one label. Use [Self::host] for a name or path (R-BHA03, R-07RYQ).
    ///
    /// Split the raw output because the escaped spelling has already turned line feeds into visible text.
    /// Each line gets its own isolate. Only the app's separators cross paragraph boundaries. Using
    /// `split` instead of `lines` keeps trailing empty lines and leaves carriage returns visible.
    pub(crate) fn host_lines(mut self, text: &HostText) -> Self {
        if !text.raw().contains('\n') {
            return self.host(text);
        }
        for (index, line) in text.raw().split('\n').enumerate() {
            if index > 0 {
                self = self.text("\n");
            }
            self = self.host(&HostText::from_host(line));
        }
        self
    }

    /// Append a technical host value (a destination, a path, a version), drawn in the monospace face, the
    /// terminal's face, at the sentence's size and color, as the old app set its `MonoPeer` runs in `--font-mono`.
    ///
    /// Only the face differs from [`host`](Self::host): the part is the same escaped presentation in the same isolate,
    /// drawn as a run of the sentence's one text element, so its direction stays isolated, and the accessible name (and
    /// so a hover help's description) names it escaped exactly as a host part. Equality still tells the two apart,
    /// since the sentences draw differently.
    pub fn mono(mut self, text: &HostText) -> Self {
        self.parts.push(Part::Mono(text.clone()));
        self
    }

    /// Wrap for a table column with room for `cells` characters on a line, where most values are longer than that and
    /// few are prose. A word that doesn't fit also breaks after the separators inside it, and an item of a
    /// comma-separated list that does fit stays whole. See [`column_breaks`]. None of this changes how wide the text
    /// is on one line, so a column can be sized before its width is known.
    pub(crate) fn in_column(mut self, cells: u16) -> Self {
        self.column = Some(cells);
        self
    }

    /// The sentence as it reads on screen, for a copy of what the user selected: the app's words as they are and each
    /// host value in its escaped presentation, without the isolates that only steer drawing. So a copy holds exactly
    /// what was drawn, and a hidden character a host wrote reaches the clipboard as its visible escape, never as itself
    /// (the escaping is R-07RYQ's; that a copy holds what was drawn is R-Z6HX9's).
    pub(crate) fn shown_text(&self) -> String {
        let mut text = String::new();
        for part in &self.parts {
            match part {
                Part::App(words, _) => text.push_str(words),
                Part::Host(value) | Part::Mono(value) | Part::Emphasized(value, _) => {
                    text.push_str(&value.presentation())
                }
            }
        }
        text
    }

    /// Style spans within one [`HostText::from_host`] value. Each span gives its length in raw Unicode scalars
    /// and its emphasis. The whole value keeps one isolate, one escaped spelling and one set of link offsets.
    ///
    /// Even the escape for a literal `<U+` depends on the text in the next span when one ends in `<`. Each scalar
    /// owns one complete escaped unit, so counting those same units keeps an escape in the style of its character.
    pub(crate) fn emphasized(
        mut self,
        text: &HostText,
        spans: Vec<(usize, Option<Emphasis>)>,
    ) -> Self {
        let mut units = farhelm_proto::text::escaped_units(text.raw());
        let mut ranges = Vec::new();
        let mut start = 0;
        for (length, emphasis) in spans {
            let end = start
                + units
                    .by_ref()
                    .take(length)
                    .map(|unit| unit.len())
                    .sum::<usize>();
            if let Some(emphasis) = emphasis {
                ranges.push((start..end, emphasis));
            }
            start = end;
        }
        self.parts.push(Part::Emphasized(text.clone(), ranges));
        self
    }

    /// Iterate in copy order. The offsets omit the isolates added only when drawing.
    pub(crate) fn host_parts(&self) -> impl Iterator<Item = HostPart<'_>> {
        let mut offset = 0;
        self.parts
            .iter()
            .enumerate()
            .filter_map(move |(index, part)| {
                let start = offset;
                let (value, styles) = match part {
                    Part::App(words, _) => {
                        offset += words.len();
                        return None;
                    }
                    Part::Host(value) | Part::Mono(value) => (value, &[][..]),
                    Part::Emphasized(value, ranges) => (value, ranges.as_slice()),
                };
                offset += value.presentation.len();
                Some(HostPart {
                    index,
                    offset: start,
                    value,
                    styles,
                })
            })
    }

    /// Shorten one path from `plain_stretches` and return its new hit range (R-Z6HX9).
    /// Its bytes are identical before and after escaping. Change only the presentation,
    /// leaving the raw value and the accessible name intact. The caller registers hits in
    /// reading order so earlier ones stay put and later ones can account for the new end.
    pub(crate) fn shorten_path(
        &mut self,
        index: usize,
        path: Range<usize>,
        limit: usize,
    ) -> Option<Range<usize>> {
        let part = &mut self.parts[index];
        let (value, styles) = match part {
            Part::Host(value) => (value, None),
            Part::Emphasized(value, styles) => (value, Some(styles)),
            Part::App(..) | Part::Mono(_) => return None,
        };
        let cut = value.path_omission(path.clone(), limit)?;
        let mut shown = value.presentation.to_string();
        shown.replace_range(cut.clone(), "…");
        value.presentation = shown.into();
        let mut styles = styles.map(std::mem::take).unwrap_or_default();

        // One path can cross emphasis boundaries. A boundary in the omitted
        // text collapses to the ellipsis. Give that glyph the app's own tint.
        let after = cut.start + '…'.len_utf8();
        let shift = |at: usize| {
            if at >= cut.end {
                after + (at - cut.end)
            } else {
                at.min(cut.start)
            }
        };
        for (range, _) in &mut styles {
            *range = shift(range.start)..shift(range.end);
        }
        styles.retain(|(range, _)| !range.is_empty());
        styles.push((
            cut.start..after,
            Emphasis {
                tint: Some(crate::theme::TERMINAL.ansi[12]),
                ..Default::default()
            },
        ));
        *part = Part::Emphasized(value.clone(), styles);
        Some(path.start..shift(path.end))
    }

    /// Register a hit region on a host part. The caller checks actionable links with
    /// `plain_stretches`. A disclosure control can include escaped bytes because it opens nothing.
    pub(crate) fn link(mut self, index: usize, range: Range<usize>) -> Self {
        let fits = match &self.parts[index] {
            Part::App(..) => false,
            Part::Host(value) | Part::Mono(value) | Part::Emphasized(value, _) => {
                range.start < range.end && value.presentation.get(range.clone()).is_some()
            }
        };
        if fits {
            self.links
                .get_or_insert_default()
                .ranges
                .push((index, range));
        }
        self
    }

    /// Draw link `index` (in [`link`](Self::link) order) underlined, as a surface does for the link under the pointer
    /// once it would act on a click. `None`, or an index past the last link, underlines nothing.
    pub(crate) fn underline_link(mut self, index: Option<usize>) -> Self {
        if index.is_some() || self.links.is_some() {
            self.links.get_or_insert_default().underlined = index;
        }
        self
    }

    /// Clear the link ranges while keeping the layout available for selection.
    pub(crate) fn without_links(mut self) -> Self {
        if let Some(links) = &mut self.links {
            links.ranges.clear();
        }
        self
    }

    /// Report the drawn text's layout through `probe` for both link and selection hit testing.
    pub(crate) fn probe(mut self, probe: TextProbe) -> Self {
        self.links.get_or_insert_default().probe = Some(probe);
        self
    }

    /// Tint just the selected bytes of [`Self::shown_text`]. The same range survives rewrapping.
    pub(crate) fn selected(mut self, range: Range<usize>, color: gpui::Hsla) -> Self {
        self.links.get_or_insert_default().selection = Some((range, color));
        self
    }

    /// Have [`Self::folded_title`] report the visible prefix length in [`Self::shown_text`] bytes.
    /// The row cache needs it even for a title measured offscreen and never painted.
    pub(crate) fn record_cut(mut self, cut: Rc<Cell<Option<usize>>>) -> Self {
        self.links.get_or_insert_default().cut = Some(cut);
        self
    }

    /// Fit a folded transcript title to the space left after the gutter, stats and clock. These
    /// titles use the terminal face throughout, with at most one host value at the end. Keep
    /// its isolate balanced and never show a partial escape, even when only the "<" would fit.
    ///
    /// A cut title reports no links and excludes the cut mark from selection. Its accessible name
    /// always covers the entire title. As in [`RenderOnce::render`], a title
    /// [`named_by_parent`](Self::named_by_parent) is drawn without a label of its own, or the row would be read twice.
    pub(crate) fn folded_title(
        self,
        width: Pixels,
        font_size: Pixels,
        window: &Window,
    ) -> gpui::AnyElement {
        let (text, _, emphasized, _) = self.drawn_with_links();
        let report = |end: usize| {
            if let Some(cut) = self.links.as_ref().and_then(|links| links.cut.as_ref()) {
                let hidden: usize = text[..end].matches(drawing_mark).map(str::len).sum();
                cut.set(Some(end - hidden));
            }
        };
        let measured = |value: SharedString| {
            let run = gpui::TextStyle {
                font_family: assets::TERMINAL_FONT.into(),
                ..Default::default()
            }
            .to_run(value.len());
            window
                .text_system()
                .shape_line(value, font_size, &[run], None)
                .width
        };
        if measured(text.clone()) <= width {
            report(text.len());
            return self.into_any_element();
        }
        // What a cut at `end` draws, and where in the title it really falls.
        let cut = |mut end: usize| {
            // Only the host-text escape table can introduce "<U+" in a host presentation.
            if let Some(start) = text[..end].rfind('<')
                && text[start..].starts_with("<U+")
                && !text[start..end].contains('>')
            {
                end = start;
            }
            let mut prefix = text[..end].to_owned();
            if prefix.contains(OPENERS) && !prefix.contains(PDI) {
                prefix.push(PDI);
            }
            prefix.push('…');
            (end, SharedString::from(prefix))
        };
        // Search by halves for the longest prefix that fits, measuring what would be drawn. The glyph at the room's
        // edge can't tell where to cut: in right-to-left text it is one of the first characters read. Where letters
        // join, one more letter can make the text a little narrower, so the search can stop a letter early. Going by
        // grapheme keeps a flag or a letter with its vowel sign from turning into another character at the cut.
        let ends: Vec<usize> = text.grapheme_indices(true).map(|(end, _)| end).collect();
        let fitting = ends.partition_point(|&end| measured(cut(end).1) <= width);
        let (end, shown) = cut(fitting.checked_sub(1).map_or(0, |last| ends[last]));
        report(end);
        // Preserve the tint of a path's ellipsis even when the pane cuts
        // the title farther to the right and adds its own ellipsis.
        let highlights = emphasized
            .into_iter()
            .filter(|(range, _)| range.end <= end)
            .map(|(range, style)| (range, style.highlight()));
        let name = (!self.named_by_parent).then(|| self.accessible_name());
        let text = StyledText::new(shown).with_highlights(highlights);
        let background = self.selection_layer(&text, Vec::new(), end);
        div()
            .id(self.id.clone())
            .when_some(name, |label, name| label.role(Role::Label).aria_label(name))
            .children(background)
            .child(text)
            .into_any_element()
    }

    /// Mark matches in drawn text. Launcher values use the search's ASCII fold by default, with Unicode
    /// lowercase for template names. Escaping and accessible names stay with the sentence.
    pub(crate) fn underline_matches(self, query: &str) -> Self {
        self.underlined(query, false)
    }

    /// Template search lowercases whole names, including final sigma in Greek, before looking for a substring.
    pub(crate) fn underline_template_matches(self, query: &str) -> Self {
        self.underlined(query, true)
    }

    fn underlined(mut self, query: &str, unicode: bool) -> Self {
        if !query.is_empty() {
            let query = farhelm_proto::text::escaped(query);
            let folded = if unicode {
                query.to_lowercase()
            } else {
                query.to_ascii_lowercase()
            };
            self.underlined_query = Some((folded, unicode));
        }
        self
    }

    /// The sentence as assistive technology reads it: the app's words as they are and each host value escaped, so an
    /// accessible name shows a hidden character exactly as the screen does (R-07RYQ: "accessible names included").
    /// A host value is named by its accessible spelling. Abbreviated identities and
    /// shortened paths are named in full.
    /// A folded reply takes its name from the expanded sentence, so each label includes its destination (R-Z6HX9).
    pub fn accessible_name(&self) -> SharedString {
        if let Some(name) = self
            .links
            .as_ref()
            .and_then(|links| links.expanded_name.as_ref())
        {
            return name.clone();
        }
        let mut name = String::new();
        for part in &self.parts {
            match part {
                Part::App(words, _) => name.push_str(words),
                Part::Host(text) | Part::Mono(text) | Part::Emphasized(text, _) => {
                    name.push_str(&text.accessible())
                }
            }
        }
        name.into()
    }

    /// What a table cell is called: its column's title before its value, given both sentences'
    /// [`accessible_name`](Self::accessible_name). A reader who hears one cell at a time still knows what the value is,
    /// and that a cell has none. A column without a title leaves the value by itself.
    pub(crate) fn name_in_column(title: &str, value: &str) -> SharedString {
        match (title, value) {
            ("", value) => value.to_owned().into(),
            (title, "") => format!("{title}: empty").into(),
            (title, value) => format!("{title}: {value}").into(),
        }
    }

    /// One name for a control that stands for several sentences, such as a table by its columns: what the app calls it,
    /// if anything, then each sentence's [`accessible_name`](Self::accessible_name). Empty ones are left out, since many
    /// tables have no title over their first column.
    pub(crate) fn name_for_all(kind: &'static str, names: &[SharedString]) -> SharedString {
        let names: Vec<&str> = names
            .iter()
            .map(|name| name.as_ref())
            .filter(|name| !name.is_empty())
            .collect();
        match (kind, names.join(", ")) {
            (kind, names) if names.is_empty() => kind.into(),
            ("", names) => names.into(),
            (kind, names) => format!("{kind}: {names}").into(),
        }
    }

    /// The string the sentence draws, isolates included, for tests outside this module that check which values a
    /// sentence isolates (with [`tests::paints_isolated`]) without drawing it in a window.
    #[cfg(test)]
    pub(crate) fn drawn_text(&self) -> SharedString {
        self.drawn().0
    }

    /// [`drawn_with_links`](Self::drawn_with_links) without the links, for the tests of how a sentence is drawn.
    #[cfg(test)]
    fn drawn(&self) -> (SharedString, Vec<Range<usize>>, EmphasizedRanges) {
        let (text, mono, emphasized, _) = self.drawn_with_links();
        (text, mono, emphasized)
    }

    /// The string the sentence draws, the byte ranges in it set in the monospace face, the ranges drawn with an
    /// [`Emphasis`], and each link's range, in link order: the app's words as they are, and every host value as its
    /// escaped presentation inside [`LRI`] (or [`FSI`]) … [`PDI`]. Drawing only, never a name or a value.
    ///
    /// The isolate opens before any spaces the app's words end with, so those spaces sit inside it, still spaces in
    /// the same place. GPUI keeps a line break only where a glyph starts, and on macOS an isolate opened right after
    /// the space took away the break before the value and wrapped the word before it onto the value's line (CoreText,
    /// it appears, gives GPUI no glyph at the isolate). A space has a glyph on every platform.
    ///
    /// Every host part, whatever its face, goes through this one arm, so the isolate cannot be kept on one kind of
    /// host part and dropped from the other. A monospace range covers the value and its closing isolate, not the spaces
    /// before it, which keep the sentence's face. A link's range moves with its part's start and nothing else, since the
    /// presentation is drawn unchanged.
    fn drawn_with_links(
        &self,
    ) -> (
        SharedString,
        Vec<Range<usize>>,
        EmphasizedRanges,
        Vec<Range<usize>>,
    ) {
        let opener = if self.by_first_letter { FSI } else { LRI };
        let mut text = String::new();
        let mut mono = Vec::new();
        let mut emphasized = Vec::new();
        let mut starts = vec![0; self.parts.len()];
        for (index, part) in self.parts.iter().enumerate() {
            let value = match part {
                Part::App(words, style) => {
                    let start = text.len();
                    text.push_str(words);
                    if let Some(style) = style {
                        emphasized.push((start..text.len(), *style));
                    }
                    continue;
                }
                Part::Host(value) | Part::Mono(value) | Part::Emphasized(value, _) => value,
            };
            text.insert(text.trim_end_matches(' ').len(), opener);
            let start = text.len();
            starts[index] = start;
            text.push_str(&value.presentation());
            text.push(PDI);
            match part {
                Part::Mono(_) => mono.push(start..text.len()),
                Part::Emphasized(_, ranges) => emphasized.extend(
                    ranges
                        .iter()
                        .map(|(range, style)| (start + range.start..start + range.end, *style)),
                ),
                Part::App(..) | Part::Host(_) => {}
            }
        }
        let mut links = self
            .links
            .iter()
            .flat_map(|links| &links.ranges)
            .map(|(part, range)| starts[*part] + range.start..starts[*part] + range.end)
            .collect::<Vec<_>>();
        if let Some(cells) = self.column {
            let marks = column_breaks(&text, cells.into());
            // A mark at a range's edge stays outside it.
            let before = |at: usize| marks.partition_point(|&(mark, _)| mark < at) * MARK_BYTES;
            let moved = |range: &mut Range<usize>| {
                *range = range.start + before(range.start + 1)..range.end + before(range.end);
            };
            mono.iter_mut().for_each(moved);
            emphasized.iter_mut().for_each(|(range, _)| moved(range));
            links.iter_mut().for_each(moved);
            text = with_marks(&text, &marks);
        }
        (text.into(), mono, emphasized, links)
    }

    /// The drawn text with its styles: what both [`HostSentence::shaped`] and the element itself lay out.
    fn drawing(&self) -> Drawing {
        let (text, mono, emphasized, links) = self.drawn_with_links();
        // GPUI applies a font family override only to runs that lie wholly inside its range, and a text with no
        // highlights is one run, so every monospace range is also handed in as a highlight that changes nothing, which
        // splits the runs at its edges. Both resolve against the inherited style at layout, so size and color still
        // come from the surrounding text.
        let runs = sentence_runs(&text, &mono, self.underlined_query.as_ref());
        let mut overlays: Vec<(Range<usize>, HighlightStyle)> = emphasized
            .iter()
            .map(|(range, emphasis)| (range.clone(), emphasis.highlight()))
            .collect();
        overlays.extend(
            self.links
                .as_ref()
                .and_then(|sentence_links| sentence_links.underlined)
                .and_then(|index| links.get(index))
                .map(|range| {
                    let underline = UnderlineStyle {
                        thickness: px(1.),
                        ..Default::default()
                    };
                    (
                        range.clone(),
                        HighlightStyle {
                            underline: Some(underline),
                            ..Default::default()
                        },
                    )
                }),
        );
        let runs = with_overlays(runs, &overlays);
        Drawing {
            text,
            mono,
            links,
            runs,
        }
    }

    /// The sentence on one line, shaped in `face` as it is drawn, for sizing a column to its text. At most `limit`
    /// bytes of the text are shaped, cut between two characters, so one huge value costs no more than a long one.
    ///
    /// A part added with [`HostSentence::mono`] is shaped in `face` too. A table is monospace throughout.
    pub(crate) fn shaped(
        &self,
        face: &gpui::TextStyle,
        size: Pixels,
        limit: usize,
        window: &Window,
    ) -> gpui::ShapedLine {
        let Drawing { text, runs, .. } = self.drawing();
        let end = if text.len() <= limit {
            text.len()
        } else {
            text.grapheme_indices(true)
                .map(|(at, _)| at)
                .take_while(|&at| at <= limit)
                .last()
                .unwrap_or(0)
        };
        let mut shaped = Vec::new();
        let mut at = 0;
        for (range, style) in runs {
            let (start, stop) = (range.start.min(end), range.end.min(end));
            if at < start {
                shaped.push(face.to_run(start - at));
            }
            if start < stop {
                shaped.push(face.clone().highlight(style).to_run(stop - start));
            }
            at = stop;
        }
        if at < end {
            shaped.push(face.to_run(end - at));
        }
        let text = SharedString::from(text[..end].to_owned());
        window.text_system().shape_line(text, size, &shaped, None)
    }
}

/// Where a drawn [`HostSentence`] reports its text's layout for links and selection. The owner
/// hands it to the sentence with [`HostSentence::probe`] and queries it from pointer handlers.
///
/// The probe holds the layout of the latest render, and answers only once that layout has been painted: GPUI's text
/// layout panics when asked for a position before it was measured and placed, and a render the frame did not go on to
/// paint (an element dropped before layout) must answer "no link" rather than bring the app down. Clones share one
/// slot; equality is that sharing, which is all a sentence's equality can say of a probe.
#[derive(Clone, Default)]
pub(crate) struct TextProbe(Rc<RefCell<Option<Probed>>>);

/// One render's layout and its links' byte ranges in the drawn string ([`HostSentence::drawn_with_links`]).
struct Probed {
    layout: TextLayout,
    links: Vec<Range<usize>>,
    /// The pane's cut mark and any balancing isolate added with it are outside this prefix.
    selectable: usize,
    /// Only a hit or a visible highlight needs to resolve grapheme positions.
    selection: OnceCell<SelectionGeometry>,
    /// How that render was painted, once it was.
    painted: Rc<Cell<Option<Painted>>>,
}

/// What a painted text's layout doesn't know about itself.
#[derive(Clone, Copy)]
struct Painted {
    /// The part of the window the text could draw in. What surrounds it can cut it off, as a scrolled region does.
    clip: Bounds<Pixels>,
    align: TextAlign,
}

/// One line as drawn, wrapped ones separately.
struct DrawnLine {
    /// Where it was painted, only as wide as its text.
    bounds: Bounds<Pixels>,
    /// Its glyphs from left to right, each with its byte in the drawn string and its part of the window's width.
    glyphs: Vec<(usize, Range<Pixels>)>,
}

impl Probed {
    /// The drawn lines from top to bottom, if this render was painted.
    fn lines(&self) -> Option<Vec<DrawnLine>> {
        let align = self.painted.get()?.align;
        let bounds = self.layout.bounds();
        let height = self.layout.line_height();
        let mut lines = Vec::new();
        let mut top = bounds.top();
        let mut first = 0;
        for line in self.layout.line_layouts() {
            let whole = &line.unwrapped_layout;
            let mut glyphs = whole
                .runs
                .iter()
                .flat_map(|run| &run.glyphs)
                .map(|glyph| (first + glyph.index, glyph.position.x))
                .peekable();
            let wrap = |at: &WrapBoundary| whole.runs[at.run_ix].glyphs[at.glyph_ix].position.x;
            let ends = line.wrap_boundaries.iter().map(wrap);
            let mut start = px(0.);
            for end in ends.chain([whole.width]) {
                let width = end - start;
                let spare = bounds.size.width - width;
                let left = bounds.left()
                    + match align {
                        TextAlign::Left => px(0.),
                        TextAlign::Center => spare / 2.,
                        TextAlign::Right => spare,
                    };
                let mut drawn = Vec::new();
                while let Some((byte, x)) = glyphs.next_if(|(_, x)| *x < end) {
                    let next = glyphs.peek().map_or(end, |(_, next)| (*next).min(end));
                    drawn.push((byte, left + x - start..left + next - start));
                }
                lines.push(DrawnLine {
                    bounds: Bounds::new(point(left, top), size(width, height)),
                    glyphs: drawn,
                });
                top += height;
                start = end;
            }
            first += whole.len + 1;
        }
        Some(lines)
    }

    /// Where link `index` was painted, a box per line it is on. Clipping is left out of account.
    ///
    /// The boxes come from the glyphs, because the layout can't say where the end of a link is that runs into
    /// right-to-left text: it has one position for all of that text.
    fn link_boxes(&self, index: usize) -> Option<Vec<Bounds<Pixels>>> {
        let link = self.links.get(index)?;
        let boxes = self.lines()?.into_iter().filter_map(|line| {
            let glyphs = line.glyphs.iter().filter(|(byte, _)| link.contains(byte));
            let (left, right) = glyphs.fold(None, |found, (_, glyph)| {
                let (left, right) = found.unwrap_or((glyph.start, glyph.end));
                Some((left.min(glyph.start), right.max(glyph.end)))
            })?;
            Some(Bounds::from_corners(
                point(left, line.bounds.top()),
                point(right, line.bounds.bottom()),
            ))
        });
        Some(boxes.collect())
    }
}

/// The only characters added for layout. A host's own instance of any of them
/// reached this point as a visible escape.
fn drawing_mark(ch: char) -> bool {
    is_isolate(ch) || matches!(ch, ZERO_WIDTH_SPACE | WORD_JOINER)
}

/// The indivisible pieces of an escaped spelling, in reading order. A visible escape
/// represents one character. Keep a combining mark on its closing bracket with it too.
pub(crate) fn selection_units(text: &str) -> Vec<Range<usize>> {
    let mut units: Vec<Range<usize>> = Vec::new();
    let mut escape_end = 0;
    for (start, grapheme) in text.grapheme_indices(true) {
        let end = start + grapheme.len();
        if start < escape_end
            && let Some(unit) = units.last_mut()
        {
            unit.end = end;
            continue;
        }
        // The shared notation uses four to six hex digits. Bound the search even for
        // app words, where a literal "<U+" needn't introduce an escape.
        if let Some(rest) = text[start..].strip_prefix("<U+") {
            let digits = rest
                .bytes()
                .take(6)
                .take_while(u8::is_ascii_hexdigit)
                .count();
            if digits >= 4 && rest[digits..].starts_with('>') {
                escape_end = start + 4 + digits;
            }
        }
        units.push(start..end);
    }
    units
}

/// Selection coordinates last only for the painted frame. A drag and the next frame's
/// highlight carry just the byte boundaries in the shown spelling.
struct SelectionGeometry {
    lines: Vec<SelectionLine>,
    shown: String,
    units: Vec<Range<usize>>,
}

/// One visual line, after wrapping and alignment. Positions are in window coordinates.
struct SelectionLine {
    bounds: Bounds<Pixels>,
    /// Visual order. Reading order can reverse within this line.
    pieces: Vec<SelectionPiece>,
}

/// A grapheme or visible escape on one line. An escape can straddle a wrap.
struct SelectionPiece {
    bytes: Range<usize>,
    x: Range<Pixels>,
    rtl: bool,
}

impl SelectionLine {
    /// A single logical range can cover disjoint parts of the same line where direction
    /// changes. Join only neighbours on screen, so a tint with alpha is applied once.
    fn highlight(&self, range: &Range<usize>) -> Vec<Bounds<Pixels>> {
        let mut boxes: Vec<Bounds<Pixels>> = Vec::new();
        for piece in &self.pieces {
            if !range.contains(&piece.bytes.start) {
                continue;
            }
            if let Some(last) = boxes.last_mut()
                && last.right() >= piece.x.start
            {
                last.size.width = piece.x.end - last.left();
            } else {
                boxes.push(Bounds::from_corners(
                    point(piece.x.start, self.bounds.top()),
                    point(piece.x.end, self.bounds.bottom()),
                ));
            }
        }
        boxes
    }
}

impl Probed {
    /// Resolve direction and character boundaries once, and only for text that was painted.
    fn selection_geometry(&self) -> Option<&SelectionGeometry> {
        self.painted.get()?;
        Some(self.selection.get_or_init(|| {
            let drawn = self.layout.text();
            let lines = self.lines().unwrap_or_default();
            SelectionGeometry::new(&drawn, self.selectable, lines)
        }))
    }
}

impl SelectionGeometry {
    /// Map each glyph's byte in the drawing to its unit in the shown text. The shaper
    /// provides actual positions but omits direction, which decides which side of a
    /// glyph means "before". Neighbouring indices can't tell us for a lone RTL letter.
    fn new(drawn: &str, selectable: usize, lines: Vec<DrawnLine>) -> Self {
        let mut shown = String::new();
        let mut offsets = vec![usize::MAX; selectable];
        for (byte, ch) in drawn
            .char_indices()
            .take_while(|(byte, _)| *byte < selectable)
        {
            if !drawing_mark(ch) {
                offsets[byte] = shown.len();
                shown.push(ch);
            }
        }
        let units = selection_units(&shown);
        let mut index = 0;
        for offset in &mut offsets {
            if *offset == usize::MAX {
                continue;
            }
            while index < units.len() && units[index].end <= *offset {
                index += 1;
            }
            *offset = index;
        }
        let bidi = unicode_bidi::BidiInfo::new(drawn, None);
        // A ligature has one glyph position for several graphemes. Divide its actual
        // advance among them. A hard break never belongs to the preceding glyph.
        let mut starts = vec![false; units.len()];
        for (byte, _) in lines.iter().flat_map(|line| &line.glyphs) {
            if let Some(start) = offsets.get(*byte).and_then(|&i| starts.get_mut(i)) {
                *start = true;
            }
        }
        let mut result = Vec::with_capacity(lines.len());
        for line in lines {
            let mut pieces: Vec<SelectionPiece> = Vec::new();
            for (byte, x) in line.glyphs {
                let Some(&i) = offsets.get(byte) else {
                    continue;
                };
                if i >= units.len() || x.is_empty() {
                    continue;
                }
                let rtl = bidi.levels[byte].is_rtl();
                let mut end = i + 1;
                while end < units.len() && !starts[end] && &shown[units[end].clone()] != "\n" {
                    end += 1;
                }
                let advance = (x.end - x.start) / (end - i) as f32;
                for n in 0..end - i {
                    let bytes = &units[if rtl { end - 1 - n } else { i + n }];
                    let right = x.start + advance * (n + 1) as f32;
                    if let Some(last) = pieces.last_mut()
                        && &last.bytes == bytes
                    {
                        last.x.end = right;
                    } else {
                        pieces.push(SelectionPiece {
                            bytes: bytes.clone(),
                            x: x.start + advance * n as f32..right,
                            rtl,
                        });
                    }
                }
            }
            result.push(SelectionLine {
                bounds: line.bounds,
                pieces,
            });
        }
        Self {
            lines: result,
            shown,
            units,
        }
    }
}

impl TextProbe {
    /// Locate a table column without building glyph maps for its neighbours.
    /// Text boxes are in reading order even in a horizontally panned table.
    pub(crate) fn text_bounds(&self) -> Option<Bounds<Pixels>> {
        let slot = self.0.borrow();
        let probe = slot.as_ref()?;
        probe.painted.get()?;
        Some(probe.layout.bounds())
    }

    /// Multi-click expansion needs the same spelling and atomic units as
    /// pointer hits. Borrow them so extending a drag never flattens text again.
    pub(crate) fn with_units<T>(&self, f: impl FnOnce(&str, &[Range<usize>]) -> T) -> Option<T> {
        let slot = self.0.borrow();
        let geometry = slot.as_ref()?.selection_geometry()?;
        Some(f(&geometry.shown, &geometry.units))
    }

    /// Padding belongs to the nearest visual line for dragging, but a
    /// double click only hits a character inside its painted bounds.
    pub(crate) fn selection_hit(
        &self,
        position: Point<Pixels>,
    ) -> Option<(usize, Option<Range<usize>>)> {
        let probe = self.0.borrow();
        let probe = probe.as_ref()?;
        let painted = probe.painted.get()?;
        let geometry = probe.selection_geometry()?;
        let lines = &geometry.lines;
        let line = lines
            .get(lines.partition_point(|line| line.bounds.bottom() <= position.y))
            .or_else(|| lines.last())?;
        let pieces = &line.pieces;
        // During a drag the pointer may leave a panned table. Keep the endpoint
        // at the visible edge even if there are more letters beyond the clip.
        let x = position
            .x
            .max(painted.clip.left())
            .min(painted.clip.right());
        let index = pieces.partition_point(|piece| piece.x.end <= x);
        let Some(piece) = pieces.get(index).or_else(|| pieces.last()) else {
            return Some((0, None));
        };
        let right = x - piece.x.start >= piece.x.end - x;
        let boundary = if right != piece.rtl {
            piece.bytes.end
        } else {
            piece.bytes.start
        };
        let hit = (line.bounds.contains(&position)
            && piece.x.contains(&position.x)
            && painted.clip.contains(&position))
        .then(|| piece.bytes.clone());
        Some((boundary, hit))
    }

    /// Point just inside the character starting at a shown byte, or at the trailing
    /// edge of the last character. Prefer the new line at a wrap.
    #[cfg(test)]
    pub(crate) fn selection_point(&self, byte: usize) -> Option<Point<Pixels>> {
        let probe = self.0.borrow();
        let geometry = probe.as_ref()?.selection_geometry()?;
        let mut fallback = None;
        for line in &geometry.lines {
            for piece in &line.pieces {
                let inside = |end: bool| {
                    let fraction = if piece.rtl != end { 0.8 } else { 0.2 };
                    point(
                        piece.x.start + (piece.x.end - piece.x.start) * fraction,
                        line.bounds.center().y,
                    )
                };
                if piece.bytes.start == byte {
                    return Some(inside(false));
                }
                if piece.bytes.end == byte {
                    fallback = Some(inside(true));
                }
            }
        }
        fallback
    }

    /// The link (in [`HostSentence::link`] order) whose drawn glyphs lie under `position`, in window coordinates;
    /// `None` between links, past the end of a line, or before the sentence has been painted. A glyph counts by its
    /// whole advance, so the pointer may rest anywhere on a link's characters.
    pub(crate) fn link_at(&self, position: Point<Pixels>) -> Option<usize> {
        let probed = self.0.borrow();
        let probed = probed.as_ref()?;
        // Most cells have none, and finding a centered line below isn't cheap enough to do for each of them.
        if probed.links.is_empty() {
            return None;
        }
        // The layout answers as if every line began at the left edge, also when it was painted centered or at the
        // right.
        let shift = if probed.painted.get()?.align == TextAlign::Left {
            px(0.)
        } else {
            let line = probed
                .lines()?
                .into_iter()
                .find(|line| (line.bounds.top()..line.bounds.bottom()).contains(&position.y))?;
            line.bounds.left() - probed.layout.bounds().left()
        };
        let index = probed
            .layout
            .index_for_position(position - point(shift, px(0.)))
            .ok()?;
        probed
            .links
            .iter()
            .position(|range| range.start <= index && index < range.end)
    }

    /// One box per painted line, in window coordinates. A press can outlive a redraw that moved or rewrapped a
    /// link without changing which link lies under the pointer. Keep these boxes with the press to tell.
    pub(crate) fn link_boxes(&self, index: usize) -> Option<Vec<Bounds<Pixels>>> {
        self.0.borrow().as_ref()?.link_boxes(index)
    }

    /// A wrapped prose link can still take a press on its last visible line. A menu
    /// anchored to it should survive until that line scrolls out of sight too.
    pub(crate) fn shows_any_link_part(&self, index: usize) -> bool {
        self.0.borrow().as_ref().is_some_and(|probe| {
            probe.painted.get().is_some_and(|paint| {
                probe
                    .link_boxes(index)
                    .is_some_and(|boxes| boxes.iter().any(|part| paint.clip.intersects(part)))
            })
        })
    }

    /// Whether all of link `index` can be seen: painted, and cut off nowhere by what surrounds it. Something drawn on
    /// top of it is the caller's to notice.
    pub(crate) fn shows_whole_link(&self, index: usize) -> bool {
        // Positions are sums of advances, so an edge can miss the clip's by the last bits.
        const SLACK: Pixels = px(0.5);
        let probed = self.0.borrow();
        let Some((probed, painted)) = probed
            .as_ref()
            .and_then(|probed| Some((probed, probed.painted.get()?)))
        else {
            return false;
        };
        let clip = painted.clip.dilate(SLACK);
        probed.link_boxes(index).is_some_and(|boxes| {
            !boxes.is_empty()
                && boxes
                    .iter()
                    .all(|part| clip.contains(&part.origin) && clip.contains(&part.bottom_right()))
        })
    }

    /// A point on link `index`'s first glyph, a little inside it and halfway down its line, for tests to point at.
    #[cfg(test)]
    pub(crate) fn link_point(&self, index: usize) -> Option<Point<Pixels>> {
        let probed = self.0.borrow();
        let first = *probed.as_ref()?.link_boxes(index)?.first()?;
        Some(first.origin + point(px(2.), first.size.height / 2.))
    }

    /// Take this render's layout and link ranges, unpainted until `painted` is set.
    fn fill(
        &self,
        layout: TextLayout,
        links: Vec<Range<usize>>,
        selectable: usize,
        painted: Rc<Cell<Option<Painted>>>,
    ) {
        *self.0.borrow_mut() = Some(Probed {
            layout,
            links,
            selectable,
            selection: OnceCell::new(),
            painted,
        });
    }
}

/// A probe is a shared slot, not a value: two sentences are equal on their probes only when they report to the same
/// slot. Its contents change at every paint, so comparing them would make a sentence unequal to itself across frames.
impl PartialEq for TextProbe {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for TextProbe {}

impl fmt::Debug for TextProbe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TextProbe")
    }
}

/// A sentence ready to lay out: its drawn text, the parts of it in the monospace face, its links, and its styles.
struct Drawing {
    text: SharedString,
    mono: Vec<Range<usize>>,
    links: Vec<Range<usize>>,
    runs: Vec<(Range<usize>, HighlightStyle)>,
}

/// Lets a line break where the text alone doesn't. It draws as nothing.
const ZERO_WIDTH_SPACE: char = '\u{200b}';

/// Keeps a line from breaking where the text alone would let it. It draws as nothing.
const WORD_JOINER: char = '\u{2060}';

/// The length of either mark in UTF-8.
const MARK_BYTES: usize = 3;

/// Where a column's text needs help to break well when `cells` characters fit on a line, as the byte before which each
/// mark goes, in order.
///
/// Lines already break at spaces, after a hyphen or slash that a letter follows, and as a last resort between any two
/// characters. A column is often narrower than an identifier, so breaking `measure_columns.rs`, `gui::table` or
/// `checkout-20261221` there would mostly be that last resort. The other way round, the break at a hyphen would split
/// `run-abc, run-def` inside an item while the space before it was free.
///
/// Characters are counted as one cell each. Text that isn't, like Chinese, breaks between any two characters anyway.
///
/// Like the isolates, the marks exist in the drawn string only. A copy, a name and a link's address never hold one, and
/// a host value can't bring its own, since it would be drawn as an escape.
fn column_breaks(text: &str, cells: usize) -> Vec<(usize, char)> {
    // The isolates around a host value touch its first and last word.
    let shown = |c: &char| !is_isolate(*c);
    let list = text.contains(", ") && !text.split(", ").any(|item| item.contains(' '));
    let mut marks = Vec::new();
    let mut at = 0;
    for word in text.split(' ') {
        let fits = word.chars().filter(shown).nth(cells).is_none();
        // Going by grapheme leaves a separator with an accent of its own alone.
        let mut rest = word.grapheme_indices(true).peekable();
        let mut named = false;
        while let Some((index, separator)) = rest.next() {
            named |= separator.contains(char::is_alphanumeric);
            let mark = match (fits, separator) {
                (true, "-" | "/") if list => WORD_JOINER,
                // The last of several separators in a row, and none at either end of the word.
                (false, "_" | "." | ":" | "=" | "&" | "," | "-" | "/")
                    if named
                        && rest
                            .peek()
                            .is_some_and(|(_, next)| next.starts_with(char::is_alphanumeric)) =>
                {
                    ZERO_WIDTH_SPACE
                }
                _ => continue,
            };
            marks.push((at + index + separator.len(), mark));
        }
        at += word.len() + 1;
    }
    marks
}

/// `text` with the `marks` of [`column_breaks`] in it.
///
/// Built in one pass. A huge value can need a mark every other character, and inserting each on its own would move the
/// rest of the text every time.
fn with_marks(text: &str, marks: &[(usize, char)]) -> String {
    let mut marked = String::with_capacity(text.len() + marks.len() * MARK_BYTES);
    let mut from = 0;
    for &(at, mark) in marks {
        marked.push_str(&text[from..at]);
        marked.push(mark);
        from = at;
    }
    marked.push_str(&text[from..]);
    marked
}

/// A stretch of a column's text that stays on one line, unless it is longer than a line. The blanks after a word belong
/// to it, since the wrapping counts them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ColumnSegment {
    /// Its bytes in the drawn text of a sentence that isn't in a column yet, as [`HostSentence::shaped`] returns it.
    pub(crate) range: Range<usize>,
    /// How many characters may fit on a line for a line to break before this stretch. In a column with more or less
    /// room it goes on the line of the stretch before it.
    pub(crate) breaks: Range<usize>,
}

/// Where the lines of `text` can break, for every width of a column at once. With each segment's drawn width this says
/// how many lines [`HostSentence::in_column`] would wrap the text to, without laying it out at each width.
///
/// What a line can break after depends on the width in one way only: a word gets breaks of its own as soon as it is
/// longer than a line ([`column_breaks`]). So the text is segmented twice, as if every word fitted and as if none did.
/// Both go through `column_breaks` and through the segmenter that GPUI's wrapping uses, so this can't drift from what
/// is drawn while the two crates agree on the segmenter's version.
pub(crate) fn column_segments(text: &str) -> Vec<ColumnSegment> {
    let breaks = |marks: &[(usize, char)]| -> Vec<usize> {
        let marked = with_marks(text, marks);
        let mut passed = 0;
        icu_segmenter::LineSegmenter::new_for_non_complex_scripts(Default::default())
            .segment_str(&marked)
            .map(|at| {
                // A line never breaks before a mark, only after it, so each break is a place in `text` too.
                while marks
                    .get(passed)
                    .is_some_and(|&(mark, _)| mark + passed * MARK_BYTES < at)
                {
                    passed += 1;
                }
                at - passed * MARK_BYTES
            })
            .filter(|&at| 0 < at && at < text.len())
            .collect()
    };
    let whole = breaks(&column_breaks(text, usize::MAX));
    let split = breaks(&column_breaks(text, 0));
    let mut all = [whole.as_slice(), split.as_slice()].concat();
    all.sort_unstable();
    all.dedup();
    // The word that `at` is in and how many characters it has on screen, as `column_breaks` counts them.
    let mut words = text.split(' ').scan(0, |start, word| {
        *start += word.len() + 1;
        let shown = word.chars().filter(|c| !is_isolate(*c)).count();
        Some((*start, shown))
    });
    let mut word = words.next().unwrap_or_default();
    let mut segments = Vec::with_capacity(all.len() + 1);
    let mut next = (0, 0..usize::MAX);
    for at in all {
        while word.0 <= at {
            let Some(following) = words.next() else {
                break;
            };
            word = following;
        }
        let fits = whole.binary_search(&at).is_ok();
        let too_long = split.binary_search(&at).is_ok();
        let breaks = match (fits, too_long) {
            (true, false) => word.1..usize::MAX,
            (false, true) => 0..word.1,
            _ => 0..usize::MAX,
        };
        let (start, before) = std::mem::replace(&mut next, (at, breaks));
        segments.push(ColumnSegment {
            range: start..at,
            breaks: before,
        });
    }
    segments.push(ColumnSegment {
        range: next.0..text.len(),
        breaks: next.1,
    });
    segments
}

/// Styled byte ranges in a host value's presentation, shifted into drawn text by [`HostSentence::drawn_with_links`].
type EmphasizedRanges = Vec<(Range<usize>, Emphasis)>;

/// LEFT-TO-RIGHT ISOLATE, which opens a host part, with the spaces before it, in a sentence's drawn string
/// ([`HostSentence::drawn_with_links`]). It and [`PDI`] are default-ignorable, so the shaper draws them as nothing.
const LRI: char = '\u{2066}';
/// FIRST STRONG ISOLATE, which opens a host part in place of [`LRI`] where the value keeps its own direction
/// ([`HostSentence::by_first_letter`]).
const FSI: char = '\u{2068}';
/// What can open a host part's isolate.
const OPENERS: [char; 2] = [LRI, FSI];
/// POP DIRECTIONAL ISOLATE, which closes the isolate [`LRI`] or [`FSI`] opened. A host value cannot hold one of its own,
/// since the shared table escapes it.
const PDI: char = '\u{2069}';

/// Whether `ch` opens or closes a host part's isolate in a drawn string. No other character there can be one of these.
fn is_isolate(ch: char) -> bool {
    ch == PDI || OPENERS.contains(&ch)
}

/// Highlight ranges refer to the source's UTF-8 bytes. A lowercased character can occupy a different number of
/// bytes or expand into two characters, so substring offsets in the folded text cannot be passed to StyledText.
pub(crate) fn match_ranges(text: &str, words: &[String]) -> Vec<Range<usize>> {
    ranges_in_lowercase(
        text,
        &text
            .chars()
            .flat_map(char::to_lowercase)
            .collect::<String>(),
        words,
    )
}

/// The lowercase spelling can come from a whole name or individual characters. Context changes lowercase sigma's
/// letter, but both spellings are two bytes, so each lowercase byte maps to the same source character either way.
fn ranges_in_lowercase(text: &str, folded: &str, words: &[String]) -> Vec<Range<usize>> {
    let mut original = Vec::new();
    for (start, ch) in text.char_indices() {
        for lower in ch.to_lowercase() {
            original.extend(std::iter::repeat_n(
                start..start + ch.len_utf8(),
                lower.len_utf8(),
            ));
        }
    }
    let mut hits = Vec::new();
    for word in words {
        // Adjacent matches can share bytes, as two matches of "ana" do in "banana".
        hits.extend(
            folded
                .char_indices()
                .filter(|&(start, _)| folded[start..].starts_with(word))
                .map(|(start, _)| original[start].start..original[start + word.len() - 1].end),
        );
    }
    hits.sort_unstable_by_key(|range| range.start);
    let mut merged: Vec<Range<usize>> = Vec::new();
    for hit in hits {
        if let Some(last) = merged.last_mut().filter(|last| hit.start <= last.end) {
            last.end = last.end.max(hit.end);
        } else {
            merged.push(hit);
        }
    }
    merged
}

/// Split runs at both the match and font boundaries so underlining part of a path keeps the entire path monospace.
fn sentence_runs(
    text: &str,
    mono: &[Range<usize>],
    query: Option<&(String, bool)>,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let Some((query, unicode)) = query else {
        return mono
            .iter()
            .cloned()
            .map(|range| (range, HighlightStyle::default()))
            .collect();
    };
    let hits = if *unicode {
        ranges_in_lowercase(text, &text.to_lowercase(), std::slice::from_ref(query))
    } else {
        let folded = text.to_ascii_lowercase();
        folded
            .char_indices()
            .filter(|(start, _)| folded[*start..].starts_with(query.as_str()))
            .map(|(start, _)| start..start + query.len())
            .collect()
    };
    let mut edges: Vec<_> = hits
        .iter()
        .chain(mono)
        .flat_map(|range| [range.start, range.end])
        .collect();
    edges.sort_unstable();
    edges.dedup();
    // Both match paths return ranges in start order. Keep the furthest end seen so overlapping hits stay underlined
    // across the font boundaries without rescanning every hit for each edge.
    let mut hits = hits.into_iter().peekable();
    let mut underlined_through = 0;
    edges
        .windows(2)
        .map(|edge| {
            let start = edge[0];
            while let Some(hit) = hits.next_if(|hit| hit.start <= start) {
                underlined_through = underlined_through.max(hit.end);
            }
            let underline = (start < underlined_through).then_some(UnderlineStyle {
                thickness: px(1.),
                ..Default::default()
            });
            (
                start..edge[1],
                HighlightStyle {
                    underline,
                    ..Default::default()
                },
            )
        })
        .collect()
}

/// Lay the emphasized spans ([`Emphasis::highlight`]) and an underlined link over the monospace ranges and search
/// matches ([`sentence_runs`]). The link can cross any number of spans. Splitting at every edge lets each piece keep
/// all the styles that apply to it, in order.
fn with_overlays(
    runs: Vec<(Range<usize>, HighlightStyle)>,
    overlays: &[(Range<usize>, HighlightStyle)],
) -> Vec<(Range<usize>, HighlightStyle)> {
    if overlays.is_empty() {
        return runs;
    }
    let mut edges: Vec<usize> = runs
        .iter()
        .map(|(range, _)| range)
        .chain(overlays.iter().map(|(range, _)| range))
        .flat_map(|range| [range.start, range.end])
        .collect();
    edges.sort_unstable();
    edges.dedup();
    let within = |piece: &Range<usize>, range: &Range<usize>| {
        range.start <= piece.start && piece.end <= range.end
    };
    edges
        .windows(2)
        .filter_map(|edge| {
            let piece = edge[0]..edge[1];
            let base = runs
                .iter()
                .find(|(range, _)| within(&piece, range))
                .map(|(_, style)| *style);
            let style = overlays
                .iter()
                .filter(|(range, _)| within(&piece, range))
                .fold(base, |style, (_, overlay)| {
                    Some(style.map_or(*overlay, |style| style.highlight(*overlay)))
                })?;
            Some((piece, style))
        })
        .collect()
}

impl HostSentence {
    /// Paint behind the text using its own layout. GPUI's range backgrounds advance through styles
    /// in byte order. In a Hebrew word the last letter is painted first, so the painter would skip
    /// a selection on the first letter. A wrapped background also resumes at the box's left edge
    /// even when the next line is aligned right.
    fn selection_layer(
        &self,
        text: &StyledText,
        links: Vec<Range<usize>>,
        selectable: usize,
    ) -> Option<gpui::AnyElement> {
        let state = self.links.as_ref()?;
        let selection = state.selection.clone();
        let probe = state
            .probe
            .clone()
            .or_else(|| selection.as_ref().map(|_| TextProbe::default()))?;
        let painted = Rc::new(Cell::new(None));
        probe.fill(text.layout().clone(), links, selectable, painted.clone());
        // Prepaint has placed every child by the time the first child paints, so the canvas
        // can read the layout even though it paints before the glyphs.
        Some(
            canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    painted.set(Some(Painted {
                        clip: window.content_mask().bounds,
                        align: window.text_style().text_align,
                    }));
                    if let Some((range, color)) = &selection
                        && let Some(probed) = probe.0.borrow().as_ref()
                        && let Some(geometry) = probed.selection_geometry()
                    {
                        for line in &geometry.lines {
                            for bounds in line.highlight(range) {
                                window.paint_quad(gpui::fill(bounds, *color));
                            }
                        }
                    }
                },
            )
            .absolute()
            .size_0()
            .into_any_element(),
        )
    }
}

impl RenderOnce for HostSentence {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let name = (!self.named_by_parent).then(|| self.accessible_name());
        let Drawing {
            text,
            mono,
            links,
            runs,
        } = self.drawing();
        let selectable = text.len();
        let text = StyledText::new(text)
            .with_highlights(runs)
            .with_font_family_overrides(
                mono.into_iter()
                    .map(|range| (range, SharedString::from(assets::TERMINAL_FONT))),
            );
        let background = self.selection_layer(&text, links, selectable);
        // GPUI puts an element in the accessibility tree (and the bridge's record) only when it declares a role; a
        // div's label alone is dropped. `Label` is the role GPUI gives its own id-bearing text.
        //
        // The name is also what is read aloud. AccessKit's macOS adapter reads a label's value, and its Linux adapter
        // derives a label's spoken name from that value, so the vendored GPUI core copies the name there
        // (`vendor/README.md`, "GPUI", the label-value layer). That covers static text too, such as the tunnel warning.
        // Being readable does not make it announced: only a live setting does that, and it goes on this label.
        let live = self.live;
        div()
            .id(self.id)
            .when_some(name, |label, name| {
                let label = label.role(Role::Label).aria_label(name);
                match live {
                    Some(live) => announced(label, live),
                    None => label,
                }
            })
            // `min_w_0` lets the sentence shrink to a flex row it sits in and wrap there. Without it a flex item's
            // minimum width is its whole unwrapped line (GPUI measures text with no wrap width for that query), so a
            // long session title in a dialog summary ran past the dialog's edge and was cut off there, hiding the part
            // that tells two look-alike titles apart.
            .min_w_0()
            .children(background)
            .child(text)
    }
}

/// One line of wording a component shows: the app's own words, or a [`HostSentence`] that names a host value.
///
/// Components whose text is usually the app's own but sometimes names something a host wrote (a dialog's title and
/// summary, a prompt's lines: "Delete «api-refactor» on «build-box»?") take a `Line`, so a caller never has to turn a
/// host value into a string to fit a string parameter. Without it, the only way in would be formatting
/// [`HostText::raw`] into a label, which is exactly the unescaped, unisolated path R-7KPFS and R-BHA03
/// rule out. Plain strings convert through `From`, so app wording reads as it always did (`.summary("On this
/// machine")`).
///
/// An app line draws exactly as a string child would. A sentence draws through [`HostSentence`]'s own element: one
/// labelled node, under the id the caller gave it, named with its host parts escaped. A dialog titled with a sentence
/// ("Set up host · «build-box»") takes the sentence's accessible name as its own, so the host value reaches the
/// accessible name escaped too. Button labels stay plain strings, for the app's own words only. That is a convention,
/// not something the type enforces, since a label still takes any string; and a title still takes a `String` too, so
/// formatting [`HostText::raw`] into one would reach the screen and the accessible name unescaped: name a host value in
/// a title only through a sentence.
///
/// Short hover help is a `Line` too: a control's help that names a host value ("Claude Code on «build-box»") is built
/// with [`HoverHelp::sentence`](crate::components::HoverHelp::sentence), and the layer manager draws the tooltip from
/// the `Line` itself, so the host value is laid out by this module's element there as anywhere else. Help in
/// paragraphs is a list of sentences instead ([`HoverHelp::paragraphs`](crate::components::HoverHelp::paragraphs)).
#[derive(Clone, Debug, PartialEq, Eq, IntoElement)]
pub enum Line {
    /// The app's own words.
    App(SharedString),
    /// A sentence mixing the app's words with host values.
    Sentence(HostSentence),
}

impl Line {
    /// The line as one string, as assistive technology reads it: the app's words as they are, or a sentence's
    /// [`HostSentence::accessible_name`], with every host value escaped. For accessible names and descriptions (a
    /// control's description is its hover help's text) and for tests; never for display, where a sentence must be drawn
    /// as its own element so each host value keeps its direction to itself.
    pub fn accessible_text(&self) -> SharedString {
        match self {
            Line::App(words) => words.clone(),
            Line::Sentence(sentence) => sentence.accessible_name(),
        }
    }

    /// This line and then `rest`, as one line. It stays the app's own words when both are, and is a sentence once
    /// either holds a host value, so nothing has to flatten a host value into a string to put words beside it.
    pub(crate) fn followed_by(self, rest: &Line) -> Line {
        match (self, rest) {
            (Line::App(words), Line::App(rest)) => Line::App(format!("{words}{rest}").into()),
            (Line::App(words), Line::Sentence(rest)) => {
                Line::Sentence(rest.clone().prepend_text(words))
            }
            (Line::Sentence(sentence), rest) => Line::Sentence(sentence.line(rest)),
        }
    }

    /// The line as a sentence, so that a screen reader can read it (R-R6TZG): the app's words become one under `id`,
    /// and a sentence keeps its own id. Drawn as a line, the app's words are plain text, which has no accessible node.
    pub(crate) fn sentence(self, id: impl Into<ElementId>) -> HostSentence {
        match self {
            Line::App(words) => HostSentence::new(id).text(words),
            Line::Sentence(sentence) => sentence,
        }
    }

    /// The line to draw inside a control that already announces it, under `id` ([`HostSentence::label_element`]).
    pub(crate) fn label_element(self, id: impl Into<ElementId>) -> gpui::AnyElement {
        match self {
            Line::App(words) => words.into_any_element(),
            Line::Sentence(sentence) => sentence.with_id(id).label_element().into_any_element(),
        }
    }
}

impl From<&'static str> for Line {
    fn from(words: &'static str) -> Self {
        Line::App(words.into())
    }
}

impl From<String> for Line {
    fn from(words: String) -> Self {
        Line::App(words.into())
    }
}

impl From<SharedString> for Line {
    fn from(words: SharedString) -> Self {
        Line::App(words)
    }
}

impl From<HostSentence> for Line {
    fn from(sentence: HostSentence) -> Self {
        Line::Sentence(sentence)
    }
}

impl RenderOnce for Line {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        match self {
            Line::App(words) => words.into_any_element(),
            Line::Sentence(sentence) => sentence.into_any_element(),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Why: a link is text a click acts on, so it must be text the user can read as drawn. A stretch that holds or
    /// touches an escape would act on a hidden character's neighbours as if they ran on, and an identity's spelling is
    /// not the host's bytes at all (R-07RYQ).
    ///
    /// Spec: from a host value, every stretch `find` returns that is clear of escapes comes back with its text; one
    /// containing an escape, one ending right before one and one starting right after one do not; a literal `<U+` the
    /// host typed counts as an escape at its `<`; plain `<` and `>` (an autolink's brackets) do not; and an identity
    /// whose spelling differs from the shared escaping (one with a space) offers nothing.
    #[test]
    fn plain_stretches_are_unescaped_host_text_clear_of_every_escape() {
        let find_words = |text: &str| {
            let mut words = Vec::new();
            let mut start = None;
            for (index, ch) in text.char_indices().chain([(text.len(), ' ')]) {
                match (
                    ch.is_alphanumeric() || ch == '.' || ch == ':' || ch == '/',
                    start,
                ) {
                    (true, None) => start = Some(index),
                    (false, Some(from)) => {
                        words.push(from..index);
                        start = None;
                    }
                    _ => {}
                }
            }
            words
        };
        let texts = |value: &HostText| {
            value
                .plain_stretches(find_words)
                .into_iter()
                .map(|(range, text)| {
                    assert_eq!(&value.presentation()[range], text);
                    text
                })
                .collect::<Vec<_>>()
        };
        let value = HostText::from_host("a.md b\u{202e}c d\u{202e} \u{202e}e f.rs");
        assert_eq!(
            value.presentation(),
            "a.md b<U+202E>c d<U+202E> <U+202E>e f.rs"
        );
        assert_eq!(texts(&value), ["a.md", "f.rs"]);
        assert_eq!(
            texts(&HostText::from_host("x <U+ y")),
            ["x", "y"],
            "a typed `<U+` has its `<` escaped, so the `U` after it touches an escape"
        );
        assert_eq!(
            texts(&HostText::from_host("<https://example.com/>")),
            ["https://example.com/"],
            "an autolink's brackets are the host's own"
        );
        assert!(texts(&HostText::identity("a.md b.md")).is_empty());
    }

    /// **Why** Styling cannot introduce another direction boundary within one host value or split an escape.
    ///
    /// **Spec** Even with right-to-left text and a literal `<U+` split across styles, the escape stays whole in
    /// the style of the `<` and a link crossing a style change has one range.
    #[test]
    fn emphasis_and_links_share_one_escaped_isolated_value() {
        let strong = Emphasis {
            strong: true,
            ..Default::default()
        };
        let value = HostText::from_host("אב<U+202E> notes/plan.md");
        let prefix = "אב<U+003C>U+202E> ";
        let path = "notes/plan.md";
        let shown = format!("{prefix}{path}");
        let sentence = HostSentence::new("reply")
            .text("before ")
            .emphasized(
                &value,
                vec![
                    ("אב<".chars().count(), Some(strong)),
                    ("U+202E> notes/".chars().count(), None),
                    ("plan.md".chars().count(), Some(strong)),
                ],
            )
            .link(1, prefix.len()..shown.len())
            .text(" after");
        let (drawn, _, emphasis, links) = sentence.drawn_with_links();
        assert_eq!(drawn.as_ref(), format!("before{LRI} {shown}{PDI} after"));
        assert_eq!(sentence.shown_text(), format!("before {shown} after"));
        assert_eq!(sentence.accessible_name().as_ref(), sentence.shown_text());
        let styled = emphasis
            .into_iter()
            .map(|(range, style)| (&drawn[range], style))
            .collect::<Vec<_>>();
        assert_eq!(styled, [("אב<U+003C>", strong), ("plan.md", strong)]);
        assert_eq!(links.len(), 1);
        assert_eq!(&drawn[links[0].clone()], path);
    }

    /// Path matching treats a capital sigma literally. Template matching accepts whole-name lowercase,
    /// which folds that same sigma differently at the end of a word.
    #[test]
    fn underlining_follows_the_search_values_case_policy() {
        let matches = |sentence: HostSentence| {
            let (text, mono, _) = sentence.drawn();
            sentence_runs(&text, &mono, sentence.underlined_query.as_ref())
                .into_iter()
                .filter(|(_, style)| style.underline.is_some())
                .map(|(range, _)| text[range].to_owned())
                .collect::<Vec<_>>()
        };
        let sentence = HostSentence::new("result").mono(&HostText::from_host("/ΟΣ"));
        assert_eq!(matches(sentence.clone().underline_matches("Σ")), ["Σ"]);
        assert_eq!(matches(sentence.underline_template_matches("ος")), ["ΟΣ"],);
    }

    /// Overlapping hits share underline coverage across font boundaries. A gap before a later hit stays clear.
    #[test]
    fn underlining_overlapping_hits_keeps_the_font_boundaries() {
        let query = ("ana".to_owned(), false);
        let runs = sentence_runs("bananas ana", std::slice::from_ref(&(2..5)), Some(&query));
        let underlined: Vec<_> = runs
            .into_iter()
            .filter_map(|(range, style)| style.underline.is_some().then_some(range))
            .collect();
        assert_eq!(underlined, [1..2, 2..3, 3..4, 4..5, 5..6, 8..11]);
    }

    /// Spoofing strings a host could put in a session title or host name, each paired with what the GUI must show.
    /// Kept beside the type so every view that renders host text can push the same corpus through itself.
    pub(crate) const SPOOFING_CORPUS: &[(&str, &str)] = &[
        // A right-to-left override that would reverse the text after it.
        ("invoice\u{202E}fdp.exe", "invoice<U+202E>fdp.exe"),
        // An isolate and a mark that would reorder the surrounding sentence.
        ("\u{2067}admin\u{2069}", "<U+2067>admin<U+2069>"),
        ("a\u{200F}b", "a<U+200F>b"),
        // Zero-width characters that make two names look identical.
        ("pay\u{200B}pal", "pay<U+200B>pal"),
        ("bu\u{00AD}ild", "bu<U+00AD>ild"),
        ("x\u{FEFF}y", "x<U+FEFF>y"),
        // A newline that would forge a second line, and a terminal escape.
        ("one\ntwo", "one<U+000A>two"),
        ("\u{1b}[31mred", "<U+001B>[31mred"),
        // A format character outside the classic invisible set (a musical symbol format control).
        ("beat\u{1D173}", "beat<U+1D173>"),
        // Literal escape notation that would pose as an escape the app made.
        ("<U+202E>", "<U+003C>U+202E>"),
        // Ordinary text a host may legitimately write is kept as it is.
        ("api-refactor", "api-refactor"),
        (
            "caf\u{e9} \u{65e5}\u{672c} \u{2764}\u{FE0F}",
            "caf\u{e9} \u{65e5}\u{672c} \u{2764}\u{FE0F}",
        ),
        ("  spaced  out  ", "  spaced  out  "),
        (
            "\u{5e9}\u{5dc}\u{5d5}\u{5dd}",
            "\u{5e9}\u{5dc}\u{5d5}\u{5dd}",
        ),
    ];

    /// Values that differ from an ordinary one only by a selector or another character that draws as nothing, each
    /// paired with what the GUI must show (R-07RYQ), and the emoji whose own selector stays.
    ///
    /// Kept apart from [`SPOOFING_CORPUS`], which whole views and a screenshot draw to prove they go through the
    /// escape: one hidden character is enough for that, and which characters count as hidden is this type's own
    /// business.
    const HIDDEN_CORPUS: &[(&str, &str)] = &[
        // An emoji selector where there is no emoji.
        ("rm\u{FE0F} -r", "rm<U+FE0F> -r"),
        ("/srv/app\u{FE0F}", "/srv/app<U+FE0F>"),
        ("v1\u{FE0F}", "v1<U+FE0F>"),
        // The other selectors: text form, the standardized ones, Mongolian, and the ideographic supplement.
        ("\u{2764}\u{FE0E}", "\u{2764}<U+FE0E>"),
        ("a\u{FE00}b", "a<U+FE00>b"),
        ("\u{1820}\u{180B}", "\u{1820}<U+180B>"),
        ("\u{845B}\u{E0100}", "\u{845B}<U+E0100>"),
        // Code points Unicode reserves for characters that draw as nothing.
        (
            "a\u{2065}b\u{FFF0}c\u{E0FFF}",
            "a<U+2065>b<U+FFF0>c<U+E0FFF>",
        ),
        // A second selector hides behind the one the emoji needs.
        ("\u{2764}\u{FE0F}\u{FE0F}", "\u{2764}\u{FE0F}<U+FE0F>"),
        // A keycap is an emoji too.
        ("step 1\u{FE0F}\u{20E3}", "step 1\u{FE0F}\u{20E3}"),
    ];

    /// The words a painted line shows: `painted` (a line of text from the driver record) without the isolates a
    /// sentence wraps each host value in, which draw as nothing. For tests that look for words on screen; a test that
    /// checks a host value was isolated uses [`paints_isolated`] on the line as painted instead.
    ///
    /// Only the pairs a sentence adds go: an opening isolate with its closing one after it and no other isolate
    /// between. A lone or unbalanced one stays, so a check for presentation-unsafe characters still catches an isolate
    /// that reached the screen any other way.
    pub(crate) fn painted_words(painted: &str) -> String {
        let mut words = String::new();
        let mut rest = painted;
        while let Some((open, opener)) = rest.char_indices().find(|(_, ch)| OPENERS.contains(ch)) {
            let (before, after) = (&rest[..open], &rest[open + opener.len_utf8()..]);
            words.push_str(before);
            match after.find(is_isolate) {
                Some(close) if after[close..].starts_with(PDI) => {
                    words.push_str(&after[..close]);
                    rest = &after[close + PDI.len_utf8()..];
                }
                _ => {
                    words.push(opener);
                    rest = after;
                }
            }
        }
        words.push_str(rest);
        words
    }

    /// Whether `painted` (a line of text from the driver record) paints the host value whose presentation is `shown`
    /// as a sentence does: escaped, inside its isolate, which also holds the spaces the app's words before it end
    /// with. A test that finds this knows the value was drawn escaped and could not reorder the words around it.
    pub(crate) fn paints_isolated(painted: &str, shown: &str) -> bool {
        painted.match_indices(OPENERS).any(|(at, opener)| {
            let inside = &painted[at + opener.len()..];
            inside.find(is_isolate).is_some_and(|close| {
                inside[close..].starts_with(PDI)
                    && inside[..close]
                        .strip_suffix(shown)
                        .is_some_and(|spaces| spaces.chars().all(|ch| ch == ' '))
            })
        })
    }

    /// Why this matters: R-07RYQ requires every host value the GUI shows outside a terminal to have its hidden and
    /// direction-changing characters visible, and the old app's bugs here were values reaching a label without going
    /// through the escape. The presentation is the only displayable form a `HostText` has, so it carries the whole
    /// guarantee.
    ///
    /// Specification: for every string in the spoofing corpus and the corpus of hidden characters, the presentation is
    /// exactly the expected escaped text, the raw value is the host's bytes unchanged, and `Debug` shows the escaped
    /// form, never the raw one.
    #[test]
    fn every_spoofing_string_is_shown_escaped_and_kept_raw_for_editing() {
        for (raw, shown) in SPOOFING_CORPUS.iter().chain(HIDDEN_CORPUS) {
            let text = HostText::from_host(*raw);
            assert_eq!(
                text.presentation().as_ref(),
                *shown,
                "presentation of {raw:?}"
            );
            assert_eq!(
                text.raw(),
                *raw,
                "raw value of {shown:?} must keep the host's bytes"
            );
            assert_eq!(format!("{text:?}"), format!("HostText({shown:?})"));
        }
    }

    /// A diagnostic may include blank lines and even text trying to end its isolate. Only LF
    /// separates lines, and the label must describe exactly what the user can read.
    #[test]
    fn host_lines_escape_and_isolate_each_line_of_output() {
        let mut raw = vec!["", "a\rb\tc\r", ""];
        let mut shown = vec!["", "a<U+000D>b<U+0009>c<U+000D>", ""];
        for &(input, escaped) in SPOOFING_CORPUS.iter().chain(HIDDEN_CORPUS) {
            raw.push(input);
            if input == "one\ntwo" {
                shown.extend(["one", "two"]);
            } else {
                shown.push(escaped);
            }
        }
        raw.push("");
        shown.push("");
        let sentence =
            HostSentence::new("diagnostic").host_lines(&HostText::from_host(raw.join("\n")));
        assert_eq!(sentence.accessible_name().as_ref(), shown.join("\n"));
        let drawn = shown
            .iter()
            .map(|line| format!("{LRI}{line}{PDI}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(sentence.drawn_text().as_ref(), drawn);
    }

    /// A standalone RTL reason gets its paragraph direction from the first letter. Even an
    /// empty app part would make label_element draw it as a sentence with a left-to-right isolate.
    #[test]
    fn a_single_host_line_keeps_the_standalone_labels_direction() {
        struct Labels;
        impl gpui::Render for Labels {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let value = HostText::from_host("שלום test");
                let single = HostSentence::new("reason").host(&value);
                let lines = HostSentence::new("reason").host_lines(&value);
                assert_eq!(single.parts, lines.parts);
                assert_eq!(single.accessible_name(), lines.accessible_name());
                assert_eq!(single.drawn(), lines.drawn());
                div()
                    .child(div().id("single").child(single.label_element()))
                    .child(div().id("lines").child(lines.label_element()))
            }
        }
        let (_, _, nodes) = draw_real(linux_text_system(), || Labels);
        for id in ["single", "lines"] {
            let (_, text) = painted(&nodes, id);
            assert_eq!(
                text.iter().map(|t| t.text.as_ref()).collect::<String>(),
                "שלום test"
            );
        }
    }

    /// Why this matters: an accessible name is a display surface too (R-07RYQ: "accessible names included"), and a
    /// sentence that named its host parts raw would hand a screen reader the override the screen hides.
    ///
    /// Specification: a sentence's accessible name is its parts in order, the app's words as written and each host
    /// value in its escaped presentation; it never contains a presentation-unsafe character.
    #[test]
    fn a_sentence_is_named_with_its_host_parts_escaped() {
        let title = HostText::from_host("invoice\u{202E}fdp.exe");
        let host = HostText::from_host("build\u{200B}box");
        let sentence = HostSentence::new("delete-question")
            .text("Delete ")
            .host(&title)
            .text(" on ")
            .host(&host)
            .text("?");
        let name = sentence.accessible_name();
        assert_eq!(
            name.as_ref(),
            "Delete invoice<U+202E>fdp.exe on build<U+200B>box?"
        );
        assert!(
            !name
                .chars()
                .any(farhelm_proto::text::is_presentation_unsafe)
        );
    }

    /// Draws one delete question as a view would, so the test below can read what the drawn frame recorded.
    struct SentenceView;

    impl gpui::Render for SentenceView {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().child(
                HostSentence::new("delete-question")
                    .text("Delete ")
                    .host(&HostText::from_host("invoice\u{202E}fdp.exe"))
                    .text("?"),
            )
        }
    }

    /// Why this matters: GPUI keeps an element out of the accessibility tree unless it declares a role, and drops its
    /// label with it, so a sentence could compute the right name and still reach a screen reader with none (the first
    /// draft of this type did exactly that). The agent bridge reads the same per-frame record, so the sentence is also
    /// what an automated check of a view finds. A screen reader takes a label's text from its value, which the vendored
    /// GPUI core copies from the name, so host text has to be escaped there too (R-07RYQ).
    ///
    /// Specification: with GPUI's driver record on, a drawn sentence is a node under its own id with the `Label` role
    /// and its escaped accessible name as both its label and its value, without the isolates its drawn text holds; and
    /// the nodes inside it (its text element, at least) have no role of their own.
    #[gpui::test]
    fn a_drawn_sentence_is_one_labelled_node_with_its_escaped_name(cx: &mut gpui::TestAppContext) {
        crate::test_support::install(cx);
        let (_, cx) = cx.add_window_view(|_, _| SentenceView);
        let nodes = crate::test_support::frame(cx);
        let Some(sentence) = nodes
            .iter()
            .position(|node| node.element_id.as_deref() == Some("delete-question"))
        else {
            let ids: Vec<_> = nodes.iter().map(|node| &node.element_id).collect();
            panic!("the sentence was not recorded; recorded ids: {ids:?}");
        };
        assert_eq!(nodes[sentence].role, Some(Role::Label));
        let escaped = "Delete invoice<U+202E>fdp.exe?";
        assert_eq!(nodes[sentence].label.as_deref(), Some(escaped));
        assert_eq!(nodes[sentence].value.as_deref(), Some(escaped));
        // Every node recorded below the sentence, at any depth: its text element.
        let inside = |mut index: usize| loop {
            match nodes[index].parent {
                Some(parent) if parent == sentence => return true,
                Some(parent) => index = parent,
                None => return false,
            }
        };
        let parts: Vec<_> = (0..nodes.len()).filter(|&index| inside(index)).collect();
        assert!(
            !parts.is_empty(),
            "premise: the sentence's text element was recorded"
        );
        assert!(
            parts.iter().all(|&index| nodes[index].role.is_none()),
            "something inside the sentence has a role of its own"
        );
    }

    /// The index of the node drawn under `id` in a frame's driver record, and every line of text painted by it or by
    /// any node inside it, at any depth: a sentence's text is painted by the text element inside it, never by the
    /// sentence's own node. Panics when nothing was drawn under `id`.
    fn painted(nodes: &[gpui::DriverNode], id: &str) -> (usize, Vec<gpui::DriverText>) {
        let Some(top) = nodes
            .iter()
            .position(|node| node.element_id.as_deref() == Some(id))
        else {
            panic!("{id} was not drawn");
        };
        let inside = |mut index: usize| loop {
            if index == top {
                return true;
            }
            match nodes[index].parent {
                Some(parent) => index = parent,
                None => return false,
            }
        };
        let texts = (0..nodes.len())
            .filter(|&index| inside(index))
            .flat_map(|index| nodes[index].texts.iter().cloned())
            .collect();
        (top, texts)
    }

    /// Draws each spoofing string twice, once as a host part and once as a monospace part, in sentences `host-<n>` and
    /// `mono-<n>`.
    struct MonoCorpusView;

    impl gpui::Render for MonoCorpusView {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .children(
                    SPOOFING_CORPUS
                        .iter()
                        .enumerate()
                        .flat_map(|(n, (raw, _))| {
                            let text = HostText::from_host(*raw);
                            [
                                HostSentence::new(SharedString::from(format!("host-{n}")))
                                    .text("At ")
                                    .host(&text),
                                HostSentence::new(SharedString::from(format!("mono-{n}")))
                                    .text("At ")
                                    .mono(&text),
                            ]
                        }),
                )
        }
    }

    /// Why this matters: a monospace part exists only to change the face a technical host value is drawn in. Its
    /// escaping and direction isolation come from how it is drawn (its escaped presentation inside an isolate), and its
    /// accessible name (which is also a hover help's description) from how the sentence is named; a mono part that
    /// differed from a host part in either would put a path's hidden characters on screen or in a screen reader raw.
    ///
    /// Specification: with GPUI's driver record on, for every string in the spoofing corpus, the monospace sentence is
    /// one `Label` node named like the host sentence, the app's words followed by the escaped value, and paints the
    /// same text as the host sentence: one line, the app's words and then the escaped value between the isolate's
    /// opening and closing characters.
    #[gpui::test]
    fn a_drawn_mono_part_is_escaped_and_isolated_as_a_host_part(cx: &mut gpui::TestAppContext) {
        crate::test_support::install(cx);
        let (_, cx) = cx.add_window_view(|_, _| MonoCorpusView);
        let nodes = crate::test_support::frame(cx);
        let drawn = |id: &str| {
            let (top, texts) = painted(&nodes, id);
            let lines: Vec<String> = texts.iter().map(|text| text.text.to_string()).collect();
            (&nodes[top], lines)
        };
        for (n, (_, shown)) in SPOOFING_CORPUS.iter().enumerate() {
            let (host, host_painted) = drawn(&format!("host-{n}"));
            let (mono, mono_painted) = drawn(&format!("mono-{n}"));
            assert_eq!(mono.role, Some(Role::Label), "{shown:?}");
            assert_eq!(mono.label, host.label, "{shown:?}");
            assert_eq!(mono.label.as_deref(), Some(format!("At {shown}").as_str()));
            assert_eq!(mono_painted, host_painted, "{shown:?}");
            assert_eq!(
                mono_painted,
                [format!("At{LRI} {shown}{PDI}")],
                "{shown:?} was not painted escaped inside its isolate"
            );
        }
    }

    /// Why this matters: the monospace face is the part's whole reason to exist (paths and versions line up and read
    /// as technical values, as in the old app), and GPUI's test text system gives every character the same width in
    /// any face, so only the real text system with the bundled fonts can tell which face a part was drawn in.
    ///
    /// Specification: laid out with the real text system, a monospace part of eight `i`s and one of eight `M`s are
    /// both eight advances of the terminal face wide, while the same values as host parts differ in width (the
    /// premise: the interface face is proportional, so the comparison can tell the faces apart). The isolate around
    /// each value is inside the measured line, so this also pins that it is drawn as nothing.
    #[test]
    fn a_mono_part_is_drawn_in_the_monospace_face() {
        let (mut cx, _, nodes) = draw_real(linux_text_system(), || WidthView);
        let width = |id: &str| {
            let (_, texts) = painted(&nodes, id);
            assert_eq!(texts.len(), 1, "{id} paints one line: {texts:?}");
            f32::from(texts[0].bounds.size.width)
        };
        let advance = cx.update(|cx| {
            let text_system = cx.text_system();
            let face = text_system.resolve_font(&gpui::font(assets::TERMINAL_FONT));
            f32::from(text_system.advance(face, gpui::px(13.), 'M').unwrap().width)
        });
        let (host_narrow, host_wide) = (width("host-narrow"), width("host-wide"));
        assert!(
            host_wide - host_narrow > 10.,
            "premise: the interface face is proportional ({host_narrow} vs {host_wide})"
        );
        for id in ["mono-narrow", "mono-wide"] {
            let drawn = width(id);
            assert!(
                (drawn - 8. * advance).abs() < 0.5,
                "{id} is {drawn} wide, not eight terminal-face advances ({advance} each)"
            );
        }
    }

    /// Draws two values, one narrow and one wide in a proportional face, as host parts and as monospace parts, one
    /// sentence each, at 13 pixels in the interface face.
    struct WidthView;

    impl gpui::Render for WidthView {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let narrow = HostText::from_host("iiiiiiii");
            let wide = HostText::from_host("MMMMMMMM");
            div()
                .flex()
                .flex_col()
                .items_start()
                .font_family(assets::UI_FONT)
                .text_size(gpui::px(13.))
                .child(HostSentence::new("host-narrow").host(&narrow))
                .child(HostSentence::new("host-wide").host(&wide))
                .child(HostSentence::new("mono-narrow").mono(&narrow))
                .child(HostSentence::new("mono-wide").mono(&wide))
        }
    }

    // ---- Flow and isolation, on real text systems -------------------------------------------------------------------
    //
    // A sentence's guarantees rest on how a real shaper treats its one text element: where it breaks lines, how it
    // orders right-to-left letters, and whether the isolates draw as anything. The checks below take the text system
    // as a parameter, because the platforms shape differently: the Linux engine (cosmic-text), which the goldens use,
    // and on macOS the platform's own (CoreText, through GPUI's Mac text system), which is what a Mac user's text goes
    // through and which the Linux engine cannot stand in for.

    /// The size and line height the flow views draw at, so a test can shape the same text itself.
    const FLOW_SIZE: f32 = 13.;
    const FLOW_LINE: f32 = 18.;

    /// The Linux engine with only the bundled fonts, as the goldens and `test_support::headless` set it up.
    fn linux_text_system() -> Arc<dyn gpui::PlatformTextSystem> {
        Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
            assets::UI_FONT,
        ))
    }

    /// One run of `len` bytes in the interface face, the run a sentence with no monospace part is drawn as.
    fn ui_run(len: usize) -> gpui::TextRun {
        gpui::TextStyle {
            font_family: assets::UI_FONT.into(),
            ..gpui::TextStyle::default()
        }
        .to_run(len)
    }

    /// Opens `view` in a headless window over `text_system`, bootstrapped like the app (the bundled fonts installed),
    /// draws one frame with the driver record on, and returns the context, the window and the record. No renderer:
    /// nothing here is captured, so it runs wherever the text system does.
    fn draw_real<V: gpui::Render>(
        text_system: Arc<dyn gpui::PlatformTextSystem>,
        view: impl FnOnce() -> V,
    ) -> (
        gpui::HeadlessAppContext,
        gpui::AnyWindowHandle,
        Vec<gpui::DriverNode>,
    ) {
        use gpui::{AppContext as _, px, size};

        let mut cx =
            gpui::HeadlessAppContext::with_asset_source(text_system, Arc::new(assets::Assets));
        cx.update(crate::bootstrap::install).unwrap();
        let window = cx
            .open_window(size(px(800.), px(400.)), |_, cx| cx.new(|_| view()))
            .unwrap()
            .into();
        let nodes = cx
            .update_window(window, |_, window, cx| {
                window.set_driver_enabled(true);
                window.draw(cx).clear(cx);
                window.driver_nodes().to_vec()
            })
            .unwrap();
        (cx, window, nodes)
    }

    /// Give the mixed line enough room to show part of the host value, with enough text to force a cut in that part.
    struct EllipsisView;

    impl gpui::Render for EllipsisView {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let cases = [("latin", "i".repeat(100)), ("rtl", "שלום".repeat(4))];
            div()
                .font_family(assets::UI_FONT)
                .text_size(gpui::px(FLOW_SIZE))
                .children(cases.map(|(id, value)| {
                    let value = HostText::from_host(value);
                    div().w(gpui::px(160.)).truncate().child(
                        HostSentence::new(id)
                            .text("Flags ")
                            .mono(&value)
                            .text(" · Name launch"),
                    )
                }))
        }
    }

    /// The ellipsis must fit inside the painted line with the actual fonts. Inter and the terminal face give Latin
    /// i different advances, and visual glyph order in a right-to-left value must not discard a prefix that fits.
    #[test]
    fn mixed_font_ellipsis_fits_and_keeps_host_text() {
        let (_, _, nodes) = draw_real(linux_text_system(), || EllipsisView);
        for (id, fragment) in [("latin", "iiii"), ("rtl", "שלום")] {
            let (index, texts) = painted(&nodes, id);
            assert_eq!(texts.len(), 1);
            let line = &texts[0];
            assert!(line.text.contains(fragment), "{id}: {line:?}");
            assert!(line.text.ends_with('…'), "{id}: {line:?}");
            assert!(
                line.bounds.right() <= nodes[index].visible_bounds.right() + gpui::px(1.),
                "{id}: the ellipsis was clipped: {line:?}"
            );
        }
    }

    /// Titles that need a cut, by element id. The control character in `escape` is drawn as `<U+001B>`, and each flag is
    /// two characters.
    const LONG_TITLES: [(&str, &str); 4] = [
        ("hebrew", "נא לעדכן את כל הקבצים בתיקייה"),
        ("english", "Update every file in the folder"),
        ("escape", "Update \u{1b} every file"),
        (
            "flags",
            "\u{1f1f8}\u{1f1ea}\u{1f1eb}\u{1f1f7}\u{1f1e9}\u{1f1ea}\u{1f1ee}\u{1f1f9}\u{1f1ea}\u{1f1f8}\u{1f1f3}\u{1f1f4} files changed",
        ),
    ];
    /// Rooms from one that only the ellipsis fits to one that a few characters are missing from.
    const TITLE_ROOMS: std::ops::Range<u16> = 1..25;

    /// Every one of [`LONG_TITLES`] as a closed transcript row draws it, after the app's own words, in each of
    /// [`TITLE_ROOMS`].
    struct TitlesView;

    impl gpui::Render for TitlesView {
        fn render(&mut self, window: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let mut titles = Vec::new();
            for (id, title) in LONG_TITLES {
                for room in TITLE_ROOMS {
                    let sentence = HostSentence::new(SharedString::from(format!("{id}-{room}")))
                        .text("Run: ")
                        .host(&HostText::from_host(title));
                    let room = gpui::px(f32::from(room) * 10.);
                    titles.push(sentence.folded_title(room, gpui::px(FLOW_SIZE), window));
                }
            }
            div()
                .font_family(assets::TERMINAL_FONT)
                .text_size(gpui::px(FLOW_SIZE))
                .children(titles)
        }
    }

    /// Why this matters: a closed row used to be cut at the character under the pane's edge. In a Hebrew or Arabic title
    /// that is one of the first characters read, so a title slightly too wide lost nearly all of its text.
    ///
    /// Specified, with the real shaper, for a Hebrew title, an English one, one with an escaped character and one that
    /// starts with flags, in rooms from almost nothing to almost enough: the row draws the longest beginning of the title
    /// that fits with its ellipsis, found here by trying every one. An escape or a flag is drawn whole or not at all.
    #[test]
    fn a_cut_title_keeps_as_much_as_fits() {
        let (mut cx, window, nodes) = draw_real(linux_text_system(), || TitlesView);
        for (id, title) in LONG_TITLES {
            let shown = HostText::from_host(title).presentation();
            let whole = format!("Run:{LRI} {shown}{PDI}");
            // The title cut at each of `ends`, as the row would draw it, with its width.
            let mut cuts = |ends: Vec<usize>| -> Vec<(String, gpui::Pixels)> {
                ends.into_iter()
                    .map(|end| &whole[..end])
                    .filter(|kept| kept.matches('<').count() == kept.matches('>').count())
                    .map(|kept| {
                        let close = if kept.contains(LRI) { "\u{2069}" } else { "" };
                        let text = format!("{kept}{close}…");
                        let run = gpui::TextRun {
                            font: gpui::font(assets::TERMINAL_FONT),
                            ..ui_run(text.len())
                        };
                        let width = cx
                            .update_window(window, |_, window, _| {
                                let size = gpui::px(FLOW_SIZE);
                                let text = text.clone().into();
                                window.text_system().shape_line(text, size, &[run], None)
                            })
                            .unwrap()
                            .width;
                        (text, width)
                    })
                    .collect()
            };
            let candidates = cuts(whole.grapheme_indices(true).map(|(end, _)| end).collect());
            if id == "flags" {
                let by_char = cuts(whole.char_indices().map(|(end, _)| end).collect());
                let splits_a_flag = |room: u16| {
                    let width = gpui::px(f32::from(room) * 10.);
                    let longest = by_char.iter().rfind(|(_, needed)| *needed <= width);
                    longest.is_some_and(|cut| !candidates.contains(cut))
                };
                assert!(
                    TITLE_ROOMS.into_iter().any(splits_a_flag),
                    "the premise: some room has space for half a flag and not for the whole of it"
                );
            }
            for room in TITLE_ROOMS {
                let width = gpui::px(f32::from(room) * 10.);
                let longest = candidates.iter().rfind(|(_, needed)| *needed <= width);
                let (expected, _) = longest.unwrap_or(&candidates[0]);
                let (_, texts) = painted(&nodes, &format!("{id}-{room}"));
                assert_eq!(texts.len(), 1);
                assert_eq!(texts[0].text.as_ref(), expected, "{id} in {width:?}");
            }
        }
    }

    /// `text` shaped in `window` in the interface face, as a sentence with no monospace part is, and wrapped at `width`.
    fn wrapped(
        cx: &mut gpui::HeadlessAppContext,
        window: gpui::AnyWindowHandle,
        text: &SharedString,
        width: gpui::Pixels,
    ) -> gpui::WrappedLine {
        let mut shaped = cx
            .update_window(window, |_, window, _| {
                window
                    .text_system()
                    .shape_text(
                        text.clone(),
                        gpui::px(FLOW_SIZE),
                        &[ui_run(text.len())],
                        Some(width),
                        None,
                    )
                    .unwrap()
            })
            .unwrap();
        assert_eq!(shaped.len(), 1, "premise: {text:?} holds no hard break");
        shaped.remove(0)
    }

    /// The byte index each wrapped line after the first starts at, with `text` [`wrapped`] at `width`.
    fn wrap_breaks(
        cx: &mut gpui::HeadlessAppContext,
        window: gpui::AnyWindowHandle,
        text: &SharedString,
        width: gpui::Pixels,
    ) -> Vec<usize> {
        let line = wrapped(cx, window, text, width);
        line.wrap_boundaries()
            .iter()
            .map(|at| line.unwrapped_layout.runs[at.run_ix].glyphs[at.glyph_ix].index)
            .collect()
    }

    /// `text` shaped on one line in `window` in the interface face.
    fn shape(
        cx: &mut gpui::HeadlessAppContext,
        window: gpui::AnyWindowHandle,
        text: &str,
    ) -> gpui::ShapedLine {
        cx.update_window(window, |_, window, _| {
            window.text_system().shape_line(
                SharedString::from(text.to_string()),
                gpui::px(FLOW_SIZE),
                &[ui_run(text.len())],
                None,
            )
        })
        .unwrap()
    }

    /// The YOLO question's sentence, with its host value mid-sentence: the sentence the launcher reported breaking
    /// early in the sidebar row.
    fn mid_sentence_host(id: &'static str) -> HostSentence {
        HostSentence::new(id)
            .text("Farhelm stops its actions on ")
            .host(&HostText::from_host("build-box"))
            .text(" without asking you.")
    }

    /// The words of [`mid_sentence_host`] that [`FlowView`]'s width is fitted to: the value with app words on both
    /// sides, so a sentence that flows must keep the value on a line with app words.
    const FLOW_FIT: &str = "its actions on build-box without";

    /// Draws [`mid_sentence_host`] as `flow`, in a box just wide enough for [`FLOW_FIT`] and far too narrow for the
    /// whole sentence.
    struct FlowView;

    impl gpui::Render for FlowView {
        fn render(&mut self, window: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let fit = window
                .text_system()
                .shape_line(
                    FLOW_FIT.into(),
                    gpui::px(FLOW_SIZE),
                    &[ui_run(FLOW_FIT.len())],
                    None,
                )
                .width;
            div()
                .font_family(assets::UI_FONT)
                .text_size(gpui::px(FLOW_SIZE))
                .line_height(gpui::px(FLOW_LINE))
                .child(div().w(fit + gpui::px(2.)).child(mid_sentence_host("flow")))
        }
    }

    /// The flow check, on the frame [`FlowView`] drew: the sentence paints one text, its drawn string, as tall as that
    /// string's own wrapped lines at the box's width; every break follows a space, so no wrapped line starts with one;
    /// and the line holding the host value holds app words too.
    fn check_flow(
        cx: &mut gpui::HeadlessAppContext,
        window: gpui::AnyWindowHandle,
        nodes: &[gpui::DriverNode],
    ) {
        let (_, texts) = painted(nodes, "flow");
        assert_eq!(
            texts.len(),
            1,
            "the sentence paints one text, not one per part: {texts:?}"
        );
        let drawn = &texts[0];
        assert_eq!(drawn.text, mid_sentence_host("flow").drawn().0);
        let breaks = wrap_breaks(cx, window, &drawn.text, drawn.bounds.size.width);
        assert!(
            !breaks.is_empty(),
            "premise: the box is too narrow for one line"
        );
        assert_eq!(
            f32::from(drawn.bounds.size.height),
            (breaks.len() + 1) as f32 * FLOW_LINE,
            "the sentence is drawn as tall as its own words wrapped at its width"
        );
        let text = drawn.text.as_ref();
        let mut lines = Vec::new();
        let mut seen = 0;
        for at in breaks {
            lines.push(&text[seen..at]);
            seen = at;
        }
        lines.push(&text[seen..]);
        for wrapped in &lines[..lines.len() - 1] {
            assert!(wrapped.ends_with(' '), "a line breaks mid-word: {lines:?}");
        }
        let holding = lines
            .iter()
            .find(|wrapped| wrapped.contains("build-box"))
            .expect("the value was drawn whole on one line");
        assert!(
            painted_words(holding)
                .replace("build-box", "")
                .chars()
                .any(char::is_alphabetic),
            "the value sits on a line of its own: {lines:?}"
        );
    }

    /// The break-before-a-value check: [`mid_sentence_host`] wrapped just wider than the words before its value
    /// breaks right before the value, so the first line is exactly those words. GPUI keeps a break opportunity only
    /// where a glyph starts, and on macOS an isolate opened right after the space lost this break and wrapped "on"
    /// onto the value's line ([`HostSentence::drawn_with_links`] says how the break is kept).
    fn check_break_before_value(cx: &mut gpui::HeadlessAppContext, window: gpui::AnyWindowHandle) {
        const BEFORE: &str = "Farhelm stops its actions on ";
        let (text, _, _) = mid_sentence_host("flow").drawn();
        let width = shape(cx, window, BEFORE).width + gpui::px(2.);
        let breaks = wrap_breaks(cx, window, &text, width);
        // The isolate opens before the space, so the first line may end with it; it draws as nothing.
        let first = breaks.first().map(|&at| text[..at].replace(LRI, ""));
        assert_eq!(
            first.as_deref(),
            Some(BEFORE),
            "the line breaks right before the value: {text:?} at {breaks:?}"
        );
    }

    /// Values as a table column draws them: how many cells it has, the value, and the lines it should wrap to.
    const COLUMN_VALUES: [(u16, &str, &[&str]); 15] = [
        (14, "keep the current row", &["keep the ", "current row"]),
        // An identifier breaks after its separators, before it breaks anywhere else, also in front of a digit.
        (14, "measure_columns.rs", &["measure_", "columns.rs"]),
        (14, "farhelm_gui::table", &["farhelm_gui::", "table"]),
        (
            14,
            "src/transcript/mod.rs",
            &["src/", "transcript/", "mod.rs"],
        ),
        (14, "checkout-20261221-3", &["checkout-", "20261221-3"]),
        (14, "Rust,Python,Zig", &["Rust,Python,", "Zig"]),
        // How narrow the column is decides, not how long the word is.
        (6, "my_module", &["my_", "module"]),
        // A list item that fits a line moves to the next one whole.
        (14, "run-abc, run-def", &["run-abc, ", "run-def"]),
        (14, "a/bcd, ab/cdefg", &["a/bcd, ", "ab/cdefg"]),
        (
            34,
            "direct-agent-reply-tables, voice-prompts",
            &["direct-agent-reply-tables, ", "voice-prompts"],
        ),
        // One that doesn't breaks like any other word.
        (6, "#421, my-agent-b", &["#421, ", "my-", "agent-", "b"]),
        // Neither a word that fits a line nor a number gets a break it has no need for.
        (14, "version 12.0.48.1", &["version ", "12.0.48.1"]),
        // With nothing to break after, the line is filled. A character keeps its marks.
        (
            14,
            "aaaaaaaaaaaaae\u{301}bb",
            &["aaaaaaaaaaaaae\u{301}", "bb"],
        ),
        // An escape is several characters on screen, and wraps like them. An agent's own marks are escapes.
        (14, "ab\tcd", &["ab<U+0009>cd"]),
        (14, "a\u{200b}b", &["a<U+200B>b"]),
    ];

    /// A column's marks steer only where lines break, so each of these values must wrap as listed and otherwise look,
    /// copy and read exactly as it would without them. Specified, with the real shaper and the terminal's face: the
    /// lines of [`COLUMN_VALUES`]; the same width on one line as the plain value; no mark in the copied or accessible
    /// text; and a link still over the characters it was put on.
    fn check_column_breaks(cx: &mut gpui::HeadlessAppContext, window: gpui::AnyWindowHandle) {
        let face = gpui::TextStyle {
            font_family: assets::TERMINAL_FONT.into(),
            ..gpui::TextStyle::default()
        };
        let size = gpui::px(FLOW_SIZE);
        for (cells, value, lines) in COLUMN_VALUES {
            let plain = HostSentence::new("cell").host(&HostText::from_host(value));
            let shown = plain.shown_text();
            let column = plain.clone().in_column(cells);
            assert_eq!(column.shown_text(), shown);
            assert_eq!(column.accessible_name(), plain.accessible_name());
            let (alone, marked, breaks) = cx
                .update_window(window, |_, window, _| {
                    let alone = plain.shaped(&face, size, usize::MAX, window);
                    let marked = column.shaped(&face, size, usize::MAX, window);
                    let cell = window
                        .text_system()
                        .shape_line("m".into(), size, &[face.to_run(1)], None)
                        .width;
                    // The bit over is what a table gives its cells so that rounding can't wrap a full line.
                    let wrapped = window
                        .text_system()
                        .shape_text(
                            marked.text.clone(),
                            size,
                            &[face.to_run(marked.text.len())],
                            Some(cell * (cells as f32 + 0.1)),
                            None,
                        )
                        .unwrap();
                    let line = &wrapped[0];
                    let breaks: Vec<usize> = line
                        .wrap_boundaries()
                        .iter()
                        .map(|at| line.unwrapped_layout.runs[at.run_ix].glyphs[at.glyph_ix].index)
                        .collect();
                    (alone, marked, breaks)
                })
                .unwrap();
            // The advances are added up in another order with the marks in between, so the last bits can differ.
            assert!(
                (alone.width - marked.width).abs() < px(0.01),
                "{value:?}: the marks take no width"
            );
            let mut wrapped = Vec::new();
            let mut from = 0;
            for at in breaks.into_iter().chain([marked.text.len()]) {
                wrapped.push(
                    marked.text[from..at].replace([LRI, PDI, ZERO_WIDTH_SPACE, WORD_JOINER], ""),
                );
                from = at;
            }
            assert_eq!(wrapped, lines, "{value:?}");
        }
    }

    /// A link lands on the drawn text by byte ranges, which the marks move. Specified: with marks before it, inside it
    /// and right at both its ends, the drawn range holds the linked characters and nothing beside them.
    #[test]
    fn a_columns_marks_leave_links_on_their_characters() {
        let value = "one_two_three_four_five";
        let at = value.find("three").unwrap();
        let sentence = HostSentence::new("cell")
            .host(&HostText::from_host(value))
            .link(0, at..at + "three_four_".len())
            .in_column(12);
        let (text, _, _, links) = sentence.drawn_with_links();
        assert_eq!(&text[links[0].clone()], "three_\u{200b}four_");
        assert_eq!(text.matches(ZERO_WIDTH_SPACE).count(), 4);
    }

    /// A mark that came between a character and its accent would draw the accent on nothing. Specified: a separator with
    /// an accent gets no mark, in a list item that stays whole or in a word that breaks.
    #[test]
    fn a_columns_marks_never_split_a_character() {
        assert_eq!(column_breaks("x-\u{301}y, z", 14), []);
        assert_eq!(
            column_breaks("one_\u{301}two_three", 6),
            [(10, ZERO_WIDTH_SPACE)]
        );
    }

    /// The view draws a cell again on every frame, and one reply can hold megabytes of nothing but separators. There
    /// is no limit to assert. A search that starts over at each separator, or an insertion that moves the rest of the
    /// text, makes this test run for minutes. Specified: the value's own characters all survive.
    #[test]
    fn a_huge_value_of_separators_is_marked_in_one_pass() {
        for (unit, marks) in [("_", 0), ("a_", 499_999)] {
            let value = unit.repeat(500_000);
            let sentence = HostSentence::new("cell").host(&HostText::from_host(value.as_str()));
            let drawn = sentence.in_column(6).drawn_text();
            assert_eq!(drawn.matches(ZERO_WIDTH_SPACE).count(), marks);
            assert_eq!(drawn.replace([LRI, PDI, ZERO_WIDTH_SPACE], ""), value);
        }
    }

    /// Sizing a column shapes its first values, and an agent can put megabytes in one. Specified: shaping stops at the
    /// limit, between two characters, without splitting one from its marks.
    #[test]
    fn a_huge_value_is_shaped_only_up_to_the_limit() {
        let (mut cx, window, _) = draw_real(linux_text_system(), || FlowView);
        // The opening isolate takes the first three bytes.
        let value = "ab".to_owned() + &"e\u{301}".repeat(100_000);
        let sentence = HostSentence::new("cell").host(&HostText::from_host(value));
        let line = cx
            .update_window(window, |_, window, _| {
                sentence.shaped(&gpui::TextStyle::default(), px(FLOW_SIZE), 12, window)
            })
            .unwrap();
        assert_eq!(line.text, "\u{2066}abe\u{301}e\u{301}");
    }

    /// Selection can't offer the user the middle of an escape or leave half an emoji
    /// behind. These are byte ranges in the same spelling that goes to the clipboard.
    #[test]
    fn selection_units_keep_escapes_and_graphemes_whole() {
        let text = HostSentence::new("units")
            .host(&HostText::from_host(
                "e\u{301}❤\u{fe0f}🇸🇪中\t\u{301}\u{e0001}<U+",
            ))
            .shown_text();
        let pieces: Vec<_> = selection_units(&text)
            .into_iter()
            .map(|r| &text[r])
            .collect();
        assert_eq!(
            pieces,
            [
                "e\u{301}",
                "❤\u{fe0f}",
                "🇸🇪",
                "中",
                "<U+0009>\u{301}",
                "<U+E0001>",
                "<U+003C>",
                "U",
                "+"
            ]
        );
    }

    /// Draw through the same entry points as a right-aligned table cell and a folded title.
    struct SelectionView(HostSentence, Option<Pixels>);

    impl gpui::Render for SelectionView {
        fn render(&mut self, window: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let view = div()
                .w(px(PROBED_WIDTH))
                .font_family(assets::TERMINAL_FONT)
                .text_size(px(FLOW_SIZE))
                .line_height(px(FLOW_LINE));
            div().child(match self.1 {
                Some(width) => {
                    view.child(self.0.clone().folded_title(width, px(FLOW_SIZE), window))
                }
                None => view.text_align(TextAlign::Right).child(self.0.clone()),
            })
        }
    }

    /// GPUI snaps the four edges independently in device pixels. Comparing
    /// unsnapped widths made harmless fractions of a pixel look like overpaint.
    fn covers_glyphs(
        actual: Bounds<gpui::ScaledPixels>,
        expected: Bounds<gpui::ScaledPixels>,
    ) -> bool {
        [
            (actual.left(), expected.left()),
            (actual.right(), expected.right()),
            (actual.top(), expected.top()),
            (actual.bottom(), expected.bottom()),
        ]
        .into_iter()
        .all(|(a, b)| (a.0 - b.0).abs() <= 0.5)
    }

    /// A selected part of a styled cell can wrap across a column break inserted only
    /// for drawing. The painted tint must match exactly the linked letters on both
    /// lines, including the shorter line's alignment, and never change their layout.
    #[test]
    fn a_wrapped_selection_covers_only_its_painted_letters() {
        let value = "one_two_three_four_five_six_seven";
        let selected = value.find("two").unwrap()..value.find("six").unwrap();
        let sentence = HostSentence::new("cell")
            .emphasized(
                &HostText::from_host(value),
                vec![(
                    10,
                    Some(Emphasis {
                        strong: true,
                        ..Default::default()
                    }),
                )],
            )
            .link(0, selected.clone())
            .in_column(12);
        assert!(sentence.drawn_text().contains(ZERO_WIDTH_SPACE));
        let plain = TextProbe::default();
        draw_real(linux_text_system(), || {
            SelectionView(sentence.clone().probe(plain.clone()), None)
        });
        let expected = plain.link_boxes(0).unwrap();
        assert!(expected.len() > 1, "the selected word has to wrap");
        let probe = TextProbe::default();
        let color = crate::theme::color(crate::theme::DARK.accent_fill).opacity(0.3);
        let (mut cx, window, _) = draw_real(linux_text_system(), || {
            SelectionView(
                sentence
                    .probe(probe.clone())
                    .selected(selected.clone(), color),
                None,
            )
        });
        assert_eq!(probe.link_boxes(0).unwrap(), expected);
        cx.update_window(window, |_, window, _| {
            let fills: Vec<_> = crate::test_support::painted_boxes(window)
                .into_iter()
                .filter(|b| b.fill == Some(color.into()))
                .map(|b| b.bounds)
                .collect();
            assert_eq!(fills.len(), expected.len(), "{fills:?}");
            for part in expected {
                assert!(
                    fills
                        .iter()
                        .any(|b| covers_glyphs(*b, part.scale(window.scale_factor()))),
                    "{part:?} {fills:?}"
                );
            }
        })
        .unwrap();
        for byte in selected {
            let point = probe.selection_point(byte).unwrap();
            assert_eq!(
                probe.selection_hit(point),
                Some((byte, Some(byte..byte + 1)))
            );
        }
    }

    /// The earlier byte of a Hebrew letter is at its right edge even between two
    /// English words. A highlight on that letter must leave its neighbour alone.
    #[test]
    fn selection_follows_reading_order_inside_a_right_to_left_run() {
        let value = "abc אב end";
        let probe = TextProbe::default();
        let sentence = HostSentence::new("rtl")
            .host(&HostText::from_host(value))
            .link(0, 4..6)
            .probe(probe.clone())
            .selected(4..6, crate::theme::color(crate::theme::DARK.accent_fill));
        let (mut cx, window, _) = draw_real(linux_text_system(), || SelectionView(sentence, None));
        let letter = probe.link_boxes(0).unwrap()[0];
        let hit = |x| probe.selection_hit(point(x, letter.center().y)).unwrap();
        assert_eq!(hit(letter.right() - px(1.)).0, 4);
        assert_eq!(hit(letter.left() + px(1.)).0, 6);
        assert_eq!(hit(letter.left() - px(1.)).1, Some(6..8));
        cx.update_window(window, |_, window, _| {
            let color = crate::theme::color(crate::theme::DARK.accent_fill);
            assert!(
                crate::test_support::painted_boxes(window)
                    .iter()
                    .any(|b| b.fill == Some(color.into())
                        && covers_glyphs(b.bounds, letter.scale(window.scale_factor())))
            );
        })
        .unwrap();
    }

    /// The row cache, probe and actual title must agree after a cut. Only the title
    /// that fits gets its link, and the pane's ellipsis never contributes a byte.
    #[test]
    fn a_folded_title_reports_just_its_selectable_prefix() {
        for width in [90., PROBED_WIDTH] {
            let probe = TextProbe::default();
            let cut = Rc::new(Cell::new(None));
            let value = "run abc…defghijk";
            let sentence = HostSentence::new("title")
                .host(&HostText::from_host(value))
                .link(0, 0..3)
                .probe(probe.clone())
                .record_cut(cut.clone());
            let (_, _, nodes) = draw_real(linux_text_system(), || {
                SelectionView(sentence, Some(px(width)))
            });
            let (_, texts) = painted(&nodes, "title");
            let shown = painted_words(&texts[0].text);
            let fits = width == PROBED_WIDTH;
            let prefix = if fits {
                shown.as_str()
            } else {
                shown.strip_suffix('…').unwrap()
            };
            assert!(prefix.contains('…') && value.starts_with(prefix));
            assert_eq!(cut.get(), Some(prefix.len()));
            assert_eq!(probe.link_boxes(0).is_some(), fits);
            let last = probe.selection_point(prefix.len()).unwrap();
            assert_eq!(probe.selection_hit(last).unwrap().0, prefix.len());
            let after = point(last.x + px(4.), last.y);
            assert_eq!(probe.selection_hit(after).unwrap().1, None);
        }
    }

    /// A sentence with a link, in a box that can be aligned and cut off by the one around it.
    struct ProbedView {
        /// The sentence, with the link between brackets.
        text: &'static str,
        probe: TextProbe,
        align: TextAlign,
        /// How much of the box's left and right is cut off.
        cut: [f32; 2],
    }

    /// The box's width, with room for the first two words of its text and not the third.
    const PROBED_WIDTH: f32 = 160.;

    impl gpui::Render for ProbedView {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let link = self.text.find('[').unwrap()..self.text.find(']').unwrap() - 1;
            let sentence = HostSentence::new("probed")
                .host(&HostText::from_host(self.text.replace(['[', ']'], "")))
                .link(0, link)
                .probe(self.probe.clone());
            div()
                .font_family(assets::TERMINAL_FONT)
                .text_size(gpui::px(FLOW_SIZE))
                .line_height(gpui::px(FLOW_LINE))
                .child(
                    div()
                        .overflow_hidden()
                        .w(px(PROBED_WIDTH - self.cut[0] - self.cut[1]))
                        .child(
                            div()
                                .ml(px(-self.cut[0]))
                                .w(px(PROBED_WIDTH))
                                .text_align(self.align)
                                .child(sentence),
                        ),
                )
        }
    }

    /// Clicks are decided by what is under the pointer, and a table's columns can be centered, aligned right and
    /// panned half out of view. Specified, for a link that wraps, at each alignment: it is found at the middle of both
    /// its lines and not beside them, and it counts as wholly shown until one of its lines is cut off. The same goes
    /// for a link that runs into right-to-left text, whose end is drawn to the right of the words that follow it.
    #[test]
    fn a_probe_follows_alignment_and_clipping() {
        let probed = |text: &'static str, align: TextAlign, cut: [f32; 2]| {
            let probe = TextProbe::default();
            let drawn = probe.clone();
            draw_real(linux_text_system(), move || ProbedView {
                text,
                probe: drawn,
                align,
                cut,
            });
            probe
        };
        for align in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
            let text = "see [alpha bravocharlie] end";
            let probe = probed(text, align, [0., 0.]);
            let boxes = probe.0.borrow().as_ref().unwrap().link_boxes(0).unwrap();
            assert_eq!(boxes.len(), 2, "the premise: the link wraps: {boxes:?}");
            for part in &boxes {
                assert_eq!(probe.link_at(part.center()), Some(0), "{align:?}");
                let beside = point(part.left() - px(4.), part.center().y);
                assert_eq!(probe.link_at(beside), None, "{align:?}");
            }
            assert!(probe.shows_whole_link(0), "{align:?}");
            // Cut a little into the widest line from either side.
            let left = boxes.iter().map(|part| part.left()).min().unwrap();
            let right = boxes.iter().map(|part| part.right()).max().unwrap();
            let cuts = [f32::from(left), PROBED_WIDTH - f32::from(right)];
            assert!(
                probed(text, align, cuts).shows_whole_link(0),
                "{align:?} {cuts:?}"
            );
            let clipped = [[cuts[0] + 3., 0.], [0., cuts[1] + 3.]];
            for cut in clipped {
                assert!(!probed(text, align, cut).shows_whole_link(0), "{align:?}");
            }
        }
        let text = "[a/\u{5d0}\u{5d1}] \u{5d2}\u{5d3}";
        let probe = probed(text, TextAlign::Left, [0., 0.]);
        let (part, line) = {
            let probed = probe.0.borrow();
            let probed = probed.as_ref().unwrap();
            let line = probed.lines().unwrap().remove(0).bounds;
            (probed.link_boxes(0).unwrap().remove(0), line)
        };
        assert!(
            (part.right() - line.right()).abs() < px(0.5),
            "{part:?} {line:?}"
        );
        let cut = [0., PROBED_WIDTH - f32::from(part.right()) + 3.];
        assert!(!probed(text, TextAlign::Left, cut).shows_whole_link(0));

        // A drag into the clipped part of a cell must stop at the visible edge,
        // and a double click there mustn't find a hidden letter to expand.
        let clipped = probed("[abcdefghij]", TextAlign::Left, [25., 0.]);
        let hidden = clipped.selection_point(0).unwrap();
        assert!(hidden.x < px(0.));
        let (boundary, unit) = clipped.selection_hit(hidden).unwrap();
        assert!(boundary > 0 && unit.is_none());
        assert_eq!(
            boundary,
            clipped.selection_hit(point(px(0.), hidden.y)).unwrap().0
        );
    }

    /// Why this matters: a link the user clicks, or one an approval is judged by, has to be found where it is drawn, and
    /// both the hit test and the boxes read the wrapped rows from the layout. Rows of right-to-left text are put
    /// together again after shaping, so their glyphs could stand somewhere else than the layout says.
    ///
    /// Specified, for a file named in the middle of a Hebrew paragraph: it is on the second row, between the words read
    /// before and after it. It is found under the pointer from its left to its right edge, not beside it and not above
    /// it on the first row, and it counts as wholly shown.
    #[test]
    fn a_link_in_a_wrapped_right_to_left_paragraph_is_found_where_it_is_drawn() {
        let text = "נא לעדכן גם את כל הקובץ [src/a.rs] לפני סיום העבודה";
        let probe = TextProbe::default();
        let drawn = probe.clone();
        draw_real(linux_text_system(), move || ProbedView {
            text,
            probe: drawn,
            align: TextAlign::Left,
            cut: [0., 0.],
        });
        let (boxes, rows) = {
            let probed = probe.0.borrow();
            let probed = probed.as_ref().unwrap();
            let rows = probed.lines().unwrap();
            let rows: Vec<_> = rows.iter().map(|row| row.bounds).collect();
            (probed.link_boxes(0).unwrap(), rows)
        };
        assert_eq!(boxes.len(), 1, "on one row: {boxes:?}");
        let (link, row) = (boxes[0], rows[1]);
        assert_eq!(link.top(), row.top(), "the premise: on the second row");
        assert!(
            row.left() < link.left() - px(4.) && link.right() + px(4.) < row.right(),
            "the premise: between other words, {link:?} in {row:?}"
        );
        for x in [link.left() + px(1.), link.center().x, link.right() - px(1.)] {
            assert_eq!(probe.link_at(point(x, row.center().y)), Some(0));
            assert_eq!(probe.link_at(point(x, rows[0].center().y)), None);
        }
        for x in [link.left() - px(4.), link.right() + px(4.)] {
            assert_eq!(probe.link_at(point(x, row.center().y)), None);
        }
        assert!(probe.shows_whole_link(0));
    }

    /// Runs [`check_column_breaks`] on the Linux engine with only the bundled fonts.
    #[test]
    fn a_column_breaks_values_at_their_own_seams() {
        let (mut cx, window, _) = draw_real(linux_text_system(), || FlowView);
        check_column_breaks(&mut cx, window);
    }

    /// The isolates-draw-nothing check: an all-left-to-right sentence, with either kind of isolate, is as wide drawn as
    /// its words alone (within half a pixel, for kerning the isolate may interrupt), and every glyph the shaper made for
    /// an isolate rasterizes to nothing, so no box or other mark shows at a value's edges. The width comparison carries
    /// the check on both platforms: CoreText makes no glyph at an isolate and the Linux shaper turns it into a
    /// zero-width space, so the raster loop only guards against a future shaper drawing a visible mark there.
    fn check_isolates_draw_nothing(
        cx: &mut gpui::HeadlessAppContext,
        window: gpui::AnyWindowHandle,
        text_system: &dyn gpui::PlatformTextSystem,
    ) {
        for sentence in [
            mid_sentence_host("flow"),
            mid_sentence_host("flow").by_first_letter(),
        ] {
            let (text, _, _) = sentence.drawn();
            let drawn = shape(cx, window, &text);
            let words = shape(cx, window, &painted_words(&text));
            assert!(
                (f32::from(drawn.width) - f32::from(words.width)).abs() < 0.5,
                "the isolates take no width: {:?} drawn, {:?} without them",
                drawn.width,
                words.width
            );
            let isolates: Vec<usize> = text
                .char_indices()
                .filter(|(_, ch)| is_isolate(*ch))
                .map(|(at, _)| at)
                .collect();
            for run in &drawn.runs {
                for glyph in run
                    .glyphs
                    .iter()
                    .filter(|glyph| isolates.contains(&glyph.index))
                {
                    let bounds = text_system
                        .glyph_raster_bounds(&gpui::RenderGlyphParams {
                            font_id: run.font_id,
                            glyph_id: glyph.id,
                            font_size: gpui::px(FLOW_SIZE),
                            subpixel_variant: gpui::Point::default(),
                            scale_factor: 2.,
                            is_emoji: glyph.is_emoji,
                            subpixel_rendering: false,
                            dilation: 0,
                        })
                        .unwrap();
                    assert!(
                        bounds.size.width.0 == 0 || bounds.size.height.0 == 0,
                        "the isolate at byte {} draws a glyph {bounds:?}",
                        glyph.index
                    );
                }
            }
        }
    }

    /// Two right-to-left host values, three Hebrew letters each, with letters of their own so a check can tell where
    /// each was drawn.
    const ALEF: &str = "\u{5d0}\u{5d1}\u{5d2}";
    const DALET: &str = "\u{5d3}\u{5d4}\u{5d5}";

    /// Whether every glyph of `left` (its first occurrence) is drawn left of every glyph of `right`, with `text`
    /// shaped on one line in `window`.
    fn drawn_left_of(
        cx: &mut gpui::HeadlessAppContext,
        window: gpui::AnyWindowHandle,
        text: &str,
        left: &str,
        right: &str,
    ) -> bool {
        let line = shape(cx, window, text);
        let xs = |needle: &str| -> Vec<f32> {
            let at = text.find(needle).unwrap();
            line.runs
                .iter()
                .flat_map(|run| &run.glyphs)
                .filter(|glyph| (at..at + needle.len()).contains(&glyph.index))
                .map(|glyph| f32::from(glyph.position.x))
                .collect()
        };
        let (left, right) = (xs(left), xs(right));
        assert!(
            !left.is_empty() && !right.is_empty(),
            "nothing shaped in {text:?}"
        );
        left.iter().all(|l| right.iter().all(|r| l < r))
    }

    /// The isolation check, on drawn strings shaped in `window`. Three sentences, each with a premise that the threat
    /// is real on this shaper, checked first:
    ///
    /// - "At «אבג», «דהו».": the first value is drawn left of the second. Premise: in one plain string with no
    ///   isolates, the second is drawn left of the first.
    /// - "«אבג» asks first.": the value is drawn left of the app's words. Premise: in a plain string, a leading value
    ///   turns the line right-to-left and is drawn right of them.
    /// - "At «אבג abc».": inside the value, `abc` is drawn right of the Hebrew, which only a left-to-right isolate
    ///   gives, as the old app's `dir="ltr"` spans did. Premise: inside a right-to-left isolate, `abc` is drawn left.
    fn check_isolation(cx: &mut gpui::HeadlessAppContext, window: gpui::AnyWindowHandle) {
        let (alef, dalet) = (HostText::from_host(ALEF), HostText::from_host(DALET));
        let mixed = format!("{ALEF} abc");
        let pair = HostSentence::new("pair")
            .text("At ")
            .host(&alef)
            .text(", ")
            .host(&dalet)
            .text(".");
        let lead = HostSentence::new("lead").host(&alef).text(" asks first.");
        let inner = HostSentence::new("inner")
            .text("At ")
            .host(&HostText::from_host(mixed.as_str()))
            .text(".");
        for (sentence, plain, first, second) in [
            (pair, format!("At {ALEF}, {DALET}."), ALEF, DALET),
            (lead, format!("{ALEF} asks first."), ALEF, "asks"),
            (inner, format!("At \u{2067}{mixed}{PDI}."), ALEF, "abc"),
        ] {
            assert!(
                drawn_left_of(cx, window, &plain, second, first),
                "premise: the shaper reorders {plain:?}"
            );
            let (drawn, _, _) = sentence.drawn();
            assert!(
                drawn_left_of(cx, window, &drawn, first, second),
                "{first:?} is drawn left of {second:?} in {drawn:?}"
            );
        }
    }

    /// The own-direction check, on drawn strings shaped in `window`. "Delete src and not docs" in Hebrew, read from the
    /// right as such a line is, says so only while `docs` is drawn left of `src`. Specified: a sentence whose value goes
    /// by its first letter ([`HostSentence::by_first_letter`]) draws the two names in that order, as the value alone
    /// does, and keeps the app's words after it on its right; a value that starts with a Latin word runs left to right.
    /// Premise: in the plain left-to-right isolate the names trade places.
    fn check_own_direction(cx: &mut gpui::HeadlessAppContext, window: gpui::AnyWindowHandle) {
        let sentence = |value: &str| {
            HostSentence::new("own")
                .host(&HostText::from_host(value))
                .text(" asks")
        };
        let hebrew = "מחק את src ולא את docs";
        let (forced, _, _) = sentence(hebrew).drawn();
        assert!(
            drawn_left_of(cx, window, &forced, "src", "docs"),
            "premise: left to right swaps the names in {forced:?}"
        );
        assert!(
            drawn_left_of(cx, window, hebrew, "docs", "src"),
            "premise: alone, the value runs right to left"
        );
        let (own, _, _) = sentence(hebrew).by_first_letter().drawn();
        assert!(drawn_left_of(cx, window, &own, "docs", "src"), "{own:?}");
        assert!(drawn_left_of(cx, window, &own, "src", "asks"), "{own:?}");

        let (latin, _, _) = sentence("Delete אבג now").by_first_letter().drawn();
        assert!(
            drawn_left_of(cx, window, &latin, "Delete", "now"),
            "{latin:?}"
        );
    }

    /// Why this matters: a sentence laid out as one element per part could only wrap whole parts, so in a narrow place
    /// (the sidebar row's question, a dialog summary) it broke early at the host value and started the next line on
    /// the space after it. The old app's inline text broke between words, and that is the behavior being ported.
    ///
    /// Specification: laid out with the Linux engine, [`check_flow`] and [`check_break_before_value`] hold.
    #[test]
    fn a_sentence_wraps_between_words_not_at_its_parts() {
        let (mut cx, window, nodes) = draw_real(linux_text_system(), || FlowView);
        check_flow(&mut cx, window, &nodes);
        check_break_before_value(&mut cx, window);
    }

    /// Why this matters: a sentence is one text element, and GPUI runs the bidirectional algorithm over a whole text
    /// element, across its runs, so the escape table alone does not keep a right-to-left host value from reordering
    /// the app's words around it. The isolates do, and they must draw as nothing.
    ///
    /// Specification: with the Linux engine, [`check_isolation`], [`check_own_direction`] and
    /// [`check_isolates_draw_nothing`] hold.
    #[test]
    fn a_right_to_left_host_part_reorders_only_within_its_isolate() {
        let text_system = linux_text_system();
        let (mut cx, window, _) = draw_real(text_system.clone(), || FlowView);
        check_isolation(&mut cx, window);
        check_own_direction(&mut cx, window);
        check_isolates_draw_nothing(&mut cx, window, &*text_system);
    }

    /// One long line in each right-to-left script, with the digits and punctuation of ordinary prose, and one that names
    /// files, as messages to a coding agent do.
    const RIGHT_TO_LEFT: [(&str, &str); 3] = [
        (
            "hebrew",
            "נא לעדכן את כל 12 הקבצים בתיקייה, להריץ את הבדיקות ולמחוק את הגרסאות הישנות לפני סיום העבודה.",
        ),
        (
            "arabic",
            "يرجى تحديث جميع الملفات في المجلد (12 ملفا) وتشغيل الاختبارات ثم حذف النسخ القديمة قبل نهاية العمل.",
        ),
        (
            "mixed",
            "מחק את src/old.rs ולא את docs/old.md, הרץ את cargo test ועדכן את README.md לפני סיום העבודה.",
        ),
    ];

    /// The width [`RightToLeftView`] draws at: a small part of each line, so it has to wrap several times.
    const NARROW_BOX: gpui::Pixels = px(200.);

    /// Draws each [`RIGHT_TO_LEFT`] line as a sentence of its own in a narrow box, as an approval card draws a value
    /// that can wrap: under its id left to right, as a command is, and under its id and `-prose` by its first letter.
    struct RightToLeftView;

    impl gpui::Render for RightToLeftView {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .font_family(assets::UI_FONT)
                .text_size(gpui::px(FLOW_SIZE))
                .line_height(gpui::px(FLOW_LINE))
                .children(RIGHT_TO_LEFT.map(|(id, line)| {
                    let value = HostText::from_host(line);
                    div()
                        .w(NARROW_BOX)
                        .child(HostSentence::new(id).host(&value))
                        .child(
                            HostSentence::new(format!("{id}-prose"))
                                .host(&value)
                                .by_first_letter(),
                        )
                }))
        }
    }

    /// Where a box `width` wide draws each glyph of `text`: its row, and its left and right edge from the box's left
    /// edge. This crate can't read a painted frame's glyphs, so it places the shaper's as GPUI does when it paints a
    /// wrapped line (`paint_line` in `vendor/gpui/src/text_system/line.rs`): each row starts at the box's left edge with
    /// the glyph it breaks at, and the others keep their distance from that one.
    fn placed(
        cx: &mut gpui::HeadlessAppContext,
        window: gpui::AnyWindowHandle,
        text: &SharedString,
        width: gpui::Pixels,
    ) -> Vec<(usize, gpui::Pixels, gpui::Pixels)> {
        let line = wrapped(cx, window, text, width);
        let layout = &line.unwrapped_layout;
        let mut breaks = line.wrap_boundaries().iter().peekable();
        let (mut row, mut start) = (0, px(0.));
        let mut glyphs: Vec<(usize, gpui::Pixels, gpui::Pixels)> = Vec::new();
        for (run_ix, run) in layout.runs.iter().enumerate() {
            for (glyph_ix, glyph) in run.glyphs.iter().enumerate() {
                if breaks
                    .next_if(|at| (at.run_ix, at.glyph_ix) == (run_ix, glyph_ix))
                    .is_some()
                {
                    row += 1;
                    start = glyph.position.x;
                }
                glyphs.push((row, glyph.position.x, start));
            }
        }
        // A glyph ends where its neighbor to the right starts, whichever way the shaper lists them.
        let mut edges: Vec<gpui::Pixels> = glyphs.iter().map(|(_, x, _)| *x).collect();
        edges.push(layout.width);
        edges.sort_by(|a, b| a.partial_cmp(b).expect("a position is a number"));
        glyphs
            .into_iter()
            .map(|(row, x, start)| {
                let end = edges.iter().find(|edge| **edge > x).copied().unwrap_or(x);
                (row, x - start, end - start)
            })
            .collect()
    }

    /// The reading-order check, on [`RIGHT_TO_LEFT`]'s lines shaped in `window` and wrapped at [`NARROW_BOX`]. Specified,
    /// for each line drawn alone, as a sentence of its own with either kind of isolate, and with the app's words around
    /// it: it takes several rows, and everything on one row comes before everything on the next in the text.
    fn check_reading_order(cx: &mut gpui::HeadlessAppContext, window: gpui::AnyWindowHandle) {
        for (id, line) in RIGHT_TO_LEFT {
            let value = HostText::from_host(line);
            let whole = HostSentence::new(id).host(&value);
            let among_words = HostSentence::new(id)
                .text("The agent build-box runs says ")
                .host(&value)
                .text(" and waits for you.");
            let texts = [
                SharedString::from(line),
                whole.clone().by_first_letter().drawn_text(),
                whole.drawn_text(),
                among_words.drawn_text(),
            ];
            for text in texts {
                let wrapped = wrapped(cx, window, &text, NARROW_BOX);
                let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
                for (run_ix, run) in wrapped.runs().iter().enumerate() {
                    for (glyph_ix, glyph) in run.glyphs.iter().enumerate() {
                        if (wrapped.wrap_boundaries().iter())
                            .any(|at| (at.run_ix, at.glyph_ix) == (run_ix, glyph_ix))
                        {
                            rows.push(Vec::new());
                        }
                        rows.last_mut().unwrap().push(glyph.index);
                    }
                }
                assert!(rows.len() > 2, "premise: {text:?} wraps: {rows:?}");
                for pair in rows.windows(2) {
                    assert!(
                        pair[0].iter().max() < pair[1].iter().min(),
                        "{text:?} is out of order: {pair:?}"
                    );
                }
            }
        }
    }

    /// Why this matters: GPUI wraps a line after the shaper has put its words in drawing order, and used to cut it from
    /// the left. A Hebrew or Arabic reply then had its end on the first row and its beginning on the last (R-V21EK).
    ///
    /// Specification: with the Linux engine, [`check_reading_order`] holds.
    #[test]
    fn wrapped_right_to_left_rows_stand_in_reading_order() {
        let (mut cx, window, _) = draw_real(linux_text_system(), || FlowView);
        check_reading_order(&mut cx, window);
    }

    /// Why this matters: an approval asks the user to allow what the card shows. On Linux a wrapped line that starts in
    /// Hebrew or Arabic was drawn almost entirely outside its box, where no scrolling reaches it: the shaper lists such
    /// a line's glyphs from the right, and GPUI's wrapping expected them from the left (R-V21EK).
    ///
    /// Specified, with the Linux engine, for one long line in each script and one that names files, in a 200-pixel box:
    /// every glyph lies inside the box, whether the line is drawn alone or as a sentence of its own with either kind of
    /// isolate. As a sentence it is as tall as its wrapped rows, and there is more than one.
    #[test]
    fn a_wrapped_right_to_left_value_stays_inside_its_box() {
        let (mut cx, window, nodes) = draw_real(linux_text_system(), || RightToLeftView);
        let outside = |glyphs: &[(usize, gpui::Pixels, gpui::Pixels)]| {
            glyphs
                .iter()
                .filter(|(_, left, right)| *left < px(-0.5) || *right > NARROW_BOX + px(0.5))
                .count()
        };
        for (id, line) in RIGHT_TO_LEFT {
            let alone = placed(&mut cx, window, &SharedString::from(line), NARROW_BOX);
            assert_eq!(outside(&alone), 0, "{id} alone leaves the box: {alone:?}");
            for id in [id.to_owned(), format!("{id}-prose")] {
                let (_, texts) = painted(&nodes, &id);
                assert_eq!(texts.len(), 1, "{id} paints one text: {texts:?}");
                assert_eq!(texts[0].bounds.size.width, NARROW_BOX, "premise: {id}");
                let glyphs = placed(&mut cx, window, &texts[0].text, NARROW_BOX);
                let rows = glyphs.last().map_or(0, |(row, ..)| row + 1);
                assert!(rows > 1, "{id} wraps");
                assert_eq!(
                    f32::from(texts[0].bounds.size.height),
                    rows as f32 * FLOW_LINE,
                    "{id} is drawn as tall as its rows"
                );
                assert_eq!(outside(&glyphs), 0, "{id} leaves the box: {glyphs:?}");
            }
        }
    }

    /// Why this matters: on macOS GPUI shapes a whole line as one CoreText line, so a sentence keeps right-to-left
    /// values to themselves only if CoreText honors the isolates, draws them as nothing, and leaves GPUI a glyph to
    /// break before. The Linux engine's tests prove none of that for a Mac, where the maintainer runs Farhelm.
    ///
    /// Specification: with macOS's own text system and the bundled fonts, [`check_flow`],
    /// [`check_break_before_value`], [`check_isolation`], [`check_own_direction`], [`check_isolates_draw_nothing`] and
    /// [`check_reading_order`] hold.
    #[cfg(target_os = "macos")]
    #[test]
    fn on_macos_core_text_keeps_a_sentence_flowing_and_its_host_parts_isolated() {
        let text_system: Arc<dyn gpui::PlatformTextSystem> =
            Arc::new(gpui_apple::AppleTextSystem::new());
        let (mut cx, window, nodes) = draw_real(text_system.clone(), || FlowView);
        check_flow(&mut cx, window, &nodes);
        check_break_before_value(&mut cx, window);
        check_isolation(&mut cx, window);
        check_own_direction(&mut cx, window);
        check_isolates_draw_nothing(&mut cx, window, &*text_system);
        check_column_breaks(&mut cx, window);
        check_reading_order(&mut cx, window);
    }

    /// Why this matters: the quick switcher marks the characters a search matched in host values, and the marks are
    /// the only part of the value drawn differently, so they must cover exactly the matched characters.
    ///
    /// Specification: in a plain value, marked char indices become the byte ranges of those characters, in order, with
    /// neighbours joined, duplicates ignored and indices past the end dropped.
    #[test]
    fn marks_in_a_plain_value_cover_exactly_the_matched_characters() {
        let shown = HostText::from_host("api-refactor").presentation();
        assert_eq!(
            mark_ranges(&shown, vec![4, 0, 1, 1, 5, 99]),
            vec![0..2, 4..6]
        );
    }

    /// Why this matters: an escape such as `<U+202E>` is how a hidden character is shown; drawing part of it marked
    /// would split it visually and make a matcher's hit on the notation's letters look like a hit on the value.
    ///
    /// Specification: the matcher is handed the escaped spelling; in a value whose presentation holds escapes
    /// (including the escape of a literal `<U+` the host typed), indices inside an escape are dropped and indices around
    /// it are kept, at their byte positions.
    #[test]
    fn a_mark_never_splits_an_escape() {
        let mut handed = String::new();
        let _ = marked(
            &HostText::from_host("a\u{202E}b"),
            |shown| {
                handed = shown.to_owned();
                Vec::new()
            },
            HighlightStyle::default(),
        );
        assert_eq!(
            handed, "a<U+202E>b",
            "the matcher was handed the escaped spelling"
        );
        let shown = HostText::from_host("a\u{202E}b").presentation();
        assert_eq!(mark_ranges(&shown, (0..10).collect()), vec![0..1, 9..10]);
        let literal = HostText::from_host("<U+202E>").presentation();
        assert_eq!(literal.as_ref(), "<U+003C>U+202E>");
        assert_eq!(
            mark_ranges(&literal, (0..15).collect()),
            vec![8..15],
            "only the host's own letters after the escaped `<` are markable"
        );
    }

    /// Draws one marked right-to-left value beside the app's words, as a switcher row would.
    struct MarkedView;

    impl gpui::Render for MarkedView {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .id("row")
                .role(Role::Label)
                .aria_label("Open")
                .flex()
                .child("Open ")
                .child(marked(
                    &HostText::from_host("\u{5e9}\u{5dc}\u{5d5}\u{5dd}"),
                    |_| vec![1, 2],
                    HighlightStyle {
                        font_weight: Some(gpui::FontWeight::SEMIBOLD),
                        ..HighlightStyle::default()
                    },
                ))
        }
    }

    /// Why this matters: right-to-left letters in a host value must reorder only within that value (R-V21EK), which
    /// holds while the value is its own text element; and a mark's range must fall on character boundaries of
    /// multi-byte text, or drawing it fails.
    ///
    /// Specification: in a right-to-left value of two-byte letters, char indices map to two-byte ranges; drawn beside
    /// the app's words with two letters marked at a heavier weight, the value is painted as one whole line of its own,
    /// never as pieces split at the marks, and adds no node with a role or a name of its own.
    #[gpui::test]
    fn a_marked_right_to_left_value_stays_one_isolated_element(cx: &mut gpui::TestAppContext) {
        let value = "\u{5e9}\u{5dc}\u{5d5}\u{5dd}";
        let shown = HostText::from_host(value).presentation();
        assert_eq!(mark_ranges(&shown, vec![1, 2]), vec![2..6]);
        crate::test_support::install(cx);
        let (_, cx) = cx.add_window_view(|_, _| MarkedView);
        let nodes = crate::test_support::frame(cx);
        let row = nodes
            .iter()
            .position(|node| node.element_id.as_deref() == Some("row"))
            .expect("the row was drawn");
        let inside = |mut index: usize| loop {
            match nodes[index].parent {
                Some(parent) if parent == row => return true,
                Some(parent) => index = parent,
                None => return false,
            }
        };
        let painted: Vec<String> = (0..nodes.len())
            .filter(|&index| inside(index))
            .flat_map(|index| nodes[index].texts.iter().map(|text| text.text.to_string()))
            .filter(|text| text.chars().any(|ch| value.contains(ch)))
            .collect();
        assert_eq!(
            painted,
            vec![value.to_string()],
            "the value was painted whole, as one line"
        );
        assert!(
            (0..nodes.len())
                .filter(|&index| inside(index))
                .all(|index| nodes[index].role.is_none() && nodes[index].label.is_none()),
            "the marked value adds no node with a role or name of its own"
        );
    }

    /// The GUI and agent must agree about which entry conflicts. A literal
    /// escape names a different installation, even beside right-to-left text.
    #[test]
    fn duplicate_refusals_spell_the_id_once_and_isolate_each_value() {
        use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};
        let mut dup = DuplicateIdentityRefusal {
            surface: DuplicateIdentitySurface::HostAction {
                host_name: "Build box".into(),
            },
            identity: "prod 1".into(),
            holder_name: Some("Local (this machine)".into()),
        };
        let sentence = duplicate_identity_sentence("duplicate", &dup);
        assert_eq!(
            sentence.accessible_name().as_ref(),
            r#"Request refused, so nothing was queued. "Build box" reported Farhelm ID "prod<U+0020>1", which matches the ID of "Local (this machine)". Resolve the conflict in the Hosts panel in the main window."#
        );
        dup.holder_name = None;
        assert!(
            duplicate_identity_sentence("unknown", &dup)
                .accessible_name()
                .contains("which matched another entry's ID.")
        );
        dup.identity = "prod<U+0020>1".into();
        dup.holder_name = Some("אב\nג".into());
        let drawn = duplicate_identity_sentence("literal", &dup).drawn_text();
        for value in ["Build box", "prod<U+003C>U+0020>1", "אב<U+000A>ג"] {
            assert!(
                drawn.contains(&format!("\u{2066}{value}\u{2069}")),
                "{drawn}"
            );
        }
    }

    /// Why this matters: an identity is shown so the user can tell two of them apart (an install that now reports a
    /// different id, the session that asked for an approval), which only works if no two identities look alike and the
    /// ordinary ones (UUIDs, domain names, addresses) still read as themselves.
    ///
    /// Specification: printable ASCII other than `<`, `(` and `)` is shown as itself; each of those three, a space, a
    /// non-ASCII letter, a variation selector and a control character is shown as `<U+XXXX>`; the empty identity is
    /// `(empty)`, which a host's literal `(empty)` cannot imitate; and the raw value keeps the host's bytes.
    #[test]
    fn an_identity_spells_everything_but_plain_ascii() {
        for (raw, shown) in [
            (
                "7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d",
                "7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d",
            ),
            ("build-1.example.com:22", "build-1.example.com:22"),
            ("!~", "!~"),
            ("<U+0020>", "<U+003C>U+0020>"),
            ("a(b)", "a<U+0028>b<U+0029>"),
            ("a b", "a<U+0020>b"),
            ("caf\u{e9}", "caf<U+00E9>"),
            ("\u{2764}\u{FE0F}", "<U+2764><U+FE0F>"),
            ("a\u{1b}", "a<U+001B>"),
            ("", "(empty)"),
            ("(empty)", "<U+0028>empty<U+0029>"),
        ] {
            let text = HostText::identity(raw);
            assert_eq!(text.presentation().as_ref(), shown, "identity {raw:?}");
            assert_eq!(text.raw(), raw);
        }
    }

    /// Why this matters: the approval card's From line has room for only the ends of the asking session's id (R-3PVQA),
    /// and a cut through an escape would show something that is the literal spelling of a different id. Ported from the
    /// old app's `requester_abbreviation_preserves_identity_tokens_and_bare_suffix`.
    ///
    /// Specification: one entry prefix is dropped and the bare id is shown in the identity spelling, whole when 16
    /// shown characters or fewer, otherwise as about its first 8 and last 4 around `…` with escapes at a cut kept whole;
    /// a value whose kept ends meet is shown whole, with no `…`; a bare id that looks like a full reference keeps its
    /// look-alike prefix; a value that is not a reference is shortened whole. The raw value stays the whole reference,
    /// and a sentence holding the part, like `Debug`, names it by the identity spelling of the whole reference.
    #[test]
    fn an_abbreviated_identity_keeps_escapes_whole_and_the_bare_suffix() {
        const ENTRY: &str = "7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d";
        let reference = |bare: &str| {
            farhelm_proto::SessionRef::new(ENTRY, bare)
                .unwrap()
                .to_string()
        };
        let nested = reference("x");
        for (raw, shown) in [
            (reference("short"), "short"),
            // The cutoff: 16 shown characters are kept whole, 17 are shortened.
            (reference("1234567890abcdef"), "1234567890abcdef"),
            (reference("1234567890abcdefg"), "12345678…defg"),
            (reference("1234567890abcdefghijkl"), "12345678…ijkl"),
            (
                reference("1234567\u{200b}middle\u{202e}"),
                "1234567<U+200B>…<U+202E>",
            ),
            (reference("<U+200B>middle-long-enough"), "<U+003C>…ough"),
            // Two escapes and a letter: past 16 shown characters, but the head and tail meet with nothing between them,
            // so it is shown whole rather than with an ellipsis that hides nothing.
            (reference("\u{200b}\u{200c}a"), "<U+200B><U+200C>a"),
            (reference(&nested), "7f8c2b1e…6d:x"),
            ("1234567890abcdefghijkl".to_string(), "12345678…ijkl"),
        ] {
            let text = HostText::identity_abbreviated(raw.as_str());
            assert_eq!(
                text.presentation().as_ref(),
                shown,
                "abbreviation of {raw:?}"
            );
            assert_eq!(text.raw(), raw, "the raw value keeps the entry prefix");
        }
        let id = HostText::identity_abbreviated(reference("1234567\u{200b}middle\u{202e}"));
        assert_eq!(
            HostSentence::new("from")
                .text("ID ")
                .mono(&id)
                .accessible_name()
                .as_ref(),
            "ID 7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:1234567<U+200B>middle<U+202E>"
        );
        assert_eq!(
            format!("{id:?}"),
            "HostText(\"7f8c2b1e-6d0e-4c51-9a8e-1e2f3a4b5c6d:1234567<U+200B>middle<U+202E>\")"
        );
    }

    /// Why this matters: equality decides whether something drawn must be redrawn or refreshed (the layer manager
    /// refreshes a hovered control's kept help only when the new help is unequal), so two spellings of one raw value
    /// that draw differently, or are named differently, must not compare equal, or the stale one stays.
    ///
    /// Specification: one raw value taken as ordinary text, as an identity and as an abbreviated identity, where each
    /// draws differently, gives three unequal values, which still hash equal (hashing uses the raw value alone); a
    /// value that an abbreviation draws exactly as ordinary text does but names differently (`12345678…ijkl`, whose
    /// `…` the identity spelling escapes) is unequal to it; values that draw and are named alike (an identity short
    /// enough to be shown whole, and its abbreviation) are equal.
    #[test]
    fn spellings_of_one_value_that_differ_are_different_values() {
        use std::hash::BuildHasher as _;

        let raw = "1234567890 abcdefghijkl";
        let plain = HostText::from_host(raw);
        let identity = HostText::identity(raw);
        let abbreviated = HostText::identity_abbreviated(raw);
        assert_eq!(plain.presentation().as_ref(), raw, "premise");
        assert_eq!(
            identity.presentation().as_ref(),
            "1234567890<U+0020>abcdefghijkl",
            "premise"
        );
        assert_eq!(
            abbreviated.presentation().as_ref(),
            "12345678…ijkl",
            "premise"
        );
        assert_ne!(plain, identity);
        assert_ne!(plain, abbreviated);
        assert_ne!(identity, abbreviated);
        let hasher = std::collections::hash_map::RandomState::new();
        assert_eq!(hasher.hash_one(&plain), hasher.hash_one(&identity));
        assert_eq!(hasher.hash_one(&identity), hasher.hash_one(&abbreviated));

        let drawn_alike = "12345678…ijkl";
        let plain = HostText::from_host(drawn_alike);
        let abbreviated = HostText::identity_abbreviated(drawn_alike);
        assert_eq!(plain.presentation(), abbreviated.presentation(), "premise");
        assert_eq!(
            abbreviated.accessible().as_ref(),
            "12345678<U+2026>ijkl",
            "premise"
        );
        assert_ne!(plain, abbreviated);

        let short = HostText::identity("a b");
        let short_abbreviated = HostText::identity_abbreviated("a b");
        assert_eq!(short, short_abbreviated);
    }

    /// Why this matters: equality decides whether a pushed change touched a value (a draft, a selection), and two host
    /// values that differ only by a hidden character are exactly the ones that must not be treated as the same.
    ///
    /// Specification: a value and its look-alike with a zero-width space are different values, and a value equals
    /// itself. Equality compares the raw bytes and both spellings (the `PartialEq` impl), and this test cannot tell
    /// which of them decided: escaping is injective (every `<U+` in a presentation is an escape, so it decodes back to
    /// one raw value), so no pair of ordinary values differs in one and not the other. It pins the outcome, not the
    /// mechanism.
    #[test]
    fn look_alike_values_are_different_values() {
        assert_ne!(
            HostText::from_host("paypal"),
            HostText::from_host("pay\u{200B}pal")
        );
        assert_eq!(HostText::from_host("paypal"), HostText::from_host("paypal"));
    }

    /// Why this matters: a transcript row names itself with its whole title and then draws that title, cut to fit. If the
    /// cut title were a label too, a screen reader would read it twice, once whole and once as part of the row; and where
    /// nothing else names it, dropping the label would leave it silent.
    ///
    /// Specified: a title too wide for its room is drawn shortened either way. Named by its parent, it exposes no role,
    /// name or value. Otherwise it is a label whose value is the whole title.
    #[gpui::test]
    fn a_shortened_title_is_a_label_only_when_no_parent_names_it(cx: &mut gpui::TestAppContext) {
        const TITLE: &str = "a title far too long for the room it is given";
        let cx = crate::test_support::open(cx, |window, _| {
            let title = |id: &'static str| HostSentence::new(id).text(TITLE);
            let (room, size) = (px(80.), px(13.));
            gpui::div()
                .child(title("alone").folded_title(room, size, window))
                .child(
                    title("named")
                        .named_by_parent()
                        .folded_title(room, size, window),
                )
                .into_any_element()
        });
        let nodes = crate::test_support::frame(cx);
        let exposed = |id: &str| {
            let node = nodes
                .iter()
                .find(|node| node.element_id.as_deref() == Some(id))
                .unwrap_or_else(|| panic!("{id} was not drawn"));
            let painted = crate::session_list::tests::texts_within(&nodes, id);
            assert!(
                painted.iter().any(|line| line.text.ends_with('…')),
                "the premise: {id} is drawn shortened: {painted:?}"
            );
            (node.role, node.label.as_deref(), node.value.as_deref())
        };
        assert_eq!(
            exposed("alone"),
            (Some(Role::Label), Some(TITLE), Some(TITLE))
        );
        assert_eq!(exposed("named"), (None, None, None));
    }

    /// Why this matters: tables often have no title over their first column, and a name read as ", Before, After" or
    /// "Table: " sounds like something is missing.
    ///
    /// Specified: a name for several sentences lists the ones that say something, after what the control is called. It
    /// has no stray comma or colon when some or all of them are empty.
    #[test]
    fn a_name_for_all_leaves_empty_ones_out() {
        let name = |kind, names: &[&'static str]| {
            let names: Vec<SharedString> = names.iter().map(|name| (*name).into()).collect();
            HostSentence::name_for_all(kind, &names)
        };
        assert_eq!(name("Table", &["Date", "Plan"]), "Table: Date, Plan");
        assert_eq!(
            name("Table", &["", "Before", "After"]),
            "Table: Before, After"
        );
        assert_eq!(name("", &["", "Before", "", "After"]), "Before, After");
        assert_eq!(name("Table", &["", ""]), "Table");
        assert_eq!(name("", &[""]), "");
    }
}
