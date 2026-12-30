//! A form an agent is waiting on, as the user fills it in: a pure model with no GPUI in it.
//!
//! The view draws a [`Form`] in the question dock and turns keys and clicks into calls on it. What the user has entered
//! lives here until they submit, and nothing here sends anything: [`Form::submits`] says which screens submit and
//! [`Form::submit`] what goes out, and the view decides whether the key or click behind it may go through (R-K1HWE).
//!
//! ## Nothing about the form is guessed
//!
//! The protocol gives fields in an order and says nothing about how two of them relate (R-K9N6P). An optional text field
//! titled "Other" after a choice is drawn beside it because the two fit on one screen, whatever they are called and
//! whichever comes first, and both values go out if both are filled in. The screen says so
//! ([`Form::sends_both`]), since a user could take the text for a replacement of the choice.
//! A choice that itself allows a write-in, on the other hand, has one answer. Typing replaces the selection and
//! picking an option replaces the text. No field name or label participates in that decision.
//!
//! ## No answer, and answers that look like none
//!
//! A field without an answer is left out of the submission, which is not the same as an empty text, an empty selection,
//! `false` or zero. Yes and No are therefore two rows with neither chosen to start with. An emptied text field and a
//! selection toggled down to nothing count as no answer, because that is what a user who clears one means. The
//! exception is a field whose declared default is itself empty: there the empty answer is what the agent proposed, and it
//! stays until the user skips the field.
//!
//! ## Who judges an answer
//!
//! The shared checks in `farhelm_proto` judge every typed value and the form as a whole, here and again at the
//! supervisor. This module trims numbers and formatted text, parses numbers and checks the size of the message,
//! which the protocol bounds apart from the form.

use farhelm_proto::direct_agent::{
    QuestionAnswer, QuestionContentProblem, QuestionField, QuestionFieldKind, QuestionOption,
    QuestionProblem, QuestionRequest, QuestionValue, question_response_fits,
};

/// What the user is looking at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    /// Filling in the current step.
    Fill,
    /// Reading the whole batch before it goes out.
    Review,
}

/// Why the answers cannot go out as they stand, in words for the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Problem(pub(super) String);

/// What became of an answer that didn't settle the question. Kept with the form, since the user can be in another
/// session when it is learned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Said {
    /// The supervisor's reason for not taking it, in its words.
    Refused(String),
    /// A reconnect found the form still waiting, so the answer never arrived.
    NotTaken,
}

/// What is entered for one field.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Entered {
    /// The chosen rows, in the field's order. At most one for a single choice and for yes or no.
    Rows(Vec<usize>),
    /// What the text box holds, including a write-in replacing a listed choice.
    Typed(String),
}

/// One field's answer in the making.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    entered: Entered,
    /// The field's own default is an empty answer and the user has not turned it down, so nothing entered still means
    /// that answer.
    empty_answers: bool,
    /// The user tried to go on with the field as it was, so whatever is wrong with it shows now. Before that a
    /// half-typed address would be called wrong while it is being typed.
    attempted: bool,
}

/// One row a choice offers.
pub(super) struct Choice<'a> {
    pub(super) label: Label<'a>,
    pub(super) description: Option<&'a str>,
    pub(super) chosen: bool,
}

/// Whose words a row's label is. The agent's are drawn escaped, apart from Farhelm's own (R-TVR0D).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Label<'a> {
    Agent(&'a str),
    App(&'static str),
}

/// The words of a yes-or-no field's two rows, `true` first.
const YES_NO: [&str; 2] = ["Yes", "No"];

/// A waiting form and what the user has entered so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Form {
    request: QuestionRequest,
    /// One per field, in the form's order.
    entries: Vec<Entry>,
    stage: Stage,
    /// The field on screen, for a form that shows one at a time.
    step: usize,
    /// The row the arrow keys are on, in the screen's choice.
    cursor: usize,
    /// The step was opened from the review, which is where finishing it goes back to.
    editing: bool,
}

impl Form {
    /// A form as it arrives: the agent's declared defaults filled in, visible and not yet sent.
    pub(super) fn new(request: QuestionRequest) -> Self {
        let entries = request.fields.iter().map(Entry::declared).collect();
        let mut form = Self {
            request,
            entries,
            stage: Stage::Fill,
            step: 0,
            cursor: 0,
            editing: false,
        };
        form.rest_cursor();
        form
    }

    /// Quit and Stop turn can lose even an invalid half-typed number. Compare the raw answers with
    /// what the agent supplied, ignoring navigation, validation and untouched suggestions.
    pub(crate) fn has_input(&self) -> bool {
        (0..self.len()).any(|index| self.has_input_at(index))
    }

    /// A selection counts even when there is no writing to lose.
    pub(super) fn has_input_at(&self, index: usize) -> bool {
        let entered = &self.entries[index].entered;
        let nonempty = match entered {
            Entered::Rows(rows) => !rows.is_empty(),
            Entered::Typed(text) => !text.is_empty(),
        };
        nonempty && *entered != Entry::declared(self.field(index)).entered
    }

    pub(crate) fn request(&self) -> &QuestionRequest {
        &self.request
    }

    /// Whether `other` is this very form, so what was entered here still belongs to it. The ID alone is not enough:
    /// after lost output a supervisor can give it to another form ([`QuestionRequest::request_id`]). When it was asked is
    /// left out, since a reconnect can lose that without changing the question.
    pub(crate) fn is_for(&self, other: &QuestionRequest) -> bool {
        // Exhaustive, so a new part of a form has to be judged here too.
        let QuestionRequest {
            blocking,
            consequential,
            submit_only,
            request_id,
            message,
            title,
            description,
            fields,
            tool_call,
            requested_at_ms: _,
        } = &self.request;
        *request_id == other.request_id
            && *blocking == other.blocking
            && *consequential == other.consequential
            && *submit_only == other.submit_only
            && *message == other.message
            && *title == other.title
            && *description == other.description
            && *fields == other.fields
            && *tool_call == other.tool_call
    }

    pub(super) fn stage(&self) -> Stage {
        self.stage
    }

    pub(super) fn step(&self) -> usize {
        self.step
    }

    pub(super) fn cursor(&self) -> usize {
        self.cursor
    }

    /// Whether the step on screen was opened from the review.
    pub(super) fn editing(&self) -> bool {
        self.editing
    }

    pub(super) fn field(&self, index: usize) -> &QuestionField {
        &self.request.fields[index]
    }

    pub(super) fn len(&self) -> usize {
        self.request.fields.len()
    }

    /// Whether the whole form fits on one screen and needs no review. A text field with a format is a question
    /// of its own and gets a step.
    pub(super) fn single_screen(&self) -> bool {
        // A consequential answer always has its own review, even when there's just one question. A write-in
        // already occupies this screen's one text box, so it can't share a screen with another field either.
        if self.request.consequential {
            return false;
        }
        let pair = |choice: &QuestionField, text: &QuestionField| {
            matches!(
                choice.kind,
                QuestionFieldKind::Choice { other: false, .. }
                    | QuestionFieldKind::MultiChoice { .. }
            ) && matches!(text.kind, QuestionFieldKind::Text { format: None, .. })
                && !text.required
        };
        match self.request.fields.as_slice() {
            [_] => true,
            [a, b] => pair(a, b) || pair(b, a),
            _ => false,
        }
    }

    /// Whether going on from this screen sends the answers.
    pub(super) fn submits(&self) -> bool {
        self.stage == Stage::Review || self.single_screen()
    }

    /// Whether field `index` takes text over several lines. One with a format (an address, a date) never means a line
    /// break.
    pub(super) fn takes_lines(&self, index: usize) -> bool {
        matches!(
            self.field(index).kind,
            QuestionFieldKind::Text { format: None, .. }
                | QuestionFieldKind::Choice { other: true, .. }
        )
    }

    /// The fields on screen while filling in, in the form's order.
    pub(super) fn on_screen(&self) -> std::ops::Range<usize> {
        if self.single_screen() {
            0..self.len()
        } else {
            self.step..self.step + 1
        }
    }

    /// The field on screen whose rows the arrow keys, Space and the digits act on. No screen has two.
    pub(super) fn choice_on_screen(&self) -> Option<usize> {
        self.on_screen().find(|&index| self.has_rows(index))
    }

    /// The field on screen with a text box. No screen has two.
    pub(super) fn text_on_screen(&self) -> Option<usize> {
        self.on_screen()
            .find(|&index| !self.has_rows(index) || self.write_in(index))
    }

    /// Only an explicit alternative on this field makes its text replace a listed option.
    pub(super) fn write_in(&self, index: usize) -> bool {
        matches!(
            self.field(index).kind,
            QuestionFieldKind::Choice { other: true, .. }
        )
    }

    pub(super) fn has_rows(&self, index: usize) -> bool {
        self.row_count(index) != 0
    }

    /// Whether a field takes several of its rows.
    pub(super) fn takes_many(&self, index: usize) -> bool {
        matches!(
            self.field(index).kind,
            QuestionFieldKind::MultiChoice { .. }
        )
    }

    fn row_count(&self, index: usize) -> usize {
        match &self.field(index).kind {
            QuestionFieldKind::Choice { options, .. }
            | QuestionFieldKind::MultiChoice { options, .. } => options.len(),
            QuestionFieldKind::Boolean { .. } => YES_NO.len(),
            QuestionFieldKind::Text { .. }
            | QuestionFieldKind::Integer { .. }
            | QuestionFieldKind::Number { .. } => 0,
        }
    }

    /// The rows field `index` offers, in the agent's order. A write-in leaves all of them unselected.
    pub(super) fn rows(&self, index: usize) -> Vec<Choice<'_>> {
        let chosen: &[usize] = match &self.entries[index].entered {
            Entered::Rows(rows) => rows,
            Entered::Typed(_) if self.write_in(index) => &[],
            Entered::Typed(_) => return Vec::new(),
        };
        match &self.field(index).kind {
            QuestionFieldKind::Choice { options, .. }
            | QuestionFieldKind::MultiChoice { options, .. } => options
                .iter()
                .enumerate()
                .map(|(row, option)| Choice {
                    label: Label::Agent(&option.label),
                    description: option.description.as_deref(),
                    chosen: chosen.contains(&row),
                })
                .collect(),
            _ => YES_NO
                .iter()
                .enumerate()
                .map(|(row, words)| Choice {
                    label: Label::App(words),
                    description: None,
                    chosen: chosen.contains(&row),
                })
                .collect(),
        }
    }

    /// What the text box holds. A listed option leaves the write-in box empty.
    pub(super) fn typed(&self, index: usize) -> &str {
        match &self.entries[index].entered {
            Entered::Typed(text) => text,
            Entered::Rows(_) => "",
        }
    }

    // ---- Entering answers ----------------------------------------------------------------------------------------

    /// Move the highlighted row by one, wrapping around at both ends. `false` when the screen has no rows.
    pub(super) fn move_cursor(&mut self, down: bool) -> bool {
        let Some(index) = self
            .choice_on_screen()
            .filter(|_| self.stage == Stage::Fill)
        else {
            return false;
        };
        let rows = self.row_count(index);
        self.cursor = if down {
            (self.cursor + 1) % rows
        } else {
            (self.cursor + rows - 1) % rows
        };
        true
    }

    /// Choose row `row` of the screen's choice, or toggle it where several may be chosen. It never sends or moves on.
    /// `false` when the screen offers no such row.
    pub(super) fn pick(&mut self, row: usize) -> bool {
        let Some(index) = self
            .choice_on_screen()
            .filter(|_| self.stage == Stage::Fill)
        else {
            return false;
        };
        if row >= self.row_count(index) {
            return false;
        }
        self.cursor = row;
        let many = self.takes_many(index);
        if !many {
            self.entries[index].entered = Entered::Rows(vec![row]);
            return true;
        }
        let Entered::Rows(chosen) = &mut self.entries[index].entered else {
            return false;
        };
        if let Some(at) = chosen.iter().position(|&had| had == row) {
            chosen.remove(at);
        } else {
            let at = chosen.partition_point(|&had| had < row);
            chosen.insert(at, row);
        }
        true
    }

    /// The text box of field `index` now holds `text`.
    pub(super) fn set_typed(&mut self, index: usize, text: String) {
        if !self.has_rows(index) || self.write_in(index) {
            self.entries[index].entered = Entered::Typed(text);
        }
    }

    /// Take field `index`'s answer away, a declared empty one included.
    pub(super) fn clear(&mut self, index: usize) {
        let entry = &mut self.entries[index];
        match &mut entry.entered {
            Entered::Rows(chosen) => chosen.clear(),
            Entered::Typed(text) => text.clear(),
        }
        entry.empty_answers = false;
        entry.attempted = false;
    }

    // ---- Judging them ---------------------------------------------------------------------------------------------

    /// Validation, review and submission all use this value. Keep the draft as typed, but drop surrounding
    /// whitespace from numbers and formatted text here so a pasted address can pass the same check on both ends.
    /// A blank there means no answer. Plain text and write-ins keep their whitespace.
    ///
    /// Only a number that won't parse fails here. The shared check judges the field's constraints.
    fn value(&self, index: usize) -> Result<Option<QuestionValue>, Problem> {
        let entry = &self.entries[index];
        let field = self.field(index);
        match (&field.kind, &entry.entered) {
            (QuestionFieldKind::Choice { options, .. }, Entered::Rows(chosen)) => {
                Ok(chosen.first().map(|&row| QuestionValue::Choice {
                    option: options[row].id.clone(),
                }))
            }
            (QuestionFieldKind::MultiChoice { options, .. }, Entered::Rows(chosen)) => Ok((!chosen
                .is_empty()
                || entry.empty_answers)
                .then(|| QuestionValue::MultiChoice {
                    options: chosen.iter().map(|&row| options[row].id.clone()).collect(),
                })),
            (_, Entered::Rows(chosen)) => Ok(chosen
                .first()
                .map(|&row| QuestionValue::Boolean { value: row == 0 })),
            (QuestionFieldKind::Integer { .. }, Entered::Typed(text)) => {
                parse_number(text, |text| {
                    text.parse()
                        .ok()
                        .map(|value| QuestionValue::Integer { value })
                })
                .ok_or_else(|| Problem("Enter a whole number".to_owned()))
            }
            (QuestionFieldKind::Number { .. }, Entered::Typed(text)) => {
                parse_number(text, |text| {
                    // JSON's own reading, so what passes here is what the wire can carry.
                    serde_json::from_str(text)
                        .ok()
                        .map(|value| QuestionValue::Number { value })
                })
                .ok_or_else(|| Problem("Enter a number".to_owned()))
            }
            (kind, Entered::Typed(text)) => {
                let text = match kind {
                    QuestionFieldKind::Text {
                        format: Some(_), ..
                    } => text.trim(),
                    _ => text.as_str(),
                };
                Ok(
                    (!text.is_empty() || entry.empty_answers).then(|| QuestionValue::Text {
                        text: text.to_owned(),
                    }),
                )
            }
        }
    }

    fn check(&self, index: usize) -> Result<Option<QuestionValue>, Problem> {
        let value = self.value(index)?;
        self.field(index)
            .check(value.as_ref())
            .map_err(|problem| Problem(problem.to_string()))?;
        Ok(value)
    }

    /// Whether field `index` has an answer, right or wrong.
    pub(super) fn answered(&self, index: usize) -> bool {
        !matches!(self.value(index), Ok(None))
    }

    /// Whether field `index` can go out as it stands: a valid answer, or none where none is needed.
    pub(super) fn valid(&self, index: usize) -> bool {
        self.check(index).is_ok()
    }

    /// What to say beside field `index` now. A text that has grown too long is said at once, so nobody goes on typing
    /// what cannot be sent; anything else waits until the user tried to go on.
    pub(super) fn problem(&self, index: usize) -> Option<Problem> {
        let problem = self.check(index).err()?;
        let too_long = matches!(
            self.value(index)
                .map(|value| self.field(index).check(value.as_ref())),
            Ok(Err(QuestionProblem::TooLong(_)))
        );
        (too_long || self.entries[index].attempted).then_some(problem)
    }

    /// The answers as they would go out, or why they cannot. `submission` counts towards the size, since the bound is
    /// on the whole message.
    pub(super) fn content(&self, submission: &str) -> Result<Vec<QuestionAnswer>, Problem> {
        // With one field there is nothing to tell it apart from.
        let named = |index: usize, words: String| {
            Problem(if self.len() == 1 {
                words
            } else {
                format!("Question {}: {words}", index + 1)
            })
        };
        let mut content = Vec::new();
        for (index, field) in self.request.fields.iter().enumerate() {
            let value = self
                .value(index)
                .map_err(|Problem(words)| named(index, words))?;
            if let Some(value) = value {
                content.push(QuestionAnswer {
                    field: field.id.clone(),
                    value,
                });
            }
        }
        self.request
            .check_answers(&content)
            .map_err(|problem| match problem {
                // The shared words don't know which buttons are beside them.
                QuestionContentProblem::Empty if self.request.submit_only => {
                    Problem("Enter an answer before submitting.".to_owned())
                }
                QuestionContentProblem::Empty => Problem(NOTHING_FILLED_IN.to_owned()),
                QuestionContentProblem::Field { index, problem } => {
                    named(index, problem.to_string())
                }
                QuestionContentProblem::Mismatch => Problem(problem.to_string()),
            })?;
        if !question_response_fits(&self.request.request_id, submission, &content) {
            return Err(Problem(TOO_LARGE.to_owned()));
        }
        Ok(content)
    }

    /// Whether every required field has a valid answer and nothing optional is wrong, so the batch can be reviewed.
    pub(super) fn reviewable(&self) -> bool {
        (0..self.len()).all(|index| self.valid(index))
    }

    /// Whether a choice and the text beside it would both go out, which the screen says in so many words.
    pub(super) fn sends_both(&self) -> bool {
        self.len() == 2 && self.single_screen() && (0..2).all(|index| self.answered(index))
    }

    // ---- Moving through it ----------------------------------------------------------------------------------------

    /// Go on from the step on screen: to the next one, or to the review from the last one or from an edit. Whether that
    /// led anywhere. A screen that submits has nothing after it; [`Self::submit`] is its way out.
    ///
    /// A field that is not right keeps the form where it is and shows why. From the last step, so does any other field
    /// that is not right: the form goes there, since the review has nothing to submit until it is.
    pub(super) fn next(&mut self) -> bool {
        if self.submits() {
            return false;
        }
        self.entries[self.step].attempted = true;
        if !self.valid(self.step) {
            return false;
        }
        if !self.editing && self.step + 1 < self.len() {
            self.go_to(self.step + 1);
            return true;
        }
        self.review()
    }

    /// The answers to send, from a screen that submits. With `None` nothing may go out: every field now says what it
    /// needs, and [`Self::content`] why the whole can't. A step before the review never submits, since the user has not
    /// seen the batch together yet.
    pub(super) fn submit(&mut self, submission: &str) -> Option<Vec<QuestionAnswer>> {
        if !self.submits() {
            return None;
        }
        for entry in &mut self.entries {
            entry.attempted = true;
        }
        self.content(submission).ok()
    }

    /// Show the review, or the first field that still needs something. `false` if that field is already on screen.
    pub(super) fn review(&mut self) -> bool {
        if let Some(index) = (0..self.len()).find(|&index| !self.valid(index)) {
            let here = self.stage == Stage::Fill && index == self.step;
            self.entries[index].attempted = true;
            self.go_to(index);
            return !here;
        }
        self.stage = Stage::Review;
        self.editing = false;
        true
    }

    /// The step before this one, or the last step from the review. `false` with none to go back to.
    pub(super) fn back(&mut self) -> bool {
        match self.stage {
            Stage::Review => self.go_to(self.len() - 1),
            Stage::Fill if !self.single_screen() && self.step > 0 => self.go_to(self.step - 1),
            Stage::Fill => return false,
        }
        true
    }

    /// Leave the optional field on screen without an answer and go on, as [`Self::next`] does.
    pub(super) fn skip(&mut self) -> bool {
        self.clear(self.step);
        self.next()
    }

    /// Open step `index`. Everything entered stays.
    pub(super) fn go_to(&mut self, index: usize) {
        self.stage = Stage::Fill;
        self.step = index.min(self.len() - 1);
        self.editing = false;
        self.rest_cursor();
    }

    /// Open step `index` from the review, to come back to it.
    pub(super) fn edit(&mut self, index: usize) {
        self.go_to(index);
        self.editing = true;
    }

    /// Put the highlight on the first chosen row of the screen's choice, else on its first row.
    fn rest_cursor(&mut self) {
        self.cursor = self.first_chosen_row().unwrap_or(0);
    }

    /// The first selected option in field order, or `None` on review, without a selection or
    /// with a typed answer. A kept form can have the highlight on a row the user never picked.
    pub(super) fn first_chosen_row(&self) -> Option<usize> {
        if self.stage == Stage::Review {
            return None;
        }
        self.choice_on_screen()
            .and_then(|index| match &self.entries[index].entered {
                Entered::Rows(chosen) => chosen.first().copied(),
                Entered::Typed(_) => None,
            })
    }

    /// What the review says will be sent for field `index`: the answer as the history will show it, or `None` for a
    /// skipped one.
    pub(super) fn answer_text(&self, index: usize) -> Option<String> {
        let value = self.value(index).ok().flatten()?;
        Some(value_text(self.field(index), &value))
    }
}

/// There is no answer in the form at all.
const NOTHING_FILLED_IN: &str =
    "Nothing is filled in. Answer something, or use Decline or Cancel question.";

/// The whole submission is over the message bound, whatever each field allows.
const TOO_LARGE: &str = "Your response is too long to send. Shorten the text.";

impl Entry {
    /// `field` with nothing but the agent's declared default in it.
    fn declared(field: &QuestionField) -> Self {
        let place = |options: &[QuestionOption], id: &str| {
            options.iter().position(|option| option.id == id)
        };
        let typed = |text: Option<String>| Entered::Typed(text.unwrap_or_default());
        let mut empty_answers = false;
        let entered = match &field.kind {
            QuestionFieldKind::Text { default, .. } => {
                empty_answers = default.as_deref() == Some("");
                typed(default.clone())
            }
            QuestionFieldKind::Integer { default, .. } => {
                typed(default.map(|value| value.to_string()))
            }
            QuestionFieldKind::Number { default, .. } => {
                typed(default.as_ref().map(|value| value.to_string()))
            }
            QuestionFieldKind::Boolean { default } => {
                Entered::Rows(default.map(|yes| usize::from(!yes)).into_iter().collect())
            }
            QuestionFieldKind::Choice {
                options, default, ..
            } => Entered::Rows(default.iter().filter_map(|id| place(options, id)).collect()),
            QuestionFieldKind::MultiChoice {
                options, default, ..
            } => {
                empty_answers = default.as_ref().is_some_and(Vec::is_empty);
                let mut rows: Vec<usize> = default
                    .iter()
                    .flatten()
                    .filter_map(|id| place(options, id))
                    .collect();
                rows.sort_unstable();
                Entered::Rows(rows)
            }
        };
        Self {
            entered,
            empty_answers,
            attempted: false,
        }
    }
}

/// Read a number box: `Some(None)` when it is blank, `None` when it holds something that is not such a number. Spaces
/// around a pasted number are not part of it.
fn parse_number(
    text: &str,
    read: impl FnOnce(&str) -> Option<QuestionValue>,
) -> Option<Option<QuestionValue>> {
    let text = text.trim();
    if text.is_empty() {
        return Some(None);
    }
    read(text).map(Some)
}

/// `value` in words, as the review and the history show it. Labels are the agent's and text is the user's, so the result
/// is drawn escaped like any other host text.
pub(super) fn value_text(field: &QuestionField, value: &QuestionValue) -> String {
    let label = |id: &String| match &field.kind {
        QuestionFieldKind::Choice { options, .. }
        | QuestionFieldKind::MultiChoice { options, .. } => options
            .iter()
            .find(|option| option.id == *id)
            .map(|option| option.label.clone()),
        _ => None,
    };
    match value {
        QuestionValue::Text { text } if text.is_empty() => "(empty)".to_owned(),
        QuestionValue::Text { text } => text.clone(),
        QuestionValue::Boolean { value } => YES_NO[usize::from(!value)].to_owned(),
        QuestionValue::Integer { value } => value.to_string(),
        QuestionValue::Number { value } => value.to_string(),
        QuestionValue::Choice { option } => label(option).unwrap_or_default(),
        QuestionValue::MultiChoice { options } if options.is_empty() => "(none)".to_owned(),
        QuestionValue::MultiChoice { options } => options
            .iter()
            .filter_map(label)
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// A partially filled form for exit tests outside the agent surface. Only the first
/// step has an answer, so a check for a submittable form would miss it.
#[cfg(test)]
pub(crate) fn partial_answer() -> Form {
    let mut form = Form::new(tests::batch("unfinished"));
    assert!(form.pick(0));
    form
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use farhelm_proto::direct_agent::QuestionTextFormat;

    /// A suggested answer would be there again after reopening the app. A partial
    /// number would be lost even though submitting it isn't possible yet.
    #[test]
    fn only_user_input_puts_an_answer_at_risk() {
        let mut suggested = yes_no("show", "Show details?");
        suggested.kind = QuestionFieldKind::Boolean {
            default: Some(false),
        };
        let mut form = form(vec![suggested, whole("n", "How many?")]);
        assert!(!form.has_input());
        assert!(form.pick(0));
        assert!(form.has_input());
        assert!(form.pick(1));
        assert!(!form.has_input());
        form.set_typed(1, "-".into());
        assert!(!form.valid(1));
        assert!(form.has_input());
        form.clear(1);
        assert!(!form.has_input());
    }

    // ---- Building forms, for the view's tests too --------------------------------------------------------------------

    /// A field `id` titled `title`, required unless [`optional`] changes that.
    fn field(id: &str, title: &str, kind: QuestionFieldKind) -> QuestionField {
        QuestionField {
            id: id.into(),
            title: title.into(),
            description: None,
            required: true,
            kind,
        }
    }

    /// `labels` as options whose IDs are not their labels, so an answer that sent the words would show.
    fn options(labels: &[&str]) -> Vec<QuestionOption> {
        labels
            .iter()
            .enumerate()
            .map(|(index, label)| QuestionOption {
                id: format!("opt-{index}"),
                label: (*label).into(),
                description: None,
            })
            .collect()
    }

    pub(crate) fn choice(id: &str, title: &str, labels: &[&str]) -> QuestionField {
        let kind = QuestionFieldKind::Choice {
            other: false,
            options: options(labels),
            default: None,
        };
        field(id, title, kind)
    }

    pub(crate) fn many(id: &str, title: &str, labels: &[&str]) -> QuestionField {
        let kind = QuestionFieldKind::MultiChoice {
            options: options(labels),
            min_items: None,
            max_items: None,
            default: None,
        };
        field(id, title, kind)
    }

    /// Plain text gets the multiline editor and keeps spaces at both ends.
    pub(crate) fn text(id: &str, title: &str) -> QuestionField {
        text_field(id, title, None)
    }

    /// A format makes this a single-line field with the protocol's syntax check.
    pub(crate) fn text_field(
        id: &str,
        title: &str,
        format: Option<QuestionTextFormat>,
    ) -> QuestionField {
        let kind = QuestionFieldKind::Text {
            min_length: None,
            max_length: None,
            format,
            default: None,
        };
        field(id, title, kind)
    }

    pub(crate) fn yes_no(id: &str, title: &str) -> QuestionField {
        field(id, title, QuestionFieldKind::Boolean { default: None })
    }

    pub(crate) fn whole(id: &str, title: &str) -> QuestionField {
        let kind = QuestionFieldKind::Integer {
            minimum: Some(1),
            maximum: Some(10),
            default: None,
        };
        field(id, title, kind)
    }

    pub(crate) fn optional(mut field: QuestionField) -> QuestionField {
        field.required = false;
        field
    }

    pub(crate) fn request(request_id: &str, fields: Vec<QuestionField>) -> QuestionRequest {
        QuestionRequest {
            blocking: true,
            submit_only: false,
            consequential: false,
            request_id: request_id.into(),
            message: "The agent has a question".into(),
            title: None,
            description: None,
            fields,
            tool_call: None,
            requested_at_ms: None,
        }
    }

    /// The approved small example: a choice of drinks and a free text beside it, neither of them needed.
    pub(crate) fn coffee(request_id: &str) -> QuestionRequest {
        request(
            request_id,
            vec![
                optional(choice(
                    "drink",
                    "Which drink would you like?",
                    &["Espresso", "Cappuccino", "Tea"],
                )),
                optional(text("other", "Something else")),
            ],
        )
    }

    /// Several questions of every kind, more than fit one screen. The first and third have to be answered.
    pub(crate) fn batch(request_id: &str) -> QuestionRequest {
        request(
            request_id,
            vec![
                choice("scope", "Which scope?", &["Small", "Large"]),
                optional(many("areas", "Which areas?", &["Parser", "Docs", "Tests"])),
                yes_no("rename", "Rename the module?"),
                optional(text("notes", "Any notes?")),
                optional(whole("rounds", "How many rounds?")),
            ],
        )
    }

    /// The answer `value` to field `field`.
    pub(crate) fn answer(field: &str, value: QuestionValue) -> QuestionAnswer {
        QuestionAnswer {
            field: field.into(),
            value,
        }
    }

    pub(crate) fn chose(row: usize) -> QuestionValue {
        QuestionValue::Choice {
            option: format!("opt-{row}"),
        }
    }

    pub(crate) fn wrote(text: &str) -> QuestionValue {
        QuestionValue::Text { text: text.into() }
    }

    fn form(fields: Vec<QuestionField>) -> Form {
        Form::new(request("q1", fields))
    }

    fn content(form: &Form) -> Result<Vec<QuestionAnswer>, String> {
        form.content("s1").map_err(|Problem(words)| words)
    }

    fn problem(form: &Form, index: usize) -> Option<String> {
        form.problem(index).map(|Problem(words)| words)
    }

    /// Why: which fields share a screen decides what one Submit sends. The protocol says nothing about how two fields
    /// relate, so a guess from their names could hide a question or send an answer nobody checked (R-K9N6P).
    ///
    /// Spec: one field of any kind is one screen, and so is a choice (of one or several) with an optional text without a
    /// format, in either order and whatever their IDs. A required text, a text with a format, a yes-or-no question, two
    /// choices, and three fields get a step each.
    #[test]
    fn only_a_choice_with_an_optional_text_shares_a_screen() {
        let pick = || choice("a", "A?", &["x", "y"]);
        let say = || optional(text("b", "B?"));
        for (fields, together) in [
            (vec![whole("a", "A?")], true),
            (vec![text("a", "A?")], true),
            (vec![pick(), say()], true),
            (vec![say(), pick()], true),
            (vec![many("a", "A?", &["x"]), say()], true),
            (vec![pick(), text("a_other", "Other")], false),
            (
                vec![
                    pick(),
                    optional(text_field("b", "B?", Some(QuestionTextFormat::Date))),
                ],
                false,
            ),
            (vec![yes_no("a", "A?"), say()], false),
            (vec![pick(), optional(choice("b", "B?", &["x"]))], false),
            (vec![pick(), say(), optional(text("c", "C?"))], false),
        ] {
            let form = form(fields.clone());
            assert_eq!(form.single_screen(), together, "{fields:?}");
            assert_eq!(
                form.on_screen(),
                if together { 0..fields.len() } else { 0..1 },
                "{fields:?}"
            );
            assert_eq!(form.submits(), together, "{fields:?}");
        }
    }

    /// Why: the user may want the listed drink, their own words, or both, and the screen must say when both go, since
    /// the text could be meant to replace the choice.
    ///
    /// Spec: in the small example a choice alone, the text alone and both can be sent, by option ID and in the form's
    /// order; only the last says that both go. With neither, nothing can be sent.
    #[test]
    fn a_choice_and_the_text_beside_it_go_alone_or_together() {
        let mut f = Form::new(coffee("q1"));
        assert_eq!(f.submit("s1"), None);
        assert_eq!(content(&f).unwrap_err(), NOTHING_FILLED_IN);

        f.pick(1);
        assert!(!f.sends_both());
        assert_eq!(content(&f), Ok(vec![answer("drink", chose(1))]));
        f.set_typed(1, "decaf".into());
        assert!(f.sends_both());
        assert_eq!(
            content(&f),
            Ok(vec![
                answer("drink", chose(1)),
                answer("other", wrote("decaf"))
            ])
        );
        f.clear(0);
        assert!(!f.sends_both());
        assert_eq!(f.submit("s1"), Some(vec![answer("other", wrote("decaf"))]));
    }

    /// Why: an answer the user never gave must not go out as `false`, zero or an empty list, and one the agent proposed
    /// must be visible as such before it goes.
    ///
    /// Spec: fresh fields of every kind have no answer. The agent's defaults are filled in, the two that are empty by
    /// themselves included, and are what would be sent. Clearing a field leaves it out, and so does emptying a text or
    /// taking back the last choice.
    #[test]
    fn no_answer_is_told_apart_from_an_empty_one() {
        let fresh = || {
            vec![
                optional(choice("a", "A?", &["x", "y"])),
                optional(many("b", "B?", &["x", "y"])),
                optional(yes_no("c", "C?")),
                optional(text("d", "D?")),
                optional(whole("e", "E?")),
            ]
        };
        let f = form(fresh());
        for index in 0..f.len() {
            assert!(!f.answered(index), "{index}");
            assert_eq!(f.answer_text(index), None, "{index}");
        }

        let mut proposed = fresh();
        for field in &mut proposed {
            match &mut field.kind {
                QuestionFieldKind::Choice { default, .. } => *default = Some("opt-1".into()),
                QuestionFieldKind::MultiChoice { default, .. } => *default = Some(Vec::new()),
                QuestionFieldKind::Boolean { default } => *default = Some(false),
                QuestionFieldKind::Text { default, .. } => *default = Some(String::new()),
                QuestionFieldKind::Integer { default, .. } => *default = Some(3),
                QuestionFieldKind::Number { .. } => {}
            }
        }
        let mut f = form(proposed);
        assert_eq!(
            content(&f),
            Ok(vec![
                answer("a", chose(1)),
                answer(
                    "b",
                    QuestionValue::MultiChoice {
                        options: Vec::new()
                    }
                ),
                answer("c", QuestionValue::Boolean { value: false }),
                answer("d", wrote("")),
                answer("e", QuestionValue::Integer { value: 3 }),
            ])
        );
        assert_eq!(
            (0..f.len())
                .filter_map(|i| f.answer_text(i))
                .collect::<Vec<_>>(),
            ["y", "(none)", "No", "(empty)", "3"]
        );
        for index in 0..f.len() {
            f.clear(index);
            assert!(!f.answered(index), "{index}");
        }

        let mut f = form(vec![optional(many("b", "B?", &["x", "y"]))]);
        f.pick(1);
        f.pick(0);
        assert_eq!(
            f.answer_text(0).as_deref(),
            Some("x, y"),
            "in the form's order"
        );
        f.pick(0);
        f.pick(1);
        assert!(!f.answered(0));
    }

    /// A paste can pick up whitespace beside an address or date. Keep it in the editor, but trim both
    /// ends before the format check so the user reviews and sends exactly the value that passed.
    #[test]
    fn formatted_answers_trim_only_for_validation_review_and_submission() {
        for (format, value) in [
            (QuestionTextFormat::Email, "ada@example.com"),
            (QuestionTextFormat::Uri, "https://example.com/path"),
            (QuestionTextFormat::Date, "2026-01-02"),
            (QuestionTextFormat::DateTime, "2026-01-02T03:04:05Z"),
        ] {
            let mut f = form(vec![text_field("a", "A?", Some(format))]);
            let pasted = format!("  {value} \u{a0}");
            f.set_typed(0, pasted.clone());
            assert_eq!(f.typed(0), pasted);
            assert!(f.valid(0), "{value}");
            assert_eq!(f.answer_text(0).as_deref(), Some(value));
            assert_eq!(content(&f), Ok(vec![answer("a", wrote(value))]));
        }
    }

    /// Without an address there is no syntax to correct. Skip the optional field and ask for the required
    /// one. In a plain field even spaces alone can be the intended answer, distinct from an empty default.
    #[test]
    fn whitespace_alone_skips_only_a_formatted_text_field() {
        let address = |id| text_field(id, "Email", Some(QuestionTextFormat::Email));
        let mut notes = text("c", "Notes");
        let QuestionFieldKind::Text { default, .. } = &mut notes.kind else {
            panic!("not a text field");
        };
        *default = Some(String::new());
        let mut f = form(vec![address("a"), optional(address("b")), notes]);
        assert_eq!(f.check(2), Ok(Some(wrote(""))));
        for index in 0..f.len() {
            f.set_typed(index, "  ".into());
        }
        assert!(!f.next());
        assert_eq!(problem(&f, 0).as_deref(), Some("This answer is required"));
        assert_eq!(f.check(1), Ok(None));
        assert_eq!(f.check(2), Ok(Some(wrote("  "))));
        f.set_typed(0, "ada@example.com".into());
        f.set_typed(2, "  notes  ".into());
        assert_eq!(
            content(&f),
            Ok(vec![
                answer("a", wrote("ada@example.com")),
                answer("c", wrote("  notes  "))
            ])
        );
    }

    /// Why: a long form is only bearable if the user can go through it once, skip what they have nothing to say to, and
    /// still see all of it before it goes.
    ///
    /// Spec: Next is refused at a required field without an answer, which then says so, and goes on from an answered
    /// one. Skipping leaves a field out. From the last step comes the review, which has no Next and is the only screen
    /// that submits: a complete form still at a step sends nothing. An edit from the review returns there, and going back
    /// from it leads to the last step.
    #[test]
    fn a_long_form_goes_step_by_step_to_a_review() {
        let mut f = Form::new(batch("q1"));
        assert_eq!(
            problem(&f, 0),
            None,
            "nothing is called wrong before it is tried"
        );
        assert!(!f.next());
        assert_eq!(problem(&f, 0).as_deref(), Some("This answer is required"));
        assert!(!f.reviewable());
        f.pick(1);
        assert_eq!(problem(&f, 0), None);
        assert_eq!((f.next(), f.step()), (true, 1));
        f.pick(2);
        assert_eq!((f.skip(), f.step()), (true, 2));
        assert!(!f.answered(1), "a skip takes the entered answer away");
        f.pick(0);
        assert!(f.reviewable(), "the rest is optional");
        assert_eq!(f.submit("s1"), None, "the batch was not reviewed");
        assert_eq!((f.next(), f.step()), (true, 3));
        assert_eq!((f.skip(), f.step()), (true, 4));
        f.set_typed(4, " 7 ".into());
        assert_eq!((f.next(), f.stage()), (true, Stage::Review));
        assert!(f.submits());

        f.edit(0);
        assert_eq!((f.stage(), f.step(), f.cursor()), (Stage::Fill, 0, 1));
        f.pick(0);
        assert_eq!((f.next(), f.stage()), (true, Stage::Review));
        assert!(f.back());
        assert_eq!((f.stage(), f.step()), (Stage::Fill, 4));
        assert_eq!((f.next(), f.stage()), (true, Stage::Review));
        assert_eq!((f.next(), f.stage()), (false, Stage::Review));
        assert_eq!(
            f.submit("s1"),
            Some(vec![
                answer("scope", chose(0)),
                answer("rename", QuestionValue::Boolean { value: true }),
                answer("rounds", QuestionValue::Integer { value: 7 }),
            ])
        );
    }

    /// Why: a review with something wrong in it would have a Submit that does nothing.
    ///
    /// Spec: with an earlier required step passed over by its tab, going on from the last step lands on that step and
    /// says what it needs. On the step that is itself wrong, the review is refused in place.
    #[test]
    fn the_review_waits_for_every_step_to_be_right() {
        let mut f = Form::new(batch("q1"));
        f.go_to(4);
        assert_eq!((f.next(), f.stage(), f.step()), (true, Stage::Fill, 0));
        assert_eq!(problem(&f, 0).as_deref(), Some("This answer is required"));
        assert_eq!((f.review(), f.step()), (false, 0));
    }

    /// Why: a limit found only on Submit costs the user everything typed past it, while one shown mid-word calls a
    /// half-typed address wrong.
    ///
    /// Spec: a text over its limit says so as soon as it is; one below its least length, a number that is none, and one
    /// out of range only once the user tried to go on. A form with several fields names the one that is wrong.
    #[test]
    fn a_text_that_grew_too_long_says_so_at_once_and_the_rest_waits() {
        let mut short = text("a", "A?");
        short.kind = QuestionFieldKind::Text {
            min_length: Some(2),
            max_length: Some(4),
            format: None,
            default: None,
        };
        let mut f = form(vec![short]);
        f.set_typed(0, "x".into());
        assert_eq!(problem(&f, 0), None);
        assert_eq!(f.submit("s1"), None);
        assert_eq!(
            problem(&f, 0).as_deref(),
            Some("Enter at least 2 characters")
        );
        f.clear(0);
        f.set_typed(0, "héllo".into());
        assert_eq!(
            problem(&f, 0).as_deref(),
            Some("Enter no more than 4 characters")
        );

        let mut f = form(vec![whole("a", "A?")]);
        for (typed, wrong) in [
            ("two", "Enter a whole number"),
            ("1.5", "Enter a whole number"),
            ("0", "Enter 1 or more"),
            ("11", "Enter 10 or less"),
        ] {
            f.clear(0);
            f.set_typed(0, typed.into());
            assert_eq!(problem(&f, 0), None, "{typed}");
            assert_eq!(f.submit("s1"), None, "{typed}");
            assert_eq!(problem(&f, 0).as_deref(), Some(wrong));
        }

        let mut f = Form::new(batch("q1"));
        f.pick(0);
        f.go_to(2);
        f.pick(0);
        f.set_typed(4, "99".into());
        assert_eq!(content(&f).unwrap_err(), "Question 5: Enter 10 or less");
    }

    /// Why: the bound is on the whole message, which no single field knows about, and what is over it would be refused
    /// by the protocol after the form had already locked.
    ///
    /// Spec: a text without a limit of its own that is larger than one answer message can be is refused here, with
    /// words about the whole.
    #[test]
    fn answers_too_large_to_send_together_are_refused_before_they_go() {
        let mut f = form(vec![text("a", "A?")]);
        let most = farhelm_proto::direct_agent::DIRECT_AGENT_MAX_QUESTION_RESPONSE;
        f.set_typed(0, "x".repeat(most));
        assert_eq!(f.submit("s1"), None);
        assert_eq!(content(&f).unwrap_err(), TOO_LARGE);
        f.set_typed(0, "x".repeat(most / 2));
        assert!(f.submit("s1").is_some());
    }

    /// Why: the highlight says what Space takes, so it must be somewhere sensible and never off the list.
    ///
    /// Spec: it starts on the agent's proposed option, wraps at both ends, follows a pick, and does nothing in the
    /// review or where there are no rows. A row past the last picks nothing.
    #[test]
    fn the_highlight_starts_on_the_proposal_and_wraps() {
        let mut proposed = choice("a", "A?", &["x", "y", "z"]);
        let QuestionFieldKind::Choice { default, .. } = &mut proposed.kind else {
            panic!("not a choice");
        };
        *default = Some("opt-2".into());
        let mut f = form(vec![proposed]);
        assert_eq!(f.cursor(), 2);
        assert!(f.move_cursor(true));
        assert_eq!(f.cursor(), 0);
        assert!(f.move_cursor(false));
        assert_eq!(f.cursor(), 2);
        assert!(f.pick(1));
        assert_eq!(f.cursor(), 1);
        assert!(!f.pick(3));
        assert_eq!(content(&f), Ok(vec![answer("a", chose(1))]));

        let mut f = form(vec![text("a", "A?")]);
        assert!(!f.move_cursor(true) && !f.pick(0));
        let mut f = Form::new(batch("q1"));
        f.pick(0);
        f.go_to(2);
        f.pick(1);
        f.review();
        assert_eq!(f.stage(), Stage::Review);
        assert!(!f.move_cursor(true) && !f.pick(0));
    }

    /// Why: a kept draft put into another form with the same ID would answer a question it was not written for.
    ///
    /// Spec: a form is itself when only the time it was asked differs, as after a reconnect that lost it. A change to
    /// the ID, the message, a field or the tool call makes it another.
    #[test]
    fn a_form_is_recognized_by_all_it_asks() {
        let f = Form::new(coffee("q1"));
        let mut same = coffee("q1");
        same.requested_at_ms = Some(5);
        assert!(f.is_for(&same));
        assert!(!f.is_for(&coffee("q2")));
        let mut other = coffee("q1");
        other.message = "Another question".into();
        assert!(!f.is_for(&other));
        let mut other = coffee("q1");
        other.fields[1].required = true;
        assert!(!f.is_for(&other));
        let mut other = coffee("q1");
        other.tool_call = Some("t1".into());
        assert!(!f.is_for(&other));
    }
}
