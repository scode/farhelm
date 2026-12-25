# Double-clicking Next or Skip in a question form passes over a question

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who double-clicks buttons by habit, or whose mouse fires twice, moves on two questions at once. The question in
between flashes by and stays unanswered. With Skip, an answer that question already had is erased too. Only the review
at the end shows it, as Skipped.

## Details

The `go` closure in `dock_footer` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1702-1720`) builds
Back, Skip, Review now and Next as plain buttons whose handler runs for every click. Their ids are the same on every
step, and Next is the rightmost button on every step, so the second press of a double-click lands on it. The 400 ms
pause guards only Submit, Decline and Cancel question. In Antigravity's forms every question is optional, so nothing
stops the second click.

`Button::first_click_only` (`crates/gui/farhelm-gui/src/components/button.rs:684-695`) exists for this: a button that
appears under the pointer because of the click before. A fix would use it on these four buttons. Verify by staging
`export_batch` and sending a click with count 2 at Next.

Confidence: confirmed from source. Suggested bucket: `other`: the step numbers and the review let a careful user notice
before anything is sent.

Possible cover: none in the rules. The maintainer decided on 2026-12-24 that the second half of a double-click never
answers a question, but the plan that carries it out (`questions-need-a-fresh-click`) covers confirmation questions and
tab closing. Related: `form-back-click-lands-on-decline.md` and `form-skip-erases-given-answer.md`, whose fixes would
not cover this.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
