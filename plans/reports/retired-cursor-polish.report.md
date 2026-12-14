### What this was about

A trailing code review of the Cursor retirement (and the matching retirement of the old Grok CLI) found eight places
where the product rules, the refusals Farhelm gives, or the launcher disagreed about sessions and templates that still
use a retired agent. You triaged all eight on 2026-12-12 and approved four rule rewordings word for word at planning.
This plan made one PR per finding:

- **Declared Cursor commands and resume.** The Cursor rule said Cursor launches never have a saved resume command. A
  command template that declares Cursor can in fact keep one the user wrote; it stays editable in Clone and Replace with
  and is simply never run. The rule now says only built-in Cursor and OpenCode agent launches lack one, using your
  approved text.
- **Interrupted cards of old sessions.** The recovery rule promised Replace with only to old sessions that cannot
  restart, while the card already shows Replace with (instead of plain Replace) for every session from an older Farhelm,
  including one that can still offer Restart. The rule now matches the card (your approved text).
- **Custom permission words on a retired agent.** The rule said Custom words are always editable in Clone and Replace
  with, but the launcher deliberately shows a retired agent's saved launch read-only until you pick another agent or
  Command. The rule now says so (your approved text).
- **What an agent is told when a clone is refused.** When an agent asked Farhelm to copy a session that cannot be copied
  as it is (one from an older Farhelm, or one that used Cursor or the old Grok), the refusal suggested Replace with.
  Replace with deletes the original once the new session starts, so an agent that only wanted a copy was pointed at a
  destructive action. The refusal now suggests only Clone, for both session and environment copies.
- **Permission clearing when the agent changes.** The rule said switching agents clears a permission equal to the old
  agent's default everywhere. That only happens in the launcher; the Templates editor and `farhelm agent template edit`
  keep saved fields. The rule now says which surface it governs (your approved text).
- **Repairing a retired command template from an agent.** When an agent tries to save a template that still names Cursor
  or the old Grok, the refusal told it to remove the agent type from a command template. Doing only that lets the
  template save, but a command that then runs on its own is still refused at launch while it keeps `{farhelm_args}` or a
  resume command. The refusal now says so up front, and notes that a template meant only for stacking can keep them.
- **Bulk Restart/Replace of a retired session whose environment is paused.** With several sessions marked, a Cursor, old
  Grok or older-Farhelm session in a suspended or stopped sandbox or container was told to resume the environment and
  try again, which would not have helped: it needs Replace with. The per-session line shown after pressing the button
  now keeps the environment's state and points to Replace with. An environment that is being deleted still shows its own
  reason first.
- **A hidden template prompt on a retired-agent Clone.** Cloning or replacing a Cursor or old Grok session leaves that
  agent selected, and the launcher shows it as a read-only summary with no Initial prompt box. A template that set only
  an initial prompt was still accepted there, so the prompt sat in the draft unseen (invisible-formatting warning
  included), and pressing Enter on a replacement agent chose that agent and launched in one key press, sending the
  prompt without it ever being shown. Such a template is now refused, naming the initial prompt and the retired agent; a
  template that also picks an available agent still sets its prompt.

### Things you should know

- **Changelog.** Three of the fixes (the retired-template repair hint, the bulk Restart/Replace line and the hidden
  template prompt) only touch behaviour that arrived with the Cursor and old Grok retirement, which has not shipped in a
  release yet. Rather than announcing fixes for problems no release had, they add caveats to the pending Cursor
  retirement entry. The clone-refusal fix gets its own entry, because the old wording already reached users for sessions
  from older Farhelm releases in 0.46.0.
- **Template order matters for the new prompt refusal.** On a Cursor or old Grok Clone, a batch that applies a
  prompt-only template before a template that switches agent is refused, while the reverse order applies. This matches
  how Farhelm already treats a prompt sent to an agent that takes none (Goose behaves the same way). Your triage
  decision only asked that a single template which both picks an available agent and sets a prompt keep working, and it
  does; a prompt-only template applied first is judged against the retired agent still selected at that point.
- **An empty initial prompt is refused too** on a retired-agent Clone (a template that sets Initial prompt to empty
  text). Nothing is lost: Clone already starts with no prompt.
- **Overlap with another queued plan.** The Custom-words rule is also reworded by a pending outcome in the
  `launcher-and-template-fixes` plan, in the same direction. Whichever lands second has its texts merged during the
  landing monitor's usual rebase; nothing is needed from you unless that rebase blocks on it.

### Open questions and possible follow-ups

- **Custom words in the Templates editor.** The spec review noted an older disagreement this plan did not cause: the
  Custom-words rule says changing a template's agent type clears Custom and its words, but the Templates editor and
  `farhelm agent template edit` keep them (a Claude template with Custom words moved to Codex keeps Claude's words). The
  permission-clearing rule as now worded makes the template side explicit, which sharpens that mismatch. The choices are
  to scope the Custom-words rule to the launcher, matching how saved permissions already behave in templates and
  changing no code; or to make the template surfaces clear the words, which is stricter but would silently drop words a
  user saved. I recommend scoping the rule to the launcher. It is not a safety bypass: a Custom session still counts as
  YOLO and passes the host's YOLO confirmation.
- **Tests for the reworded rules.** No test pins that a retired agent's Custom words show read-only, or that the
  Templates editor and `farhelm agent template edit` keep a saved permission when the agent changes. Both describe
  today's behaviour; tests would keep it from drifting.
- **The agent-approval docs page.** The "Approve agent requests" docs page still suggests using Replace with yourself
  when an agent cannot copy a Cursor or old Grok session. That is still possible, but the refusal now names Clone, which
  keeps the original; the page could say the same.
- **The list of template refusals.** The launcher rule listing what a template application refuses does not yet name the
  new case (an initial prompt while a retired agent is selected); the general rule that refuses any field a launch does
  not offer already covers it, so this is an optional wording addition only.
- **The disabled bulk button's hover text.** When every marked row is a retired-agent session in a paused environment,
  the disabled Restart/Replace button's hover still gives the generic "none of the marked sessions can start" text
  rather than the Replace with advice. The triage outcome covered only the per-row line after pressing.

### PRs

- #5492 docs: say a declared Cursor command can keep its resume command
- #5493 docs: give every legacy interrupted card Replace with
- #5494 docs: say a retired agent's Custom words show read-only
- #5495 fix: suggest only Clone when an agent clone is refused
- #5496 docs: scope permission clearing on an agent switch to the launcher
- #5497 fix: tell agents what a standalone retired-agent command must drop
- #5498 fix: send a frozen retired-agent row to Replace with in bulk start
- #5499 fix: refuse a template prompt while a retired agent is selected

### Checks

Run now, at the final stack tip:

- `scripts/spec-for check`: 0 errors. `releasing/check-changelog.py format`: ok. `dprint check` on the edited spec and
  manifest files: clean. `cargo fmt --check` on the three changed crates: clean. `scripts/check-test-sleeps.py`: no
  unexplained delays.

Reused:

- `cargo nextest run -p farhelm-proto -p farhelm-gui -p farhelm-helm --lib` filtered to the launcher, template-apply,
  bulk-start and retired-agent tests, through the test recorder (run a37c7d8a): 274 passed. It ran after the last code
  change to any test or behaviour; since then the stack changed only spec history text, triage archive links, one spec
  manifest line and one code comment, none of which these tests can observe.
- `cargo nextest run -p farhelm --test e2e` for the two real-stack tests of retired Cursor and old Grok sessions (run
  fcbf25f8): 2 passed. It ran before the review fixes; those changed the clone refusal's unit test and other modules'
  tests, but neither the end-to-end assertions nor the refusal wording they check.

Skipped: the full test battery, because the changes are refusal wording, one launcher refusal and one bulk-start line,
each covered by the targeted runs above; no desktop, installer or provisioning code changed.

### Review gate

Each PR had an independent Opus review. The recovery-rule PR (#5493) was clean; the rest raised wording, comment,
test-strength and changelog points, all fixed in the PR they belonged to (the three changelog moves above among them).
The four rule edits each had a spec-compliance review before their first push and came back clean; their later changes
were line rewrapping and wording of the spec history notes, checked by me without another review. The whole stack then
had a spec-compliance review in three parts: two came back clean, and the third asked for two small fixes. A code
comment in the hidden-prompt fix now names the rules it describes (checked by me), and the agent-requests module now
records that it is bound by the rule for refusing old sessions, whose wording the clone fix changed (a gap that predated
this plan). A fresh review of that second fix came back clean. So the stack was reviewed, then verified via delta
review.
