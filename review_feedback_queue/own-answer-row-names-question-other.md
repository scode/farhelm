# After a typed answer, the conversation records the question as just "Other"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent asks "Which drink would you like?" with three choices and a box for another answer. You type "Lemonade". The
line left in the conversation names the question `Other` and the answer `Lemonade`. After a few such questions the
conversation holds several lines that start with `Other`, and you have to open each one to learn what you decided.

## Details

With exactly one answer, `question_head` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2697-2730`) uses the
title of the field that was answered. The fixture described as what Antigravity "really sends" gives the free-text field
the title `Other`. The question itself is only in the title of the choice field and in the text field's description, "A
custom answer to: Which drink would you like?" (`tests/questions.rs:143-163`). A test pins the shape with a friendlier
title, `Something else` (`tests/questions.rs:1888-1896`).

Verify by reading those places. Fix: when a form is one choice and one text field, use the choice's title for either
answer. That goes by the form's shape, as the one-screen layout already does, and so respects the rule that fields are
never paired by their names.

Suggested bucket: `other`, since the row can be opened. Confidence: likely. The code is confirmed; that Antigravity
titles the field `Other` rests on the fixture's comment.

Possible cover: R-YC4WY says a settled form leaves "the question and its answer", which this line does not give.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.

Another fix that pairs no fields by name leads with the form's message, or with the answered field's description, when a
form had more than one field and only one answer. The test `a_settled_form_leaves_one_row_that_says_what_came_of_it`
uses a field with another title and so does not show the fault. To verify, settle the `drink` fixture with only its text
field answered. `batch-form-steps-named-other.md` reports the same bare title in the open form.
