# A Hosts rule still says the snapshot text's height counts in a check that no longer exists

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One written rule for the Hosts view describes a mechanism from the old app. Today an open host menu simply follows its
row when progress text makes the list grow. The user is not affected; a later author could follow the rule and bring
back menus that close by themselves.

## Details

Bucket: `other`. Stale spec text with no effect on users.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/hosts/INTERNALS.md:15`.

The summary of R-EZSBF (`hosts/INTERNALS.md:15-17`) ends 'its displayed geometry counts in movement equality'. The
phrase occurs nowhere else in the specs or code, the rule's detail section does not mention it, and no code under hosts
compares row geometry to decide anything: `folded_wait` (`hosts/progress.rs:695`) has one caller, which just draws the
line (`hosts.rs:1012`). The menu test says the old app closed an open host menu whenever its toggle moved and that this
is 'inverted' now (`hosts/menu/tests.rs:670-674`, `an_open_menu_follows_its_row_and_closes_when_its_host_goes`, which
asserts the menu stays open and moves with its toggle). R-MRDFC (overlays are anchored to elements) is the current rule.
Reading 'movement equality' as that old comparison is an inference from the test's comment; that nothing implements any
such comparison is confirmed by search. Fix: drop the clause. The same rule also contradicts R-CM77P on which steps'
explanations enter live progress; both can be corrected together.

Confidence: confirmed that nothing implements it; likely as to what the phrase meant.
