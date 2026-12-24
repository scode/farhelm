# A sequence can launch a longer-named template if the one completed with Tab is removed first

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a quick-launch sequence the user presses Tab and sees the full name of the template they picked. If an agent, the
command line or a rename removes that template before Enter, and exactly one other template's name begins with the same
text, Farhelm launches that other template instead of saying the first is gone.

## Details

Bucket: `high`. An agent the user did not choose starts without the form being shown, with that template's folder,
prompt and permissions. It needs a template removed within the seconds a sequence is open; rarity does not lower the
bucket. Unsure between `high` and `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-5/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-RJXBB` says "Candidates and Tab are advisory: they never gate Enter or decide what
Enter launches", `R-S2VJ4` says typed references keep "the entered word, or Tab's full name, apart from exact-name
references", and `a_completed_name_is_matched_again_at_enter` pins the behavior. That may make it intended, but no text
names starting a different template as an accepted consequence, and `R-6TN6J` refuses exactly that for a number key.

Location: `crates/gui/farhelm-gui/src/templates/sequence.rs:168`

Sequence::tab (sequence.rs:168-176) queues Entry::Word(full name). Sequence::enter (sequence.rs:223-233) resolves every
Entry::Word with match_word against the names current at Enter; armed.rs enter() passes current_names(cx), the live
store. match_word's last tier is a unique lowercase prefix (sequence.rs:531-550). With 'web' completed, then deleted,
and 'web-prod' present, Outcome::Apply names 'web-prod', which dispatch.rs launches without showing New. The same gone
name held by a number key or the bolt refuses the whole sequence (Refusal::Missing; R-6TN6J). sequence_tests.rs
a_completed_name_is_matched_again_at_enter asserts exactly this ('old project' completed, 'old project 2' applied).

Fix, if wanted: queue Tab's result as an entry that must match exactly at Enter.

Confidence: confirmed from source, not run.

Possible cover: R-S2VJ4, R-RJXBB, and the test named above.

The rule texts: `CONTRACT/templates-quick-launch.md` `R-RJXBB`: "Candidates and Tab are advisory: they never gate Enter
or decide what Enter launches." `templates/INTERNALS.md` `R-S2VJ4`: "Typed references keep the entered word, or Tab's
full name, apart from exact-name references". Neither names the substitution of another template as an accepted
consequence.
