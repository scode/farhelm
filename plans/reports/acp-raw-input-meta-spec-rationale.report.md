## What this was about

When an Antigravity (Farhelm) agent asks for permission, Farhelm shows you the title, the content (a command or a diff)
and the file paths the request gives. A request can also carry two fields Farhelm ignores: `rawInput`, whose structure
is up to each agent, and `_meta`, for a vendor's own extra data. If an agent put a command only in one of those, you
would see a request with a general title such as "Run tool", without the command, and could still click Allow.

The product rule already said those fields don't count, but not why, so a code review reported it as a possible security
problem. At triage you chose to keep the behavior and to write down the reason and the accepted gap. This plan did that.
Nothing changes in how Farhelm behaves.

## Things you should know

- The rule on permission requests (R-2G0T3) now gives the reasons. Farhelm can't show `rawInput` faithfully because its
  structure is private to each agent, and agents routinely send `_meta` along with a complete request. It then says
  outright that a command or other detail given only in those fields is not shown before Allow, and that this is an
  accepted gap.
- I added one thing to the wording you approved: the rule also says a request isn't cancelled just because it carries
  either field. That is how Farhelm already works, and it is what you chose at triage, but the rule never said it.
- I worded the rule's one-line summary slightly differently from the plan, because "ignored in detail" could be misread.
  The meaning is the same.
- There is no release note, because nothing changes for users.

## Open questions and possible follow-ups

None.

## The PRs

- [#6033](https://github.com/scode/farhelm/pull/6033/changes): the rule, its history entry, and this problem's entry
  moved from the review queue to the triage archive.

## Checks

Run now, and passed: `scripts/spec-for check`, `scripts/check-agents-md.py`, and `dprint check` on the edited Markdown
files other than the triage archive.

Reused: nothing.

Skipped:

- `dprint check` on the triage archive, because it is known to complain about older entries there, and archived records
  are not reformatted.
- All Rust, app, installer and end-to-end tests, because only documents changed. No existing test covers a request that
  carries these fields. The plan was limited to the rule's text, so I didn't add one. The code review and the
  spec-compliance review both confirmed by reading the code that it ignores both fields, as the rule says.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found no bugs. Its optional suggestion was the added sentence
  about not cancelling, which I took. It also noted that the PR number was still to be filled in, which is done.
- The spec-compliance review: reviewed clean. Only the PR number in the triage archive was filled in afterwards.
- The user-facing text review was skipped because no text in the app changed.

### Landing

#### What else landed

This plan landed alone, and no other change reached main after the version it was built on. The rebase left it exactly
as the executor delivered it.

#### The landing's review

I skipped the landing's own spec review. The executor's review of the same change was clean, and since then main gained
only the plan queue's own records. I read the change myself and confirmed in the code that Farhelm neither shows the two
fields nor cancels a request because of them, as the rule now says. The landing fixed nothing, and no text in the app
changed.

#### Leftover

None. The executor's report stands.

#### Checks

Checks run now, on Linux, on commit fe438d06, which is the rebased plan: `python3 -B scripts/spec-for check`,
`python3 scripts/check-agents-md.py`, `python3 -B scripts/todo-picker.py check`,
`python3 releasing/check-changelog.py format`, and `dprint check` (Markdown formatting) on the changed documents other
than the triage archive. All passed.

Reused: the executor's spec review, as explained above.

Skipped:

- `dprint check` on the triage archive. It complains about older entries there, and archived records are not
  reformatted.
- Every test of the app, helm, supervisor and installer, and on-demand CI, because only documents changed.
