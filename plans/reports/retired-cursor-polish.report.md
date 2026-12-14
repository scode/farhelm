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

### Landing

#### What landed with it

This round landed two plans, this one first. The other, `spec-for-check-routing-warnings`, sat on top of it. It adds two
advisory warnings to the spec-routing check and touches no product code.

Since this stack was based, main gained the `host-provisioning-and-creds-ui` plan. That plan gave automatic host updates
their own run slot, made the helm check an environment launch's combined create size before it starts, and changed the
SSH host credentials views. Main also gained TODO.md, triage and plan bookkeeping.

The one file both sides changed is the helm's code for requests from agents. There, main added only a test for the
environment launch size check. An independent cross-plan review checked how the two interact: on both agent paths that
start an environment, this plan's refusal of a legacy or retired-agent source comes before main's size check. This plan
also uses none of the code main moved into the protocol crate, and adds no new launch path the size check would need to
cover. It found no interaction. Neither side bumps the protocol version or adds a database schema step.

The rebase left every PR's own changes unchanged, except the triage archive, where both sides had appended entries; the
landing kept both, main's first.

While this round merged, main also gained a test-only change that keeps test helms from opening real SSH connections
(#5511), a rule-summary wording fix for host operation waits (#5512) and changes to the review instructions (#5513).
None of them touches this plan's code or rules.

#### Fixes made at landing

The landing's spec-compliance review of the rebased stack asked for two rule fixes. The landing made both in PR 8
(#5499). Neither changes code or behavior:

- **The list of what a template refuses.** The protocol crate's rule listing what applying a template refuses (R-Q9RWS)
  did not name the new refusal of an initial prompt while a retired agent is selected. It now does, and names the test
  that pins it. The report raised this as an optional wording addition; it is now done.
- **Where changing agent type clears Custom words.** The Custom-words rule (R-P2C21) still said, with no scope, that
  changing agent type clears Custom and its words. This plan's permission-clearing rule (R-8RFZD) now says the Templates
  editor and `farhelm agent template edit` keep saved fields, and both do keep Custom words. The rule now scopes that
  clearing to a launcher draft and points at the permission-clearing rule for templates. That is the option the report's
  first open question recommends. The landing treated it as a wording alignment, because you approved the
  permission-clearing rule's template wording the same day, and no code or safety guarantee changes. The spec history
  says so beside the Custom-words rule's approval entry.

The landing also rewrapped one overlong line in a code comment PR 8 added.

A routing check showed that the new wording newly reaches the desktop terminal's rules, which depend on the protocol
crate's launch rules. So a fresh delta review checked the fixes rather than closing them locally.

#### Review

The landing ran the cross-plan review and a spec-compliance review of the whole rebased stack, together with what main
gained and the other plan in the round. The spec-compliance review ran in three parts: the desktop's launch, template
and session rules; the helm's agent requests with the protocol crate and the agent CLI rules; and the host, session
creation and Restart rules with the change as a whole. Every rule change you approved at planning matched its approved
wording. Two parts asked for the fixes above; the third came back clean. A delta review then checked the fixes: it found
both rules true to the code, and judged the Custom-words scoping a wording alignment that needs no decision from you,
since nothing it says gets weaker (kept Custom words stay visible, and a Custom launch still counts as YOLO). So the
stack was reviewed, then verified via delta review.

Record-only findings not already in the report:

- **A new citation warning.** The helm's agent-request code now cites the rules for what Clone and Replace with do,
  which belong to a product part its module does not declare. The review advised leaving the warning: the module only
  names those actions in its refusal text and cannot change what they do.
- **A test that could pin the legacy clone remedy.** The agent-clone test for a legacy source does not assert the new
  Clone-only wording. The retired-agent case does.
- **Optional rule wordings.** "otherwise only Replace with the reason" in the recovery card rule can be misread as the
  Replace with action. The rule on refusing old sessions (R-EY4Z6) still allows a remedy naming Replace with, where this
  plan's decision names Clone. The prompt rule (R-0Z8G0) does not list retired agents among the launches without a
  prompt box. The sandbox sessions rule (R-HE14H) does not say Replace with stays available while an environment is
  suspended, which the new bulk line relies on.

#### Things the report should now say differently

- **Open questions on the Custom-words rule and the list of template refusals.** This landing made both rule changes
  (above), so they are no longer open.

#### Checks

This round landed two plans stacked in one tree: `retired-cursor-polish` first, then `spec-for-check-routing-warnings`.
Both plans' checks ran on that combined tree. The landing's later fixes changed only spec text and one code comment,
which no test reads, so the runs below cover the merged code.

Clippy and runtime tests ran on the SSH test worker (arm64 Linux). Each test run went through the test recorder with the
pinned nextest, and the run IDs are the recorder's:

- `cargo clippy --workspace --all-targets` and `cargo clippy -p farhelm --bins` (the shipped binary's feature set), both
  without `-D warnings`: only the warning main already has (the helm's unused notification-settings save);
- a debug build of the `farhelm` binary, so the helm tests below ran this tree's host payload;
- the helm's library tests, `cargo nextest run -p farhelm-helm --lib`, without the two Tensorlake tests that failed on
  main when this round started (`copied_supervisor_state_refuses_before_installation` and
  `late_ssh_discovery_cannot_admit_a_refused_tensorlake_install`; main fixed both during this landing, in #5511): run
  `1015138f`, 2140 passed (4 skipped);
- the desktop's library tests, `cargo nextest run -p farhelm-gui --lib`: run `2f4cdf85`, 4052 passed (4 skipped);
- the protocol crate's library tests, `cargo nextest run -p farhelm-proto --lib`: run `d62cf088`, 364 passed (1
  skipped);
- the end-to-end tests that list sessions and create hosts and sessions through agent requests,
  `cargo nextest run -p farhelm --test e2e` filtered to the `agent_listing_real_stack`, `host_creates` and
  `structured_launches` modules: run `956a1b2c`, 53 passed, with no runtime skip notices.

Locally, on the final stacked tree:

- `python3 -B scripts/spec-for check`: 0 errors at every PR of both stacks.
- `python3 -B scripts/test-spec-for.py`: 222 tests passed.
- `python3 scripts/check-agents-md.py`: 0 errors.
- `cargo fmt --all -- --check`: clean.
- `dprint check` on the changed Markdown files: clean. The triage archive was left out: main's copy already has older
  entries dprint would rewrap, and those records are frozen.
- `python3 releasing/check-changelog.py format`: clean.
- `python3 -B scripts/check-test-sleeps.py`: no unexplained test delays.

Skipped: the full workspace battery, the host's library tests, the GPUI golden screenshots and the end-to-end smoke. The
first plan changes refusal wording, one template refusal and one bulk-start line, all covered by the runs above, and the
second changes only a development script. Hosted CI runs only on demand and was not run.
