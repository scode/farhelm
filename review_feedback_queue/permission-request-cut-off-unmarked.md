# A long permission request is cut off without saying that there is more

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks permission to create a file or to run a long script. The request shows the title and the first lines, with
the answer buttons directly below. Nothing says that more lines follow. The user takes what they see for the whole
request and allows it, although the part that matters may be further down. In a short window as little as one line can
be left.

## Details

`ask_bar` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:8454-8495`) gives the details a height between one line and
`ASK_DETAIL_LINES` (12, line 1285) around a plain `overflow_y_scroll` box with a `scroll_stop`. That adds keys, a role
and a focus ring, but no scrollbar and no other cue. An answer has to be wholly visible before it can be chosen
(`answer_rendered`), but nothing asks the same of the request's text, and nothing tells the user that text is hidden.

The tests `the_ask_bar_shows_the_whole_call_it_asks_about` and `wrapped_ask` pin the scrolling and the shrinking, not a
cue. Elsewhere in the same view, a tool's drawer ends in `… N more lines` and the upload strip draws a thumb while it
overflows.

The maintainer has already decided the matching case. `approval-text-box-hides-lines-unmarked.md`, about Farhelm's own
approval cards, was settled on 2026-12-24 with 'Always show it or say so', and `8ae8a4c0e` (#6150) fixed it. That change
added `crates/gui/farhelm-gui/src/components/more_mark.rs` and uses it in `approvals/card.rs` only. A fix here would
draw the same mark beside the request's details, in room that is there whether or not the mark is drawn, so that nothing
moves.

Confidence: confirmed from source for the missing cue. That users will miss it is a judgement.

Suggested bucket: `highest`, as the approval card's item was: the user can approve an action that was partly hidden from
them.

Possible cover: R-N40W8 promises the exact action untruncated. R-7Q1B1 specifies the scrolling. Neither accepts the
missing cue. The plan `direct-approvals-show-the-action.md` concerns requests and answers that arrive cut or damaged,
not this box.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
