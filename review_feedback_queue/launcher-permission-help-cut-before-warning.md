# The launcher's permission help can be cut off before its warning

Reviewed commit: de3e6e37b5f536e8241459c145839a2741a4f17a

## TLDR

The `?` button beside Permissions in the launcher explains the chosen mode on hover. The help ends with a warning that
the user's own rules, hooks and settings can change what the agent may do. The hover card is cut after eight lines, so
for some modes the user sees little or nothing of that warning.

## Details

Bucket: `other`. Only an explanation is missing; the launch itself is not affected. The same words show whole on the
session's row afterwards, and clicking `?` opens the docs section.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced.

Coverage check when recorded: not covered.

- `trailing-permission-help-omits-always-allow-and-yolo-claim.md` is about the words. PR 6 of its plan,
  `plans/queue/menus-and-help-stay-clear.md`, changes them and says that it "leaves how the launcher draws this help
  alone", so that "a long help may end before the caveat there, as it may today".
- `trash-help-cuts-off-failure-sentence.md` is the same cut in the Trash button's help.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/launcher/view/choices.rs:649`

The button takes `HoverHelp::tooltip(permission_help(..))`, the short form: at most 280 pixels wide and cut at eight
lines (`layers/tooltip.rs:1019-1022`). `permission_help` (`permission/words.rs:95`) puts the mode's explanation first,
then the flags, then the warning, with blank lines between them.

Guarded Codex is the clearest case. I estimate 40 to 45 characters to a line at that width, so its explanation of about
300 characters fills the card and the warning doesn't show at all. For shorter modes the warning starts inside the card
and is probably cut, since it takes about seven lines itself. The same text is on the Guarded choice (`choices.rs:590`)
through `guarded_permission_help`.

The marks on a session's row draw this help as paragraphs, on a wider card that is never cut
(`session_list/row_marks.rs:213`). The docs of the test in `layers/tooltip_tests.rs` (about line 101) say why: the short
form stopped a guarded Codex launch's help inside this warning. Assistive technology gets the whole text in both places.

What the rules say: R-5TBDD (`CONTRACT/session-status-row.md`) gives the `?` button "the same help" as the row's mark,
and R-X68AF has every guarded hover explain what can loosen the mode.

Verify: with the real text system, open the launcher, choose Codex and Guarded, rest the pointer on
`launcher-permission-help`, and compare the painted text's height with eight lines, as
`paragraph_help_is_wider_and_unclamped_with_a_blank_line_between_paragraphs` does.

Fix: build the help with `HoverHelp::paragraphs`, split at the blank lines as the row does. Do the same for the Guarded
choice. Best done after PR 6 of the plan, which changes the words.

Confidence: confirmed from source that the help is cut at eight lines and that the warning comes last. Not measured:
where the cut falls for each mode.

Possible cover: none. The plan names the cut and leaves it out of its scope.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The same cut happens in
a third place: the launcher's search results show the Guarded help in the short, cut form too
(`crates/gui/farhelm-gui/src/launcher/search.rs:464`, drawn at `launcher/view/search.rs:1186`). The fix should change
all three.

R-VVCRW says that help whose closing sentences matter uses paragraphs, so the launcher departs from a written rule and
no new one is needed.

By estimate, Codex loses nearly all of the warning, Antigravity started through Farhelm's own integration about half of
it, and Antigravity and Muse the last sentence. Claude and OMP fit. These counts were computed from the length of the
text, not from a rendered window. Confidence: the third place is confirmed from source; nothing was run.
