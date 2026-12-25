# Shell tabs change their names when an earlier tab closes

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session's shell tabs are called Terminal 1, Terminal 2 and so on by their place in the row. When one closes, or its
shell exits, every tab after it gets a new name. A user who left a database console in Terminal 3 finds it in Terminal
2, and a user who remembers "tests are in Terminal 2" opens or closes the wrong shell. Nothing on a tab, in its tooltip,
in the list of all tabs or in the question before closing says what runs in it, so nothing helps the user notice.

## Details

Bucket: `high`. It is a moderate annoyance that anyone with two or more shell tabs meets, and the numbers are the only
thing that tells the tabs apart. Ending the wrong shell is a likely result, but it rests on a person remembering an old
name against a correct display, so it does not count for `highest`. One reviewer suggested `other`.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:208`. `tab_label(index)` returns "Terminal {index + 1}", and it is
the only source of a tab's name: the strip (`set.rs:1921`), the tooltip "Switch to Terminal N" (`:2036`), the all-tabs
list (`:3119`, `:3136`), and the close question through the label it is given (`:720-752`). `follow_tabs` (`:1548`)
rebuilds the list from the pushed row, so every index after a missing tab shifts.

The renaming is also silent. A tab whose shell exits disappears without any notice (R-X6VMT), so a user looking at the
agent sees neither the exit nor the new names. The question asks "Close Terminal 2?" and lists "Closing kills this
terminal's shell and every process it started:" followed by "Terminal 2", which agrees with what a mistaken user
remembers. From the all-tabs list a tab can be closed without its screen being shown first.

How to verify: read `tab_label` and its callers. In `terminal/set/tests.rs`,
`tabs_opened_and_closed_elsewhere_come_and_go` and `a_close_question_closes_its_own_tab_after_the_strip_renumbers`
(3826) pin the renumbering.

Fix: give a tab a number when it opens and keep it for the tab's life, reusing a number only once it is free. The number
has to agree across restarts of the app, so the host could store it in the tab's tag beside its creation time. Showing
the shell's title, running program or folder in the tooltip, the list and the question would help further. A kept number
would also let error messages name the tab (a separate finding covers those messages).

Possible cover: R-1TMAS says closing "is the whole per-tab operation set in v1", which covers the lack of a rename
command and says nothing about names changing. R-T55JR says the question names the shell and what it started as a whole,
which covers not listing each program. No rule states or accepts the renumbering. The queued
`all-tabs-close-question-outlives-tab.md` mentions the renumbering in passing and is about another defect.

Confidence: confirmed from source, not executed. From the whole-product user-experience review; four reviewers reported
it.
