# An edit to a file over about 16 KB can show untouched lines as changed, or hide the real change

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a directly integrated agent reports an edit by giving a file's whole old and new text, Farhelm keeps only the first
part of each and then compares the two cut texts. For a larger file the conversation can show hundreds of unchanged
lines as removed and added, or leave out the real change. The added and removed line counts are wrong too.

## Details

Bucket: `high`. It misreports what the agent did to the user's files, in the place where the user reviews it. It is
`other` if the shipped agent never sends whole-file texts, which was not observed; a test's comment says agents commonly
do.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-direct-runtime-1/l10`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: R-BGGMT reduces a permission request's diff before sending it, and says nothing that
accepts a wrong diff in the transcript. trailing-fit-event-omits-json-envelope-headroom.md is about sizes only.

Location: `crates/farhelm-supervisor/src/direct_agent/transcript.rs:206`. From reading the source; nothing was executed.

`tool_body` (`acp.rs:5670`) passes a call's diff to `fit_body` (`transcript.rs:206`), which cuts `old_text` and
`new_text` separately, each to half of its part's share: (128 KiB / 4) / parts / 2, so 16 KiB each for one diff and less
for several. `clamp_text` adds a marker holding each text's own full size. The desktop finds the changed region from the
lines common at the start and at the end of what it receives (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs`,
`changed_region`, `body_lines`, and `diff_counts` for the '+N −M' on the row; farhelm-proto `diff_common_lines`). After
the cut the two texts no longer end alike:

- One line inserted near the top: the ends are cut at different places and the markers differ, so nothing matches at the
  end and every line from the insertion to the cut is drawn as removed and added.
- An edit past the cut: the kept lines are identical, so only the cut last line and its marker differ. If both texts
  have the same byte length the markers match too, and the diff shows +0 −0 and no lines.

A permission request avoids this by reducing the diff to its changed lines first (`diff_as_drawn`, `acp.rs:5771`).
`fit_body` does not, and `shrink_body` and `cut_body_text` cut each side in the same way.

R-BGGMT says a viewer draws a diff as its changed lines alone. R-PS4ZX and R-2G0T3 accept that the transcript's copy of
a call may be cut, but not that unchanged lines are shown as changed. The marker says bytes were cut, not that the lines
above it are wrong. The approval bar is not affected: it uses the request's own whole copy.

Tests: `a_small_edit_to_a_large_file_is_asked_about_and_a_large_one_is_not` (`acp/tests.rs`) says agents commonly send
an edit as the whole file before and after, and checks only the request.
`a_request_about_a_running_call_shows_its_whole_action` changes every line and checks only that the drawer's copy is not
whole. Nothing checks what a cut diff draws.

Verify: follow `tool_body`, `fit_body` and `changed_region` with the two cases above. Fix: run `diff_as_drawn` on each
diff before cutting it, and when the changed lines still do not fit, cut so that the leftover is not presented as a
change. Desktops at this protocol version draw the reduced diff the same way, so this needs no protocol change.

Suggested bucket: high: it misreports what the agent did to the user's files, in the place the user reviews it. Other,
if the shipped agent never sends whole-file texts. Confidence: confirmed by source for a diff that carries whole texts;
that the shipped agent sends them was not observed here.

Possible cover: none known.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this: two reviewers found the
same fault again and add four cases for the fix and its tests.

Several files in one call make it far more common. `fit_body`
(`crates/farhelm-supervisor/src/direct_agent/transcript.rs:206-240`) divides its 32 KiB evenly among the call's parts
before it looks at any size. With 10 files each version keeps about 1.6 KB, and with 20 about 800 bytes, so ordinary
small files are cut and miscounted too. Reducing each diff to its changed lines first helps most of these, but a share
left unused by one small diff still does not go to a larger one.

Parts past the 64th are dropped by `take(MAX_KEPT_LIST)` in the same function, and nothing in the drawer says so.
R-PS4ZX says a tool event "says how many it left out".

A newly created file is a diff without an old text, so reducing it changes nothing. A new file of 50 KB and 1,200 lines
reads as about 400 added lines. The sentence planned for cut diffs should appear there as well.

The record contradicts the approval. A request is reduced before it is shown, so the user approves a correct one-line
change, later opens the finished edit to check it, and sees a different and much larger one. In a mode without approvals
the wrong record is the only one. Confidence: confirmed from source for the cutting and the parts; that the shipped
agent sends whole-file texts is still not verified. The code is unchanged on main at `f3cacd97a`, and nothing was run.
